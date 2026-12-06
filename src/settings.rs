//! Preferences kept in HKCU, and the language strings.

use crate::model::{Hive, RegPath};
use crate::win::reg;

pub const VENDOR_KEY: &str = "SOFTWARE\\KabutoGames\\AutoStart Manager";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    /// The Turkish or English text.
    pub fn t(self, tr: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Tr => tr,
            Lang::En => en,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LangPref {
    System,
    Tr,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePref {
    System,
    Light,
    Dark,
}

/// `--lang tr|en` on the command line (screenshots, testing); wins over the saved choice.
pub static LANG_OVERRIDE: std::sync::OnceLock<LangPref> = std::sync::OnceLock::new();

#[derive(Clone, Debug)]
pub struct Prefs {
    pub lang: LangPref,
    pub theme: ThemePref,
    pub hide_microsoft: bool,
}

fn key() -> RegPath {
    RegPath::new(Hive::CurrentUser, VENDOR_KEY)
}

fn system_is_turkish() -> bool {
    let id = unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() };
    id & 0x3ff == 0x1f
}

impl Prefs {
    pub fn load() -> Prefs {
        let k = key();
        Prefs {
            lang: LANG_OVERRIDE.get().copied().unwrap_or(match reg::get_dword(&k, "Language") {
                Some(1) => LangPref::Tr,
                Some(2) => LangPref::En,
                _ => LangPref::System,
            }),
            theme: match reg::get_dword(&k, "Theme") {
                Some(1) => ThemePref::Light,
                Some(2) => ThemePref::Dark,
                _ => ThemePref::System,
            },
            hide_microsoft: reg::get_dword(&k, "HideMicrosoft").unwrap_or(1) != 0,
        }
    }

    pub fn save(&self) {
        let k = key();
        let _ = reg::set_dword(&k, "Language", match self.lang {
            LangPref::System => 0,
            LangPref::Tr => 1,
            LangPref::En => 2,
        });
        let _ = reg::set_dword(&k, "Theme", match self.theme {
            ThemePref::System => 0,
            ThemePref::Light => 1,
            ThemePref::Dark => 2,
        });
        let _ = reg::set_dword(&k, "HideMicrosoft", self.hide_microsoft as u32);
    }

    pub fn lang(&self) -> Lang {
        match self.lang {
            LangPref::Tr => Lang::Tr,
            LangPref::En => Lang::En,
            LangPref::System => {
                if system_is_turkish() {
                    Lang::Tr
                } else {
                    Lang::En
                }
            }
        }
    }
}
