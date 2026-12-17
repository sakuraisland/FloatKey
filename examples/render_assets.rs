use std::fs;
use std::path::Path;
use std::ptr::null_mut;

use windows_sys::Win32::Graphics::GdiPlus::{
    FillModeAlternate, FontStyleBold, GdipAddPathLine, GdipClosePathFigure, GdipCreateFont,
    GdipCreateFontFamilyFromName, GdipCreatePath, GdipCreatePen1, GdipCreateSolidFill,
    GdipCreateStringFormat, GdipDeleteBrush, GdipDeleteFont, GdipDeleteFontFamily, GdipDeletePath,
    GdipDeletePen, GdipDeleteStringFormat, GdipDrawPath, GdipDrawString, GdipFillEllipse,
    GdipFillPath, GdipSetStringFormatAlign, GdipSetStringFormatLineAlign, GpBrush, GpFont,
    GpFontFamily, GpGraphics, GpPath, GpPen, GpSolidFill, GpStringFormat, RectF,
    StringAlignmentCenter, StringAlignmentNear, UnitPixel,
};

use floatkey::config::{Config, DisplayMode, ThemeId};
use floatkey::renderer::{
    fill_round_rect, fill_round_rect_gradient, stroke_round_rect, to_wide, GdiPlusToken, Renderer,
    Surface,
};
use floatkey::state::OverlayState;

fn main() {
    let _gdip = GdiPlusToken::init().expect("GDI+ init");
    let mut renderer = Renderer::new().expect("renderer");

    let out_dir = Path::new("assets");
    fs::create_dir_all(out_dir).expect("create assets dir");

    render_hero(&mut renderer, &out_dir.join("preview-hero.png"));
    render_poses(&mut renderer, &out_dir.join("preview-poses.png"));
    render_themes(&mut renderer, &out_dir.join("preview-themes.png"));

    if let Some(frames_dir) = std::env::args().nth(1) {
        let p = Path::new(&frames_dir);
        fs::create_dir_all(p).expect("create frames dir");
        render_gif_frames(&mut renderer, p);
    }

    println!("Rendered showcase assets into assets/");
}

