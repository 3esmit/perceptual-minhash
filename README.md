# perceptual-minhash

Rust MinHash signatures for estimating the similarity of word trigram sets.

## Usage

From a Rust application, point Cargo to your checkout of this library. Adjust the path to its location. Cargo fetches the optimized core automatically.

```sh
cargo add --path ../perceptual-minhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = perceptual_minhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<Vec<u64>>` holds 128 minima, each a 32-bit value stored as `u64`. The fraction of equal entries at matching positions estimates the Jaccard similarity of the trigram sets.

The algorithm uses the affine32 permutations from datasketch 2.0.0 with seed 1. Repeating an existing trigram leaves the minima unchanged.

Text preparation uses Unicode 16.0 for NFKC, case folding and word categories, matching Python 3.14. Changing Unicode versions may change word boundaries and previously stored fingerprints.

## Implementation notes

The 128 affine coefficient pairs are fixed for seed 1. Rust streams the three word slices and two spaces into the digest and updates 128 running minima in place. The working set for the permutations stays fixed as the number of trigrams grows, while the normalized text still scales with input size.

The speedup comes from `perceptual-core::text::with_words`. It borrows lowercase ASCII, uses direct ASCII case conversion where needed and skips full Unicode normalization only when the entire input is known to be in NFKC. The trigram and signature calculations are unchanged.

### Core dependency

Cargo fetches [`perceptual-core` 0.1.1 at `af263ec2`](https://github.com/3esmit/perceptual-core/commit/af263ec2d75f7cc13195be66c73bb2b6fdaedf9e) with the `text` feature. MinHash and SimHash share the same revision. The core fixes all three Unicode table versions. This library works in an isolated checkout without a sibling core directory or a Cargo override. Run `cargo tree -i perceptual-core` here to check the resolved source.

**Compatibility.** The v6 and v7 builds matched the references on 105,494 text cases per API, including 99,825 cases built by placing the five columns of the Unicode 16 normalization test file in a word context. Checks covered the complete word sequence, all 128 MinHash values, all 64 SimHash bits and the absence of a result for short inputs. A separate sweep exercised every Unicode scalar in four contexts for word preparation, with 4,448,256 checks per version.

### Lossless index storage

Each affine32 minimum fits in 32 bits. Storing 128 unsigned 32-bit values takes 512 bytes instead of 1,024. Widen each value back to 64 bits when reading the signature. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 4 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Input sizes count UTF-8 bytes before normalization. The cases cover ASCII, Portuguese, mixed scripts and a longer sequence of numbered entries.

The v7 benchmark loaded the pinned 0.1.1 Git revision directly. Both releases used identical Rust source for text processing.

The reference normalizes and splits the full text with Python 3.14, constructs the word trigrams, runs datasketch with 128 affine32 permutations and seed 1, and returns all 128 minima. All four complete signatures matched.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and datasketch 2.0.0

All 4 outputs matched. Rust had a lower median in 4 of 4 cases. Each row uses 51 warm Rust calls and 25 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 8.83 | 14.26 | 16.07 | 351.3 | 1989.8 | 24.628× | 70,111 |
| Latin 6272 B | 256.2 | 421.9 | 651.8 | 5364.5 | 7200.6 | 12.715× | 2370.2 |
| Unicode 7920 B | 310.0 | 604.7 | 1738.3 | 3276.6 | 7997.0 | 5.418× | 1653.7 |
| Long 34788 B | 1384.3 | 1906.2 | 2612.9 | 21,665 | 46,004 | 11.366× | 524.6 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 18.28 | 754.6 | 2.09 | 86.82 | 1.37 | 7.20 |
| Latin 6272 B | 465.2 | 5107.4 | 2.24 | 87.07 | 1.52 | 7.20 |
| Unicode 7920 B | 579.4 | 3884.9 | 2.30 | 86.73 | 1.58 | 7.20 |
| Long 34788 B | 2068.6 | 21,355 | 2.24 | 88.60 | 1.52 | 7.40 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Earlier optimization study · v5 and v6</summary>

The earlier study compared v5 and v6 using 36 batches of 13 calls per implementation and input. These medians are in µs. Wins count batches with a lower median than the preceding Rust implementation.

| Input | Prior Rust µs | Optimized Rust µs | Reference µs | Time saved vs prior | Reference / optimized | Wins vs prior |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ASCII 305 B | 18.65 | 8.991 | 283.5 | 51.8% | 31.54× | 33/36 |
| Latin 6272 B | 423.6 | 252.0 | 2,541.1 | 40.5% | 10.08× | 36/36 |
| Unicode 7920 B | 397.7 | 317.6 | 2,096.3 | 20.1% | 6.60× | 31/36 |
| Long 34788 B | 2,540.6 | 1,292.9 | 12,669.7 | 49.1% | 9.80× | 36/36 |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/ekzhu/datasketch>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-minhash/blob/b2071547e0cd776fe497363a871f2d1c8bfa4eaa/LICENSE).
