# Appendix F: Original exercise guidance

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## A method for building reproducible experiments

The textbook includes solutions to selected exercises. This companion instead gives original exercises and a way to validate them; it does not reproduce the book's questions or answers. Write an observation that would disprove your design, a known input and an observable outcome. Record relevant errors and lifecycle events, not just the successful path.

In the offline framing lab, generate one serialized record, split the bytes at every possible offset, and verify that all split points reconstruct exactly one message. Then end the input after a complete header but before its advertised payload and verify that the model distinguishes truncation from ordinary EOF. Finally, predict how many frames are emitted when two messages arrive in one chunk. Frame boundaries belong to the application, not the transport chunk.

## Check

Why retain a failure test even when the successful example works? **Different implementations can agree on a happy path while disagreeing about the same boundary case or loss of input.**
