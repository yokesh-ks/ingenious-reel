use image::RgbaImage;

pub fn apply_motion_blur(frame: &RgbaImage, strength: f32) -> RgbaImage {
    if strength <= 0.0 {
        return frame.clone();
    }
    let (w, h) = frame.dimensions();
    let kernel_len = ((strength * 20.0) as usize).max(3) | 1; // ensure odd
    let half = kernel_len / 2;
    let weight = 1.0 / kernel_len as f32;

    let mut result = RgbaImage::new(w, h);

    for y in 0..h {
        for x in 0..w {
            let mut r = 0.0_f32;
            let mut g = 0.0_f32;
            let mut b = 0.0_f32;
            for k in 0..kernel_len {
                let sx = (x as i64 + k as i64 - half as i64).clamp(0, w as i64 - 1) as u32;
                let p = frame.get_pixel(sx, y);
                r += p[0] as f32 * weight;
                g += p[1] as f32 * weight;
                b += p[2] as f32 * weight;
            }
            result.put_pixel(x, y, image::Rgba([r as u8, g as u8, b as u8, 255]));
        }
    }
    result
}

pub fn apply_directional_motion_blur(
    frame: &RgbaImage,
    dx: f32,
    dy: f32,
    strength: f32,
) -> RgbaImage {
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 0.5 {
        return frame.clone();
    }

    let (w, h) = frame.dimensions();
    let kernel_len = (dist * strength) as usize;
    let kernel_len = kernel_len.max(3) | 1;
    let half = kernel_len / 2;
    let weight = 1.0 / kernel_len as f32;
    let nx = dx / dist;
    let ny = dy / dist;

    let mut result = RgbaImage::new(w, h);

    for y in 0..h {
        for x in 0..w {
            let mut r = 0.0_f32;
            let mut g = 0.0_f32;
            let mut b = 0.0_f32;
            for k in 0..kernel_len {
                let t = k as f32 - half as f32;
                let sx = (x as f32 + t * nx).clamp(0.0, w as f32 - 1.0) as u32;
                let sy = (y as f32 + t * ny).clamp(0.0, h as f32 - 1.0) as u32;
                let p = frame.get_pixel(sx, sy);
                r += p[0] as f32 * weight;
                g += p[1] as f32 * weight;
                b += p[2] as f32 * weight;
            }
            result.put_pixel(x, y, image::Rgba([r as u8, g as u8, b as u8, 255]));
        }
    }
    result
}
