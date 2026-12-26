# Season

Switch the Ubuntu desktop between modes, and get everything back as it was.

```text
$ season switch theater
Switched to theater.
```

Theater turns notifications off and moves Bluetooth earphones to their stereo profile. `season switch casual` puts back the values you had before.

**Status:** repository setup only. The commands above are planned, not built. [The plan](docs/plans/season-switch.md) says what comes first.

Season is one of the [Thara](https://github.com/JoeChala/thara) tools: small Rust programs for the Ubuntu desktop that follow the same rules.

## Start

You need [rustup](https://rustup.rs), git and Python 3.

```bash
export PATH="$HOME/.cargo/bin:$PATH"
./scripts/setup.sh
just check
```

## Everyday commands

| Command | What it does |
| --- | --- |
| `just check-fast` | Format check, lint, guards and tests |
| `just check` | The full gate, the same one CI runs |
| `just test undo` | Only the tests whose name contains `undo` |
| `just mutants` | Breaks the changed code on purpose to see whether a test notices |
| `just shared-sync` | Gets the latest shared files from Thara |

## How it is written

Claude is used as a development tool here. Every change passes the same checks, whoever wrote it.

[CONTRIBUTING.md](CONTRIBUTING.md) has the full workflow, [the shared rules](docs/shared/architecture.md) say how every Thara tool behaves, and [ARCHITECTURE.md](ARCHITECTURE.md) says what is in this one.
