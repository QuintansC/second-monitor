use image::{ImageBuffer, Rgb};
use imageproc::drawing::{
    draw_filled_circle_mut, draw_hollow_circle_mut, draw_line_segment_mut, draw_polygon_mut,
};
use imageproc::point::Point;

#[derive(Clone, Debug)]
pub enum CursorType {
    Arrow,
    Hand,
    IBeam,
    Wait,
    Cross,
    SizeWE,
    SizeNS,
    SizeNWSE,
    SizeNESW,
    SizeAll,
    No,
    AppStarting,
}

#[derive(Clone, Debug)]
pub struct CursorInfo {
    pub screen_x: i32,
    pub screen_y: i32,
    pub kind:     CursorType,
}

// ---------------------------------------------------------------------------
// Win32 cursor detection
// ---------------------------------------------------------------------------

#[cfg(windows)]
pub fn get_cursor_info() -> Option<CursorInfo> {
    use std::sync::OnceLock;
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorInfo, LoadCursorW, CURSORINFO,
        IDC_APPSTARTING, IDC_ARROW, IDC_CROSS, IDC_HAND, IDC_IBEAM,
        IDC_NO, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE,
        IDC_SIZEWE, IDC_WAIT,
    };

    // HCURSOR wraps *mut c_void which is not Send/Sync, so we wrap it.
    // System cursor handles are process-global constants — safe to share.
    struct SendCursor(windows::Win32::UI::WindowsAndMessaging::HCURSOR, CursorType);
    unsafe impl Send for SendCursor {}
    unsafe impl Sync for SendCursor {}

    static HANDLES: OnceLock<Vec<SendCursor>> = OnceLock::new();

    let handles = HANDLES.get_or_init(|| unsafe {
        let null = HINSTANCE(std::ptr::null_mut());
        [
            (IDC_ARROW,       CursorType::Arrow),
            (IDC_IBEAM,       CursorType::IBeam),
            (IDC_WAIT,        CursorType::Wait),
            (IDC_CROSS,       CursorType::Cross),
            (IDC_SIZENWSE,    CursorType::SizeNWSE),
            (IDC_SIZENESW,    CursorType::SizeNESW),
            (IDC_SIZEWE,      CursorType::SizeWE),
            (IDC_SIZENS,      CursorType::SizeNS),
            (IDC_SIZEALL,     CursorType::SizeAll),
            (IDC_NO,          CursorType::No),
            (IDC_HAND,        CursorType::Hand),
            (IDC_APPSTARTING, CursorType::AppStarting),
        ]
        .into_iter()
        .filter_map(|(idc, kind)| {
            LoadCursorW(null, idc).ok().map(|h| SendCursor(h, kind))
        })
        .collect()
    });

    unsafe {
        let mut ci: CURSORINFO = std::mem::zeroed();
        ci.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
        GetCursorInfo(&mut ci).ok()?;

        let kind = handles
            .iter()
            .find(|sc| sc.0 == ci.hCursor)
            .map(|sc| sc.1.clone())
            .unwrap_or(CursorType::Arrow);

        Some(CursorInfo {
            screen_x: ci.ptScreenPos.x,
            screen_y: ci.ptScreenPos.y,
            kind,
        })
    }
}

