use ab_glyph::{FontVec, PxScale};
use image::{imageops, Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::config::{hex_to_rgba, TextLayerConfig};
use crate::easing;

// ── Font cache ────────────────────────────────────────────────────────────────

static FONT_CACHE: Lazy<RwLock<HashMap<String, Option<Arc<FontVec>>>>> =
    Lazy::new(|| RwLock::new(HashMap::new()));

pub fn load_font(name: &str) -> Option<Arc<FontVec>> {
    {
        let cache = FONT_CACHE.read().unwrap();
        if let Some(result) = cache.get(name) {
            return result.clone();
        }
    }

    let font = load_font_uncached(name).map(Arc::new);

    FONT_CACHE
        .write()
        .unwrap()
        .insert(name.to_string(), font.clone());
    font
}

fn load_font_uncached(name: &str) -> Option<FontVec> {
    if let Ok(data) = std::fs::read(name) {
        if let Ok(f) = FontVec::try_from_vec(data) {
            return Some(f);
        }
    }
    let candidates = [
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
        "/System/Library/Fonts/Supplemental/Helvetica.ttf",
        "/System/Library/Fonts/Geneva.ttf",
    ];
    for path in &candidates {
        if let Ok(data) = std::fs::read(path) {
            if let Ok(f) = FontVec::try_from_vec(data) {
                return Some(f);
            }
        }
    }
    None
}

// ── Animation resolve ─────────────────────────────────────────────────────────

struct Resolved {
    x: i32,
    y: i32,
    opacity: f32,
}

fn resolve_position(
    cfg: &TextLayerConfig,
    t: f32,
    scene_duration: f32,
    text_w: i32,
    text_h: i32,
    fw: u32,
    fh: u32,
) -> Resolved {
    let bx = (cfg.position[0] * fw as f32) as i32;
    let by = (cfg.position[1] * fh as f32) as i32;

    let (bx, by) = match cfg.anchor.as_str() {
        "center" => (bx - text_w / 2, by - text_h / 2),
        "right" => (bx - text_w, by - text_h / 2),
        _ => (bx, by - text_h / 2),
    };

    let mut x = bx;
    let mut y = by;
    let mut opacity = cfg.opacity;

    // In animation
    let ain = &cfg.animation;
    if ain.kind != "none" && ain.duration_s > 0.0 {
        let t_in = ((t - ain.delay_s) / ain.duration_s).clamp(0.0, 1.0);
        if t_in < 1.0 {
            let p = easing::apply(t_in, &ain.easing);
            opacity *= p;
            let slide = ((1.0 - p) * fh as f32 * 0.08) as i32;
            match ain.kind.as_str() {
                "slide_up" => y = by + slide,
                "slide_down" => y = by - slide,
                "slide_left" => x = bx + ((1.0 - p) * fw as f32 * 0.08) as i32,
                "slide_right" => x = bx - ((1.0 - p) * fw as f32 * 0.08) as i32,
                _ => {}
            }
        }
    }

    // Out animation
    let aout = &cfg.exit_animation;
    if aout.kind != "none" && aout.duration_s > 0.0 {
        let t_out = ((scene_duration - t) / aout.duration_s).clamp(0.0, 1.0);
        if t_out < 1.0 {
            opacity *= easing::apply(t_out, &aout.easing);
        }
    }

    Resolved { x, y, opacity }
}

// ── Compositing helpers ───────────────────────────────────────────────────────

fn composite(frame: &mut RgbaImage, layer: &RgbaImage, opacity: f32) {
    let (w, h) = frame.dimensions();
    for y in 0..h {
        for x in 0..w {
            let src = layer.get_pixel(x, y);
            if src[3] == 0 {
                continue;
            }
            let dst = frame.get_pixel_mut(x, y);
            let a = (src[3] as f32 / 255.0) * opacity;
            dst[0] = (dst[0] as f32 * (1.0 - a) + src[0] as f32 * a).min(255.0) as u8;
            dst[1] = (dst[1] as f32 * (1.0 - a) + src[1] as f32 * a).min(255.0) as u8;
            dst[2] = (dst[2] as f32 * (1.0 - a) + src[2] as f32 * a).min(255.0) as u8;
            dst[3] = 255;
        }
    }
}

fn composite_additive(frame: &mut RgbaImage, layer: &RgbaImage, strength: f32) {
    let (w, h) = frame.dimensions();
    for y in 0..h {
        for x in 0..w {
            let src = layer.get_pixel(x, y);
            if src[3] == 0 {
                continue;
            }
            let dst = frame.get_pixel_mut(x, y);
            dst[0] = (dst[0] as f32 + src[0] as f32 * strength).min(255.0) as u8;
            dst[1] = (dst[1] as f32 + src[1] as f32 * strength).min(255.0) as u8;
            dst[2] = (dst[2] as f32 + src[2] as f32 * strength).min(255.0) as u8;
        }
    }
}

// ── Main renderer ─────────────────────────────────────────────────────────────

pub fn render_text_layer(
    frame: &mut RgbaImage,
    cfg: &TextLayerConfig,
    t: f32,
    scene_duration: f32,
) {
    if cfg.content.is_empty() {
        return;
    }
    let font = match load_font(&cfg.font) {
        Some(f) => f,
        None => return,
    };
    let font = &*font;

    let (fw, fh) = frame.dimensions();
    let scale = PxScale::from(cfg.size as f32);
    let (tw, th) = text_size(scale, &font, &cfg.content);

    let r = resolve_position(cfg, t, scene_duration, tw as i32, th as i32, fw, fh);
    if r.opacity <= 0.0 {
        return;
    }

    let [cr, cg, cb, _] = hex_to_rgba(&cfg.color);

    // ── Glow pass ─────────────────────────────────────────────────────────────
    if cfg.glow {
        let gc = cfg.glow_color.as_deref().unwrap_or(&cfg.color);
        let [gr, gg, gb, _] = hex_to_rgba(gc);
        let mut glow_layer = RgbaImage::new(fw, fh);
        draw_text_mut(
            &mut glow_layer,
            Rgba([gr, gg, gb, (r.opacity * 180.0) as u8]),
            r.x,
            r.y,
            scale,
            &font,
            &cfg.content,
        );
        let sigma = (cfg.glow_radius as f32 / 2.5).max(1.0);
        let blurred = imageops::blur(&glow_layer, sigma);
        composite_additive(frame, &blurred, 1.0);
    }

    // ── Shadow pass ───────────────────────────────────────────────────────────
    if cfg.shadow {
        let [sr, sg, sb, _] = hex_to_rgba(&cfg.shadow_color);
        let sx = r.x + cfg.shadow_offset[0];
        let sy = r.y + cfg.shadow_offset[1];
        let mut shadow_layer = RgbaImage::new(fw, fh);
        draw_text_mut(
            &mut shadow_layer,
            Rgba([sr, sg, sb, (r.opacity * 165.0) as u8]),
            sx,
            sy,
            scale,
            &font,
            &cfg.content,
        );
        if cfg.shadow_blur > 0 {
            let sigma = (cfg.shadow_blur as f32 / 2.5).max(1.0);
            let blurred = imageops::blur(&shadow_layer, sigma);
            composite(frame, &blurred, r.opacity);
        } else {
            composite(frame, &shadow_layer, r.opacity);
        }
    }

    // ── Text ──────────────────────────────────────────────────────────────────
    draw_text_mut(
        frame,
        Rgba([cr, cg, cb, 255]),
        r.x,
        r.y,
        scale,
        &font,
        &cfg.content,
    );
    // Re-blend if opacity < 1 by drawing to temp and compositing
    if r.opacity < 0.999 {
        let mut tmp = RgbaImage::new(fw, fh);
        draw_text_mut(
            &mut tmp,
            Rgba([cr, cg, cb, 255]),
            r.x,
            r.y,
            scale,
            &font,
            &cfg.content,
        );
        composite(frame, &tmp, r.opacity);
    }
}
