//! What the cleaner may remove: a fixed catalog compiled into the program (never loaded from
//! disk), after macontrol's catalog, mapped to Windows locations.
//!
//! Safety levels:
//! - `Safe`: rebuilt automatically; preselected unless something is in use or changed recently.
//! - `Review`: usually fine, but shown unchecked with a note (shader caches make games recompile).
//! - `Manual`: size and "open location" only; never part of a one-click clean.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    System,
    Browsers,
    Games,
    Apps,
    Logs,
    Developer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Safety {
    Safe,
    Review,
    Manual,
}

/// A base folder, resolved through the shell's known folders (never from environment strings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Root {
    LocalAppData,
    LocalAppDataLow,
    RoamingAppData,
    ProgramData,
    Windows,
    Profile,
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub id: &'static str,
    pub tr: &'static str,
    pub en: &'static str,
    pub category: Category,
    pub safety: Safety,
    pub root: Root,
    /// Relative to the root. `*` may stand for one whole path component (a browser profile,
    /// a package); the last component may also be `*` (every entry in the folder).
    pub pattern: &'static str,
    /// Programs (image names, lowercase) that own this data: while one runs, the item waits.
    pub owners: &'static [&'static str],
    /// Only entries unchanged for this many days.
    pub min_age_days: u32,
    /// Needs administrator rights.
    pub admin: bool,
    pub note_tr: &'static str,
    pub note_en: &'static str,
}

macro_rules! rule {
    ($id:literal, $tr:literal, $en:literal, $cat:ident, $safety:ident, $root:ident, $pat:literal, [$($o:literal),*], $age:literal, $admin:literal, $ntr:literal, $nen:literal) => {
        Rule {
            id: $id,
            tr: $tr,
            en: $en,
            category: Category::$cat,
            safety: Safety::$safety,
            root: Root::$root,
            pattern: $pat,
            owners: &[$($o),*],
            min_age_days: $age,
            admin: $admin,
            note_tr: $ntr,
            note_en: $nen,
        }
    };
}

