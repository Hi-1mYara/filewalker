pub(crate) mod screen;
pub(crate) mod search;

use ratatui::style::Modifier;
pub(crate) use screen::BrowserScreen;

pub(crate) const HIGHLIGHT_STYLE: Modifier = Modifier::BOLD;
pub(crate) const HIGHLIGHT_SYMBOL: &str = " > ";
