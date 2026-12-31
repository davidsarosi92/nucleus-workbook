// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What our looks and those of an Excel file are to each other: colours and
//! number formats. Written after the public standard, ECMA-376.

use workbook_book::{Kind, Style};

/// The colours of the palette in their light form, as the window paints them
/// (`app/lib/src/looks.dart`; a test holds them together): behind, and as letters.
pub const PALETTE: [(&str, u32, u32); 10] = [
    ("gray", 0xe3_e5e8, 0x5b_626b),
    ("brown", 0xef_e2d6, 0x7a_4a20),
    ("red", 0xfb_d9d6, 0xb3_261e),
    ("orange", 0xff_e0c2, 0xa8_4a00),
    ("yellow", 0xff_f1b0, 0x7a_5f00),
    ("green", 0xd3_efd3, 0x1e_6b2b),
    ("teal", 0xcd_eeed, 0x00_686a),
    ("blue", 0xd6_e6fb, 0x1a_5fb4),
    ("purple", 0xe7_dcf8, 0x6b_3fa8),
    ("pink", 0xfb_d8e8, 0xa6_215f),
];

/// A colour's number.
pub fn to_rgb(name: &str, behind: bool) -> Option<u32> {
    if let Some(p) = PALETTE.iter().find(|p| p.0 == name) {
        return Some(if behind { p.1 } else { p.2 });
    }
    u32::from_str_radix(name.strip_prefix('#')?, 16).ok()
}

/// Its name in the palette, or `#rrggbb`.
pub fn of_rgb(rgb: u32, behind: bool) -> String {
    let there = PALETTE.iter().find(|p| if behind { p.1 == rgb } else { p.2 == rgb });
    there.map_or_else(|| format!("#{rgb:06x}"), |p| p.0.into())
}

/// The colours that files name by a number, from the 8th: the first 8 again.
pub const INDEXED: [u32; 56] = [
    0x000000, 0xffffff, 0xff0000, 0x00ff00, 0x0000ff, 0xffff00, 0xff00ff, 0x00ffff, 0x800000, 0x008000,
    0x000080, 0x808000, 0x800080, 0x008080, 0xc0c0c0, 0x808080, 0x9999ff, 0x993366, 0xffffcc, 0xccffff,
    0x660066, 0xff8080, 0x0066cc, 0xccccff, 0x000080, 0xff00ff, 0xffff00, 0x00ffff, 0x800080, 0x800000,
    0x008080, 0x0000ff, 0x00ccff, 0xccffff, 0xccffcc, 0xffff99, 0x99ccff, 0xff99cc, 0xcc99ff, 0xffcc99,
    0x3366ff, 0x33cccc, 0x99cc00, 0xffcc00, 0xff9900, 0xff6600, 0x666699, 0x969696, 0x003366, 0x339966,
    0x003300, 0x333300, 0x993300, 0x993366, 0x333399, 0x333333,
];

/// Lighter (to 1) or darker (to -1).
pub fn tinted(rgb: u32, tint: f64) -> u32 {
    // In hue, lightness and saturation only the lightness moves; between the
    // largest and smallest part that is the same as moving each towards an end.
    let part = |s: u32| f64::from(rgb >> s & 0xff) / 255.0;
    let (r, g, b) = (part(16), part(8), part(0));
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let light = (high + low) / 2.0;
    let to = if tint < 0.0 { light * (1.0 + tint) } else { light * (1.0 - tint) + tint };
    let room = |l: f64| 1.0 - (2.0 * l - 1.0).abs();
    let scale = if room(light) == 0.0 { 0.0 } else { room(to) / room(light) };
    let moved = |v: f64| (((v - light) * scale + to).clamp(0.0, 1.0) * 255.0).round() as u32;
    moved(r) << 16 | moved(g) << 8 | moved(b)
}

/// What a number format makes of a number.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// What the number is.
    pub is: Is,
    /// The looks it stands for.
    pub looks: Vec<(&'static str, String)>,
}

/// What the numbers under a format are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Is {
    /// Numbers.
    #[default]
    Number,
    /// Days, and times of days.
    Moment,
    /// A time of a day.
    Time,
    /// A length of time.
    Span,
}

