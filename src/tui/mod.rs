use crate::app::App;
use crate::tui::events::{find_manifest_files, handle_key, load_selected};
use crate::tui::terminal::{AppTerminal, enter, leave};
use crate::tui::views::{detail, file_list, help, layout, project_list};
use anyhow::Result;
use std::path::{Path, PathBuf};

pub mod events;
pub mod terminal;
pub mod views;

pub fn run(root: Option<PathBuf>) -> Result<()> {
    let root = root.unwrap_or(std::env::current_dir()?);
    let mut app = App::new(find_manifest_files(&root)?);
    load_selected(&root, &mut app)?;
    let mut terminal = enter()?;
    let result = run_loop(&mut terminal, &root, &mut app);
    leave(&mut terminal)?;
    result
}

fn run_loop(terminal: &mut AppTerminal, root: &Path, app: &mut App) -> Result<()> {
    loop {
        terminal.draw(|frame| {
            let areas = layout(frame.area());
            frame.render_widget(file_list(app), areas.files);
            frame.render_widget(project_list(app), areas.projects);
            frame.render_widget(detail(app), areas.detail);
            frame.render_widget(help(app), areas.footer);
        })?;
        if handle_key(root, app)? {
            break;
        }
    }
    Ok(())
}
