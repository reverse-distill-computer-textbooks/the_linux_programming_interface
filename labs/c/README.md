# IPC and VM lab: framing and visibility

This standard-library exercise is entirely in memory. The byte-stream decoder distinguishes application frame boundaries from read boundaries; an 8-byte max and one-byte length field are teaching choices, not Linux pipe limits. Another example contrasts modifying a private snapshot with modifying a shared backing value. Neither example opens a real pipe, calls mmap, or models blocking, races, or Linux private file visibility.

```sh
python3 labs/c/ipc.py
python3 labs/c/ipc.py --test
cargo run --quiet --offline --locked --manifest-path labs/c/Cargo.toml
cargo test --offline --locked --manifest-path labs/c/Cargo.toml
```

Both demos emit:
```text
frames: cat dog
mapping: 3 9 / 4 8
```

Tests cover all single split positions of a fixed stream, an empty frame, coalescing, partial EOF, an oversized length, and the private/shared read distinction.