fn render_hero(renderer: &mut Renderer, path: &Path) {
    let mut canvas = Surface::new(1120, 480).unwrap();
    fill_backdrop_dark(&canvas);

    let g = canvas.graphics;
    // Simulated desktop window frame
    fill_round_rect(g, 48.0, 32.0, 1024.0, 416.0, 20.0, 0xCC11_1522);
    stroke_round_rect(g, 48.5, 32.5, 1023.0, 415.0, 19.5, 0x33FF_FFFF, 1.0);
    unsafe {
        for (x, col) in [(76.0, 0xFFFF_5F56), (96.0, 0xFFFF_BD2E), (116.0, 0xFF27_C93F)] {
            let mut b: *mut GpSolidFill = null_mut();
            GdipCreateSolidFill(col, &mut b);
            GdipFillEllipse(g, b as *mut GpBrush, x, 54.0, 11.0, 11.0);
            GdipDeleteBrush(b as *mut GpBrush);
        }
    }
    draw_label(
        g,
        "FloatKey — Milk Frog Keyboard & Mouse Synced Desktop Pet",
        144.0,
        50.0,
        520.0,
        24.0,
        13.0,
        0x99CB_D5E1,
        false,
    );

    // Very faint simulated code bars placed below/around so the hero title is crystal clear
    let lines: [(f32, f32, u32); 5] = [
        (0.0, 180.0, 0x1663_84FF),
        (24.0, 290.0, 0x12E2_E8F0),
        (24.0, 220.0, 0x126B_B848),
        (0.0, 96.0, 0x1663_84FF),
        (0.0, 240.0, 0x16FF_CE26),
    ];
    for (i, (indent, w, col)) in lines.iter().enumerate() {
        fill_round_rect(g, 84.0 + indent, 286.0 + i as f32 * 24.0, *w, 9.0, 4.5, *col);
    }

    // Hero title + tagline on the left side
    draw_label(g, "Milk Frog  奶蛙桌宠", 84.0, 122.0, 480.0, 46.0, 32.0, 0xFFFF_F6DC, false);
    draw_label(
        g,
        "You type, it clacks. You move the mouse, it aims.",
        84.0,
        174.0,
        480.0,
        28.0,
        15.0,
        0xDDCA_D5E1,
        false,
    );
    draw_label(
        g,
        "DRAGGABLE FLOATING WINDOW  ·  MOVING VIRTUAL MOUSE  ·  100% OFFLINE",
        84.0,
        214.0,
        520.0,
        22.0,
        10.8,
        0xCC9C_E36D,
        false,
    );

    // Real cursor floating freely over the workspace (to emphasize the pet stays anchored!)
    draw_cursor(canvas.graphics, 210.0, 305.0, 1.4);
    draw_label(
        canvas.graphics,
        "Your cursor moves freely ->",
        238.0,
        312.0,
        260.0,
        20.0,
        11.5,
        0xAA94_A3B8,
        false,
    );

    // Subtle simulated rounded taskbar pill along bottom of the editor window
    fill_round_rect(g, 56.0, 412.0, 1008.0, 32.0, 12.0, 0x880B_0E17);
    fill_round_rect(g, 498.0, 422.0, 124.0, 12.0, 6.0, 0x28FF_FFFF);

    // Stationary Milk Frog floating docked in the bottom-right corner above the taskbar
    let mut sp = OverlayState::new(Config {
        display_mode: DisplayMode::Pet,
        theme: ThemeId::Obsidian,
        ..Config::default()
    });
    sp.pet.set_mouse_normalized(-0.62, 0.35);
    for _ in 0..20 {
        sp.tick(16.0);
    }
    sp.on_key_down(0x57, false); // W held
    sp.tick(110.0);
    sp.on_mouse_button(0, true); // LMB held
    sp.tick(120.0);

    let lp = renderer.render(&sp, 1.24);
    let px = 1042 - lp.width;
    let py = 414 - lp.height;
    blit_premul(&mut canvas, renderer.surface.as_ref().unwrap(), px, py);

    canvas.save_png(path);
}

fn render_poses(renderer: &mut Renderer, path: &Path) {
    let mut canvas = Surface::new(1120, 260).unwrap();
    canvas.clear_color(0xFF0E_121C);

    let titles = [
        "Idle · Holding Mouse",
        "Mouse Left + L-Click",
        "Mouse Right + R-Click",
        "Typing · Both Hands",
        "Paused · Sleeping",
    ];

    let card_w = 208;
    let gap = 12;
    let start_x = 16;
    for (i, title) in titles.iter().enumerate() {
        let x = start_x + i as i32 * (card_w + gap);
        let y = 18;
        fill_round_rect_gradient(
            canvas.graphics,
            x as f32,
            y as f32,
            card_w as f32,
            224.0,
            16.0,
            0xFF1B_2133,
            0xFF12_1622,
        );
        stroke_round_rect(
            canvas.graphics,
            x as f32 + 0.5,
            y as f32 + 0.5,
            card_w as f32 - 1.0,
            223.0,
            15.5,
            0x28FF_FFFF,
            1.0,
        );

        let mut s = OverlayState::new(Config {
            display_mode: DisplayMode::Pet,
            theme: ThemeId::Obsidian,
            show_key_bubbles: false,
            ..Config::default()
        });
        match i {
            0 => {
                s.pet.set_mouse_normalized(0.0, 0.0);
                for _ in 0..10 {
                    s.tick(16.0);
                }
            }
            1 => {
                s.pet.set_mouse_normalized(-0.85, -0.75);
                for _ in 0..25 {
                    s.tick(16.0);
                }
                s.on_mouse_button(0, true);
                s.tick(20.0);
            }
            2 => {
                s.pet.set_mouse_normalized(0.85, 0.70);
                for _ in 0..25 {
                    s.tick(16.0);
                }
                s.on_mouse_button(1, true);
                s.tick(20.0);
            }
            3 => {
                s.on_key_down(0x41, false); // A
                s.on_key_down(0x4C, false); // L
                for _ in 0..20 {
                    s.tick(16.0);
                }
                s.pet.left_paw_ms = 80.0;
                s.pet.right_paw_ms = 130.0;
            }
            _ => {
                s.set_paused(true);
                s.banner_text = None;
                s.pet.time_ms = 1100.0;
            }
        }
        let l = renderer.render(&s, 0.62);
        blit_premul(
            &mut canvas,
            renderer.surface.as_ref().unwrap(),
            x + (card_w - l.width) / 2,
            y + 38,
        );
        draw_label(
            canvas.graphics,
            title,
            x as f32,
            (y + 188) as f32,
            card_w as f32,
            22.0,
            11.8,
            0xFFCB_D5E1,
            true,
        );
    }

    canvas.save_png(path);
}

