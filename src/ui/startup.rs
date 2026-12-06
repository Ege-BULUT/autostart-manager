//! Startup apps: everything that starts with Windows, Task Manager's list and what it misses.

use std::borrow::Cow;

use rune::{Align, Color, Cx, El, PopupItem, PopupMenu, Tx, col, el, row, text};
use rune_kit::{Cell, Kit, Switch, Table, TableColumn};

use super::state::{App, Confirm, Filter};
use super::theme::{self, Skin};
use super::{command, header, icons, text as t};
use crate::model::{Entry, Source};
use crate::settings::Lang;
use crate::win::shell;

pub fn filter_label(l: Lang, f: Filter) -> &'static str {
    match f {
        Filter::All => l.t("Tümü", "All"),
        Filter::Apps => l.t("Uygulamalar", "Apps"),
        Filter::Tasks => l.t("Zamanlanmış görevler", "Scheduled tasks"),
        Filter::Services => l.t("Servisler", "Services"),
        Filter::Hidden => l.t("Görev Yöneticisi'nde görünmeyenler", "Hidden from Task Manager"),
    }
}

fn selected_entry(s: &App) -> Option<&Entry> {
    s.selected.as_deref().and_then(|id| s.entry(id))
}

pub fn page(s: &App, _cx: &mut Cx<App>, sk: &Skin, k: &Kit, _layer: &mut Vec<El>) -> El {
    let l = s.lang();
    let sel = selected_entry(s);
    let can_on = sel.is_some_and(|e| e.can_toggle() && !e.enabled);
    let can_off = sel.is_some_and(|e| e.can_toggle() && e.enabled);
    let can_end = sel.is_some_and(|e| e.running);
    let can_file = sel.is_some_and(|e| !e.path.is_empty() && !e.missing);
    let commands = row()
        .key("startup-commands")
        .gap(2.0)
        .center_y()
        .child(command(sk, "cmd-enable", &icons::ENABLE, l.t("Etkinleştir", "Enable"), can_on, s.details_open).on_press_tx(|s: &mut App, tx| s.set_many(true, tx)))
        .child(command(sk, "cmd-disable", &icons::DISABLE, l.t("Devre dışı bırak", "Disable"), can_off, s.details_open).on_press_tx(|s: &mut App, tx| s.set_many(false, tx)))
        .child(command(sk, "cmd-end", &icons::END_TASK, l.t("Görevi sonlandır", "End task"), can_end, s.details_open).on_press(|s: &mut App| {
            if let Some(id) = s.selected.clone() {
                s.confirm = Some(Confirm::EndEntry { id });
            }
        }))
        .child(command(sk, "cmd-file", &icons::FOLDER, l.t("Dosya konumunu aç", "Open file location"), can_file, s.details_open).on_press(|s: &mut App| {
            if let Some(e) = selected_entry(s) {
                shell::reveal(&e.path);
            }
        }))
        .child(command(sk, "cmd-refresh", &icons::REFRESH, l.t("Yenile", "Refresh"), !s.scanning, s.details_open).on_press(|s: &mut App| s.rescan()));

    let body = if !s.loaded {
        loading(l, sk, k)
    } else {
        let mut body = col().key("startup-body").w_full().grow(1.0).min_h(0.0);
        if !s.snap.elevated {
            body = body.child(
                row()
                    .key("admin-banner")
                    .mx(24.0)
                    .mb(12.0)
                    .px(14.0)
                    .py(8.0)
                    .radius(6.0)
                    .fill(sk.warn.alpha(0.10))
                    .border(1.0, sk.warn.alpha(0.25))
                    .child(super::dialogs::admin_row(l, sk, k)),
            );
        }
        body.child(summary(s, sk, k)).child(filters(s, sk, k)).child(table(s, sk, k))
    };
    col().key("startup").w_full().h_full().child(header(l.t("Başlangıç uygulamaları", "Startup apps"), sk, commands)).child(body)
}

