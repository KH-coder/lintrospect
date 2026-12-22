# lintrospect

English | [繁體中文](README.md)

`lintrospect` records mistakes that an AI agent was corrected for. When the same tag appears a second time and has no matching rule, it prompts the agent to turn the mistake into a deterministic check (structural change, lint, type check, or test) instead of relying on prose instructions. The CLI only records and prompts; it does not write lint rules, run linters, or make network or LLM calls.

## Data boundaries

- All reads and writes are limited to `.lintrospect/` in the current directory; no other project files are modified.
- `.lintrospect/mistakes.jsonl`: one mistake per line, with fields `id`, `timestamp`, `tag`, `summary`, `source`.
- `.lintrospect/rules.json`: an array of rules with fields `id`, `tag`, `description`, `enforced_by`, `created_at`.
- For files outside `.lintrospect/`, `register-rule` only checks that `--enforced-by` exists and is a file (it does not read its contents). The path must already exist and must not be an agent instruction file such as `AGENTS.md` or `CLAUDE.md`.

## Installation

### Prebuilt binary (recommended, no Rust required)

macOS / Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.ps1 | iex
```

Prebuilt binaries are available for Windows x86_64, Linux x86_64, and macOS x86_64 / arm64. The installer downloads the matching binary from [GitHub Releases](https://github.com/KH-coder/lintrospect/releases), verifies its SHA-256 checksum, and installs it to `~/.local/bin` (macOS / Linux) or `%LOCALAPPDATA%\lintrospect\bin` (Windows, where it is also added to the user PATH). You can also download the archive directly from the Releases page. If `~/.local/bin` is not on your PATH, the macOS / Linux installer prints the line you need to add.

Set `LINTROSPECT_VERSION` (for example `v0.1.0`) to pin a release, or `LINTROSPECT_INSTALL_DIR` to choose the install directory.

### From source (requires Rust)

```bash
cargo install --path .
```

Alternatively, run `cargo build --release`; the binary is written to `target/release/lintrospect` (`lintrospect.exe` on Windows).

## Command examples

### 1. `log`: record a mistake

```bash
lintrospect log \
  --tag "rust-no-unwrap" \
  --summary "Handler used unwrap(), so malformed input panics" \
  --source "user-review"
```

The first record produces no prompt. When the same tag appears a second time and has no rule yet, the command prints the following prompt (currently in Cantonese):

```text
tag "rust-no-unwrap" 已出現 2 次。請建立 lint、type check、test 或改結構去防止，之後執行 register-rule。如果全部都做唔到，請停止並告知用家，由用家自行決定係咪寫入說明檔。
```

### 2. `check`: check for repeated uncovered mistakes

```bash
lintrospect check
```

Lists tags that have reached 2 occurrences without a rule, for example:

```text
rust-no-unwrap: 2 (no rule)
```

If any uncovered repeated tag exists, the exit code is 1; if everything is covered, there is no output and the exit code is 0.

### 3. `register-rule`: register a deterministic check

```bash
lintrospect register-rule \
  --id "no-unwrap-in-handler" \
  --tag "rust-no-unwrap" \
  --enforced-by "tests/error_handling.rs" \
  --description "Malformed input must return 400, never panic"
```

`--enforced-by` must point to an existing project file (for example, a test, lint configuration, or type-check-related file). `lintrospect` only registers the rule; it does not create or run the check.

### 4. `list`: list rules and uncovered tags

```bash
lintrospect list
```

Example output:

```text
Rules:
  no-unwrap-in-handler
    tag: rust-no-unwrap
    enforced_by: tests/error_handling.rs
    description: Malformed input must return 400, never panic
    created_at: 2026-01-01T00:00:00.000Z
Uncovered tags:
  docs-missing-changelog: 1
```

## Agent Skill

See [`skills/lintrospect/SKILL.md`](skills/lintrospect/SKILL.md) for the agent workflow.
