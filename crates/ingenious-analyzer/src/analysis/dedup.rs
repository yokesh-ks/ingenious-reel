// FrameDeduplicator: 16×16 perceptual hash (dHash), configurable threshold.
// Uses the existing `image` crate (already in Cargo.toml) for image loading.

use anyhow::Result;
use image::imageops::FilterType;
use std::path::Path;

/// Compute a 16×16 difference hash (dHash) for an image file.
/// Returns a 256-bit hash as a [u64; 4].
pub fn dhash(path: &Path) -> Result<[u64; 4]> {
    let img = image::open(path)?.to_luma8();
    // Resize to 17×16 so we get 16 column differences per row.
    let small = image::imageops::resize(&img, 17, 16, FilterType::Lanczos3);

    let mut hash = [0u64; 4];
    for y in 0..16u32 {
        for x in 0..16u32 {
            let left = small.get_pixel(x, y)[0];
            let right = small.get_pixel(x + 1, y)[0];
            let bit_index = (y * 16 + x) as usize;
            let word = bit_index / 64;
            let bit = bit_index % 64;
            if left < right {
                hash[word] |= 1u64 << bit;
            }
        }
    }
    Ok(hash)
}

/// Count the number of differing bits between two 256-bit hashes.
pub fn hamming_distance(a: &[u64; 4], b: &[u64; 4]) -> u32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x ^ y).count_ones())
        .sum()
}

/// Return true if two hashes are "similar" (Hamming distance ≤ threshold).
/// A threshold of 10 is a reasonable default for near-duplicate detection.
pub fn is_duplicate(a: &[u64; 4], b: &[u64; 4], threshold: u32) -> bool {
    hamming_distance(a, b) <= threshold
}

/// Deduplicate a list of image paths, returning only the frames that are
/// sufficiently different from all previously kept frames.
pub fn deduplicate(paths: &[&Path], threshold: u32) -> Result<Vec<std::path::PathBuf>> {
    let mut kept: Vec<(std::path::PathBuf, [u64; 4])> = Vec::new();

    for &path in paths {
        let hash = match dhash(path) {
            Ok(h) => h,
            Err(_) => {
                // Cannot hash — keep the frame rather than silently drop it.
                kept.push((path.to_owned(), [0; 4]));
                continue;
            }
        };

        let is_dup = kept
            .iter()
            .any(|(_, kh)| is_duplicate(&hash, kh, threshold));
        if !is_dup {
            kept.push((path.to_owned(), hash));
        }
    }

    Ok(kept.into_iter().map(|(p, _)| p).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hamming_distance_identical() {
        let h = [0xDEADBEEF_u64, 0, 0, 0];
        assert_eq!(hamming_distance(&h, &h), 0);
    }

    #[test]
    fn hamming_distance_all_different() {
        let a = [u64::MAX; 4];
        let b = [0u64; 4];
        assert_eq!(hamming_distance(&a, &b), 256);
    }

    #[test]
    fn is_duplicate_at_zero_distance() {
        let h = [1u64, 2, 3, 4];
        assert!(is_duplicate(&h, &h, 0));
    }

    #[test]
    fn is_duplicate_exceeds_threshold() {
        let a = [u64::MAX; 4];
        let b = [0u64; 4];
        assert!(!is_duplicate(&a, &b, 10));
    }

    #[test]
    fn deduplicate_keeps_all_unhashable_frames() {
        // Unhashable paths skip the duplicate check and are always kept.
        let paths: Vec<std::path::PathBuf> = (0..3)
            .map(|i| std::path::PathBuf::from(format!("/no/img{i}.jpg")))
            .collect();
        let path_refs: Vec<&Path> = paths.iter().map(|p| p.as_path()).collect();
        let result = deduplicate(&path_refs, 10).unwrap();
        // All 3 kept: dhash fails so each bypasses the dedup check.
        assert_eq!(result.len(), 3);
    }
}
