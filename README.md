<p align="center">
  <a href="https://kabutogames.vercel.app/tools/autostart-manager/"><img src="docs/banner.svg" alt="AutoStart Manager by KabutoGames" width="820"></a>
</p>

<p align="center">
  <b>Everything that starts with Windows, in one place.</b><br>
  Including the tray apps Task Manager's Startup tab never shows, with a switch for each of them.
</p>

<p align="center">
  <a href="https://github.com/Ege-BULUT/autostart-manager/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/Ege-BULUT/autostart-manager/ci.yml?branch=main&style=flat-square&label=CI&labelColor=0e0d0c&color=c8963e"></a>
  <a href="https://github.com/Ege-BULUT/autostart-manager/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/Ege-BULUT/autostart-manager?style=flat-square&labelColor=0e0d0c&color=c8963e"></a>
  <img alt="Windows 10 and 11" src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011%20x64-c8963e?style=flat-square&labelColor=0e0d0c">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-ece6da?style=flat-square&logo=rust&logoColor=ece6da&labelColor=0e0d0c">
  <a href="https://github.com/anomalyco/rune"><img alt="Built with Rune" src="https://img.shields.io/badge/UI-Rune-a69d8e?style=flat-square&labelColor=0e0d0c"></a>
  <img alt="Turkish and English" src="https://img.shields.io/badge/TR%20%C2%B7%20EN-native-a69d8e?style=flat-square&labelColor=0e0d0c">
</p>

<p align="center">
  <a href="https://kabutogames.vercel.app/tools/autostart-manager/">Website</a> ·
  <a href="#install">Install</a> ·
  <a href="#how-turning-an-item-off-works">How it works</a> ·
  <a href="https://kabutogames.vercel.app/tools/autostart-manager/docs/">Docs</a> ·
  <a href="#build">Build</a> ·
  <a href="#türkçe">Türkçe</a>
</p>

<p align="center"><img src="docs/tour.gif" alt="AutoStart Manager tour: filter to what Task Manager misses, open an item, turn it off, then find the process it started" width="860"></p>

## Why

Many apps add themselves to Windows startup in places Task Manager doesn't look: a policy Run key,
a scheduled task that fires at sign-in, an auto-start service, a Winlogon value. They sit in the
system tray from the moment you sign in, and Task Manager's Startup tab gives you no switch to stop
them. On a gaming PC that is RAM, CPU time and background disk traffic you never asked for.

AutoStart Manager reads every one of those places, shows where each item comes from and who it runs
for, and turns any of them off or back on, the same way Windows itself would.

## Features

- **Every startup source in one list.** Run keys (this user, all users, 32-bit), Startup folders,
  Microsoft Store startup tasks, scheduled tasks that run at sign-in, startup or session change,
  auto-start services, and the places Task Manager ignores: policy Run keys, RunOnce, Winlogon
  `load`/`run`, and `Shell`/`Userinit` when they were changed.
- **Where it comes from.** Publisher (from the file's version info), source, who it runs for (this
  user, all users, system, a user group), the account, when it starts, the command, the program file
  and the exact place it is registered. `HIDDEN` marks what Task Manager can't show; `MISSING` marks
  entries whose program is gone.
- **A switch per item.** Nothing is deleted: each kind of entry is turned off the way Windows (or
  Sysinternals Autoruns) does it, so turning it back on restores it exactly. Microsoft items and
  services ask first.
- **Why does it keep coming back?** The Processes page shows every running process with its user,
  the process that started it, its start time, and the startup entry or service behind it.
- **Jump to the source.** Open the file location, open Registry Editor at the key, Task Scheduler,
  Services or the Startup folder, copy the command, or end the task.
- **Runs without admin rights.** Items that need them (services, all-users keys, system tasks) can be
  changed after *Restart as administrator*.
