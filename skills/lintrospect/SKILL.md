---
name: lintrospect
description: Use when the user corrects an AI agent mistake, when the same kind of mistake recurs, or when the user asks how to prevent repeated mistakes. Record corrections with the lintrospect CLI and turn repeated tags into deterministic checks instead of prose.
---

# lintrospect

`lintrospect` records corrections in `.lintrospect/` and flags repeated mistake tags. It only records and prompts; it does not add or run checks for you.

If `lintrospect` is not available, install the prebuilt binary instead of installing Rust:
- macOS / Linux: `curl -fsSL https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.sh | sh`
- Windows PowerShell: `irm https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.ps1 | iex`
Confirm `lintrospect --version` works before continuing. If `~/.local/bin` is not on PATH on macOS / Linux, add it or invoke the installed binary by its absolute path.

1. **After the user corrects you**, fix the mistake, then log it with a kebab-case tag (for example `rust-no-unwrap`). Reuse an existing tag whenever possible; run `lintrospect list` to see existing rule tags and uncovered tags.
   ```bash
   lintrospect log --tag <kebab-case-tag> --summary "<what went wrong>" --source "<where the correction came from>"
   ```
   `--source` is optional.
2. **Read the output.** If it says the tag has appeared 2 times, use the project's existing tools to create a deterministic check, in this priority order:
   1. A structural change that makes the mistake impossible.
   2. A lint or type check.
   3. A test.
   Add a test with a clear, actionable failure message, verify the check catches the old mistake, then register it:
   ```bash
   lintrospect register-rule --id <id> --tag <tag> --enforced-by <existing-project-file> --description "<what the check enforces>"
   ```
   `--enforced-by` must be an existing project file, never an instruction file.
3. **If no deterministic check is possible**, stop and explain why to the user. The user decides what happens next; do not fall back to prose instructions.
4. **Never edit `AGENTS.md`, `CLAUDE.md`, or any other agent instruction file**, including creating, editing, or deleting them.
5. **Do not register a rule for a one-off mistake.** Never disable, weaken, or skip existing rules or checks just to pass.
6. Run `lintrospect check` before finishing. If it exits 1, resolve the listed tags or stop and report them to the user.
