# Lab D: message boundaries on a byte stream

Run the same codec and state-boundary checks offline in both languages. The model represents one frame as a two-byte big-endian payload size followed by exactly that many bytes, with a 1024-byte cap. It requires no network access and makes no socket connections. It demonstrates the byte-order and short-transfer concepts from chapters 56, 59 and 61, not the full Linux socket API.

From the repository root:

```sh
python3 -m unittest discover -s labs/d -p 'test_frame.py' -v
rustc --edition 2021 --test labs/d/frame.rs -o /tmp/tlpi-d-frame-test
/tmp/tlpi-d-frame-test
```

Expect five tests per language. The tests distinguish split reads, merged frames, an empty payload, clean EOF, truncated input and size validation. Only the first byte read of a new header can signal clean EOF here; EOF after a header byte or during a payload is truncation.
