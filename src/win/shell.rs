//! Shell helpers: known folders, shortcuts, opening tools and registry keys.

use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, STGM_READ};
use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellExecuteW, ShellLink};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{GUID, Interface, PCWSTR};

use super::{from_wide, reg, wide};
use crate::model::{Hive, RegPath};

/// Joins COM on this thread (multithreaded apartment). Safe to call more than once.
pub fn com_init() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn known_folder(id: &GUID) -> Option<String> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s
    }
}

pub fn user_startup_dir() -> Option<String> {
    known_folder(&FOLDERID_Startup)
}

pub fn common_startup_dir() -> Option<String> {
    known_folder(&FOLDERID_CommonStartup)
}

/// A shortcut's target and arguments. Needs COM on the calling thread.
pub fn resolve_shortcut(lnk: &str) -> Option<(String, String)> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        let p = wide(lnk);
        file.Load(PCWSTR(p.as_ptr()), STGM_READ).ok()?;
        let mut target = vec![0u16; 1024];
        let _ = link.GetPath(&mut target, std::ptr::null_mut(), 0);
        let mut args = vec![0u16; 4096];
        let _ = link.GetArguments(&mut args);
        Some((from_wide(&target), from_wide(&args)))
    }
}

/// Opens a file, folder, URL or console snap-in the way Explorer would.
/// Starts this program again with administrator rights (the UAC prompt). False when the
/// user declines or it can't start; the caller then keeps running.
pub fn relaunch_elevated(args: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let f = wide(&exe.to_string_lossy());
    let op = wide("runas");
    let p = wide(args);
    let r = unsafe { ShellExecuteW(None, PCWSTR(op.as_ptr()), PCWSTR(f.as_ptr()), PCWSTR(p.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL) };
    r.0 as usize > 32
}

pub fn shell_open(file: &str, params: Option<&str>) -> bool {
    let f = wide(file);
    let op = wide("open");
    let p = params.map(wide);
    let r = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(op.as_ptr()),
            PCWSTR(f.as_ptr()),
            p.as_ref().map_or(PCWSTR::null(), |p| PCWSTR(p.as_ptr())),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    r.0 as usize > 32
}

/// Opens Registry Editor at `key` (a new instance, so it doesn't keep an older position).
pub fn open_regedit_at(key: &RegPath) -> bool {
    let last = format!("Computer\\{}\\{}", key.hive.long_name(), key.path);
    let applet = RegPath::new(Hive::CurrentUser, "Software\\Microsoft\\Windows\\CurrentVersion\\Applets\\Regedit");
    let _ = reg::set_string(&applet, "LastKey", &last);
    shell_open("regedit.exe", Some("-m"))
}

/// Explorer with `path` selected.
pub fn reveal(path: &str) -> bool {
    shell_open("explorer.exe", Some(&format!("/select,\"{path}\"")))
}
