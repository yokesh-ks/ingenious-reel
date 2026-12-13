use image::{imageops, RgbaImage};

use crate::config::{hex_to_rgba, ImageLayerConfig};
use crate::easing;

pub fn render_image_layer(
    frame: &mut RgbaImage,
    cfg: &ImageLayerConfig,
    t: f32,
    scene_duration: f32,
) {
    let img = match image::open(&cfg.source) {
        Ok(i) => i,
        Err(_) => return,
    };

    let (fw, fh) = frame.dimensions();
    let orig_w = img.width();
    let orig_h = img.height();
    let new_w = ((orig_w as f32 * cfg.scale) as u32).max(1);
    let new_h = ((orig_h as f32 * cfg.scale) as u32).max(1);

    let mut src = img
        .resize_exact(new_w, new_h, imageops::FilterType::Lanczos3)
        .to_rgba8();

    // ── Animate opacity + offset ───────────────────────────────────────────
    let mut opacity = cfg.opacity;
    let mut dx = 0_i32;
    let mut dy = 0_i32;

    let ain = &cfg.animation;
    if ain.kind != "none" && ain.duration_s > 0.0 {
        let t_in = ((t - ain.delay_s) / ain.duration_s).clamp(0.0, 1.0);
        if t_in < 1.0 {
            let p = easing::apply(t_in, &ain.easing);
            opacity *= p;
            let slide = ((1.0 - p) * fh as f32 * 0.08) as i32;
            match ain.kind.as_str() {
                "slide_up" => dy = slide,
                "slide_down" => dy = -slide,
                "slide_left" => dx = ((1.0 - p) * fw as f32 * 0.08) as i32,
                "slide_right" => dx = -((1.0 - p) * fw as f32 * 0.08) as i32,
                _ => {}
            }
        }
    }

    let aout = &cfg.exit_animation;
    if aout.kind != "none" && aout.duration_s > 0.0 {
        let t_out = ((scene_duration - t) / aout.duration_s).clamp(0.0, 1.0);
        if t_out < 1.0 {
            opacity *= easing::apply(t_out, &aout.easing);
        }
    }

    if opacity <= 0.0 {
        return;
    }

    // ── Apply tint ─────────────────────────────────────────────────────────
    if cfg.tint_strength > 0.0 {
        if let Some(tc) = &cfg.tint_color {
            let [tr, tg, tb, _] = hex_to_rgba(tc);
            for p in src.pixels_mut() {
                let s = cfg.tint_strength;
                p[0] = (p[0] as f32 * (1.0 - s) + tr as f32 * s) as u8;
                p[1] = (p[1] as f32 * (1.0 - s) + tg as f32 * s) as u8;
                p[2] = (p[2] as f32 * (1.0 - s) + tb as f32 * s) as u8;
            }
        }
    }

    // ── Position ───────────────────────────────────────────────────────────
    let base_x = (cfg.position[0] * fw as f32) as i32 - new_w as i32 / 2 + dx;
    let base_y = (cfg.position[1] * fh as f32) as i32 - new_h as i32 / 2 + dy;

    // Clip to frame
    let ix0 = base_x.max(0) as u32;
    let iy0 = base_y.max(0) as u32;
    let ix1 = (base_x + new_w as i32).min(fw as i32) as u32;
    let iy1 = (base_y + new_h as i32).min(fh as i32) as u32;
    if ix0 >= ix1 || iy0 >= iy1 {
        return;
    }

    let sx0 = (ix0 as i32 - base_x) as u32;
    let sy0 = (iy0 as i32 - base_y) as u32;

    for dy in 0..(iy1 - iy0) {
        for dx in 0..(ix1 - ix0) {
            let sp = src.get_pixel(sx0 + dx, sy0 + dy);
            let dp = frame.get_pixel_mut(ix0 + dx, iy0 + dy);
            let a = (sp[3] as f32 / 255.0) * opacity;
            dp[0] = (dp[0] as f32 * (1.0 - a) + sp[0] as f32 * a).min(255.0) as u8;
            dp[1] = (dp[1] as f32 * (1.0 - a) + sp[1] as f32 * a).min(255.0) as u8;
            dp[2] = (dp[2] as f32 * (1.0 - a) + sp[2] as f32 * a).min(255.0) as u8;
            dp[3] = 255;
        }
    }
}
