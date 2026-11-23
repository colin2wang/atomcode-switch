use super::atomic_write_text_no_backup;
use crate::models::AuthToml;
use std::fs;
use std::path::PathBuf;

/// 获取用户主目录：Windows 下优先 USERPROFILE，避免 Git Bash 的 POSIX 风格 HOME
/// 被 `PathBuf::from` 解析成当前盘根下的错误路径（读不到 CLI 实际写入的 auth.toml）。
fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let value = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"));
    #[cfg(not(windows))]
    let value = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"));
    value.map(PathBuf::from).ok()
}

/// 获取 Atomcode 目录路径
pub fn get_atomcode_dir(custom_dir: &Option<String>) -> PathBuf {
    if let Some(dir) = custom_dir {
        PathBuf::from(dir)
    } else if let Some(home) = home_dir() {
        home.join(".atomcode")
    } else {
        PathBuf::from(".atomcode")
    }
}

/// 获取 auth.toml 文件路径
pub fn get_auth_file_path(custom_dir: &Option<String>) -> PathBuf {
    get_atomcode_dir(custom_dir).join("auth.toml")
}

/// 读取当前系统的 auth.toml
pub fn read_current_auth(custom_dir: &Option<String>) -> Option<AuthToml> {
    let path = get_auth_file_path(custom_dir);
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            return toml::from_str(&content).ok();
        }
    }
    None
}

/// 写入 auth.toml（原子替换，失败时原文件保持不变）。
///
/// 不再生成 `auth.toml.bak`；切换后同时把账号内容另存一份按用户名命名的快照
/// `auth.toml.<用户名>`（best-effort，快照失败不影响切换），便于在 .atomcode
/// 目录下直接辨认各账号的凭据。
pub fn write_auth(custom_dir: &Option<String>, auth: &AuthToml) -> Result<(), String> {
    let path = get_auth_file_path(custom_dir);
    let content = toml::to_string(auth).map_err(|e| e.to_string())?;
    atomic_write_text_no_backup(&path, &content)?;

    if let Some(name) = snapshot_name(auth) {
        let snapshot = path.with_file_name(format!("auth.toml.{name}"));
        if let Err(e) = atomic_write_text_no_backup(&snapshot, &content) {
            eprintln!("snapshot {} failed: {e}", snapshot.display());
        }
    }
    Ok(())
}

/// 快照文件名中的用户名：过滤路径非法字符，避免破坏目标目录
fn snapshot_name(auth: &AuthToml) -> Option<String> {
    let raw = if auth.user.username.is_empty() {
        &auth.user.name
    } else {
        &auth.user.username
    };
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// 清空 auth.toml（删除文件）
pub fn clear_auth(custom_dir: &Option<String>) -> Result<(), String> {
    let path = get_auth_file_path(custom_dir);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}
