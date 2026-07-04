//! 内容库:blobs/<sha256> 原件、previews/<sha256> 预览产物(SDD §4/§12,天然去重)。

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub struct ContentStore {
    blobs: PathBuf,
    previews: PathBuf,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

impl ContentStore {
    /// root 通常是 .shelf/(与 state.sqlite 同级)。
    pub fn new(root: &Path) -> Result<ContentStore, String> {
        let blobs = root.join("blobs");
        let previews = root.join("previews");
        std::fs::create_dir_all(&blobs).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&previews).map_err(|e| e.to_string())?;
        Ok(ContentStore { blobs, previews })
    }

    /// 落原件,返回 "sha256:<hex>"。
    pub fn put_blob(&self, bytes: &[u8]) -> Result<String, String> {
        let hex = sha256_hex(bytes);
        let p = self.blobs.join(&hex);
        if !p.exists() {
            std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
        }
        Ok(format!("sha256:{hex}"))
    }

    /// 落预览产物,返回 "sha256:<hex>"。
    pub fn put_preview(&self, bytes: &[u8]) -> Result<String, String> {
        let hex = sha256_hex(bytes);
        let p = self.previews.join(&hex);
        if !p.exists() {
            std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
        }
        Ok(format!("sha256:{hex}"))
    }

    pub fn read_blob(&self, sha: &str) -> Option<Vec<u8>> {
        std::fs::read(self.blobs.join(strip(sha))).ok()
    }
    pub fn read_preview(&self, sha: &str) -> Option<Vec<u8>> {
        std::fs::read(self.previews.join(strip(sha))).ok()
    }
    pub fn has_blob(&self, sha: &str) -> bool {
        self.blobs.join(strip(sha)).exists()
    }
}

fn strip(sha: &str) -> &str {
    sha.strip_prefix("sha256:").unwrap_or(sha)
}
