# Appendix B: Parsing command-line options

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## Define a CLI before selecting its parser

Specify flags, required parameters, positions and defaults, then test missing values, repeated flags and the literal option terminator --. In C, getopt iterates recognized short options and exposes the option argument separately; optind locates remaining operands. getopt_long provides GNU-style long options. Don't silently accept unintended abbreviations in an interface where predictability matters. Python argparse and a Rust parser can implement the same contract without requiring identical internal parser APIs.

**Why / when:** Use a standard parser when grouping short flags or separating options from operands, instead of testing arbitrary prefixes. Prefer a simple fixed positional interface when optional syntax adds no clarity.

## Check

How should a conforming CLI handle a filename starting with a dash after --? **Treat it as an operand**, not as an option.
