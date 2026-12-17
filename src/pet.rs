use std::f32::consts::PI;
use std::ptr::null_mut;

use windows_sys::Win32::Graphics::GdiPlus::{
    FillModeAlternate, GdipAddPathBezier, GdipAddPathClosedCurve, GdipAddPathEllipse,
    GdipClosePathFigure, GdipCreateLineBrush, GdipCreateLineBrushFromRect, GdipCreatePath,
    GdipCreatePathGradientFromPath, GdipCreatePen1, GdipCreateSolidFill, GdipDeleteBrush,
    GdipDeletePath, GdipDeletePen, GdipDrawArc, GdipDrawEllipse, GdipDrawImageRect, GdipDrawLine,
    GdipDrawPath, GdipDrawString, GdipFillEllipse, GdipFillPath, GdipFillPolygon,
    GdipRestoreGraphics, GdipRotateWorldTransform, GdipSaveGraphics, GdipScaleWorldTransform,
    GdipSetInterpolationMode, GdipSetLinePresetBlend, GdipSetPathGradientCenterPoint,
    GdipSetPathGradientFocusScales, GdipSetPathGradientPresetBlend, GdipSetPenEndCap,
    GdipSetPenLineJoin, GdipSetPenStartCap, GdipTranslateWorldTransform, GpBrush, GpFont,
    GpGraphics, GpLineGradient, GpPath, GpPathGradient, GpPen, GpSolidFill, GpStringFormat,
    InterpolationModeHighQualityBicubic, LineCapRound, LineJoinRound, LinearGradientModeVertical,
    MatrixOrderPrepend, PointF, RectF, UnitPixel, WrapModeTileFlipXY,
};

use crate::keys::MINI_KEYBOARD_ROWS;
use crate::renderer::{fill_round_rect, fill_round_rect_gradient, stroke_round_rect, to_wide};
use crate::skins::{LoadedSkin, SkinPose};
use crate::state::{OverlayState, PetState, BOUNCE_MS, PAW_TAP_MS};
use crate::theme::{Color, Theme};

pub const PET_LOGICAL_W: f32 = 296.0;
pub const PET_LOGICAL_H: f32 = 186.0;
/// Distance from the top of the pet logical stage to the bottom baseline of the desk.
pub const PET_ORIGIN_Y: f32 = 104.0;
pub const PET_DESK_BOTTOM_Y: f32 = 178.0;

// Desk geometry in pet logical coordinates (origin `(0, 0)` near chest/desk center)
const FROG_CX: f32 = -10.0;
const DESK_X: f32 = -132.0;
const DESK_Y: f32 = 22.0;
const DESK_W: f32 = 264.0;
const DESK_H: f32 = 52.0;

const KB_X: f32 = -118.0;
const KB_Y: f32 = 27.5;
const KB_W: f32 = 152.0;
const KB_H: f32 = 41.0;

const PAD_X: f32 = 46.0;
const PAD_Y: f32 = 26.5;
const PAD_W: f32 = 74.0;
const PAD_H: f32 = 43.0;

const MOUSE_W: f32 = 24.0;
const MOUSE_H: f32 = 28.5;

// Milk Frog (奶蛙) soft 3D clay-style palette matching the uploaded reference turnaround
const FROG_HIGHLIGHT: u32 = 0xFFFF_F375;
const FROG_MID: u32 = 0xFFFF_DF38;
const FROG_WARM: u32 = 0xFFFF_C621;
const FROG_SHADOW: u32 = 0xFFF5_AA14;
const FROG_RIM: u32 = 0x48C2_7808;

const BELLY_LIGHT: u32 = 0xFFFF_F5E2;
const BELLY_MID: u32 = 0xFFF2_DFC6;
const BELLY_SHADOW: u32 = 0xFFD9_BEA0;

const EYE_LIGHT: u32 = 0xFF9C_E36D;
const EYE_MID: u32 = 0xFF6B_B848;
const EYE_DARK: u32 = 0xFF47_862D;
const EYE_RIM: u32 = 0xBB3A_6B24;
const PUPIL_BLACK: u32 = 0xFF0A_0C0D;

const MOUTH_DARK: u32 = 0xFF28_1A0D;
const HAND_BROWN_MID: u32 = 0xFF56_4024;
const HAND_BROWN_DARK: u32 = 0xFF33_2413;
const SPARKLE_GOLD: u32 = 0xFFFF_DC52;

#[allow(clippy::too_many_arguments)]
pub fn draw_pet(
    g: *mut GpGraphics,
    state: &OverlayState,
    theme: &Theme,
    custom_skin: Option<&LoadedSkin>,
    center_x: f32,
    origin_y: f32,
    scale: f32,
    font_zzz: *mut GpFont,
    fmt_center: *mut GpStringFormat,
) {
    let pet = &state.pet;
    let paused = state.paused;

    let breath_speed = if paused { 0.0017 } else { 0.0029 };
    let breath = (pet.time_ms * breath_speed).sin();

    let bounce_t = (pet.bounce_ms / BOUNCE_MS).clamp(0.0, 1.0);
    let bounce_wave = (bounce_t * PI).sin();
    let squash_x = 1.0 + bounce_wave * 0.032 + breath * 0.012;
    let squash_y = 1.0 - bounce_wave * 0.030 - breath * 0.015;

    unsafe {
        let mut saved = 0u32;
        GdipSaveGraphics(g, &mut saved);
        GdipTranslateWorldTransform(g, center_x, origin_y, MatrixOrderPrepend);
        GdipScaleWorldTransform(g, scale, scale, MatrixOrderPrepend);

        if let Some(skin) = custom_skin {
            draw_custom_skin(g, state, theme, skin, squash_x, squash_y, breath);
        } else {
            draw_milk_frog_scene(g, state, theme, squash_x, squash_y, breath);
        }

        draw_sparkles(g, pet, theme);

        if paused {
            draw_zzz(g, pet.time_ms, font_zzz, fmt_center);
        }

        GdipRestoreGraphics(g, saved);
    }
}

