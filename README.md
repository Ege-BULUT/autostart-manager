<p align="center"><img src="assets/app-256.png" alt="" width="96"></p>

# AutoStart Manager

Everything that starts with Windows, in one place. Many tray apps start at sign-in without appearing in Task
Manager's Startup tab, so there is no switch to turn them off. AutoStart Manager lists them all (Run keys, Startup
folders, Store apps, scheduled tasks, services and the hidden registry locations), shows where each comes from and
who it runs for, and turns any of them off or back on.

By [KabutoGames](https://kabutogames.vercel.app/). Website, download and docs:
**https://kabutogames.vercel.app/tools/autostart-manager/**

![AutoStart Manager](docs/screenshot.png)

*Türkçe:* Windows ile başlayan her şey tek listede. Görev Yöneticisi'nin Başlangıç sekmesinde görünmeyen programlar
da dahil. Her öğenin kaynağını ve kimin için çalıştığını gösterir, otomatik başlamasını kapatıp açar.
[Türkçe sayfa](https://kabutogames.vercel.app/tools/autostart-manager/tr/)

## Download

[Releases](https://github.com/Ege-BULUT/autostart-manager/releases/latest): `AutoStartManager-Setup.exe` (installer,
Turkish and English) or `AutoStartManager-portable.exe`. Windows 10 1809 or later, 64-bit. The exe isn't code-signed
yet, so SmartScreen may warn: choose *More info*, then *Run anyway*.

## How turning an item off works

| Source | Off | On |
| --- | --- | --- |
| Run keys, Startup folder | StartupApproved flag (as Task Manager) | flag cleared |
| Hidden registry (policy Run, RunOnce, Winlogon load/run) | value moved to `AutorunsDisabled` subkey | moved back |
| Scheduled task | task disabled | task enabled |
| Service | start type set to Manual, previous type saved | previous type restored |
| Store app | startup task state off | on |

Nothing is deleted. Settings live in `HKCU\Software\KabutoGames\AutoStart Manager`, service backups in
`HKLM\SOFTWARE\KabutoGames\AutoStart Manager\Services`.

## Build

```sh
cargo build --release              # target/release/AutoStartManager.exe
iscc installer/AutoStartManager.iss  # dist/AutoStartManager-Setup.exe (Inno Setup 6)
```

Debug builds can render screens headlessly from demo data, for docs:
`AutoStartManager.exe --lang en --scene demo-startup --snap out.png --theme dark`.
Pushing a `v*` tag builds the installer and portable exe and publishes a GitHub release.

The UI is built with [Rune](https://github.com/anomalyco/rune). Fonts: Sora and Figtree (SIL OFL 1.1).

© 2026 KabutoGames.
