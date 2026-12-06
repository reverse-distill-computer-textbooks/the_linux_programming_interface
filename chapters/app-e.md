# Appendix E: Finding reliable Linux interface references

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## Match the reference to the question

Use man-pages entries for syscall signatures and error details, the relevant standards text for portable requirements, kernel documentation for Linux implementation and configuration guidance, and language-library documentation for wrapper behavior. Check section numbers: the shell command and system call can have the same name yet different syntax. Record the relevant kernel, library and documentation version when a project depends on subtle semantics. Practical examples can motivate a check, but one example cannot prove that an undocumented ordering holds everywhere.

**Why / when:** Prefer standards when choosing a minimum portable contract, then test the target runtime. Use primary implementation evidence for behavior the standards leave unspecified.

## Check

A Python method differs from a raw syscall in whether it transparently retries EINTR. Which reference resolves the discrepancy? **The Python documentation or implementation for its wrapper**, together with the Linux syscall manual for the lower layer.
