use crate::app::App;
use crate::manifest::ManifestSummary;
use crate::parser::parse_manifest;
use anyhow::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, List, ListItem, Paragraph};
use std::fs;
use std::io::stdout;
use std::path::{Path, PathBuf};

pub fn run(root: Option<PathBuf>) -> Result<()> {
    let root = root.unwrap_or(std::env::current_dir()?);
    let mut app = App::new(find_manifest_files(&root)?);
    load_selected(&root, &mut app)?;

    enable_raw_mode()?;
    let mut out = stdout();
    execute!(out, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(out))?;
    let result = run_loop(&mut terminal, &root, &mut app);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    root: &Path,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|frame| {
            let [main, footer] =
                Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(frame.area());
            let [files, projects, detail] = Layout::horizontal([
                Constraint::Percentage(25),
                Constraint::Percentage(40),
                Constraint::Percentage(35),
            ])
            .areas(main);
            frame.render_widget(file_list(app), files);
            frame.render_widget(project_list(app), projects);
            frame.render_widget(project_detail(app), detail);
            frame.render_widget(Paragraph::new(app.status.as_str()), footer);
        })?;
        if handle_key(root, app)? {
            break;
        }
    }
    Ok(())
}

fn handle_key(root: &Path, app: &mut App) -> Result<bool> {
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

fn file_list(app: &App) -> List<'_> {
    let items = app.files.iter().enumerate().map(|(index, file)| {
        let prefix = if index == app.selected { "> " } else { "  " };
        ListItem::new(format!("{prefix}{}", file.label))
    });
    List::new(items.collect::<Vec<_>>()).block(Block::bordered().title("Files"))
}

fn project_list(app: &App) -> List<'_> {
    let items = app
        .detail
        .as_ref()
        .map(|manifest| {
            manifest
                .projects
                .iter()
                .map(|project| ListItem::new(project.name.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    List::new(items).block(Block::bordered().title("Projects"))
}

fn project_detail(app: &App) -> Paragraph<'_> {
    let text = app
        .detail
        .as_ref()
        .and_then(|manifest| manifest.projects.first())
        .map(|project| format!("name: {}\npath: {:?}\nremote: {:?}\nrevision: {:?}\ngroups: {:?}\nclone-depth: {:?}", project.name, project.path, project.remote, project.revision, project.groups, project.clone_depth))
        .unwrap_or_else(|| String::from("No project selected"));
    Paragraph::new(text).block(Block::bordered().title("Project Detail"))
}

fn load_selected(root: &Path, app: &mut App) -> Result<()> {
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

fn find_manifest_files(root: &Path) -> Result<Vec<ManifestSummary>> {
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