/// Order matters: specific rules come before broader ones covering the same folders.
pub static RULES: &[Rule] = &[
    // System
    rule!("user-temp", "Geçici dosyalar (kullanıcı)", "Temporary files (user)", System, Safe, LocalAppData, "Temp\\*", [], 1, false,
        "Uygulamaların bıraktığı geçici dosyalar. Son 24 saatte değişenler korunur.", "Files apps left behind. Anything changed in the last 24 hours stays."),
    rule!("windows-temp", "Geçici dosyalar (Windows)", "Temporary files (Windows)", System, Safe, Windows, "Temp\\*", [], 1, true,
        "Windows ve kurulumların geçici dosyaları.", "Temporary files from Windows and installers."),
    rule!("d3d-shader-cache", "DirectX gölgelendirici önbelleği", "DirectX shader cache", Games, Review, LocalAppData, "D3DSCache\\*", [], 0, false,
        "Kendiliğinden yeniden oluşur, ama oyunlar ilk açılışta gölgelendiricileri yeniden derler ve kısa süre takılabilir.", "Rebuilt on its own, but games recompile shaders on first launch and may stutter briefly."),
    rule!("nvidia-dx-cache", "NVIDIA gölgelendirici önbelleği", "NVIDIA shader cache", Games, Review, LocalAppData, "NVIDIA\\DXCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("nvidia-gl-cache", "NVIDIA OpenGL önbelleği", "NVIDIA OpenGL cache", Games, Review, LocalAppData, "NVIDIA\\GLCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("nvidia-per-driver", "NVIDIA sürücü önbelleği", "NVIDIA per-driver cache", Games, Review, LocalAppDataLow, "NVIDIA\\PerDriverVersion\\DXCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("amd-dx-cache", "AMD gölgelendirici önbelleği", "AMD shader cache", Games, Review, LocalAppData, "AMD\\DxCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("amd-dxc-cache", "AMD DXC önbelleği", "AMD DXC cache", Games, Review, LocalAppData, "AMD\\DxcCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("amd-vk-cache", "AMD Vulkan önbelleği", "AMD Vulkan cache", Games, Review, LocalAppData, "AMD\\VkCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("intel-shader-cache", "Intel gölgelendirici önbelleği", "Intel shader cache", Games, Review, LocalAppDataLow, "Intel\\ShaderCache\\*", [], 0, false,
        "Oyunlar ilk açılışta gölgelendiricileri yeniden derler.", "Games recompile shaders on first launch."),
    rule!("thumbnail-cache", "Küçük resim önbelleği", "Thumbnail cache", System, Safe, LocalAppData, "Microsoft\\Windows\\Explorer\\thumbcache_*.db", ["explorer.exe"], 0, false,
        "Dosya Gezgini küçük resimleri yeniden oluşturur. Kullanımdaki dosyalar atlanır.", "File Explorer rebuilds thumbnails. Files in use are skipped."),
    rule!("inet-cache", "İnternet önbelleği (Windows)", "Internet cache (Windows)", System, Safe, LocalAppData, "Microsoft\\Windows\\INetCache\\*", [], 0, false,
        "Windows bileşenlerinin web önbelleği.", "Web cache of Windows components."),
    rule!("wu-download", "Windows Update indirmeleri", "Windows Update downloads", System, Review, Windows, "SoftwareDistribution\\Download\\*", ["wuauclt.exe", "tiworker.exe"], 1, true,
        "Kurulmuş güncellemelerin indirme dosyaları. Bir güncelleme kuruluyorsa atlanır.", "Download files of installed updates. Skipped while an update installs."),
    rule!("delivery-optimization", "Teslim İyileştirme önbelleği", "Delivery Optimization cache", System, Safe, Windows, "ServiceProfiles\\NetworkService\\AppData\\Local\\Microsoft\\Windows\\DeliveryOptimization\\Cache\\*", [], 0, true,
        "Güncellemeleri diğer bilgisayarlarla paylaşmak için tutulan kopyalar.", "Copies kept to share updates with other PCs."),
    // Logs
    rule!("wer-user", "Hata raporları (kullanıcı)", "Error reports (user)", Logs, Safe, LocalAppData, "Microsoft\\Windows\\WER\\*", [], 7, false,
        "Çökme raporları. Son 7 günde oluşanlar korunur.", "Crash reports. Anything from the last 7 days stays."),
    rule!("wer-system", "Hata raporları (sistem)", "Error reports (system)", Logs, Safe, ProgramData, "Microsoft\\Windows\\WER\\*", [], 7, true,
        "Çökme raporları. Son 7 günde oluşanlar korunur.", "Crash reports. Anything from the last 7 days stays."),
    rule!("crash-dumps", "Çökme dökümleri", "Crash dumps", Logs, Safe, LocalAppData, "CrashDumps\\*", [], 7, false,
        "Uygulama çökme dökümleri. Son 7 günde oluşanlar korunur.", "App crash dumps. Anything from the last 7 days stays."),
    rule!("minidumps", "Mavi ekran dökümleri", "Blue screen dumps", Logs, Review, Windows, "Minidump\\*", [], 7, true,
        "Mavi ekran sorunlarını incelemek için gerekebilir.", "May be needed to diagnose blue screens."),
    rule!("cbs-logs", "Windows kurulum günlükleri", "Windows setup logs", Logs, Review, Windows, "Logs\\CBS\\*.log", [], 7, true,
        "Güncelleme sorunlarını incelemek için gerekebilir.", "May be needed to diagnose update problems."),
    // Browsers (cache folders only, never profiles, cookies or passwords)
    rule!("chrome-cache", "Chrome önbelleği", "Chrome cache", Browsers, Safe, LocalAppData, "Google\\Chrome\\User Data\\*\\Cache", ["chrome.exe"], 0, false,
        "Yalnızca önbellek; geçmiş, şifreler ve çerezler kalır. Chrome açıkken bekler.", "Cache only; history, passwords and cookies stay. Waits while Chrome runs."),
    rule!("chrome-code-cache", "Chrome kod önbelleği", "Chrome code cache", Browsers, Safe, LocalAppData, "Google\\Chrome\\User Data\\*\\Code Cache", ["chrome.exe"], 0, false,
        "Yalnızca önbellek. Chrome açıkken bekler.", "Cache only. Waits while Chrome runs."),
    rule!("chrome-gpu-cache", "Chrome GPU önbelleği", "Chrome GPU cache", Browsers, Safe, LocalAppData, "Google\\Chrome\\User Data\\*\\GPUCache", ["chrome.exe"], 0, false,
        "Yalnızca önbellek. Chrome açıkken bekler.", "Cache only. Waits while Chrome runs."),
    rule!("edge-cache", "Edge önbelleği", "Edge cache", Browsers, Safe, LocalAppData, "Microsoft\\Edge\\User Data\\*\\Cache", ["msedge.exe"], 0, false,
        "Yalnızca önbellek; geçmiş, şifreler ve çerezler kalır. Edge açıkken bekler.", "Cache only; history, passwords and cookies stay. Waits while Edge runs."),
    rule!("edge-code-cache", "Edge kod önbelleği", "Edge code cache", Browsers, Safe, LocalAppData, "Microsoft\\Edge\\User Data\\*\\Code Cache", ["msedge.exe"], 0, false,
        "Yalnızca önbellek. Edge açıkken bekler.", "Cache only. Waits while Edge runs."),
    rule!("brave-cache", "Brave önbelleği", "Brave cache", Browsers, Safe, LocalAppData, "BraveSoftware\\Brave-Browser\\User Data\\*\\Cache", ["brave.exe"], 0, false,
        "Yalnızca önbellek. Brave açıkken bekler.", "Cache only. Waits while Brave runs."),
    rule!("opera-cache", "Opera önbelleği", "Opera cache", Browsers, Safe, LocalAppData, "Opera Software\\Opera Stable\\Cache", ["opera.exe"], 0, false,
        "Yalnızca önbellek. Opera açıkken bekler.", "Cache only. Waits while Opera runs."),
    rule!("opera-gx-cache", "Opera GX önbelleği", "Opera GX cache", Browsers, Safe, LocalAppData, "Opera Software\\Opera GX Stable\\Cache", ["opera.exe"], 0, false,
        "Yalnızca önbellek. Opera GX açıkken bekler.", "Cache only. Waits while Opera GX runs."),
    rule!("firefox-cache", "Firefox önbelleği", "Firefox cache", Browsers, Safe, LocalAppData, "Mozilla\\Firefox\\Profiles\\*\\cache2", ["firefox.exe"], 0, false,
        "Yalnızca önbellek. Firefox açıkken bekler.", "Cache only. Waits while Firefox runs."),
    // Game launchers
    rule!("steam-htmlcache", "Steam web önbelleği", "Steam web cache", Games, Safe, LocalAppData, "Steam\\htmlcache\\*", ["steam.exe", "steamwebhelper.exe"], 0, false,
        "Steam mağaza/arkadaş sayfalarının önbelleği. Steam açıkken bekler.", "Cache of Steam's store and friends pages. Waits while Steam runs."),
    rule!("epic-webcache", "Epic Games web önbelleği", "Epic Games web cache", Games, Safe, LocalAppData, "EpicGamesLauncher\\Saved\\webcache*", ["epicgameslauncher.exe"], 0, false,
        "Epic başlatıcısının web önbelleği. Başlatıcı açıkken bekler.", "Epic launcher web cache. Waits while the launcher runs."),
    rule!("battlenet-cache", "Battle.net önbelleği", "Battle.net cache", Games, Safe, ProgramData, "Battle.net\\Agent\\data\\cache\\*", ["battle.net.exe", "agent.exe"], 0, false,
        "Battle.net başlatıcı önbelleği.", "Battle.net launcher cache."),
    // Apps
    rule!("discord-cache", "Discord önbelleği", "Discord cache", Apps, Safe, RoamingAppData, "discord\\Cache\\*", ["discord.exe"], 0, false,
        "Yalnızca önbellek. Discord açıkken bekler.", "Cache only. Waits while Discord runs."),
    rule!("discord-code-cache", "Discord kod önbelleği", "Discord code cache", Apps, Safe, RoamingAppData, "discord\\Code Cache\\*", ["discord.exe"], 0, false,
        "Yalnızca önbellek. Discord açıkken bekler.", "Cache only. Waits while Discord runs."),
    rule!("spotify-cache", "Spotify önbelleği", "Spotify cache", Apps, Review, LocalAppData, "Spotify\\Data\\*", ["spotify.exe"], 0, false,
        "Çevrimdışı olmayan şarkı önbelleği; yeniden indirilir.", "Streamed-song cache; downloaded again when played."),
    rule!("vscode-cache", "VS Code önbelleği", "VS Code cache", Apps, Safe, RoamingAppData, "Code\\Cache\\*", ["code.exe"], 0, false,
        "Yalnızca önbellek. VS Code açıkken bekler.", "Cache only. Waits while VS Code runs."),
    // Developer
    rule!("npm-cache", "npm önbelleği", "npm cache", Developer, Safe, LocalAppData, "npm-cache\\_cacache\\*", ["node.exe"], 0, false,
        "Paketler gerektiğinde yeniden indirilir.", "Packages download again when needed."),
    rule!("pip-cache", "pip önbelleği", "pip cache", Developer, Safe, LocalAppData, "pip\\Cache\\*", ["python.exe", "pip.exe"], 0, false,
        "Paketler gerektiğinde yeniden indirilir.", "Packages download again when needed."),
    rule!("nuget-http", "NuGet HTTP önbelleği", "NuGet HTTP cache", Developer, Safe, LocalAppData, "NuGet\\v3-cache\\*", ["dotnet.exe", "devenv.exe"], 0, false,
        "Paketler gerektiğinde yeniden indirilir.", "Packages download again when needed."),
    rule!("cargo-registry", "Cargo kayıt önbelleği", "Cargo registry cache", Developer, Review, Profile, ".cargo\\registry\\cache\\*", ["cargo.exe", "rustc.exe"], 0, false,
        "Rust projeleri bir sonraki derlemede yeniden indirir.", "Rust projects download again on the next build."),
    rule!("gradle-caches", "Gradle önbelleği", "Gradle caches", Developer, Review, Profile, ".gradle\\caches\\*", ["java.exe"], 0, false,
        "Bir sonraki derleme her şeyi yeniden indirir.", "The next build downloads everything again."),
    // Manual: shown with size, opened, never deleted in bulk.
    rule!("windows-old", "Önceki Windows kurulumu", "Previous Windows installation", System, Manual, Windows, "..\\Windows.old", [], 0, true,
        "Geri alma verisi. Windows Ayarlar > Depolama'dan kaldırın.", "Rollback data. Remove it from Windows Settings > Storage."),
    rule!("itunes-backups", "iPhone/iPad yedekleri", "iPhone/iPad backups", Apps, Manual, RoamingAppData, "Apple Computer\\MobileSync\\Backup\\*", [], 0, false,
        "Çoğu zaman tek yedektir. İnceleyip kendiniz karar verin.", "Often the only backup. Look and decide yourself."),
];