fn render_themes(renderer: &mut Renderer, path: &Path) {
    let mut canvas = Surface::new(1120, 620).unwrap();
    canvas.clear_color(0xFF0D_1017);

    let cards = [
        (ThemeId::Obsidian, "Obsidian Dark", 0xFF1A_1F2E, 0xFF10_131D, 0xFFE2_E8F0, 24, 24),
        (ThemeId::Frost, "Frost Light", 0xFFE6_ECF5, 0xFFD0_DAE8, 0xFF0F_172A, 572, 24),
        (ThemeId::Cyber, "Cyber Neon", 0xFF1E_1136, 0xFF0B_1026, 0xFFA5_F3FC, 24, 322),
        (ThemeId::Matcha, "Matcha Cream", 0xFFE3_DDD0, 0xFFCC_C5B2, 0xFF3A_342B, 572, 322),
    ];

    for (theme, title, bg1, bg2, label_col, x, y) in cards {
        fill_round_rect_gradient(canvas.graphics, x as f32, y as f32, 524.0, 274.0, 18.0, bg1, bg2);
        stroke_round_rect(
            canvas.graphics,
            x as f32 + 0.5,
            y as f32 + 0.5,
            523.0,
            273.0,
            17.5,
            0x33FF_FFFF,
            1.0,
        );
        draw_label(
            canvas.graphics,
            title,
            (x + 22) as f32,
            (y + 14) as f32,
            260.0,
            24.0,
            14.0,
            label_col,
            false,
        );

        let mut sp = OverlayState::new(Config {
            theme,
            display_mode: DisplayMode::Pet,
            ..Config::default()
        });
        match theme {
            ThemeId::Obsidian => {
                sp.pet.set_mouse_normalized(-0.6, -0.5);
                for _ in 0..20 {
                    sp.tick(16.0);
                }
                sp.on_key_down(0x57, false);
                sp.on_mouse_button(0, true);
                sp.tick(120.0);
            }
            ThemeId::Frost => {
                sp.pet.set_mouse_normalized(0.65, 0.35);
                for _ in 0..20 {
                    sp.tick(16.0);
                }
                sp.on_mouse_button(1, true);
                sp.tick(120.0);
            }
            ThemeId::Cyber => {
                sp.on_key_down(0xA2, false);
                sp.on_key_down(0x53, false);
                for _ in 0..16 {
                    sp.tick(16.0);
                }
                sp.pet.happy_ms = 300.0;
            }
            ThemeId::Matcha => {
                sp.on_key_down(0x48, false);
                sp.on_key_up(0x48);
                sp.tick(140.0);
                sp.on_key_down(0x4B, false);
                for _ in 0..16 {
                    sp.tick(16.0);
                }
            }
        }
        let lp = renderer.render(&sp, 0.88);
        blit_premul(
            &mut canvas,
            renderer.surface.as_ref().unwrap(),
            x + (524 - lp.width) / 2,
            y + 266 - lp.height,
        );
    }

    canvas.save_png(path);
}

