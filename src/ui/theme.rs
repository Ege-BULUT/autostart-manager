//! Windows 11 Task Manager surfaces, with KabutoGames' brass as the accent.

use rune::{Color, Family, TextStyle};
use rune_kit::{Kit, PaletteSeed};

pub fn rgb(hex: u32) -> Color {
    rune::color::hex(&format!("#{hex:06x}")).unwrap_or(Color::BLACK)
}

/// The colours this app draws itself, beside the kit's tokens.
#[derive(Clone)]
pub struct Skin {
    pub dark: bool,
    /// The window behind everything: titlebar and navigation.
    pub frame: Color,
    /// The content panel to the right of the navigation.
    pub panel: Color,
    pub panel_border: Color,
    pub nav_hover: Color,
    pub nav_selected: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub divider: Color,
    pub good: Color,
    pub bad: Color,
    pub warn: Color,
    pub hidden_tag: Color,
}

pub fn skin(dark: bool) -> Skin {
    if dark {
        Skin {
            dark,
            frame: rgb(0x202020),
            panel: rgb(0x272727),
            panel_border: rgb(0x1c1c1c),
            nav_hover: Color::WHITE.alpha(0.06),
            nav_selected: Color::WHITE.alpha(0.085),
            accent: rgb(0xd9a548),
            accent_text: rgb(0x1a1206),
            text: rgb(0xffffff),
            muted: rgb(0xc5c5c5),
            faint: rgb(0x9a9a9a),
            divider: Color::WHITE.alpha(0.08),
            good: rgb(0x6ccb5f),
            bad: rgb(0xff99a4),
            warn: rgb(0xf2c55c),
            hidden_tag: rgb(0xe8b45c),
        }
    } else {
        Skin {
            dark,
            frame: rgb(0xf3f3f3),
            panel: rgb(0xf9f9f9),
            panel_border: rgb(0xe5e5e5),
            nav_hover: Color::BLACK.alpha(0.04),
            nav_selected: Color::BLACK.alpha(0.06),
            accent: rgb(0x9a6514),
            accent_text: rgb(0xffffff),
            text: rgb(0x1b1b1b),
            muted: rgb(0x5d5d5d),
            faint: rgb(0x8a8a8a),
            divider: Color::BLACK.alpha(0.07),
            good: rgb(0x0f7b0f),
            bad: rgb(0xc42b1c),
            warn: rgb(0x9d5d00),
            hidden_tag: rgb(0x8a5a12),
        }
    }
}

pub fn kit(s: &Skin) -> Kit {
    let mut k = Kit::from_palette(PaletteSeed { bg: s.panel, fg: s.text, accent: s.accent });
    // Windows 11 toggles: a white thumb on the accent track in both themes.
    k.c.knob_on = if s.dark { rgb(0x1a1206) } else { Color::WHITE };
    k
}

/// Sora, KabutoGames' display face, for page titles and the wordmark.
pub fn display(size: f32, weight: f32) -> TextStyle {
    TextStyle { family: Family::Named("Sora"), ..TextStyle::new(size, weight) }
}

/// Figtree, the text face.
pub fn ui(size: f32, weight: f32) -> TextStyle {
    TextStyle { family: Family::Named("Figtree"), ..TextStyle::new(size, weight) }
}
