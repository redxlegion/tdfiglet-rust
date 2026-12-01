use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::SystemTime;
use std::process::exit;

const MAGIC: &[u8; 20] = b"\x13TheDraw FONTS file\x1a";
const NUM_CHARS: usize = 94;
const DATA_START: usize = 233;
const DEFAULT_FONT: &str = "brndamgx";

const ANSI_FG: [u8; 16] = [30, 34, 32, 36, 31, 35, 33, 37, 90, 94, 92, 96, 91, 95, 93, 97];
const ANSI_BG: [u8; 8] = [40, 44, 42, 46, 41, 45, 43, 47];
const MIRC_FG: [u8; 16] = [1, 2, 3, 10, 5, 6, 7, 15, 14, 12, 9, 11, 4, 13, 8, 0];
const MIRC_BG: [u8; 8] = [1, 2, 3, 10, 5, 6, 7, 15];

const CHARLIST: &str = concat!("!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNO",
    "PQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~");

#[derive(Clone, Copy)]
struct Cell {
    ch: u8,
    color: u8,
}

struct Glyph {
    width: usize,
    lineheight: usize,
    descender: usize,
    rows: Vec<Vec<Option<Cell>>>,
}

struct Font {
    name: String,
    spacing: usize,
    glyphs: [Option<Glyph>; NUM_CHARS],
}

static CP437: [char; 256] = [
    '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}',
    '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}', '\u{0020}',
    '\u{0020}', '\u{0021}', '\u{0022}', '\u{0023}', '\u{0024}', '\u{0025}', '\u{0026}', '\u{0027}', '\u{0028}', '\u{0029}', '\u{002a}', '\u{002b}', '\u{002c}', '\u{002d}', '\u{002e}', '\u{002f}',
    '\u{0030}', '\u{0031}', '\u{0032}', '\u{0033}', '\u{0034}', '\u{0035}', '\u{0036}', '\u{0037}', '\u{0038}', '\u{0039}', '\u{003a}', '\u{003b}', '\u{003c}', '\u{003d}', '\u{003e}', '\u{003f}',
    '\u{0040}', '\u{0041}', '\u{0042}', '\u{0043}', '\u{0044}', '\u{0045}', '\u{0046}', '\u{0047}', '\u{0048}', '\u{0049}', '\u{004a}', '\u{004b}', '\u{004c}', '\u{004d}', '\u{004e}', '\u{004f}',
    '\u{0050}', '\u{0051}', '\u{0052}', '\u{0053}', '\u{0054}', '\u{0055}', '\u{0056}', '\u{0057}', '\u{0058}', '\u{0059}', '\u{005a}', '\u{005b}', '\u{005c}', '\u{005d}', '\u{005e}', '\u{005f}',
    '\u{0060}', '\u{0061}', '\u{0062}', '\u{0063}', '\u{0064}', '\u{0065}', '\u{0066}', '\u{0067}', '\u{0068}', '\u{0069}', '\u{006a}', '\u{006b}', '\u{006c}', '\u{006d}', '\u{006e}', '\u{006f}',
    '\u{0070}', '\u{0071}', '\u{0072}', '\u{0073}', '\u{0074}', '\u{0075}', '\u{0076}', '\u{0077}', '\u{0078}', '\u{0079}', '\u{007a}', '\u{007b}', '\u{007c}', '\u{007d}', '\u{007e}', '\u{0020}',
    '\u{00c7}', '\u{00fc}', '\u{00e9}', '\u{00e2}', '\u{00e4}', '\u{00e0}', '\u{00e5}', '\u{00e7}', '\u{00ea}', '\u{00eb}', '\u{00e8}', '\u{00ef}', '\u{00ee}', '\u{00ec}', '\u{00c4}', '\u{00c5}',
    '\u{00c9}', '\u{00e6}', '\u{00c6}', '\u{00f4}', '\u{00f6}', '\u{00f2}', '\u{00fb}', '\u{00f9}', '\u{00ff}', '\u{00d6}', '\u{00dc}', '\u{00a2}', '\u{00a3}', '\u{00a5}', '\u{20a7}', '\u{0192}',
    '\u{00e1}', '\u{00ed}', '\u{00f3}', '\u{00fa}', '\u{00f1}', '\u{00d1}', '\u{00aa}', '\u{00ba}', '\u{00bf}', '\u{2310}', '\u{00ac}', '\u{00bd}', '\u{00bc}', '\u{00a1}', '\u{00ab}', '\u{00bb}',
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}', '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255d}', '\u{255c}', '\u{255b}', '\u{2510}',
    '\u{2514}', '\u{2534}', '\u{252c}', '\u{251c}', '\u{2500}', '\u{253c}', '\u{255e}', '\u{255f}', '\u{255a}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256c}', '\u{2567}',
    '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}', '\u{2558}', '\u{2552}', '\u{2553}', '\u{256b}', '\u{256a}', '\u{2518}', '\u{250c}', '\u{2588}', '\u{2584}', '\u{258c}', '\u{2590}', '\u{2580}',
    '\u{03b1}', '\u{00df}', '\u{0393}', '\u{03c0}', '\u{03a3}', '\u{03c3}', '\u{00b5}', '\u{03c4}', '\u{03a6}', '\u{0398}', '\u{03a9}', '\u{03b4}', '\u{221e}', '\u{03c6}', '\u{03b5}', '\u{2229}',
    '\u{2261}', '\u{00b1}', '\u{2265}', '\u{2264}', '\u{2320}', '\u{2321}', '\u{00f7}', '\u{2248}', '\u{00b0}', '\u{2219}', '\u{00b7}', '\u{221a}', '\u{207f}', '\u{00b2}', '\u{25a0}', '\u{00a0}',
];

