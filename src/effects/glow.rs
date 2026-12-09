use image::{RgbaImage, imageops};

use crate::config::GlowConfig;

pub fn apply_glow(frame: &RgbaImage, cfg: &GlowConfig) -> RgbaImage {
    if !cfg.enabled || cfg.intensity <= 0.0 {
        return frame.clone();
    }

    let sigma = (cfg.radius as f32 / 2.5).max(1.0);
    let blurred = imageops::blur(frame, sigma);

    let mut result = frame.clone();
    for (p, b) in result.pixels_mut().zip(blurred.pixels()) {
        p[0] = (p[0] as f32 + b[0] as f32 * cfg.intensity).min(255.0) as u8;
        p[1] = (p[1] as f32 + b[1] as f32 * cfg.intensity).min(255.0) as u8;
        p[2] = (p[2] as f32 + b[2] as f32 * cfg.intensity).min(255.0) as u8;
    }
    result
}
