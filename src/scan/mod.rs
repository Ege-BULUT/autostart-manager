//! A full scan of everything that starts with Windows, plus running processes.

pub mod processes;
pub mod registry;
pub mod services;
pub mod tasks;

use std::sync::OnceLock;

use crate::model::{Entry, Scope, Snapshot, Source, Toggle, Trigger};
use crate::win::{self, fileinfo};

pub fn current_user() -> String {
    static U: OnceLock<String> = OnceLock::new();
    U.get_or_init(|| {
        let d = std::env::var("USERDOMAIN").unwrap_or_default();
        let u = std::env::var("USERNAME").unwrap_or_default();
        if d.is_empty() { u } else { format!("{d}\\{u}") }
    })
    .clone()
}

/// An entry with its program resolved and the program's own facts filled in.
#[allow(clippy::too_many_arguments)]
pub(crate) fn entry(
    id: String,
    name: String,
    source: Source,
    scope: Scope,
    account: String,
    triggers: Vec<Trigger>,
    command: String,
    location: String,
    enabled: bool,
    toggle: Toggle,
) -> Entry {
    let path = fileinfo::resolve_command(&command);
    let mut e = Entry {
        id,
        name,
        source,
        scope,
        account,
        triggers,
        command,
        path,
        publisher: String::new(),
        description: String::new(),
        location,
        enabled,
        running: false,
        microsoft: false,
        missing: false,
        toggle,
        service_pid: 0,
    };
    fill_file_facts(&mut e);
    e
}

/// Publisher, description, Microsoft and missing, from the entry's program file.
pub(crate) fn fill_file_facts(e: &mut Entry) {
    let info = fileinfo::file_info(&e.path);
    e.publisher = info.company;
    e.description = info.description;
    e.microsoft = fileinfo::is_microsoft(&e.publisher);
    e.missing = !e.path.is_empty() && (e.path.contains('\\') || e.path.contains(':')) && !fileinfo::exists(&e.path);
}

/// Everything, in one pass. Runs on a worker thread (it joins COM itself).
pub fn scan_all() -> Snapshot {
    win::shell::com_init();
    fileinfo::clear_cache();
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    registry::scan(&mut entries);
    tasks::scan(&mut entries, &mut errors);
    services::scan(&mut entries, &mut errors);
    // The same id twice (a value present both live and moved aside): keep the live one.
    let mut seen = std::collections::HashSet::new();
    entries.retain(|e| seen.insert(e.id.clone()));

    let procs = processes::scan(&entries);
    let running = processes::running_paths(&procs);
    for e in entries.iter_mut() {
        if e.source != Source::Service && e.source != Source::ScheduledTask && !e.path.is_empty() {
            e.running = running.contains(&e.path.to_lowercase());
        }
    }
    Snapshot { entries, procs, elevated: win::is_elevated(), errors, demo: false }
}

/// Switches an entry's autostart. Returns the new state on success.
pub fn set_enabled(e: &Entry, on: bool) -> Result<bool, String> {
    use crate::win::reg;
    match &e.toggle {
        Toggle::Approved { key, value } => {
            let mut b = vec![0u8; 12];
            if on {
                b[0] = 2;
            } else {
                b[0] = 3;
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
                let ft = now.as_nanos() as u64 / 100 + 116_444_736_000_000_000;
                b[4..12].copy_from_slice(&ft.to_le_bytes());
            }
            reg::set_binary(key, value, b).map_err(|x| x.to_string())?;
        }
        Toggle::Move { key, value } => {
            let aside = key.child(registry::DISABLED_SUBKEY);
            let (from, to) = if on { (&aside, key) } else { (key, &aside) };
            reg::move_value(from, to, value).map_err(|x| x.to_string())?;
        }
        Toggle::Task { path } => tasks::set_enabled(path, on)?,
        Toggle::Service { name, delayed } => services::set_enabled(name, *delayed, on)?,
        Toggle::StoreApp { key } => reg::set_dword(key, "State", if on { 2 } else { 1 }).map_err(|x| x.to_string())?,
        Toggle::ReadOnly => return Err("read-only".into()),
    }
    Ok(on)
}