fn usage(stdout: bool) -> ! {
    let mut out: Box<dyn Write> = if stdout {
        Box::new(std::io::stdout())
    } else {
        Box::new(std::io::stderr())
    };
    let _ = writeln!(out, "usage: tdf [options] input");
    let _ = writeln!(out, "    -f [font]  Specify font file used (bundled name or path). Default: brndamgx.");
    let _ = writeln!(out, "    -j l|r|c   Justify left, right, or center.  Default is left.");
    let _ = writeln!(out, "    -w n       Set screen width.  Default is 80.");
    let _ = writeln!(out, "    -c a|m     Color format ANSI or mirc.  Default is ANSI.");
    let _ = writeln!(out, "    -e u|a     Encode as unicode or ASCII.  Default is unicode.");
    let _ = writeln!(out, "    -i        Print font details.");
    let _ = writeln!(out, "    -r        Use random font.");
    let _ = writeln!(out, "    -s [font]      Select a font within the font file (index or name). Default: first font.");
    let _ = writeln!(out, "    --font-select [font]  Same as -s.");
    let _ = writeln!(out, "    --list         List the fonts contained in the font file.");
    let _ = writeln!(out, "    -h        Print usage.");
    exit(if stdout { 0 } else { 64 });
}

struct Xorshift64Star {
    state: u64,
}

impl Xorshift64Star {
    fn new(seed: u64) -> Self {
        Xorshift64Star { state: seed.max(1) }
    }
    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
}

fn parse_glyph(g: &[u8]) -> Glyph {
    let width = g[0] as usize;
    // byte 1 (max height) is ignored
    let mut rows: Vec<Vec<Option<Cell>>> = Vec::new();
    let mut desc: Vec<bool> = Vec::new(); // descender flag per row
    let mut row: Vec<Option<Cell>> = Vec::new();
    let mut p = 2;
    while p < g.len() && g[p] != 0x00 {
        if g[p] == 0x0d {
            rows.push(std::mem::take(&mut row));
            desc.push(false);
            p += 1;
            continue;
        }
        if g[p] == 0x26 && p + 1 < g.len() && (g[p + 1] == 0x0d || g[p + 1] == 0x00) {
            // standalone & marker: descender line
            rows.push(std::mem::take(&mut row));
            desc.push(true);
            p += 1;
            if p < g.len() && g[p] == 0x0d { p += 1; }
            continue;
        }
        if p + 1 >= g.len() { break; }
        let ch = g[p];
        let color = g[p + 1];
        p += 2;
        row.push(Some(Cell { ch, color }));
    }
    if !row.is_empty() {
        rows.push(row);
        desc.push(false);
    }
    let mut lineheight = 0;
    let mut descender = 0;
    for d in &desc {
        if *d { descender += 1; } else { lineheight += 1; }
    }
    Glyph { width, lineheight, descender, rows }
}

