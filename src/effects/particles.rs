use image::{Rgba, RgbaImage};
use imageproc::drawing::draw_filled_circle_mut;
use rand::prelude::*;
use rand::rngs::SmallRng;

use crate::config::{hex_to_rgba, ParticlesConfig};

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    lifetime: f32,
    age: f32,
}

pub struct ParticleSystem {
    config: ParticlesConfig,
    width: u32,
    height: u32,
    particles: Vec<Particle>,
    rng: SmallRng,
}

impl ParticleSystem {
    pub fn new(config: ParticlesConfig, width: u32, height: u32, seed: u64) -> Self {
        let mut rng = SmallRng::seed_from_u64(seed);
        let particles = (0..config.count)
            .map(|_| spawn(&config, width, height, &mut rng, true))
            .collect();
        Self {
            config,
            width,
            height,
            particles,
            rng,
        }
    }

    pub fn update(&mut self, dt: f32) {
        let (w, h) = (self.width, self.height);
        let cfg = &self.config;
        for p in &mut self.particles {
            p.age += dt;
            p.x += p.vx * dt;
            p.vy += cfg.gravity * dt;
            p.y += p.vy * dt;
            if p.age >= p.lifetime {
                *p = spawn(cfg, w, h, &mut self.rng, false);
            }
        }
    }

    pub fn render(&self, frame: &mut RgbaImage) {
        let [cr, cg, cb, _] = hex_to_rgba(&self.config.color);
        for p in &self.particles {
            let life_ratio = p.age / p.lifetime.max(1e-9);
            let alpha = (self.config.opacity * (1.0 - life_ratio) * 255.0).min(255.0) as u8;
            if alpha == 0 {
                continue;
            }
            let r = p.size.max(1.0) as i32;
            let cx = p.x as i32;
            let cy = p.y as i32;
            if cx < 0 || cy < 0 || cx >= self.width as i32 || cy >= self.height as i32 {
                continue;
            }
            draw_filled_circle_mut(frame, (cx, cy), r, Rgba([cr, cg, cb, alpha]));
        }
    }
}

fn spawn(cfg: &ParticlesConfig, w: u32, h: u32, rng: &mut SmallRng, random_age: bool) -> Particle {
    let sa = &cfg.spawn_area;
    let x = (sa[0] + rng.gen::<f32>() * sa[2]) * w as f32;
    let y = (sa[1] + rng.gen::<f32>() * sa[3]) * h as f32;
    let angle = rng.gen::<f32>() * std::f32::consts::TAU;
    let speed = cfg.speed_range[0] + rng.gen::<f32>() * (cfg.speed_range[1] - cfg.speed_range[0]);
    let size = cfg.size_range[0] + rng.gen::<f32>() * (cfg.size_range[1] - cfg.size_range[0]);
    let lifetime =
        cfg.lifetime_range[0] + rng.gen::<f32>() * (cfg.lifetime_range[1] - cfg.lifetime_range[0]);
    let age = if random_age {
        rng.gen::<f32>() * lifetime
    } else {
        0.0
    };
    Particle {
        x,
        y,
        vx: angle.cos() * speed,
        vy: angle.sin() * speed,
        size,
        lifetime,
        age,
    }
}
