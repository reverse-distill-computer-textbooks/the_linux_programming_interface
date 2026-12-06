# Appendix D: Kernel configuration

[Alignment: author’s detailed table of contents](https://www.man7.org/tlpi/toc-detailed.html)

## Distinguish source, build and running kernel

A feature present in kernel source may be compiled in, provided as a loadable module, or left out of this kernel build. On some Linux systems, the running build's configuration is exposed in /proc/config.gz; on others, the distributor supplies a config under /boot named for the release. These sources are not universally available. A supported feature can still be unavailable in a container due to a missing capability, resource limit, or runtime policy.

**Why / when:** Identify the actual booted kernel and document the evidence of a feature before debugging its absence. A small behavior probe for your own app and environment can be more decisive than a copied build configuration. Never conflate a runtime sysctl with a kernel compilation setting.

## Check

A setting is built as a module. Is it necessarily active now? **No;** build capability, module load and runtime policy are separate facts.
