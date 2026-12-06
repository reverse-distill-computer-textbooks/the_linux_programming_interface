# Linux C lab: readiness is not a message boundary

Chapters 44 and 63 connect at a single anonymous pipe. Run on Linux:

```sh
cc -std=c17 -O2 -Wall -Wextra -Werror -pedantic labs/native/pipe_readiness.c -o /tmp/tlpi-pipe-readiness
/tmp/tlpi-pipe-readiness
```

The experiment checks an empty live pipe, a readable pipe, queued bytes after
the last writer closes, and final EOF. There are no threads, sockets, elevated
permissions, or input files. The assertions check one controlled native trace;
they are not a proof about all event schedules or about other file types.

Use readiness to decide when to attempt I/O, then inspect the I/O result itself.
In particular, discarding a descriptor just because hangup appears can discard
queued data. A nonblocking operation may also encounter a changed condition if
another consumer runs before it. Edge-triggering requires a different drain
discipline and is not part of the experiment.