/// The formats a file names only by number.
pub fn built_in(n: u32) -> &'static str {
    match n {
        1 => "0",
        2 => "0.00",
        3 | 37 | 38 | 41 | 42 => "#,##0",
        4 | 39 | 40 | 43 | 44 => "#,##0.00",
        9 => "0%",
        10 => "0.00%",
        14..=17 | 27..=31 | 36 | 50..=54 | 57 | 58 => "yyyy-mm-dd",
        18..=21 | 32..=35 | 55 | 56 => "h:mm",
        22 => "yyyy-mm-dd h:mm",
        45..=47 => "[h]:mm:ss",
        _ => "",
    }
}

/// Reads a number format.
pub fn shape(code: &str) -> Shape {
    // The first section is for numbers above zero.
    let (mut marks, mut before, mut after) = (String::new(), String::new(), String::new());
    let (mut elapsed, mut long) = (false, false);
    let mut chars = code.chars();
    fn literal<'a>(marks: &str, before: &'a mut String, after: &'a mut String) -> &'a mut String {
        if marks.contains(['0', '#']) { after } else { before }
    }
    while let Some(c) = chars.next() {
        match c {
            ';' => break,
            '"' => {
                let t: String = chars.by_ref().take_while(|c| *c != '"').collect();
                literal(&marks, &mut before, &mut after).push_str(&t);
            }
            '\\' => literal(&marks, &mut before, &mut after).extend(chars.next()),
            '_' | '*' => drop(chars.next()),
            '[' => {
                let t: String = chars.by_ref().take_while(|c| *c != ']').collect();
                if let Some(t) = t.strip_prefix('$') {
                    let (sign, place) = t.split_once('-').unwrap_or((t, ""));
                    literal(&marks, &mut before, &mut after).push_str(sign);
                    long |= place.eq_ignore_ascii_case("F800");
                } else if !t.is_empty() && t.chars().all(|c| matches!(c, 'h' | 'H' | 'm' | 'M' | 's' | 'S')) {
                    elapsed = true;
                    marks.push('h');
                }
            }
            '$' | '€' | '£' => literal(&marks, &mut before, &mut after).push(c),
            _ => marks.push(c.to_ascii_lowercase()),
        }
    }
    if marks.contains("general") {
        return Shape::default();
    }
    let has = |c: char| marks.contains(c);
    if elapsed {
        return Shape { is: Is::Span, ..Shape::default() };
    }
    if !has('0') && !has('#') && (has('y') || has('d') || has('h') || has('s') || has('m')) {
        let day = has('y') || has('d') || marks.contains("mmm") || !(has('h') || has('s'));
        let how = match () {
            () if !day => None,
            () if long || marks.contains("dddd") => Some("weekday"),
            () if !has('d') && has('y') && has('m') => Some("month"),
            () if marks.contains("mmm") && has('d') => Some("long"),
            () => None,
        };
        let looks = how.map(|h| ("dates", h.to_string())).into_iter().collect();
        return Shape { is: if day { Is::Moment } else { Is::Time }, looks };
    }
    if !has('0') && !has('#') || has('/') || has('?') && !has('0') || has('e') {
        return Shape::default();
    }
    let mut looks = vec![];
    let (whole, part) = marks.split_once('.').unwrap_or((&marks, ""));
    // `0.##`: as many as there are.
    let (always, maybe) = (part.matches('0').count(), part.matches(['#', '?']).count());
    if maybe == 0 {
        looks.push(("decimals", always.min(15).to_string()));
    }
    if whole.trim_end_matches(|c: char| !matches!(c, '0' | '#' | ',')).trim_end_matches(',').contains(',') {
        looks.push(("grouped", "true".into()));
    }
    let (before, after) = (before.trim(), after.trim());
    let unit = if has('%') {
        "%"
    } else if !after.is_empty() {
        after
    } else {
        before
    };
    if !unit.is_empty() && unit.chars().count() <= 8 && (before.is_empty() || after.is_empty()) {
        looks.push(("unit", unit.into()));
    }
    Shape { is: Is::Number, looks }
}

