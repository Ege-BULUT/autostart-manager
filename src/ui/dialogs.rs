//! Confirmations, Settings and About, and the bottom-right notice.

use rune::{ColorScheme, El, Tx, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit, SegmentedControl, Switch, Toast, ToastRegion};

use super::state::{App, Confirm, Notice};
use super::theme::{self, Skin};
use crate::settings::{Lang, LangPref, ThemePref};

pub fn notice(n: &Notice, sk: &Skin, k: &Kit) -> El {
    let icon = if n.ok { &rune_kit::glyphs::CIRCLE_CHECK } else { &rune_kit::glyphs::WARNING };
    let t = Toast::new(format!("notice-{}", n.serial), n.title.clone())
        .description(n.detail.clone())
        .icon(k, icon)
        .width(360.0)
        .on_close(|s: &mut App| s.notice = None)
        .closable()
        .build(k);
    let _ = sk;
    ToastRegion::new().pin(None, None, Some(20.0), Some(20.0)).toast(t).build(k)
}

pub fn confirm(s: &App, sk: &Skin, k: &Kit, layer: &mut Vec<El>) {
    let Some(c) = &s.confirm else { return };
    let l = s.lang();
    let (title, body, action) = match c {
        Confirm::Disable { id } => {
            let e = s.entry(id);
            let name = e.map(|e| e.name.clone()).unwrap_or_default();
            let service = e.is_some_and(|e| e.source == crate::model::Source::Service);
            let body = match (l, service) {
                (Lang::Tr, true) => format!(
                    "\"{name}\" bir servis. Kapatınca Windows açılışında başlamaz, \"El ile\" moduna alınır: bir uygulama ihtiyaç duyarsa yine çalışabilir. Bağlı özellikler çalışmayabilir. İstediğiniz zaman geri açabilirsiniz."
                ),
                (Lang::En, true) => format!(
                    "\"{name}\" is a service. Turned off, it won't start with Windows; it is set to Manual, so an app that needs it can still start it. Features that rely on it may stop working. You can turn it back on any time."
                ),
                (Lang::Tr, false) => format!("\"{name}\" bir Microsoft/Windows bileşeni. Kapatmak bazı Windows özelliklerini etkileyebilir. İstediğiniz zaman geri açabilirsiniz."),
                (Lang::En, false) => format!("\"{name}\" is part of Microsoft Windows. Turning it off can affect some Windows features. You can turn it back on any time."),
            };
            (l.t("Otomatik başlatma kapatılsın mı?", "Turn off startup?"), body, l.t("Kapat", "Turn off"))
        }
        Confirm::EndEntry { id } => {
            let name = s.entry(id).map(|e| e.name.clone()).unwrap_or_default();
            let body = match l {
                Lang::Tr => format!("\"{name}\" şimdi kapatılacak. Kaydedilmemiş veriler kaybolabilir. Otomatik başlatması ayrıca kapatılmazsa bir sonraki açılışta yeniden başlar."),
                Lang::En => format!("\"{name}\" will close now. Unsaved data may be lost. Unless its startup is turned off too, it starts again next time."),
            };
            (l.t("Görev sonlandırılsın mı?", "End task?"), body, l.t("Sonlandır", "End task"))
        }
        Confirm::EndProcess { pid, name } => {
            let body = match l {
                Lang::Tr => format!("{name} (PID {pid}) şimdi kapatılacak. Kaydedilmemiş veriler kaybolabilir."),
                Lang::En => format!("{name} (PID {pid}) will close now. Unsaved data may be lost."),
            };
            (l.t("Süreç sonlandırılsın mı?", "End process?"), body, l.t("Sonlandır", "End process"))
        }
    };
    let footer = row()
        .w_full()
        .gap(8.0)
        .justify_end()
        .child(Button::new(l.t("Vazgeç", "Cancel")).variant(ButtonVariant::Outline).on_press_tx(|s: &mut App, tx: &mut Tx| s.answer(false, tx)).build(k).key("confirm-no"))
        .child(Button::new(action).variant(ButtonVariant::Contrast).on_press_tx(|s: &mut App, tx: &mut Tx| s.answer(true, tx)).build(k).key("confirm-yes"));
    Dialog::new("confirm", title)
        .open(true)
        .modal(true)
        .width(440.0)
        .fit()
        .child(col().w_full().px(20.0).pb(12.0).child(text(body).font(theme::ui(13.5, 400.0)).color(sk.text).wrap()))
        .footer(footer)
        .on_close(|s: &mut App| s.confirm = None)
        .build(k, layer);
}

