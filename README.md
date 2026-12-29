# phash

Version 0.1.0

Rust implementation of the 64-bit ImageHash perceptual hash using a two-dimensional DCT.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| ImageHash 4.3.2 | **66.24%** | 2.66×–6.39× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-phash.git --branch main phash
```

```rust
use phash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = phash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The transform runs on a 32×32 grayscale thumbnail. The lowest 8×8 coefficients, including the constant term, set bits when they exceed their median.

The 32-point transform follows SciPy 1.17.0 pocketfft in pure Rust. The column pass precedes the row pass. See [pocketfft license](POCKETFFT-LICENSE).

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. ImageHash 4.3.2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **84.35% less** | 6.39× | 24.511 | 156.571 |
| 512×512 noise | **73.09% less** | 3.72× | 839.472 | 3,118.999 |
| 512×512 pattern | **62.42% less** | 2.66× | 918.263 | 2,443.257 |
| 640×480 noise | **63.64% less** | 2.75× | 964.784 | 2,653.12 |
| 1024×1024 noise | **66.24% less** | 2.96× | 3,479.649 | 10,308.198 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 90.10 | 645.8 | 40,798 |
| 512×512 noise | 1222.8 | 6215.0 | 1191.2 |
| 512×512 pattern | 1422.3 | 4071.0 | 1089.0 |
| 640×480 noise | 1541.3 | 6056.9 | 1036.5 |
| 1024×1024 noise | 4369.3 | 14,269 | 287.4 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 29.10 | 217.3 | 2.05 | 47.27 | 1.32 | 7.20 |
| 512×512 noise | 924.8 | 3374.4 | 3.20 | 49.00 | 2.46 | 8.50 |
| 512×512 pattern | 911.7 | 2614.2 | 2.95 | 49.00 | 2.23 | 8.50 |
| 640×480 noise | 1040.7 | 3334.0 | 3.31 | 49.29 | 2.58 | 8.55 |
| 1024×1024 noise | 8516.8 | 10,520 | 6.21 | 55.18 | 5.48 | 12.24 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 9,920 | 7,296 | 8 / 0 | 7,856 | 40 |
| 512×512 noise | 786,432 | 292,552 | 279,680 | 8 / 0 | 280,240 | 40 |
| 512×512 pattern | 786,432 | 292,552 | 279,680 | 8 / 0 | 280,240 | 40 |
| 640×480 noise | 921,600 | 352,364 | 323,712 | 8 / 0 | 324,272 | 40 |
| 1024×1024 noise | 3,145,728 | 1,107,080 | 1,082,496 | 8 / 0 | 1,083,056 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 99.93 | 478.1 | 29.10 | 0 | 100.01% | 2039 | 1 | 0 |
| 512×512 noise | 1098.2 | 893.4 | 924.8 | 0 | 99.78% | 59 | 0 | 2 |
| 512×512 pattern | 1245.0 | 816.8 | 910.7 | 1.02 | 100.01% | 54 | 0 | 0 |
| 640×480 noise | 3931.9 | 911.0 | 1040.7 | 0 | 100.01% | 51 | 0 | 0 |
| 1024×1024 noise | 4448.6 | 862.2 | 8453.4 | 63.43 | 100.00% | 14 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.05 | 1.28 | 132 | 2,624 |
| 512×512 noise | 2.68 | 3.20 | 2.42 | 132 | 12,872 |
| 512×512 pattern | 2.55 | 2.95 | 2.18 | 132 | 12,872 |
| 640×480 noise | 2.86 | 3.31 | 2.54 | 132 | 27,844 |
| 1024×1024 noise | 4.93 | 6.21 | 5.43 | 132 | 24,584 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with ImageHash 5.0.3 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 115.7 | 278.4 | 142.3 | 47.44 | yes |
| 512×512 noise | 2015.0 | 11,266 | 3090.1 | 49.23 | yes |
| 512×512 pattern | 2223.2 | 6311.0 | 5224.2 | 49.23 | yes |
| 640×480 noise | 2670.7 | 4353.0 | 2814.5 | 49.54 | yes |
| 1024×1024 noise | 9888.8 | 10,656 | 9630.5 | 55.31 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

ImageHash computes a full 32×32 transform before slicing the result. Rust retains eight values from each column, leaving only eight rows for the second pass. Its fixed-size transform uses precomputed rotations and preserves pocketfft’s sequence of additions because changing their order can flip bits on symmetric images with nearly tied coefficients.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>
- <https://github.com/python-pillow/Pillow/blob/13.0.0/src/libImaging/Resample.c>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-phash/blob/main/LICENSE).
