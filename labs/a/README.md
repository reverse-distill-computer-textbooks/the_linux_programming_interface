# Sections 4–5, 15 and 18: offsets, EOF, and names

The paired programs use only fresh, disposable files in two scratch directories. They write one small record, confirm that an explicit-offset read does not advance the sequential cursor, distinguish exact-read EOF from success, and confirm that two hard links identify the same file even after one name is removed. These checks are about observed regular-file semantics, not durability, devices, pipes, or the behavior of every filesystem.

Run from the repository root on Linux with Python 3.8+ and Rust 1.56+:

```sh
sh labs/a/check.sh
```

In Python, the explicit read uses `os.pread` in a loop to advance within a short result. In Rust, the standard library implements that repetition in `read_exact_at`. The executable tests start writing with exclusive creation and keep all paths below scratch directories created for the run.