fn render_gif_frames(renderer: &mut Renderer, dir: &Path) {
    let w = 680;
    let h = 300;
    let mut state = OverlayState::new(Config {
        theme: ThemeId::Obsidian,
        display_mode: DisplayMode::Pet,
        ..Config::default()
    });
    // Anchor the Milk Frog solidly at the bottom-right corner (never moves!)
    let anchor_screen_x = 500;
    let anchor_screen_y = 282;

    for frame in 0..48 {
        let t = frame as f32 / 47.0;
        // Simulated real cursor sweeping across the left/top area of the desktop
        let cx = 190.0 + (t * std::f32::consts::PI * 2.0).cos() * 135.0;
        let cy = 140.0 + (t * std::f32::consts::PI * 4.0).sin() * 92.0;
        let nx = (cx / w as f32) * 2.0 - 1.0;
        let ny = (cy / h as f32) * 2.0 - 1.0;

        if frame < 24 || frame >= 38 {
            state.pet.set_mouse_normalized(nx, ny);
        }

        match frame {
            4 => state.on_mouse_button(0, true),
            7 => state.on_mouse_button(0, false),
            12 => state.on_key_down(0x57, false), // W
            16 => state.on_key_up(0x57),
            18 => state.on_mouse_button(1, true),
            21 => state.on_mouse_button(1, false),
            25 => {
                state.on_key_down(0xA2, false);
                state.on_key_down(0x53, false); // Ctrl+S
            }
            29 => {
                state.on_key_up(0x53);
                state.on_key_up(0xA2);
            }
            32 => {
                state.on_key_down(0x0D, false); // Enter
                state.on_key_up(0x0D);
            }
            35 => {
                state.on_key_down(0x0D, false); // Enter x2
                state.on_key_up(0x0D);
            }
            _ => {}
        }

        state.tick(55.0);
        let mut canvas = Surface::new(w, h).unwrap();
        fill_round_rect_gradient(
            canvas.graphics,
            0.0,
            0.0,
            w as f32,
            h as f32,
            0.0,
            0xFF17_1B2A,
            0xFF0E_111B,
        );
        // Subtle dashed pad label & moving cursor on desktop
        draw_label(
            canvas.graphics,
            "Desktop Cursor",
            28.0,
            20.0,
            180.0,
            20.0,
            11.0,
            0x55CB_D5E1,
            false,
        );
        draw_cursor(canvas.graphics, cx, cy, 1.3);

        // Stationary Milk Frog pinned via its bottom-center anchor
        let l = renderer.render(&state, 0.90);
        blit_premul(
            &mut canvas,
            renderer.surface.as_ref().unwrap(),
            anchor_screen_x - l.anchor_x,
            anchor_screen_y - l.anchor_y,
        );

        let fp = dir.join(format!("frame_{frame:03}.png"));
        canvas.save_png(&fp);
    }
}

fn fill_backdrop_dark(canvas: &Surface) {
    let g = canvas.graphics;
    fill_round_rect_gradient(
        g,
        0.0,
        0.0,
        canvas.width as f32,
        canvas.height as f32,
        0.0,
        0xFF17_1E33,
        0xFF0A_0D16,
    );
    unsafe {
        for (cx, cy, max_r, r, gr, b, peak_a) in [
            (860.0_f32, 260.0_f32, 420.0_f32, 255u32, 206u32, 38u32, 28.0_f32),
            (220.0_f32, 160.0_f32, 420.0_f32, 107u32, 184u32, 72u32, 22.0_f32),
            (600.0_f32, 60.0_f32, 360.0_f32, 99u32, 132u32, 255u32, 20.0_f32),
        ] {
            let steps = 16;
            for i in (1..=steps).rev() {
                let t = i as f32 / steps as f32;
                let rad = max_r * t;
                let a = ((1.0 - t) * (1.0 - t) * (peak_a / 4.0)).round() as u32;
                if a == 0 {
                    continue;
                }
                let col = (a << 24) | (r << 16) | (gr << 8) | b;
                let mut br: *mut GpSolidFill = null_mut();
                GdipCreateSolidFill(col, &mut br);
                GdipFillEllipse(g, br as *mut GpBrush, cx - rad, cy - rad, rad * 2.0, rad * 2.0);
                GdipDeleteBrush(br as *mut GpBrush);
            }
        }
    }
}

