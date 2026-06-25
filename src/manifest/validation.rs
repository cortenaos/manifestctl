use crate::manifest::ManifestFile;
use std::collections::HashSet;
use std::path::Path;

pub fn validate_manifest(manifest: &ManifestFile, root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let mut names = HashSet::new();
    let mut paths = HashSet::new();
    let remotes: HashSet<&str> = manifest
        .remotes
        .iter()
        .map(|remote| remote.name.as_str())
        .collect();

    for project in &manifest.projects {
        if project.name.trim().is_empty() {
            errors.push(String::from("project missing required name"));
        }
        if !names.insert(project.name.as_str()) {
            errors.push(format!("duplicate project name {}", project.name));
        }
        let path = project.path.as_deref().unwrap_or(project.name.as_str());
        if !paths.insert(path) {
            errors.push(format!("duplicate project path {path}"));
        }
        if let Some(remote) = &project.remote
            && !remotes.contains(remote.as_str())
        {
            errors.push(format!("unknown remote {remote} for {}", project.name));
        }
        if project.clone_depth == Some(0) {
            errors.push(format!("invalid clone-depth for {}", project.name));
        }
    }

    if let Some(default) = &manifest.default
        && let Some(remote) = &default.remote
        && !remotes.contains(remote.as_str())
    {
        errors.push(format!("unknown default remote {remote}"));
    }

    for include in &manifest.includes {
        if !root.join(&include.name).exists() {
            errors.push(format!("missing include file {}", include.name));
        }
    }

    errors
}
