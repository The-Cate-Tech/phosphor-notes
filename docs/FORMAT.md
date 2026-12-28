# The note file

A note is a UTF-8 Markdown file in `~/Documents/Phosphor Notes/`, named after its title.
Archived notes are in `Archive/`, deleted ones in `Trash/`, photos in `attachments/`.

```markdown
---
color: yellow
labels: [Home, Shopping]
pinned: true
reminder: 2026-12-26T09:00 weekly
created: 2026-12-20T18:02:11
changed: 2026-12-27T20:15:40
---
# Grocery list

For **Sunday**
- [ ] Milk
- [x] Bread
![photo](attachments/5d0c1b7a.jpg)
```

- **Header.** All of it is optional; a plain Markdown file opens too. `color` is one of red,
  orange, yellow, green, teal, blue, purple, pink, brown, gray. `reminder` is local time, then
  nothing, `daily`, `weekly`, `monthly` or `yearly`. `title: none` means the first heading
  belongs to the text. Lines Notes doesn't know are kept.
- **Title.** The first line, when it starts with `# `.
- **Text.** `# ` and `## ` headings, `**bold**`, `_italic_` (or `<i>` inside a word),
  `<u>underline</u>`. A backslash before `* _ < # - !` or another backslash means the
  character itself. Other Markdown is shown as typed and never changed.
- **Lists.** Lines starting with `- [ ] ` or `- [x] `.
- **Photos.** Picture lines at the very end of the file.

## A locked note

`RANDOM.md.age` is the same file, encrypted in the [age](https://age-encryption.org/v1) format
with the PIN as passphrase. Without Phosphor Notes: `age -d RANDOM.md.age`.

Its header has one more line, `photo-key: AGE-SECRET-KEY-1…`. The photos are encrypted to that
key as `attachments/NAME.age`: put the line's key in a file and run
`age -d -i KEYFILE NAME.age > photo.jpg`.

## .phosphor-notes/

`index.json` holds your own order, when notes went to Trash, which reminders rang, and for
locked notes the color, pin, reminder time and dates. Deleting it loses only that.
`notes-pin.age` is a random value encrypted with the Phosphor Notes PIN; it's how Notes knows a
PIN is the right one. Deleting it doesn't unlock anything: locked notes keep their PIN.
