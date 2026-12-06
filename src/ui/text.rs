//! Localised names for the model's values.

use std::time::SystemTime;

use crate::model::{Scope, Source, Trigger};
use crate::settings::Lang;

pub fn source(l: Lang, s: Source) -> &'static str {
    match s {
        Source::RegistryRun => l.t("Kayıt defteri (Run)", "Registry (Run)"),
        Source::StartupFolder => l.t("Başlangıç klasörü", "Startup folder"),
        Source::StoreApp => l.t("Mağaza uygulaması", "Store app"),
        Source::ScheduledTask => l.t("Zamanlanmış görev", "Scheduled task"),
        Source::Service => l.t("Servis", "Service"),
        Source::HiddenRegistry => l.t("Gizli kayıt defteri", "Hidden registry"),
        Source::Winlogon => "Winlogon",
    }
}

pub fn scope(l: Lang, s: Scope) -> &'static str {
    match s {
        Scope::CurrentUser => l.t("Bu kullanıcı", "This user"),
        Scope::AllUsers => l.t("Tüm kullanıcılar", "All users"),
        Scope::System => l.t("Sistem", "System"),
        Scope::Group => l.t("Kullanıcı grubu", "User group"),
    }
}

pub fn trigger(l: Lang, t: &Trigger) -> String {
    match t {
        Trigger::Logon => l.t("Oturum açılınca", "At sign-in").into(),
        Trigger::LogonOf(u) => match l {
            Lang::Tr => format!("{u} oturum açınca"),
            Lang::En => format!("When {u} signs in"),
        },
        Trigger::NextLogonOnce => l.t("Sonraki oturumda bir kez", "Once, at next sign-in").into(),
        Trigger::Boot => l.t("Bilgisayar açılınca", "At startup").into(),
        Trigger::BootDelayed => l.t("Açılıştan biraz sonra", "Shortly after startup").into(),
        Trigger::SessionChange => l.t("Oturum kilidi / bağlantı değişince", "On lock, unlock or connect").into(),
    }
}

pub fn triggers(l: Lang, ts: &[Trigger]) -> String {
    ts.iter().map(|t| trigger(l, t)).collect::<Vec<_>>().join(", ")
}

pub fn account(l: Lang, a: &str) -> String {
    if a.is_empty() { l.t("Oturum açan her kullanıcı", "Whoever signs in").into() } else { a.to_owned() }
}

/// "14:02" today, "12.11 14:02" otherwise.
pub fn time(t: Option<SystemTime>) -> String {
    let Some(t) = t else { return String::new() };
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let since = t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let ft = since.as_nanos() as u64 / 100 + 116_444_736_000_000_000;
    let ft = FILETIME { dwLowDateTime: ft as u32, dwHighDateTime: (ft >> 32) as u32 };
    let (mut utc, mut local) = (SYSTEMTIME::default(), SYSTEMTIME::default());
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc).is_err() || SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).is_err() {
            return String::new();
        }
    }
    let today = {
        let mut now_utc = SYSTEMTIME::default();
        let mut now = SYSTEMTIME::default();
        unsafe {
            now_utc = windows::Win32::System::SystemInformation::GetSystemTime();
            let _ = SystemTimeToTzSpecificLocalTime(None, &now_utc, &mut now);
        }
        (now.wYear, now.wMonth, now.wDay) == (local.wYear, local.wMonth, local.wDay)
    };
    if today {
        format!("{:02}:{:02}", local.wHour, local.wMinute)
    } else {
        format!("{:02}.{:02} {:02}:{:02}", local.wDay, local.wMonth, local.wHour, local.wMinute)
    }
}