unsafe fn draw_custom_skin(
    g: *mut GpGraphics,
    state: &OverlayState,
    theme: &Theme,
    skin: &LoadedSkin,
    squash_x: f32,
    squash_y: f32,
    breath: f32,
) {
    let pet = &state.pet;
    let left_active = pet.left_paw_ms > 0.0 || pet.left_held;
    let right_active = pet.right_paw_ms > 0.0
        || pet.right_held
        || pet.mouse_left_down
        || pet.mouse_right_down;
    let pose = if state.paused {
        SkinPose::Sleep
    } else if pet.happy_ms > 0.0 {
        SkinPose::Happy
    } else if left_active && right_active {
        SkinPose::Both
    } else if left_active {
        SkinPose::Left
    } else if right_active {
        SkinPose::Right
    } else {
        SkinPose::Idle
    };

    let img = skin.image_for(pose);
    let max_w = 220.0_f32;
    let max_h = 156.0_f32;
    let aspect = img.width as f32 / img.height.max(1) as f32;
    let (dw, dh) = if aspect >= max_w / max_h {
        (max_w, max_w / aspect)
    } else {
        (max_h * aspect, max_h)
    };

    fill_soft_ellipse_shadow(g, 0.0, 68.0, dw * 0.42, 9.0, theme.shadow.with_alpha_mul(0.5));

    let mut saved = 0u32;
    GdipSaveGraphics(g, &mut saved);
    GdipTranslateWorldTransform(g, 0.0, 72.0 + breath * 1.0, MatrixOrderPrepend);
    GdipScaleWorldTransform(g, squash_x, squash_y, MatrixOrderPrepend);
    GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
    GdipDrawImageRect(g, img.ptr, -dw * 0.5, -dh, dw, dh);
    GdipRestoreGraphics(g, saved);
}

