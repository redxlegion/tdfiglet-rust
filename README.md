# tdf

`tdf` is a small command-line tool that works like [figlet](https://github.com/mqudsi/figlet), but renders [TheDraw](https://thedraw.net/) TDF ANSI fonts. It takes a font file and some text, then prints big stylized output in the terminal with ANSI or mIRC color support, Unicode or ASCII glyphs, and left/right/center justification.

It ships with 1071 bundled fonts, so it works out of the box — including the common use case of quickly spamming styled text in IRC.

## Features

- Render any bundled TDF font (or your own `.tdf` file) as big ASCII/Unicode art
- Left, right, or center justification, with a configurable screen width
- ANSI 8-color + bright output, or mIRC-style `\x03` codes (`-c a|m`)
- Unicode (CP437) or raw ASCII glyph output (`-e u|a`)
- Font details printing (`-i`), random font selection (`-r`), font listing (`--list`)
- Font selection within a multi-font file by index or name (`-s`)
- Works without any setup: fonts are bundled and resolved relative to the current working directory (or FONT_DIR)

## Installation

Requires a stable Rust toolchain (edition 2021).

```sh
cargo build --release
# binary at target/release/tdf

# or install into ~/.cargo/bin
cargo install --path .
```

No runtime dependencies beyond the Rust standard library.

## Quick start

```sh
# Default font (brndamgx, first font inside it)
tdf "Hello World"

# Pick a font by bundled name
tdf -f brndamgx "Hello World"

# Center, 80-column width, ANSI colors
tdf -j c -w 80 -c a "Hello World"

# mIRC output for IRC
tdf -c m -e a "Hello World"

# Random font
tdf -r "Hello World"

# Font details
tdf -i -f brndamgx "Hello World"

# List fonts inside a file
tdf --list -f brndamgx
```

## Usage

```
usage: tdf [options] input
    -f [font]  Specify font file used (bundled name or path). Default: brndamgx.
    -j l|r|c   Justify left, right, or center.  Default is left.
    -w n       Set screen width.  Default is 80.
    -c a|m     Color format ANSI or mirc.  Default is ANSI.
    -e u|a     Encode as unicode or ASCII.  Default is unicode.
    -i        Print font details.
    -r        Use random font.
    -s [font]      Select a font within the font file (index or name). Default: first font.
    --font-select [font]  Same as -s.
    --list         List the fonts contained in the font file.
    -h        Print usage.
```

### Options

| Option | Values | Default | Description |
| ------ | ------ | ------- | ----------- |
| `-f` | name or path | `brndamgx` | Font file. A bare name (e.g. `brndamgx`) resolves to `<fonts>/<name>.tdf` inside the font directory; a path with `/` is used as-is. Matching is case-insensitive. |
| `-j` | `l` `r` `c` | `l` | Justification: left, right, or center. |
| `-w` | `n` | `80` | Screen width used for right/center justification. |
| `-c` | `a` `m` | `a` | Color output: ANSI (`\x1b[30;40m`-style) or mIRC (`\x03fg,bg`). |
| `-e` | `u` `a` | `u` | Encoding: Unicode (CP437 glyphs) or raw ASCII bytes. |
| `-i` | — | off | Print font details (file, font name, available character set) before rendering. |
| `-r` | — | off | Pick a random `.tdf` from the font directory and render with it. |
| `-s`, `--font-select` | index or name | first font | Select a font inside a multi-font file. Numeric selectors are treated as an index, with a name-match fallback; otherwise exact name match, then partial (unique) name match. Ambiguous partial matches are rejected. |
| `--list` | — | off | List the fonts contained in the font file and exit (with `*` marking the selected font). |
| `-h` | — | — | Print usage and exit 0. |

Multiple `input` arguments are each rendered as separate words (with a blank line between them in ANSI mode).

### Examples

```sh
# Render in a specific font, centered
tdf -f 1911 -j c -w 120 "TheDraw"

# Random font, ASCII encoding for a terminal that lacks Unicode support
tdf -r -e a "Unicode-free"

# mIRC output for pasting into an IRC channel (\x03 color codes, \r\n line endings)
tdf -c m "Welcome"

# Inspect a multi-font file, then pick one of its fonts by index
tdf --list -f brndamgx
tdf -f brndamgx -s 3 "Red"

# Inspect a single font
tdf -i -f 208 "details"
```

## Fonts

- 1071 `.tdf` files are bundled under `fonts/`.
- Font resolution order:
  1. If the `-f` argument contains `/`, it is used as a path.
  2. Otherwise, the font directory is scanned case-insensitively for `<name>.tdf` (or `<name>` if it already ends in `.tdf`).
- The font directory is `./fonts` by default, overridable via the `FONT_DIR` environment variable.
- The default font is `brndamgx`, and the default font *within* a file is the first one (`-s 0`).
- Bundled fonts come from the Roy/SAC TheDraw TDF collection (roysac.com), all free to use.

See [docs/format.md](docs/format.md) for the TDF file format as implemented.

## Exit codes

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 1 | Runtime error (font not found, ambiguous font, font out of range, …) |
| 64 | Usage error (bad option or missing input) — printed to stderr |
| 66 | Font file could not be opened/parsed — printed to stderr |

## Project layout

```
src/main.rs   the whole tool (single file)
fonts/        1071 bundled .tdf font files
PLAN.md       original project brief
docs/         format documentation
```

## How it works

`tdf` parses TheDraw TDF font files (magic `\x13TheDraw FONTS file\x1a`), decodes the glyphs for the printable ASCII range (94 characters, `!` through `~`), and renders each word glyph by glyph with per-cell foreground/background colors.

- **Unicode mode** maps each glyph byte through the CP437 table so box-drawing and block glyphs render as Unicode characters.
- **ASCII mode** writes the raw glyph bytes.
- **ANSI mode** emits `\x1b[<fg>;<bg>m` color sequences and newline-terminated rows.
- **mIRC mode** emits `\x03<fg>,<bg>` color codes and `\r\n`-terminated rows, for pasting into IRC.
- Colors in a glyph are a single byte: low nibble = foreground (0–15), high nibble = background (0–7, clamped). ANSI maps 0–7 to the standard palette and 8–15 to bright; mIRC maps 0–15 to mIRC's color numbers.

## Development

```sh
cargo build          # debug build
cargo test           # (none yet)
cargo run -- "hi"    # run the tool
```

## License

Code: see repository. Bundled fonts: Roy/SAC TheDraw TDF collection, free to use.
