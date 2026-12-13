use std::collections::HashMap;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use image::{imageops, GrayImage, RgbaImage};

#[derive(Parser)]
#[command(name = "compare", about = "Ingenious Reel — SSIM frame comparator")]
struct Args {
    #[arg(long)]
    reference: PathBuf,

    #[arg(long)]
    rendered: PathBuf,

    #[arg(long, default_value = "./compare")]
    output: PathBuf,

    #[arg(long, default_value_t = 0.75)]
    threshold: f32,

    #[arg(long, default_value_t = 20)]
    samples: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    std::fs::create_dir_all(&args.output)?;

    let ref_frames = collect_frames(&args.reference)?;
    let rnd_frames = collect_frames(&args.rendered)?;

    if ref_frames.is_empty() {
        anyhow::bail!("No reference frames in {}", args.reference.display());
    }
    if rnd_frames.is_empty() {
        anyhow::bail!("No rendered frames in {}", args.rendered.display());
    }

    let n_total = ref_frames.len().min(rnd_frames.len());
    let step = (n_total / args.samples).max(1);
    let indices: Vec<usize> = (0..n_total).step_by(step).take(args.samples).collect();

    println!(
        "Comparing {} frame pairs  (threshold={:.2})",
        indices.len(),
        args.threshold
    );
    println!(
        "  Reference: {} frames   Rendered: {} frames",
        ref_frames.len(),
        rnd_frames.len()
    );
    println!();

    let mut results: HashMap<String, f64> = HashMap::new();
    let mut rows: Vec<RgbaImage> = vec![];

    for &i in &indices {
        let ref_img = image::open(&ref_frames[i])?.to_rgb8();
        let rnd_img = image::open(&rnd_frames[i])?.to_rgb8();

        let (w, h) = ref_img.dimensions();
        let rnd_img = image::imageops::resize(&rnd_img, w, h, imageops::FilterType::Lanczos3);

        let ref_rgba: RgbaImage = image::DynamicImage::ImageRgb8(ref_img.clone()).to_rgba8();
        let rnd_rgba: RgbaImage = image::DynamicImage::ImageRgb8(rnd_img.clone()).to_rgba8();

        let ref_gray: GrayImage = image::DynamicImage::ImageRgb8(ref_img.clone()).to_luma8();
        let rnd_gray: GrayImage = image::DynamicImage::ImageRgb8(rnd_img.clone()).to_luma8();
        let score = compute_ssim(&ref_gray, &rnd_gray);

        let key = format!("frame_{:06}", i);
        results.insert(key.clone(), score);

        let diff = diff_heatmap(&ref_rgba, &rnd_rgba);
        rows.push(contact_row(&ref_rgba, &rnd_rgba, &diff, score, &key));

        let mark = if score >= args.threshold as f64 {
            "✓"
        } else {
            "✗"
        };
        let bar_len = (score * 20.0) as usize;
        let bar = "█".repeat(bar_len) + &"░".repeat(20 - bar_len);
        println!("  {} {}  [{}]  {:.4}", mark, key, bar, score);
    }

    // Write contact sheet
    if !rows.is_empty() {
        let total_h: u32 = rows.iter().map(|r| r.height()).sum();
        let w = rows[0].width();
        let mut sheet = RgbaImage::new(w, total_h);
        let mut y_off = 0u32;
        for row in &rows {
            imageops::overlay(&mut sheet, row, 0, y_off as i64);
            y_off += row.height();
        }
        let sheet_path = args.output.join("comparison.png");
        sheet.save(&sheet_path)?;
        println!("\nContact sheet → {}", sheet_path.display());
    }

    let scores: Vec<f64> = results.values().copied().collect();
    let mean = scores.iter().sum::<f64>() / scores.len() as f64;
    let min = scores.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let passed = scores.iter().all(|&s| s >= args.threshold as f64);

    let summary = serde_json::json!({
        "frames_compared": scores.len(),
        "mean_ssim": mean,
        "min_ssim": min,
        "max_ssim": max,
        "threshold": args.threshold,
        "passed": passed,
        "per_frame": results,
    });
    let summary_path = args.output.join("comparison.json");
    std::fs::write(&summary_path, serde_json::to_string_pretty(&summary)?)?;

    println!("\nMean SSIM : {:.4}", mean);
    println!("Min  SSIM : {:.4}", min);
    println!("Threshold : {:.2}", args.threshold);
    println!(
        "Result    : {}",
        if passed {
            "✓ PASSED"
        } else {
            "✗ BELOW THRESHOLD"
        }
    );
    println!("Summary   → {}", summary_path.display());
    Ok(())
}

// ── SSIM ──────────────────────────────────────────────────────────────────────

