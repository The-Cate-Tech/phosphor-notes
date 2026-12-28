# Phosphor Notes: Architecture

0.1.0 is built. Parts marked 0.2 and 0.3 are planned.

## Stack

Rust + GTK4/libadwaita, in the Phosphor Modern look. The editor is a
GtkTextView with formatting tags that reads and writes Markdown (D19).
GStreamer will record and play voice memos (0.2). Encryption uses the `age` crate (D15).

## Parts

- **Window** (`phosphor-notes`): the board, the note editor, Settings. Notes can
  pop out into their own small windows.
- **Reminders**: the same process, kept in the background while one is waiting and
  started with the session as `phosphor-notes --background` (D51).
- **CLI** (`list`, `find`, `show`, `add`, `todo`): plain text on the same engine, for
  scripts and SSH. Also `--new`, `--selftest` and `--version`; `--tool-schema` comes with the bus.
- **Engine**: reads and writes note files, the index, versions, trash and locks.
  Everything the app knows comes from here, never from a model (D7).
- **Model runner** (0.2, off until Load model): llama.cpp with a GGUF you pick;
  Eject unloads it (D26).
- **Bus** (0.3, off by default): JSON lines over
  `$XDG_RUNTIME_DIR/phosphor-notes.sock`, for Phosphor (D27).

## Files

```
~/Documents/Phosphor Notes/
  Grocery list.md              a plain note
  k3f9q2...md.age              a locked note (random id, encrypted)
  attachments/                 photos and voice memos (locked ones encrypted)
  Archive/
  Trash/                       emptied after 7 days
  .phosphor-notes/             board order, search cache, version history
```

A note file starts with a short header, then the text:

```markdown
---
color: yellow
labels: [Home, Shopping]
pinned: true
reminder: 2026-12-26T09:00 weekly
checked: bottom
---
# Grocery list
- [ ] Milk
- [ ] Eggs
    - [ ] Large, brown
- [x] Bread
```

The exact format: [docs/FORMAT.md](docs/FORMAT.md).

## Source

| File | Does |
|---|---|
| `src/rich.rs` | formatted text to Markdown and back |
| `src/note.rs` | one note and its file format |
| `src/store.rs` | the folder: saving, moving, locking, photos, order |
| `src/lock.rs` | encryption, through `age` |
| `src/find.rs`, `src/remind.rs`, `src/date.rs`, `src/odt.rs` | search, reminder times, Phosphor Date, documents |
| `src/selftest.rs` | `--selftest` |
| `src/app.rs` | the running app: windows, re-locking, notifications |
| `src/board.rs`, `src/editor.rs`, `src/dialogs.rs`, `src/theme.rs` | what you see |

## Locks

- Locking encrypts the note with age's passphrase mode (scrypt), with the Phosphor
  Notes PIN or the note's own PIN, and its photos with a key kept inside it (D47).
- While a locked note is open, its text is in memory only. It re-locks after
  5 minutes by default, or the time chosen in Settings, or when Notes quits (D33).
- Locked notes never reach search, previews, the model or the bus.

## Local model (0.2)

- **Load model** lists GGUFs in a folder you choose; **Eject** unloads.
- While loaded, the model may call Notes' tools: draft a list, suggest a title,
  search by meaning, suggest categories. Each result is a proposal shown before
  anything changes (D6).
- Search by meaning keeps a small index in `.phosphor-notes/`, deletable at any time.

## Phosphor (0.3)

Planned bus tools: `create`, `append`, `check`, `find`, `save`.

**Fence:** Notes writes only inside the notes folder. Phosphor can create and
add, never delete, overwrite or open locked notes. Every change is journaled
with Undo.

## Suite connections

- Doc-Docs: "Open as a document" (D24)
- Files: the shared fuzzy matcher; exported notes shown there
- Date: optional reminder copies (D43)
- Rewind: backs up `~/Documents`, so notes and locks come along
- Phosphor: bus tools (0.3)
