# Change History

## v0.2.0 (2026-11-27)

### Added
- **Toolbar "Website" button** — opens the AtomGit dashboard in the default browser; on Windows uses the `CREATE_NO_WINDOW` flag so no console window flashes. Spawn failures surface as a localized status-bar message (`status_open_failed`).
- **Toolbar "Help" button** — opens a Help dialog listing the main features and the purpose of every toolbar and card button, localized in zh_cn and en_us.

### Changed
- **"Sync Login Info" renamed to "Sync"** — same behavior: re-imports the current `auth.toml` and updates the matching account. The status message is now split: existing accounts show "Synced: {name}" (`status_synced`) instead of the misleading "info unknown, run /login" hint, which is now reserved for newly imported accounts.
- **Settings dialog floats outside the main window** — converted from an in-app `egui::Window` to an independent OS-level viewport (`show_viewport_immediate`), like the Update Account Info window. Closing via the title-bar X discards unsaved edits, same as Cancel; Confirm/Cancel behavior is unchanged.
- **Documentation** — README rewritten to match the current toolbar and window behavior (English only); release notes moved to `docs/releases/` with a new v0.2.0 entry.
- **i18n** — added `toolbar_help`, `toolbar_website`, `help_title`, `help_text`, `status_open_failed`, `status_synced` to both locales and `ALL_KEYS`.

## v0.1.9 (2026-11-20)

### Fixed
- **Export is now atomic and reports failures** — `handle_export` uses `io::atomic_write_text` (`.tmp` → `.bak` → rename) instead of `std::fs::write`; serialization and write errors surface via the new `status_export_failed` message instead of silently reporting success.
- **Corrupt accounts YAML no longer clears accounts** — `load_accounts_from` returns `Result` and all three call sites (settings browse, settings confirm, export conflict check) surface a localized error; switching to a data directory with a corrupt/valid-but-empty accounts file aborts the import and keeps the current accounts.
- **`/login` username matching prevents cross-account writes** — when a login username is recognized but matches no stored account, parsing returns an error instead of silently applying plan/usage to the active account. Added Chinese username markers (`已登录为` / `登录为` / `当前用户`) alongside `logged in as `.
- **Auto-fetch captures complete output** — added `剩余` / `Usage` / `到期时间` early-exit keywords for Chinese/English output, and the stdout/stderr flush window is no longer zero on early exit or kill, preventing truncated output.
- **Sort label matches behavior** — `sort_none` is now "按名称 / By name" (the `None` mode actually sorts by name).

### Changed
- **Four-level account badge colors** — `Normal` / `Expiring` / `Expired` / `Invalid` now render as badges with distinct backgrounds and foregrounds, unified to the GitHub palette (`STATUS_OK_*`, `STATUS_EXPIRING_*`, `STATUS_EXPIRED_*`, `STATUS_INVALID_*`). Card borders, progress bars and countdown text use the same semantic colors; removed the redundant `●` prefix from badge labels. Thresholds (`EXPIRING_SOON_SECS`) and the single expiring color are now shared constants.
- **Card border theme colors** — cards use a white background with a state-themed border: active/selected = red (`GITHUB_RED`, overrides state color), Normal = green, Expiring = blue, Expired = yellow, Invalid = red. Badges, progress bars and countdown text follow the same per-state theme (expiring blue, expired yellow).
- **Sub-window icon** — the "Update Account Info" viewport reuses the main window icon via a shared `Arc<IconData>` on the app state.
- **Update-window polish** — the bottom action bar now uses a white fill with a top divider, symmetric margins and vertically centered buttons of consistent size (`horizontal_centered`). On a successful parse the window stays open for 3 seconds (up from 1.5s) and the "Parse & Update" button shows a live closing countdown (`update_closing`) instead; both parse paths share the 3-second delay, and repaint frequency increases during the countdown for an accurate readout.
- **i18n cleanup** — removed the dead `status_fetched` key; added `status_export_failed`, `status_accounts_file_invalid`, `status_login_user_unmatched`, `dialog_import_failed_title`, `update_closing` to both locales and `ALL_KEYS`.

### Added
- **Badge color unit test** — verifies the four states have distinct background and foreground colors.

## 2026-11-01

- Update release doc. — release v0.1.8 release-notes updates (`docs/releases`)
- Update CHANGE_HISTORY.md — housekeeping of the change history file

## v0.1.8 (2026-11-01)

