/// Theme module for terminalist
/// Optimized for Solarized Light color scheme
use ratatui::style::Color;

/// Solarized Light color palette
pub struct SolarizedLight;

impl SolarizedLight {
    // Solarized base colors (adjusted for light background)
    pub const BASE03: Color = Color::Rgb(0, 43, 54);      // base03 - darkest
    pub const BASE02: Color = Color::Rgb(7, 54, 66);      // base02
    pub const BASE01: Color = Color::Rgb(88, 110, 117);   // base01 - emphasized content
    pub const BASE00: Color = Color::Rgb(101, 123, 131);  // base00 - body text
    pub const BASE0: Color = Color::Rgb(131, 148, 150);   // base0 - comments
    pub const BASE1: Color = Color::Rgb(147, 161, 161);   // base1 - muted
    pub const BASE2: Color = Color::Rgb(238, 232, 213);   // base2 - background highlights
    pub const BASE3: Color = Color::Rgb(253, 246, 227);   // base3 - background

    // Solarized accent colors
    pub const YELLOW: Color = Color::Rgb(181, 137, 0);    // yellow
    pub const ORANGE: Color = Color::Rgb(203, 75, 22);    // orange
    pub const RED: Color = Color::Rgb(220, 50, 47);       // red
    pub const MAGENTA: Color = Color::Rgb(211, 54, 130);  // magenta
    pub const VIOLET: Color = Color::Rgb(108, 113, 196);  // violet
    pub const BLUE: Color = Color::Rgb(38, 139, 210);     // blue
    pub const CYAN: Color = Color::Rgb(42, 161, 152);     // cyan
    pub const GREEN: Color = Color::Rgb(133, 153, 0);     // green
}

/// Application theme colors
pub struct Theme;

impl Theme {
    // Text colors
    pub const TEXT_PRIMARY: Color = SolarizedLight::BASE00;      // Main text
    pub const TEXT_SECONDARY: Color = SolarizedLight::BASE1;     // Secondary/muted text
    pub const TEXT_TERTIARY: Color = SolarizedLight::BASE0;      // Comments/descriptions
    pub const TEXT_EMPHASIS: Color = SolarizedLight::BASE01;     // Emphasized text

    // Status colors
    pub const STATUS_SELECTED: Color = SolarizedLight::BLUE;     // Selected items
    pub const STATUS_COMPLETED: Color = SolarizedLight::GREEN;   // Completed tasks
    pub const STATUS_DELETED: Color = SolarizedLight::RED;       // Deleted tasks
    pub const STATUS_PENDING: Color = SolarizedLight::BASE00;    // Pending/normal tasks

    // UI element colors
    pub const HEADER: Color = SolarizedLight::CYAN;              // Section headers
    pub const PROJECT: Color = SolarizedLight::BLUE;             // Project tags
    pub const DUE_DATE: Color = SolarizedLight::ORANGE;          // Due dates
    pub const TREE_CONNECTOR: Color = SolarizedLight::BASE1;     // Tree/hierarchy lines
    pub const SEPARATOR: Color = SolarizedLight::BASE1;          // Separators
    pub const BORDER: Color = SolarizedLight::BASE1;             // Borders

    // Badge and metadata colors
    pub const PRIORITY_P1: Color = SolarizedLight::RED;          // Priority 1 (highest)
    pub const PRIORITY_P2: Color = SolarizedLight::ORANGE;       // Priority 2
    pub const PRIORITY_P3: Color = SolarizedLight::BLUE;         // Priority 3
    pub const PRIORITY_P4: Color = SolarizedLight::BASE0;        // Priority 4 (lowest)
    pub const LABEL: Color = SolarizedLight::VIOLET;             // Labels
    pub const DURATION: Color = SolarizedLight::CYAN;            // Duration badges
    pub const RECURRING: Color = SolarizedLight::MAGENTA;        // Recurring task indicator

    // State overlays
    pub const COMPLETED_TEXT: Color = SolarizedLight::BASE1;     // Strikethrough completed
    pub const CHILD_COUNT: Color = SolarizedLight::BASE0;        // Child task counts
    pub const DESCRIPTION: Color = SolarizedLight::BASE0;        // Task descriptions
}
