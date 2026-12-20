# Phosphor Notes: Architecture

Planned design. Nothing here is built yet; update this file as code lands.

## Stack

Rust + GTK4/libadwaita (GtkSourceView for editing).

## Parts

- **Window** (`phosphor-notes`): GTK4/libadwaita in the Phosphor Modern look.
- **CLI** (`phosphor-notes <command>`): plain text on the same engine. `--selftest`, `--tool-schema`, `--version` always exist.
- **Engine**: the deterministic core. Everything the app knows comes from here, never from a model.
- **Bus** (off by default): JSON lines over `$XDG_RUNTIME_DIR/phosphor-notes.sock`. `phosphor-notes --tool-schema` prints OpenAI-style function definitions so Phosphor or any local model runner can find the tools.

## Where things will live

| What | Where |
|---|---|
| Settings | `~/.config/phosphor-notes/` |
| App data and the change journal | `~/.local/share/phosphor-notes/journal.jsonl` |
| Cache (safe to delete) | `~/.cache/phosphor-notes/` |
| Phosphor bus socket (off by default) | `$XDG_RUNTIME_DIR/phosphor-notes.sock` (mode 0600) |
| Notes folder | `~/Notes/` or `~/Documents/Notes/` (open question) |
| Search index cache (deletable) | `<notes folder>/.phosphor-notes/` |

## Phosphor and local models

- An embedding GGUF builds a local index, stored beside the notes as a cache, deletable at any time.
- A chat model answers questions only from retrieved notes, citing each one. If the notes don't contain the answer, it says so.
- Bus tools: `search`, `ask`, `create`, `append`. Phosphor can file "remember to…" voice requests as notes.
- Fence: Notes writes only inside the notes folder. Phosphor can create and append, but never delete or overwrite.

Planned bus tools: `search`, `ask`, `create`, `append`.

**Fence:** Notes writes only inside the notes folder. Phosphor can create and append, but never delete or overwrite.

The model transport is a loopback llama-server or a running Phosphor, both off by default. Models are user-loaded GGUFs and never bundled.

## Suite connections

- Date (reminders)
- Show (slides from a note)
- Fi (fuzzy matcher)
- Pt (edit notes in the terminal)
- Rewind (backups)
- Phosphor (voice "remember to…")