/// The format under which Excel shows a value as we do.
pub fn format(kind: Kind, value: Option<&str>, style: &Style, hungarian: bool) -> Option<String> {
    match kind {
        Kind::Number => {
            let own = ["decimals", "grouped", "unit"].iter().any(|p| style.get(p).is_some());
            if !own {
                return None;
            }
            let unit = style.get("unit").unwrap_or_default();
            let there = value.and_then(|v| v.split_once('.')).map_or(0, |(_, p)| p.len());
            let there = if unit == "%" { there.saturating_sub(2) } else { there };
            let n = style.get("decimals").and_then(|d| d.parse().ok()).unwrap_or(there.min(15));
            let mut f = String::from(if style.get("grouped") == Some("true") { "#,##0" } else { "0" });
            if n > 0 {
                f.push('.');
                f.extend(std::iter::repeat_n('0', n));
            }
            Some(match unit {
                "" => f,
                "%" => f + "%",
                "$" | "€" | "£" if !hungarian => format!("[${unit}]{f}"),
                _ => format!("{f} \"{}\"", unit.replace('"', "")),
            })
        }
        Kind::Date | Kind::Moment => {
            let day = match (style.get("dates"), hungarian) {
                (Some("long"), true) => "yyyy. mmmm d.",
                (Some("long"), false) => "mmmm d, yyyy",
                (Some("weekday"), true) => "yyyy. mmmm d., dddd",
                (Some("weekday"), false) => "dddd, mmmm d, yyyy",
                (Some("month"), true) => "yyyy. mmmm",
                (Some("month"), false) => "mmmm yyyy",
                (_, true) => "yyyy. mm. dd.",
                (_, false) => "yyyy-mm-dd",
            };
            let time =
                if kind == Kind::Moment && style.get("dates") != Some("month") { " hh:mm:ss" } else { "" };
            Some(format!("{day}{time}"))
        }
        // What is a text stays one, even if it looks like a number.
        Kind::Text | Kind::Choice => {
            let like = |v: &str| v.starts_with(|c: char| c.is_ascii_digit() || "=+-@".contains(c));
            value.is_some_and(like).then(|| "@".into())
        }
        Kind::Truth => None,
        Kind::Free => {
            let (kind, v) = kind.of(value?);
            format(kind, Some(v), style, hungarian)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_is_the_windows() {
        let dart = include_str!("../../../app/lib/src/looks.dart");
        for (name, behind, letters) in PALETTE {
            let line = format!("'{name}': (Color(0xff{behind:06x}), Color(0xff{letters:06x}),");
            assert!(dart.contains(&line), "{line}");
            assert_eq!(of_rgb(behind, true), name);
            assert_eq!(to_rgb(name, false), Some(letters));
        }
    }

    #[test]
    fn number_formats_are_read() {
        let of = |code: &str| {
            let s = shape(code);
            (s.is, s.looks.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "))
        };
        for (code, is, looks) in [
            ("General", Is::Number, ""),
            ("0", Is::Number, "decimals=0"),
            ("#,##0.00", Is::Number, "decimals=2 grouped=true"),
            ("0.0%", Is::Number, "decimals=1 unit=%"),
            ("#,##0\\ \"Ft\"", Is::Number, "decimals=0 grouped=true unit=Ft"),
            ("#,##0.00\\ [$€-40E];[Red]\\-#,##0.00", Is::Number, "decimals=2 grouped=true unit=€"),
            (
                "_-[$$-409]* #,##0.00_ ;_-[$$-409]* \\-#,##0.00\\ ",
                Is::Number,
                "decimals=2 grouped=true unit=$",
            ),
            ("0.##", Is::Number, ""),
            ("0,,\"M\"", Is::Number, "decimals=0 unit=M"),
            ("0.00E+00", Is::Number, ""),
            ("# ?/?", Is::Number, ""),
            ("@", Is::Number, ""),
            ("yyyy\\-mm\\-dd", Is::Moment, ""),
            ("[$-40E]yyyy/\\ m/\\ d\\.;@", Is::Moment, ""),
            ("[$-F800]dddd\\,\\ mmmm\\ dd\\,\\ yyyy", Is::Moment, "dates=weekday"),
            ("yyyy. mmmm d.", Is::Moment, "dates=long"),
            ("mmmm yyyy", Is::Moment, "dates=month"),
            ("h:mm AM/PM", Is::Time, ""),
            ("[h]:mm:ss", Is::Span, ""),
            ("mm:ss", Is::Time, ""),
            ("m/d/yy h:mm", Is::Moment, ""),
        ] {
            assert_eq!(of(code), (is, looks.to_string()), "{code}");
        }
    }

    #[test]
    fn tints() {
        assert_eq!(tinted(0x000000, 0.5), 0x808080);
        assert_eq!(tinted(0xffffff, -0.25), 0xbfbfbf);
        assert_eq!(tinted(0x4472c4, 0.8), 0xdae3f3);
        assert_eq!(tinted(0x4472c4, 0.0), 0x4472c4);
    }
}
