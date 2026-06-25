use crate::manifest::{ManifestFile, ManifestSummary};

pub struct App {
    pub files: Vec<ManifestSummary>,
    pub selected: usize,
    pub detail: Option<ManifestFile>,
    pub status: String,
}

impl App {
    pub fn new(files: Vec<ManifestSummary>) -> Self {
        Self {
            files,
            selected: 0,
            detail: None,
            status: String::from("q quit  a add placeholder"),
        }
    }
}
