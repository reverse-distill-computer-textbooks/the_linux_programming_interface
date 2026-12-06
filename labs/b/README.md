# Synthetic standard-signal coalescing

This from-scratch Chapter 20 model uses a one-bit mask state and two abstract signal names. B sets the mask, U clears it and delivers at most one pending occurrence per type, and a/b generate notifications. It uses alphabetical delivery order solely to make the deterministic exercise reproducible; this is not a promise about real UNIX delivery order. It makes no system calls, sends no signals, inspects no external processes and covers neither realtime signals nor per-thread masks.

```sh
python3 labs/b/signal_model.py > /tmp/tlpi-b-python.txt
rustc --edition=2021 labs/b/signal_model.rs -o /tmp/tlpi-b-lab
/tmp/tlpi-b-lab > /tmp/tlpi-b-rust.txt
diff -u /tmp/tlpi-b-python.txt /tmp/tlpi-b-rust.txt
```

A second independent oracle reconstructs alternating intervals by finding the next U after B and collecting distinct signal names within that slice. The state machine and oracle compare every trace of length zero through seven (21,845 cases), including repeated B commands, redundant U commands, and an unfinished blocked interval. The public example delivers aba from B a a b U a, while B a a B b leaves pending ab and delivers nothing.

[Author's detailed contents for TLPI](https://www.man7.org/tlpi/toc-detailed.html). Original guide sections combine related source subsections while retaining their order. Book examples and solutions are not reproduced.