unsafe fn draw_milk_frog_scene(
    g: *mut GpGraphics,
    state: &OverlayState,
    theme: &Theme,
    squash_x: f32,
    squash_y: f32,
    breath: f32,
) {
    let pet = &state.pet;
    let paused = state.paused;

    // 1. Soft multi-layer ambient shadow underneath the floating desk
    for (sp, oy, w) in [(14.0, 8.0, 0.14), (8.0, 5.0, 0.24), (3.0, 2.5, 0.36)] {
        fill_round_rect(
            g,
            DESK_X - sp * 0.5,
            DESK_Y + oy,
            DESK_W + sp,
            DESK_H + 5.0 + sp * 0.35,
            13.0 + sp * 0.3,
            theme.shadow.with_alpha_mul(w),
        );
    }

    // 2. Milk Frog torso & narrow-dome pear head (behind desk)
    let sleep_sink = if paused { 6.0 } else { 0.0 };
    let body_sy = if paused { squash_y * 0.94 } else { squash_y };
    let body_sx = if paused { squash_x * 1.04 } else { squash_x };
    let head_lean_x = if paused {
        0.0
    } else {
        (pet.mouse_nx * 2.2) * (1.0 - pet.right_on_kb * 0.6)
    };

    {
        let mut s = 0u32;
        GdipSaveGraphics(g, &mut s);
        GdipTranslateWorldTransform(g, FROG_CX + head_lean_x, 30.0 + sleep_sink, MatrixOrderPrepend);
        GdipScaleWorldTransform(g, body_sx, body_sy, MatrixOrderPrepend);
        GdipTranslateWorldTransform(g, 0.0, -30.0, MatrixOrderPrepend);

        // Distinctive smooth pear / teardrop silhouette (narrow rounded dome head -> sloped neck -> plump belly)
        let body_pts = [
            PointF { X: 0.0, Y: -86.0 },   // smooth rounded crown
            PointF { X: 18.5, Y: -79.5 },  // upper right head
            PointF { X: 26.5, Y: -62.5 },  // right eye-line
            PointF { X: 32.0, Y: -41.0 },  // sloped neck
            PointF { X: 53.0, Y: -17.0 },  // wide sloping shoulder
            PointF { X: 64.5, Y: 10.0 },   // plump lower side
            PointF { X: 61.5, Y: 36.0 },   // tucked behind desk
            PointF { X: 0.0, Y: 42.0 },    // bottom center
            PointF { X: -61.5, Y: 36.0 },  // left lower
            PointF { X: -64.5, Y: 10.0 },  // left plump side
            PointF { X: -53.0, Y: -17.0 }, // left sloping shoulder
            PointF { X: -32.0, Y: -41.0 }, // left sloped neck
            PointF { X: -26.5, Y: -62.5 }, // left eye-line
            PointF { X: -18.5, Y: -79.5 }, // upper left head
        ];
        let mut body_path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut body_path);
        GdipAddPathClosedCurve(body_path, body_pts.as_ptr(), body_pts.len() as i32);
        GdipClosePathFigure(body_path);

        // Soft 3D clay PathGradient fill (bright sunny lemon crown, warm mango-gold perimeter)
        fill_path_radial(
            g,
            body_path,
            -4.0,
            -56.0,
            0.38,
            0.40,
            &[FROG_SHADOW, FROG_WARM, FROG_MID, FROG_HIGHLIGHT],
            &[0.0, 0.25, 0.65, 1.0],
        );

        // Warm vertical shading toward lower belly/sides while keeping the dome head bright lemon-yellow
        fill_path_vertical_tint(g, body_path, -68.0, -88.0, 136.0, 132.0, 0x38FF_FFD4, 0x72C2_6000);

        // Soft top-left crown highlight oval for squishy silicone sheen
        fill_soft_glow_ellipse(g, -4.0, -75.0, 15.0, 6.5, 0x62FF_FFE0);

        // Delicate low-alpha warm edge contour so the frog remains crisp on white wallpapers
        let rim_pen = make_round_pen(FROG_RIM, 1.3);
        GdipDrawPath(g, rim_pen, body_path);
        GdipDeletePen(rim_pen);
        GdipDeletePath(body_path);

        // Large soft round cream belly (sitting centrally on the plump torso)
        fill_soft_glow_ellipse(g, 0.0, 22.0, 47.0, 40.0, 0x3CB5_6204); // gentle contact shadow
        let mut belly_path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut belly_path);
        GdipAddPathEllipse(belly_path, -42.0, -18.0, 84.0, 74.0);
        fill_path_radial(
            g,
            belly_path,
            -4.0,
            2.0,
            0.30,
            0.30,
            &[BELLY_SHADOW, BELLY_MID, BELLY_LIGHT],
            &[0.0, 0.45, 1.0],
        );
        GdipDeletePath(belly_path);

        // Subtle warm ambient shadow right beneath the deadpan mouth/chin
        fill_soft_glow_ellipse(g, 0.0, -40.5, 14.0, 3.8, 0x45B5_5E05);

        // Iconic deadpan flat-curved frog mouth (subtle tiny expression change when happy/typing)
        if paused {
            draw_arc_round(g, -8.0, -46.5, 16.0, 3.6, 15.0, 150.0, MOUTH_DARK, 1.8);
        } else if pet.happy_ms > 0.0 {
            draw_arc_round(g, -11.5, -49.5, 23.0, 7.5, 14.0, 152.0, MOUTH_DARK, 2.0);
        } else {
            draw_arc_round(g, -10.5, -48.0, 21.0, 4.8, 12.0, 156.0, MOUTH_DARK, 1.9);
        }

        // Iconic wide-set bulging bright lime-green frog eyes
        let lid = pet.eyelid_closed(paused);
        for sign in [-1.0_f32, 1.0_f32] {
            let ex = sign * 15.5;
            let ey = -61.5;
            let ew = 13.0;
            let eh = 15.8;

            // Soft recessed warm-orange eye socket shadow
            fill_soft_glow_ellipse(g, ex, ey + 1.2, ew * 0.78, eh * 0.72, 0x62A8_5804);

            // Slight outward tilt matching the curved narrow dome head
            let mut es = 0u32;
            GdipSaveGraphics(g, &mut es);
            GdipTranslateWorldTransform(g, ex, ey, MatrixOrderPrepend);
            GdipRotateWorldTransform(g, sign * -7.0, MatrixOrderPrepend);

            // Bulging green eyeball with 3D radial shading
            let mut ep: *mut GpPath = null_mut();
            GdipCreatePath(FillModeAlternate, &mut ep);
            GdipAddPathEllipse(ep, -ew * 0.5, -eh * 0.5, ew, eh);
            fill_path_radial(
                g,
                ep,
                -1.8,
                -2.6,
                0.20,
                0.20,
                &[EYE_DARK, EYE_MID, EYE_LIGHT],
                &[0.0, 0.50, 1.0],
            );
            let epen = make_round_pen(EYE_RIM, 1.1);
            GdipDrawPath(g, epen, ep);
            GdipDeletePen(epen);

            // Big glossy jet-black pupil tracking the cursor
            let ox = (pet.look_x * 2.1).clamp(-2.2, 2.2);
            let oy = (pet.look_y * 2.2).clamp(-2.3, 2.3);
            let pw = 7.8;
            let ph = 9.8;
            fill_solid_ellipse(g, -pw * 0.5 + ox, -ph * 0.5 + oy, pw, ph, PUPIL_BLACK);

            // Crisp soft white studio catchlight + tiny secondary glint
            fill_solid_ellipse(g, -pw * 0.28 + ox * 0.75, -ph * 0.30 + oy * 0.75, 2.5, 2.5, 0xF0FF_FFFF);
            fill_solid_ellipse(g, pw * 0.14 + ox * 0.75, ph * 0.18 + oy * 0.75, 1.1, 1.1, 0xAAFF_FFFF);

            // Smooth golden-yellow eyelid sliding down on blink / sleep
            if lid > 0.08 {
                let lid_h = eh * lid.clamp(0.0, 1.0);
                fill_round_rect_gradient(
                    g,
                    -ew * 0.56,
                    -eh * 0.56,
                    ew * 1.12,
                    lid_h + 1.5,
                    ew * 0.54,
                    0xFFFF_E44A,
                    0xFFF0_A614,
                );
                let seam_y = -eh * 0.5 + lid_h - 1.0;
                if paused {
                    draw_arc_round(g, -ew * 0.44, seam_y - 3.5, ew * 0.88, 5.2, 18.0, 144.0, MOUTH_DARK, 1.6);
                } else {
                    draw_line_round(g, -ew * 0.42, seam_y, ew * 0.42, seam_y, 0xAA4A_2E0A, 1.4);
                }
            }

            GdipDeletePath(ep);
            GdipRestoreGraphics(g, es);
        }

        // Subtle warm cast shadow where the belly meets the top edge of the desk
        fill_soft_glow_ellipse(g, 0.0, 23.0, 62.0, 5.0, 0x506B_3A02);

        GdipRestoreGraphics(g, s);
    }

    // 3. Clack-Clack-style desk: full 60% glowing mechanical keyboard + mousepad + movable virtual mouse
    let (mouse_cx, mouse_cy) = compute_virtual_mouse_pos(pet);
    draw_desk_with_kb_and_mouse(g, state, theme, mouse_cx, mouse_cy);

    // 4. Compute exact target coordinates for left and right brown-tipped frog hands
    // Shoulders sit slightly inside the sloping torso so arms merge seamlessly with no cuff!
    let l_shoulder = PointF {
        X: FROG_CX + head_lean_x - 42.0 * body_sx,
        Y: -8.0 + sleep_sink + breath * 0.8,
    };
    let r_shoulder = PointF {
        X: FROG_CX + head_lean_x + 42.0 * body_sx,
        Y: -8.0 + sleep_sink + breath * 0.8,
    };

    // Left hand (viewer's left) -> reaches to the pressed key on the keyboard
    let (l_lift, l_squash) = paw_tap_profile(pet.left_paw_ms, pet.left_held, paused);
    let l_hand = PointF {
        X: KB_X + pet.left_kx * KB_W,
        Y: KB_Y + pet.left_ky * KB_H + l_lift + if paused { 1.0 } else { 0.0 },
    };
    let l_elbow = PointF {
        X: (l_shoulder.X * 0.62 + l_hand.X * 0.38) - 20.0,
        Y: (l_shoulder.Y + l_hand.Y) * 0.5 + 10.0 + l_lift * 0.25,
    };
    draw_frog_arm_and_hand(g, l_shoulder, l_elbow, l_hand, l_squash, true, l_lift < -5.0);

    // Right hand (viewer's right) -> blends smoothly between moving the virtual mouse (0) & keyboard (1)
    let r_kb_pos = PointF {
        X: KB_X + pet.right_kx * KB_W,
        Y: KB_Y + pet.right_ky * KB_H,
    };
    let click_press = if pet.mouse_left_down || pet.mouse_right_down || pet.mouse_mid_down {
        1.6
    } else {
        0.0
    };
    // Cup the rear/palm of the virtual mouse so the glowing LMB/RMB buttons at the front remain clearly visible
    let r_mouse_pos = PointF {
        X: mouse_cx,
        Y: mouse_cy + 4.5 + click_press,
    };
    let b = pet.right_on_kb.clamp(0.0, 1.0);
    let arc_hop = (b * PI).sin() * -11.0;
    let (r_lift, r_squash) = if b > 0.35 {
        paw_tap_profile(pet.right_paw_ms, pet.right_held, paused)
    } else {
        (0.0, if click_press > 0.0 { 1.08 } else { 1.0 })
    };
    let r_hand = PointF {
        X: r_mouse_pos.X * (1.0 - b) + r_kb_pos.X * b,
        Y: r_mouse_pos.Y * (1.0 - b) + r_kb_pos.Y * b + arc_hop + r_lift * b,
    };
    let r_elbow = PointF {
        X: (r_shoulder.X * 0.60 + r_hand.X * 0.40) + 22.0 * (1.0 - b * 0.45),
        Y: (r_shoulder.Y + r_hand.Y) * 0.5 + 10.0 + (arc_hop + r_lift * b) * 0.25,
    };
    draw_frog_arm_and_hand(
        g,
        r_shoulder,
        r_elbow,
        r_hand,
        r_squash,
        false,
        b > 0.35 && r_lift < -5.0,
    );
}

