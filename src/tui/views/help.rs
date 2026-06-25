use crate::app::App;
use ratatui::widgets::Paragraph;

pub fn help(app: &App) -> Paragraph<'_> {
    Paragraph::new(app.status.as_str())
}