fn compute_ssim(a: &GrayImage, b: &GrayImage) -> f64 {
    let n = (a.width() * a.height()) as f64;
    let pa: Vec<f64> = a.pixels().map(|p| p[0] as f64).collect();
    let pb: Vec<f64> = b.pixels().map(|p| p[0] as f64).collect();

    let mean_a = pa.iter().sum::<f64>() / n;
    let mean_b = pb.iter().sum::<f64>() / n;

    let var_a = pa.iter().map(|&x| (x - mean_a).powi(2)).sum::<f64>() / n;
    let var_b = pb.iter().map(|&x| (x - mean_b).powi(2)).sum::<f64>() / n;
    let cov = pa
        .iter()
        .zip(pb.iter())
        .map(|(&x, &y)| (x - mean_a) * (y - mean_b))
        .sum::<f64>()
        / n;

    let c1 = (0.01 * 255.0_f64).powi(2);
    let c2 = (0.03 * 255.0_f64).powi(2);

    (2.0 * mean_a * mean_b + c1) * (2.0 * cov + c2)
        / ((mean_a.powi(2) + mean_b.powi(2) + c1) * (var_a + var_b + c2))
}

// ── Diff heatmap ──────────────────────────────────────────────────────────────

fn diff_heatmap(a: &RgbaImage, b: &RgbaImage) -> RgbaImage {
    let (w, h) = a.dimensions();
    let mut diff = image::GrayImage::new(w, h);

    let mut max_d = 0.0_f32;
    let mut vals = vec![0.0f32; (w * h) as usize];
    for (i, (pa, pb)) in a.pixels().zip(b.pixels()).enumerate() {
        let d = ((pa[0] as f32 - pb[0] as f32).powi(2)
            + (pa[1] as f32 - pb[1] as f32).powi(2)
            + (pa[2] as f32 - pb[2] as f32).powi(2))
        .sqrt();
        vals[i] = d;
        if d > max_d {
            max_d = d;
        }
    }

    for (i, p) in diff.pixels_mut().enumerate() {
        p[0] = if max_d > 0.0 {
            (vals[i] / max_d * 255.0) as u8
        } else {
            0
        };
    }

    // Turbo-ish colourmap: map [0,255] grey → RGB
    let mut heat = RgbaImage::new(w, h);
    for (p_grey, p_heat) in diff.pixels().zip(heat.pixels_mut()) {
        let t = p_grey[0] as f32 / 255.0;
        let r = ((-4.0 * (t - 0.75).powi(2) + 1.0).clamp(0.0, 1.0) * 255.0) as u8;
        let g = ((-4.0 * (t - 0.5).powi(2) + 1.0).clamp(0.0, 1.0) * 255.0) as u8;
        let b = ((-4.0 * (t - 0.25).powi(2) + 1.0).clamp(0.0, 1.0) * 255.0) as u8;
        *p_heat = image::Rgba([r, g, b, 255]);
    }
    heat
}

// ── Contact sheet row ─────────────────────────────────────────────────────────

fn contact_row(
    reference: &RgbaImage,
    rendered: &RgbaImage,
    diff: &RgbaImage,
    score: f64,
    label: &str,
) -> RgbaImage {
    let thumb_w = 480u32;
    let (orig_w, orig_h) = reference.dimensions();
    let thumb_h = orig_h * thumb_w / orig_w;

    let r = image::imageops::resize(reference, thumb_w, thumb_h, imageops::FilterType::Lanczos3);
    let n = image::imageops::resize(rendered, thumb_w, thumb_h, imageops::FilterType::Lanczos3);
    let d = image::imageops::resize(diff, thumb_w, thumb_h, imageops::FilterType::Lanczos3);

    let sep_w = 2u32;
    let total_w = thumb_w * 3 + sep_w * 2;
    let mut row = RgbaImage::new(total_w, thumb_h);

    // Fill background
    for p in row.pixels_mut() {
        *p = image::Rgba([20, 20, 20, 255]);
    }

    imageops::overlay(&mut row, &r, 0, 0);
    imageops::overlay(&mut row, &n, (thumb_w + sep_w) as i64, 0);
    imageops::overlay(&mut row, &d, (thumb_w * 2 + sep_w * 2) as i64, 0);

    // Label strip at top-left
    let _ = label;
    let _ = score; // labels need TTF — omitted for binary size
    row
}

// ── Frame discovery ───────────────────────────────────────────────────────────

fn collect_frames(dir: &PathBuf) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            matches!(
                p.extension().and_then(|e| e.to_str()),
                Some("png") | Some("jpg")
            )
        })
        .collect();
    files.sort();
    Ok(files)
}