pub fn loading(l: Lang, sk: &Skin, k: &Kit) -> El {
    col()
        .key("loading")
        .w_full()
        .grow(1.0)
        .center()
        .gap(14.0)
        .child(rune_kit::Spinner::new().size(28.0).build(k))
        .child(text(l.t("Başlangıçta çalışan her şey taranıyor…", "Scanning everything that starts with Windows…")).font(theme::ui(13.0, 400.0)).color(sk.muted))
}

/// Four figures across the top, as Task Manager shows its BIOS time.
fn summary(s: &App, sk: &Skin, _k: &Kit) -> El {
    let l = s.lang();
    let c = s.counts();
    let tile = |key: &'static str, value: usize, label: &str, accent: bool| {
        col()
            .key(key)
            .grow(1.0)
            .min_w(0.0)
            .px(16.0)
            .py(10.0)
            .gap(2.0)
            .radius(6.0)
            .fill(if sk.dark { Color::WHITE.alpha(0.035) } else { Color::WHITE })
            .border(1.0, sk.divider)
            .child(text(value.to_string()).font(theme::display(22.0, 600.0)).color(if accent { sk.hidden_tag } else { sk.text }))
            .child(text(label.to_owned()).font(theme::ui(12.0, 400.0)).color(sk.muted).truncate())
    };
    row()
        .key("summary")
        .w_full()
        .px(24.0)
        .pb(12.0)
        .gap(10.0)
        .child(tile("sum-enabled", c.enabled, l.t("Açık başlangıç öğesi", "Startup items on"), false))
        .child(tile("sum-third", c.third_party, l.t("Microsoft dışı açık öğe", "Non-Microsoft items on"), false))
        .child(tile("sum-hidden", c.hidden, l.t("Görev Yöneticisi'nin göremedikleri", "Missed by Task Manager"), true))
        .child(tile("sum-running", c.running, l.t("Şu an çalışanlar", "Running now"), false))
}

fn filters(s: &App, sk: &Skin, k: &Kit) -> El {
    let l = s.lang();
    let mut chips = row().key("filter-chips").gap(6.0).center_y();
    for f in Filter::ALL {
        let on = s.filter == f;
        let n = s.snap.entries.iter().filter(|e| f.matches(e) && !(s.prefs.hide_microsoft && e.microsoft)).count();
        let key: &'static str = match f {
            Filter::All => "chip-all",
            Filter::Apps => "chip-apps",
            Filter::Tasks => "chip-tasks",
            Filter::Services => "chip-services",
            Filter::Hidden => "chip-hidden",
        };
        chips = chips.child(
            row()
                .key(key)
                .h(28.0)
                .px(12.0)
                .gap(6.0)
                .center_y()
                .radius(14.0)
                .fill(if on { sk.accent } else { Color::TRANSPARENT })
                .border(1.0, if on { sk.accent } else { sk.divider })
                .hover_fill(if on { sk.accent } else { sk.nav_hover })
                .role("radio")
                .checked(on)
                .focusable(true)
                .label(filter_label(l, f))
                .on_press(move |s: &mut App| {
                    s.filter = f;
                    s.refilter();
                })
                .child(text(filter_label(l, f)).font(theme::ui(12.5, if on { 600.0 } else { 400.0 })).color(if on { sk.accent_text } else { sk.text }))
                .child(text(n.to_string()).font(theme::ui(11.5, 500.0)).color(if on { sk.accent_text.alpha(0.75) } else { sk.faint })),
        );
    }
    let ms = Switch::new(s.prefs.hide_microsoft)
        .label(l.t("Microsoft'u gizle", "Hide Microsoft"))
        .on_toggle(|s: &mut App| {
            s.prefs.hide_microsoft = !s.prefs.hide_microsoft;
            s.save_prefs();
        })
        .build(k);
    row().key("filters").w_full().px(24.0).pb(10.0).gap(12.0).center_y().justify_between().flex_wrap().child(chips).child(ms)
}

