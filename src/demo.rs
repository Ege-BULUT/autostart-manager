//! A made-up computer for screenshots and docs (`--scene demo-*`), so no real machine's
//! programs or account names end up in published images.

use std::time::{Duration, SystemTime};

use crate::model::{Entry, Hive, Proc, RegPath, Scope, Snapshot, Source, Toggle, Trigger};

const USER: &str = "DESKTOP\\Player";

fn entry(name: &str, source: Source, scope: Scope, publisher: &str, path: &str, enabled: bool, running: bool) -> Entry {
    let hidden = source.hidden_from_task_manager();
    let (location, toggle) = match source {
        Source::Service => (
            format!("HKLM\\SYSTEM\\CurrentControlSet\\Services\\{name}"),
            Toggle::Service { name: name.to_owned(), delayed: false },
        ),
        Source::ScheduledTask => (format!("\\{name}"), Toggle::Task { path: format!("\\{name}") }),
        Source::StartupFolder => (
            format!("C:\\Users\\Player\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Startup\\{name}.lnk"),
            Toggle::Approved { key: RegPath::new(Hive::CurrentUser, "x"), value: name.to_owned() },
        ),
        _ => {
            let hive = if scope == Scope::AllUsers { "HKLM" } else { "HKCU" };
            let sub = if hidden { "Policies\\Explorer\\Run" } else { "Run" };
            (
                format!("{hive}\\Software\\Microsoft\\Windows\\CurrentVersion\\{sub}"),
                Toggle::Approved { key: RegPath::new(Hive::CurrentUser, "x"), value: name.to_owned() },
            )
        }
    };
    let account = match scope {
        Scope::CurrentUser => USER.to_owned(),
        Scope::System => "LocalSystem".to_owned(),
        Scope::Group => "Users".to_owned(),
        Scope::AllUsers => String::new(),
    };
    let triggers = match source {
        Source::Service | Source::ScheduledTask if scope == Scope::System => vec![Trigger::Boot],
        _ => vec![Trigger::Logon],
    };
    Entry {
        id: format!("demo:{name}"),
        name: name.to_owned(),
        source,
        scope,
        account,
        triggers,
        command: format!("\"{path}\""),
        path: path.to_owned(),
        publisher: publisher.to_owned(),
        description: String::new(),
        location,
        enabled,
        running,
        microsoft: publisher.starts_with("Microsoft"),
        missing: false,
        toggle,
        service_pid: 0,
    }
}

