# Changelog

## 1.0.0 — 2026-12-06

First release.

- One list of everything that starts with Windows: Run keys (this user, all users, 32-bit), Startup folders, Microsoft Store startup tasks, scheduled tasks that run at sign-in, startup or session change, auto-start services, and the places Task Manager doesn't show (policy Run keys, RunOnce, Winlogon).
- For each item: publisher, source, who it runs for, the account, when it starts, the command, the program file, where it is registered, and whether it is running now. Items Task Manager can't show are tagged HIDDEN; items whose program is gone are tagged MISSING.
- Turn items off and on. Run keys and Startup folder items use Windows' StartupApproved flag, the same one Task Manager writes. Hidden registry values move to an `AutorunsDisabled` subkey. Scheduled tasks are disabled through Task Scheduler. Services are set to Manual and their previous start type is restored later. Nothing is deleted.
- End task, open file location, open where an item is registered, copy its command, and see everything in a details pane.
- Processes page: every running process with its user, the process that started it, its start time, and the startup entry or service behind it.
- Runs without administrator rights, with a "Restart as administrator" button for the items that need them.
- Turkish and English, light and dark, Windows 11 Task Manager look.
