// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Why a row has no result, in words a user can do something with.

use super::functions::Takes;
use super::value::Why;
use super::{Known, Say};
use crate::typed::Language;

/// Each reason; `{}` is the column.
pub const REASONS: &[(&str, Say)] = &[
    ("empty", Say("Egy szükséges érték üres ebben a sorban.", "A value it needs is empty in this row.")),
    ("div0", Say("Nullával nem lehet osztani.", "Nothing can be divided by zero.")),
    ("too_large", Say("Az eredmény túl nagy szám.", "The result is too large a number.")),
    ("no_result", Say("Ennek a számításnak nincs eredménye.", "This calculation has no result.")),
    ("negative_root", Say("Negatív számnak nincs négyzetgyöke.", "A negative number has no square root.")),
    (
        "no_values",
        Say("Nincs egyetlen érték sem, amiből számolni lehetne.", "There is no value to count with."),
    ),
    (
        "not_found",
        Say("Nincs ilyen érték a keresett oszlopban.", "There is no such value in the column looked in."),
    ),
    (
        "bad_condition",
        Say("A feltétel nem illik az oszlop értékeihez.", "The condition does not fit the column's values."),
    ),
    ("circle", Say("A képlet önmagára épül.", "The formula needs itself.")),
    ("no_cell", Say("Egy törölt cellára hivatkozik.", "It refers to a cell that was deleted.")),
    (
        "other_type",
        Say(
            "Egy hivatkozott cellában más van, mint ami ide kell.",
            "A cell it refers to holds something else than what is needed.",
        ),
    ),
    ("none_holds", Say("Egyik feltétel sem teljesül.", "None of the conditions holds.")),
    ("no_date", Say("Nincs ilyen dátum.", "There is no such date.")),
    ("bad_length", Say("A hossz nem lehet negatív.", "A length cannot be negative.")),
    ("bad_start", Say("A számolás 1-től kezdődik.", "Counting starts at 1.")),
    ("bad_type", Say("A típus 1, 2 vagy 3 lehet.", "The type can be 1, 2 or 3.")),
    ("bad_pattern", Say("A minta nem illik az értékhez.", "The pattern does not fit the value.")),
    ("bad_log", Say("Csak pozitív számnak van logaritmusa.", "Only a positive number has a logarithm.")),
    ("bad_step", Say("A lépés nem lehet negatív.", "The step cannot be negative.")),
    ("bad_share", Say("A hányad 0 és 1 közé esik.", "The share is between 0 and 1.")),
    ("bad_week_type", Say("A típus 1, 2 vagy 21 lehet.", "The type can be 1, 2 or 21.")),
    ("bad_unit", Say("Az egység y, m, d, ym, md vagy yd lehet.", "The unit can be y, m, d, ym, md or yd.")),
    ("wrong_order", Say("A kezdete későbbi, mint a vége.", "The start is later than the end.")),
    ("no_such_place", Say("Nincs ennyiedik.", "There is none of this number.")),
    ("no_such_text", Say("Ez a szövegrész nincs benne.", "This is not in the text.")),
    ("no_number", Say("Ez a szöveg nem szám.", "This text is no number.")),
    ("none_twice", Say("Nincs olyan szám, amely többször szerepel.", "No number is there more than once.")),
    ("too_few", Say("Ehhez legalább két szám kell.", "This needs two numbers at least.")),
    ("other_size", Say("A tartományok nem egyforma hosszúak.", "The ranges are not of the same length.")),
    ("bad_rate", Say("Ilyen kamatlábbal nem lehet számolni.", "There is no counting with such a rate.")),
    (
        "never",
        Say("Ekkora részletekből sosem lesz visszafizetve.", "With such payments it is never paid back."),
    ),
    ("no_rate", Say("Nincs olyan kamatláb, amely ezt adná.", "No rate gives this.")),
    ("text_long", Say("Az eredmény túl hosszú szöveg.", "The result is too long a text.")),
    ("no_column", Say("Egy oszlop, amelyre szüksége van, már nincs meg.", "A column it needs is gone.")),
    (
        "unfit",
        Say("Az eredmény nem felel meg az oszlop szabályainak.", "The result breaks the column's rules."),
    ),
    (
        "other_kind",
        Say(
            "Az eredmény más fajta, mint az oszlop értékei.",
            "The result is of another kind than the column.",
        ),
    ),
    ("circle", Say("A képletek körben egymásra épülnek.", "The formulas need one another in a circle.")),
];

/// Those that name the column.
const OF_COLUMN: Say = Say("„{}” üres ebben a sorban.", "“{}” is empty in this row.");

/// In words.
pub fn reason(w: &Why, l: Language, known: &[Known]) -> String {
    let column = w.column.and_then(|c| known.iter().find(|k| k.id == c));
    if let (Some(k), "empty") = (column, w.code) {
        return OF_COLUMN.of(l).replace("{}", &k.name);
    }
    if let (Some((c, r)), "empty") = (w.cell, w.code) {
        let name = format!("{}{}", super::syntax::letters(c), r + 1);
        return Say("A(z) {} cella üres.", "{} is empty.").of(l).replace("{}", &name);
    }
    REASONS.iter().find(|r| r.0 == w.code).map_or(w.code, |r| r.1.of(l)).into()
}

/// What goes into a parameter.
pub fn takes(t: Takes) -> Say {
    match t {
        Takes::Number => Say("Szám; üresen nincs eredmény.", "A number; if empty there is no result."),
        Takes::Numbers => Say("Számok; az üres kimarad.", "Numbers; empty ones are left out."),
        Takes::Ordered => {
            Say("Szám vagy dátum; az üres kimarad.", "A number or a date; empty ones are left out.")
        }
        Takes::Day => Say("Dátum; üresen nincs eredmény.", "A date; if empty there is no result."),
        Takes::Text => Say("Szöveg; ami más, szöveggé válik.", "A text; anything else becomes one."),
        Takes::Truth => Say("Feltétel; az üres nem teljesül.", "A condition; an empty one does not hold."),
        Takes::Column => {
            Say("Egy lap teljes oszlopa: Rendelések[Összeg].", "A whole column of a sheet: Orders[Total].")
        }
        Takes::NumberColumn => {
            Say("Számok teljes oszlopa: Rendelések[Összeg].", "A whole column of numbers: Orders[Total].")
        }
        Takes::Any => Say("Bármilyen érték.", "Any value."),
        Takes::Many => Say("Bármilyen érték, vagy egy teljes oszlop.", "Any value, or a whole column."),
    }
}

/// A reason as the database hands it on: `empty:0198…`.
pub fn code(w: &Why) -> String {
    if let Some((column, row)) = w.cell {
        return format!("{}:{}{}", w.code, super::syntax::letters(column), row + 1);
    }
    w.column.map_or(w.code.into(), |c| format!("{}:{}", w.code, c.plain()))
}

/// From that.
pub fn from_code(t: &str) -> Why {
    let (code, about) = t.split_once(':').unwrap_or((t, ""));
    let cell = super::syntax::At::read(about).map(|(a, _)| (a.column, a.row));
    let column = about.parse().ok();
    let code = REASONS.iter().find(|r| r.0 == code).map_or("no_result", |r| r.0);
    Why { code, column, cell }
}
