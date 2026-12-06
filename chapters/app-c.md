# Appendix C: Casting the null pointer

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## Convert values deliberately at variadic call boundaries

A C null pointer constant is not a guarantee that an identifier macro has pointer type or that a machine uses all zero bits for every pointer representation. When passing 0 as an ordinary argument to a prototyped pointer parameter, the compiler has the destination type and performs the conversion. An unnamed variadic argument does not have that type context. If an API expects a pointer sentinel there, express it with the required pointer cast instead of relying on a bare integer zero. Use the particular pointer type specified by the interface.

**Why / when:** Make the pointer type explicit at C varargs and FFI boundaries. A Rust optional reference, a raw FFI pointer created by Rust's pointer constructors and Python None serve different roles.

## Check

Why can an incorrectly typed variadic terminator appear to work on one target? **A particular ABI and register setup may coincidentally supply the expected value.** That is not a portable contract.
