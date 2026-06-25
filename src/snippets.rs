use crate::manifest::ManifestFile;
use crate::writer::render_manifest;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn create_snippet(root: &Path, name: &str) -> Result<()> {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
    }
    let content = render_manifest(&ManifestFile::default())?;
    fs::write(&path, content).with_context(|| format!("write {}", path.display()))
}

pub fn include_snippet(default_xml: &mut ManifestFile, name: &str) {
    if !default_xml
        .includes
        .iter()
        .any(|include| include.name == name)
    {
        default_xml.add_include(name);
    }
}
