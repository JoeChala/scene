# Architecture

This document is binding, together with [the rules for every tool](docs/shared/architecture.md). Changing this one needs the owner's approval and a decision record. The shared rules change only in [Thara](https://github.com/JoeChala/thara).

## Crates

| Crate | Job | May depend on |
| --- | --- | --- |
| `season-core` | Decides what a mode switch does: profiles, apply, verify, roll back | Other `-core` crates and pure libraries |
| `season` | Command line. Connects `season-core` to the desktop through adapters | Anything |
| `xtask` | The guards, copied from Thara. Never shipped | Anything |
