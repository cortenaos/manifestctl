use crate::app::App;
use ratatui::widgets::{Block, List, ListItem};

pub fn project_list(app: &App) -> List<'_> {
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
