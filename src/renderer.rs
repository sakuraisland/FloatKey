use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::path::Path;
use std::ptr::{null, null_mut};

use windows_sys::core::GUID;
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows_sys::Win32::Graphics::GdiPlus::{
    FillModeAlternate, FontStyleBold, FontStyleRegular, GdipAddPathArc, GdipClosePathFigure,
    GdipCreateBitmapFromScan0, GdipCreateFont, GdipCreateFontFamilyFromName,
    GdipCreateHICONFromBitmap, GdipCreateLineBrushFromRect, GdipCreatePath, GdipCreatePen1,
    GdipCreateSolidFill, GdipCreateStringFormat, GdipDeleteBrush, GdipDeleteFont,
    GdipDeleteFontFamily, GdipDeleteGraphics, GdipDeletePath, GdipDeletePen,
    GdipDeleteStringFormat, GdipDisposeImage, GdipDrawLine, GdipDrawPath, GdipDrawString,
    GdipFillEllipse, GdipFillPath, GdipGetImageGraphicsContext, GdipGraphicsClear,
    GdipMeasureString, GdipSaveImageToFile, GdipSetPixelOffsetMode, GdipSetSmoothingMode,
    GdipSetStringFormatAlign, GdipSetStringFormatFlags, GdipSetStringFormatLineAlign,
    GdipSetTextRenderingHint, GdiplusShutdown, GdiplusStartup, GdiplusStartupInput, GpBitmap,
    GpBrush, GpFont, GpFontFamily, GpGraphics, GpImage, GpLineGradient, GpPath, GpPen,
    GpSolidFill, GpStringFormat, LinearGradientModeVertical, PixelOffsetModeHighQuality, RectF,
    SmoothingModeAntiAlias, StringAlignmentCenter, StringFormatFlagsNoWrap,
    TextRenderingHintAntiAliasGridFit, UnitPixel, WrapModeTileFlipXY,
};
use windows_sys::Win32::UI::WindowsAndMessaging::HICON;

