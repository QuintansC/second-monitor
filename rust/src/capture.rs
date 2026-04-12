use std::sync::Arc;
use anyhow::{Context, Result};
use tokio::sync::watch;

use windows::core::Interface;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice,
    ID3D11Device, ID3D11DeviceContext, ID3D11Resource, ID3D11Texture2D,
    D3D11_CPU_ACCESS_READ,
    D3D11_CREATE_DEVICE_FLAG, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE,
    D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIAdapter, IDXGIDevice, IDXGIOutput1, IDXGIOutputDuplication,
    DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTPUT_DESC,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC,
};

pub struct Monitor {
    pub index:  usize,
    pub left:   i32,
    pub top:    i32,
    pub width:  u32,
    pub height: u32,
}

#[derive(Clone)]
pub struct Frame {
    pub data:   Arc<Vec<u8>>,
    pub width:  u32,
    pub height: u32,
}

struct DxgiCapture {
    context:     ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging:     ID3D11Texture2D,
    width:       u32,
    height:      u32,
}

impl DxgiCapture {
    fn new(monitor_index: usize) -> Result<Self> {
        unsafe {
            let mut d3d_device:  Option<ID3D11Device>        = None;
            let mut d3d_context: Option<ID3D11DeviceContext> = None;

            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut d3d_device),
                None,
                Some(&mut d3d_context),
            )
            .context("Falha ao criar D3D11 device")?;

            let device  = d3d_device.context("D3D11CreateDevice não retornou device")?;
            let context = d3d_context.context("D3D11CreateDevice não retornou context")?;

            let dxgi_device: IDXGIDevice = device.cast()
                .context("Falha ao obter IDXGIDevice")?;
            let adapter: IDXGIAdapter = dxgi_device.GetAdapter()
                .context("Falha ao obter IDXGIAdapter")?;
            let output = adapter.EnumOutputs(monitor_index as u32)
                .with_context(|| format!("Monitor {} não encontrado", monitor_index))?;
            let output1: IDXGIOutput1 = output.cast()
                .context("Falha ao obter IDXGIOutput1 (requer Windows 8+)")?;

            let desc: DXGI_OUTPUT_DESC = output.GetDesc()
                .context("Falha ao obter descrição do output")?;
            let rect   = desc.DesktopCoordinates;
            let width  = (rect.right  - rect.left) as u32;
            let height = (rect.bottom - rect.top)  as u32;

            let duplication: IDXGIOutputDuplication = output1.DuplicateOutput(&device)
                .context("Falha ao criar OutputDuplication (outro processo já captura?)")?;

            let tex_desc = D3D11_TEXTURE2D_DESC {
                Width:          width,
                Height:         height,
                MipLevels:      1,
                ArraySize:      1,
                Format:         DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc:     DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage:          D3D11_USAGE_STAGING,
                BindFlags:      0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags:      0,
            };

            let mut staging: Option<ID3D11Texture2D> = None;
            device.CreateTexture2D(&tex_desc, None, Some(&mut staging))
                .context("Falha ao criar staging texture")?;
            let staging = staging.context("CreateTexture2D não retornou textura")?;

            Ok(DxgiCapture { context, duplication, staging, width, height })
        }
    }

    fn next_frame(&self) -> Result<Option<Frame>> {
        unsafe {
            let mut frame_info     = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut frame_resource = None;

            match self.duplication.AcquireNextFrame(33, &mut frame_info, &mut frame_resource) {
                Ok(()) => {}
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(None),
                Err(e) => return Err(e).context("AcquireNextFrame falhou"),
            }

            let gpu_tex: ID3D11Texture2D = frame_resource
                .context("AcquireNextFrame não retornou resource")?
                .cast()?;
            let gpu_res:     ID3D11Resource = gpu_tex.cast()?;
            let staging_res: ID3D11Resource = self.staging.cast()?;

            self.context.CopyResource(&staging_res, &gpu_res);
            self.duplication.ReleaseFrame().context("ReleaseFrame falhou")?;

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&staging_res, 0, D3D11_MAP_READ, 0, Some(&mut mapped as *mut _))
                .context("Map falhou")?;

            let row_pitch = mapped.RowPitch as usize;
            let row_bytes = self.width as usize * 4;
            let mut data  = Vec::with_capacity(row_bytes * self.height as usize);

            let src = std::slice::from_raw_parts(
                mapped.pData as *const u8,
                row_pitch * self.height as usize,
            );

            if row_pitch == row_bytes {
                data.extend_from_slice(src);
            } else {
                for row in 0..self.height as usize {
                    let start = row * row_pitch;
                    data.extend_from_slice(&src[start..start + row_bytes]);
                }
            }

            self.context.Unmap(&staging_res, 0);

            Ok(Some(Frame {
                data:   Arc::new(data),
                width:  self.width,
                height: self.height,
            }))
        }
    }
}

pub fn list_monitors() -> Result<Vec<Monitor>> {
    unsafe {
        let mut d3d_device: Option<ID3D11Device> = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&mut d3d_device),
            None,
            None,
        )
        .context("D3D11CreateDevice falhou ao listar monitores")?;

        let device = d3d_device.context("D3D11CreateDevice não retornou device ao listar monitores")?;
        let dxgi_device: IDXGIDevice = device.cast()?;
        let adapter: IDXGIAdapter    = dxgi_device.GetAdapter()?;

        let mut monitors = Vec::new();
        let mut i = 0u32;

        loop {
            match adapter.EnumOutputs(i) {
                Ok(output) => {
                    let desc: DXGI_OUTPUT_DESC = output.GetDesc()?;
                    let rect = desc.DesktopCoordinates;
                    monitors.push(Monitor {
                        index:  monitors.len(),
                        left:   rect.left,
                        top:    rect.top,
                        width:  (rect.right  - rect.left) as u32,
                        height: (rect.bottom - rect.top)  as u32,
                    });
                    i += 1;
                }
                Err(_) => break,
            }
        }

        Ok(monitors)
    }
}

pub fn start_capture(monitor_index: usize) -> Result<watch::Receiver<Option<Frame>>> {
    let (tx, rx) = watch::channel(None::<Frame>);

    std::thread::spawn(move || {
        match DxgiCapture::new(monitor_index) {
            Err(e) => tracing::error!("Falha ao inicializar captura: {:#}", e),
            Ok(capturer) => {
                tracing::info!("Captura iniciada — monitor {}", monitor_index);
                loop {
                    if tx.is_closed() { break; }

                    match capturer.next_frame() {
                        Ok(Some(frame)) => {
                            if tx.send(Some(frame)).is_err() { break; }
                        }
                        Ok(None) => {}
                        Err(e) => {
                            tracing::error!("Erro na captura: {:#}", e);
                            break;
                        }
                    }
                }
            }
        }
    });

    Ok(rx)
}