fn load_font_file(path: &str) -> Result<Vec<Font>, String> {
    let data = fs::read(path).map_err(|_| format!("Error: unable to open {}", path))?;
    if data.len() < DATA_START || &data[0..20] != MAGIC {
        return Err(format!("Invalid font file: {}", path));
    }
    let mut fonts: Vec<Font> = Vec::new();
    let mut hdr = 20;
    while fonts.len() < 34 {
        if hdr + 25 > data.len() || data[hdr..hdr + 4] != [0x55, 0xaa, 0x00, 0xff] {
            break;
        }
        let namelen = data[hdr + 4] as usize;
        let name_end = (hdr + 5 + namelen).min(data.len());
        let name = String::from_utf8_lossy(&data[hdr + 5..name_end])
            .split('\0').next().unwrap_or("").to_string();
        let fonttype = data[hdr + 21];
        if fonttype != 0x02 {
            return Err(format!("Unsupported font type {} in {}", fonttype, path));
        }
        let spacing = data[hdr + 22] as usize;
        let blocksize = u16::from_le_bytes([data[hdr + 23], data[hdr + 24]]) as usize;
        let mut offsets = [0u16; NUM_CHARS];
        for i in 0..NUM_CHARS {
            let o = hdr + 25 + i * 2;
            if o + 2 > data.len() {
                return Err(format!("Invalid font file: {}", path));
            }
            offsets[i] = u16::from_le_bytes([data[o], data[o + 1]]);
        }
        let data_start = hdr + 213;
        let mut glyphs: [Option<Glyph>; NUM_CHARS] = std::array::from_fn(|_| None);
        for i in 0..NUM_CHARS {
            if offsets[i] == 0xffff {
                continue;
            }
            let off = data_start + offsets[i] as usize;
            if off + 2 > data.len() {
                eprintln!("skipping {}: out of range", CHARLIST.as_bytes()[i] as char);
                continue;
            }
            let glyph = parse_glyph(&data[off..]);
            glyphs[i] = Some(glyph);
        }
        fonts.push(Font { name, spacing, glyphs });
        hdr = data_start + blocksize;
    }
    if fonts.is_empty() {
        return Err(format!("No fonts in {}", path));
    }
    Ok(fonts)
}

fn select_font(fonts: &[Font], sel: Option<&str>) -> Result<usize, String> {
    let sel = match sel {
        None => return Ok(0),
        Some(s) => s,
    };
    if let Ok(idx) = sel.parse::<usize>() {
        if idx < fonts.len() {
            return Ok(idx);
        }
        // a numeric-looking name may exist (e.g. "1911"); fall back to name matching
        if !fonts.iter().any(|f| f.name.to_lowercase() == sel.to_lowercase()) {
            return Err(format!("Error: font index {} out of range (file has {} fonts)", idx, fonts.len()));
        }
    }
    let lower = sel.to_lowercase();
    let exact: Vec<usize> = fonts.iter().enumerate()
        .filter(|(_, f)| f.name.to_lowercase() == lower)
        .map(|(i, _)| i).collect();
    if exact.len() == 1 {
        return Ok(exact[0]);
    }
    let partial: Vec<usize> = fonts.iter().enumerate()
        .filter(|(_, f)| f.name.to_lowercase().contains(&lower))
        .map(|(i, _)| i).collect();
    if partial.len() == 1 {
        return Ok(partial[0]);
    }
    if partial.len() > 1 {
        let names: Vec<&str> = partial.iter().map(|&i| fonts[i].name.as_str()).collect();
        return Err(format!("Error: font '{}' is ambiguous ({}), use an index", sel, names.join(", ")));
    }
    Err(format!("Error: font '{}' not found in file ({} fonts; use --list to see them)", sel, fonts.len()))
}

fn char_index(c: u8) -> Option<usize> {
    if c < 33 || c > 126 {
        return None;
    }
    let idx = (c - 33) as usize;
    if idx >= NUM_CHARS { return None; }
    if CHARLIST.as_bytes()[idx] != c { return None; }
    Some(idx)
}

fn color_fg_bg(color: u8) -> (u8, u8) {
    let fg = color & 0x0f;
    let bg = (color >> 4) & 0x0f;
    (fg, bg.min(7))
}

fn print_color(out: &mut impl Write, color: u8, mirc: bool) {
    let (fg, bg) = color_fg_bg(color);
    if mirc {
        let _ = write!(out, "\x03{},{}", MIRC_FG[fg as usize], MIRC_BG[bg as usize]);
    } else {
        let _ = write!(out, "\x1b[{};{}m", ANSI_FG[fg as usize], ANSI_BG[bg as usize]);
    }
}

fn print_reset(out: &mut impl Write, mirc: bool) {
    if mirc {
        let _ = write!(out, "\x03");
    } else {
        let _ = write!(out, "\x1b[0m");
    }
}

