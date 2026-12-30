// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Texts in the order of a dictionary, and found whatever their accents.
//!
//! In Hungarian `cs`, `gy`, `sz` and the like are letters of their own, `ö`
//! comes after `o`, and `á` differs from `a` only where all else is the same.
//! Whether `község` has a `zs` in it is not known here: it is taken as one.

use crate::typed::Language;

/// By what two texts are compared: first their letters, then the accents,
/// then the capitals.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key(Vec<u32>, Vec<u8>, Vec<u8>);

/// The letters of more than one sign, the longest first, by their first one.
const TOGETHER: [&str; 9] = ["dzs", "cs", "dz", "gy", "ly", "ny", "sz", "ty", "zs"];

/// A small letter without its accent, and which accent that was.
fn bare(c: char) -> (char, u8) {
    let of = |base, all: &str| all.chars().position(|a| a == c).map(|i| (base, i as u8 + 1));
    of('a', "áàâäãåāăą")
        .or_else(|| of('e', "éèêëēĕėęě"))
        .or_else(|| of('i', "íìîïĩīĭįı"))
        .or_else(|| of('o', "óòôöõőōŏø"))
        .or_else(|| of('u', "úùûüũűūŭůų"))
        .or_else(|| of('c', "çćĉċč"))
        .or_else(|| of('d', "ďđ"))
        .or_else(|| of('g', "ĝğġģ"))
        .or_else(|| of('l', "ĺļľŀł"))
        .or_else(|| of('n', "ñńņň"))
        .or_else(|| of('r', "ŕŗř"))
        .or_else(|| of('s', "śŝşšșß"))
        .or_else(|| of('t', "ţťŧț"))
        .or_else(|| of('y', "ýÿŷ"))
        .or_else(|| of('z', "źżž"))
        .unwrap_or((c, 0))
}

/// Without accents and in small letters: `Árvíztűrő` is found by `arvizturo`.
pub fn plain(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).map(|c| bare(c).0).collect()
}

/// Where a letter stands: signs, then digits, then letters. Between two
/// letters of English there is room for those of Hungarian.
fn place(c: char) -> u32 {
    match c {
        'a'..='z' => 0x20_0000 + (c as u32 - 'a' as u32) * 4,
        '0'..='9' => 0x11_0000 + c as u32,
        c if c.is_alphabetic() => 0x30_0000 + c as u32,
        c => c as u32,
    }
}

impl Key {
    /// Of a text, in a language.
    pub fn of(language: Language, text: &str) -> Self {
        let small: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
        let mut key = Self(
            Vec::with_capacity(small.len()),
            Vec::with_capacity(small.len()),
            text.chars().map(|c| u8::from(c.is_uppercase())).collect(),
        );
        let hungarian = language == Language::Hu;
        let mut i = 0;
        while i < small.len() {
            if hungarian {
                let at = |i: usize, t: &str| t.chars().enumerate().all(|(j, c)| small.get(i + j) == Some(&c));
                // `ssz` is `sz` twice.
                if let Some((n, t)) = TOGETHER.iter().enumerate().find(|(_, t)| {
                    at(i, t)
                        || small.get(i + 1) == t.chars().next().as_ref()
                            && small[i] == small[i + 1]
                            && at(i + 1, t)
                }) {
                    let twice = !at(i, t);
                    // After its first letter; `dzs` after `dz`.
                    let one = place(t.chars().next().unwrap_or('a')) + if n == 0 { 2 } else { 1 };
                    for _ in 0..1 + usize::from(twice) {
                        key.0.push(one);
                        key.1.push(0);
                    }
                    i += t.len() + usize::from(twice);
                    continue;
                }
            }
            let (one, accent) = match small[i] {
                'ö' if hungarian => (place('o') + 1, 0),
                'ő' if hungarian => (place('o') + 1, 1),
                'ü' if hungarian => (place('u') + 1, 0),
                'ű' if hungarian => (place('u') + 1, 1),
                c => {
                    let (b, accent) = bare(c);
                    (place(b), accent)
                }
            };
            key.0.push(one);
            key.1.push(accent);
            i += 1;
        }
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_order(l: Language, all: &[&str]) {
        for w in all.windows(2) {
            assert!(Key::of(l, w[0]) < Key::of(l, w[1]), "{} before {}", w[0], w[1]);
        }
    }

    #[test]
    fn hungarian_words_are_in_the_order_of_a_dictionary() {
        in_order(
            Language::Hu,
            &[
                "", " ", "-", "1", "9", "ablak", "ábra", "adat", "cukor", "cuppant", "csalit", "csata",
                "dal", "dzéta", "dzsem", "ebéd", "gazda", "guzsaly", "gyár", "kas", "kastély", "kasza",
                "kassza", "koros", "kóros", "Kóros", "kosár", "köles", "lom", "lyuk", "nyúl", "ok", "ól",
                "öl", "őr", "szabó", "tyúk", "udvar", "ül", "űr", "zab", "zsák",
            ],
        );
    }

    #[test]
    fn english_words_too() {
        in_order(
            Language::En,
            &["Csaba", "cukor", "cute", "gyro", "gzip", "resume", "Resume", "résumé", "size", "szabo"],
        );
    }

    #[test]
    fn accents_do_not_hide_a_word() {
        assert_eq!(plain("Árvíztűrő TÜKÖRFÚRÓGÉP"), "arvizturo tukorfurogep");
        assert_eq!(plain("Łódź Škoda"), "lodz skoda");
    }
}
