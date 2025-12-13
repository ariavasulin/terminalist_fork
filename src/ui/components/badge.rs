use crate::entities::label;
use crate::ui::theme::Theme;
use ratatui::{
    style::{Modifier, Style},
    text::Span,
};

/// Create badges with parentheses for duration
#[must_use]
pub fn create_paren_badge(text: &str) -> Span<'static> {
    Span::styled(
        format!("({text})"),
        Style::default()
            .fg(Theme::DURATION)
            .add_modifier(Modifier::BOLD),
    )
}

/// Create a label badge with custom color
#[must_use]
pub fn create_label_badge(name: &str) -> Span<'static> {
    let style = Style::default().fg(Theme::LABEL).add_modifier(Modifier::BOLD);

    Span::styled(format!("@{}", name), style)
}

/// Create task badges optimized for terminal compatibility
#[must_use]
pub fn create_task_badges(
    is_recurring: bool,
    _has_deadline: bool,
    duration: Option<&str>,
    labels: &[label::Model],
) -> Vec<Span<'static>> {
    let mut badges = Vec::new();

    if is_recurring {
        badges.push(Span::styled("🔄", Style::default()));
    }

    if let Some(duration) = duration {
        badges.push(create_paren_badge(duration));
    }

    for label in labels {
        badges.push(create_label_badge(&label.name));
    }

    badges
}

/// Create priority badges with flag symbols
#[must_use]
pub fn create_priority_badge(priority: i32) -> Option<Span<'static>> {
    match priority {
        4 => Some(Span::styled(
            "⚑",
            Style::default().fg(Theme::PRIORITY_P1).add_modifier(Modifier::BOLD),
        )), // P1 = red flag
        3 => Some(Span::styled(
            "⚑",
            Style::default().fg(Theme::PRIORITY_P2).add_modifier(Modifier::BOLD),
        )), // P2 = orange flag
        2 => Some(Span::styled(
            "⚑",
            Style::default().fg(Theme::PRIORITY_P3).add_modifier(Modifier::BOLD),
        )), // P3 = blue flag
        1 => Some(Span::styled("⚐", Style::default().fg(Theme::PRIORITY_P4))), // P4 = muted flag
        _ => Some(Span::styled("⚐", Style::default().fg(Theme::PRIORITY_P4))), // Unknown priority = P4
    }
}
