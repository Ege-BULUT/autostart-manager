//! Processes: what runs now, for whom, who started it, and which startup entry brought it.

use std::borrow::Cow;

use rune::{Cx, El, PopupItem, PopupMenu, Tx, col, row, text};
use rune_kit::{Cell, Kit, Switch, Table, TableColumn};

use super::state::{App, Confirm};
use super::theme::{self, Skin};
use super::{command, header, icons, startup, text as t};
use crate::win::shell;

pub fn page(s: &App, _cx: &mut Cx<App>, sk: &Skin, k: &Kit, _layer: &mut Vec<El>) -> El {
    let l = s.lang();
    let sel = s.proc_selected.and_then(|p| s.proc(p));
    let can_end = sel.is_some_and(|p| p.pid > 4);
    let can_file = sel.is_some_and(|p| !p.path.is_empty());
    let commands = row()
        .key("proc-commands")
        .gap(2.0)
        .center_y()
        .child(command(sk, "pcmd-end", &icons::END_TASK, l.t("Görevi sonlandır", "End task"), can_end, s.details_open).on_press(|s: &mut App| {
            if let Some(p) = s.proc_selected.and_then(|p| s.proc(p)) {
                s.confirm = Some(Confirm::EndProcess { pid: p.pid, name: p.name.clone() });
            }
        }))
        .child(command(sk, "pcmd-file", &icons::FOLDER, l.t("Dosya konumunu aç", "Open file location"), can_file, s.details_open).on_press(|s: &mut App| {
            if let Some(p) = s.proc_selected.and_then(|p| s.proc(p)) {
                shell::reveal(&p.path);
            }
        }))
        .child(command(sk, "pcmd-refresh", &icons::REFRESH, l.t("Yenile", "Refresh"), !s.scanning, s.details_open).on_press(|s: &mut App| s.rescan()));
    let body = if !s.loaded {
        startup::loading(l, sk, k)
    } else {
        let ms = Switch::new(s.prefs.hide_microsoft)
            .label(l.t("Microsoft'u gizle", "Hide Microsoft"))
            .on_toggle(|s: &mut App| {
                s.prefs.hide_microsoft = !s.prefs.hide_microsoft;
                s.save_prefs();
            })
            .build(k);
        let count = match l {
            crate::settings::Lang::Tr => format!("{} süreç gösteriliyor ({} süreçten)", s.proc_rows.len(), s.snap.procs.len()),
            crate::settings::Lang::En => format!("Showing {} of {} processes", s.proc_rows.len(), s.snap.procs.len()),
        };
        col()
            .key("proc-body")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .child(
                row()
                    .key("proc-bar")
                    .w_full()
                    .px(24.0)
                    .pb(10.0)
                    .center_y()
                    .justify_between()
                    .child(text(count).font(theme::ui(12.5, 400.0)).color(sk.muted))
                    .child(ms),
            )
            .child(table(s, sk, k))
    };
    col().key("processes").w_full().h_full().child(header(l.t("Süreçler", "Processes"), sk, commands)).child(body)
}

fn context_menu(s: &mut App, pid: u32, at: rune::PointerPress, tx: &mut Tx) {
    let l = s.lang();
    let Some(p) = s.proc(pid).cloned() else { return };
    s.proc_selected = Some(pid);
    let menu = PopupMenu::new()
        .item(PopupItem::new("end", l.t("Görevi sonlandır", "End task")).enabled(pid > 4))
        .item(PopupItem::new("file", l.t("Dosya konumunu aç", "Open file location")).enabled(!p.path.is_empty()))
        .item(PopupItem::new("copy", l.t("Yolu kopyala", "Copy path")).enabled(!p.path.is_empty()));
    tx.popup_menu(menu, at, move |s: &mut App, picked, tx| match picked {
        Some("end") => s.confirm = Some(Confirm::EndProcess { pid, name: p.name.clone() }),
        Some("file") => {
            shell::reveal(&p.path);
        }
        Some("copy") => tx.copy(p.path.clone()),
        _ => {}
    });
}

fn table(s: &App, sk: &Skin, k: &Kit) -> El {
    let l = s.lang();
    let sk1 = sk.clone();
    Table::new(
        |s: &App| &s.proc_table,
        |s: &mut App| &mut s.proc_table,
        |s: &App| s.proc_rows.len(),
        |s: &App, i| Cow::Owned(s.snap.procs[s.proc_rows[i]].pid.to_string()),
    )
    .name(l.t("Süreçler", "Processes"))
    .column(TableColumn::new("name", l.t("Ad", "Name")).flex(1.8).min(160.0).sortable())
    .column(TableColumn::new("pid", "PID").width(72.0).min(60.0).sortable())
    .column(TableColumn::new("user", l.t("Kullanıcı", "User")).width(170.0).min(90.0).sortable())
    .column(TableColumn::new("parent", l.t("Başlatan", "Started by")).width(150.0).min(90.0).sortable())
    .column(TableColumn::new("started", l.t("Başlama", "Started")).width(100.0).min(80.0).sortable())
    .column(TableColumn::new("publisher", l.t("Yayıncı", "Publisher")).flex(1.0).min(100.0).sortable())
    .column(TableColumn::new("linked", l.t("Başlangıç kaydı", "Startup entry")).flex(1.3).min(120.0).sortable())
    .cell(move |s: &App, i, col| {
        let l = s.lang();
        let p = &s.snap.procs[s.proc_rows[i]];
        match col {
            "name" => Cell::el(
                col_name(&p.name, if p.description.is_empty() || p.description.eq_ignore_ascii_case(&p.name) { None } else { Some(p.description.as_str()) }, &sk1),
            ),
            "pid" => Cell::text(p.pid.to_string()).muted(),
            "user" => Cell::text(p.user.clone()).muted(),
            "parent" => Cell::text(p.parent.clone().unwrap_or_default()).muted(),
            "started" => Cell::text(t::time(p.started)).muted(),
            "publisher" => Cell::text(p.publisher.clone()).muted(),
            _ => {
                let mut v: Vec<String> = p.linked.clone();
                if !p.services.is_empty() {
                    v.push(format!("{}: {}", l.t("Servis", "Service"), p.services.join(", ")));
                }
                Cell::text(v.join(" · ")).color(sk1.hidden_tag)
            }
        }
    })
    .row(|s: &App, i, row_el: El| {
        let pid = s.snap.procs[s.proc_rows[i]].pid;
        row_el.on_secondary_press(move |s: &mut App, at, tx| context_menu(s, pid, at, tx))
    })
    .on_sort(|s: &mut App, col, dir, _| s.sort_procs(col, dir))
    .on_select(|s: &mut App, id, _| s.proc_selected = id.parse().ok())
    .on_open(|s: &mut App, id, _| {
        s.proc_selected = id.parse().ok();
        s.details_open = true;
    })
    .scroll_bar(true)
    .build(s, k)
    .grow(1.0)
    .min_h(0.0)
}

fn col_name(name: &str, desc: Option<&str>, sk: &Skin) -> El {
    let mut r = row().w_full().gap(8.0).center_y().min_w(0.0).child(text(name.to_owned()).font(theme::ui(13.0, 500.0)).color(sk.text).truncate().min_w(0.0).shrink());
    if let Some(d) = desc {
        r = r.child(text(d.to_owned()).font(theme::ui(12.0, 400.0)).color(sk.faint).truncate().min_w(0.0).shrink());
    }
    r
}