#[cfg(not(windows))]
pub fn get_cursor_info() -> Option<CursorInfo> {
    None
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

pub fn draw_cursor(
    img:   &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    ci:    &CursorInfo,
    src_w: u32,
    src_h: u32,
) {
    let (frame_w, frame_h) = img.dimensions();
    let cx = (ci.screen_x as f32 * frame_w as f32 / src_w as f32) as i32;
    let cy = (ci.screen_y as f32 * frame_h as f32 / src_h as f32) as i32;
    let s  = (frame_w / 800).max(1) as i32;

    match &ci.kind {
        CursorType::Arrow        => draw_arrow(img, cx, cy, s),
        CursorType::Hand         => draw_hand(img, cx, cy, s),
        CursorType::IBeam        => draw_ibeam(img, cx, cy, s),
        CursorType::Wait         |
        CursorType::AppStarting  => draw_wait(img, cx, cy, s),
        CursorType::Cross        => draw_crosshair(img, cx, cy, s),
        CursorType::SizeWE       => draw_resize_h(img, cx, cy, s),
        CursorType::SizeNS       => draw_resize_v(img, cx, cy, s),
        CursorType::SizeNWSE     => draw_resize_diag(img, cx, cy, s, false),
        CursorType::SizeNESW     => draw_resize_diag(img, cx, cy, s, true),
        CursorType::SizeAll      => draw_move(img, cx, cy, s),
        CursorType::No           => draw_no(img, cx, cy, s),
    }
}

// ---------------------------------------------------------------------------
// Colors
// ---------------------------------------------------------------------------

const WHITE:  Rgb<u8> = Rgb([255, 255, 255]);
const BLACK:  Rgb<u8> = Rgb([0,   0,   0  ]);
const RED:    Rgb<u8> = Rgb([255, 50,  50 ]);
const YELLOW: Rgb<u8> = Rgb([255, 200, 50 ]);

// ---------------------------------------------------------------------------
// Primitives
// ---------------------------------------------------------------------------

fn make_pts(base: &[(i32, i32)], cx: i32, cy: i32, s: i32) -> Vec<Point<i32>> {
    base.iter().map(|(x, y)| Point::new(x * s + cx, y * s + cy)).collect()
}

fn thick_line(
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    x1: i32, y1: i32, x2: i32, y2: i32,
    color: Rgb<u8>, thickness: i32,
) {
    let dx = (x2 - x1) as f32;
    let dy = (y2 - y1) as f32;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 { return; }
    let nx = -dy / len;
    let ny =  dx / len;
    let half = thickness / 2;
    for i in -half..=half {
        let ox = (nx * i as f32).round() as i32;
        let oy = (ny * i as f32).round() as i32;
        draw_line_segment_mut(
            img,
            ((x1 + ox) as f32, (y1 + oy) as f32),
            ((x2 + ox) as f32, (y2 + oy) as f32),
            color,
        );
    }
}

fn thick_circle(
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    center: (i32, i32), radius: i32,
    color: Rgb<u8>, thickness: i32,
) {
    let half = thickness / 2;
    for dr in -half..=half {
        draw_hollow_circle_mut(img, center, (radius + dr).max(1), color);
    }
}

fn poly_outline(
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    pts: &[(i32, i32)], color: Rgb<u8>, thickness: i32,
) {
    let n = pts.len();
    for i in 0..n {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % n];
        thick_line(img, x1, y1, x2, y2, color, thickness);
    }
}

// ---------------------------------------------------------------------------
// Cursor shapes
// ---------------------------------------------------------------------------

fn draw_arrow(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let base = [(0,0),(0,16),(4,12),(7,18),(9,17),(6,11),(11,11)];
    let shadow: Vec<Point<i32>> = base.iter()
        .map(|(x, y)| Point::new(x * s + cx + s, y * s + cy + s))
        .collect();
    draw_polygon_mut(img, &shadow, BLACK);
    draw_polygon_mut(img, &make_pts(&base, cx, cy, s), WHITE);
    let coords: Vec<(i32,i32)> = base.iter().map(|(x,y)| (x*s+cx, y*s+cy)).collect();
    poly_outline(img, &coords, BLACK, 1);
}

fn draw_hand(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let finger = [(5,0),(7,0),(8,4),(8,9),(6,9),(5,4)];
    let palm   = [(2,9),(2,6),(4,4),(5,4),(6,9),(10,9),(10,15),(2,15)];
    draw_polygon_mut(img, &make_pts(&palm,   cx, cy, s), BLACK);
    draw_polygon_mut(img, &make_pts(&finger, cx, cy, s), WHITE);
    draw_polygon_mut(img, &make_pts(&palm,   cx, cy, s), WHITE);
    let fc: Vec<(i32,i32)> = finger.iter().map(|(x,y)| (x*s+cx, y*s+cy)).collect();
    let pc: Vec<(i32,i32)> = palm.iter().map(|(x,y)| (x*s+cx, y*s+cy)).collect();
    poly_outline(img, &fc, BLACK, 1);
    poly_outline(img, &pc, BLACK, 1);
}

fn draw_ibeam(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let top = cy - 8 * s;
    let bot = cy + 8 * s;
    thick_line(img, cx, top + 2*s, cx, bot - 2*s, BLACK, 3*s);
    thick_line(img, cx, top + 2*s, cx, bot - 2*s, WHITE,   s);
    thick_line(img, cx - 3*s, top, cx + 3*s, top, BLACK, 3*s);
    thick_line(img, cx - 3*s, top, cx + 3*s, top, WHITE,   s);
    thick_line(img, cx - 3*s, bot, cx + 3*s, bot, BLACK, 3*s);
    thick_line(img, cx - 3*s, bot, cx + 3*s, bot, WHITE,   s);
}

fn draw_resize_h(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let length = 8 * s;
    thick_line(img, cx - length, cy, cx + length, cy, BLACK, 3*s);
    thick_line(img, cx - length, cy, cx + length, cy, WHITE,   s);
    for (dx, d) in [(-length, 1i32), (length, -1i32)] {
        for dy in [-3*s, 3*s] {
            thick_line(img, cx+dx, cy, cx+dx+d*4*s, cy+dy, BLACK, 3*s);
            thick_line(img, cx+dx, cy, cx+dx+d*4*s, cy+dy, WHITE,   s);
        }
    }
}

