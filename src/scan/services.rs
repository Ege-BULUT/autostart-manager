//! Services that start with Windows, and switching their start type.

use windows::Win32::System::Services::{
    CloseServiceHandle, ChangeServiceConfig2W, ChangeServiceConfigW, ControlService, ENUM_SERVICE_STATUS_PROCESSW, ENUM_SERVICE_TYPE,
    EnumServicesStatusExW, OpenSCManagerW, OpenServiceW, SC_ENUM_PROCESS_INFO, SC_HANDLE, SC_MANAGER_CONNECT, SC_MANAGER_ENUMERATE_SERVICE,
    SERVICE_AUTO_START, SERVICE_CHANGE_CONFIG, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, SERVICE_CONTROL_STOP, SERVICE_DELAYED_AUTO_START_INFO,
    SERVICE_DEMAND_START, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG, SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATE_ALL,
    SERVICE_STATUS, SERVICE_STOP, SERVICE_WIN32,
};
use windows::core::PCWSTR;

use crate::model::{Entry, Hive, RegPath, Scope, Source, Toggle, Trigger};
use crate::win::{fileinfo, reg, wide};

/// Where this app remembers each service's start type before switching it off.
pub fn backup_key() -> RegPath {
    RegPath::new(Hive::LocalMachine, format!("{}\\Services", crate::settings::VENDOR_KEY))
}

struct Handle(SC_HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseServiceHandle(self.0);
            }
        }
    }
}

struct Listed {
    name: String,
    display: String,
    running: bool,
    pid: u32,
}

fn list() -> Result<Vec<Listed>, String> {
    unsafe {
        let scm = Handle(OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE).map_err(|e| e.message())?);
        let mut needed = 0u32;
        let mut count = 0u32;
        let mut resume = 0u32;
        let mut buf: Vec<u8> = vec![0; 256 * 1024];
        let mut out = Vec::new();
        loop {
            let r = EnumServicesStatusExW(
                scm.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                Some(&mut buf),
                &mut needed,
                &mut count,
                Some(&mut resume),
                PCWSTR::null(),
            );
            let items = std::slice::from_raw_parts(buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW, count as usize);
            for it in items {
                let st = it.ServiceStatusProcess;
                out.push(Listed {
                    name: it.lpServiceName.to_string().unwrap_or_default(),
                    display: it.lpDisplayName.to_string().unwrap_or_default(),
                    running: st.dwCurrentState == SERVICE_RUNNING || st.dwCurrentState == SERVICE_START_PENDING,
                    pid: st.dwProcessId,
                });
            }
            match r {
                Ok(()) => break,
                Err(_) if needed > 0 => buf.resize((buf.len() + needed as usize).max(buf.len() * 2), 0),
                Err(e) => return Err(e.message()),
            }
        }
        Ok(out)
    }
}

pub fn scan(out: &mut Vec<Entry>, errors: &mut Vec<String>) {
    let listed = match list() {
        Ok(l) => l,
        Err(e) => {
            errors.push(format!("Services: {e}"));
            return;
        }
    };
    let backups: std::collections::HashMap<String, String> =
        reg::string_values(&backup_key()).into_iter().map(|(k, v)| (k.to_lowercase(), v)).collect();
    for s in listed {
        let key = RegPath::new(Hive::LocalMachine, format!("SYSTEM\\CurrentControlSet\\Services\\{}", s.name));
        let start = reg::get_dword(&key, "Start").unwrap_or(3);
        let delayed = reg::get_dword(&key, "DelayedAutostart").unwrap_or(0) == 1;
        let auto = start == 2;
        let ours = backups.get(&s.name.to_lowercase());
        if !auto && ours.is_none() {
            continue;
        }
        let image = reg::get_string(&key, "ImagePath").unwrap_or_default();
        let account = reg::get_string(&key, "ObjectName").unwrap_or_else(|| "LocalSystem".into());
        let mut path = fileinfo::resolve_command(&image);
        if path.to_lowercase().ends_with("\\svchost.exe") {
            if let Some(dll) = reg::get_string(&key.child("Parameters"), "ServiceDll") {
                path = crate::win::expand_env(&dll);
            }
        }
        let was_delayed = ours.map_or(delayed, |v| v == "delayed");
        let trigger = if was_delayed { Trigger::BootDelayed } else { Trigger::Boot };
        let mut e = super::entry(
            format!("service|{}", s.name.to_lowercase()),
            if s.display.is_empty() { s.name.clone() } else { s.display.clone() },
            Source::Service,
            Scope::System,
            account,
            vec![trigger],
            image,
            key.display(),
            auto,
            Toggle::Service { name: s.name.clone(), delayed: was_delayed },
        );
        e.path = path;
        super::fill_file_facts(&mut e);
        e.running = s.running;
        e.service_pid = s.pid;
        out.push(e);
    }
}

fn open(name: &str, access: u32) -> Result<Handle, String> {
    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT).map_err(|e| e.message())?;
        let scm = Handle(scm);
        let n = wide(name);
        let h = OpenServiceW(scm.0, PCWSTR(n.as_ptr()), access).map_err(|e| e.message())?;
        Ok(Handle(h))
    }
}

/// Off: manual start (it still starts when something asks for it). On: what it was before.
pub fn set_enabled(name: &str, delayed: bool, on: bool) -> Result<(), String> {
    let h = open(name, SERVICE_CHANGE_CONFIG | SERVICE_QUERY_CONFIG)?;
    let backup = backup_key();
    unsafe {
        let start = if on { SERVICE_AUTO_START } else { SERVICE_DEMAND_START };
        ChangeServiceConfigW(
            h.0,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            start,
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
        .map_err(|e| e.message())?;
        if on {
            let restore_delayed = reg::get_string(&backup, name).map_or(delayed, |v| v == "delayed");
            let info = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: restore_delayed.into() };
            let _ = ChangeServiceConfig2W(h.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, Some(&info as *const _ as *const _));
            let _ = reg::delete_value(&backup, name);
        } else {
            reg::set_string(&backup, name, if delayed { "delayed" } else { "auto" }).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn stop(name: &str) -> Result<(), String> {
    let h = open(name, SERVICE_STOP)?;
    let mut status = SERVICE_STATUS::default();
    unsafe { ControlService(h.0, SERVICE_CONTROL_STOP, &mut status).map_err(|e| e.message()) }
}