fn paw_tap_profile(tap_ms: f32, held: bool, paused: bool) -> (f32, f32) {
    if paused {
        return (1.5, 1.0);
    }
    if tap_ms > 100.0 {
        let u = (tap_ms - 100.0) / (PAW_TAP_MS - 100.0);
        (-10.5 * u.sin().max(0.45), 0.94)
    } else if tap_ms > 0.0 {
        let d = (tap_ms / 100.0).clamp(0.0, 1.0);
        (3.2 * d, 1.0 + 0.14 * d)
    } else if held {
        (2.4, 1.08)
    } else {
        (-1.2, 1.0)
    }
}

fn compute_virtual_mouse_pos(pet: &PetState) -> (f32, f32) {
    let min_x = PAD_X + MOUSE_W * 0.5 + 6.0;
    let max_x = PAD_X + PAD_W - MOUSE_W * 0.5 - 6.0;
    let min_y = PAD_Y + MOUSE_H * 0.5 + 3.0;
    let max_y = PAD_Y + PAD_H - MOUSE_H * 0.5 - 4.0;
    let tx = (pet.mouse_nx.clamp(-1.0, 1.0) + 1.0) * 0.5;
    let ty = (pet.mouse_ny.clamp(-1.0, 1.0) + 1.0) * 0.5;
    (min_x + (max_x - min_x) * tx, min_y + (max_y - min_y) * ty)
}

