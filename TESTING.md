# Phosphor Notes: Test plan

Planned. Fill in the real checklist as features land.

## Every release

1. Clean containers: Rocky 10.3 (reference), Fedora (current), Debian stable, Arch.
2. `phosphor-notes --selftest` passes in each, including under `unshare -rn`.
3. Each package installs and launches: RPM, .deb, Arch, AppImage, Flatpak, tarball build.
4. On Petra for real: the release's features from [docs/FEATURES.md](docs/FEATURES.md), item by item, with results written here.

## Must-pass checks

- **Files:** every note opens in a plain text editor; deleting `.phosphor-notes/` loses only board order and is rebuilt.
- **Locks:** a locked note's file contains no readable text, title or attachment; `age -d` with the PIN opens it; a wrong PIN never shows anything; changing the shared PIN re-locks every note that uses it.
- **Locked notes stay out** of search, previews, the model and the bus.
- **Trash:** a note in Trash is removed after 7 days; Shred removes it at once; restoring from Trash brings back labels, colour and attachments.
- **Reminders** ring with the window closed, through the background service, with the system sound.
- **Offline:** 0.1 never opens a network connection; in 0.2 only link previews do, and only when on.
- **Model:** with no model loaded, no AI button is shown and nothing runs; Eject stops all model use; nothing a model drafts changes a note without approval.
- **Fence (0.3):** Phosphor can create and add, never delete, overwrite or read locked notes.
