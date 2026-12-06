//! The app's state, the background scan, and every action the views trigger.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use rune::{TextEdit, Tx, Waker};
use rune_kit::{SortDir, TableState};

use crate::model::{Entry, Proc, Snapshot, Source};
use crate::scan;
use crate::settings::{Lang, Prefs};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Startup,
    Processes,
}

/// Which startup entries the page lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    Apps,
    Tasks,
    Services,
    Hidden,
}

impl Filter {
    pub const ALL: [Filter; 5] = [Filter::All, Filter::Apps, Filter::Tasks, Filter::Services, Filter::Hidden];
    pub fn matches(self, e: &Entry) -> bool {
        match self {
            Filter::All => true,
            Filter::Apps => matches!(e.source, Source::RegistryRun | Source::StartupFolder | Source::StoreApp),
            Filter::Tasks => e.source == Source::ScheduledTask,
            Filter::Services => e.source == Source::Service,
            Filter::Hidden => e.source.hidden_from_task_manager(),
        }
    }
}

/// A question the user has to answer before an action runs.
#[derive(Clone, Debug)]
pub enum Confirm {
    /// Switch off a Microsoft entry or a service.
    Disable { id: String },
    /// End every process an entry started.
    EndEntry { id: String },
    /// End one process.
    EndProcess { pid: u32, name: String },
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub ok: bool,
    pub title: String,
    pub detail: String,
    pub until: f64,
    pub serial: u64,
}

pub struct App {
    pub prefs: Prefs,
    pub page: Page,
    pub nav_open: bool,
    pub snap: Snapshot,
    pub loaded: bool,
    pub scanning: bool,
    rx: Option<Receiver<Snapshot>>,
    waker: Option<Waker>,
    pub search: TextEdit,
    pub filter: Filter,
    pub rows: Vec<usize>,
    pub table: TableState,
    pub selected: Option<String>,
    pub proc_rows: Vec<usize>,
    pub proc_table: TableState,
    pub proc_selected: Option<u32>,
    pub confirm: Option<Confirm>,
    pub notice: Option<Notice>,
    serial: u64,
    pub now: f64,
    pub settings_open: bool,
    pub details_open: bool,
}

/// The page to open on, from `--page` (set when the app restarts itself as administrator).
pub static START_PAGE: std::sync::OnceLock<Page> = std::sync::OnceLock::new();

pub fn init() -> App {
    let prefs = Prefs::load();
    let mut table = TableState::new().key("startup-table");
    table.set_sort("status", SortDir::Descending);
    let mut proc_table = TableState::new().key("proc-table");
    proc_table.set_sort("name", SortDir::Ascending);
    App {
        prefs,
        page: START_PAGE.get().copied().unwrap_or(Page::Startup),
        nav_open: true,
        snap: Snapshot::default(),
        loaded: false,
        scanning: false,
        rx: None,
        waker: None,
        search: TextEdit::new(""),
        filter: Filter::All,
        rows: Vec::new(),
        table,
        selected: None,
        proc_rows: Vec::new(),
        proc_table,
        proc_selected: None,
        confirm: None,
        notice: None,
        serial: 0,
        now: 0.0,
        settings_open: false,
        details_open: true,
    }
}

pub fn setup(s: &mut App, waker: Waker) {
    s.waker = Some(waker);
    s.rescan();
}

pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    s.now = now;
    let mut changed = false;
    if let Some(rx) = &s.rx {
        if let Ok(snap) = rx.try_recv() {
            s.rx = None;
            s.scanning = false;
            let first = !s.loaded;
            s.snap = snap;
            s.loaded = true;
            s.refilter();
            if first {
                tx.instant();
            }
            changed = true;
        }
    }
    if let Some(n) = &s.notice {
        if now >= n.until {
            s.notice = None;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64((n.until - now).max(0.05)));
        }
    }
    changed
}

impl App {
    pub fn lang(&self) -> Lang {
        self.prefs.lang()
    }

