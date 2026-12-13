use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Result};
use bitflags::bitflags;
use clap::Parser;
use ffmpeg::codec::flag::Flags as CodecFlags;
use ffmpeg::format::flag::Flags as FmtFlags;
use ffmpeg::format::pixel::Pixel;
use ffmpeg::software::scaling;
use ffmpeg::util::frame::video::Video as FfmpegFrame;
use ffmpeg_next as ffmpeg;
use image::{Rgba, RgbaImage};

use ingenious_reel::config::{IngeniousReelConfig, LayerConfig, SceneConfig};
use ingenious_reel::effects::{apply_glow, apply_motion_blur, ParticleSystem};
use ingenious_reel::layers::{render_background, render_image_layer, render_text_layer};

// ── CLI ───────────────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "renderer", about = "Ingenious Reel — render config.json → MP4")]
struct Args {
    #[arg(long, default_value = "config.json")]
    config: PathBuf,

    #[arg(long)]
    output: Option<PathBuf>,

    #[arg(long, help = "Save JPEG previews every 2s alongside the output")]
    preview: bool,
}

// ── Render flags ──────────────────────────────────────────────────────────────

bitflags! {
    #[derive(Clone, Copy)]
    struct RenderFlags: u8 {
        const PREVIEW   = 0b0000_0001;
        const GLOW      = 0b0000_0010;
        const BLUR      = 0b0000_0100;
        const VIGNETTE  = 0b0000_1000;
        const PARTICLES = 0b0001_0000;
    }
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() -> Result<()> {
    let args = Args::parse();
    let cfg = IngeniousReelConfig::from_file(&args.config)?;

    if cfg.scenes.is_empty() {
        bail!("No scenes defined in config.");
    }

    let out_path = args
        .output
        .unwrap_or_else(|| PathBuf::from(&cfg.output.path));
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let preview_dir = if args.preview {
        let d = out_path
            .parent()
            .unwrap_or(&PathBuf::from("."))
            .join("previews");
        std::fs::create_dir_all(&d)?;
        Some(d)
    } else {
        None
    };

    let [width, height] = cfg.output.resolution;
    let fps = cfg.output.fps;
    let total_duration: f32 = cfg.scenes.iter().map(|s| s.duration_s).sum();
    let total_frames = (total_duration * fps as f32) as usize;

    println!("Ingenious Reel renderer");
    println!("  Config  : {}", args.config.display());
    println!("  Output  : {}", out_path.display());
    println!("  Size    : {}x{} @ {}fps", width, height, fps);
    println!("  Scenes  : {}", cfg.scenes.len());
    println!("  Frames  : {} ({:.1}s)", total_frames, total_duration);
    println!();

    // If audio present, encode video-only first, then mux audio in a second pass
    let has_audio = cfg
        .audio
        .source
        .as_ref()
        .map(|p| std::path::Path::new(p).exists())
        .unwrap_or(false);

    let video_path = if has_audio {
        out_path.with_extension("video_only.mp4")
    } else {
        out_path.clone()
    };

    encode_video(
        &cfg,
        width,
        height,
        fps,
        total_frames,
        &video_path,
        &preview_dir,
    )?;

    if has_audio {
        println!("Muxing audio → {}", out_path.display());
        mux_audio(&video_path, &cfg, &out_path)?;
        std::fs::remove_file(&video_path)?;
    }

    println!("Done.  Output: {}", out_path.display());
    Ok(())
}

// ── Native video encoding (ffmpeg-next) ───────────────────────────────────────

fn encode_video(
    cfg: &IngeniousReelConfig,
    width: u32,
    height: u32,
    fps: u32,
    total_frames: usize,
    out_path: &PathBuf,
    preview_dir: &Option<PathBuf>,
) -> Result<()> {
    ffmpeg::init()?;

    let time_base = ffmpeg::Rational(1, fps as i32);

    let mut octx = ffmpeg::format::output(out_path)?;

    let codec = ffmpeg::encoder::find_by_name("libx264").ok_or_else(|| {
        anyhow::anyhow!(
            "libx264 not found — ensure FFmpeg was built with libx264 (brew install ffmpeg)"
        )
    })?;

    let needs_global_header = octx.format().flags().contains(FmtFlags::GLOBAL_HEADER);

    let (v_stream_idx, mut enc) = {
        let mut ost = octx.add_stream(codec)?;
        let idx = ost.index();

        let ctx = ffmpeg::codec::context::Context::new_with_codec(codec);
        let mut v = ctx.encoder().video()?;
        v.set_width(width);
        v.set_height(height);
        v.set_format(Pixel::YUV420P);
        v.set_time_base(time_base);
        v.set_frame_rate(Some(ffmpeg::Rational(fps as i32, 1)));
        if needs_global_header {
            v.set_flags(CodecFlags::GLOBAL_HEADER);
        }
        let mut opts = ffmpeg::Dictionary::new();
        opts.set("crf", &cfg.output.crf.to_string());
        opts.set("preset", &cfg.output.preset);
        let enc = v.open_with(opts)?;
        ost.set_parameters(&enc);
        (idx, enc)
    };

    let mut scaler = scaling::Context::get(
        Pixel::RGBA,
        width,
        height,
        Pixel::YUV420P,
        width,
        height,
        scaling::flag::Flags::BILINEAR,
    )?;

    octx.write_header()?;
    let ost_tb = octx.stream(v_stream_idx).unwrap().time_base();

    // ── Render loop ───────────────────────────────────────────────────────────
    let mut particle_systems: HashMap<String, ParticleSystem> = HashMap::new();
    let mut frame_idx = 0usize;

    for (s_idx, scene) in cfg.scenes.iter().enumerate() {
        let n_frames = (scene.duration_s * fps as f32) as usize;
        let flags = scene_flags(scene, preview_dir.is_some());

        println!(
            "  [{}/{}] '{}' — {} frames",
            s_idx + 1,
            cfg.scenes.len(),
            scene.id,
            n_frames
        );

        for f_idx in 0..n_frames {
            let t = f_idx as f32 / fps as f32;
            let mut rgba =
                composite_frame(scene, t, width, height, &mut particle_systems, fps, flags);

            // Cross-fade transition
            if s_idx > 0 && scene.transition_in == "fade" {
                let td = scene.transition_in_duration_s;
                if td > 0.0 && t < td {
                    let prev = &cfg.scenes[s_idx - 1];
                    let t_prev = prev.duration_s - (td - t);
                    let prev_frame = composite_frame(
                        prev,
                        t_prev,
                        width,
                        height,
                        &mut particle_systems,
                        fps,
                        flags,
                    );
                    rgba = blend_frames(&prev_frame, &rgba, t / td);
                }
            }

            // Optional JPEG preview
            if flags.contains(RenderFlags::PREVIEW) && frame_idx.is_multiple_of(fps as usize * 2) {
                if let Some(dir) = preview_dir {
                    let _ = rgba.save(dir.join(format!("preview_{:06}.jpg", frame_idx)));
                }
            }

            // RGBA → YUV420P → encode
            let mut src = FfmpegFrame::new(Pixel::RGBA, width, height);
            fill_frame(&mut src, &rgba);
            src.set_pts(Some(frame_idx as i64));

            let mut dst = FfmpegFrame::empty();
            scaler.run(&src, &mut dst)?;
            dst.set_pts(Some(frame_idx as i64));

            enc.send_frame(&dst)?;
            flush_packets(&mut enc, v_stream_idx, time_base, ost_tb, &mut octx)?;

            frame_idx += 1;
            if frame_idx.is_multiple_of(15) || frame_idx == total_frames {
                let pct = frame_idx as f32 / total_frames as f32 * 100.0;
                let bar = "█".repeat((pct / 5.0) as usize) + &"░".repeat(20 - (pct / 5.0) as usize);
                print!(
                    "\r    [{}] {:5.1}%  {}/{}",
                    bar, pct, frame_idx, total_frames
                );
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
        }
    }

    println!();

    // Flush
    enc.send_eof()?;
    flush_packets(&mut enc, v_stream_idx, time_base, ost_tb, &mut octx)?;
    octx.write_trailer()?;
    Ok(())
}

fn fill_frame(dst: &mut FfmpegFrame, src: &RgbaImage) {
    let (width, height) = src.dimensions();
    let raw = src.as_raw();
    let stride = dst.stride(0);
    let data = dst.data_mut(0);
    for row in 0..height as usize {
        let src_offset = row * width as usize * 4;
        let dst_offset = row * stride;
        let copy_len = (width as usize * 4).min(stride);
        data[dst_offset..dst_offset + copy_len]
            .copy_from_slice(&raw[src_offset..src_offset + copy_len]);
    }
}

fn flush_packets(
    enc: &mut ffmpeg::encoder::video::Video,
    stream_idx: usize,
    enc_tb: ffmpeg::Rational,
    ost_tb: ffmpeg::Rational,
    octx: &mut ffmpeg::format::context::Output,
) -> Result<()> {
    let mut pkt = ffmpeg::Packet::empty();
    loop {
        match enc.receive_packet(&mut pkt) {
            Ok(()) => {
                pkt.set_stream(stream_idx);
                pkt.rescale_ts(enc_tb, ost_tb);
                pkt.write_interleaved(octx)?;
            }
            Err(ffmpeg::Error::Other { errno }) if errno == ffmpeg::error::EAGAIN => break,
            Err(ffmpeg::Error::Eof) => break,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

// ── Audio mux (subprocess — only when audio source is present) ────────────────

fn mux_audio(video_path: &PathBuf, cfg: &IngeniousReelConfig, out_path: &PathBuf) -> Result<()> {
    let audio_src = cfg.audio.source.as_ref().unwrap();
    let total: f32 = cfg.scenes.iter().map(|s| s.duration_s).sum();

    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y"])
        .arg("-i")
        .arg(video_path)
        .arg("-i")
        .arg(audio_src);

    let mut filters = vec![];
    if cfg.audio.fade_out_s > 0.0 {
        let st = (total - cfg.audio.fade_out_s).max(0.0);
        filters.push(format!(
            "afade=t=out:st={:.3}:d={:.3}",
            st, cfg.audio.fade_out_s
        ));
    }
    if cfg.audio.fade_in_s > 0.0 {
        filters.push(format!("afade=t=in:st=0:d={:.3}", cfg.audio.fade_in_s));
    }
    if cfg.audio.volume != 1.0 && cfg.audio.volume != 0.0 {
        filters.push(format!("volume={}", cfg.audio.volume));
    }
    if !filters.is_empty() {
        cmd.args(["-af", &filters.join(",")]);
    }

    cmd.args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest"])
        .arg(out_path);

    if !cmd.status()?.success() {
        bail!("ffmpeg audio mux failed");
    }
    Ok(())
}

// ── Scene flags ───────────────────────────────────────────────────────────────

fn scene_flags(scene: &SceneConfig, preview: bool) -> RenderFlags {
    let mut f = RenderFlags::empty();
    if preview {
        f |= RenderFlags::PREVIEW;
    }
    if scene.effects.glow.enabled {
        f |= RenderFlags::GLOW;
    }
    if scene.effects.motion_blur {
        f |= RenderFlags::BLUR;
    }
    if scene.effects.vignette > 0.0 {
        f |= RenderFlags::VIGNETTE;
    }
    if scene.effects.particles.enabled {
        f |= RenderFlags::PARTICLES;
    }
    f
}

// ── Frame compositor ──────────────────────────────────────────────────────────

fn composite_frame(
    scene: &SceneConfig,
    t: f32,
    width: u32,
    height: u32,
    particle_systems: &mut HashMap<String, ParticleSystem>,
    fps: u32,
    flags: RenderFlags,
) -> RgbaImage {
    let mut frame = render_background(&scene.background, width, height);

    for layer in &scene.layers {
        match layer {
            LayerConfig::Text(cfg) => render_text_layer(&mut frame, cfg, t, scene.duration_s),
            LayerConfig::Image(cfg) => render_image_layer(&mut frame, cfg, t, scene.duration_s),
        }
    }

    let fx = &scene.effects;

    if flags.contains(RenderFlags::PARTICLES) {
        let seed = scene
            .id
            .bytes()
            .fold(0u64, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u64));
        let ps = particle_systems
            .entry(scene.id.clone())
            .or_insert_with(|| ParticleSystem::new(fx.particles.clone(), width, height, seed));
        ps.update(1.0 / fps as f32);
        ps.render(&mut frame);
    }

    if flags.contains(RenderFlags::GLOW) {
        frame = apply_glow(&frame, &fx.glow);
    }
    if flags.contains(RenderFlags::BLUR) {
        frame = apply_motion_blur(&frame, fx.motion_blur_strength);
    }
    if flags.contains(RenderFlags::VIGNETTE) {
        apply_vignette(&mut frame, fx.vignette);
    }

    frame
}

fn apply_vignette(frame: &mut RgbaImage, strength: f32) {
    let (w, h) = frame.dimensions();
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 - cx) / cx;
            let dy = (y as f32 - cy) / cy;
            let mask = (1.0 - (dx * dx + dy * dy).sqrt() * strength).clamp(0.0, 1.0);
            let p = frame.get_pixel_mut(x, y);
            p[0] = (p[0] as f32 * mask) as u8;
            p[1] = (p[1] as f32 * mask) as u8;
            p[2] = (p[2] as f32 * mask) as u8;
        }
    }
}

fn blend_frames(a: &RgbaImage, b: &RgbaImage, t: f32) -> RgbaImage {
    let (w, h) = a.dimensions();
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let pa = a.get_pixel(x, y);
            let pb = b.get_pixel(x, y);
            out.put_pixel(
                x,
                y,
                Rgba([
                    (pa[0] as f32 * (1.0 - t) + pb[0] as f32 * t) as u8,
                    (pa[1] as f32 * (1.0 - t) + pb[1] as f32 * t) as u8,
                    (pa[2] as f32 * (1.0 - t) + pb[2] as f32 * t) as u8,
                    255,
                ]),
            );
        }
    }
    out
}
