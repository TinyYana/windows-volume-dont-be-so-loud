# CLAUDE.md

This repo's working guide lives in **[AGENTS.md](AGENTS.md)** — read it first.
It covers the scope, the guard-thread vs UI-thread architecture, the module map,
conventions, and the build/validate commands. The notes below are the
Claude-specific reminders on top of that.

## Before editing

- Apply the **careful-coding** skill: smallest correct change, state
  assumptions, place code in the module that owns the concern (never pile logic
  into `main.rs`), no speculative abstractions.
- Keep all COM/audio access on the guard thread; the UI talks to it through
  `Shared` + `AppEvent`. See AGENTS.md "Architecture & threading model".

## UI work

- Honor the **ui-complexity** and **ui-art-direction** skills. The direction is
  already set (pastel-goth from `assets/icon.png`); don't re-explore it. One
  primary task per screen (the volume-limit slider), quieter secondary controls,
  rare options under Advanced.

## Adding or changing a setting

Use the repo skill **`agents/skills/extend-volume-guard/SKILL.md`** — it lists
the exact files to touch and the order.

## Validate before reporting done

```powershell
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
cargo build --release
```

State honestly what was and wasn't verified. The live "clamp + toast" path
changes real system volume, so it usually can't be auto-verified — say so rather
than claiming it works.

## Git

Don't commit or push unless asked. The default branch is `master`. End commit
messages with the required `Co-Authored-By` trailer.
