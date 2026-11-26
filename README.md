# AtomCode Switch

![Rust](https://img.shields.io/badge/Rust-1.85+-DEA584?logo=rust&logoColor=black) ![Egui](https://img.shields.io/badge/Egui-0.27-E08C14) ![Eframe](https://img.shields.io/badge/Eframe-0.27-E08C14)

A desktop GUI tool for managing multiple AtomCode accounts and switching between them with ease.

## Links

[Change History](CHANGE_HISTORY.md) | [Release Notes](docs/releases/v0.2.0.md)

## Features

- **Internationalization** – Built-in Chinese and English support. Toggle between languages instantly via the toolbar button. Language preference is persisted across sessions.
- **Multi-Account Management** – Import, view, and manage multiple AtomCode accounts in one place.
- **One-Click Switching** – Switch between accounts instantly. The tool writes the selected account's `auth.toml` file to the AtomCode directory.
- **Usage Monitoring** – See each account's usage percentage, plan name, remaining days, and reset time (with accurate cross-day countdown) at a glance. Expired reset times are highlighted in yellow with a "please update" prompt.
- **Auto & Manual Info Update** – Click "Update Info" on the active account card to open the update dialog. Either paste `/login` output manually, or click "Re-fetch" to run `atomcode login` in a hidden window and auto-fill the output — both use the same "Parse & Update" button to extract plan, usage, remaining days, and reset time.
- **Floating Sub-Windows** – The Settings and Update Info dialogs are independent OS-level windows that can be moved outside the main window.
- **Built-in Help** – The toolbar Help button opens a dialog explaining the purpose of every button in the app.
- **Quick Dashboard Access** – The toolbar Website button opens the AtomGit dashboard in your default browser.
- **Auto-Switch Rules** – Set a usage threshold. When the active account exceeds it, the tool automatically switches to the lowest-usage valid account.
- **Custom AtomCode Directory** – Supports custom `auth.toml` storage locations (useful for WSL or non-default setups).
- **Imported-Account Persistence** – Account data (including `auth.toml` content, usage stats, and plan info) is stored locally in a config file.
- **Slim Binary** – Optimized release build with minimal dependencies and LTO, producing a small executable.

## Configuration Files

| File | Path | Purpose |
|------|------|---------|
| Local Config | `<exe_dir>/config.yaml` | Stores custom data directory path (only created when non-default values are set) |
| Account Data | `<data_dir>/atomcode-accounts.yaml` | Stores managed accounts, active account ID, auto-switch rules, custom auth.toml directory path |
| Auth Data | `~/.atomcode/auth.toml` (Windows: `%USERPROFILE%\.atomcode`) | AtomCode authentication token file (this is what the tool reads/writes to switch accounts) |

> Default `<data_dir>` is `~/.atomcode-switch`. You can customize it via the settings panel.
>
> **Security note:** the account data file stores auth tokens in plain text. Keep it in a trusted location and protect it with appropriate file permissions. Exported YAML files also contain tokens.

## Installation

### Prerequisites

- Rust toolchain (edition 2024)
- A Chinese font installed on your system (the app auto-discovers fonts on Windows, macOS, and Linux)

### Build from Source

```bash
git clone https://github.com/colin2wang/atomcode-switch.git
cd atomcode-switch
cargo build --release
```

The binary will be at `target/release/atomcode-switch.exe` (Windows) or `target/release/atomcode-switch` (macOS/Linux).

### Run

```bash
cargo run --release
```

### Verify

```bash
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets
```

## Usage Guide

### Importing an Account

1. Make sure you are logged into AtomCode (so `~/.atomcode/auth.toml` exists).
2. Click **Sync** in the toolbar.
3. The account appears in the account list with its user info and plan details. If the account is new and its info is unknown, click **Update Info** on its card to run `/login`.

### Updating Account Info

Two methods, both accessed by clicking **Update Info** on the active account card:

**Re-fetch** (recommended):
1. In the update dialog, click **Re-fetch**.
2. The tool runs `atomcode login` in a hidden window, captures the output (plan, usage, expiry), and parses it automatically.
3. On success the dialog closes itself after a moment; if parsing fails, the dialog stays open with the original text so you can edit and retry.

**Manual paste**:
1. In your terminal, run the AtomCode command `/login` and copy all of its output.
2. In the update dialog, paste the `/login` output into the text editor and click **Parse & Update**.
3. The app automatically extracts your plan name, usage percentage, remaining days, and reset time.

### Switching Accounts

Click the **Switch** button on any managed account card. The tool writes that account's `auth.toml` to the AtomCode directory, making it the active session for AtomCode.

### Deleting an Account

Click **Delete** on an account card. If the deleted account was the active one, the tool automatically switches to the first remaining account.

### Auto-Switch Rules

Enable auto-switch in **Settings**:
- Toggle **Auto-Switch** on.
- Set a **Usage Threshold (%)** (default: 95%).
- When the active account's usage exceeds the threshold, the tool automatically switches to the account with the lowest usage (only if it is at least 5% lower and also below the threshold, to avoid flapping). Newly imported accounts with unknown info are excluded until their info is updated via `/login`.

Auto-switch is checked every 30 seconds.

### Custom AtomCode Directory

If your AtomCode `auth.toml` is stored in a non-default location (e.g., inside a WSL distribution), specify the directory in **Settings** → **Custom AtomCode Directory**.

### Toolbar Reference

| Button | Action |
|--------|--------|
| **Website** | Open the AtomGit dashboard in the default browser |
| **Sync** | Re-import the current `auth.toml` into the account list |
| **Settings** | Open the floating settings window |
| **EN / ZH** | Toggle the interface language (English / Chinese) |
| **Help** | Open the help dialog describing every button |

## Module Structure

| Module | Description |
|--------|-------------|
| [`lib.rs`](src/lib.rs) | Library crate root. Declares all modules (only `models` is `pub`), re-exports `AtomcodeSwitchApp`. |
| [`main.rs`](src/main.rs) | Thin binary entry point. Loads the window icon, configures viewport, and launches eframe. |
| **`app/`** | Application core — struct definition, UI rendering, and theme. |
| [`app/mod.rs`](src/app/mod.rs) | `AtomcodeSwitchApp` struct and constructor. Holds config, i18n, settings state, and dialog fields. |
| [`app/ui.rs`](src/app/ui.rs) | All UI rendering. `eframe::App::update()`, toolbar, cards (deferred `CardAction` — no per-frame account clone), floating settings/update/help windows (independent viewports), and `format_reset_countdown` (returns `(String, Color32)` — yellow for expired, gray for active). |
| [`app/theme.rs`](src/app/theme.rs) | GitHub-style light theme, color constants, Chinese font auto-discovery, and style setup. |
| **`ops/`** | Business operations — account CRUD, auto-switch, login parsing, and auto-fetch. |
| [`ops/account_ops.rs`](src/ops/account_ops.rs) | Account CRUD, switch/import/delete, auto-switch (with hysteresis), and transactional `apply_parsed_fields`. |
| [`ops/login_parser.rs`](src/ops/login_parser.rs) | Pure `/login` text parser (Chinese + English), collects `ParsedFields` before any state change. |
| [`ops/time_utils.rs`](src/ops/time_utils.rs) | Pure reset-time parsing shared by expiry / countdown / sorting (new + legacy `HH:MM`). |
| [`ops/fetch_info.rs`](src/ops/fetch_info.rs) | Re-fetch flow. Generation-guarded hidden `atomcode login`, dual-thread stdout/stderr capture, timeout and error path. |
| **`io/`** | File I/O — config persistence and auth.toml read/write. |
| [`io/mod.rs`](src/io/mod.rs) | Shared atomic write (`.tmp` → `rename` with `.bak` backup for configs; no-backup variant for `auth.toml`) and backup helpers. |
| [`io/config_io.rs`](src/io/config_io.rs) | Config management. Loads/saves `atomcode-accounts.yaml` + local `config.yaml`; backups on parse failure; old-layout migration; Windows path fix. |
| [`io/atomcode_io.rs`](src/io/atomcode_io.rs) | Low-level auth.toml I/O (atomic write, no `.bak`; keeps a per-account snapshot `auth.toml.<username>`). `read_current_auth` / `write_auth` / `clear_auth` with custom directory support. |
| **`i18n/`** | Internationalization — string lookup and language definitions. |
| [`i18n/mod.rs`](src/i18n/mod.rs) | `I18n` struct with `t0`–`t4` parameterized string helpers. |
| [`i18n/lang/`](src/i18n/lang/) | Language definitions (`pub fn get(key)`) + canonical `ALL_KEYS` registry with an alignment test. |
| [`models.rs`](src/models.rs) | Data structures: `AuthToml`, `User`, `AppConfig`, `ManagedAccount`, `AutoSwitchRules`, `AccountInfoStatus`. All persistent structs use `#[serde(default)]`. |
| [`build.rs`](build.rs) | Build script that embeds `atomcode.ico` into the Windows `.exe`. |

## Tech Stack

- **GUI**: [egui](https://github.com/emilk/egui) 0.27 / [eframe](https://github.com/emilk/egui/tree/master/eframe) (wgpu backend)
- **Serialization**: serde, serde_yaml, toml
- **Dialogs**: tinyfiledialogs
- **Icon**: ico (embedded via build script)
- **Build**: embed-resource (Windows .exe icon embedding)

## License

This project is provided for reference and personal use. See the `LICENSE` file for details (if applicable).

---

*Disclaimer: This tool is not officially affiliated with AtomCode. Use at your own risk.*
