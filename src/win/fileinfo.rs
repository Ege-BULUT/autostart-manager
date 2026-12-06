//! What a program file says about itself, and which program a command line runs.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, SearchPathW, VerQueryValueW};
use windows::core::PCWSTR;

use super::{expand_env, from_wide, wide};

#[derive(Clone, Default, Debug)]
pub struct FileInfo {
    pub company: String,
    pub description: String,
}

fn cache() -> &'static Mutex<HashMap<String, FileInfo>> {
    static C: OnceLock<Mutex<HashMap<String, FileInfo>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Forgets cached version info, so a rescan sees updated programs.
pub fn clear_cache() {
    cache().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// The CompanyName and FileDescription in a file's version resource (cached by path).
pub fn file_info(path: &str) -> FileInfo {
    if path.is_empty() {
        return FileInfo::default();
    }
    let key = path.to_lowercase();
    if let Some(hit) = cache().lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
        return hit.clone();
    }
    let info = read_info(path);
    cache().lock().unwrap_or_else(|e| e.into_inner()).insert(key, info.clone());
    info
}

fn read_info(path: &str) -> FileInfo {
    let p = wide(path);
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(p.as_ptr()), None);
        if size == 0 {
            return FileInfo::default();
        }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(PCWSTR(p.as_ptr()), None, size, data.as_mut_ptr().cast()).is_err() {
            return FileInfo::default();
        }
        let query = |sub: &str| -> Option<String> {
            let s = wide(sub);
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if !VerQueryValueW(data.as_ptr().cast(), PCWSTR(s.as_ptr()), &mut ptr, &mut len).as_bool() || ptr.is_null() || len == 0 {
                return None;
            }
            let text = from_wide(std::slice::from_raw_parts(ptr as *const u16, len as usize));
            let text = text.trim().to_owned();
            (!text.is_empty()).then_some(text)
        };
        // The translations the file declares, then the usual English and neutral code pages.
        let mut langs: Vec<String> = Vec::new();
        {
            let s = wide("\\VarFileInfo\\Translation");
            let mut ptr: *mut core::ffi::c_void = std::ptr::null_mut();
            let mut len = 0u32;
            if VerQueryValueW(data.as_ptr().cast(), PCWSTR(s.as_ptr()), &mut ptr, &mut len).as_bool() && !ptr.is_null() {
                let pairs = std::slice::from_raw_parts(ptr as *const u16, (len / 2) as usize);
                for c in pairs.chunks_exact(2) {
                    langs.push(format!("{:04x}{:04x}", c[0], c[1]));
                }
            }
        }
        langs.extend(["040904b0", "040904e4", "04090000", "000004b0"].map(String::from));
        let mut info = FileInfo::default();
        for l in &langs {
            if info.company.is_empty() {
                info.company = query(&format!("\\StringFileInfo\\{l}\\CompanyName")).unwrap_or_default();
            }
            if info.description.is_empty() {
                info.description = query(&format!("\\StringFileInfo\\{l}\\FileDescription")).unwrap_or_default();
            }
            if !info.company.is_empty() && !info.description.is_empty() {
                break;
            }
        }
        info
    }
}

pub fn is_microsoft(company: &str) -> bool {
    let c = company.to_lowercase();
    c.contains("microsoft")
}

pub fn exists(p: &str) -> bool {
    !p.is_empty() && Path::new(p).is_file()
}

/// Finds `name` on the search path (with `.exe` when it has no extension).
fn search(name: &str) -> Option<String> {
    let n = wide(name);
    let ext = wide(".exe");
    let mut buf = vec![0u16; 1024];
    let len = unsafe { SearchPathW(PCWSTR::null(), PCWSTR(n.as_ptr()), PCWSTR(ext.as_ptr()), Some(&mut buf), None) } as usize;
    (len > 0 && len < buf.len()).then(|| from_wide(&buf))
}

/// The program a command line runs: quoted path, longest existing unquoted prefix, or a name
/// on the search path. `rundll32 x.dll,Entry` resolves to the DLL, which says more than rundll32.
pub fn resolve_command(cmd: &str) -> String {
    let c = expand_env(cmd.trim());
    if c.is_empty() {
        return String::new();
    }
    let (first, rest) = if let Some(stripped) = c.strip_prefix('"') {
        match stripped.find('"') {
            Some(end) => (stripped[..end].to_owned(), stripped[end + 1..].trim().to_owned()),
            None => (stripped.to_owned(), String::new()),
        }
    } else {
        let parts: Vec<&str> = c.split(' ').collect();
        let mut found = None;
        for i in (1..=parts.len()).rev() {
            let cand = parts[..i].join(" ");
            if exists(&cand) {
                found = Some((cand, parts[i..].join(" ")));
                break;
            }
            let with_exe = format!("{cand}.exe");
            if exists(&with_exe) {
                found = Some((with_exe, parts[i..].join(" ")));
                break;
            }
        }
        // Nothing exists (an uninstalled program): cut after the first part that names an
        // executable, so "C:\Riot Games\Riot Client\X.exe --flag" keeps its spaces.
        found.unwrap_or_else(|| {
            let exe = parts.iter().position(|p| {
                let p = p.to_ascii_lowercase();
                [".exe", ".com", ".bat", ".cmd"].iter().any(|x| p.ends_with(x))
            });
            match exe {
                Some(i) => (parts[..=i].join(" "), parts[i + 1..].join(" ")),
                None => (parts[0].to_owned(), parts[1..].join(" ")),
            }
        })
    };
    let mut path = first;
    // Windows runs "C:\...\mysqld" as mysqld.exe.
    if !exists(&path) && !path.to_ascii_lowercase().ends_with(".exe") && exists(&format!("{path}.exe")) {
        path.push_str(".exe");
    }
    let rooted = path.len() > 2 && (path.as_bytes()[1] == b':' || path.starts_with("\\\\"));
    if !rooted {
        if let Some(p) = search(&path) {
            path = p;
        }
    }
    let lower = path.to_lowercase();
    if lower.ends_with("\\rundll32.exe") {
        let dll = rest.trim().trim_matches('"');
        let dll = dll.split(',').next().unwrap_or("").trim().trim_matches('"');
        if !dll.is_empty() {
            let d = expand_env(dll);
            if exists(&d) {
                return d;
            }
            if let Some(found) = search(&d) {
                return found;
            }
        }
    }
    path
}
