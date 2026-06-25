use crate::app::App;
use ratatui::widgets::{Block, Paragraph};

pub fn detail(app: &App) -> Paragraph<'_> {
    let text = app
        .detail
        .as_ref()
        .and_then(|manifest| manifest.projects.first())
        .map(|project| {
            format!(
                "name: {}\npath: {:?}\nremote: {:?}\nrevision: {:?}\ngroups: {:?}\nclone-depth: {:?}",
                project.name,
                project.path,
                project.remote,
                project.revision,
                project.groups,
                project.clone_depth
            )
        })
        .unwrap_or_else(|| String::from("No project selected"));
    Paragraph::new(text).block(Block::bordered().title("Project Detail"))
}
