# minhash

Version 0.1.0

Rust MinHash signatures for estimating the similarity of word trigram sets.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| datasketch 2.0.0 | **91.67%** | 5.42×–24.63× | 4/4 | 4/4 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-minhash.git --branch main minhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = minhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<Vec<u64>>` holds 128 minima, each a 32-bit value stored as `u64`. The fraction of equal entries at matching positions estimates the Jaccard similarity of the trigram sets.

The algorithm uses the affine32 permutations from datasketch 2.0.0 with seed 1. Repeating an existing trigram leaves the minima unchanged.

Text preparation uses Unicode 16.0 for NFKC, case folding and word categories, matching Python 3.14. Use the same Unicode tables for indexing and lookup to keep word boundaries consistent.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. datasketch 2.0.0

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| ASCII 305 B | **95.94% less** | 24.63× | 14.263 | 351.271 |
| Latin 6272 B | **92.14% less** | 12.72× | 421.897 | 5,364.546 |
| Unicode 7920 B | **81.54% less** | 5.42× | 604.714 | 3,276.572 |
| Long 34788 B | **91.20% less** | 11.37× | 1,906.156 | 21,664.748 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 25 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| ASCII 305 B | 16.07 | 1989.8 | 70,111 |
| Latin 6272 B | 651.8 | 7200.6 | 2370.2 |
| Unicode 7920 B | 1738.3 | 7997.0 | 1653.7 |
| Long 34788 B | 2612.9 | 46,004 | 524.6 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 18.28 | 754.6 | 2.09 | 86.82 | 1.37 | 7.20 |
| Latin 6272 B | 465.2 | 5107.4 | 2.24 | 87.07 | 1.52 | 7.20 |
| Unicode 7920 B | 579.4 | 3884.9 | 2.30 | 86.73 | 1.58 | 7.20 |
| Long 34788 B | 2068.6 | 21,355 | 2.24 | 88.60 | 1.52 | 7.40 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 305 | 2,353 | 2,353 | 3 / 4 | 2,353 | 1,024 |
| Latin 6272 B | 6,272 | 40,064 | 40,064 | 3 / 9 | 40,064 | 1,024 |
| Unicode 7920 B | 7,920 | 41,712 | 41,712 | 3 / 9 | 41,712 | 1,024 |
| Long 34788 B | 34,788 | 132,096 | 132,096 | 2 / 11 | 132,096 | 1,024 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 46.81 | 20.39 | 18.00 | 0.276 | 99.69% | 3505 | 0 | 1 |
| Latin 6272 B | 483.9 | 14.18 | 465.2 | 0 | 100.01% | 118 | 0 | 0 |
| Unicode 7920 B | 686.0 | 12.49 | 579.4 | 0 | 99.94% | 82 | 0 | 1 |
| Long 34788 B | 2062.9 | 17.40 | 2068.6 | 0 | 100.01% | 26 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 1.86 | 2.09 | 1.32 | 132 | 0 |
| Latin 6272 B | 1.87 | 2.24 | 1.47 | 132 | 0 |
| Unicode 7920 B | 1.80 | 2.30 | 1.54 | 132 | 0 |
| Long 34788 B | 1.84 | 2.24 | 1.48 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Latin 6272 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Unicode 7920 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| Long 34788 B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with datasketch 2.1.0 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 309.4 | 22,922 | 2885.9 | 87.53 | yes |
| Latin 6272 B | 4400.5 | 9148.9 | 4400.4 | 87.33 | yes |
| Unicode 7920 B | 3389.3 | 6298.0 | 3367.2 | 87.15 | yes |
| Long 34788 B | 19,609 | 42,479 | 19,178 | 89.14 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Input sizes count UTF-8 bytes before normalization. The cases cover ASCII, Portuguese, mixed scripts and a longer sequence of numbered entries.

The reference normalizes and splits the full text with Python 3.14, constructs the word trigrams, runs datasketch with 128 affine32 permutations and seed 1, and returns all 128 minima. All four complete signatures matched.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The 128 affine coefficient pairs are fixed for seed 1. Rust streams the three word slices and two spaces into the digest and updates 128 running minima in place. The working set for the permutations stays fixed as the number of trigrams grows, while the normalized text still scales with input size.

`perceptual_core::text::with_words` borrows lowercase ASCII directly and converts uppercase ASCII in a single copy. For other input, it skips full normalization only when the Unicode quick check confirms NFKC for the entire string.

### Core dependency

Cargo fetches `perceptual-core` with the `text` feature. MinHash and SimHash share its Unicode tables for normalization, case folding and word boundaries. Cargo selects a compatible version from the `release/0.1` branch. If your application stores signatures, keep its `Cargo.lock` under version control and check existing signatures before updating dependencies.

**Compatibility.** The suite checks all 128 minima and the absence of a result for short inputs. All 105,494 cases match the reference. They include 99,825 sequences from the five columns of the Unicode 16 normalization suite, each embedded in a word context. A separate check covers every Unicode scalar in four contexts for a total of 4,448,256 word preparation checks.

### Lossless index storage

Each affine32 minimum fits in 32 bits. Storing 128 unsigned 32-bit values takes 512 bytes instead of 1,024. Widen each value back to 64 bits when reading the signature.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/ekzhu/datasketch>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-minhash/blob/main/LICENSE).
