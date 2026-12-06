//! Run keys, the hidden registry autostart locations, Winlogon, Startup folders and Store apps.

use crate::model::{Entry, Hive, RegPath, Scope, Source, Toggle, Trigger};
use crate::win::{reg, shell};

pub const APPROVED: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved";
pub const DISABLED_SUBKEY: &str = "AutorunsDisabled";

fn scope_of(h: Hive) -> (Scope, String) {
    match h {
        Hive::CurrentUser => (Scope::CurrentUser, super::current_user()),
        Hive::LocalMachine => (Scope::AllUsers, String::new()),
    }
}

/// StartupApproved: the first byte's low bit set means switched off.
fn approved(key: &RegPath, name: &str) -> bool {
    match reg::get_binary(key, name) {
        Some(b) if !b.is_empty() => b[0] & 1 == 0,
        _ => true,
    }
}

pub fn scan(out: &mut Vec<Entry>) {
    run_keys(out);
    hidden_keys(out);
    winlogon(out);
    startup_folders(out);
    store_apps(out);
}

fn run_keys(out: &mut Vec<Entry>) {
    let defs = [
        (Hive::CurrentUser, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", "Run"),
        (Hive::CurrentUser, "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run", "Run32"),
        (Hive::LocalMachine, "Software\\Microsoft\\Windows\\CurrentVersion\\Run", "Run"),
        (Hive::LocalMachine, "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run", "Run32"),
    ];
    for (hive, path, approved_name) in defs {
        let key = RegPath::new(hive, path);
        let approved_key = RegPath::new(hive, format!("{APPROVED}\\{approved_name}"));
        let (scope, account) = scope_of(hive);
        for (name, cmd) in reg::string_values(&key) {
            out.push(super::entry(
                format!("run|{}|{}", key.display(), name),
                name.clone(),
                Source::RegistryRun,
                scope,
                account.clone(),
                vec![Trigger::Logon],
                cmd,
                key.display(),
                approved(&approved_key, &name),
                Toggle::Approved { key: approved_key.clone(), value: name },
            ));
        }
        // Values another tool moved aside (Autoruns' layout): shown off, switchable back on.
        let aside = key.child(DISABLED_SUBKEY);
        for (name, cmd) in reg::string_values(&aside) {
            out.push(super::entry(
                format!("run|{}|{}", key.display(), name),
                name.clone(),
                Source::RegistryRun,
                scope,
                account.clone(),
                vec![Trigger::Logon],
                cmd,
                key.display(),
                false,
                Toggle::Move { key: key.clone(), value: name },
            ));
        }
    }
}

fn hidden_keys(out: &mut Vec<Entry>) {
    let defs: [(Hive, &str, Trigger); 8] = [
        (Hive::CurrentUser, "Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\\Run", Trigger::Logon),
        (Hive::LocalMachine, "Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\\Run", Trigger::Logon),
        (Hive::LocalMachine, "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer\\Run", Trigger::Logon),
        (Hive::CurrentUser, "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce", Trigger::NextLogonOnce),
        (Hive::LocalMachine, "Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce", Trigger::NextLogonOnce),
        (Hive::LocalMachine, "Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\RunOnce", Trigger::NextLogonOnce),
        (Hive::CurrentUser, "Software\\Microsoft\\Windows\\CurrentVersion\\RunServices", Trigger::Logon),
        (Hive::LocalMachine, "Software\\Microsoft\\Windows\\CurrentVersion\\RunServices", Trigger::Logon),
    ];
    for (hive, path, trigger) in defs {
        let key = RegPath::new(hive, path);
        let (scope, account) = scope_of(hive);
        for (aside, list) in [(false, reg::string_values(&key)), (true, reg::string_values(&key.child(DISABLED_SUBKEY)))] {
            for (name, cmd) in list {
                out.push(super::entry(
                    format!("hidden|{}|{}", key.display(), name),
                    name.clone(),
                    Source::HiddenRegistry,
                    scope,
                    account.clone(),
                    vec![trigger.clone()],
                    cmd,
                    key.display(),
                    !aside,
                    Toggle::Move { key: key.clone(), value: name },
                ));
            }
        }
    }
    // HKCU\...\Windows NT\CurrentVersion\Windows: the old Load and Run values.
    let key = RegPath::new(Hive::CurrentUser, "Software\\Microsoft\\Windows NT\\CurrentVersion\\Windows");
    for (aside, list) in [(false, reg::string_values(&key)), (true, reg::string_values(&key.child(DISABLED_SUBKEY)))] {
        for (name, cmd) in list {
            if !(name.eq_ignore_ascii_case("load") || name.eq_ignore_ascii_case("run")) || cmd.trim().is_empty() {
                continue;
            }
            out.push(super::entry(
                format!("hidden|{}|{}", key.display(), name),
                format!("Windows\\{name}"),
                Source::HiddenRegistry,
                Scope::CurrentUser,
                super::current_user(),
                vec![Trigger::Logon],
                cmd,
                key.display(),
                !aside,
                Toggle::Move { key: key.clone(), value: name },
            ));
        }
    }
}

fn winlogon(out: &mut Vec<Entry>) {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()).to_lowercase();
    for hive in [Hive::LocalMachine, Hive::CurrentUser] {
        let key = RegPath::new(hive, "Software\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon");
        for (name, value) in reg::string_values(&key) {
            let v = value.trim().to_lowercase();
            let default = match name.to_lowercase().as_str() {
                "shell" => v == "explorer.exe",
                "userinit" => v.trim_end_matches(',') == format!("{root}\\system32\\userinit.exe"),
                _ => continue,
            };
            if default || v.is_empty() {
                continue;
            }
            let (scope, account) = scope_of(hive);
            out.push(super::entry(
                format!("winlogon|{}|{}", key.display(), name),
                format!("Winlogon\\{name}"),
                Source::Winlogon,
                scope,
                account,
                vec![Trigger::Logon],
                value,
                key.display(),
                true,
                Toggle::ReadOnly,
            ));
        }
    }
}

