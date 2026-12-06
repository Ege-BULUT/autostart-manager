//! The right-hand pane: everything known about the selected entry or process.

use rune::{Color, El, col, el, row, text};
use rune_kit::Kit;

use super::state::{App, Confirm, Page};
use super::theme::{self, Skin};
use super::{icons, startup, text as t};
use crate::settings::Lang;
use crate::win::shell;

fn field(label: &str, value: String, sk: &Skin, mono: bool) -> El {
    let v = if value.is_empty() { "—".to_owned() } else { value };
    col()
        .gap(3.0)
        .w_full()
        .child(text(label.to_owned()).font(theme::ui(11.5, 600.0)).color(sk.faint))
        .child(
            text(v)
                .font(if mono { theme::ui(12.5, 400.0) } else { theme::ui(13.0, 400.0) })
                .color(sk.text)
                .wrap_anywhere()
                .selectable(true),
        )
}

fn action(sk: &Skin, key: &'static str, icon: &'static rune::Icon, label: &str, enabled: bool) -> El {
    let ink = if enabled { sk.text } else { sk.faint };
    let b = row()
        .key(key)
        .w_full()
        .h(34.0)
        .px(10.0)
        .gap(10.0)
        .center_y()
        .radius(4.0)
        .fill(if sk.dark { Color::WHITE.alpha(0.05) } else { Color::WHITE })
        .border(1.0, sk.divider)
        .role("button")
        .label(label.to_owned())
        .child(rune::icon(icon, 16.0).color(ink))
        .child(text(label.to_owned()).font(theme::ui(13.0, 400.0)).color(ink));
    if enabled { b.hover_fill(sk.nav_hover).focusable(true) } else { b.disabled(true) }
}

fn badge(label: &str, c: Color) -> El {
    row().h(22.0).px(8.0).center_y().radius(11.0).fill(c.alpha(0.15)).child(text(label.to_owned()).font(theme::ui(11.5, 600.0)).color(c))
}

fn shell_pane(title: El, body: El, sk: &Skin, l: Lang) -> El {
    let close = row()
        .key("details-close")
        .size(28.0, 28.0)
        .center()
        .radius(4.0)
        .hover_fill(sk.nav_hover)
        .role("button")
        .label(l.t("Ayrıntıları kapat", "Close details"))
        .focusable(true)
        .on_press(|s: &mut App| s.details_open = false)
        .child(rune::icon(&icons::CLOSE_PANE, 14.0).color(sk.muted));
    col()
        .key("details")
        .w(340.0)
        .h_full()
        .border_sides([0.0, 0.0, 0.0, 1.0], sk.divider)
        .child(row().w_full().h(56.0).pl(18.0).pr(10.0).center_y().justify_between().child(title).child(close))
        .child(col().key("details-scroll").w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec::default()).child(body))
}

