use crate::app::App;
use ratatui::widgets::{Block, List, ListItem};

pub fn file_list(app: &App) -> List<'_> {
    let items = app.files.iter().enumerate().map(|(index, file)| {
        let prefix = if index == app.selected { "> " } else { "  " };
        ListItem::new(format!("{prefix}{}", file.label))
    });
    List::new(items.collect::<Vec<_>>()).block(Block::bordered().title("Files"))
}