### Added
- **Card list sorting** — New card-list ordering option in Settings (persisted as `sort_mode` in `atomcode-accounts.yaml` with `#[serde(default)]`, defaults to `None` so existing configs stay compatible). Three modes: **Unsorted** (by name), **Reset Time** (by next reset time, earliest first), and **Window Remaining** (by remaining usage window, soonest first). Localized in both zh_cn and en_us locales.
- **`SortMode` enum** — Defined in `models.rs` (`#[derive(Default)]` = `None`), with `sort_accounts()` in `ui.rs` and a `parse_reset_time_for_sort()` helper that reuses the `YYYY-MM-DD HH:MM` / legacy `HH:MM` reset-time parsing consistent with the rest of the app.
- **Dedicated update-window message area** — New `UpdateMessage { kind, text }` struct and `UpdateMessageKind::{Info, Success, Error}` enum, with `set_update_message()` / `clear_update_message()` helpers on `App`, so the Update Account Info window shows structured results (blue Info / green Success / red Error) instead of only writing to the main status bar.

### Changed
- **Parse-result UX in the update window** — On success the window now shows a green "Parsed successfully" message and closes itself; on failure it shows a red "Parse failed — window and original content are kept" title with a hint to Re-fetch or edit-and-retry, keeping both the window and the original text box content. Errors are also mirrored to the main status bar via `set_update_message()`.
- **No-field-recognized guard** — When `parse_login_output_and_update` recognizes none of the fields (plan / usage / remaining days / reset time), it returns `Err` without writing to disk or updating `last_updated`; the user sees a localized "No account info recognized…" message.
- **Auto-fetched status shown inline** — After a successful auto-fetch, an Info (blue) message is shown in the update window ("Fetching…" / "Fetched") rather than only updating the main status bar.
- **`build.ps1` hardened** — Added safety checks to the release packaging script.
- **Data-safety hardening** — Config and `auth.toml` writes are now atomic (`.tmp` → `.bak` → `fs::rename`); a malformed accounts YAML is backed up to `*.bak` and reported in the status bar instead of being silently reset. All persistent structs use struct-level `#[serde(default)]` so older configs keep loading. `save_config()` now returns `Result` and failures surface to the UI.
- **Unified time parsing** — New `time_utils::parse_reset_datetime()` is the single source of truth for expiry, card countdown, and sorting; legacy `HH:MM` values are no longer misjudged as stale. All timezone conversions use DST-safe `local` handling, eliminating `unwrap()` panic paths.
- **Transactional `/login` parsing** — New pure `login_parser` collects `ParsedFields` before applying anything (zero recognized fields = no write). Added English `Usage: N%` support and strict HH:MM validation; fixed a UTF-8 byte-slice panic risk.
- **Robust update state machine** — Fetch results are generation-guarded so closing/cancelling the window discards stale background results; `atomcode login` output is captured on separate stdout/stderr threads with a real timeout and early-exit; execution errors go to the error message area instead of the parser. Repeated clicks no longer spawn duplicate processes.
- **Account-info freshness** — Newly imported accounts are marked `Unknown` and excluded from auto-switch until their info is refreshed via `/login`. Auto-switch now requires the candidate to be below the threshold and at least 5% better than the current account (hysteresis), and programmatic switches no longer pop the update window.
- **UI/i18n/theme cleanup** — All user-visible strings are localized (added key-alignment test and canonical `ALL_KEYS`); export default filename is `atomcode-accounts.yaml`; card rendering uses deferred actions instead of cloning accounts each frame; colors and button styles are centralized in `theme.rs`; ICO decode failures degrade gracefully.
- **Unit tests + CI** — Added `#[cfg(test)]` coverage for parsing, time, config compatibility and i18n alignment; added a GitHub Actions workflow running `fmt --check`, `clippy -D warnings`, `check` and `test`.

## v0.1.7 (2026-09-25)

### Added
- **Auto-update on switching to an expired account** — New setting **"Auto-open update window when switching to an expired account"** (default: off) under Settings → Auto-Switch Rules. When enabled and the target account's reset time has already passed, switching automatically opens the Update Account Info window, fetches via `atomcode login`, parses, and applies the update in one step. The expiry check (`is_account_expired()`) supports both the current `YYYY-MM-DD HH:MM` format and the legacy `HH:MM` fallback, consistent with the card countdown logic.
- **`auto_update_on_switch_expired` config field** — Persisted in `atomcode-accounts.yaml` with `#[serde(default)]`, so existing config files remain compatible (defaults to `false`).

### Changed
- **Auto parse after fetch in the update window** — Fetching login info (on window open, on Re-fetch, or when triggered by an expired-account switch) no longer waits for the user to click Parse and Update. Once the fetch completes, the output is parsed and applied automatically; on success the window closes by itself.
- **Failed parse keeps the window open** — If parsing/updating fails (manually or automatically), the Update Account Info window stays open, the error is shown in the status bar, and the user can click Re-fetch (which again auto-parses) or paste the output and retry Parse and Update.

## v0.1.6 (2026-09-17)

