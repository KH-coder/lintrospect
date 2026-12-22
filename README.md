# lintrospect

[English](README.en.md) | 繁體中文

`lintrospect` 用嚟記錄 AI agent 被用家糾正嘅錯誤。同一個 tag 出現到第二次而未有對應 rule，佢會提示 agent 將錯誤變成確定性檢查（改結構、lint、type check 或 test），而唔係靠文字說明。CLI 只會記錄同提示，唔會代你寫 lint rule、跑 linter，亦唔會呼叫網絡或 LLM。

## 資料邊界

- 所有讀寫只限於目前目錄下嘅 `.lintrospect/`，唔會修改專案其他檔案。
- `.lintrospect/mistakes.jsonl`：一行一筆錯誤紀錄，欄位為 `id`、`timestamp`、`tag`、`summary`、`source`。
- `.lintrospect/rules.json`：rule 陣列，欄位為 `id`、`tag`、`description`、`enforced_by`、`created_at`。
- `register-rule` 對 `.lintrospect/` 以外嘅檔案只會檢查 `--enforced-by` 是否存在同埋係咪檔案（唔讀內容）。指定嘅檔案必須已存在，而且唔可以係 `AGENTS.md`、`CLAUDE.md` 等 agent 說明檔。

## 安裝

### 預編譯 binary（推薦，唔需要 Rust）

macOS／Linux：

```bash
curl -fsSL https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.sh | sh
```

Windows（PowerShell）：

```powershell
irm https://raw.githubusercontent.com/KH-coder/lintrospect/main/scripts/install.ps1 | iex
```

現時提供 Windows x86_64、Linux x86_64、macOS x86_64／arm64 嘅 binary。Installer 會由 [GitHub Releases](https://github.com/KH-coder/lintrospect/releases) 下載對應平台嘅 binary、驗證 SHA-256，然後安裝到 `~/.local/bin`（macOS／Linux）或 `%LOCALAPPDATA%\lintrospect\bin`（Windows，並加入 user PATH）。亦可以喺 Releases 頁面直接下載 archive。如果 `~/.local/bin` 唔喺 PATH，macOS／Linux installer 會提示你將佢加返。

可用 `LINTROSPECT_VERSION` 指定版本（例如 `v0.1.0`），或用 `LINTROSPECT_INSTALL_DIR` 指定安裝目錄。

### 由原始碼安裝（需要 Rust）

```bash
cargo install --path .
```

或者用 `cargo build --release`；binary 會喺 `target/release/lintrospect`（Windows 係 `lintrospect.exe`）。

## 指令例子

### 1. `log`：記錄錯誤

```bash
lintrospect log \
  --tag "rust-no-unwrap" \
  --summary "Handler 用咗 unwrap()，收到 malformed input 會 panic" \
  --source "user-review"
```

第一次記錄唔會輸出提示。同一個 tag 第二次出現、而未有 rule 時，會輸出：

```text
tag "rust-no-unwrap" 已出現 2 次。請建立 lint、type check、test 或改結構去防止，之後執行 register-rule。如果全部都做唔到，請停止並告知用家，由用家自行決定係咪寫入說明檔。
```

### 2. `check`：檢查重複錯誤

```bash
lintrospect check
```

列出已達 2 次但未有 rule 嘅 tag，例如：

```text
rust-no-unwrap: 2 (no rule)
```

有未覆蓋嘅重複 tag 就 exit code 1；全部已覆蓋就冇輸出並 exit code 0。

### 3. `register-rule`：登記確定性檢查

```bash
lintrospect register-rule \
  --id "no-unwrap-in-handler" \
  --tag "rust-no-unwrap" \
  --enforced-by "tests/error_handling.rs" \
  --description "Malformed input 必須回 400，唔可以 panic"
```

`--enforced-by` 要指向已存在嘅專案檔案（例如 test、lint 設定或 type check 相關檔案）。`lintrospect` 只會登記，唔會建立或執行該檢查。

### 4. `list`：列出 rule 同未覆蓋 tag

```bash
lintrospect list
```

輸出例子：

```text
Rules:
  no-unwrap-in-handler
    tag: rust-no-unwrap
    enforced_by: tests/error_handling.rs
    description: Malformed input 必須回 400，唔可以 panic
    created_at: 2026-01-01T00:00:00.000Z
Uncovered tags:
  docs-missing-changelog: 1
```

## Agent Skill

Agent 嘅操作流程見 [`skills/lintrospect/SKILL.md`](skills/lintrospect/SKILL.md)。
