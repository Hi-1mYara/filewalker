use ratatui::style::{Modifier, Style};
use serde::{Deserialize, Serialize};

pub(crate) const HIGHLIGHT_STYLE: Modifier = Modifier::BOLD;
pub(crate) const HIGHLIGHT_SYMBOL: &str = " > ";

pub(crate) struct Theme<'a> {
    main_style: Style,
    highlight_style: HighlightStyle<'a>,
}

pub(crate) struct HighlightStyle<'a> {
    style: Style,
    symbol: &'a str
}

#[derive(Serialize, Deserialize, Debug, Default)]
pub(crate) enum ThemeOpts {
    #[default]
    #[serde(rename = "default")]
    Default,
}

pub(crate) const DEFAULT_THEME: Theme = Theme {
    main_style: Style::new(),
    highlight_style: HighlightStyle { 
        style: Style {
            fg: None,
            bg: None,
            underline_color: None,
            add_modifier: Modifier::REVERSED,
            sub_modifier: Modifier::empty(),
        }, 
        symbol: " > "
    },
};

impl Theme<'_> {
    const fn get_theme(opt: ThemeOpts) -> Self {
        match opt {
            ThemeOpts::Default => DEFAULT_THEME,
        }
    }
}