unsafe fn draw_desk_with_kb_and_mouse(
    g: *mut GpGraphics,
    state: &OverlayState,
    theme: &Theme,
    mouse_cx: f32,
    mouse_cy: f32,
) {
    let pet = &state.pet;

    // 3D bottom lip of floating desk
    fill_round_rect(g, DESK_X, DESK_Y + 5.5, DESK_W, DESK_H, 13.0, theme.key_bevel.with_alpha(248).0);
    // Main desk slab
    fill_round_rect(g, DESK_X, DESK_Y, DESK_W, DESK_H, 13.0, theme.dock_bg.with_alpha(248).0);
    stroke_round_rect(
        g,
        DESK_X + 0.5,
        DESK_Y + 0.5,
        DESK_W - 1.0,
        DESK_H - 1.0,
        12.5,
        theme.dock_border.0,
        1.2,
    );

    // --- Left: Full 5-row 60% mechanical keyboard (each pressed key lights up individually) ---
    fill_round_rect(g, KB_X, KB_Y + 1.5, KB_W, KB_H, 6.0, theme.shadow.with_alpha_mul(0.35));
    fill_round_rect(g, KB_X, KB_Y, KB_W, KB_H, 6.0, theme.key_bevel.with_alpha(240).0);
    stroke_round_rect(g, KB_X + 0.4, KB_Y + 0.4, KB_W - 0.8, KB_H - 0.8, 5.6, theme.key_border.with_alpha_mul(0.75), 0.9);

    let pad_x = 3.5_f32;
    let pad_y = 3.2_f32;
    let gap = 1.6_f32;
    let inner_w = KB_W - pad_x * 2.0;
    let inner_h = KB_H - pad_y * 2.0;
    let unit = (inner_w - 14.0 * gap) / 15.0;
    let key_h = (inner_h - 4.0 * gap) / 5.0;

    for (ri, row) in MINI_KEYBOARD_ROWS.iter().enumerate() {
        let ry = KB_Y + pad_y + ri as f32 * (key_h + gap);
        let mut rx = KB_X + pad_x;
        for (ki, kdef) in row.iter().enumerate() {
            let mut kw = kdef.units * unit + (kdef.units - 1.0).max(0.0) * gap;
            if ki + 1 == row.len() {
                kw = (KB_X + pad_x + inner_w - rx).max(kw);
            }
            let glow = mini_key_glow(state, kdef.vk);
            let base = if kdef.is_mod {
                theme.mod_top
            } else {
                theme.key_top
            };
            let col = base.lerp(theme.accent_top, glow).0;
            fill_round_rect(g, rx, ry + glow * 0.7, kw, key_h - glow * 0.4, 1.6, col);
            rx += kw + gap;
        }
    }

    // --- Right: Stitched mousepad ---
    fill_round_rect(g, PAD_X, PAD_Y, PAD_W, PAD_H, 8.5, theme.key_bevel.with_alpha(205).0);
    stroke_round_rect(
        g,
        PAD_X + 0.5,
        PAD_Y + 0.5,
        PAD_W - 1.0,
        PAD_H - 1.0,
        8.0,
        theme.dock_border.with_alpha_mul(0.85),
        1.0,
    );
    stroke_round_rect(
        g,
        PAD_X + 2.8,
        PAD_Y + 2.8,
        PAD_W - 5.6,
        PAD_H - 5.6,
        6.0,
        theme.dock_border.with_alpha_mul(0.32),
        0.7,
    );

    // Subtle curved mouse cable connecting front of mousepad to the movable virtual mouse
    let anchor_x = PAD_X + PAD_W * 0.5;
    let anchor_y = DESK_Y + 1.0;
    let tip_x = mouse_cx;
    let tip_y = mouse_cy - MOUSE_H * 0.5 + 1.5;
    let mut cable: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut cable);
    GdipAddPathBezier(
        cable,
        anchor_x,
        anchor_y,
        anchor_x,
        anchor_y - 4.0,
        tip_x,
        (anchor_y + tip_y) * 0.5 - 2.0,
        tip_x,
        tip_y,
    );
    let cpen = make_round_pen(theme.plus_text.with_alpha_mul(0.55), 1.5);
    GdipDrawPath(g, cpen, cable);
    GdipDeletePen(cpen);
    GdipDeletePath(cable);

    // --- Movable ergonomic virtual mouse ---
    let mx = mouse_cx - MOUSE_W * 0.5;
    let my = mouse_cy - MOUSE_H * 0.5;
    let mr = MOUSE_W * 0.48;

    // Soft drop shadow beneath mouse
    fill_round_rect(g, mx + 1.0, my + 2.5, MOUSE_W, MOUSE_H, mr, theme.shadow.with_alpha_mul(0.42));

    // Outer mouse shell
    fill_round_rect_gradient(g, mx, my, MOUSE_W, MOUSE_H, mr, theme.key_top.0, theme.key_bottom.0);

    // Left mouse button highlight (top-left half)
    if pet.mouse_left_glow > 0.02 {
        let col = theme.accent_top.with_alpha_mul(pet.mouse_left_glow * 0.92);
        fill_round_rect(
            g,
            mx + 1.2,
            my + 1.2,
            MOUSE_W * 0.5 - 1.6,
            MOUSE_H * 0.44,
            mr * 0.65,
            col,
        );
    }

    // Right mouse button highlight (top-right half)
    if pet.mouse_right_glow > 0.02 {
        let col = theme.accent_top.with_alpha_mul(pet.mouse_right_glow * 0.92);
        fill_round_rect(
            g,
            mouse_cx + 0.4,
            my + 1.2,
            MOUSE_W * 0.5 - 1.6,
            MOUSE_H * 0.44,
            mr * 0.65,
            col,
        );
    }

    // Button divider lines & crisp mouse rim
    let mid_y = my + MOUSE_H * 0.46;
    draw_line_round(g, mx + 1.2, mid_y, mx + MOUSE_W - 1.2, mid_y, theme.key_border.0, 0.9);
    draw_line_round(g, mouse_cx, my + 1.0, mouse_cx, mid_y, theme.key_border.0, 0.9);
    stroke_round_rect(g, mx + 0.4, my + 0.4, MOUSE_W - 0.8, MOUSE_H - 0.8, mr - 0.4, theme.key_border.0, 1.1);

    // Scroll wheel (lights up & nudges slightly on scroll)
    let wheel_col = theme
        .key_bevel
        .lerp(theme.accent_top, pet.mouse_mid_glow)
        .0;
    let wy = my + 3.8 + pet.wheel_offset * 1.4;
    fill_round_rect(g, mouse_cx - 1.9, wy, 3.8, 6.2, 1.8, wheel_col);
}

fn mini_key_glow(state: &OverlayState, vk: u32) -> f32 {
    let aliases: &[u32] = match vk {
        0xA0 => &[0xA0, 0x10],
        0xA2 => &[0xA2, 0x11],
        0xA4 => &[0xA4, 0x12],
        0x5B => &[0x5B, 0x5C],
        _ => &[vk],
    };
    let mut glow = 0.0_f32;
    for &code in aliases {
        if state.pressed_vks.contains(&code) {
            return 1.0;
        }
        if let Some(&g) = state.key_glow.get(&code) {
            glow = glow.max(g);
        }
    }
    glow
}