use crate::config::{DisplayMode, Language};
use crate::keys::{CapKind, CapSpec, MINI_KEYBOARD_ROWS};
use crate::pet::{
    draw_pet, draw_tray_frog_icon, PET_DESK_BOTTOM_Y, PET_LOGICAL_H, PET_LOGICAL_W, PET_ORIGIN_Y,
};
use crate::skins::SkinCache;
use crate::state::{KeyToken, OverlayState};
use crate::theme::{Color, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderLayout {
    pub width: i32,
    pub height: i32,
    /// Bottom-center anchor of the primary subject inside the window so the Milk Frog stays
    /// rock-steady while keycap bubbles expand/shrink above its head.
    pub anchor_x: i32,
    pub anchor_y: i32,
}

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;

/// RAII guard for GDI+ process lifetime.
pub struct GdiPlusToken(usize);

impl GdiPlusToken {
    pub fn init() -> Result<Self, i32> {
        unsafe {
            let mut token: usize = 0;
            let mut input: GdiplusStartupInput = zeroed();
            input.GdiplusVersion = 1;
            let status = GdiplusStartup(&mut token, &input, null_mut());
            if status == 0 {
                Ok(Self(token))
            } else {
                Err(status)
            }
        }
    }
}

impl Drop for GdiPlusToken {
    fn drop(&mut self) {
        unsafe {
            GdiplusShutdown(self.0);
        }
    }
}

/// Top-down 32-bit premultiplied BGRA DIB section wrapped by a GDI+ bitmap.
/// Directly compatible with Win32 `UpdateLayeredWindow` (`AC_SRC_ALPHA`).
pub struct Surface {
    pub width: i32,
    pub height: i32,
    pub hdc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    gp_bitmap: *mut GpBitmap,
    pub graphics: *mut GpGraphics,
    bits: *mut u8,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        let w = width.max(1);
        let h = height.max(1);
        unsafe {
            let hdc = CreateCompatibleDC(null_mut());
            if hdc.is_null() {
                return None;
            }
            let mut bmi: BITMAPINFO = zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h, // top-down DIB matches GDI+ scan0 layout
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..zeroed()
            };
            let mut bits: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(hdc);
                return None;
            }
            let old_obj = SelectObject(hdc, bitmap);

            let mut gp_bitmap: *mut GpBitmap = null_mut();
            let st = GdipCreateBitmapFromScan0(
                w,
                h,
                w * 4,
                PIXEL_FORMAT_32BPP_PARGB,
                bits as *const u8,
                &mut gp_bitmap,
            );
            if st != 0 || gp_bitmap.is_null() {
                SelectObject(hdc, old_obj);
                DeleteObject(bitmap);
                DeleteDC(hdc);
                return None;
            }

            let mut graphics: *mut GpGraphics = null_mut();
            let st = GdipGetImageGraphicsContext(gp_bitmap as *mut GpImage, &mut graphics);
            if st != 0 || graphics.is_null() {
                GdipDisposeImage(gp_bitmap as *mut GpImage);
                SelectObject(hdc, old_obj);
                DeleteObject(bitmap);
                DeleteDC(hdc);
                return None;
            }

            GdipSetSmoothingMode(graphics, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(graphics, PixelOffsetModeHighQuality);
            GdipSetTextRenderingHint(graphics, TextRenderingHintAntiAliasGridFit);

            Some(Self {
                width: w,
                height: h,
                hdc,
                bitmap,
                old_obj,
                gp_bitmap,
                graphics,
                bits: bits as *mut u8,
            })
        }
    }

    pub fn clear(&self) {
        unsafe {
            GdipGraphicsClear(self.graphics, 0x0000_0000);
        }
    }

    pub fn clear_color(&self, argb: u32) {
        unsafe {
            GdipGraphicsClear(self.graphics, argb);
        }
    }

    /// Raw premultiplied BGRA bytes (`width * height * 4`).
    pub fn pixels(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.width * self.height * 4) as usize) }
    }

    /// Mutable raw premultiplied BGRA bytes (`width * height * 4`).
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.width * self.height * 4) as usize) }
    }

    pub fn fill_round_rect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, argb: u32) {
        fill_round_rect(self.graphics, x, y, w, h, r, argb);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_round_rect_gradient(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        top_argb: u32,
        bottom_argb: u32,
    ) {
        fill_round_rect_gradient(self.graphics, x, y, w, h, r, top_argb, bottom_argb);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_round_rect(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        argb: u32,
        width: f32,
    ) {
        stroke_round_rect(self.graphics, x, y, w, h, r, argb, width);
    }

    /// Save the surface to a PNG file using GDI+'s built-in PNG encoder.
    pub fn save_png(&self, path: &Path) -> bool {
        let wide = to_wide(&path.to_string_lossy());
        let clsid = GUID::from_u128(0x557c_f406_1a04_11d3_9a73_0000_f81e_f32e);
        unsafe {
            GdipSaveImageToFile(
                self.gp_bitmap as *mut GpImage,
                wide.as_ptr(),
                &clsid,
                null(),
            ) == 0
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.graphics.is_null() {
                GdipDeleteGraphics(self.graphics);
            }
            if !self.gp_bitmap.is_null() {
                GdipDisposeImage(self.gp_bitmap as *mut GpImage);
            }
            SelectObject(self.hdc, self.old_obj);
            DeleteObject(self.bitmap);
            DeleteDC(self.hdc);
        }
    }
}

struct FontSet {
    ui_family: *mut GpFontFamily,
    cjk_family: *mut GpFontFamily,
    format_center: *mut GpStringFormat,
}

impl FontSet {
    fn new() -> Self {
        unsafe {
            let ui_family = load_font_family(&["Segoe UI", "Microsoft YaHei UI", "Arial"]);
            let cjk_family = load_font_family(&["Microsoft YaHei UI", "Segoe UI", "Arial"]);
            let mut format_center: *mut GpStringFormat = null_mut();
            GdipCreateStringFormat(StringFormatFlagsNoWrap, 0, &mut format_center);
            GdipSetStringFormatFlags(format_center, StringFormatFlagsNoWrap);
            GdipSetStringFormatAlign(format_center, StringAlignmentCenter);
            GdipSetStringFormatLineAlign(format_center, StringAlignmentCenter);
            Self {
                ui_family,
                cjk_family,
                format_center,
            }
        }
    }

    fn make_font(&self, size_px: f32, bold: bool, prefer_cjk: bool) -> *mut GpFont {
        unsafe {
            let fam = if prefer_cjk && !self.cjk_family.is_null() {
                self.cjk_family
            } else {
                self.ui_family
            };
            let style = if bold {
                FontStyleBold
            } else {
                FontStyleRegular
            };
            let mut font: *mut GpFont = null_mut();
            GdipCreateFont(fam, size_px.max(6.0), style, UnitPixel, &mut font);
            font
        }
    }
}

impl Drop for FontSet {
    fn drop(&mut self) {
        unsafe {
            if !self.format_center.is_null() {
                GdipDeleteStringFormat(self.format_center);
            }
            if !self.ui_family.is_null() {
                GdipDeleteFontFamily(self.ui_family);
            }
            if !self.cjk_family.is_null() {
                GdipDeleteFontFamily(self.cjk_family);
            }
        }
    }
}

pub struct Renderer {
    fonts: FontSet,
    measure_surface: Surface,
    pub(crate) skins: SkinCache,
    pub surface: Option<Surface>,
}

impl Renderer {
    pub fn new() -> Option<Self> {
        let measure_surface = Surface::new(16, 16)?;
        Some(Self {
            fonts: FontSet::new(),
            measure_surface,
            skins: SkinCache::default(),
            surface: None,
        })
    }

    /// Render the current `OverlayState` into the internal surface, resizing if needed.
    pub fn render(&mut self, state: &OverlayState, dpi_scale: f32) -> RenderLayout {
        let scale = dpi_scale.clamp(0.75, 3.0) * state.config.scale.factor();
        let theme = Theme::from_id(state.config.theme);

        // In Pet mode, the banner sits neatly underneath the dino rather than replacing it.
        if state.config.display_mode == DisplayMode::Pet {
            return self.render_pet_mode(state, &theme, scale);
        }

        // Banner (welcome / pause / resume / mode switch)
        if let Some((text, rem)) = &state.banner_text {
            let banner_alpha = (*rem / 280.0).clamp(0.0, 1.0);
            let use_cjk = state.config.language == Language::ZhCn
                || text.chars().any(|c| c as u32 > 0x2E7F);
            let font = self.fonts.make_font(14.0 * scale, true, use_cjk);
            let (pill_w, pill_h) = self.measure_banner(text, font, scale);
            let margin = 18.0 * scale;
            let w = (pill_w + margin * 2.0).ceil() as i32;
            let h = (pill_h + margin * 2.0 + 4.0 * scale).ceil() as i32;

            self.ensure_surface(w, h);
            let surf = self.surface.as_ref().unwrap();
            surf.clear();
            draw_banner_pill(
                surf.graphics,
                margin,
                margin,
                pill_w,
                pill_h,
                text,
                font,
                self.fonts.format_center,
                &theme,
                state.paused,
                banner_alpha,
                scale,
            );
            unsafe {
                GdipDeleteFont(font);
            }
            return RenderLayout {
                width: w,
                height: h,
                anchor_x: w / 2,
                anchor_y: h,
            };
        }

        match state.config.display_mode {
            DisplayMode::Pet => unreachable!(),
            DisplayMode::Keycaps => {
                let (w, h) = self.render_keycap_stream(state, &theme, scale);
                RenderLayout {
                    width: w,
                    height: h,
                    anchor_x: w / 2,
                    anchor_y: h,
                }
            }
            DisplayMode::MiniKeyboard => {
                let (w, h) = self.render_mini_keyboard(state, &theme, scale);
                RenderLayout {
                    width: w,
                    height: h,
                    anchor_x: w / 2,
                    anchor_y: h,
                }
            }
        }
    }

    fn measure_banner(&self, text: &str, font: *mut GpFont, scale: f32) -> (f32, f32) {
        let text_w = self.measure_text(text, font);
        let pad_x = 16.0 * scale;
        let dot_d = 8.5 * scale;
        let dot_gap = 9.0 * scale;
        (pad_x * 2.0 + dot_d + dot_gap + text_w, 38.0 * scale)
    }

    fn render_pet_mode(&mut self, state: &OverlayState, theme: &Theme, scale: f32) -> RenderLayout {
        let pet_visible = !state.paused || !state.config.hide_when_paused;
        let banner_opt = state
            .banner_text
            .as_ref()
            .map(|(t, r)| (t.as_str(), (*r / 280.0).clamp(0.0, 1.0)));

        if !pet_visible && banner_opt.is_none() {
            self.ensure_surface(2, 2);
            self.surface.as_ref().unwrap().clear();
            return RenderLayout {
                width: 2,
                height: 2,
                anchor_x: 1,
                anchor_y: 2,
            };
        }

        let pet_w = PET_LOGICAL_W * scale;
        let pet_h = if pet_visible {
            PET_LOGICAL_H * scale
        } else {
            0.0
        };
        let sub_scale = scale * 0.78;
        let margin = 14.0 * scale;

        let font_main = self.fonts.make_font(15.5 * sub_scale, true, false);
        let font_mod = self.fonts.make_font(13.0 * sub_scale, true, false);
        let font_plus = self.fonts.make_font(14.5 * sub_scale, true, false);
        let font_badge = self.fonts.make_font(10.5 * sub_scale, true, false);
        let font_zzz = self.fonts.make_font(17.0, true, false);

        let mut banner_font: *mut GpFont = null_mut();
        let mut banner_size: Option<(f32, f32)> = None;
        let mut measured_stream: Option<(Vec<MeasuredToken<'_>>, f32, f32)> = None;

        if let Some((text, _)) = banner_opt {
            let use_cjk = state.config.language == Language::ZhCn
                || text.chars().any(|c| c as u32 > 0x2E7F);
            banner_font = self.fonts.make_font(13.0 * scale, true, use_cjk);
            banner_size = Some(self.measure_banner(text, banner_font, scale * 0.92));
        } else if state.config.show_key_bubbles
            && !state.tokens.is_empty()
            && state.stream_alpha > 0.01
            && pet_visible
        {
            let (mtoks, dw, dh) =
                self.measure_stream(state, font_main, font_mod, font_badge, sub_scale);
            measured_stream = Some((mtoks, dw, dh));
        }

        let top_w = banner_size
            .map(|(w, _)| w)
            .or_else(|| measured_stream.as_ref().map(|(_, w, _)| *w))
            .unwrap_or(0.0);
        let top_h = banner_size
            .map(|(_, h)| h + margin + 6.0 * scale)
            .or_else(|| measured_stream.as_ref().map(|(_, _, h)| *h + margin + 10.0 * sub_scale))
            .unwrap_or(0.0);

        let content_w = pet_w.max(top_w);
        let surf_w = (content_w + margin * 2.0 + 10.0 * scale).ceil() as i32;
        let pet_top = if top_h > 0.0 {
            top_h - 14.0 * scale
        } else {
            margin * 0.5
        };
        let surf_h = (pet_top + pet_h + margin * 0.4 + if pet_visible { 0.0 } else { margin }).ceil() as i32;
        let anchor_x = surf_w / 2;
        let anchor_y = if pet_visible {
            (pet_top + PET_DESK_BOTTOM_Y * scale).round() as i32
        } else {
            surf_h
        };

        self.ensure_surface(surf_w, surf_h);
        let custom_skin_ptr = if pet_visible && !state.config.skin.is_empty() {
            self.skins.get(&state.config.skin).map(|s| s as *const _)
        } else {
            None
        };
        let surf = self.surface.as_ref().unwrap();
        surf.clear();
        let g = surf.graphics;

        let center_x = surf_w as f32 * 0.5;

        // Floating keycap bubbles or short banner sit neatly ABOVE the frog (Clack-Clack style)
        if let (Some((text, alpha)), Some((bw, bh))) = (banner_opt, banner_size) {
            draw_banner_pill(
                g,
                center_x - bw * 0.5,
                margin,
                bw,
                bh,
                text,
                banner_font,
                self.fonts.format_center,
                theme,
                state.paused,
                alpha,
                scale * 0.92,
            );
        } else if let Some((mtoks, dw, dh)) = measured_stream {
            draw_stream_dock(
                g,
                state,
                &mtoks,
                center_x - dw * 0.5,
                margin + 4.0 * sub_scale,
                dw,
                dh,
                state.stream_alpha,
                sub_scale,
                theme,
                font_main,
                font_mod,
                font_plus,
                font_badge,
                self.fonts.format_center,
            );
        }

        if pet_visible {
            let origin_y = pet_top + PET_ORIGIN_Y * scale;
            let skin_ref = custom_skin_ptr.map(|p| unsafe { &*p });
            draw_pet(
                g,
                state,
                theme,
                skin_ref,
                center_x,
                origin_y,
                scale,
                font_zzz,
                self.fonts.format_center,
            );
        }

        unsafe {
            if !banner_font.is_null() {
                GdipDeleteFont(banner_font);
            }
            GdipDeleteFont(font_main);
            GdipDeleteFont(font_mod);
            GdipDeleteFont(font_plus);
            GdipDeleteFont(font_badge);
            GdipDeleteFont(font_zzz);
        }

        RenderLayout {
            width: surf_w,
            height: surf_h,
            anchor_x,
            anchor_y,
        }
    }

    fn render_keycap_stream(&mut self, state: &OverlayState, theme: &Theme, scale: f32) -> (i32, i32) {
        if state.tokens.is_empty() || state.stream_alpha <= 0.01 {
            self.ensure_surface(2, 2);
            self.surface.as_ref().unwrap().clear();
            return (2, 2);
        }

        let font_main = self.fonts.make_font(15.5 * scale, true, false);
        let font_mod = self.fonts.make_font(13.0 * scale, true, false);
        let font_plus = self.fonts.make_font(14.5 * scale, true, false);
        let font_badge = self.fonts.make_font(10.5 * scale, true, false);

        let (measured, dock_w, dock_h) =
            self.measure_stream(state, font_main, font_mod, font_badge, scale);

        let margin = 18.0 * scale;
        let top_badge_extra = 8.0 * scale;
        let surf_w = (dock_w + margin * 2.0 + 8.0 * scale).ceil() as i32;
        let surf_h = (dock_h + margin * 2.0 + top_badge_extra + 6.0 * scale).ceil() as i32;

        self.ensure_surface(surf_w, surf_h);
        let surf = self.surface.as_ref().unwrap();
        surf.clear();
        draw_stream_dock(
            surf.graphics,
            state,
            &measured,
            margin,
            margin + top_badge_extra,
            dock_w,
            dock_h,
            state.stream_alpha,
            scale,
            theme,
            font_main,
            font_mod,
            font_plus,
            font_badge,
            self.fonts.format_center,
        );

        unsafe {
            GdipDeleteFont(font_main);
            GdipDeleteFont(font_mod);
            GdipDeleteFont(font_plus);
            GdipDeleteFont(font_badge);
        }

        (surf_w, surf_h)
    }

    fn measure_stream<'a>(
        &self,
        state: &'a OverlayState,
        font_main: *mut GpFont,
        font_mod: *mut GpFont,
        font_badge: *mut GpFont,
        scale: f32,
    ) -> (Vec<MeasuredToken<'a>>, f32, f32) {
        let cap_h = 36.0 * scale;
        let bevel_h = 4.0 * scale;
        let cap_total_h = cap_h + bevel_h;
        let cap_min_w = 34.0 * scale;
        let cap_pad_x = 12.0 * scale;
        let plus_w = 18.0 * scale;
        let token_gap = 8.0 * scale;
        let dock_pad_x = 14.0 * scale;
        let dock_pad_y = 12.0 * scale;

        let mut measured = Vec::with_capacity(state.tokens.len());
        for tok in &state.tokens {
            let mut mcaps = Vec::with_capacity(tok.caps.len());
            let mut tw = 0.0_f32;
            for (i, cap) in tok.caps.iter().enumerate() {
                if i > 0 && tok.is_combo {
                    tw += plus_w;
                }
                let mouse_kind = if cap.kind == CapKind::Mouse {
                    MouseGlyph::from_label(&cap.label)
                } else {
                    None
                };
                let (display_label, cw) = if let Some(mg) = mouse_kind {
                    let short = mg.short_label();
                    let label_w = self.measure_text(short, font_mod);
                    let icon_w = 13.0 * scale;
                    let w = (cap_pad_x * 1.6 + icon_w + 6.0 * scale + label_w)
                        .max(cap_min_w + 10.0 * scale);
                    (short.to_string(), w)
                } else {
                    let font = if cap.label.chars().count() > 2 || cap.kind == CapKind::Modifier {
                        font_mod
                    } else {
                        font_main
                    };
                    let lw = self.measure_text(&cap.label, font);
                    let w = (lw + cap_pad_x * 2.0).max(cap_min_w);
                    (cap.label.clone(), w)
                };
                tw += cw;
                mcaps.push(MeasuredCap {
                    spec: cap,
                    w: cw,
                    display_label,
                    mouse_kind,
                });
            }

            let (badge_text, badge_w) = if tok.count > 1 {
                let bt = format!("×{}", tok.count);
                let bw = (self.measure_text(&bt, font_badge) + 10.0 * scale).max(22.0 * scale);
                (bt, bw)
            } else {
                (String::new(), 0.0)
            };

            measured.push(MeasuredToken {
                token: tok,
                caps: mcaps,
                w: tw,
                badge_w,
                badge_text,
            });
        }

        let inner_w: f32 = measured.iter().map(|m| m.w).sum::<f32>()
            + token_gap * measured.len().saturating_sub(1) as f32;
        let dock_w = inner_w + dock_pad_x * 2.0;
        let dock_h = cap_total_h + dock_pad_y * 2.0;
        (measured, dock_w, dock_h)
    }

    fn render_mini_keyboard(&mut self, state: &OverlayState, theme: &Theme, scale: f32) -> (i32, i32) {
        if state.paused {
            self.ensure_surface(2, 2);
            self.surface.as_ref().unwrap().clear();
            return (2, 2);
        }

        let unit = 27.0 * scale;
        let gap = 4.0 * scale;
        let key_h = 25.0 * scale;
        let bevel_h = 3.0 * scale;
        let row_step = key_h + bevel_h + gap;
        let radius = 5.5 * scale;
        let pad_x = 12.0 * scale;
        let pad_y = 11.0 * scale;
        let margin = 18.0 * scale;

        // Total row width matches 15 units + 14 gaps so right edges line up precisely
        let row_total_w = 15.0 * unit + 14.0 * gap;
        let rows_count = MINI_KEYBOARD_ROWS.len() as f32;
        let board_w = row_total_w + pad_x * 2.0;
        let board_h = rows_count * (key_h + bevel_h) + (rows_count - 1.0) * gap + pad_y * 2.0;

        let surf_w = (board_w + margin * 2.0).ceil() as i32;
        let surf_h = (board_h + margin * 2.0 + 4.0 * scale).ceil() as i32;

        self.ensure_surface(surf_w, surf_h);
        let g = self.surface.as_ref().unwrap().graphics;
        self.surface.as_ref().unwrap().clear();

        let bx = margin;
        let by = margin;
        let br = 13.0 * scale;

        draw_shadow(g, bx, by, board_w, board_h, br, theme.shadow, 1.0, scale);
        fill_round_rect(g, bx, by, board_w, board_h, br, theme.dock_bg.0);
        stroke_round_rect(
            g,
            bx + 0.5,
            by + 0.5,
            board_w - 1.0,
            board_h - 1.0,
            br - 0.5,
            theme.dock_border.0,
            1.1 * scale.min(1.5),
        );

        let font_alpha = self.fonts.make_font(10.5 * scale, true, false);
        let font_mod = self.fonts.make_font(8.6 * scale, true, false);

        for (ri, row) in MINI_KEYBOARD_ROWS.iter().enumerate() {
            let ry = by + pad_y + ri as f32 * row_step;
            let mut rx = bx + pad_x;
            for (ki, kdef) in row.iter().enumerate() {
                // Span units plus internal gaps covered by wider keys
                let mut kw = kdef.units * unit + (kdef.units - 1.0).max(0.0) * gap;
                // Snap the rightmost key cleanly to exact row right edge to avoid float drift
                if ki + 1 == row.len() {
                    kw = (bx + pad_x + row_total_w - rx).max(kw);
                }

                let (pressed, glow) = mini_key_activity(state, kdef.vk);
                let kind = if kdef.is_mod {
                    CapKind::Modifier
                } else {
                    CapKind::Normal
                };
                let palette = CapColors::from_theme(theme, kind, glow);
                let press = if pressed { 0.85 } else { glow * 0.25 };

                draw_keycap(
                    g,
                    rx,
                    ry,
                    kw,
                    key_h,
                    bevel_h,
                    radius,
                    press,
                    glow,
                    1.0,
                    scale,
                    &palette,
                );

                if !kdef.label.is_empty() {
                    let font = if kdef.label.len() > 1 {
                        font_mod
                    } else {
                        font_alpha
                    };
                    let face_y = ry + press * (bevel_h * 0.72);
                    draw_text(
                        g,
                        kdef.label,
                        font,
                        self.fonts.format_center,
                        RectF {
                            X: rx,
                            Y: face_y - 0.3 * scale,
                            Width: kw,
                            Height: key_h,
                        },
                        palette.text.0,
                    );
                }

                rx += kw + gap;
            }
        }

        unsafe {
            GdipDeleteFont(font_alpha);
            GdipDeleteFont(font_mod);
        }

        (surf_w, surf_h)
    }

    fn ensure_surface(&mut self, w: i32, h: i32) {
        let needs_new = match &self.surface {
            Some(s) => s.width != w || s.height != h,
            None => true,
        };
        if needs_new {
            self.surface = Surface::new(w, h);
        }
    }

    fn measure_text(&self, text: &str, font: *mut GpFont) -> f32 {
        let wide = to_wide(text);
        let len = (wide.len().saturating_sub(1)) as i32;
        if len <= 0 {
            return 0.0;
        }
        unsafe {
            let layout = RectF {
                X: 0.0,
                Y: 0.0,
                Width: 2000.0,
                Height: 200.0,
            };
            let mut bbox: RectF = zeroed();
            GdipMeasureString(
                self.measure_surface.graphics,
                wide.as_ptr(),
                len,
                font,
                &layout,
                self.fonts.format_center,
                &mut bbox,
                null_mut(),
                null_mut(),
            );
            bbox.Width
        }
    }
}

struct MeasuredCap<'a> {
    spec: &'a CapSpec,
    w: f32,
    display_label: String,
    mouse_kind: Option<MouseGlyph>,
}