fn status_cell(e: &Entry, l: Lang, sk: &Skin, k: &Kit) -> El {
    let id = e.id.clone();
    let sw = Switch::new(e.enabled)
        .label(e.name.clone())
        .hide_label()
        .on_toggle_tx(move |s: &mut App, tx: &mut Tx| s.request_toggle(&id, tx));
    let sw = if e.can_toggle() { sw.build(k) } else { sw.build(k).disabled(true) };
    row()
        .gap(8.0)
        .center_y()
        .child(sw)
        .child(text(if e.enabled { l.t("Etkin", "Enabled") } else { l.t("Devre dışı", "Disabled") }).font(theme::ui(12.5, 400.0)).color(if e.enabled { sk.text } else { sk.faint }))
}

fn tag(label: &str, color: Color) -> El {
    row()
        .h(18.0)
        .px(6.0)
        .center_y()
        .radius(4.0)
        .fill(color.alpha(0.14))
        .child(text(label.to_owned()).font(theme::ui(10.5, 600.0)).color(color))
}

fn name_cell(e: &Entry, l: Lang, sk: &Skin) -> El {
    let mut r = row().w_full().gap(8.0).center_y().min_w(0.0).child(
        text(e.name.clone()).font(theme::ui(13.0, 500.0)).color(if e.enabled { sk.text } else { sk.muted }).truncate().min_w(0.0).shrink(),
    );
    if e.source.hidden_from_task_manager() && !e.microsoft {
        r = r.child(tag(l.t("GİZLİ", "HIDDEN"), sk.hidden_tag).help(l.t("Görev Yöneticisi bu öğeyi göstermez.", "Task Manager doesn't show this item.")));
    }
    if e.missing {
        r = r.child(tag(l.t("DOSYA YOK", "MISSING"), sk.bad).help(l.t("Kaydın gösterdiği program artık yok.", "The program this entry points to is gone.")));
    }
    r
}

fn context_menu(s: &mut App, id: &str, at: rune::PointerPress, tx: &mut Tx) {
    let l = s.lang();
    let Some(e) = s.entry(id).cloned() else { return };
    s.selected = Some(id.to_owned());
    let menu = PopupMenu::new()
        .item(PopupItem::new("enable", l.t("Etkinleştir", "Enable")).enabled(e.can_toggle() && !e.enabled))
        .item(PopupItem::new("disable", l.t("Devre dışı bırak", "Disable")).enabled(e.can_toggle() && e.enabled))
        .separator()
        .item(PopupItem::new("end", l.t("Görevi sonlandır", "End task")).enabled(e.running))
        .item(PopupItem::new("file", l.t("Dosya konumunu aç", "Open file location")).enabled(!e.path.is_empty() && !e.missing))
        .item(PopupItem::new("source", l.t("Kaydın bulunduğu yeri aç", "Open where it's registered")))
        .item(PopupItem::new("copy", l.t("Komutu kopyala", "Copy command")));
    let id = id.to_owned();
    tx.popup_menu(menu, at, move |s: &mut App, picked, tx| match picked {
        Some("enable") => s.apply_toggle(&id, true, tx),
        Some("disable") => s.request_toggle(&id, tx),
        Some("end") => s.confirm = Some(Confirm::EndEntry { id: id.clone() }),
        Some("file") => {
            if let Some(e) = s.entry(&id) {
                shell::reveal(&e.path);
            }
        }
        Some("source") => {
            if let Some(e) = s.entry(&id).cloned() {
                open_source(&e);
            }
        }
        Some("copy") => {
            if let Some(e) = s.entry(&id) {
                tx.copy(e.command.clone());
            }
        }
        _ => {}
    });
}

pub fn open_source(e: &Entry) {
    use crate::model::Toggle;
    match (&e.source, &e.toggle) {
        (_, Toggle::Approved { .. } | Toggle::Move { .. }) if e.source != Source::StartupFolder => {
            if let Some(key) = parse_reg(&e.location) {
                shell::open_regedit_at(&key);
            }
        }
        (Source::StartupFolder, _) => {
            shell::reveal(&e.location);
        }
        (Source::ScheduledTask, _) => {
            shell::shell_open("taskschd.msc", None);
        }
        (Source::Service, _) => {
            shell::shell_open("services.msc", None);
        }
        (Source::StoreApp, _) => {
            shell::shell_open("ms-settings:startupapps", None);
        }
        _ => {
            if let Some(key) = parse_reg(&e.location) {
                shell::open_regedit_at(&key);
            }
        }
    }
}

