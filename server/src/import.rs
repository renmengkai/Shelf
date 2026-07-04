//! 外部目录导入 catalog(SDD FS-5 · §25.13 IMPORT-1..7)。
//! 安全:canonicalize 在 root 内、不跟随 symlink、忽略隐藏/.git/.env/.shelf、清洗文件名、限大小/数量。

use crate::catalog::{self, Actor};
use crate::config::Config;
use crate::content_store::ContentStore;
use crate::ingest::MAX_BLOB_BYTES;
use base64::Engine;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

pub struct ImportReport {
    pub imported: usize,
    pub folders: usize,
    pub skipped: Vec<String>,
}

const MAX_TOTAL_BYTES: u64 = 500 * 1024 * 1024; // 总量上限(IMPORT-7)
const MAX_FILES: usize = 2000; // 数量上限
const MAX_PATH_LEN: usize = 4096; // 超长路径(IMPORT-6)
const BLOCK: &[&str] = &[".git", ".env", ".shelf", ".ssh", "node_modules", "target"];

fn is_hidden_or_blocked(name: &str) -> bool {
    name.starts_with('.') || BLOCK.contains(&name)
}

/// 清洗文件名:去控制字符 / 路径分隔符(IMPORT-5)。
fn clean_name(name: &str) -> String {
    name.chars().filter(|c| !c.is_control() && *c != '/' && *c != '\\').collect()
}

pub fn import_dir(conn: &Connection, cfg: &Config, store: &ContentStore, actor: &Actor, root: &Path, into_folder: &str) -> Result<ImportReport, String> {
    let canon_root = std::fs::canonicalize(root).map_err(|e| format!("无法访问导入根: {e}"))?;
    if !canon_root.is_dir() {
        return Err("导入路径不是目录".into());
    }
    let mut rep = ImportReport { imported: 0, folders: 0, skipped: vec![] };
    let mut total: u64 = 0;
    walk(conn, cfg, store, actor, &canon_root, &canon_root, into_folder, &mut rep, &mut total)?;
    Ok(rep)
}

#[allow(clippy::too_many_arguments)]
fn walk(
    conn: &Connection,
    cfg: &Config,
    store: &ContentStore,
    actor: &Actor,
    canon_root: &Path,
    dir: &Path,
    folder_id: &str,
    rep: &mut ImportReport,
    total: &mut u64,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    for entry in entries.flatten() {
        if rep.imported >= MAX_FILES {
            rep.skipped.push("(达到文件数量上限,其余略过)".into());
            return Ok(());
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if is_hidden_or_blocked(&name) {
            continue; // IMPORT-4
        }
        if path.to_string_lossy().len() > MAX_PATH_LEN {
            rep.skipped.push(format!("{name}(路径超长)"));
            continue; // IMPORT-6
        }
        // IMPORT-2:不跟随 symlink
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.file_type().is_symlink() {
            rep.skipped.push(format!("{name}(symlink,跳过)"));
            continue;
        }
        // IMPORT-1:canonicalize 后仍在 root 内
        let canon: PathBuf = match std::fs::canonicalize(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        if !canon.starts_with(canon_root) {
            rep.skipped.push(format!("{name}(越出导入根)"));
            continue;
        }

        if meta.is_dir() {
            let r = catalog::create_folder(conn, actor, Some(folder_id), &clean_name(&name));
            if let Some(fid) = r.body.get("id").and_then(|v| v.as_str()) {
                rep.folders += 1;
                let fid = fid.to_string();
                walk(conn, cfg, store, actor, canon_root, &canon, &fid, rep, total)?;
            }
        } else if meta.is_file() {
            if meta.len() as usize > MAX_BLOB_BYTES {
                rep.skipped.push(format!("{name}(超单文件上限)"));
                continue; // IMPORT-7
            }
            *total += meta.len();
            if *total > MAX_TOTAL_BYTES {
                rep.skipped.push("(达到总量上限,其余略过)".into());
                return Ok(());
            }
            let bytes = match std::fs::read(&canon) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            let resp = catalog::create_node(conn, cfg, store, actor, folder_id, &clean_name(&name), &b64);
            if resp.status == 200 {
                rep.imported += 1;
            } else {
                rep.skipped.push(format!("{name}(导入失败)"));
            }
        }
    }
    Ok(())
}