- **Native and small.** One Rust executable, its window drawn on the GPU with
  [Rune](https://github.com/anomalyco/rune), in the Windows 11 Task Manager look, light and dark,
  Turkish and English. No runtime to install, no network access, no telemetry.

## Screens

<table>
  <tr>
    <td width="50%"><img src="site/img/en/startup-dark.webp" alt="Startup apps: every source in one list, with summary tiles and filters"></td>
    <td width="50%"><img src="site/img/en/hidden-light.webp" alt="Filtered to what Task Manager doesn't show"></td>
  </tr>
  <tr>
    <td><img src="site/img/en/details-dark.webp" alt="Details pane: source, trigger, account, command and where it is registered"></td>
    <td><img src="site/img/en/processes-dark.webp" alt="Processes with who started them and the startup entry behind them"></td>
  </tr>
</table>

<sub>Screens and the tour are rendered from built-in demo data, not a real computer.</sub>

## Install

Download from [Releases](https://github.com/Ege-BULUT/autostart-manager/releases/latest):

| File | What it is |
| --- | --- |
| `AutoStartManager-Setup.exe` | Installer (Turkish and English): Program Files, Start menu, optional desktop shortcut, uninstaller |
| `AutoStartManager-portable.exe` | The same app as a single file, nothing installed |

Windows 10 1809 or later, 64-bit. The exe isn't code-signed yet, so SmartScreen may say *Windows
protected your PC*: choose **More info**, then **Run anyway**.

## How turning an item off works

| Source | Off | On |
| --- | --- | --- |
| Run keys, Startup folder | Windows' `StartupApproved` flag, the one Task Manager writes | flag cleared |
| Hidden registry (policy Run, RunOnce, Winlogon) | value moved to an `AutorunsDisabled` subkey, as Autoruns does | moved back |
| Scheduled task | task disabled in Task Scheduler | task enabled |
| Service | start type set to Manual, the previous type saved | previous type restored |
| Store app | startup task turned off | turned on |

Settings live in `HKCU\Software\KabutoGames\AutoStart Manager`; saved service start types in
`HKLM\SOFTWARE\KabutoGames\AutoStart Manager\Services`.

## Build

```sh
cargo build --release                  # target/release/AutoStartManager.exe
iscc installer/AutoStartManager.iss    # dist/AutoStartManager-Setup.exe (Inno Setup 6)
```

Pushing a `v*` tag builds both files on GitHub Actions and publishes a release with the notes from
[CHANGELOG.md](CHANGELOG.md).

Debug builds render screens and the tour from demo data, without touching the computer:

```sh
AutoStartManager.exe --lang en --scene demo-startup --snap out.png --theme dark
AutoStartManager.exe --lang en --scene demo-startup --script docs/tour/tour.json --out frames --duration auto --pointer
python docs/tools/banner.py           # docs/banner.svg
```

## Türkçe

<p align="center"><img src="docs/tour-tr.gif" alt="AutoStart Manager turu" width="760"></p>

**Windows ile başlayan her şey tek listede.** Görev Yöneticisi'nin Başlangıç sekmesinde hiç görünmeyen
sistem tepsisi uygulamaları dahil: kayıt defteri Run anahtarları, Başlangıç klasörleri, Mağaza
uygulamaları, zamanlanmış görevler, servisler ve gizli kayıt defteri konumları. Her öğenin nereden
geldiğini, kimin için çalıştığını gösterir; otomatik başlamasını tek anahtarla kapatıp açar. Hiçbir
şey silinmez. Süreçler sayfası, kapattığınız bir şey neden geri geliyor sorusunun cevabını verir.

İndirme, belgeler ve sürüm notları: **https://kabutogames.vercel.app/tools/autostart-manager/tr/**

---

<p align="center">
  <sub>Part of the <a href="https://kabutogames.vercel.app/">KabutoGames</a> toolkit for a lean gaming PC. Next: Clean, Disk map, RAM manager.</sub><br>
  <sub>© 2026 KabutoGames. Fonts: Sora and Figtree (SIL OFL 1.1).</sub>
</p>
