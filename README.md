# RBPE

RBPE is an experimental Rust implementation of a Byte-Level Byte Pair Encoding (BBPE) tokenizer.

The project starts from a raw byte vocabulary and repeatedly merges the most frequent adjacent byte pair in training text. It is written from scratch for learning and experimentation rather than as a drop-in replacement for an existing tokenizer library.

## Status

This is **Prototype 1**. The current implementation is a small, straightforward reference implementation:

- Converts text to individual UTF-8 bytes.
- Initializes the vocabulary with 256 byte tokens.
- Finds the most frequent adjacent pair during training.
- Adds new merge tokens until the requested vocabulary size is reached.
- Encodes text by applying learned merges in training order.
- Decodes token IDs back through the merge history.

Future work is focused on performance-oriented frequency calculations and incremental merge updates.

## Example

```rust
use bbpe::BytePairEncoding;

fn main() -> Result<(), String> {
    let mut tokenizer = BytePairEncoding::new(300);
    tokenizer.train("the quick brown fox jumps over the lazy dog")?;

    let encoded = tokenizer.encode("rust");
    println!("{encoded:?}");

    match tokenizer.decode(encoded) {
        Ok(decoded) => println!("{decoded}"),
        Err(error) => eprintln!("failed to decode: {error}"),
    }

    Ok(())
}
```

## Running

Build and check the project with:

```sh
cargo check
cargo run
```

The current binary example reads a fixed local training dataset path. Update that path in `src/main.rs` before running the example with your own text.