/// Draw a smooth, plump, tapered yellow arm that gradients naturally into Milk Frog's
/// signature dark olive-brown little frog hand at the tip.
unsafe fn draw_frog_arm_and_hand(
    g: *mut GpGraphics,
    p0: PointF,
    p1: PointF,
    p2: PointF,
    squash: f32,
    is_left: bool,
    lifted: bool,
) {
    const STEPS: usize = 12;
    let mut left_edge = Vec::with_capacity(STEPS + 1);
    let mut right_edge = Vec::with_capacity(STEPS + 1);
    let mut center_pts = Vec::with_capacity(STEPS + 1);

    for i in 0..=STEPS {
        let t = i as f32 / STEPS as f32;
        let inv = 1.0 - t;
        let x = inv * inv * p0.X + 2.0 * inv * t * p1.X + t * t * p2.X;
        let y = inv * inv * p0.Y + 2.0 * inv * t * p1.Y + t * t * p2.Y;
        let tx = 2.0 * inv * (p1.X - p0.X) + 2.0 * t * (p2.X - p1.X);
        let ty = 2.0 * inv * (p1.Y - p0.Y) + 2.0 * t * (p2.Y - p1.Y);
        let len = (tx * tx + ty * ty).sqrt().max(0.001);
        let nx = -ty / len;
        let ny = tx / len;

        // Taper smoothly from plump shoulder -> rounded forearm -> slim wrist
        let r = 13.0 * (1.0 - t) + 6.4 * t + (t * PI).sin() * 1.4;
        left_edge.push(PointF { X: x + nx * r, Y: y + ny * r });
        right_edge.push(PointF { X: x - nx * r, Y: y - ny * r });
        center_pts.push(PointF { X: x, Y: y });
    }

    // Soft cast shadow on desk right beneath the hand
    let sh_alpha = if lifted { 0x22 } else { 0x46 };
    fill_soft_glow_ellipse(
        g,
        p2.X,
        p2.Y + if lifted { 7.5 } else { 3.5 },
        11.0,
        4.6,
        (sh_alpha << 24) | 0x0010_0A04,
    );

    // Subtle soft armpit occlusion crease tucked just beneath the shoulder merge
    let pit_x = p0.X + if is_left { 6.0 } else { -6.0 };
    fill_soft_glow_ellipse(g, pit_x, p0.Y + 11.0, 10.0, 8.0, 0x38B5_5E04);

    // Build a smooth capsule-ended tapered contour (rounded shoulder cap + rounded wrist cap)
    let r_start = 13.0_f32;
    let r_end = 6.4_f32;
    let mut poly = Vec::with_capacity((STEPS + 1) * 2 + 12);

    // Shoulder semicircular cap (from right_edge[0] around the back of p0 to left_edge[0])
    let a0_start = (right_edge[0].Y - p0.Y).atan2(right_edge[0].X - p0.X);
    let a0_end = a0_start - PI;
    for k in 1..6 {
        let f = k as f32 / 6.0;
        let a = a0_start + (a0_end - a0_start) * f;
        poly.push(PointF {
            X: p0.X + a.cos() * r_start,
            Y: p0.Y + a.sin() * r_start,
        });
    }
    poly.extend_from_slice(&left_edge);

    // Wrist semicircular cap (from left_edge[N] around p2 to right_edge[N])
    let a1_start = (left_edge[STEPS].Y - p2.Y).atan2(left_edge[STEPS].X - p2.X);
    let a1_end = a1_start - PI;
    for k in 1..4 {
        let f = k as f32 / 4.0;
        let a = a1_start + (a1_end - a1_start) * f;
        poly.push(PointF {
            X: p2.X + a.cos() * r_end,
            Y: p2.Y + a.sin() * r_end,
        });
    }
    for pt in right_edge.into_iter().rev() {
        poly.push(pt);
    }

    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathClosedCurve(path, poly.as_ptr(), poly.len() as i32);
    GdipClosePathFigure(path);

    // Multi-stop sunny yellow -> warm golden-amber -> dark olive-brown gradient
    let mut brush: *mut GpLineGradient = null_mut();
    GdipCreateLineBrush(&p0, &p2, FROG_WARM, HAND_BROWN_MID, WrapModeTileFlipXY, &mut brush);
    let cols = [0xFFFF_D22A_u32, 0xFFF7_B416, 0xFF8A_6726, HAND_BROWN_MID];
    let pos = [0.0_f32, 0.56, 0.80, 1.0];
    GdipSetLinePresetBlend(brush, cols.as_ptr(), pos.as_ptr(), cols.len() as i32);
    GdipFillPath(g, brush as *mut GpBrush, path);
    GdipDeleteBrush(brush as *mut GpBrush);

    // Single smooth continuous specular highlight along the upper yellow forearm (no choppy segments)
    let hx = if is_left { -3.2 } else { 3.2 };
    let mut hl: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut hl);
    GdipAddPathBezier(
        hl,
        center_pts[1].X + hx,
        center_pts[1].Y - 1.5,
        center_pts[3].X + hx,
        center_pts[3].Y - 1.5,
        center_pts[5].X + hx,
        center_pts[5].Y - 1.0,
        center_pts[7].X + hx * 0.7,
        center_pts[7].Y - 0.5,
    );
    let hpen = make_round_pen(0x3EFF_FFCC, 4.2);
    GdipDrawPath(g, hpen, hl);
    GdipDeletePen(hpen);
    GdipDeletePath(hl);

    GdipDeletePath(path);

    // Soft seamless radial blend right over the shoulder joint so it dissolves into the yellow torso
    fill_soft_glow_ellipse(g, p0.X, p0.Y, 15.5, 14.5, 0xA8FF_D42E);

    // Cute dark olive-brown 3-fingered frog hand at the tip
    let dx = p2.X - p1.X;
    let dy = p2.Y - p1.Y;
    let angle = dy.atan2(dx).to_degrees() - 90.0;
    let mut hs = 0u32;
    GdipSaveGraphics(g, &mut hs);
    GdipTranslateWorldTransform(g, p2.X, p2.Y, MatrixOrderPrepend);
    GdipRotateWorldTransform(g, angle * 0.55, MatrixOrderPrepend);
    GdipScaleWorldTransform(g, squash, 1.0 / squash.sqrt(), MatrixOrderPrepend);

    // Three tiny stubby dark olive-brown frog fingers
    for (fx, fy, fr) in [(-4.8_f32, 4.4_f32, -22.0_f32), (0.0, 5.8, 0.0), (4.8, 4.4, 22.0)] {
        let mut fs = 0u32;
        GdipSaveGraphics(g, &mut fs);
        GdipTranslateWorldTransform(g, fx, fy, MatrixOrderPrepend);
        GdipRotateWorldTransform(g, fr, MatrixOrderPrepend);
        fill_solid_ellipse(g, -2.3, -3.2, 4.6, 6.6, HAND_BROWN_DARK);
        GdipRestoreGraphics(g, fs);
    }
    // Palm with soft olive-brown radial shading
    let mut hp: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut hp);
    GdipAddPathEllipse(hp, -7.8, -5.8, 15.6, 12.0);
    fill_path_radial(
        g,
        hp,
        -1.5,
        -1.8,
        0.25,
        0.25,
        &[HAND_BROWN_DARK, HAND_BROWN_MID, 0xFF70_5429],
        &[0.0, 0.55, 1.0],
    );
    GdipDeletePath(hp);
    GdipRestoreGraphics(g, hs);
}

