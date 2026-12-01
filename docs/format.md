# TheDraw TDF font format

This documents the `.tdf` format as implemented by `tdf` (`src/main.rs`). It is a reference for what the tool reads and how it interprets the bytes — not necessarily a complete or normative spec of the original TheDraw format.

## File layout

A `.tdf` file starts with a 20-byte magic header, followed by one or more font records.

```
offset  size  field
0       20    magic: 13 54 68 65 44 72 61 77 20 46 4F 4E 54 53 20 66 69 6C 65 1A
                     ("\x13TheDraw FONTS file\x1a")
20      ...   font records (up to 34)
```

The file must be at least 233 bytes (`DATA_START`) and must begin with the 20-byte magic, otherwise it is rejected as invalid.

### Font record

Font records are sequential: each record is 213 bytes of header followed by its glyph data block (`blocksize` bytes). The next record starts at `record start + 213 + blocksize`.

```
offset (from record start)  size  field
0                           4     magic: 55 AA 00 FF ("U\xAA\x00\xFF")
4                           1     name length (N)
5                           16    font name (N bytes, null-padded; read up to first NUL)
21                          1     font type (must be 0x02 — ANSI fonts)
22                          1     glyph spacing (blank columns between glyphs)
23                          2     glyph data block size (u16 LE) — bytes from end of header to next record
25                          188   94 glyph offsets (u16 LE), one per character
```

- 94 offsets = 2 bytes each × 94 characters = 188 bytes; header total = 25 + 188 = 213 bytes.
- Offsets are relative to the glyph data start (`record start + 213`).
- A glyph offset of `0xFFFF` means the glyph is missing and is skipped.
- An offset pointing outside the file causes that glyph to be skipped with a warning on stderr (the rest of the font still loads).
- Up to 34 font records are read per file. A record whose magic does not match terminates the scan.
- The record ends at `data_start + blocksize`, where `blocksize` is the value read at offset 23.

### Glyph data

Each glyph is a byte sequence, terminated by a `0x00` byte:

```
byte 0        glyph width (cells per row)
byte 1        max height (ignored by the tool)
then          cells and row separators:
```

The remaining bytes are interpreted as follows, left to right:

- `0x0D` — row separator; starts a new row.
- `0x26` (`&`) followed by `0x0D` or `0x00` — a standalone descender marker: the current row is closed and marked as a descender row. (Descender rows are rendered below the baseline; the glyph's `descender` count is the number of descender rows.)
- otherwise — two bytes: `ch` (glyph byte) and `color`. These are appended to the current row.

The sequence ends at the first `0x00` byte. A trailing partial row (no separator) is kept.

A glyph's rendered height is `lineheight + descender`, where `lineheight` is the number of non-descender rows and `descender` is the number of descender rows.

### Characters

The 94 glyphs correspond to the printable ASCII range, in order:

```
!"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\]^_`abcdefghijklmnopqrstuvwxyz{|}~
```

(`!` through `~`, ASCII 33–126.) Input text is matched byte-by-byte against this set; bytes outside it are skipped.

### Colors

Each cell carries a single color byte:

- low nibble (`color & 0x0F`) — foreground color, 0–15
- high nibble (`(color >> 4) & 0x0F`) — background color, clamped to 0–7

ANSI mode maps foreground 0–7 to the standard palette (30–37) and 8–15 to bright (90–97); backgrounds map to 40–47. mIRC mode maps foregrounds to mIRC color numbers (1,2,3,10,5,6,7,15,14,12,9,11,4,13,8,0) and backgrounds to (1,2,3,10,5,6,7,15).

### Encodings

- **Unicode mode** (default): each glyph byte is mapped through the CP437 table (`src/main.rs`), so block/box-drawing characters render as Unicode.
- **ASCII mode**: glyph bytes are written raw.

### Multi-font files

Some `.tdf` files contain multiple fonts (e.g. `brndamgx.tdf` contains BrainDmgBlu, BrainDmgBrn, BrainDmgCyn, BrainDmgGrn, BrainDmgOrg, BrainDmgPpl, BrainDmgRed, …). The tool selects one font per invocation via `-s`/`--font-select` (index or case-insensitive name), defaulting to the first font (index 0). `--list` shows the index, name, and `*` marker for the selected font.
