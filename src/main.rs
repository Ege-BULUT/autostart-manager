//! AutoStart Manager by KabutoGames: everything that starts with Windows, in one place.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod demo;
mod model;
mod scan;
mod settings;
mod ui;
mod win;

use rune::{AppSpec, Titlebar, WindowOptions};
use ui::state::{self, App};

static FIGTREE: &[u8] = include_bytes!("../assets/fonts/Figtree[wght].ttf");
static SORA: &[u8] = include_bytes!("../assets/fonts/Sora[wght].ttf");
static FONTS: &[&[u8]] = &[FIGTREE, SORA];

fn loaded(s: &mut App) {
    s.snap = scan::scan_all();
    s.loaded = true;
    s.refilter();
}

fn demo(s: &mut App) {
    s.snap = demo::snapshot();
    s.loaded = true;
    s.prefs.hide_microsoft = true;
    s.refilter();
}

fn dump(path: &str) {
    use std::fmt::Write;
    let t = std::time::Instant::now();
    let s = scan::scan_all();
    let mut o = String::new();
    let _ = writeln!(o, "scan {:?} elevated={} entries={} procs={} errors={:?}", t.elapsed(), s.elevated, s.entries.len(), s.procs.len(), s.errors);
    for e in &s.entries {
        let _ = writeln!(o, "{:?}\t{}\t{}\tms={}\trun={}\tmiss={}\t{:?}\t{}\t{}\t{}\t{:?}", e.source, e.enabled as u8, e.name, e.microsoft as u8, e.running as u8, e.missing as u8, e.scope, e.account, e.publisher, e.path, e.triggers);
    }
    for p in s.procs.iter().filter(|p| !p.microsoft) {
        let _ = writeln!(o, "PROC {}\t{}\t{}\tparent={:?}\t{}\tlinked={:?}\tsvc={:?}", p.pid, p.name, p.user, p.parent, p.publisher, p.linked, p.services);
    }
    let _ = std::fs::write(path, o);
}

/// Debug only: makes a throwaway HKCU Run value, turns it off and on through the app's own
/// code path, checks what Task Manager would read, and removes it again.
#[cfg(debug_assertions)]
fn selftest() {
    use winreg::{RegKey, enums::*};
    const NAME: &str = "ASM_SelfTest";
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run").unwrap();
    run.set_value(NAME, &r"C:\Windows\System32\notepad.exe").unwrap();
    let approved = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    let read_flag = || -> Option<u8> { hkcu.open_subkey(approved).ok()?.get_raw_value(NAME).ok().map(|v| v.bytes[0]) };
    let find = || scan::scan_all().entries.into_iter().find(|e| e.name == NAME);
    let e = find();
    println!("found={} enabled={:?} path={:?}", e.is_some(), e.as_ref().map(|e| e.enabled), e.as_ref().map(|e| e.path.clone()));
    if let Some(e) = e {
        println!("disable -> {:?}, flag={:?}", scan::set_enabled(&e, false), read_flag());
        let e2 = find().unwrap();
        println!("rescan enabled={}", e2.enabled);
        println!("enable -> {:?}, flag={:?}", scan::set_enabled(&e2, true), read_flag());
        println!("rescan enabled={}", find().unwrap().enabled);
    }
    let _ = run.delete_value(NAME);
    if let Ok(k) = hkcu.open_subkey_with_flags(approved, KEY_SET_VALUE) {
        let _ = k.delete_value(NAME);
    }
    println!("cleaned: run={} approved={:?}", run.get_raw_value(NAME).is_ok(), read_flag());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--dump") {
        dump(args.get(i + 1).map(String::as_str).unwrap_or("dump.txt"));
        return;
    }
    #[cfg(debug_assertions)]
    if args.iter().any(|a| a == "--selftest") {
        selftest();
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--lang") {
        match args.get(i + 1).map(String::as_str) {
            Some("tr") => drop(settings::LANG_OVERRIDE.set(settings::LangPref::Tr)),
            Some("en") => drop(settings::LANG_OVERRIDE.set(settings::LangPref::En)),
            _ => {}
        }
    }
    if let Some(i) = args.iter().position(|a| a == "--page") {
        if args.get(i + 1).map(String::as_str) == Some("processes") {
            let _ = state::START_PAGE.set(state::Page::Processes);
        }
    }
    rune::set_app_icon_resource(1);
    let prefs = settings::Prefs::load();
    let spec = AppSpec {
        min_size: Some((860.0, 560.0)),
        fonts: FONTS,
        families: ("Figtree", "Cascadia Mono"),
        setup: Some(state::setup),
        poll: Some(state::poll),
        scenes: &[
            ("startup", |s| loaded(s)),
            ("processes", |s| {
                loaded(s);
                s.page = state::Page::Processes;
            }),
            ("details", |s| {
                loaded(s);
                s.selected = s.rows.first().map(|&i| s.snap.entries[i].id.clone());
            }),
            ("settings", |s| {
                loaded(s);
                s.settings_open = true;
            }),
            ("demo-startup", |s| demo(s)),
            ("demo-processes", |s| {
                demo(s);
                s.page = state::Page::Processes;
                s.refilter();
            }),
            ("demo-details", |s| {
                demo(s);
                s.selected = Some("demo:GameLauncherHelper".into());
                s.details_open = true;
            }),
            ("demo-hidden", |s| {
                demo(s);
                s.filter = state::Filter::Hidden;
                s.refilter();
            }),
            ("demo-settings", |s| {
                demo(s);
                s.settings_open = true;
            }),
            ("demo-user", |s| {
                demo(s);
                s.snap.elevated = false;
            }),
            ("collapsed", |s| {
                loaded(s);
                s.nav_open = false;
            }),
        ],
        ..AppSpec::new("AutoStart Manager", (1280.0, 800.0), state::init, ui::view)
    };
    rune::App::new(spec)
        .titlebar(Titlebar::new(ui::TITLEBAR))
        .color_scheme(ui::dialogs_scheme(prefs.theme))
        .window_options(WindowOptions { ..WindowOptions::default() })
        .run();
}
