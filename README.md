# perceptual-minhash

Rust MinHash signatures for estimating the similarity of word trigram sets.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-minhash.git perceptual-minhash
```

```rust
let text = "A sequence of words repeated across the document. ".repeat(8);
let signature = perceptual_minhash::hash(&text);
assert!(signature.is_some());
```

Pass UTF-8 text as `&str`. The function applies NFKC normalization and Unicode case folding, then groups letters, numbers and underscores into words. Fewer than three words yield `None`.

The `Option<Vec<u64>>` holds 128 minima, each a 32-bit value stored as `u64`. The fraction of equal entries at matching positions estimates the Jaccard similarity of the trigram sets.

The algorithm uses the affine32 permutations from datasketch 2.0.0 with seed 1. Repeating an existing trigram leaves the minima unchanged.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/ekzhu/datasketch>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