pub fn snapshot() -> Snapshot {
    use Scope::*;
    use Source::*;
    let pf = "C:\\Program Files";
    let pf86 = "C:\\Program Files (x86)";
    let la = "C:\\Users\\Player\\AppData\\Local";
    let entries = vec![
        entry("Steam", RegistryRun, CurrentUser, "Valve Corporation", &format!("{pf86}\\Steam\\steam.exe"), true, true),
        entry("Discord", RegistryRun, CurrentUser, "Discord Inc.", &format!("{la}\\Discord\\Update.exe"), true, true),
        entry("EpicGamesLauncher", RegistryRun, CurrentUser, "Epic Games, Inc.", &format!("{pf86}\\Epic Games\\Launcher\\Portal\\Binaries\\Win64\\EpicGamesLauncher.exe"), false, false),
        entry("Battle.net", RegistryRun, CurrentUser, "Blizzard Entertainment", &format!("{pf86}\\Battle.net\\Battle.net.exe"), false, false),
        entry("Spotify", RegistryRun, CurrentUser, "Spotify AB", &format!("{la}\\Spotify\\Spotify.exe"), true, true),
        entry("Razer Synapse", RegistryRun, AllUsers, "Razer Inc.", &format!("{pf86}\\Razer\\Synapse\\RzSynapse.exe"), true, true),
        entry("LGHUB", RegistryRun, CurrentUser, "Logitech, Inc.", &format!("{pf}\\LGHUB\\system_tray\\lghub_system_tray.exe"), true, true),
        entry("OneDrive", RegistryRun, CurrentUser, "Microsoft Corporation", &format!("{la}\\Microsoft\\OneDrive\\OneDrive.exe"), true, true),
        entry("Overwolf", StartupFolder, CurrentUser, "Overwolf Ltd.", &format!("{pf86}\\Overwolf\\OverwolfLauncher.exe"), false, false),
        entry("GameLauncherHelper", HiddenRegistry, CurrentUser, "Example Games Ltd.", &format!("{la}\\GameLauncher\\helper.exe"), true, true),
        entry("Updater Tray", HiddenRegistry, AllUsers, "Example Software", &format!("{pf}\\Example\\updtray.exe"), true, false),
        entry("Opera scheduled Autoupdate", ScheduledTask, System, "Opera Software", &format!("{pf}\\Opera\\autoupdate\\opera_autoupdate.exe"), true, false),
        entry("GoogleUpdaterTaskSystem", ScheduledTask, System, "Google LLC", &format!("{pf86}\\Google\\GoogleUpdater\\updater.exe"), true, false),
        entry("RGB Controller Task", ScheduledTask, Group, "Example Peripherals", &format!("{pf}\\RGBController\\rgbctl.exe"), true, true),
        entry("NVIDIA Display Container LS", Service, System, "NVIDIA Corporation", "C:\\Windows\\System32\\DriverStore\\NVDisplay.Container.exe", true, true),
        entry("EasyAntiCheat", Service, System, "Epic Games, Inc.", &format!("{pf86}\\EasyAntiCheat\\EasyAntiCheat.exe"), true, false),
        entry("Razer Game Manager Service", Service, System, "Razer Inc.", &format!("{pf86}\\Razer\\GameManagerService.exe"), true, true),
        entry("AnyDesk Service", Service, System, "AnyDesk Software GmbH", &format!("{pf86}\\AnyDesk\\AnyDesk.exe"), false, false),
        entry("Steam Client Service", Service, System, "Valve Corporation", &format!("{pf86}\\Common Files\\Steam\\steamservice.exe"), true, false),
        entry("Spotify (Store)", StoreApp, CurrentUser, "", "", false, false),
        entry("Xbox App Services", StoreApp, CurrentUser, "Microsoft Corporation", "", true, false),
    ];
    let boot = SystemTime::now() - Duration::from_secs(3 * 3600);
    let at = |mins: u64| Some(boot + Duration::from_secs(mins * 60));
    let proc = |pid: u32, name: &str, parent: &str, user: &str, publisher: &str, path: &str, started: u64, linked: &[&str], services: &[&str]| Proc {
        pid,
        parent_pid: 1000,
        name: name.to_owned(),
        path: path.to_owned(),
        user: user.to_owned(),
        publisher: publisher.to_owned(),
        description: String::new(),
        started: at(started),
        parent: if parent.is_empty() { None } else { Some(parent.to_owned()) },
        linked: linked.iter().map(|s| s.to_string()).collect(),
        services: services.iter().map(|s| s.to_string()).collect(),
        microsoft: publisher.starts_with("Microsoft"),
    };
    let procs = vec![
        proc(7420, "steam.exe", "explorer.exe", USER, "Valve Corporation", &format!("{pf86}\\Steam\\steam.exe"), 1, &["Steam"], &[]),
        proc(7816, "steamwebhelper.exe", "steam.exe", USER, "Valve Corporation", &format!("{pf86}\\Steam\\bin\\cef\\steamwebhelper.exe"), 1, &[], &[]),
        proc(8120, "Discord.exe", "explorer.exe", USER, "Discord Inc.", &format!("{la}\\Discord\\app\\Discord.exe"), 1, &["Discord"], &[]),
        proc(8204, "Spotify.exe", "explorer.exe", USER, "Spotify AB", &format!("{la}\\Spotify\\Spotify.exe"), 2, &["Spotify"], &[]),
        proc(5532, "RzSynapse.exe", "explorer.exe", USER, "Razer Inc.", &format!("{pf86}\\Razer\\Synapse\\RzSynapse.exe"), 1, &["Razer Synapse"], &[]),
        proc(3310, "GameManagerService.exe", "services.exe", "SYSTEM", "Razer Inc.", &format!("{pf86}\\Razer\\GameManagerService.exe"), 0, &[], &["Razer Game Manager Service"]),
        proc(6644, "lghub_system_tray.exe", "explorer.exe", USER, "Logitech, Inc.", &format!("{pf}\\LGHUB\\system_tray\\lghub_system_tray.exe"), 1, &["LGHUB"], &[]),
        proc(9012, "helper.exe", "explorer.exe", USER, "Example Games Ltd.", &format!("{la}\\GameLauncher\\helper.exe"), 1, &["GameLauncherHelper"], &[]),
        proc(4128, "rgbctl.exe", "svchost.exe", USER, "Example Peripherals", &format!("{pf}\\RGBController\\rgbctl.exe"), 2, &["RGB Controller Task"], &[]),
        proc(2548, "NVDisplay.Container.exe", "services.exe", "SYSTEM", "NVIDIA Corporation", "C:\\Windows\\System32\\DriverStore\\NVDisplay.Container.exe", 0, &[], &["NVIDIA Display Container LS"]),
        proc(10244, "game.exe", "steam.exe", USER, "Example Studio", "D:\\SteamLibrary\\steamapps\\common\\Example\\game.exe", 95, &[], &[]),
        proc(11020, "chrome.exe", "explorer.exe", USER, "Google LLC", &format!("{pf}\\Google\\Chrome\\Application\\chrome.exe"), 40, &[], &[]),
        proc(12100, "OBS64.exe", "explorer.exe", USER, "OBS Project", &format!("{pf}\\obs-studio\\bin\\64bit\\obs64.exe"), 90, &[], &[]),
    ];
    Snapshot { entries, procs, elevated: true, errors: Vec::new(), demo: true }
}