fn emit_cell(out: &mut impl Write, ch: u8, unicode: bool) {
    if unicode {
        let c = CP437[ch as usize];
        let _ = write!(out, "{}", c);
    } else {
        let _ = out.write_all(&[ch]);
    }
}

fn render_word(out: &mut impl Write, word: &str, font: &Font, justify: usize, width: usize, mirc: bool, unicode: bool) {
    let mut glyphs: Vec<&Glyph> = Vec::new();
    for b in word.bytes() {
        if let Some(idx) = char_index(b) {
            if let Some(g) = &font.glyphs[idx] {
                glyphs.push(g);
            }
        }
    }
    if glyphs.is_empty() {
        return;
    }
    let linewidth: usize = glyphs.iter().map(|g| g.width).sum::<usize>()
        + font.spacing * (glyphs.len() - 1);
    let total_rows = glyphs.iter().map(|g| g.lineheight + g.descender).max().unwrap_or(0);
    let padding = match justify {
        1 => width.saturating_sub(linewidth),
        2 => width.saturating_sub(linewidth) / 2,
        _ => 0,
    };
    for r in 0..total_rows {
        for _ in 0..padding {
            let _ = write!(out, " ");
        }
        for (gi, g) in glyphs.iter().enumerate() {
            if r < g.lineheight + g.descender {
                print_row(out, &g.rows[r], g.width, mirc, unicode);
            } else {
                for _ in 0..g.width {
                    let _ = write!(out, " ");
                }
            }
            if gi + 1 < glyphs.len() {
                for _ in 0..font.spacing {
                    let _ = write!(out, " ");
                }
            }
        }
        print_reset(out, mirc);
        if mirc {
            let _ = write!(out, "\r\n");
        } else {
            let _ = write!(out, "\n");
        }
    }
}

fn print_row(out: &mut impl Write, row: &Vec<Option<Cell>>, width: usize, mirc: bool, unicode: bool) {
    let mut last_color: Option<u8> = None;
    for col in 0..width {
        let cell = row.get(col).cloned().flatten();
        let (ch, color) = match cell {
            Some(c) => (c.ch, c.color),
            None => (b' ', 0),
        };
        if last_color != Some(color) {
            if last_color.is_some() {
                print_reset(out, mirc);
            }
            print_color(out, color, mirc);
            last_color = Some(color);
        }
        emit_cell(out, ch, unicode);
    }
    if last_color.is_some() {
        print_reset(out, mirc);
    }
}

fn random_font(font_dir: &str) -> Result<String, String> {
    let mut entries: Vec<String> = Vec::new();
    let read = fs::read_dir(font_dir).map_err(|_| format!("Error: unable to read {}", font_dir))?;
    for e in read {
        let e = e.map_err(|_| format!("Error: unable to read {}", font_dir))?;
        let name = e.file_name().to_string_lossy().to_string();
        if name.to_lowercase().ends_with(".tdf") {
            entries.push(name);
        }
    }
    if entries.is_empty() {
        return Err(format!("Error: no .tdf fonts in {}", font_dir));
    }
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
    let seed = now.as_nanos() as u64;
    let mut rng = Xorshift64Star::new(seed);
    let idx = (rng.next() % entries.len() as u64) as usize;
    let path = Path::new(font_dir).join(&entries[idx]);
    Ok(path.to_string_lossy().to_string())
}

