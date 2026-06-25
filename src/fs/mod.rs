use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

pub fn write_with_backup(path: &Path, content: &str) -> Result<PathBuf> {
    let backup = path.with_extension("xml.bak");
    fs::copy(path, &backup).with_context(|| format!("backup {}", path.display()))?;
    fs::write(path, content).with_context(|| format!("write {}", path.display()))?;
    Ok(backup)
}