fn startup_folders(out: &mut Vec<Entry>) {
    let defs = [(Hive::CurrentUser, shell::user_startup_dir()), (Hive::LocalMachine, shell::common_startup_dir())];
    for (hive, dir) in defs {
        let Some(dir) = dir else { continue };
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        let approved_key = RegPath::new(hive, format!("{APPROVED}\\StartupFolder"));
        let (scope, account) = scope_of(hive);
        for f in read.filter_map(Result::ok) {
            let file_name = f.file_name().to_string_lossy().into_owned();
            if file_name.eq_ignore_ascii_case("desktop.ini") || !f.path().is_file() {
                continue;
            }
            let full = f.path().to_string_lossy().into_owned();
            let stem = f.path().file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| file_name.clone());
            let (cmd, path) = if file_name.to_lowercase().ends_with(".lnk") {
                match shell::resolve_shortcut(&full) {
                    Some((target, args)) if !target.is_empty() => {
                        let cmd = if args.is_empty() { format!("\"{target}\"") } else { format!("\"{target}\" {args}") };
                        (cmd, target)
                    }
                    _ => (full.clone(), full.clone()),
                }
            } else {
                (format!("\"{full}\""), full.clone())
            };
            let mut e = super::entry(
                format!("folder|{}", full.to_lowercase()),
                stem,
                Source::StartupFolder,
                scope,
                account.clone(),
                vec![Trigger::Logon],
                cmd,
                full.clone(),
                approved(&approved_key, &file_name),
                Toggle::Approved { key: approved_key.clone(), value: file_name },
            );
            e.path = path;
            out.push(e);
        }
    }
}

/// Store (MSIX) apps' startup tasks: State 0/1 off, 2 on, 3 off by policy, 4 on by policy.
fn store_apps(out: &mut Vec<Entry>) {
    let base = RegPath::new(
        Hive::CurrentUser,
        "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\SystemAppData",
    );
    for pkg in reg::subkeys(&base) {
        let pkg_key = base.child(&pkg);
        for task in reg::subkeys(&pkg_key) {
            let key = pkg_key.child(&task);
            let Some(state) = reg::get_dword(&key, "State") else { continue };
            // "Publisher.App_hash" -> "Publisher.App"
            let family = pkg.rsplit_once('_').map_or(pkg.as_str(), |(a, _)| a);
            let pretty = family.split_once('.').map_or(family, |(_, b)| b);
            let mut e = super::entry(
                format!("store|{}|{}", pkg, task),
                format!("{pretty} ({task})"),
                Source::StoreApp,
                Scope::CurrentUser,
                super::current_user(),
                vec![Trigger::Logon],
                pkg.clone(),
                key.display(),
                matches!(state, 2 | 4),
                if matches!(state, 3 | 4) { Toggle::ReadOnly } else { Toggle::StoreApp { key: key.clone() } },
            );
            e.path = String::new();
            e.missing = false;
            e.microsoft = family.starts_with("Microsoft.") || family.starts_with("MicrosoftCorporation");
            if e.microsoft {
                e.publisher = "Microsoft Corporation".into();
            }
            out.push(e);
        }
    }
}
