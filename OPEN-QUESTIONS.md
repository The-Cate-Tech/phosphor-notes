# Phosphor Notes: Open questions

Answer these before code. Each answer moves into [DECISIONS.md](DECISIONS.md)
as a new numbered entry, and is deleted here. Answered so far: notes folder
(D13), release split (D32), re-lock time (D33), shortest PIN (D34), sharing (D36).

1. **Reminders (D21).** Notes' own notifications only, or also add them to
   Phosphor Date and/or GNOME Calendar?
2. **"Open as a document" (D24).** Which file type does Doc-Docs use, and
   until it ships, should the button save `.odt`, `.md` or `.html`?
3. **Transcription model (D25).** Bundle a small speech model (bigger download,
   works offline from the start), or download it on first use (asked first; one
   network request)?
4. **Google Keep import.** Read a Google Takeout export of Keep notes: in 0.1,
   later, or not at all?
5. **Phone and PC together.** When the Android version comes, how do notes
   reach both? Syncthing on the folder, Phosphor Link, or each device separate?
6. **Finding a first model (0.2).** Load model needs a GGUF. Should Notes
   suggest one small recommended model (with a link, or an opt-in download), or
   only ever open a folder?