    /// Turns an entry on or off; in demo mode only the list changes.
    fn write_enabled(&self, e: &crate::model::Entry, on: bool) -> Result<bool, String> {
        if self.snap.demo { Ok(on) } else { scan::set_enabled(e, on) }
    }

    fn kill(&self, pid: u32) -> Result<(), String> {
        if self.snap.demo { Ok(()) } else { scan::processes::kill(pid) }
    }

    pub fn rescan(&mut self) {
        if self.scanning || self.snap.demo {
            return;
        }
        let (tx, rx) = channel();
        let waker = self.waker.clone();
        self.scanning = true;
        self.rx = Some(rx);
        let _ = rune::task::spawn("autostart-scan", move || {
            let snap = scan::scan_all();
            let _ = tx.send(snap);
            if let Some(w) = waker {
                w();
            }
        });
    }

    pub fn query(&self) -> String {
        self.search.text.trim().to_lowercase()
    }

    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.snap.entries.iter().find(|e| e.id == id)
    }

    fn entry_mut(&mut self, id: &str) -> Option<&mut Entry> {
        self.snap.entries.iter_mut().find(|e| e.id == id)
    }

    pub fn proc(&self, pid: u32) -> Option<&Proc> {
        self.snap.procs.iter().find(|p| p.pid == pid)
    }

    /// Recomputes both lists from the snapshot, the filter, the search and the sort.
    pub fn refilter(&mut self) {
        let q = self.query();
        let hide_ms = self.prefs.hide_microsoft;
        let filter = self.filter;
        let hit = |fields: &[&str]| q.is_empty() || fields.iter().any(|f| f.to_lowercase().contains(&q));
        self.rows = (0..self.snap.entries.len())
            .filter(|&i| {
                let e = &self.snap.entries[i];
                filter.matches(e)
                    && !(hide_ms && e.microsoft)
                    && hit(&[&e.name, &e.publisher, &e.command, &e.location, &e.account, &e.description])
            })
            .collect();
        let (col, dir) = self.table.sort().map(|(c, d)| (c.to_owned(), d)).unwrap_or(("name".into(), SortDir::Ascending));
        self.sort_rows(&col, dir);

        self.proc_rows = (0..self.snap.procs.len())
            .filter(|&i| {
                let p = &self.snap.procs[i];
                let pid = p.pid.to_string();
                !(hide_ms && p.microsoft) && hit(&[&p.name, &p.publisher, &p.path, &p.user, &pid, &p.description])
            })
            .collect();
        let (col, dir) = self.proc_table.sort().map(|(c, d)| (c.to_owned(), d)).unwrap_or(("name".into(), SortDir::Ascending));
        self.sort_procs(&col, dir);
    }

    pub fn sort_rows(&mut self, col: &str, dir: SortDir) {
        let es = &self.snap.entries;
        let lang = self.prefs.lang();
        self.rows.sort_by(|&a, &b| {
            let (a, b) = (&es[a], &es[b]);
            let o = match col {
                "publisher" => rune_kit::natural_cmp(&a.publisher.to_lowercase(), &b.publisher.to_lowercase()),
                "status" => a.enabled.cmp(&b.enabled),
                "source" => super::text::source(lang, a.source).cmp(super::text::source(lang, b.source)),
                "scope" => a.scope.cmp(&b.scope),
                "running" => a.running.cmp(&b.running),
                _ => std::cmp::Ordering::Equal,
            };
            // The sort column follows the chosen direction; ties stay in A→Z name order.
            let by_name = rune_kit::natural_cmp(&a.name.to_lowercase(), &b.name.to_lowercase());
            if col == "name" { dir.apply(by_name) } else { dir.apply(o).then(by_name) }
        });
    }

    pub fn sort_procs(&mut self, col: &str, dir: SortDir) {
        let ps = &self.snap.procs;
        self.proc_rows.sort_by(|&a, &b| {
            let (a, b) = (&ps[a], &ps[b]);
            let o = match col {
                "pid" => a.pid.cmp(&b.pid),
                "user" => a.user.to_lowercase().cmp(&b.user.to_lowercase()),
                "parent" => a.parent.cmp(&b.parent),
                "publisher" => a.publisher.to_lowercase().cmp(&b.publisher.to_lowercase()),
                "started" => a.started.cmp(&b.started),
                "linked" => (!a.linked.is_empty() || !a.services.is_empty()).cmp(&(!b.linked.is_empty() || !b.services.is_empty())),
                _ => std::cmp::Ordering::Equal,
            };
            // The sort column follows the chosen direction; ties stay in A→Z name order.
            let by_name = rune_kit::natural_cmp(&a.name.to_lowercase(), &b.name.to_lowercase());
            if col == "name" { dir.apply(by_name) } else { dir.apply(o).then(by_name) }
        });
    }

    pub fn notify(&mut self, ok: bool, title: impl Into<String>, detail: impl Into<String>, tx: &mut Tx) {
        self.serial += 1;
        self.notice = Some(Notice { ok, title: title.into(), detail: detail.into(), until: self.now + 4.5, serial: self.serial });
        tx.wake_after(Duration::from_secs_f64(4.5));
    }

    /// A switch was flipped: ask first for Microsoft entries and services being turned off.
    pub fn request_toggle(&mut self, id: &str, tx: &mut Tx) {
        let Some(e) = self.entry(id) else { return };
        if !e.can_toggle() {
            let l = self.lang();
            self.notify(false, l.t("Bu öğe değiştirilemez", "This item can't be changed"), l.t("Windows bu kaydı ilke veya sistem ayarıyla yönetiyor.", "Windows manages this entry through a policy or system setting."), tx);
            return;
        }
        let turning_off = e.enabled;
        if turning_off && (e.microsoft || e.source == Source::Service) {
            self.confirm = Some(Confirm::Disable { id: id.to_owned() });
            return;
        }
        self.apply_toggle(id, !turning_off, tx);
    }

    pub fn apply_toggle(&mut self, id: &str, on: bool, tx: &mut Tx) {
        let l = self.lang();
        let Some(e) = self.entry(id).cloned() else { return };
        match self.write_enabled(&e, on) {
            Ok(_) => {
                if let Some(m) = self.entry_mut(id) {
                    m.enabled = on;
                }
                let title = if on { l.t("Otomatik başlatma açıldı", "Startup enabled") } else { l.t("Otomatik başlatma kapatıldı", "Startup disabled") };
                self.notify(true, title, e.name.clone(), tx);
            }
            Err(err) => {
                let hint = if self.snap.elevated { "" } else { l.t(" Uygulamayı yönetici olarak çalıştırın.", " Run the app as administrator.") };
                self.notify(false, l.t("Değiştirilemedi", "Couldn't change it"), format!("{}: {err}.{hint}", e.name), tx);
            }
        }
    }

    pub fn set_many(&mut self, on: bool, tx: &mut Tx) {
        let ids: Vec<String> = self.table.selected().map(str::to_owned).collect();
        let ids = if ids.is_empty() { self.selected.iter().cloned().collect() } else { ids };
        if ids.len() == 1 {
            let id = ids[0].clone();
            if self.entry(&id).is_some_and(|e| e.enabled != on) {
                if on { self.apply_toggle(&id, true, tx) } else { self.request_toggle(&id, tx) }
            }
            return;
        }
        let l = self.lang();
        let (mut done, mut failed) = (0, 0);
        for id in ids {
            let Some(e) = self.entry(&id).cloned() else { continue };
            if e.enabled == on || !e.can_toggle() || (!on && (e.microsoft || e.source == Source::Service)) {
                continue;
            }
            match self.write_enabled(&e, on) {
                Ok(_) => {
                    if let Some(m) = self.entry_mut(&id) {
                        m.enabled = on;
                    }
                    done += 1;
                }
                Err(_) => failed += 1,
            }
        }
        let title = if on { l.t("Açıldı", "Enabled") } else { l.t("Kapatıldı", "Disabled") };
        let detail = match (l, failed) {
            (Lang::Tr, 0) => format!("{done} öğe"),
            (Lang::Tr, f) => format!("{done} öğe, {f} öğe değiştirilemedi"),
            (Lang::En, 0) => format!("{done} items"),
            (Lang::En, f) => format!("{done} items, {f} couldn't be changed"),
        };
        self.notify(failed == 0, title, detail, tx);
    }

    pub fn end_entry(&mut self, id: &str, tx: &mut Tx) {
        let l = self.lang();
        let Some(e) = self.entry(id).cloned() else { return };
        let result = if let crate::model::Toggle::Service { name, .. } = &e.toggle {
            if self.snap.demo { Ok(()) } else { scan::services::stop(name) }
        } else {
            let target = e.path.to_lowercase();
            let pids: Vec<u32> = self.snap.procs.iter().filter(|p| !target.is_empty() && p.path.to_lowercase() == target).map(|p| p.pid).collect();
            if pids.is_empty() {
                Err(l.t("çalışan bir süreci yok", "it has no running process").to_owned())
            } else {
                pids.iter().map(|&p| self.kill(p)).find(|r| r.is_err()).unwrap_or(Ok(()))
            }
        };
        match result {
            Ok(()) => {
                if let Some(m) = self.entry_mut(id) {
                    m.running = false;
                }
                self.notify(true, l.t("Sonlandırıldı", "Ended"), e.name.clone(), tx);
            }
            Err(err) => self.notify(false, l.t("Sonlandırılamadı", "Couldn't end it"), format!("{}: {err}", e.name), tx),
        }
    }

    pub fn end_process(&mut self, pid: u32, tx: &mut Tx) {
        let l = self.lang();
        let name = self.proc(pid).map(|p| p.name.clone()).unwrap_or_default();
        match self.kill(pid) {
            Ok(()) => {
                self.snap.procs.retain(|p| p.pid != pid);
                self.proc_selected = None;
                self.refilter();
                self.notify(true, l.t("Süreç sonlandırıldı", "Process ended"), format!("{name} ({pid})"), tx);
            }
            Err(err) => self.notify(false, l.t("Sonlandırılamadı", "Couldn't end it"), format!("{name}: {err}"), tx),
        }
    }

    pub fn answer(&mut self, yes: bool, tx: &mut Tx) {
        let Some(c) = self.confirm.take() else { return };
        if !yes {
            return;
        }
        match c {
            Confirm::Disable { id } => self.apply_toggle(&id, false, tx),
            Confirm::EndEntry { id } => self.end_entry(&id, tx),
            Confirm::EndProcess { pid, .. } => self.end_process(pid, tx),
        }
    }

    /// Opens an elevated copy on the same page and closes this one; stays if UAC is declined.
    pub fn restart_as_admin(&mut self, tx: &mut Tx) {
        let page = match self.page {
            Page::Startup => "startup",
            Page::Processes => "processes",
        };
        if crate::win::shell::relaunch_elevated(&format!("--page {page}")) {
            std::process::exit(0);
        }
        let l = self.lang();
        self.notify(
            false,
            l.t("Yönetici olarak başlatılamadı", "Couldn't restart as administrator"),
            l.t("İzin verilmedi. Uygulama şu anki yetkilerle çalışmaya devam ediyor.", "Permission wasn't given. The app keeps running with its current rights."),
            tx,
        );
    }

    pub fn save_prefs(&mut self) {
        self.prefs.save();
        self.refilter();
    }

    pub fn counts(&self) -> Counts {
        let es = &self.snap.entries;
        Counts {
            enabled: es.iter().filter(|e| e.enabled).count(),
            third_party: es.iter().filter(|e| e.enabled && !e.microsoft).count(),
            hidden: es.iter().filter(|e| e.enabled && !e.microsoft && e.source.hidden_from_task_manager()).count(),
            running: es.iter().filter(|e| e.enabled && e.running && !e.microsoft).count(),
        }
    }
}

pub struct Counts {
    pub enabled: usize,
    pub third_party: usize,
    pub hidden: usize,
    pub running: usize,
}
