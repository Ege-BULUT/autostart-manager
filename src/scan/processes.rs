//! Running processes: who runs them, who started them, and which startup entry brought them.

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{FILETIME, HANDLE};
use windows::Win32::Security::{GetTokenInformation, LookupAccountSidW, SID_NAME_USE, TOKEN_QUERY, TOKEN_USER, TokenUser};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, OpenProcessToken, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess,
};
use windows::core::PWSTR;

use crate::model::{Entry, Proc, Source};
use crate::win::{Owned, fileinfo, from_wide};

fn filetime(ft: FILETIME) -> Option<SystemTime> {
    let t = ((ft.dwHighDateTime as u64) << 32) | ft.dwLowDateTime as u64;
    // FILETIME counts 100 ns from 1601-01-01.
    const TO_UNIX: u64 = 116_444_736_000_000_000;
    (t > TO_UNIX).then(|| UNIX_EPOCH + Duration::from_nanos((t - TO_UNIX) * 100))
}

fn owner(h: HANDLE, names: &mut HashMap<Vec<u8>, String>) -> String {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(h, TOKEN_QUERY, &mut token).is_err() {
            return String::new();
        }
        let token = Owned(token);
        let mut len = 0u32;
        let _ = GetTokenInformation(token.0, TokenUser, None, 0, &mut len);
        if len == 0 {
            return String::new();
        }
        let mut buf = vec![0u8; len as usize];
        if GetTokenInformation(token.0, TokenUser, Some(buf.as_mut_ptr().cast()), len, &mut len).is_err() {
            return String::new();
        }
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let sid = user.User.Sid;
        // Cache by the SID's bytes: the same few accounts own every process.
        let sid_len = windows::Win32::Security::GetLengthSid(sid) as usize;
        let key = std::slice::from_raw_parts(sid.0 as *const u8, sid_len).to_vec();
        if let Some(n) = names.get(&key) {
            return n.clone();
        }
        let mut name = vec![0u16; 256];
        let mut domain = vec![0u16; 256];
        let (mut nl, mut dl) = (name.len() as u32, domain.len() as u32);
        let mut use_ = SID_NAME_USE::default();
        let r = LookupAccountSidW(None, sid, Some(PWSTR(name.as_mut_ptr())), &mut nl, Some(PWSTR(domain.as_mut_ptr())), &mut dl, &mut use_);
        let s = if r.is_ok() {
            let (n, d) = (from_wide(&name), from_wide(&domain));
            if d.is_empty() { n } else { format!("{d}\\{n}") }
        } else {
            String::new()
        };
        names.insert(key, s.clone());
        s
    }
}

struct Raw {
    pid: u32,
    ppid: u32,
    name: String,
    path: String,
    user: String,
    started: Option<SystemTime>,
}

fn raw() -> Vec<Raw> {
    let mut out = Vec::new();
    let mut names = HashMap::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let snap = Owned(snap);
        let mut pe = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap.0, &mut pe).is_ok();
        while ok {
            let pid = pe.th32ProcessID;
            let mut r = Raw { pid, ppid: pe.th32ParentProcessID, name: from_wide(&pe.szExeFile), path: String::new(), user: String::new(), started: None };
            if pid != 0 {
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let h = Owned(h);
                    let mut buf = vec![0u16; 1024];
                    let mut len = buf.len() as u32;
                    if QueryFullProcessImageNameW(h.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok() {
                        r.path = String::from_utf16_lossy(&buf[..len as usize]);
                    }
                    let (mut c, mut e, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
                    if GetProcessTimes(h.0, &mut c, &mut e, &mut k, &mut u).is_ok() {
                        r.started = filetime(c);
                    }
                    r.user = owner(h.0, &mut names);
                }
            }
            if pid == 0 {
                r.name = "System Idle Process".into();
            }
            out.push(r);
            ok = Process32NextW(snap.0, &mut pe).is_ok();
        }
    }
    out
}

/// Paths of running programs, lowercased, for marking startup entries as running.
pub fn running_paths(procs: &[Proc]) -> std::collections::HashSet<String> {
    procs.iter().filter(|p| !p.path.is_empty()).map(|p| p.path.to_lowercase()).collect()
}

pub fn scan(entries: &[Entry]) -> Vec<Proc> {
    let raws = raw();
    let by_pid: HashMap<u32, &Raw> = raws.iter().map(|r| (r.pid, r)).collect();
    let mut linked: HashMap<String, Vec<String>> = HashMap::new();
    let mut services: HashMap<u32, Vec<String>> = HashMap::new();
    for e in entries {
        if e.source == Source::Service {
            if e.service_pid != 0 {
                services.entry(e.service_pid).or_default().push(e.name.clone());
            }
        } else if !e.path.is_empty() && e.enabled {
            linked.entry(e.path.to_lowercase()).or_default().push(e.name.clone());
        }
    }
    raws.iter()
        .map(|r| {
            let info = fileinfo::file_info(&r.path);
            let parent = by_pid.get(&r.ppid).filter(|p| r.pid > 4 && p.pid != r.pid && match (p.started, r.started) {
                (Some(a), Some(b)) => a <= b,
                _ => true,
            });
            Proc {
                pid: r.pid,
                parent_pid: r.ppid,
                name: r.name.clone(),
                path: r.path.clone(),
                user: r.user.clone(),
                microsoft: fileinfo::is_microsoft(&info.company) || r.pid <= 4,
                publisher: info.company,
                description: info.description,
                started: r.started,
                parent: parent.map(|p| p.name.clone()),
                linked: linked.get(&r.path.to_lowercase()).cloned().unwrap_or_default(),
                services: services.get(&r.pid).cloned().unwrap_or_default(),
            }
        })
        .collect()
}

pub fn kill(pid: u32) -> Result<(), String> {
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, false, pid).map_err(|e| e.message())?;
        let h = Owned(h);
        TerminateProcess(h.0, 1).map_err(|e| e.message())
    }
}