unsafe fn draw_sparkles(g: *mut GpGraphics, pet: &PetState, theme: &Theme) {
    for sp in &pet.sparkles {
        let t = (sp.life_ms / sp.max_life_ms).clamp(0.0, 1.0);
        let alpha = (1.0 - t) * (t * 5.0).min(1.0);
        if alpha <= 0.02 {
            continue;
        }
        let base_col = if sp.is_accent {
            theme.accent_top
        } else {
            Color(SPARKLE_GOLD)
        };
        let col = base_col.with_alpha_mul(alpha);
        let r = sp.size * (0.6 + 0.5 * (1.0 - t));
        let ri = r * 0.32;
        let pts = [
            PointF { X: sp.x, Y: sp.y - r },
            PointF { X: sp.x + ri, Y: sp.y - ri },
            PointF { X: sp.x + r, Y: sp.y },
            PointF { X: sp.x + ri, Y: sp.y + ri },
            PointF { X: sp.x, Y: sp.y + r },
            PointF { X: sp.x - ri, Y: sp.y + ri },
            PointF { X: sp.x - r, Y: sp.y },
            PointF { X: sp.x - ri, Y: sp.y - ri },
        ];
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(col, &mut brush);
        GdipFillPolygon(g, brush as *mut GpBrush, pts.as_ptr(), pts.len() as i32, FillModeAlternate);
        GdipDeleteBrush(brush as *mut GpBrush);
    }
}

unsafe fn draw_zzz(
    g: *mut GpGraphics,
    time_ms: f32,
    font_zzz: *mut GpFont,
    fmt_center: *mut GpStringFormat,
) {
    if font_zzz.is_null() {
        return;
    }
    let period = 2400.0_f32;
    let glyphs = ["z", "Z", "Z"];
    for (i, glyph) in glyphs.iter().enumerate() {
        let phase = ((time_ms + i as f32 * (period / 3.0)) % period) / period;
        let alpha = ((phase * 4.0).min(1.0) * (1.0 - phase)).clamp(0.0, 1.0);
        if alpha <= 0.03 {
            continue;
        }
        let x = 22.0 + phase * 32.0 + (phase * 6.0).sin() * 4.0;
        let y = -68.0 - phase * 28.0;
        let sc = 0.65 + phase * 0.55;
        let a = (alpha * 255.0).round() as u32;
        let wide = to_wide(glyph);

        let mut s = 0u32;
        GdipSaveGraphics(g, &mut s);
        GdipTranslateWorldTransform(g, x, y, MatrixOrderPrepend);
        GdipRotateWorldTransform(g, -10.0 + phase * 16.0, MatrixOrderPrepend);
        GdipScaleWorldTransform(g, sc, sc, MatrixOrderPrepend);

        let mut sh: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(((a * 170 / 255) << 24) | 0x001E_293B, &mut sh);
        let r_sh = RectF { X: -9.0, Y: -9.0, Width: 20.0, Height: 20.0 };
        GdipDrawString(g, wide.as_ptr(), 1, font_zzz, &r_sh, fmt_center, sh as *const GpBrush);
        GdipDeleteBrush(sh as *mut GpBrush);

        let mut br: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill((a << 24) | 0x00E0_F2FE, &mut br);
        let r = RectF { X: -10.0, Y: -10.0, Width: 20.0, Height: 20.0 };
        GdipDrawString(g, wide.as_ptr(), 1, font_zzz, &r, fmt_center, br as *const GpBrush);
        GdipDeleteBrush(br as *mut GpBrush);

        GdipRestoreGraphics(g, s);
    }
}