fn parse_reg(loc: &str) -> Option<crate::model::RegPath> {
    use crate::model::{Hive, RegPath};
    let (hive, rest) = loc.split_once('\\')?;
    let hive = match hive {
        "HKCU" => Hive::CurrentUser,
        "HKLM" => Hive::LocalMachine,
        _ => return None,
    };
    Some(RegPath::new(hive, rest))
}

fn table(s: &App, sk: &Skin, k: &Kit) -> El {
    let l = s.lang();
    if s.rows.is_empty() {
        return col()
            .key("empty")
            .w_full()
            .grow(1.0)
            .center()
            .gap(6.0)
            .child(text(l.t("Burada gösterilecek öğe yok", "Nothing to show here")).font(theme::ui(14.0, 600.0)).color(sk.text))
            .child(text(l.t("Aramayı veya filtreyi değiştirmeyi deneyin.", "Try another search or filter.")).font(theme::ui(12.5, 400.0)).color(sk.muted));
    }
    let (sk1, k1) = (sk.clone(), k.clone());
    Table::new(
        |s: &App| &s.table,
        |s: &mut App| &mut s.table,
        |s: &App| s.rows.len(),
        |s: &App, i| Cow::Borrowed(s.snap.entries[s.rows[i]].id.as_str()),
    )
    .name(l.t("Başlangıç öğeleri", "Startup items"))
    .column(TableColumn::new("name", l.t("Ad", "Name")).flex(2.2).min(180.0).sortable())
    .column(TableColumn::new("publisher", l.t("Yayıncı", "Publisher")).flex(1.3).min(110.0).sortable())
    .column(TableColumn::new("status", l.t("Durum", "Status")).width(150.0).min(130.0).sortable())
    .column(TableColumn::new("source", l.t("Kaynak", "Source")).width(170.0).min(110.0).sortable())
    .column(TableColumn::new("scope", l.t("Kimin için", "Runs for")).width(130.0).min(90.0).sortable())
    .column(TableColumn::new("running", l.t("Çalışıyor", "Running")).width(96.0).min(80.0).align(Align::Start).sortable())
    .cell(move |s: &App, i, col| {
        let l = s.lang();
        let e = &s.snap.entries[s.rows[i]];
        match col {
            "name" => Cell::el(name_cell(e, l, &sk1)),
            "publisher" => Cell::text(if e.publisher.is_empty() { "—".to_owned() } else { e.publisher.clone() }).muted(),
            "status" => Cell::el(status_cell(e, l, &sk1, &k1)),
            "source" => Cell::text(t::source(l, e.source)).muted(),
            "scope" => Cell::text(t::scope(l, e.scope)).muted(),
            _ => {
                if e.running {
                    Cell::el(
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(el().size(7.0, 7.0).radius(3.5).fill(sk1.good))
                            .child(text(l.t("Evet", "Yes")).font(theme::ui(12.5, 400.0)).color(sk1.text)),
                    )
                } else {
                    Cell::text("")
                }
            }
        }
    })
    .row(|s: &App, i, row_el: El| {
        let id = s.snap.entries[s.rows[i]].id.clone();
        row_el.on_secondary_press(move |s: &mut App, at, tx| context_menu(s, &id, at, tx))
    })
    .on_sort(|s: &mut App, col, dir, _| s.sort_rows(col, dir))
    .on_select(|s: &mut App, id, _| s.selected = Some(id.to_owned()))
    .on_open(|s: &mut App, id, _| {
        s.selected = Some(id.to_owned());
        s.details_open = true;
    })
    .zebra(false)
    .scroll_bar(true)
    .build(s, k)
    .grow(1.0)
    .min_h(0.0)
}
