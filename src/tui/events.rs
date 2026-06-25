use crate::app::App;
use crate::manifest::ManifestSummary;
use crate::parser::parse_manifest;
use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::fs;
use std::path::Path;

pub fn handle_key(root: &Path, app: &mut App) -> Result<bool> {
    if let Event::Key(key) = event::read()? {
        if key.kind != KeyEventKind::Press {
            return Ok(false);
        }
        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Down if app.selected + 1 < app.files.len() => {
                app.selected += 1;
                load_selected(root, app)?;
            }
            KeyCode::Up if app.selected > 0 => {
                app.selected -= 1;
                load_selected(root, app)?;
            }
            KeyCode::Char('a') => {
                app.status = String::from("add-project form is placeholder only");
            }
            _ => {}
        }
    }
    Ok(false)
}

pub fn load_selected(root: &Path, app: &mut App) -> Result<()> {
    let Some(file) = app.files.get(app.selected) else {
        app.detail = None;
        app.status = String::from("no manifest files found");
        return Ok(());
    };
    let xml =
        fs::read_to_string(&file.path).with_context(|| format!("read {}", file.path.display()))?;
    app.detail = Some(parse_manifest(&xml)?);
    app.status = format!(
        "{} | q quit  arrows move  a add placeholder",
        display(root, &file.path)
    );
    Ok(())
}

pub fn find_manifest_files(root: &Path) -> Result<Vec<ManifestSummary>> {
    let mut files = Vec::new();
    visit(root, root, &mut files)?;
    files.sort_by(|left, right| left.label.cmp(&right.label));
    Ok(files)
}

fn visit(root: &Path, dir: &Path, files: &mut Vec<ManifestSummary>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("read dir {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            visit(root, &path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "xml") {
            files.push(ManifestSummary {
                label: display(root, &path),
                path,
            });
        }
    }
    Ok(())
}

fn display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