/// Draw Milk Frog's iconic yellow dome head with wide-set green eyes into a 32x32 tray icon.
pub fn draw_tray_frog_icon(g: *mut GpGraphics, paused: bool) {
    unsafe {
        let (top, bot) = if paused {
            (0xFF9C_A3AF, 0xFF6B_7280)
        } else {
            (FROG_HIGHLIGHT, FROG_WARM)
        };
        let pts = [
            PointF { X: 16.0, Y: 2.0 },
            PointF { X: 25.0, Y: 7.0 },
            PointF { X: 29.0, Y: 21.0 },
            PointF { X: 25.0, Y: 30.0 },
            PointF { X: 7.0, Y: 30.0 },
            PointF { X: 3.0, Y: 21.0 },
            PointF { X: 7.0, Y: 7.0 },
        ];
        let mut path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        GdipAddPathClosedCurve(path, pts.as_ptr(), pts.len() as i32);
        GdipClosePathFigure(path);
        let rect = RectF { X: 2.0, Y: 1.0, Width: 28.0, Height: 30.0 };
        let mut br: *mut GpLineGradient = null_mut();
        GdipCreateLineBrushFromRect(&rect, top, bot, LinearGradientModeVertical, WrapModeTileFlipXY, &mut br);
        GdipFillPath(g, br as *mut GpBrush, path);
        GdipDeleteBrush(br as *mut GpBrush);
        let pen = make_round_pen(0xBB8A_5204, 1.2);
        GdipDrawPath(g, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);

        if paused {
            draw_arc_round(g, 7.5, 12.0, 5.5, 3.0, 15.0, 150.0, MOUTH_DARK, 1.8);
            draw_arc_round(g, 19.0, 12.0, 5.5, 3.0, 15.0, 150.0, MOUTH_DARK, 1.8);
        } else {
            for ex in [10.0_f32, 22.0_f32] {
                fill_solid_ellipse(g, ex - 3.6, 8.8, 7.2, 8.2, EYE_MID);
                stroke_ellipse(g, ex - 3.6, 8.8, 7.2, 8.2, EYE_RIM, 0.9);
                fill_solid_ellipse(g, ex - 2.1, 10.6, 4.2, 4.8, PUPIL_BLACK);
                fill_solid_ellipse(g, ex - 1.4, 11.0, 1.4, 1.4, 0xFFFF_FFFF);
            }
        }
        draw_arc_round(g, 10.5, 19.5, 11.0, 3.0, 15.0, 150.0, MOUTH_DARK, 1.6);
    }
}

// --- Local GDI+ soft-shading helpers ---

#[allow(clippy::too_many_arguments)]
unsafe fn fill_path_radial(
    g: *mut GpGraphics,
    path: *mut GpPath,
    cx: f32,
    cy: f32,
    fx: f32,
    fy: f32,
    colors: &[u32],
    positions: &[f32],
) {
    let mut brush: *mut GpPathGradient = null_mut();
    if GdipCreatePathGradientFromPath(path, &mut brush) != 0 || brush.is_null() {
        return;
    }
    let center = PointF { X: cx, Y: cy };
    GdipSetPathGradientCenterPoint(brush, &center);
    GdipSetPathGradientFocusScales(brush, fx, fy);
    GdipSetPathGradientPresetBlend(
        brush,
        colors.as_ptr(),
        positions.as_ptr(),
        colors.len() as i32,
    );
    GdipFillPath(g, brush as *mut GpBrush, path);
    GdipDeleteBrush(brush as *mut GpBrush);
}

#[allow(clippy::too_many_arguments)]
unsafe fn fill_path_vertical_tint(
    g: *mut GpGraphics,
    path: *mut GpPath,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    top_argb: u32,
    bot_argb: u32,
) {
    let rect = RectF { X: x, Y: y, Width: w, Height: h };
    let mut brush: *mut GpLineGradient = null_mut();
    GdipCreateLineBrushFromRect(
        &rect,
        top_argb,
        bot_argb,
        LinearGradientModeVertical,
        WrapModeTileFlipXY,
        &mut brush,
    );
    GdipFillPath(g, brush as *mut GpBrush, path);
    GdipDeleteBrush(brush as *mut GpBrush);
}

unsafe fn fill_soft_glow_ellipse(g: *mut GpGraphics, cx: f32, cy: f32, rx: f32, ry: f32, argb: u32) {
    let mut path: *mut GpPath = null_mut();
    GdipCreatePath(FillModeAlternate, &mut path);
    GdipAddPathEllipse(path, cx - rx, cy - ry, rx * 2.0, ry * 2.0);
    let transparent = argb & 0x00FF_FFFF;
    fill_path_radial(g, path, cx, cy, 0.0, 0.0, &[transparent, argb], &[0.0, 1.0]);
    GdipDeletePath(path);
}

unsafe fn fill_soft_ellipse_shadow(g: *mut GpGraphics, cx: f32, cy: f32, rx: f32, ry: f32, argb: u32) {
    fill_soft_glow_ellipse(g, cx, cy, rx, ry, argb);
}

unsafe fn make_round_pen(argb: u32, width: f32) -> *mut GpPen {
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(argb, width, UnitPixel, &mut pen);
    GdipSetPenLineJoin(pen, LineJoinRound);
    GdipSetPenStartCap(pen, LineCapRound);
    GdipSetPenEndCap(pen, LineCapRound);
    pen
}

unsafe fn fill_solid_ellipse(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, argb: u32) {
    let mut brush: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(argb, &mut brush);
    GdipFillEllipse(g, brush as *mut GpBrush, x, y, w, h);
    GdipDeleteBrush(brush as *mut GpBrush);
}

unsafe fn stroke_ellipse(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    argb: u32,
    width: f32,
) {
    let pen = make_round_pen(argb, width);
    GdipDrawEllipse(g, pen, x, y, w, h);
    GdipDeletePen(pen);
}

#[allow(clippy::too_many_arguments)]
unsafe fn draw_arc_round(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    start: f32,
    sweep: f32,
    argb: u32,
    width: f32,
) {
    let pen = make_round_pen(argb, width);
    GdipDrawArc(g, pen, x, y, w, h, start, sweep);
    GdipDeletePen(pen);
}

unsafe fn draw_line_round(
    g: *mut GpGraphics,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    argb: u32,
    width: f32,
) {
    let pen = make_round_pen(argb, width);
    GdipDrawLine(g, pen, x1, y1, x2, y2);
    GdipDeletePen(pen);
}