struct MeasuredToken<'a> {
    token: &'a KeyToken,
    caps: Vec<MeasuredCap<'a>>,
    w: f32,
    badge_w: f32,
    badge_text: String,
}

#[allow(clippy::too_many_arguments)]
fn draw_banner_pill(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    pill_w: f32,
    pill_h: f32,
    text: &str,
    font: *mut GpFont,
    fmt_center: *mut GpStringFormat,
    theme: &Theme,
    paused: bool,
    alpha: f32,
    scale: f32,
) {
    let r = pill_h * 0.5;
    let pad_x = 16.0 * scale;
    let dot_d = 8.5 * scale;
    let dot_gap = 9.0 * scale;
    draw_shadow(g, x, y, pill_w, pill_h, r, theme.shadow, alpha, scale);
    fill_round_rect(g, x, y, pill_w, pill_h, r, theme.dock_bg.with_alpha_mul(alpha));
    stroke_round_rect(
        g,
        x + 0.5,
        y + 0.5,
        pill_w - 1.0,
        pill_h - 1.0,
        r - 0.5,
        theme.dock_border.with_alpha_mul(alpha),
        1.0 * scale.min(1.5),
    );

    let dot_color = if paused {
        Color::argb(255, 245, 158, 11)
    } else {
        theme.accent_top
    };
    let dot_x = x + pad_x;
    let dot_y = y + (pill_h - dot_d) * 0.5;
    fill_ellipse(
        g,
        dot_x - 3.0 * scale,
        dot_y - 3.0 * scale,
        dot_d + 6.0 * scale,
        dot_d + 6.0 * scale,
        dot_color.with_alpha(70).with_alpha_mul(alpha),
    );
    fill_ellipse(g, dot_x, dot_y, dot_d, dot_d, dot_color.with_alpha_mul(alpha));

    let tx = dot_x + dot_d + dot_gap;
    let tw = (pill_w - (tx - x) - pad_x).max(10.0) + 6.0 * scale;
    draw_text(
        g,
        text,
        font,
        fmt_center,
        RectF {
            X: tx - 3.0 * scale,
            Y: y,
            Width: tw,
            Height: pill_h,
        },
        theme.key_text.with_alpha_mul(alpha),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_stream_dock(
    g: *mut GpGraphics,
    state: &OverlayState,
    measured: &[MeasuredToken<'_>],
    dock_x: f32,
    dock_y: f32,
    dock_w: f32,
    dock_h: f32,
    alpha: f32,
    scale: f32,
    theme: &Theme,
    font_main: *mut GpFont,
    font_mod: *mut GpFont,
    font_plus: *mut GpFont,
    font_badge: *mut GpFont,
    fmt_center: *mut GpStringFormat,
) {
    let cap_h = 36.0 * scale;
    let bevel_h = 4.0 * scale;
    let cap_pad_x = 12.0 * scale;
    let cap_radius = 8.0 * scale;
    let plus_w = 18.0 * scale;
    let token_gap = 8.0 * scale;
    let dock_pad_x = 14.0 * scale;
    let dock_pad_y = 12.0 * scale;
    let dock_radius = 15.0 * scale;

    draw_shadow(g, dock_x, dock_y, dock_w, dock_h, dock_radius, theme.shadow, alpha, scale);
    fill_round_rect(
        g,
        dock_x,
        dock_y,
        dock_w,
        dock_h,
        dock_radius,
        theme.dock_bg.with_alpha_mul(alpha),
    );
    stroke_round_rect(
        g,
        dock_x + 0.5,
        dock_y + 0.5,
        dock_w - 1.0,
        dock_h - 1.0,
        dock_radius - 0.5,
        theme.dock_border.with_alpha_mul(alpha),
        1.1 * scale.min(1.5),
    );

    let mut cursor_x = dock_x + dock_pad_x;
    let base_y = dock_y + dock_pad_y;

    for (ti, mtok) in measured.iter().enumerate() {
        let pop = ease_out_back(mtok.token.pop_progress());
        let lift_y = (1.0 - pop) * 5.0 * scale;
        let tok_alpha = alpha * (0.25 + 0.75 * mtok.token.pop_progress());
        let is_newest = ti + 1 == measured.len();
        let flash = if is_newest {
            (1.0 - (mtok.token.age_ms / 240.0).clamp(0.0, 1.0)) * 0.45
        } else {
            0.0
        };

        let mut cx = cursor_x;
        for (ci, mcap) in mtok.caps.iter().enumerate() {
            if ci > 0 && mtok.token.is_combo {
                draw_text(
                    g,
                    "+",
                    font_plus,
                    fmt_center,
                    RectF {
                        X: cx,
                        Y: base_y + lift_y,
                        Width: plus_w,
                        Height: cap_h,
                    },
                    theme.plus_text.with_alpha_mul(tok_alpha),
                );
                cx += plus_w;
            }

            let is_held = mcap.spec.vk != 0 && state.pressed_vks.contains(&mcap.spec.vk) && is_newest;
            let glow = if is_held { 0.85_f32.max(flash) } else { flash };
            let press = if is_held { 0.75 } else { 0.0 };

            let palette = CapColors::from_theme(theme, mcap.spec.kind, glow);
            draw_keycap(
                g,
                cx,
                base_y + lift_y,
                mcap.w,
                cap_h,
                bevel_h,
                cap_radius,
                press,
                glow,
                tok_alpha,
                scale,
                &palette,
            );

            let face_y = base_y + lift_y + press * (bevel_h * 0.7);
            if let Some(mg) = mcap.mouse_kind {
                let icon_w = 12.0 * scale;
                let icon_h = 17.0 * scale;
                let ix = cx + cap_pad_x * 0.85;
                let iy = face_y + (cap_h - icon_h) * 0.5;
                draw_mouse_glyph(
                    g,
                    ix,
                    iy,
                    icon_w,
                    icon_h,
                    mg,
                    palette.text.with_alpha_mul(tok_alpha),
                    scale,
                );
                let tx = ix + icon_w + 4.0 * scale;
                draw_text(
                    g,
                    &mcap.display_label,
                    font_mod,
                    fmt_center,
                    RectF {
                        X: tx,
                        Y: face_y,
                        Width: mcap.w - (tx - cx) - 6.0 * scale,
                        Height: cap_h,
                    },
                    palette.text.with_alpha_mul(tok_alpha),
                );
            } else {
                let font = if mcap.display_label.chars().count() > 2
                    || mcap.spec.kind == CapKind::Modifier
                {
                    font_mod
                } else {
                    font_main
                };
                draw_text(
                    g,
                    &mcap.display_label,
                    font,
                    fmt_center,
                    RectF {
                        X: cx,
                        Y: face_y - 0.5 * scale,
                        Width: mcap.w,
                        Height: cap_h,
                    },
                    palette.text.with_alpha_mul(tok_alpha),
                );
            }

            cx += mcap.w;
        }

        if mtok.token.count > 1 {
            let bh = 17.0 * scale;
            let bw = mtok.badge_w;
            let bx = cursor_x + mtok.w - bw * 0.62;
            let by = base_y + lift_y - bh * 0.34;
            fill_round_rect(
                g,
                bx,
                by,
                bw,
                bh,
                bh * 0.5,
                theme.badge_bg.with_alpha_mul(tok_alpha),
            );
            stroke_round_rect(
                g,
                bx + 0.4,
                by + 0.4,
                bw - 0.8,
                bh - 0.8,
                bh * 0.5 - 0.4,
                theme.dock_bg.with_alpha_mul(tok_alpha),
                1.2 * scale.min(1.5),
            );
            draw_text(
                g,
                &mtok.badge_text,
                font_badge,
                fmt_center,
                RectF {
                    X: bx,
                    Y: by - 0.3 * scale,
                    Width: bw,
                    Height: bh,
                },
                theme.badge_text.with_alpha_mul(tok_alpha),
            );
        }

        cursor_x += mtok.w + token_gap;
    }
}

fn mini_key_activity(state: &OverlayState, vk: u32) -> (bool, f32) {
    let aliases: &[u32] = match vk {
        0xA0 => &[0xA0, 0x10],
        0xA2 => &[0xA2, 0x11],
        0xA4 => &[0xA4, 0x12],
        0x5B => &[0x5B, 0x5C],
        _ => &[vk],
    };
    let mut pressed = false;
    let mut glow = 0.0_f32;
    for &code in aliases {
        if state.pressed_vks.contains(&code) {
            pressed = true;
        }
        if let Some(&g) = state.key_glow.get(&code) {
            glow = glow.max(g);
        }
    }
    if pressed {
        glow = 1.0;
    }
    (pressed, glow)
}

struct CapColors {
    top: Color,
    bottom: Color,
    bevel: Color,
    border: Color,
    highlight: Color,
    glow: Color,
    text: Color,
}

impl CapColors {
    fn from_theme(theme: &Theme, kind: CapKind, active: f32) -> Self {
        let (base_top, base_bottom, base_bevel, base_border, base_text) = match kind {
            CapKind::Normal => (
                theme.key_top,
                theme.key_bottom,
                theme.key_bevel,
                theme.key_border,
                theme.key_text,
            ),
            CapKind::Modifier => (
                theme.mod_top,
                theme.mod_bottom,
                theme.mod_bevel,
                theme.mod_border,
                theme.mod_text,
            ),
            CapKind::Mouse => (
                theme.mouse_top,
                theme.mouse_bottom,
                theme.mouse_bevel,
                theme.mouse_border,
                theme.mouse_text,
            ),
        };
        let text_t = if active >= 0.55 { 1.0 } else { 0.0 };
        Self {
            top: base_top.lerp(theme.accent_top, active),
            bottom: base_bottom.lerp(theme.accent_bottom, active),
            bevel: base_bevel.lerp(theme.accent_bevel, active),
            border: base_border.lerp(theme.accent_border, active),
            highlight: theme.key_highlight,
            glow: theme.accent_glow,
            text: base_text.lerp(theme.accent_text, text_t),
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_keycap(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    bevel_h: f32,
    r: f32,
    press: f32,
    glow: f32,
    alpha: f32,
    scale: f32,
    colors: &CapColors,
) {
    let travel = press.clamp(0.0, 1.0) * bevel_h * 0.72;

    // Soft outer glow when active
    if glow > 0.05 {
        let pad = 3.5 * scale * glow;
        fill_round_rect(
            g,
            x - pad,
            y - pad * 0.5,
            w + pad * 2.0,
            h + bevel_h + pad * 1.5,
            r + pad,
            colors.glow.with_alpha_mul(alpha * glow * 0.55),
        );
    }

    // Bottom 3D skirt / bevel
    fill_round_rect(
        g,
        x,
        y + 1.5 * scale,
        w,
        h + bevel_h - 1.5 * scale,
        r,
        colors.bevel.with_alpha_mul(alpha),
    );

    // Top sculpted keycap face
    let fy = y + travel;
    fill_round_rect_gradient(
        g,
        x,
        fy,
        w,
        h,
        r,
        colors.top.with_alpha_mul(alpha),
        colors.bottom.with_alpha_mul(alpha),
    );

    // Subtle top catchlight
    if w > r * 2.2 {
        draw_line(
            g,
            x + r * 0.85,
            fy + 1.2 * scale.min(1.5),
            x + w - r * 0.85,
            fy + 1.2 * scale.min(1.5),
            colors.highlight.with_alpha_mul(alpha),
            1.0 * scale.min(1.5),
        );
    }

    // Crisp outer border
    stroke_round_rect(
        g,
        x + 0.5,
        fy + 0.5,
        w - 1.0,
        h - 1.0,
        (r - 0.5).max(1.0),
        colors.border.with_alpha_mul(alpha),
        1.0 * scale.min(1.4),
    );
}

#[derive(Clone, Copy)]
enum MouseGlyph {
    Left,
    Right,
    Middle,
    WheelUp,
    WheelDown,
}

impl MouseGlyph {
    fn from_label(label: &str) -> Option<Self> {
        match label {
            "L-Click" => Some(Self::Left),
            "R-Click" => Some(Self::Right),
            "M-Click" => Some(Self::Middle),
            "Scroll ↑" => Some(Self::WheelUp),
            "Scroll ↓" => Some(Self::WheelDown),
            _ => None,
        }
    }

    fn short_label(self) -> &'static str {
        match self {
            Self::Left => "L",
            Self::Right => "R",
            Self::Middle => "M",
            Self::WheelUp => "↑",
            Self::WheelDown => "↓",
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_mouse_glyph(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    glyph: MouseGlyph,
    argb: u32,
    scale: f32,
) {
    let r = w * 0.48;
    let stroke = 1.4 * scale.min(1.8);
    let mid_y = y + h * 0.44;
    let mid_x = x + w * 0.5;

    // Highlight active half/wheel
    let a = ((argb >> 24) & 0xFF) as f32;
    let fill_soft = ((((a * 0.85).round() as u32) & 0xFF) << 24) | (argb & 0x00FF_FFFF);
    match glyph {
        MouseGlyph::Left => {
            fill_round_rect(g, x + 0.8, y + 0.8, w * 0.5 - 1.0, h * 0.42, r * 0.55, fill_soft);
        }
        MouseGlyph::Right => {
            fill_round_rect(g, mid_x + 0.2, y + 0.8, w * 0.5 - 1.0, h * 0.42, r * 0.55, fill_soft);
        }
        MouseGlyph::Middle | MouseGlyph::WheelUp | MouseGlyph::WheelDown => {
            let ww = 3.0 * scale;
            let wh = 5.5 * scale;
            fill_round_rect(g, mid_x - ww * 0.5, y + 3.0 * scale, ww, wh, ww * 0.5, argb);
        }
    }

    // Outer mouse body outline + divider lines
    stroke_round_rect(g, x, y, w, h, r, argb, stroke);
    draw_line(g, x + 1.0, mid_y, x + w - 1.0, mid_y, argb, stroke * 0.8);
    draw_line(g, mid_x, y + 1.0, mid_x, mid_y, argb, stroke * 0.8);
}

#[allow(clippy::too_many_arguments)]
fn draw_shadow(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    shadow: Color,
    alpha: f32,
    scale: f32,
) {
    let layers = [
        (10.0, 7.0, 0.12),
        (6.5, 5.0, 0.20),
        (3.5, 3.0, 0.30),
        (1.5, 1.5, 0.42),
    ];
    for (spread, oy, weight) in layers {
        let sp = spread * scale;
        let off = oy * scale;
        fill_round_rect(
            g,
            x - sp * 0.5,
            y - sp * 0.25 + off,
            w + sp,
            h + sp * 0.85,
            r + sp * 0.45,
            shadow.with_alpha_mul(alpha * weight),
        );
    }
}

fn ease_out_back(t: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    let u = t.clamp(0.0, 1.0) - 1.0;
    1.0 + c3 * u * u * u + c1 * u * u
}

/// Generate a crisp programmatic tray `HICON` featuring Milk Frog's yellow face & green eyes.
pub fn create_tray_icon(paused: bool) -> HICON {
    let Some(surf) = Surface::new(32, 32) else {
        return null_mut();
    };
    surf.clear();
    draw_tray_frog_icon(surf.graphics, paused);

    let mut hicon: HICON = null_mut();
    unsafe {
        GdipCreateHICONFromBitmap(surf.gp_bitmap, &mut hicon);
    }
    hicon
}

// --- Low-level GDI+ shape helpers ---

fn make_round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut GpPath {
    unsafe {
        let mut path: *mut GpPath = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        let rad = r.max(0.01).min(w * 0.5).min(h * 0.5);
        let d = rad * 2.0;
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
}

pub(crate) fn fill_round_rect(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, r: f32, argb: u32) {
    if (argb >> 24) == 0 || w <= 0.1 || h <= 0.1 {
        return;
    }
    unsafe {
        let path = make_round_rect_path(x, y, w, h, r);
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(argb, &mut brush);
        GdipFillPath(g, brush as *mut GpBrush, path);
        GdipDeleteBrush(brush as *mut GpBrush);
        GdipDeletePath(path);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn fill_round_rect_gradient(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    top_argb: u32,
    bottom_argb: u32,
) {
    if ((top_argb >> 24) == 0 && (bottom_argb >> 24) == 0) || w <= 0.1 || h <= 0.1 {
        return;
    }
    unsafe {
        let path = make_round_rect_path(x, y, w, h, r);
        let rect = RectF {
            X: x,
            Y: y - 0.5,
            Width: w.max(1.0),
            Height: h.max(1.0) + 1.0,
        };
        let mut brush: *mut GpLineGradient = null_mut();
        GdipCreateLineBrushFromRect(
            &rect,
            top_argb,
            bottom_argb,
            LinearGradientModeVertical,
            WrapModeTileFlipXY,
            &mut brush,
        );
        GdipFillPath(g, brush as *mut GpBrush, path);
        GdipDeleteBrush(brush as *mut GpBrush);
        GdipDeletePath(path);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn stroke_round_rect(
    g: *mut GpGraphics,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    argb: u32,
    width: f32,
) {
    if (argb >> 24) == 0 || w <= 0.1 || h <= 0.1 {
        return;
    }
    unsafe {
        let path = make_round_rect_path(x, y, w, h, r);
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(argb, width, UnitPixel, &mut pen);
        GdipDrawPath(g, pen, path);
        GdipDeletePen(pen);
        GdipDeletePath(path);
    }
}

fn draw_line(
    g: *mut GpGraphics,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    argb: u32,
    width: f32,
) {
    if (argb >> 24) == 0 {
        return;
    }
    unsafe {
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(argb, width, UnitPixel, &mut pen);
        GdipDrawLine(g, pen, x1, y1, x2, y2);
        GdipDeletePen(pen);
    }
}

fn fill_ellipse(g: *mut GpGraphics, x: f32, y: f32, w: f32, h: f32, argb: u32) {
    if (argb >> 24) == 0 || w <= 0.1 || h <= 0.1 {
        return;
    }
    unsafe {
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(argb, &mut brush);
        GdipFillEllipse(g, brush as *mut GpBrush, x, y, w, h);
        GdipDeleteBrush(brush as *mut GpBrush);
    }
}

fn draw_text(
    g: *mut GpGraphics,
    text: &str,
    font: *mut GpFont,
    format: *mut GpStringFormat,
    rect: RectF,
    argb: u32,
) {
    if (argb >> 24) == 0 || font.is_null() {
        return;
    }
    let wide = to_wide(text);
    let len = (wide.len().saturating_sub(1)) as i32;
    if len <= 0 {
        return;
    }
    unsafe {
        let mut brush: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(argb, &mut brush);
        GdipDrawString(
            g,
            wide.as_ptr(),
            len,
            font,
            &rect,
            format,
            brush as *const GpBrush,
        );
        GdipDeleteBrush(brush as *mut GpBrush);
    }
}

unsafe fn load_font_family(names: &[&str]) -> *mut GpFontFamily {
    for name in names {
        let wide = to_wide(name);
        let mut fam: *mut GpFontFamily = null_mut();
        if GdipCreateFontFamilyFromName(wide.as_ptr(), null_mut(), &mut fam) == 0 && !fam.is_null()
        {
            return fam;
        }
    }
    null_mut()
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
