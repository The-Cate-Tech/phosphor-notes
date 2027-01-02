# Phosphor Notes: Testing

## Automatic

`cargo test` and `phosphor-notes --selftest`. They cover the file format (400,000 random
formatted lines saved and read back), file names, search, order, Trash, conflicts, reminder times,
and that nothing readable of a locked note or its photos is left anywhere in the folder.
CI runs the self-test with the network removed.

## By hand, before a release

On a Rocky 10 desktop with GNOME. Done for 0.1.0 on 2026-12-27, in a GNOME 49 session on Rocky 10.3
in a container, with real mouse and key events:

- [x] First start offers a PIN; C, L, J, K, F, E, / and Delete work on the board
- [x] Type a list fast: Enter makes the next item, Backspace joins, Alt+arrows move, undo undoes each
- [x] List to text and back; ticked items drop to the bottom
- [x] Drag a card to another place; the order is still there after a restart
- [x] Lock with the shared PIN and with an own PIN; a 4-digit PIN brings the advice for 6
- [x] A wrong PIN opens nothing; an unlocked note locks itself after the time set, keeping what was typed
- [x] Change the shared PIN: another age program opens every note with the new one, none with the old
- [x] A reminder rings with the window closed, with its buttons
- [x] A reminder arrives in Phosphor Date 0.2.0's editor
- [x] Open as a document: LibreOffice shows text, formatting and photo
- [x] Own window, light look, Trash

Not yet done: on Dennis's own PC with a real sound device (is the reminder's sound heard?),
the Super+Alt+N shortcut, adding photos with the file dialog, dragging list items, a 4K screen,
Fedora.

## 0.1.1: the update check (2027-01-01)

By Claude, in a Rocky 10.3 container. Dennis has not tested this version.

- Tested: all 18 unit tests on Rocky 10.3.
- The check is tested against what PackageKit and dnf really said on Rocky 10.3 and Fedora 45, recorded with Phosphor Local AI 0.21.0: an update waiting, nothing waiting, the service gone, the signing key missing, the repository out of reach.
- The RPM was built without internet, then tested on a clean Rocky 10.3 (2027-01-02): the public version installed from the live repository, updated to this one through PackageKit, started, and removed. The same check code, run there as an ordinary account, said newest, then named this version when it was offered, then newest again. With PackageKit missing it said it couldn't check.
- Not tested: the button clicked in Phosphor Notes's window, on GNOME or on KDE.
