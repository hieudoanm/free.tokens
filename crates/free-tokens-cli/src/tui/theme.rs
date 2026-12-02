//! Colour palette approximating omni's ANSI-256 theme (itself matching the
//! old Go CLI's lipgloss colours).

use ratatui::style::{Color, Modifier, Style};

fn ansi(v: u8) -> Color {
    Color::Indexed(v)
}

/// Warning / thinking amber.
pub fn warning() -> Style {
    Style::default().fg(ansi(220))
}

/// Dim / muted text.
pub fn dim() -> Style {
    Style::default().fg(ansi(240))
}

/// Status line / footer text.
pub fn footer() -> Style {
    Style::default().fg(ansi(243))
}

/// Chat role labels.
pub fn label_user() -> Style {
    Style::default().fg(ansi(99)).add_modifier(Modifier::BOLD)
}

pub fn label_assistant() -> Style {
    Style::default().fg(ansi(42)).add_modifier(Modifier::BOLD)
}

pub fn label_error() -> Style {
    Style::default().fg(ansi(196)).add_modifier(Modifier::BOLD)
}

/// Chat message box background.
pub fn chat_bg() -> Style {
    Style::default().bg(ansi(233))
}

/// Chat input box border.
pub fn input_border() -> Style {
    Style::default().fg(ansi(39))
}
