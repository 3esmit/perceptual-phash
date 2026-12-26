//! ImageHash pHash compares the lowest 8×8 DCT coefficients, including DC,
//! with their median after resizing the grayscale image to 32×32.

use crate::dct::low_dct;
use perceptual_core::math::median;
use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 32, 32);
    // scipy.fftpack.dct runs down columns first. Reversing the two
    // passes changes the rounding on symmetric images.
    let mut rows = [[0.; 32]; 8];
    for x in 0..32 {
        let column = std::array::from_fn(|y| f64::from(gray[y * 32 + x]));
        for (row, value) in rows.iter_mut().zip(low_dct(column)) {
            row[x] = value;
        }
    }
    let mut low = [0.; 64];
    for (block, row) in low.chunks_exact_mut(8).zip(rows) {
        block.copy_from_slice(&low_dct(row)[..8]);
    }
    let threshold = median(&low);
    vec![pack_hex(low.iter().map(|&value| value > threshold))]
}

#[test]
fn matches_imagehash_for_ties_and_asymmetric_pattern() {
    let mut pixels = [0; 32 * 32 * 3];
    let fingerprint = |pixels: &[u8]| {
        hash(&crate::Rgb {
            width: 32,
            height: 32,
            pixels,
        })
    };
    assert_eq!(fingerprint(&pixels), ["0000000000000000"]);
    for (i, rgb) in pixels.chunks_exact_mut(3).enumerate() {
        let (x, y) = (i % 32, i / 32);
        rgb.fill((37 * x + 17 * y + x * y) as u8);
    }
    assert_eq!(fingerprint(&pixels), ["fd0c465400efef2c"]);
}

#[test]
fn matches_scipy_on_nearly_tied_coefficients() {
    for (style, expected) in ["8005000500500050", "96696887659a9e59", "d5fc55f855f05500"]
        .into_iter()
        .enumerate()
    {
        let mut pixels = Vec::new();
        for y in 0_i32..32 {
            for x in 0_i32..32 {
                let v = match style {
                    0 => 255 * ((x / 8 + y / 8) % 2),
                    1 => 255 * i32::from((x - 16).pow(2) + (y - 16).pow(2) < 100),
                    _ => ((x + 2 * y) % 3) * 127,
                };
                pixels.extend_from_slice(&[v as u8; 3]);
            }
        }
        let image = crate::Rgb {
            width: 32,
            height: 32,
            pixels: &pixels,
        };
        assert_eq!(hash(&image), [expected]);
    }
}
