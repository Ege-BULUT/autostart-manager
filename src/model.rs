//! What a scan finds: startup entries, running processes, and how each entry is switched.

use std::time::SystemTime;

/// A registry root this app reads or writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hive {
    CurrentUser,
    LocalMachine,
}

impl Hive {
    pub fn long_name(self) -> &'static str {
        match self {
            Hive::CurrentUser => "HKEY_CURRENT_USER",
            Hive::LocalMachine => "HKEY_LOCAL_MACHINE",
        }
    }
    pub fn short_name(self) -> &'static str {
        match self {
            Hive::CurrentUser => "HKCU",
            Hive::LocalMachine => "HKLM",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RegPath {
    pub hive: Hive,
    pub path: String,
}

impl RegPath {
    pub fn new(hive: Hive, path: impl Into<String>) -> RegPath {
        RegPath { hive, path: path.into() }
    }
    pub fn child(&self, name: &str) -> RegPath {
        RegPath { hive: self.hive, path: format!("{}\\{}", self.path, name) }
    }
    pub fn display(&self) -> String {
        format!("{}\\{}", self.hive.short_name(), self.path)
    }
}

/// Where Windows keeps the instruction that starts an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    /// `...\CurrentVersion\Run` (and its 32-bit twin): what Task Manager lists.
    RegistryRun,
    /// The Startup folders in the Start menu: also in Task Manager.
    StartupFolder,
    /// Microsoft Store apps' startup tasks: also in Task Manager.
    StoreApp,
    /// Scheduled tasks triggered at boot, logon or session change: not in Task Manager.
    ScheduledTask,
    /// Services that start automatically: not in Task Manager's Startup tab.
    Service,
    /// Policies\Explorer\Run, RunOnce, RunServices, Windows\Load: not in Task Manager.
    HiddenRegistry,
    /// Winlogon Shell / Userinit when changed from the default: read only.
    Winlogon,
}

impl Source {
    /// True when Task Manager's Startup apps page does not show this kind of entry.
    pub fn hidden_from_task_manager(self) -> bool {
        matches!(self, Source::ScheduledTask | Source::Service | Source::HiddenRegistry | Source::Winlogon)
    }
}

/// Who the entry starts for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    /// Only the signed-in user (HKCU, the user's Startup folder, a task for this user).
    CurrentUser,
    /// Every user who signs in (HKLM, the common Startup folder).
    AllUsers,
    /// A system account (SYSTEM, LOCAL SERVICE, NETWORK SERVICE), before anyone signs in.
    System,
    /// A group of users (a task whose principal is a group).
    Group,
}

/// When the entry runs.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Trigger {
    Logon,
    LogonOf(String),
    NextLogonOnce,
    Boot,
    BootDelayed,
    SessionChange,
}

/// How the entry is switched on and off.
#[derive(Clone, Debug)]
pub enum Toggle {
    /// Windows' own StartupApproved flag, as Task Manager writes it.
    Approved { key: RegPath, value: String },
    /// The value moves between `key` and `key\AutorunsDisabled` (Sysinternals Autoruns' layout).
    Move { key: RegPath, value: String },
    /// A scheduled task, by its full path.
    Task { path: String },
    /// A service: off sets it to manual start; on restores what it was.
    Service { name: String, delayed: bool },
    /// A Store app's startup task `State` value.
    StoreApp { key: RegPath },
    /// Nothing here can change it safely.
    ReadOnly,
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// Stable across scans: source, location and name.
    pub id: String,
    pub name: String,
    pub source: Source,
    pub scope: Scope,
    pub account: String,
    pub triggers: Vec<Trigger>,
    pub command: String,
    /// The program the command runs (or the service DLL), when found.
    pub path: String,
    pub publisher: String,
    pub description: String,
    /// Where the entry is written: a registry key, a task path, a file.
    pub location: String,
    pub enabled: bool,
    pub running: bool,
    pub microsoft: bool,
    /// The program the entry points at is gone.
    pub missing: bool,
    pub toggle: Toggle,
    /// For services: the process it runs in.
    pub service_pid: u32,
}

impl Entry {
    pub fn can_toggle(&self) -> bool {
        !matches!(self.toggle, Toggle::ReadOnly)
    }
}

#[derive(Clone, Debug)]
pub struct Proc {
    pub pid: u32,
    pub parent_pid: u32,
    pub name: String,
    pub path: String,
    pub user: String,
    pub publisher: String,
    pub description: String,
    pub started: Option<SystemTime>,
    /// The parent, when it is still running and older than this process.
    pub parent: Option<String>,
    /// Startup entries that start this program.
    pub linked: Vec<String>,
    /// Services hosted in this process.
    pub services: Vec<String>,
    pub microsoft: bool,
}

/// One complete scan.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub entries: Vec<Entry>,
    pub procs: Vec<Proc>,
    pub elevated: bool,
    pub errors: Vec<String>,
    /// Made-up data (`--scene demo-*`): switches and End task change only what is shown.
    pub demo: bool,
}