fn draw_resize_v(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let length = 8 * s;
    thick_line(img, cx, cy - length, cx, cy + length, BLACK, 3*s);
    thick_line(img, cx, cy - length, cx, cy + length, WHITE,   s);
    for (dy, d) in [(-length, 1i32), (length, -1i32)] {
        for dx in [-3*s, 3*s] {
            thick_line(img, cx, cy+dy, cx+dx, cy+dy+d*4*s, BLACK, 3*s);
            thick_line(img, cx, cy+dy, cx+dx, cy+dy+d*4*s, WHITE,   s);
        }
    }
}

fn draw_resize_diag(
    img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>,
    cx: i32, cy: i32, s: i32, nesw: bool,
) {
    let length = 6 * s;
    let (p1, p2) = if !nesw {
        ((cx - length, cy - length), (cx + length, cy + length))
    } else {
        ((cx + length, cy - length), (cx - length, cy + length))
    };
    thick_line(img, p1.0, p1.1, p2.0, p2.1, BLACK, 3*s);
    thick_line(img, p1.0, p1.1, p2.0, p2.1, WHITE,   s);
    for pt in [p1, p2] {
        draw_filled_circle_mut(img, pt, 2*s, BLACK);
        draw_filled_circle_mut(img, pt,   s, WHITE);
    }
}

fn draw_move(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let length  = 7 * s;
    let arrow_s = 3 * s;
    thick_line(img, cx - length, cy, cx + length, cy, BLACK, 3*s);
    thick_line(img, cx - length, cy, cx + length, cy, WHITE,   s);
    thick_line(img, cx, cy - length, cx, cy + length, BLACK, 3*s);
    thick_line(img, cx, cy - length, cx, cy + length, WHITE,   s);
    for (dx, dy) in [(-length, 0i32), (length, 0i32), (0i32, -length), (0i32, length)] {
        let (px, py) = (cx + dx, cy + dy);
        let tri: Vec<Point<i32>> = if dx < 0 {
            vec![Point::new(px, py), Point::new(px+arrow_s, py-arrow_s), Point::new(px+arrow_s, py+arrow_s)]
        } else if dx > 0 {
            vec![Point::new(px, py), Point::new(px-arrow_s, py-arrow_s), Point::new(px-arrow_s, py+arrow_s)]
        } else if dy < 0 {
            vec![Point::new(px, py), Point::new(px-arrow_s, py+arrow_s), Point::new(px+arrow_s, py+arrow_s)]
        } else {
            vec![Point::new(px, py), Point::new(px-arrow_s, py-arrow_s), Point::new(px+arrow_s, py-arrow_s)]
        };
        draw_polygon_mut(img, &tri, WHITE);
        let coords: Vec<(i32,i32)> = tri.iter().map(|p| (p.x, p.y)).collect();
        poly_outline(img, &coords, BLACK, 1);
    }
}

fn draw_no(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let r = 8 * s;
    thick_circle(img, (cx, cy), r, BLACK, 3*s);
    thick_circle(img, (cx, cy), r, RED,   s + 1);
    let offset = (r as f32 * 0.7) as i32;
    thick_line(img, cx - offset, cy - offset, cx + offset, cy + offset, BLACK, 3*s);
    thick_line(img, cx - offset, cy - offset, cx + offset, cy + offset, RED,   s + 1);
}

fn draw_wait(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let r = 7 * s;
    let top = [Point::new(cx-r, cy-r), Point::new(cx+r, cy-r), Point::new(cx, cy)];
    let bot = [Point::new(cx-r, cy+r), Point::new(cx+r, cy+r), Point::new(cx, cy)];
    draw_polygon_mut(img, &top, BLACK);
    draw_polygon_mut(img, &bot, BLACK);
    draw_polygon_mut(img, &top, YELLOW);
    draw_polygon_mut(img, &bot, YELLOW);
    let tc: Vec<(i32,i32)> = top.iter().map(|p| (p.x, p.y)).collect();
    let bc: Vec<(i32,i32)> = bot.iter().map(|p| (p.x, p.y)).collect();
    poly_outline(img, &tc, BLACK, s);
    poly_outline(img, &bc, BLACK, s);
}

fn draw_crosshair(img: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, cx: i32, cy: i32, s: i32) {
    let length = 8 * s;
    thick_line(img, cx - length, cy, cx + length, cy, BLACK, 3*s);
    thick_line(img, cx - length, cy, cx + length, cy, WHITE,   s);
    thick_line(img, cx, cy - length, cx, cy + length, BLACK, 3*s);
    thick_line(img, cx, cy - length, cx, cy + length, WHITE,   s);
}