pub fn settings(s: &App, sk: &Skin, k: &Kit, layer: &mut Vec<El>) {
    if !s.settings_open {
        return;
    }
    let l = s.lang();
    let section = |title: &str, control: El| {
        col().w_full().gap(8.0).child(text(title.to_owned()).font(theme::ui(12.5, 600.0)).color(sk.muted)).child(control)
    };
    let lang_i = match s.prefs.lang {
        LangPref::System => 0,
        LangPref::Tr => 1,
        LangPref::En => 2,
    };
    let lang = SegmentedControl::new(&[l.t("Sistem", "System"), "Türkçe", "English"], Some(lang_i))
        .label(l.t("Dil", "Language"))
        .on_pick(|s: &mut App, i, _| {
            s.prefs.lang = [LangPref::System, LangPref::Tr, LangPref::En][i.min(2)];
            s.save_prefs();
        })
        .build(k);
    let theme_i = match s.prefs.theme {
        ThemePref::System => 0,
        ThemePref::Light => 1,
        ThemePref::Dark => 2,
    };
    let theme_ctl = SegmentedControl::new(&[l.t("Sistem", "System"), l.t("Açık", "Light"), l.t("Koyu", "Dark")], Some(theme_i))
        .label(l.t("Tema", "Theme"))
        .on_pick(|s: &mut App, i, tx: &mut Tx| {
            s.prefs.theme = [ThemePref::System, ThemePref::Light, ThemePref::Dark][i.min(2)];
            tx.set_color_scheme(scheme(s.prefs.theme));
            s.save_prefs();
        })
        .build(k);
    let ms_label = l.t("Microsoft ve Windows öğelerini gizle", "Hide Microsoft and Windows items");
    let ms = row()
        .w_full()
        .gap(16.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(text(ms_label).font(theme::ui(13.5, 500.0)).color(sk.text))
                .child(text(l.t("Listeler sizin kurduğunuz programlara odaklanır.", "Lists focus on the programs you installed.")).font(theme::ui(12.5, 400.0)).color(sk.muted).wrap()),
        )
        .child(
            Switch::new(s.prefs.hide_microsoft)
                .label(ms_label)
                .hide_label()
                .on_toggle(|s: &mut App| {
                    s.prefs.hide_microsoft = !s.prefs.hide_microsoft;
                    s.save_prefs();
                })
                .build(k),
        );
    let about = col()
        .w_full()
        .gap(8.0)
        .pt(6.0)
        .child(el().key("wordmark").size(180.0, 45.0).pixels(super::wordmark()))
        .child(text(format!("AutoStart Manager {}", env!("CARGO_PKG_VERSION"))).font(theme::ui(13.0, 600.0)).color(sk.text))
        .child(text("© 2026 KabutoGames").font(theme::ui(12.0, 400.0)).color(sk.muted))
        .child(if s.snap.elevated {
            text(l.t("Yönetici olarak çalışıyor", "Running as administrator")).font(theme::ui(12.0, 400.0)).color(sk.good)
        } else {
            admin_row(l, sk, k)
        });
    Dialog::new("settings", l.t("Ayarlar", "Settings"))
        .open(true)
        .modal(true)
        .width(460.0)
        .fit()
        .child(
            col()
                .w_full()
                .px(20.0)
                .pb(16.0)
                .gap(18.0)
                .child(section(l.t("Dil", "Language"), lang))
                .child(section(l.t("Tema", "Theme"), theme_ctl))
                .child(ms)
                .child(el().w_full().h(1.0).fill(sk.divider))
                .child(about),
        )
        .footer(row().w_full().justify_end().child(Button::new(l.t("Tamam", "Done")).variant(ButtonVariant::Contrast).on_press(|s: &mut App| s.settings_open = false).build(k).key("settings-done")))
        .on_close(|s: &mut App| s.settings_open = false)
        .build(k, layer);
}

/// The warning that some items need administrator rights, with the way to get them.
pub fn admin_row(l: Lang, sk: &Skin, k: &Kit) -> El {
    row()
        .key("admin-row")
        .w_full()
        .gap(12.0)
        .center_y()
        .justify_between()
        .flex_wrap()
        .child(text(l.t("Yönetici olarak çalışmıyor: bazı öğeler değiştirilemez", "Not running as administrator: some items can't be changed")).font(theme::ui(12.0, 400.0)).color(sk.warn).wrap().shrink().min_w(0.0))
        .child(
            Button::new(l.t("Yönetici olarak yeniden başlat", "Restart as administrator"))
                .variant(ButtonVariant::Outline)
                .icon(&super::icons::SHIELD)
                .on_press_tx(|s: &mut App, tx: &mut Tx| s.restart_as_admin(tx))
                .build(k)
                .key("restart-admin"),
        )
}

pub fn scheme(t: ThemePref) -> ColorScheme {
    match t {
        ThemePref::System => ColorScheme::System,
        ThemePref::Light => ColorScheme::Light,
        ThemePref::Dark => ColorScheme::Dark,
    }
}
