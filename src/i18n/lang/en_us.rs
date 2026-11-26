//! English translation

pub fn get(key: &str) -> &str {
    match key {
        // ======== Toolbar ========
        "toolbar_settings" => "Settings",
        "toolbar_sync" => "Sync",
        "toolbar_help" => "Help",
        "toolbar_website" => "Website",
        "help_title" => "Help",
        "help_text" => {
            "Overview: manage login info for multiple AtomCode accounts and switch the active one with a single click.\n\n\
· Website: open the AtomGit dashboard in your default browser.\n\
· Sync: read the current auth.toml and import/update the active account into the list.\n\
· Settings: configure export directory, AtomCode directory and auto-switch rules.\n\
· Update Info: run /login for the selected account and parse usage and reset time.\n\
· Activate: write this account into auth.toml as the current login.\n\
· Delete: remove the account from the list.\n\
· Export: export all accounts to a YAML file.\n\
· Clear Auth: clear the current auth.toml.\n\n\
The bottom bar shows the account count and the last auto-check result."
        }
        "status_open_failed" => "Failed to open link: {0}",

        // ======== Bottom Bar ========
        "bottom_accounts" => "{0} accounts",
        "status_normal" => "Normal",
        "status_error" => "Error",
        "btn_export" => "Export",
        "btn_clear_auth" => "Clear Auth",

        // ======== Card ========
        "card_in_use" => "· Currently in use",
        "card_activated" => "Activated",
        "card_update_info" => "Update Info",
        "card_activate" => "Activate",
        "card_delete" => "Delete",
        "card_valid" => "Valid",
        "card_invalid" => "Invalid",
        "card_expiring" => "Expiring soon",
        "card_expired" => "Expired",
        "card_remaining_days" => "{0} days remaining",
        "card_usage_label" => "Current window usage",
        "card_reset_label" => "Reset: {0}",
        "card_reset_countdown" => "Reset: {0} (in {1}m {2}s)",
        "card_reset_countdown_h" => "Reset: {0} (in {1}h {2}m {3}s)",
        "card_reset_expired" => "Reset: {0} (please update)",

        // ======== Empty State ========
        "empty_no_accounts" => "No accounts",
        "empty_hint" => "Click \"Import\" to add current system account",
        "empty_import" => "Import Current Account",

        // ======== Sorting ========
        "sort_none" => "By name",
        "sort_reset_time" => "Reset Time",
        "sort_window_remaining" => "Window Remaining",

        // ======== Settings Window ========
        "settings_title" => "Settings",
        "settings_export_dir" => "Export Directory",
        "settings_export_dir_desc" => "Custom data directory (default ~/.atomcode-switch)",
        "settings_browse" => "Browse…",
        "settings_export_dir_hint" => "Default: ~/.atomcode-switch",
        "settings_atomcode_dir" => "Atomcode Directory",
        "settings_atomcode_dir_desc" => "Custom auth.toml directory (default ~/.atomcode)",
        "settings_atomcode_hint" => "Default: ~/.atomcode",
        "settings_auto_switch" => "Auto-Switch Rules",
        "settings_enable_auto_switch" => "Enable auto-switch",
        "settings_usage_exceeds" => "Switch when usage exceeds",
        "settings_auto_switch_to" => "to the lowest-usage account",
        "settings_auto_update_on_switch_expired" => {
            "Auto-open update window when switching to an expired account"
        }
        "btn_confirm" => "OK",
        "btn_cancel" => "Cancel",

        // ======== Update Dialog ========
        "update_title" => "Update Account Info",
        "update_desc" => {
            "Login info is fetched automatically on open; click \"Re-fetch\" to fetch again:"
        }
        "update_auto_fetch" => "Re-fetch",
        "update_fetching" => "Fetching...",
        "update_cancel" => "Cancel",
        "update_parse" => "Parse & Update",
        "update_closing" => "Closing ({0})",
        "update_hint" => "Paste /login output here, or click \"Re-fetch\" above...",
        "update_error_title" => "Parse failed — window and original content are kept",
        "update_parse_failed" => "Parse failed: {0}",
        "update_error_hint" => {
            "Click \"Re-fetch\" to retry, or edit the content above and click \"Parse & Update\" again"
        }
        "update_success_title" => "Parsed successfully",

        // ======== Delete Confirmation ========
        "delete_confirm_title" => "Confirm Delete",
        "delete_confirm_msg" => "Are you sure to delete account \"{0}\"? This cannot be undone.",
        "btn_delete" => "Delete",

        // ======== Dialog Titles (tinyfiledialogs) ========
        "dialog_select_data_dir" => "Select data directory",
        "dialog_select_atomcode_dir" => "Select Atomcode directory",
        "dialog_export_title" => "Export config",
        "dialog_import_failed_title" => "Import failed",
        "dialog_switch_dir_title" => "Switch export directory",
        "dialog_overwrite_title" => "Export conflict",
        "dialog_switch_dir_msg" => {
            "Target directory has {0} accounts:\n{1}\n\nCurrent app has {2} accounts:\n{3}\n\nReplace current accounts with target directory ones?"
        }
        "dialog_overwrite_msg" => {
            "Target file has {0} accounts:\n{1}\n\nExporting {2} accounts:\n{3}\n\nOverwrite?"
        }
        "dialog_none" => "(none)",
        "dialog_account_line" => "  - {0} ({1})",

        // ======== Status Messages ========
        "status_ready" => "Ready",
        "status_save_failed" => "Failed to save config: {0}",
        "status_config_load_failed" => {
            "Config load failed: {0}; original file backed up, defaults loaded"
        }
        "status_auto_switched" => "Auto-switched to: {0}",
        "status_switched" => "Switched to: {0}",
        "status_switch_failed" => "Switch failed: {0}",
        "status_imported" => "Imported: {0}",
        "status_auth_not_found" => "Auth file not found",
        "status_account_deleted" => "Account deleted",
        "status_no_active_account" => "No active account",
        "status_active_account_not_found" => "Active account data not found",
        "status_updated_from_paste" => "Updated from paste: {0}",
        "status_updated_manual" => "Account info updated (manual paste)",
        "status_fetching" => "Fetching login info...",
        "status_fetch_failed" => "Auto-fetch failed: process exited abnormally",
        "status_paste_empty" => "Paste content is empty",
        "status_no_active_import" => "No active account, please import one first",
        "status_updated" => "Account info updated",
        "status_parse_no_fields" => {
            "No account info recognized (plan / usage / remaining days / reset time); make sure this is the complete output of atomcode /login"
        }
        "status_auth_cleared" => "Auth cleared",
        "status_clear_failed" => "Clear failed: {0}",
        "status_auto_fetch_cancelled" => "Auto-fetch cancelled",
        "status_imported_count" => "Imported {0} accounts",
        "status_kept_current" => "Kept current accounts",
        "status_exported" => "Export succeeded",
        "status_export_failed" => "Export failed: {0}",
        "status_accounts_file_invalid" => {
            "Failed to read accounts file: {0}; current accounts kept"
        }
        "status_login_user_unmatched" => {
            "Detected login user \"{0}\", but no matching account found; update aborted to avoid mixing accounts"
        }
        "status_kept_original" => "Kept original file",
        "status_settings_saved" => "Settings saved",
        "account_plan_unknown" => "Unknown plan",
        "status_imported_hint" => "Imported: {0} (info unknown, click Update Info to run /login)",
        "status_synced" => "Synced: {0}",
        "fetch_no_output" => "(No output received; retry or paste the /login output manually)",
        "fetch_spawn_failed" => "(Unable to run atomcode login: {0})",
        "fetch_timeout" => {
            "(Timed out fetching login info; retry or paste the /login output manually)"
        }

        // fallback
        _ => key,
    }
}
