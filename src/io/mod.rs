pub mod atomcode_io;
pub mod config_io;

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// 为已存在的文件保留一份 `.bak` 备份（best-effort，备份失败不阻断主写入）。
pub(crate) fn backup_file(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let mut backup = path.as_os_str().to_os_string();
    backup.push(".bak");
    fs::copy(path, PathBuf::from(backup))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// 原子写入文本文件：先写同目录临时文件并落盘，再原子替换目标。
///
/// Windows 下 `fs::rename` 会直接覆盖已存在的目标文件（无需先删除），
/// 因此目标文件全程不会被清空。rename 失败时退回直接覆写，保证内容立即生效。
///
/// 配置文件（YAML）会保留一份 `.bak` 备份；`auth.toml` 走 `atomic_write_text_no_backup`。
pub(crate) fn atomic_write_text(path: &Path, content: &str) -> Result<(), String> {
    write_text_inner(path, content, true)
}

/// 同 `atomic_write_text`，但不创建 `.bak` 备份。
///
/// 用于 `auth.toml`：切换后不产生 `auth.toml.bak`，改为由调用方
/// 另存按用户名命名的快照（`auth.toml.<用户名>`）。
pub(crate) fn atomic_write_text_no_backup(path: &Path, content: &str) -> Result<(), String> {
    write_text_inner(path, content, false)
}

fn write_text_inner(path: &Path, content: &str, backup: bool) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let tmp_path = {
        let mut tmp = path.as_os_str().to_os_string();
        tmp.push(".tmp");
        PathBuf::from(tmp)
    };

    {
        let mut file = File::create(&tmp_path).map_err(|e| e.to_string())?;
        file.write_all(content.as_bytes())
            .map_err(|e| e.to_string())?;
        // 落盘后再替换，确保 rename 之后目标文件内容立即可读
        file.sync_all().map_err(|e| e.to_string())?;
    }

    if backup {
        if let Err(e) = backup_file(path) {
            eprintln!("backup {} failed: {e}", path.display());
        }
    }

    match fs::rename(&tmp_path, path) {
        Ok(()) => Ok(()),
        Err(rename_err) => {
            // 兜底：目标被占用等场景下 rename 失败，退回直接覆写
            let result = fs::write(path, content).map_err(|e| e.to_string());
            let _ = fs::remove_file(&tmp_path);
            if result.is_ok() {
                eprintln!(
                    "rename {} failed ({rename_err}), fell back to direct write",
                    path.display()
                );
            }
            result
        }
    }
}
