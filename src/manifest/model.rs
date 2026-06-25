use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub name: String,
    pub fetch: Option<String>,
    pub review: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultRemote {
    pub remote: Option<String>,
    pub revision: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Include {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub path: Option<String>,
    pub remote: Option<String>,
    pub revision: Option<String>,
    pub groups: Option<String>,
    pub clone_depth: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ManifestFile {
    pub remotes: Vec<Remote>,
    pub default: Option<DefaultRemote>,
    pub includes: Vec<Include>,
    pub projects: Vec<Project>,
}

impl ManifestFile {
    pub fn add_project(&mut self, project: Project) {
        self.projects.push(project);
    }

    pub fn add_include(&mut self, name: impl Into<String>) {
        self.includes.push(Include { name: name.into() });
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestSummary {
    pub path: PathBuf,
    pub label: String,
}
