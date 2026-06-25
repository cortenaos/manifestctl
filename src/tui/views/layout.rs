use ratatui::layout::{Constraint, Layout, Rect};

pub struct Areas {
    pub files: Rect,
    pub projects: Rect,
    pub detail: Rect,
    pub footer: Rect,
}

pub fn layout(area: Rect) -> Areas {
    let [main, footer] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    let [files, projects, detail] = Layout::horizontal([
        Constraint::Percentage(25),
        Constraint::Percentage(40),
        Constraint::Percentage(35),
    ])
    .areas(main);
    Areas {
        files,
        projects,
        detail,
        footer,
    }
}