### Changed
- **Auto-fetch information when opening the update window** — Clicking the Update Info button on the active account card opens the update window and automatically triggers information fetching (executes `atomcode login` in a hidden window). The original Auto-fetch button is renamed to Re-fetch for manually re-fetching information. Updated window descriptions, hint texts and module documentation comments for both zh_cn and en_us locales.
- **Automatically synchronize login information after parsing** — Clicking Parse and Update in the update window will automatically invoke the same logic as the Sync Login Info button on the toolbar after successful parsing (`import_current_auth()`), reloading `auth.toml` from disk and refreshing account data. Error handling paths (empty input, no active account, parsing failure) remain unchanged. The status bar displays synchronization results (e.g. "Import succeeded: xxx"), replacing the old prompt "Account info updated".

## v0.1.5 (2026-06-13)

### Fixed
- **Reset Time Cross-Day Calculation** — `reset_time` now stores `YYYY-MM-DD HH:MM` instead of `HH:MM`, fixing incorrect countdown intervals when the reset time crosses midnight. Old `HH:MM` config values are handled gracefully as a fallback.

### Changed
- **`current_time_str()`** — Returns `YYYY-MM-DD HH:MM` format (was `HH:MM`), providing full timestamp for `last_updated`.
- **`default_reset_time()`** — Returns `YYYY-MM-DD HH:MM` format, combining current date with target time.
- **New `combine_reset_datetime()`** — Helper that combines today's date with a parsed `HH:MM` value; automatically advances to tomorrow if the time has already passed today.
- **`format_reset_countdown()`** — Now parses `YYYY-MM-DD HH:MM` and computes the exact `target - now` diff instead of guessing "next day" by adding 86400s. Falls back to legacy `HH:MM` parsing for old configs.

### Refactored
- **Introduced `lib.rs`** — Extracted all module declarations from `main.rs` into a new `src/lib.rs` library crate root. `main.rs` is now a thin binary entry point that imports `AtomcodeSwitchApp` from the library. Only `models` module is publicly exported; all other modules are private to the library.
- **Restructured `src/` into subdirectories by responsibility**:
  - `app/` — `mod.rs` (struct + constructor), `ui.rs` (all rendering), `theme.rs` (colors + fonts)
  - `ops/` — `account_ops.rs` (CRUD + /login parser), `fetch_info.rs` (auto-fetch)
  - `io/` — `config_io.rs` (YAML config), `atomcode_io.rs` (auth.toml)
  - `i18n/` — `mod.rs` (I18n struct), `lang/` (per-language `.rs` files)

### UI Improvements
- **Borderless toolbar & status bar buttons** — Added `style_button_borderless()` helper in `theme.rs`. All buttons in the top toolbar (language, settings, sync) and bottom status bar (export, clear auth) now render without borders or fill, only showing text on hover.
- **Improved card styling** — Cards now have `rounding(10.0)` (was 8.0), outer margin `symmetric(12, 8)` for balanced spacing, and a subtle drop shadow for depth.
- **Refined progress bar** — Bar height reduced to 6px with `rounding(3.0)` for a sleeker look.
- **Polished panels** — Toolbar height increased to 44px, status bar to 38px, with consistent 8px horizontal margins. Active account name bumped to 16px. Settings window now has rounded corners (12px) and a soft shadow.
- **Centered toolbar status text** — Left-side status message in the toolbar is now vertically centered using `Layout::left_to_right(Align::Center)`.
- **Expired countdown indicator** — When a reset time has already passed, the card now shows "重置: {time}（请更新）" in yellow (`GITHUB_YELLOW`) instead of just the reset label. `format_reset_countdown()` now returns `(String, Color32)` to support color-coded states.

## v0.1.4 (2026-06-12)

### Added
- **Internationalization (i18n) Support** — Users can now switch between Chinese and English via a toolbar button (中/EN). All UI labels, buttons, status messages, and dialog titles are translated instantly.
- **`lang/` Module** — New `src/lang.rs` + `src/lang/zh_cn.rs` + `src/lang/en_us.rs`. Each language is a standalone `.rs` file with a `pub fn get(key) -> &str` match function. Adding a new language requires only creating a new file and registering it in `lang.rs`.
- **`i18n.rs` Module** — `I18n` struct using a function-pointer-based lookup (`fn(&str) -> &str`), with `t0`–`t4` helpers for parameterized strings with `{0}` `{1}` placeholders.
- **Language Persistence** — Language choice is saved to `atomcode-accounts.yaml` (`language` field in `AppConfig`) and restored on next launch.

