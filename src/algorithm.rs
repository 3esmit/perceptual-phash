//! ImageHash pHash compares the lowest 8×8 DCT coefficients, including DC,
//! with their median after resizing the grayscale image to 32×32.

use perceptual_core::math::{dct2, median};
use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 32, 32);
    let low = dct2(&gray);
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
