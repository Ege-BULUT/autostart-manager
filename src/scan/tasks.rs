//! Scheduled tasks that start at boot, at logon or on a session change, through Task Scheduler 2.0.

use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{
    IComHandlerAction, IExecAction, ILogonTrigger, IRegisteredTask, ITaskFolder, ITaskService, TASK_ACTION_COM_HANDLER, TASK_ACTION_EXEC,
    TASK_ACTION_TYPE, TASK_ENUM_HIDDEN, TASK_STATE_DISABLED, TASK_STATE_RUNNING, TASK_TRIGGER_BOOT, TASK_TRIGGER_LOGON,
    TASK_TRIGGER_SESSION_STATE_CHANGE, TASK_TRIGGER_TYPE2, TaskScheduler,
};
use windows::Win32::System::Variant::{VARIANT, VT_I4};
use windows::core::{BSTR, Interface};

use crate::model::{Entry, Scope, Source, Toggle, Trigger};

fn index(i: i32) -> VARIANT {
    let mut v = VARIANT::default();
    unsafe {
        let inner = &mut *v.Anonymous.Anonymous;
        inner.vt = VT_I4;
        inner.Anonymous.lVal = i;
    }
    v
}

fn service() -> windows::core::Result<ITaskService> {
    unsafe {
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let none = VARIANT::default();
        s.Connect(&none, &none, &none, &none)?;
        Ok(s)
    }
}

pub fn scan(out: &mut Vec<Entry>, errors: &mut Vec<String>) {
    let svc = match service() {
        Ok(s) => s,
        Err(e) => {
            errors.push(format!("Task Scheduler: {e}"));
            return;
        }
    };
    let Ok(root) = (unsafe { svc.GetFolder(&BSTR::from("\\")) }) else { return };
    walk(&root, out);
}

fn walk(folder: &ITaskFolder, out: &mut Vec<Entry>) {
    unsafe {
        if let Ok(tasks) = folder.GetTasks(TASK_ENUM_HIDDEN.0) {
            let n = tasks.Count().unwrap_or(0);
            for i in 1..=n {
                if let Ok(t) = tasks.get_Item(&index(i)) {
                    if let Some(e) = entry(&t) {
                        out.push(e);
                    }
                }
            }
        }
        if let Ok(subs) = folder.GetFolders(0) {
            let n = subs.Count().unwrap_or(0);
            for i in 1..=n {
                if let Ok(f) = subs.get_Item(&index(i)) {
                    walk(&f, out);
                }
            }
        }
    }
}

fn bstr(f: impl FnOnce(*mut BSTR) -> windows::core::Result<()>) -> String {
    let mut b = BSTR::new();
    if f(&mut b).is_ok() { b.to_string() } else { String::new() }
}

fn is_system_account(a: &str) -> bool {
    let a = a.to_uppercase();
    matches!(a.as_str(), "SYSTEM" | "LOCALSYSTEM" | "S-1-5-18" | "S-1-5-19" | "S-1-5-20" | "LOCAL SERVICE" | "NETWORK SERVICE")
        || a.starts_with("NT AUTHORITY\\")
}

fn entry(t: &IRegisteredTask) -> Option<Entry> {
    unsafe {
        let def = t.Definition().ok()?;
        let triggers = def.Triggers().ok()?;
        let mut count = 0i32;
        triggers.Count(&mut count).ok()?;
        let mut found = Vec::new();
        for i in 1..=count {
            let Ok(tr) = triggers.get_Item(i) else { continue };
            let mut ty = TASK_TRIGGER_TYPE2::default();
            if tr.Type(&mut ty).is_err() {
                continue;
            }
            let mut on = VARIANT_BOOL::default();
            let _ = tr.Enabled(&mut on);
            if !on.as_bool() {
                continue;
            }
            match ty {
                TASK_TRIGGER_BOOT => found.push(Trigger::Boot),
                TASK_TRIGGER_SESSION_STATE_CHANGE => found.push(Trigger::SessionChange),
                TASK_TRIGGER_LOGON => {
                    let user = tr.cast::<ILogonTrigger>().ok().map(|l| bstr(|p| l.UserId(p))).unwrap_or_default();
                    found.push(if user.is_empty() { Trigger::Logon } else { Trigger::LogonOf(user) });
                }
                _ => {}
            }
        }
        if found.is_empty() {
            return None;
        }
        found.dedup();

        let name = t.Name().map(|b| b.to_string()).unwrap_or_default();
        let path = t.Path().map(|b| b.to_string()).unwrap_or_default();
        let state = t.State().unwrap_or_default();
        let enabled = t.Enabled().map(|b| b.as_bool()).unwrap_or(false) && state != TASK_STATE_DISABLED;

        let mut command = String::new();
        let mut program = String::new();
        if let Ok(actions) = def.Actions() {
            let mut n = 0i32;
            let _ = actions.Count(&mut n);
            if n > 0 {
                if let Ok(a) = actions.get_Item(1) {
                    let mut ty = TASK_ACTION_TYPE::default();
                    let _ = a.Type(&mut ty);
                    if ty == TASK_ACTION_EXEC {
                        if let Ok(x) = a.cast::<IExecAction>() {
                            program = bstr(|p| x.Path(p)).trim().trim_matches('"').to_owned();
                            let args = bstr(|p| x.Arguments(p));
                            command = if args.is_empty() { format!("\"{program}\"") } else { format!("\"{program}\" {args}") };
                        }
                    } else if ty == TASK_ACTION_COM_HANDLER {
                        if let Ok(x) = a.cast::<IComHandlerAction>() {
                            command = format!("COM {}", bstr(|p| x.ClassId(p)));
                        }
                    }
                }
            }
        }

        let (mut account, mut scope) = (String::new(), Scope::CurrentUser);
        if let Ok(p) = def.Principal() {
            let user = bstr(|x| p.UserId(x));
            let group = bstr(|x| p.GroupId(x));
            if !user.is_empty() {
                scope = if is_system_account(&user) { Scope::System } else { Scope::CurrentUser };
                account = user;
            } else if !group.is_empty() {
                scope = Scope::Group;
                account = group;
            }
        }
        let author = def.RegistrationInfo().ok().map(|r| bstr(|x| r.Author(x))).unwrap_or_default();

        let mut e = super::entry(
            format!("task|{}", path.to_lowercase()),
            name,
            Source::ScheduledTask,
            scope,
            account,
            found,
            command,
            path.clone(),
            enabled,
            Toggle::Task { path: path.clone() },
        );
        if !program.is_empty() {
            e.path = crate::win::fileinfo::resolve_command(&format!("\"{program}\""));
            super::fill_file_facts(&mut e);
        }
        e.running = state == TASK_STATE_RUNNING;
        if path.to_lowercase().starts_with("\\microsoft\\") || author.to_lowercase().contains("microsoft") {
            e.microsoft = true;
        }
        Some(e)
    }
}

/// Switches a task on or off by its full path.
pub fn set_enabled(path: &str, on: bool) -> Result<(), String> {
    let svc = service().map_err(|e| e.message())?;
    unsafe {
        let root = svc.GetFolder(&BSTR::from("\\")).map_err(|e| e.message())?;
        let t = root.GetTask(&BSTR::from(path)).map_err(|e| e.message())?;
        t.SetEnabled(VARIANT_BOOL::from(on)).map_err(|e| e.message())
    }
}