### Changed
- **All user-facing strings externalized** — Previously hardcoded Chinese/English strings in `ui.rs`, `account_ops.rs`, and `fetch_info.rs` replaced with `self.i18n.t0/t1/t3/t4()` calls.
- **`format_reset_countdown` converted to method** — Now uses `self.i18n` to produce localized countdown text (e.g., `重置: 21:04（还有 23 小时 35 分 59 秒）` vs `Reset: 21:04 (in 23h 35m 59s)`).
- **`AppConfig` now includes `language` field** — Serialized as `language: "zh_cn"` or `"en_us"` with serde default for backward compatibility.
- **"解析并更新" button now disabled when empty** — Prevents accidental click with no input.

### Removed
- **YAML-based translation files** — `languages/i18n.yaml.zh_cn` and `languages/i18n.yaml.en_us` deleted in favor of native `.rs` files.

## v0.1.3 (2026-06-12)

### Added
- **Auto-Fetch from `atomcode login`** — New "自动获取" button in the update dialog runs `atomcode login` in a hidden window, captures the output, and fills it into the text editor. The user then clicks "解析并更新" to parse, the same as manual paste.
- **`fetch_info` Module** — Extracted auto-fetch logic (`start_auto_update`, `poll_auto_fetch`) into a dedicated `fetch_info.rs` module.
- **English /login Output Support** — The `/login` parser now handles both Chinese and English output formats (e.g., `Plan:` / `套餐：`, `d /` / `剩余`, `resets` / `重置于`).
- **`chrono` Dependency** — Added for correct local timezone handling.

### Changed
- **"更新信息" Button Relocated** — Moved from the top active-indicator bar into the active account's card (right next to "✓ 已激活"). Only visible on the active card.
- **Streamlined Update Dialog** — Auto-fetch and manual paste now share the same text box and the same "解析并更新" button, providing a unified workflow.
- **Local Timezone** — `current_time_str()` now uses `chrono::Local::now()` instead of manually computing from UTC epoch, fixing incorrect display times in non-UTC timezones.

### Removed
- **"刷新" Toolbar Button** — Removed

### Added
- **Manual Update via /login Paste** — Click the "更新信息" button next to the active user indicator to open a paste dialog. Paste the output of `/login` to automatically update plan name, usage percentage, remaining days, and reset time.
- **Module Refactoring** — Split the monolithic `app.rs` (1471 lines) into four focused modules:
  - `theme.rs` — Color constants, font loading, GitHub theme setup
  - `account_ops.rs` — Account CRUD, auto-switch, /login parsing
  - `ui.rs` — All UI rendering (toolbar, panels, cards, dialogs)
  - `app.rs` — Struct definition and constructor only (~50 lines)

### Fixed
- **Visible Update Button** — The "更新信息" button now has a visible border and background instead of `frame(false)`, making it clearly clickable

## v0.1.1 (2026-06-06)

### Added
- **Window Icon** — `atomcode.ico` is embedded as both the .exe file icon (via `build.rs` + `embed-resource`) and the program window icon (decoded by the `ico` crate and passed to `ViewportBuilder::with_icon()`)
- **Version in Title Bar** — The main window title shows `AtomCode Switch v0.1.1`, with the version number automatically read from `Cargo.toml`
- **Export Conflict Prompt** — When exporting a config to an existing file, a dialog lists the accounts in the existing file versus those being exported, asking whether to overwrite or keep the original (default: keep)
- **CHANGE_HISTORY.md** — Change history document

### Optimizations
- **Dependency Slimming**:
  - Replaced `image` (heavyweight) → `ico` (~30KB), used only for ICO decoding
  - Replaced `rfd` (includes async runtime) → `tinyfiledialogs` (C bindings)
  - `eframe`/`egui` set to `default-features = false`, retaining only `default_fonts` + `wgpu`
- **Release Profile** (`[profile.release]`):
  - `opt-level = "z"` — optimize for size
  - `lto = true` + `codegen-units = 1` — maximum link-time optimization
  - `strip = true` — strip debug symbols
  - `panic = "abort"` — remove unwind tables
- Updated `README.md` Tech Stack and build instructions

## v0.1.0 (2026-06-05)

### Added
- **Multi-Account Management** — Import, view, and manage multiple AtomCode accounts
- **One-Click Switching** — Write the selected account's `auth.toml` to the AtomCode directory for instant switching
- **Usage Monitoring** — Display each account's usage percentage, plan name, remaining days, and reset time
- **Auto-Switch Rules** — Set a usage threshold; when exceeded, automatically switch to the lowest-usage valid account (checked every 30 seconds)
- **Custom AtomCode Directory** — Support non-default `auth.toml` storage locations (e.g., WSL)
- **Account Persistence** — Account data stored locally in `atomcode-accounts.yaml`
- **GitHub Theme UI** — GitHub-inspired color scheme

### Tech Stack
- GUI: eframe 0.27 / egui 0.27
- Serialization: serde + serde_yaml + toml
- File Dialogs: rfd
- Image Decoding: image