fn draw_cursor(g: *mut GpGraphics, x: f32, y: f32, s: f32) {
    let pts = [
        (0.0, 0.0),
        (0.0, 20.0),
        (4.8, 15.6),
        (8.4, 22.8),
        (11.4, 21.3),
        (7.8, 14.1),
        (14.2, 14.1),
    ];
    unsafe {
        let mut path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        for i in 0..pts.len() {
            let (x1, y1) = pts[i];
            let (x2, y2) = pts[(i + 1) % pts.len()];
            GdipAddPathLine(path, x + x1 * s, y + y1 * s, x + x2 * s, y + y2 * s);
        }
        GdipClosePathFigure(path);
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(0xFFFF_FFFF, &mut brush);
        GdipFillPath(g, brush as *mut GpBrush, path);
        GdipDeleteBrush(brush as *mut GpBrush);

        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(0xFF0F_172A, 1.5 * s, UnitPixel, &mut pen);
        GdipDrawPath(g, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_label(
    g: *mut GpGraphics,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    px: f32,
    argb: u32,
    center: bool,
) {
    let wide = to_wide(text);
    let fam_name = if text.chars().any(|c| c as u32 > 0x2E7F) {
        to_wide("Microsoft YaHei UI")
    } else {
        to_wide("Segoe UI")
    };
    unsafe {
        let mut fam: *mut GpFontFamily = null_mut();
        GdipCreateFontFamilyFromName(fam_name.as_ptr(), null_mut(), &mut fam);
        let mut font: *mut GpFont = null_mut();
        GdipCreateFont(fam, px, FontStyleBold, UnitPixel, &mut font);
        let mut fmt: *mut GpStringFormat = null_mut();
        GdipCreateStringFormat(0, 0, &mut fmt);
        GdipSetStringFormatAlign(
            fmt,
            if center {
                StringAlignmentCenter
            } else {
                StringAlignmentNear
            },
        );
        GdipSetStringFormatLineAlign(fmt, StringAlignmentNear);
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(argb, &mut brush);
        let rect = RectF { X: x, Y: y, Width: w, Height: h };
        GdipDrawString(
            g,
            wide.as_ptr(),
            (wide.len() - 1) as i32,
            font,
            &rect,
            fmt,
            brush as *const GpBrush,
        );
        GdipDeleteBrush(brush as *mut GpBrush);
        GdipDeleteStringFormat(fmt);
        GdipDeleteFont(font);
        GdipDeleteFontFamily(fam);
    }
}

fn blit_premul(dst: &mut Surface, src: &Surface, dx: i32, dy: i32) {
    let dw = dst.width;
    let dh = dst.height;
    let sw = src.width;
    let sh = src.height;
    let sp = src.pixels();
    let dp = dst.pixels_mut();

    for sy in 0..sh {
        let ty = dy + sy;
        if ty < 0 || ty >= dh {
            continue;
        }
        for sx in 0..sw {
            let tx = dx + sx;
            if tx < 0 || tx >= dw {
                continue;
            }
            let si = ((sy * sw + sx) * 4) as usize;
            let sa = sp[si + 3] as u32;
            if sa == 0 {
                continue;
            }
            let di = ((ty * dw + tx) * 4) as usize;
            let inv = 255 - sa;
            for c in 0..4 {
                dp[di + c] =
                    (sp[si + c] as u32 + (dp[di + c] as u32 * inv + 127) / 255).min(255) as u8;
            }
        }
    }
}
