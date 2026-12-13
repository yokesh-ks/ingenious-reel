use std::f32::consts::PI;

pub fn apply(t: f32, name: &str) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match name {
        "linear" => t,
        "ease_in_quad" => t * t,
        "ease_out_quad" => t * (2.0 - t),
        "ease_in_out" | "ease_in_out_quad" => {
            if t < 0.5 {
                2.0 * t * t
            } else {
                -1.0 + (4.0 - 2.0 * t) * t
            }
        }
        "ease_in_cubic" => t * t * t,
        "ease_out_cubic" => {
            let u = t - 1.0;
            u * u * u + 1.0
        }
        "ease_in_out_cubic" => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                (t - 1.0) * (2.0 * t - 2.0).powi(2) + 1.0
            }
        }
        "ease_out_expo" => {
            if t >= 1.0 {
                1.0
            } else {
                1.0 - 2.0_f32.powf(-10.0 * t)
            }
        }
        "ease_in_expo" => {
            if t <= 0.0 {
                0.0
            } else {
                2.0_f32.powf(10.0 * t - 10.0)
            }
        }
        "ease_out_back" => {
            let c = 1.70158_f32;
            let u = t - 1.0;
            u * u * ((c + 1.0) * u + c) + 1.0
        }
        "spring" => {
            let omega = 2.0 * PI * 2.0;
            let zeta = 0.4;
            let wd = omega * (1.0_f32 - zeta * zeta).sqrt();
            1.0 - (-zeta * omega * t).exp() * (wd * t).cos()
        }
        _ => t,
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn tween(start: f32, end: f32, t: f32, easing: &str) -> f32 {
    lerp(start, end, apply(t, easing))
}