fn resolve_font(font_dir: &str, arg: &str) -> Result<String, String> {
    let target = if arg.contains('.') {
        arg.to_lowercase()
    } else {
        format!("{}.tdf", arg.to_lowercase())
    };
    let read = fs::read_dir(font_dir).map_err(|_| format!("Error: unable to read {}", font_dir))?;
    let mut matches: Vec<String> = Vec::new();
    for e in read {
        let e = e.map_err(|_| format!("Error: unable to read {}", font_dir))?;
        let name = e.file_name().to_string_lossy().to_string();
        if name.to_lowercase() == target {
            matches.push(name);
        }
    }
    if matches.len() == 1 {
        return Ok(Path::new(font_dir).join(&matches[0]).to_string_lossy().to_string());
    }
    if matches.len() > 1 {
        return Err(format!("Error: font '{}' is ambiguous ({})", arg, matches.join(", ")));
    }
    // no case-insensitive match: keep the conventional path so the load error reports it
    let fallback = if arg.contains('.') { arg.to_string() } else { format!("{}.tdf", arg) };
    Ok(Path::new(font_dir).join(fallback).to_string_lossy().to_string())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut font_arg: Option<String> = None;
    let mut justify: usize = 0; // 0=left, 1=right, 2=center
    let mut width: usize = 80;
    let mut mirc: bool = false;
    let mut unicode: bool = true;
    let mut info: bool = false;
    let mut random: bool = false;
    let mut list: bool = false;
    let mut font_select: Option<String> = None;
    let mut inputs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--list" {
            list = true;
            i += 1;
        } else if a == "-s" {
            if i + 1 >= args.len() {
                usage(false);
            }
            font_select = Some(args[i + 1].clone());
            i += 2;
        } else if a == "--font-select" {
            if i + 1 >= args.len() {
                usage(false);
            }
            font_select = Some(args[i + 1].clone());
            i += 2;
        } else if let Some(v) = a.strip_prefix("--font-select=") {
            if v.is_empty() {
                usage(false);
            }
            font_select = Some(v.to_string());
            i += 1;
        } else if a == "-h" {
            usage(true);
        } else if a == "-i" {
            info = true;
            i += 1;
        } else if a == "-r" {
            random = true;
            i += 1;
        } else if a == "-f" {
            if i + 1 >= args.len() {
                usage(false);
            }
            font_arg = Some(args[i + 1].clone());
            i += 2;
        } else if a == "-j" {
            if i + 1 >= args.len() {
                usage(false);
            }
            match args[i + 1].as_str() {
                "l" => justify = 0,
                "r" => justify = 1,
                "c" => justify = 2,
                _ => usage(false),
            }
            i += 2;
        } else if a == "-w" {
            if i + 1 >= args.len() {
                usage(false);
            }
            width = args[i + 1].parse().unwrap_or_else(|_| usage(false));
            i += 2;
        } else if a == "-c" {
            if i + 1 >= args.len() {
                usage(false);
            }
            match args[i + 1].as_str() {
                "a" => mirc = false,
                "m" => mirc = true,
                _ => usage(false),
            }
            i += 2;
        } else if a == "-e" {
            if i + 1 >= args.len() {
                usage(false);
            }
            match args[i + 1].as_str() {
                "u" => unicode = true,
                "a" => unicode = false,
                _ => usage(false),
            }
            i += 2;
        } else if a.starts_with("-") && a != "-" {
            usage(false);
        } else {
            inputs.push(a.clone());
            i += 1;
        }
    }
    if !list && inputs.is_empty() {
        usage(false);
    }
    let font_dir = env::var("FONT_DIR").unwrap_or_else(|_| "fonts".to_string());
    let font_path = if random {
        match random_font(&font_dir) {
            Ok(p) => p,
            Err(msg) => {
                eprintln!("{}", msg);
                exit(1);
            }
        }
    } else {
        let arg = font_arg.unwrap_or_else(|| DEFAULT_FONT.to_string());
        if arg.contains('/') {
            arg
        } else {
            match resolve_font(&font_dir, &arg) {
                Ok(p) => p,
                Err(msg) => {
                    eprintln!("{}", msg);
                    exit(1);
                }
            }
        }
    };
    let fonts = match load_font_file(&font_path) {
        Ok(f) => f,
        Err(msg) => {
            eprintln!("{}", msg);
            exit(66);
        }
    };
    if list {
        let mut out = std::io::stdout();
        let _ = writeln!(out, "file: {}", font_path);
        let selected = font_select.as_deref().and_then(|s| select_font(&fonts, Some(s)).ok());
        for (idx, f) in fonts.iter().enumerate() {
            let marker = if selected == Some(idx) { " *" } else { "" };
            let _ = writeln!(out, "  {}: {}{}", idx, f.name, marker);
        }
        exit(0);
    }
    let font_idx = match select_font(&fonts, font_select.as_deref()) {
        Ok(i) => i,
        Err(msg) => {
            eprintln!("{}", msg);
            exit(1);
        }
    };
    let font = &fonts[font_idx];
    if info {
        let mut out = std::io::stdout();
        let _ = writeln!(out, "file: {}", font_path);
        let _ = writeln!(out, "font: {}", font.name);
        let mut chars: Vec<char> = Vec::new();
        for i in 0..NUM_CHARS {
            if font.glyphs[i].is_some() {
                chars.push(CHARLIST.as_bytes()[i] as char);
            }
        }
        let _ = writeln!(out, "char list: {}", chars.iter().collect::<String>());
    }
    let mut out = std::io::stdout();
    if !mirc {
        let _ = writeln!(out);
    }
    for word in &inputs {
        render_word(&mut out, word, font, justify, width, mirc, unicode);
        if !mirc {
            let _ = writeln!(out);
        }
    }
}
