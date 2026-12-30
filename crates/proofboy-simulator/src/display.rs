//! The inner viewport never wraps. Pagination is explicit and independent of
//! terminal dimensions. If the complete device cannot fit, inputs are frozen.
use crate::app::View;
use crate::pages::{Tone, HEIGHT, WIDTH};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::{Block, BorderType, Paragraph},
    Frame,
};

pub const COLUMNS: u16 = 44;
pub const ROWS: u16 = 23;

const SHELL: Color = Color::Rgb(36, 40, 45);
const LCD: Color = Color::Rgb(12, 20, 22);
const TEXT: Color = Color::Rgb(233, 231, 210);
const DIM: Color = Color::Rgb(154, 165, 163);
const GREEN: Color = Color::Rgb(124, 225, 160);
const AMBER: Color = Color::Rgb(254, 193, 97);
const RED: Color = Color::Rgb(255, 111, 115);

pub fn draw(frame: &mut Frame, view: &View) -> bool {
    let area = frame.area();
    if area.width < COLUMNS || area.height < ROWS {
        frame.render_widget(
            Paragraph::new("DEMO\nNeed 44 x 23\nX Reject\nEsc Cancel")
                .style(Style::new().fg(AMBER)),
            area,
        );
        return false;
    }
    let x = area.x + (area.width - COLUMNS) / 2;
    let y = area.y + (area.height - ROWS) / 2;
    let rect = |left, top, width, height| Rect::new(x + left, y + top, width, height);
    let p = &view.page;
    let tone = if view.blocked { Tone::Block } else { p.tone };
    let accent = match tone {
        Tone::Normal => TEXT,
        Tone::Good => GREEN,
        Tone::Warn => AMBER,
        Tone::Block => RED,
    };
    let rim = |bg, fg| {
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::new().bg(bg).fg(fg))
    };
    frame.render_widget(rim(SHELL, DIM), rect(0, 0, COLUMNS, ROWS));
    frame.render_widget(rim(LCD, Color::Rgb(79, 91, 90)), rect(4, 3, 36, 14));
    let mut print = |col, row, width, s: &str, c, bold| {
        let style = Style::new().fg(c);
        let style = if bold {
            style.add_modifier(Modifier::BOLD)
        } else {
            style
        };
        frame.render_widget(Paragraph::new(s).style(style), rect(col, row, width, 1));
    };
    print(4, 1, 17, "P R O O F B O Y", TEXT, true);
    let status = if view.blocked {
        "BLOCKED  /  DEMO"
    } else {
        " SOLANA  /  DEMO"
    };
    print(
        24,
        1,
        16,
        status,
        if view.blocked { RED } else { GREEN },
        true,
    );
    let counter = if view.total > 1 {
        format!("{}/{}", view.number, view.total)
    } else {
        String::new()
    };
    // Fail closed if a future presentation change would silently clip content.
    if p.lines.len() > HEIGHT
        || p.lines.iter().any(|s| !s.is_ascii() || s.len() > WIDTH)
        || p.title.len() + 1 + counter.len() > WIDTH
        || view.controls.len() > WIDTH
    {
        print(6, 6, 32, "DISPLAY ERROR / X TO REJECT", RED, true);
        return false;
    }
    print(6, 4, 32, &p.title, accent, true);
    if !counter.is_empty() {
        let width = counter.len() as u16;
        print(38 - width, 4, width, &counter, DIM, false);
    }
    let rule = "─".repeat(WIDTH);
    print(6, 5, 32, &rule, accent, false);
    for (i, line) in p.lines.iter().enumerate() {
        let highlight = p.title == "SEND SOL" && line.ends_with(" SOL") || line.starts_with('>');
        print(
            6,
            6 + i as u16,
            32,
            line,
            if highlight && !view.blocked {
                GREEN
            } else {
                TEXT
            },
            highlight,
        );
    }
    print(6, 14, 32, &rule, DIM, false);
    print(6, 15, 32, view.controls, accent, false);
    print(6, 18, 6, "  ██", DIM, true);
    print(6, 19, 6, "██████", DIM, true);
    print(6, 20, 6, "  ██", DIM, true);
    print(34, 18, 5, "( Z )", GREEN, true);
    print(28, 19, 5, "( X )", AMBER, true);
    print(35, 19, 3, " A ", DIM, false);
    print(29, 20, 3, " B ", DIM, false);
    print(14, 20, 13, "TAB    ENTER", DIM, false);
    true
}
