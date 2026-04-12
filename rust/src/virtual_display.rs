use std::process::Command;

// ---------------------------------------------------------------------------
// Public struct
// The #[cfg] attributes on fields mean the struct has different shapes per
// platform — only the fields relevant to each OS are compiled in.
// ---------------------------------------------------------------------------

pub struct VirtualDisplay {
    #[cfg(windows)]
    device_id: String,

    #[cfg(target_os = "linux")]
    output: String,
}

// ---------------------------------------------------------------------------
// setup() — platform-specific constructors
// Returns None if the driver is not installed or the platform is unsupported.
// The server continues running either way; the virtual display is optional.
// ---------------------------------------------------------------------------

impl VirtualDisplay {
    #[cfg(windows)]
    pub fn setup() -> Option<Self> {
        let device_id = find_device_windows()?;
        let status = get_status_windows(&device_id);

        if status.as_deref() == Some("OK") {
            tracing::info!("[Virtual Display] Já ativo");
        } else {
            tracing::info!("[Virtual Display] Ativando monitor virtual...");
            if !set_device_windows(&device_id, true) {
                tracing::warn!("[Virtual Display] Falha ao ativar (requer admin)");
                return None;
            }
            tracing::info!("[Virtual Display] Ligado!");
        }

        Some(VirtualDisplay { device_id })
    }

    #[cfg(target_os = "linux")]
    pub fn setup() -> Option<Self> {
        let output = setup_linux()?;
        Some(VirtualDisplay { output })
    }

    #[cfg(not(any(windows, target_os = "linux")))]
    pub fn setup() -> Option<Self> {
        tracing::warn!("[Virtual Display] Plataforma não suportada");
        None
    }
}

// ---------------------------------------------------------------------------
// Drop — teardown runs automatically when VirtualDisplay goes out of scope
// ---------------------------------------------------------------------------

impl Drop for VirtualDisplay {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            if get_status_windows(&self.device_id).as_deref() == Some("OK") {
                tracing::info!("[Virtual Display] Desligando monitor virtual...");
                set_device_windows(&self.device_id, false);
            }
        }

        #[cfg(target_os = "linux")]
        {
            teardown_linux(&self.output);
        }
    }
}

// ---------------------------------------------------------------------------
// Windows helpers
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn find_device_windows() -> Option<String> {
    let output = Command::new("powershell")
        .args([
            "-NonInteractive", "-Command",
            "Get-PnpDevice | Where-Object { $_.FriendlyName -like '*Virtual Display*' -and $_.Class -eq 'Display' } | Select-Object -ExpandProperty InstanceId",
        ])
        .output()
        .ok()?;

    let id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if id.is_empty() {
        tracing::warn!("[Virtual Display] Driver não encontrado. Instale em: https://github.com/itsmikethetech/Virtual-Display-Driver/releases");
        None
    } else {
        Some(id)
    }
}

#[cfg(windows)]
fn get_status_windows(device_id: &str) -> Option<String> {
    let output = Command::new("powershell")
        .args([
            "-NonInteractive", "-Command",
            &format!("(Get-PnpDevice -InstanceId '{}').Status", device_id),
        ])
        .output()
        .ok()?;

    let status = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if status.is_empty() { None } else { Some(status) }
}

// Enables or disables a PnP device via an elevated PowerShell process (UAC prompt).
#[cfg(windows)]
fn set_device_windows(device_id: &str, enable: bool) -> bool {
    let action = if enable { "Enable" } else { "Disable" };

    // Inner command (runs elevated): Enable/Disable-PnpDevice
    let inner = format!(
        "{}-PnpDevice -InstanceId '{}' -Confirm:$false",
        action, device_id
    );

    // Outer command: Start-Process with -Verb RunAs triggers UAC elevation
    let outer = format!(
        "Start-Process powershell -ArgumentList '-Command', '{}' -Verb RunAs -Wait",
        inner
    );

    Command::new("powershell")
        .args(["-NonInteractive", "-Command", &outer])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

// ---------------------------------------------------------------------------
// Linux helpers
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
fn setup_linux() -> Option<String> {
    let list = Command::new("xrandr")
        .arg("--listmonitors")
        .output()
        .ok()?;

    if String::from_utf8_lossy(&list.stdout).contains("VIRTUAL") {
        tracing::info!("[Virtual Display] Já ativo via xrandr");
        // Return the existing virtual output name so Drop can disable it
        for line in String::from_utf8_lossy(&list.stdout).lines() {
            if line.contains("VIRTUAL") {
                if let Some(name) = line.split_whitespace().last() {
                    return Some(name.to_string());
                }
            }
        }
        return None;
    }

    // Create modeline for 1280x720@60
    Command::new("xrandr")
        .args([
            "--newmode", "1280x720_60",
            "74.50", "1280", "1344", "1472", "1664",
            "720", "723", "728", "748", "-hsync", "+vsync",
        ])
        .output()
        .ok()?;

    // Find a disconnected VIRTUAL output
    let outputs = Command::new("xrandr").output().ok()?;
    let virtual_output = String::from_utf8_lossy(&outputs.stdout)
        .lines()
        .find(|l| l.contains("VIRTUAL") && l.contains("disconnected"))
        .and_then(|l| l.split_whitespace().next().map(str::to_string))?;

    Command::new("xrandr")
        .args(["--addmode", &virtual_output, "1280x720_60"])
        .output()
        .ok()?;

    Command::new("xrandr")
        .args(["--output", &virtual_output, "--mode", "1280x720_60"])
        .output()
        .ok()?;

    tracing::info!("[Virtual Display] Monitor virtual criado em {}", virtual_output);
    Some(virtual_output)
}

#[cfg(target_os = "linux")]
fn teardown_linux(output: &str) {
    let _ = Command::new("xrandr")
        .args(["--output", output, "--off"])
        .output();
    tracing::info!("[Virtual Display] {} desligado", output);
}
