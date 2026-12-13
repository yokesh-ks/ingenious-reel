use image::{Rgba, RgbaImage};

use crate::config::{hex_to_rgba, BackgroundConfig};

pub fn render_background(config: &BackgroundConfig, width: u32, height: u32) -> RgbaImage {
    match config.kind.as_str() {
        "gradient" if !config.colors.is_empty() => gradient(config, width, height),
        "image" if config.source.is_some() => from_image(config, width, height),
        _ => solid(config, width, height),
    }
}

fn solid(config: &BackgroundConfig, width: u32, height: u32) -> RgbaImage {
    let [r, g, b, a] = hex_to_rgba(&config.color);
    RgbaImage::from_pixel(width, height, Rgba([r, g, b, a]))
}

fn gradient(config: &BackgroundConfig, width: u32, height: u32) -> RgbaImage {
    use std::f32::consts::PI;

    let stops: Vec<[f32; 3]> = config
        .colors
        .iter()
        .map(|c| {
            let [r, g, b, _] = hex_to_rgba(c);
            [r as f32, g as f32, b as f32]
        })
        .collect();

    let n = stops.len();
    let angle = config.angle * PI / 180.0;
    let dx = angle.cos();
    let dy = angle.sin();

    let mut img = RgbaImage::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let nx = x as f32 / width as f32;
            let ny = y as f32 / height as f32;
            let raw = nx * dx + ny * dy;

            // Normalize raw to [0,1] over the range [-1, 1] it can hit
            let raw_min = (0.0_f32).min(dx) + (0.0_f32).min(dy);
            let raw_max = (1.0_f32 * dx).max(0.0) + (1.0_f32 * dy).max(0.0);
            let t = if raw_max > raw_min {
                ((raw - raw_min) / (raw_max - raw_min)).clamp(0.0, 1.0)
            } else {
                0.0
            };

            // Map t to stop pair
            let seg = (t * (n - 1) as f32).floor() as usize;
            let seg = seg.min(n - 2);
            let local_t = t * (n - 1) as f32 - seg as f32;

            let a = &stops[seg];
            let b = &stops[seg + 1];
            let r = (a[0] + (b[0] - a[0]) * local_t) as u8;
            let g = (a[1] + (b[1] - a[1]) * local_t) as u8;
            let bl = (a[2] + (b[2] - a[2]) * local_t) as u8;
            img.put_pixel(x, y, Rgba([r, g, bl, 255]));
        }
    }
    img
}

fn from_image(config: &BackgroundConfig, width: u32, height: u32) -> RgbaImage {
    let path = config.source.as_deref().unwrap();
    image::open(path)
        .map(|img| {
            img.resize_exact(width, height, image::imageops::FilterType::Lanczos3)
                .to_rgba8()
        })
        .unwrap_or_else(|_| RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 255])))
}
