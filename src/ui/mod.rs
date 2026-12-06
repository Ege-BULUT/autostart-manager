//! The window: a Windows 11 Task Manager frame (titlebar with search, navigation, content panel).

mod details;
mod dialogs;
pub mod icons;
mod processes;
pub mod state;
mod startup;
pub mod text;
pub mod theme;

use std::sync::OnceLock;

use rune::{Color, Cx, El, Icon, Pixels, col, el, row};
use rune::text as txt;
use rune_kit::{Kit, TextInput};

use crate::settings::ThemePref;
use state::{App, Page};
use theme::Skin;

pub const TITLEBAR: f32 = 48.0;

pub fn logo() -> &'static Pixels {
    static P: OnceLock<Pixels> = OnceLock::new();
    P.get_or_init(|| {
        let img = image::load_from_memory(include_bytes!("../../assets/kabuto-mask.png")).map(|i| i.into_rgba8());
        match img {
            Ok(i) => Pixels::from_rgba(i.width(), i.height(), i.into_raw()),
            Err(_) => Pixels::new(),
        }
    })
}

pub fn wordmark() -> &'static Pixels {
    static P: OnceLock<Pixels> = OnceLock::new();
    P.get_or_init(|| {
        let img = image::load_from_memory(include_bytes!("../../assets/wordmark.png")).map(|i| i.into_rgba8());
        match img {
            Ok(i) => Pixels::from_rgba(i.width(), i.height(), i.into_raw()),
            Err(_) => Pixels::new(),
        }
    })
}

pub fn is_dark(s: &App, cx: &Cx<App>) -> bool {
    match s.prefs.theme {
        ThemePref::System => cx.system_dark(),
        ThemePref::Light => false,
        ThemePref::Dark => true,
    }
}

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let sk = theme::skin(is_dark(s, cx));
    let k = theme::kit(&sk);
    let mut layer = Vec::new();

    let body = row()
        .key("body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(nav(s, &sk))
        .child(content(s, cx, &sk, &k, &mut layer));

    let root = col().key("root").w_full().h_full().fill(sk.frame).child(titlebar(s, cx, &sk, &k)).child(body);
    let root = match &s.notice {
        Some(n) => root.child(dialogs::notice(n, &sk, &k)),
        None => root,
    };
    dialogs::confirm(s, &sk, &k, &mut layer);
    dialogs::settings(s, &sk, &k, &mut layer);
    rune_kit::root(root, layer)
}

fn titlebar(s: &App, cx: &mut Cx<App>, sk: &Skin, k: &Kit) -> El {
    let l = s.lang();
    let insets = cx.chrome_insets();
    let placeholder = match s.page {
        Page::Startup => l.t("Ad, yayıncı veya komut ara", "Search name, publisher, command"),
        Page::Processes => l.t("Ad, yayıncı veya PID ara", "Search by name, publisher or PID"),
    };
    let search = TextInput::new(&s.search)
        .placeholder(placeholder)
        .label(l.t("Ara", "Search"))
        .leading_icon(&rune_kit::glyphs::SEARCH)
        .clear_button()
        .height(32.0)
        .on_edit(|s: &mut App| &mut s.search)
        .on_change(|s: &mut App, _| s.refilter())
        .build(k);
    row()
        .key("titlebar")
        .w_full()
        .h(TITLEBAR)
        .pl(16.0 + insets.leading)
        .pr(insets.trailing + 8.0)
        .center_y()
        .gap(12.0)
        .window_drag()
        .child(el().key("tb-logo").size(18.0, 18.0).pixels(logo()).pixels_tint(sk.text))
        .child(txt("AutoStart Manager").font(theme::ui(12.5, 500.0)).color(sk.text))
        .child(el().grow(1.0))
        .child(el().key("tb-search").w(420.0).shrink().no_window_drag().child(search))
        .child(el().grow(1.0))
}

struct NavDef {
    page: Option<Page>,
    icon: &'static Icon,
    tr: &'static str,
    en: &'static str,
    key: &'static str,
}

const NAV: [NavDef; 2] = [
    NavDef { page: Some(Page::Processes), icon: &icons::PROCESSES, tr: "Süreçler", en: "Processes", key: "nav-processes" },
    NavDef { page: Some(Page::Startup), icon: &icons::STARTUP, tr: "Başlangıç uygulamaları", en: "Startup apps", key: "nav-startup" },
];

