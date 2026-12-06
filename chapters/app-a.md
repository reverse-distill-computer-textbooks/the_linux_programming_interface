# Appendix A: Tracing system calls

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## Start with a testable suspicion

A system-call trace shows interactions crossing the kernel boundary, not all user-space operations. In a program you own, compare a success path with one deliberate ordinary failure such as opening a nonexistent input file. Trace only the relevant classes and preserve the first failure rather than assuming the final error message identifies it. For example, a file-open attempt reported as ENOENT could refer to a different relative directory than the one you expected; verify the program's working directory and path in the trace.

**Why / when:** Use tracing for startup failures, file-descriptor lifetimes and competing waits. Use application logging for library and business decisions that never become syscalls. Tracing can perturb timing and reveal sensitive arguments, so keep captures local and review or redact before sharing.

## Check

If no read appears while a program prints a previously fetched line, must the trace be wrong? **No;** user-space buffering can serve previously fetched data.