pub fn pane(s: &App, sk: &Skin, _k: &Kit) -> Option<El> {
    let l = s.lang();
    match s.page {
        Page::Startup => {
            let e = s.selected.as_deref().and_then(|id| s.entry(id))?;
            let mut badges = row().gap(6.0).flex_wrap();
            badges = badges.child(badge(if e.enabled { l.t("Etkin", "Enabled") } else { l.t("Devre dışı", "Disabled") }, if e.enabled { sk.good } else { sk.faint }));
            if e.running {
                badges = badges.child(badge(l.t("Çalışıyor", "Running"), sk.good));
            }
            if e.source.hidden_from_task_manager() {
                badges = badges.child(badge(l.t("Görev Yöneticisi'nde görünmez", "Not in Task Manager"), sk.hidden_tag));
            }
            if e.microsoft {
                badges = badges.child(badge("Microsoft", sk.muted));
            }
            if e.missing {
                badges = badges.child(badge(l.t("Dosya bulunamadı", "File not found"), sk.bad));
            }
            let id = e.id.clone();
            let id2 = e.id.clone();
            let body = col()
                .w_full()
                .px(18.0)
                .pb(18.0)
                .gap(16.0)
                .child(badges)
                .child(if e.description.is_empty() { el() } else { text(e.description.clone()).font(theme::ui(13.0, 400.0)).color(sk.muted).wrap() })
                .child(field(l.t("Yayıncı", "Publisher"), e.publisher.clone(), sk, false))
                .child(field(l.t("Kaynak", "Source"), t::source(l, e.source).to_owned(), sk, false))
                .child(field(l.t("Ne zaman başlar", "Starts"), t::triggers(l, &e.triggers), sk, false))
                .child(field(l.t("Kimin için", "Runs for"), t::scope(l, e.scope).to_owned(), sk, false))
                .child(field(l.t("Çalıştığı hesap", "Account"), t::account(l, &e.account), sk, false))
                .child(field(l.t("Komut", "Command"), e.command.clone(), sk, true))
                .child(field(l.t("Program dosyası", "Program file"), e.path.clone(), sk, true))
                .child(field(l.t("Kaydın yeri", "Registered at"), e.location.clone(), sk, true))
                .child(
                    col()
                        .w_full()
                        .gap(6.0)
                        .child(
                            action(sk, "d-toggle", if e.enabled { &icons::DISABLE } else { &icons::ENABLE }, if e.enabled { l.t("Devre dışı bırak", "Disable") } else { l.t("Etkinleştir", "Enable") }, e.can_toggle())
                                .on_press_tx(move |s: &mut App, tx| s.request_toggle(&id, tx)),
                        )
                        .child(action(sk, "d-end", &icons::END_TASK, l.t("Görevi sonlandır", "End task"), e.running).on_press(move |s: &mut App| {
                            s.confirm = Some(Confirm::EndEntry { id: id2.clone() });
                        }))
                        .child(action(sk, "d-file", &icons::FOLDER, l.t("Dosya konumunu aç", "Open file location"), !e.path.is_empty() && !e.missing).on_press({
                            let p = e.path.clone();
                            move |_: &mut App| {
                                shell::reveal(&p);
                            }
                        }))
                        .child(action(sk, "d-source", &icons::SOURCE, l.t("Kaydın bulunduğu yeri aç", "Open where it's registered"), true).on_press({
                            let e = e.clone();
                            move |_: &mut App| startup::open_source(&e)
                        }))
                        .child(action(sk, "d-copy", &icons::COPY, l.t("Komutu kopyala", "Copy command"), !e.command.is_empty()).on_press_tx({
                            let c = e.command.clone();
                            move |_: &mut App, tx| tx.copy(c.clone())
                        })),
                );
            let title = text(e.name.clone()).font(theme::display(15.0, 600.0)).color(sk.text).truncate();
            Some(shell_pane(title, body, sk, l))
        }
        Page::Processes => {
            let p = s.proc_selected.and_then(|pid| s.proc(pid))?;
            let pid = p.pid;
            let name = p.name.clone();
            let mut linked = p.linked.clone();
            if !p.services.is_empty() {
                linked.push(format!("{}: {}", l.t("Servis", "Service"), p.services.join(", ")));
            }
            let body = col()
                .w_full()
                .px(18.0)
                .pb(18.0)
                .gap(16.0)
                .child(if p.description.is_empty() { el() } else { text(p.description.clone()).font(theme::ui(13.0, 400.0)).color(sk.muted).wrap() })
                .child(field("PID", p.pid.to_string(), sk, true))
                .child(field(l.t("Kullanıcı", "User"), p.user.clone(), sk, false))
                .child(field(l.t("Başlatan süreç", "Started by"), p.parent.clone().map(|n| format!("{n} ({})", p.parent_pid)).unwrap_or_else(|| l.t("Artık çalışmıyor", "No longer running").into()), sk, false))
                .child(field(l.t("Başlama zamanı", "Started at"), t::time(p.started), sk, false))
                .child(field(l.t("Yayıncı", "Publisher"), p.publisher.clone(), sk, false))
                .child(field(l.t("Bağlı başlangıç kaydı", "Startup entry"), linked.join("\n"), sk, false))
                .child(field(l.t("Dosya yolu", "File path"), p.path.clone(), sk, true))
                .child(
                    col()
                        .w_full()
                        .gap(6.0)
                        .child(action(sk, "dp-end", &icons::END_TASK, l.t("Görevi sonlandır", "End task"), pid > 4).on_press(move |s: &mut App| {
                            s.confirm = Some(Confirm::EndProcess { pid, name: name.clone() });
                        }))
                        .child(action(sk, "dp-file", &icons::FOLDER, l.t("Dosya konumunu aç", "Open file location"), !p.path.is_empty()).on_press({
                            let path = p.path.clone();
                            move |_: &mut App| {
                                shell::reveal(&path);
                            }
                        })),
                );
            let title = text(p.name.clone()).font(theme::display(15.0, 600.0)).color(sk.text).truncate();
            Some(shell_pane(title, body, sk, l))
        }
    }
}