fn nav_row(sk: &Skin, icon: &'static Icon, label: &str, selected: bool, open: bool, key: &'static str) -> El {
    let marker = el().size(3.0, 16.0).radius(1.5).fill(if selected { sk.accent } else { Color::TRANSPARENT });
    let mut r = row()
        .key(key)
        .h(36.0)
        .mx(4.0)
        .pr(10.0)
        .gap(12.0)
        .center_y()
        .radius(4.0)
        .fill(if selected { sk.nav_selected } else { Color::TRANSPARENT })
        .hover_fill(if selected { sk.nav_selected } else { sk.nav_hover })
        .role("tab")
        .label(label.to_owned())
        .checked(selected)
        .focusable(true)
        .child(marker)
        .child(rune::icon(icon, 16.0).color(sk.text).ml(6.0));
    if open {
        r = r.child(txt(label.to_owned()).font(theme::ui(13.5, if selected { 600.0 } else { 400.0 })).color(sk.text).truncate());
    } else {
        r = r.help(label.to_owned());
    }
    r
}

fn nav(s: &App, sk: &Skin) -> El {
    let l = s.lang();
    let open = s.nav_open;
    let toggle = row()
        .key("nav-toggle")
        .size(40.0, 36.0)
        .mx(4.0)
        .center()
        .radius(4.0)
        .hover_fill(sk.nav_hover)
        .role("button")
        .label(if open { l.t("Gezinmeyi daralt", "Collapse navigation") } else { l.t("Gezinmeyi genişlet", "Expand navigation") })
        .focusable(true)
        .on_press(|s: &mut App| s.nav_open = !s.nav_open)
        .child(rune::icon(&icons::MENU, 16.0).color(sk.text));
    let mut items = col().key("nav-items").gap(2.0).mt(4.0);
    for d in &NAV {
        let selected = d.page == Some(s.page);
        let page = d.page;
        items = items.child(nav_row(sk, d.icon, l.t(d.tr, d.en), selected, open, d.key).on_press(move |s: &mut App| {
            if let Some(p) = page {
                s.page = p;
            }
        }));
    }
    let settings = nav_row(sk, &icons::SETTINGS, l.t("Ayarlar", "Settings"), s.settings_open, open, "nav-settings")
        .on_press(|s: &mut App| s.settings_open = true);
    col()
        .key("nav")
        .w(if open { 232.0 } else { 48.0 })
        .h_full()
        .pb(8.0)
        .motion(rune::tok::motion::SNAPPY)
        .clip_soft(0.0)
        .child(toggle)
        .child(items)
        .child(el().grow(1.0))
        .child(settings)
}

fn content(s: &App, cx: &mut Cx<App>, sk: &Skin, k: &Kit, layer: &mut Vec<El>) -> El {
    let page = match s.page {
        Page::Startup => startup::page(s, cx, sk, k, layer),
        Page::Processes => processes::page(s, cx, sk, k, layer),
    };
    let mut panel = row().key("panel").grow(1.0).h_full().min_w(0.0).child(col().key("page").grow(1.0).h_full().min_w(0.0).clip_soft(0.0).child(page));
    if s.details_open {
        if let Some(d) = details::pane(s, sk, k) {
            panel = panel.child(d);
        }
    }
    col()
        .key("panel-frame")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .fill(sk.panel)
        .corners([8.0, 0.0, 0.0, 0.0])
        .border(1.0, sk.panel_border)
        .clip_soft(0.0)
        .child(panel)
}

/// A Task Manager command-bar button: icon and label, flat until hovered.
/// `compact` (the details pane is open) shows the icon alone, with the label as a tooltip.
pub fn command(sk: &Skin, key: &'static str, icon: &'static Icon, label: &str, enabled: bool, compact: bool) -> El {
    let ink = if enabled { sk.text } else { sk.faint };
    let mut b = row()
        .key(key)
        .h(32.0)
        .px(if compact { 8.0 } else { 11.0 })
        .gap(8.0)
        .center_y()
        .radius(4.0)
        .role("button")
        .label(label.to_owned())
        .child(rune::icon(icon, 16.0).color(ink));
    b = if compact { b.help(label.to_owned()) } else { b.child(txt(label.to_owned()).font(theme::ui(13.0, 400.0)).color(ink)) };
    if enabled {
        b = b.hover_fill(sk.nav_hover).press_fill(sk.nav_selected).focusable(true);
    } else {
        b = b.disabled(true);
    }
    b
}

/// A page heading in Sora with room for commands on the right.
pub fn header(title: &str, sk: &Skin, commands: El) -> El {
    row()
        .key("page-header")
        .w_full()
        .h(56.0)
        .pl(24.0)
        .pr(12.0)
        .center_y()
        .justify_between()
        .gap(12.0)
        .child(txt(title.to_owned()).font(theme::display(19.0, 600.0)).color(sk.text).truncate().min_w(0.0).shrink())
        .child(commands)
}

pub fn dialogs_scheme(t: ThemePref) -> rune::ColorScheme {
    dialogs::scheme(t)
}
