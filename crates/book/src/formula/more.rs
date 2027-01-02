// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! More of the register ([`super::functions`]): what people who come from
//! Excel look for next.

use std::collections::HashMap;

use super::Say;
use super::far::{List, alike};
use super::functions::{
    Category, DATE, Function, Gives, NUMBER, TEXT, TRUTH, Takes, by, holding, length, maybe, mean, p, wild,
};
use super::number::{Number, Round};
use super::run::{Cx, over_long};
use super::syntax::Node;
use super::value::{DAY, Val, Why, civil, day_of, is_day, weekday};
use crate::kind::Kind;

/// They follow those of `functions`.
pub static MORE: &[Function] = &[
    Function {
        id: "int",
        name: Say("INT", "INT"),
        category: Category::Mathematics,
        text: Say("Lefelé kerekít egész számra.", "Rounds down to a whole number."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("int(-2.5)", "-3"),
        run: |cx, a| cx.number(&a[0])?.round(0, Round::Floor).map(Val::Number),
    },
    Function {
        id: "trunc",
        name: Say("CSONK", "TRUNC"),
        category: Category::Mathematics,
        text: Say(
            "Elhagyja a tizedesjegyeket, vagy ennyit meghagy.",
            "Cuts the decimals off, or leaves so many.",
        ),
        params: &[p("szám", "number", Takes::Number), maybe("tizedesjegyek", "decimals", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("trunc(-2.57,1)", "-2.5"),
        run: |cx, a| {
            let n = a.get(1).map_or(Ok(0), |n| cx.number(n).map(Number::trunc))?;
            cx.number(&a[0])?.round(n, Round::Down).map(Val::Number)
        },
    },
    Function {
        id: "ceiling",
        name: Say("PLAFON", "CEILING"),
        category: Category::Mathematics,
        text: Say("Felfelé kerekít a lépés többszörösére.", "Rounds up to a multiple of a step."),
        params: &[p("szám", "number", Takes::Number), p("lépés", "step", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("ceiling(1230,500)", "1500"),
        run: |cx, a| stepped(cx, a, |n| Ok(n.minus().round(0, Round::Floor)?.minus())),
    },
    Function {
        id: "floor",
        name: Say("PADLÓ", "FLOOR"),
        category: Category::Mathematics,
        text: Say("Lefelé kerekít a lépés többszörösére.", "Rounds down to a multiple of a step."),
        params: &[p("szám", "number", Takes::Number), p("lépés", "step", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("floor(1230,500)", "1000"),
        run: |cx, a| stepped(cx, a, |n| n.round(0, Round::Floor)),
    },
    Function {
        id: "mround",
        name: Say("TÖBBSZ.KEREKÍT", "MROUND"),
        category: Category::Mathematics,
        text: Say(
            "A lépés legközelebbi többszörösére kerekít, például 5 forintra.",
            "Rounds to the nearest multiple of a step, as of 5 cents.",
        ),
        params: &[p("szám", "number", Takes::Number), p("lépés", "step", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("mround(1233,5)", "1235"),
        run: |cx, a| stepped(cx, a, |n| n.round(0, Round::Near)),
    },
    Function {
        id: "sign",
        name: Say("ELŐJEL", "SIGN"),
        category: Category::Mathematics,
        text: Say(
            "1, ha a szám pozitív, -1, ha negatív, különben 0.",
            "1 if a number is positive, -1 if negative, else 0.",
        ),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("sign(-7)", "-1"),
        run: |cx, a| {
            let n = cx.number(&a[0])?;
            whole(if n.is_zero() {
                0
            } else if n.is_negative() {
                -1
            } else {
                1
            })
        },
    },
    Function {
        id: "product",
        name: Say("SZORZAT", "PRODUCT"),
        category: Category::Mathematics,
        text: Say(
            "Összeszorozza a számokat. Az üreseket kihagyja.",
            "Multiplies numbers. Empty ones are left out.",
        ),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("product(2,3,4)", "24"),
        run: |cx, a| {
            some(cx.numbers(a)?)?.into_iter().try_fold(Number::whole(1), Number::times).map(Val::Number)
        },
    },
    Function {
        id: "sum_product",
        name: Say("SZORZATÖSSZEG", "SUMPRODUCT"),
        category: Category::Mathematics,
        text: Say(
            "Soronként összeszorozza az oszlopokat, és a szorzatokat összeadja.",
            "Multiplies columns row by row, and adds the products.",
        ),
        params: &[p("számok", "numbers", Takes::NumberColumn)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: (
            "sum_product({00000000000000000000000000000002}[],{00000000000000000000000000000002}[])",
            "650",
        ),
        run: sum_product,
    },
    Function {
        id: "quotient",
        name: Say("KVÓCIENS", "QUOTIENT"),
        category: Category::Mathematics,
        text: Say("Az osztás egész része.", "The whole part of a division."),
        params: &[p("szám", "number", Takes::Number), p("osztó", "divisor", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("quotient(17,5)", "3"),
        run: |cx, a| cx.number(&a[0])?.over(cx.number(&a[1])?)?.round(0, Round::Down).map(Val::Number),
    },
    Function {
        id: "exp",
        name: Say("KITEVŐ", "EXP"),
        category: Category::Mathematics,
        text: Say("Az e szám hatványa.", "The number e raised to a power."),
        params: &[p("kitevő", "power", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("exp(0)", "1"),
        run: |cx, a| float(cx.number(&a[0])?.float().exp()),
    },
    Function {
        id: "ln",
        name: Say("LN", "LN"),
        category: Category::Mathematics,
        text: Say("Természetes alapú logaritmus.", "The natural logarithm."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("ln(1)", "0"),
        run: |cx, a| float(positive(cx, &a[0])?.ln()),
    },
    Function {
        id: "log",
        name: Say("LOG", "LOG"),
        category: Category::Mathematics,
        text: Say(
            "Logaritmus ezzel az alappal, anélkül tízes alapú.",
            "The logarithm to a base, without one to base 10.",
        ),
        params: &[p("szám", "number", Takes::Number), maybe("alap", "base", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("log(8,2)", "3"),
        run: |cx, a| {
            let n = positive(cx, &a[0])?;
            let Some(b) = a.get(1) else { return float(n.log10()) };
            let b = positive(cx, b)?;
            if b == 1.0 { Err(Why::new("div0")) } else { float(n.ln() / b.ln()) }
        },
    },
    Function {
        id: "log10",
        name: Say("LOG10", "LOG10"),
        category: Category::Mathematics,
        text: Say("Tízes alapú logaritmus.", "The logarithm to base 10."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("log10(1000)", "3"),
        run: |cx, a| float(positive(cx, &a[0])?.log10()),
    },
    Function {
        id: "pi",
        name: Say("PI", "PI"),
        category: Category::Mathematics,
        text: Say("A π értéke.", "The number π."),
        params: &[],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("pi()", "3.14159265358979"),
        run: |_, _| float(std::f64::consts::PI),
    },
    Function {
        id: "is_even",
        name: Say("PÁROSE", "ISEVEN"),
        category: Category::Mathematics,
        text: Say("Igaz, ha a szám páros.", "True if a number is even."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_even(4)", "true"),
        run: |cx, a| Ok(Val::Truth(cx.number(&a[0])?.trunc() % 2 == 0)),
    },
    Function {
        id: "is_odd",
        name: Say("PÁRATLANE", "ISODD"),
        category: Category::Mathematics,
        text: Say("Igaz, ha a szám páratlan.", "True if a number is odd."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_odd(4)", "false"),
        run: |cx, a| Ok(Val::Truth(cx.number(&a[0])?.trunc() % 2 != 0)),
    },
    Function {
        id: "count_blank",
        name: Say("DARABÜRES", "COUNTBLANK"),
        category: Category::Statistics,
        text: Say("Hány érték üres.", "How many values are empty."),
        params: &[p("érték", "value", Takes::Many)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("count_blank(1,\"\",\"a\")", "1"),
        run: |cx, a| whole(cx.every(a).iter().filter(|v| matches!(v, Ok(v) if v.is_empty())).count() as i64),
    },
    Function {
        id: "large",
        name: Say("NAGY", "LARGE"),
        category: Category::Statistics,
        text: Say(
            "Az oszlop ennyiedik legnagyobb száma.",
            "The largest number of a column, or the second, third…",
        ),
        params: &[p("számok", "numbers", Takes::NumberColumn), p("hányadik", "which", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("large({00000000000000000000000000000004}[],1)", "700"),
        run: |cx, a| ranked(cx, a, true),
    },
    Function {
        id: "small",
        name: Say("KICSI", "SMALL"),
        category: Category::Statistics,
        text: Say(
            "Az oszlop ennyiedik legkisebb száma.",
            "The smallest number of a column, or the second, third…",
        ),
        params: &[p("számok", "numbers", Takes::NumberColumn), p("hányadik", "which", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("small({00000000000000000000000000000004}[],1)", "200"),
        run: |cx, a| ranked(cx, a, false),
    },
    Function {
        id: "rank",
        name: Say("RANG.EGY", "RANK.EQ"),
        category: Category::Statistics,
        text: Say(
            "Hányadik a szám az oszlop számai között; a legnagyobb az első, vagy ha a sorrend 1, a legkisebb.",
            "Which place a number has among those of a column; the largest is first, or with order 1 the smallest.",
        ),
        params: &[
            p("szám", "number", Takes::Number),
            p("számok", "numbers", Takes::NumberColumn),
            maybe("sorrend", "order", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("rank(700,{00000000000000000000000000000004}[])", "1"),
        run: rank,
    },
    Function {
        id: "percentile",
        name: Say("PERCENTILIS.TARTALMAZ", "PERCENTILE.INC"),
        category: Category::Statistics,
        text: Say(
            "Az a szám, amelynél az oszlop számainak ekkora hányada kisebb: 0,9 a felső tizedet választja el.",
            "The number below which such a share of a column's numbers lies: 0.9 parts the upper tenth.",
        ),
        params: &[p("számok", "numbers", Takes::NumberColumn), p("hányad", "share", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("percentile({00000000000000000000000000000004}[],0.5)", "300"),
        run: percentile,
    },
    Function {
        id: "mode",
        name: Say("MÓDUSZ.EGY", "MODE.SNGL"),
        category: Category::Statistics,
        text: Say(
            "A leggyakoribb szám; több ilyen közül az első.",
            "The most frequent number; of several the first.",
        ),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("mode(1,2,2,3)", "2"),
        run: mode,
    },
    Function {
        id: "stdev",
        name: Say("SZÓR.M", "STDEV.S"),
        category: Category::Statistics,
        text: Say(
            "Szórás, ha a számok egy nagyobb egész mintája.",
            "The standard deviation, where the numbers are a sample.",
        ),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("stdev(2,4,4,4,5,5,7,9)", "2.13808993529939"),
        run: |cx, a| spread(cx, a, 1),
    },
    Function {
        id: "stdev_all",
        name: Say("SZÓR.S", "STDEV.P"),
        category: Category::Statistics,
        text: Say(
            "Szórás, ha minden szám megvan.",
            "The standard deviation, where the numbers are all there are.",
        ),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("stdev_all(2,4,4,4,5,5,7,9)", "2"),
        run: |cx, a| spread(cx, a, 0),
    },
    Function {
        id: "xor",
        name: Say("XVAGY", "XOR"),
        category: Category::Logic,
        text: Say(
            "Igaz, ha páratlan sok feltétel igaz: kettőből pontosan az egyik.",
            "True if an odd number of conditions hold: of two exactly one.",
        ),
        params: &[p("feltétel", "condition", Takes::Truth)],
        repeat: 1,
        gives: TRUTH,
        rows: None,
        example: ("xor(1<2,2<3)", "false"),
        run: |cx, a| a.iter().try_fold(false, |is, n| Ok(is ^ cx.truth(n)?)).map(Val::Truth),
    },
    Function {
        id: "if_none",
        name: Say("HAHIÁNYZIK", "IFNA"),
        category: Category::Logic,
        text: Say(
            "Az érték, vagy ha a keresett nincs meg, a másik. Más hibát nem takar el.",
            "A value, or the other one if what was looked for is not there. It hides no other error.",
        ),
        params: &[p("érték", "value", Takes::Any), p("ha nincs", "if none", Takes::Any)],
        repeat: 0,
        gives: Gives::As(0, 1),
        rows: None,
        example: ("if_none(5,0)", "5"),
        run: |cx, a| match cx.value(&a[0]) {
            Err(w) if w.code == "not_found" => cx.value(&a[1]),
            v => v,
        },
    },
    Function {
        id: "choose",
        name: Say("VÁLASZT", "CHOOSE"),
        category: Category::Logic,
        text: Say("Az ennyiedik érték a felsoroltak közül.", "The value of this number among those listed."),
        params: &[p("hányadik", "which", Takes::Number), p("érték", "value", Takes::Any)],
        repeat: 1,
        gives: Gives::As(1, 1),
        rows: None,
        example: ("choose(2,\"a\",\"b\")", "b"),
        run: |cx, a| {
            let n = usize::try_from(cx.number(&a[0])?.trunc()).ok().filter(|n| *n > 0);
            cx.value(n.and_then(|n| a.get(n)).ok_or(Why::new("no_such_place"))?)
        },
    },
    Function {
        id: "is_number",
        name: Say("SZÁM", "ISNUMBER"),
        category: Category::Logic,
        text: Say("Igaz, ha az érték szám vagy dátum.", "True if a value is a number or a date."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_number(5)", "true"),
        run: |cx, a| {
            Ok(Val::Truth(matches!(cx.value(&a[0]), Ok(Val::Number(_) | Val::Date(_) | Val::Moment(_)))))
        },
    },
    Function {
        id: "is_text",
        name: Say("SZÖVEG.E", "ISTEXT"),
        category: Category::Logic,
        text: Say("Igaz, ha az érték szöveg.", "True if a value is a text."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_text(5)", "false"),
        run: |cx, a| Ok(Val::Truth(matches!(cx.value(&a[0]), Ok(v @ Val::Text(_)) if !v.is_empty()))),
    },
    Function {
        id: "is_error",
        name: Say("HIBÁS", "ISERROR"),
        category: Category::Logic,
        text: Say("Igaz, ha az érték nem számítható ki.", "True if a value cannot be computed."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_error(1/0)", "true"),
        run: |cx, a| Ok(Val::Truth(cx.value(&a[0]).is_err())),
    },
    Function {
        id: "find",
        name: Say("SZÖVEG.TALÁL", "FIND"),
        category: Category::Text,
        text: Say(
            "Hányadik karakternél van a szövegrész; a kis- és nagybetű különbözik.",
            "At which character a part of a text stands; capitals count.",
        ),
        params: &[
            p("mit", "what", Takes::Text),
            p("miben", "in", Takes::Text),
            maybe("kezdet", "start", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("find(\"p\",\"Budapest\")", "5"),
        run: |cx, a| found(cx, a, true),
    },
    Function {
        id: "search",
        name: Say("SZÖVEG.KERES", "SEARCH"),
        category: Category::Text,
        text: Say(
            "Hányadik karakternél van a szövegrész; a kis- és nagybetű egyforma, a * bármi, a ? egy jel.",
            "At which character a part of a text stands; capitals do not count, * is anything, ? one sign.",
        ),
        params: &[
            p("mit", "what", Takes::Text),
            p("miben", "in", Takes::Text),
            maybe("kezdet", "start", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("search(\"P?S\",\"Budapest\")", "5"),
        run: |cx, a| found(cx, a, false),
    },
    Function {
        id: "replace",
        name: Say("CSERE", "REPLACE"),
        category: Category::Text,
        text: Say(
            "Az ennyiedik karaktertől ennyi helyére más szöveget ír.",
            "Writes another text in place of so many characters from this one on.",
        ),
        params: &[
            p("szöveg", "text", Takes::Text),
            p("kezdet", "start", Takes::Number),
            p("hossz", "length", Takes::Number),
            p("mire", "with", Takes::Text),
        ],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("replace(\"2026-A\",6,1,\"B\")", "2026-B"),
        run: replace,
    },
    Function {
        id: "proper",
        name: Say("TNÉV", "PROPER"),
        category: Category::Text,
        text: Say(
            "Minden szó nagy kezdőbetűvel, a többi kicsivel.",
            "Each word with a capital, the rest in small letters.",
        ),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("proper(\"kiss ÁGNES\")", "Kiss Ágnes"),
        run: proper,
    },
    Function {
        id: "rept",
        name: Say("SOKSZOR", "REPT"),
        category: Category::Text,
        text: Say("A szöveg ennyiszer egymás után.", "A text so many times over."),
        params: &[p("szöveg", "text", Takes::Text), p("hányszor", "times", Takes::Number)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("rept(\"ab\",3)", "ababab"),
        run: |cx, a| {
            let t = cx.text(&a[0])?;
            let n = length(cx, a.get(1))?;
            over_long(t.len().saturating_mul(n))?;
            Ok(Val::Text(if t.is_empty() { t } else { t.repeat(n) }))
        },
    },
    Function {
        id: "text_join",
        name: Say("SZÖVEGÖSSZEFŰZÉS", "TEXTJOIN"),
        category: Category::Text,
        text: Say(
            "Összefűzi a szövegeket, közéjük téve az elválasztót; az üreseket kihagyja, ha a második érték igaz.",
            "Joins texts with a separator between them; empty ones are left out if the second value is true.",
        ),
        params: &[
            p("elválasztó", "separator", Takes::Text),
            p("üres kimarad", "leave out empty", Takes::Truth),
            p("szöveg", "text", Takes::Many),
        ],
        repeat: 1,
        gives: TEXT,
        rows: None,
        example: ("text_join(\", \",true,\"a\",\"\",\"b\")", "a, b"),
        run: text_join,
    },
    Function {
        id: "value",
        name: Say("ÉRTÉK", "VALUE"),
        category: Category::Text,
        text: Say("Szövegként írt számból szám.", "A number from one written as a text."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("value(\"12\")", "12"),
        run: |cx, a| parsed(cx, &a[0], Kind::Number, "no_number"),
    },
    Function {
        id: "exact",
        name: Say("AZONOS", "EXACT"),
        category: Category::Text,
        text: Say(
            "Igaz, ha a két szöveg betűre egyforma, a nagybetűket is nézve.",
            "True if two texts are the same to the letter, capitals too.",
        ),
        params: &[p("szöveg", "text", Takes::Text), p("másik", "other", Takes::Text)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("exact(\"a\",\"A\")", "false"),
        run: |cx, a| Ok(Val::Truth(cx.text(&a[0])? == cx.text(&a[1])?)),
    },
    Function {
        id: "text_before",
        name: Say("SZÖVEGELŐTTE", "TEXTBEFORE"),
        category: Category::Text,
        text: Say(
            "Ami az elválasztó előtt áll; negatív számmal a végéről számolva.",
            "What stands before a separator; with a negative number counted from the end.",
        ),
        params: &[
            p("szöveg", "text", Takes::Text),
            p("elválasztó", "separator", Takes::Text),
            maybe("hányadik", "which", Takes::Number),
        ],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("text_before(\"anna@ceg.hu\",\"@\")", "anna"),
        run: |cx, a| Ok(Val::Text(around(cx, a)?.0)),
    },
    Function {
        id: "text_after",
        name: Say("SZÖVEGUTÁNA", "TEXTAFTER"),
        category: Category::Text,
        text: Say(
            "Ami az elválasztó után áll; negatív számmal a végéről számolva.",
            "What stands after a separator; with a negative number counted from the end.",
        ),
        params: &[
            p("szöveg", "text", Takes::Text),
            p("elválasztó", "separator", Takes::Text),
            maybe("hányadik", "which", Takes::Number),
        ],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("text_after(\"a.b.txt\",\".\",-1)", "txt"),
        run: |cx, a| Ok(Val::Text(around(cx, a)?.1)),
    },
    Function {
        id: "edate",
        name: Say("KALK.DÁTUM", "EDATE"),
        category: Category::Time,
        text: Say(
            "Ennyi hónappal későbbi dátum, vagy ha negatív, korábbi.",
            "The date so many months later, or earlier if negative.",
        ),
        params: &[p("dátum", "date", Takes::Day), p("hónapok", "months", Takes::Number)],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("edate(date(2026,1,31),1)", "2026-02-28"),
        run: |cx, a| in_months(cx.day(&a[0])?, cx.number(&a[1])?.trunc()).map(Val::Date),
    },
    Function {
        id: "eomonth",
        name: Say("HÓNAP.UTOLSÓ.NAP", "EOMONTH"),
        category: Category::Time,
        text: Say(
            "A hónap utolsó napja, ennyi hónappal később.",
            "The last day of the month, so many months later.",
        ),
        params: &[p("dátum", "date", Takes::Day), p("hónapok", "months", Takes::Number)],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("eomonth(date(2026,1,15),0)", "2026-01-31"),
        run: |cx, a| {
            let (y, m, _) = civil(cx.day(&a[0])?);
            month_end(y, m.saturating_add(cx.number(&a[1])?.trunc())).map(Val::Date)
        },
    },
    Function {
        id: "network_days",
        name: Say("ÖSSZ.MUNKANAP", "NETWORKDAYS"),
        category: Category::Time,
        text: Say(
            "Hány hétköznap van a két dátum között, mindkettőt beleszámítva; a szünnapok oszlopa kimarad.",
            "How many weekdays there are from one date to another, both counted; a column of holidays is left out.",
        ),
        params: &[
            p("kezdete", "start", Takes::Day),
            p("vége", "end", Takes::Day),
            maybe("szünnapok", "holidays", Takes::Column),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("network_days(date(2026,12,28),date(2027,1,3))", "5"),
        run: network_days,
    },
    Function {
        id: "workday",
        name: Say("KALK.MUNKANAP", "WORKDAY"),
        category: Category::Time,
        text: Say(
            "Ennyi munkanappal későbbi dátum; a hétvégék és a szünnapok oszlopa kimarad.",
            "The date so many working days later; weekends and a column of holidays are left out.",
        ),
        params: &[
            p("kezdete", "start", Takes::Day),
            p("napok", "days", Takes::Number),
            maybe("szünnapok", "holidays", Takes::Column),
        ],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("workday(date(2026,12,31),1)", "2027-01-01"),
        run: workday,
    },
    Function {
        id: "week_num",
        name: Say("HÉT.SZÁMA", "WEEKNUM"),
        category: Category::Time,
        text: Say(
            "Az év hányadik hete; az első az, amelyikben január 1. van. Típus: 1 vagy semmi: vasárnap kezdődik; 2: hétfőn; 21: ISO szerint.",
            "Which week of the year; the first is that of 1 January. Type: 1 or none: it begins on Sunday; 2: on Monday; 21: by ISO.",
        ),
        params: &[p("dátum", "date", Takes::Day), maybe("típus", "type", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("week_num(date(2026,12,30),2)", "53"),
        run: week_num,
    },
    Function {
        id: "iso_week_num",
        name: Say("ISO.HÉT.SZÁMA", "ISOWEEKNUM"),
        category: Category::Time,
        text: Say(
            "A naptárak szerinti hét száma: hétfőn kezdődik, az első az, amelyikben az év első csütörtöke van.",
            "The week as European calendars count: it begins on Monday, the first has the year's first Thursday.",
        ),
        params: &[p("dátum", "date", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("iso_week_num(date(2027,1,1))", "53"),
        run: |cx, a| whole(iso_week(cx.day(&a[0])?)),
    },
    Function {
        id: "hour",
        name: Say("ÓRA", "HOUR"),
        category: Category::Time,
        text: Say("Az időpont órája, 0-tól 23-ig.", "The hour of a moment, 0 to 23."),
        params: &[p("időpont", "moment", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("hour(now())", "14"),
        run: |cx, a| whole(seconds(cx, &a[0])? / 3600 % 24),
    },
    Function {
        id: "minute",
        name: Say("PERCEK", "MINUTE"),
        category: Category::Time,
        text: Say("Az időpont perce.", "The minute of a moment."),
        params: &[p("időpont", "moment", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("minute(now())", "5"),
        run: |cx, a| whole(seconds(cx, &a[0])? / 60 % 60),
    },
    Function {
        id: "second",
        name: Say("MPERC", "SECOND"),
        category: Category::Time,
        text: Say("Az időpont másodperce.", "The second of a moment."),
        params: &[p("időpont", "moment", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("second(now())", "0"),
        run: |cx, a| whole(seconds(cx, &a[0])? % 60),
    },
    Function {
        id: "date_dif",
        name: Say("DÁTUMTÓLIG", "DATEDIF"),
        category: Category::Time,
        text: Say(
            "Mennyi telt el két dátum között egészekben. Egység: \"y\" év, \"m\" hónap, \"d\" nap; \"ym\" az évek, \"md\" a hónapok, \"yd\" az évek fölötti maradék.",
            "How much passed between two dates in whole ones. Unit: \"y\" years, \"m\" months, \"d\" days; \"ym\" months beyond the years, \"md\" days beyond the months, \"yd\" beyond the years.",
        ),
        params: &[
            p("kezdete", "start", Takes::Day),
            p("vége", "end", Takes::Day),
            p("egység", "unit", Takes::Text),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("date_dif(date(1990,5,20),date(2026,12,30),\"y\")", "36"),
        run: date_dif,
    },
    Function {
        id: "date_value",
        name: Say("DÁTUMÉRTÉK", "DATEVALUE"),
        category: Category::Time,
        text: Say("Szövegként írt dátumból dátum.", "A date from one written as a text."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("date_value(\"2026-12-30\")", "2026-12-30"),
        run: |cx, a| parsed(cx, &a[0], Kind::Date, "no_date"),
    },
    Function {
        id: "count_ifs",
        name: Say("DARABHATÖBB", "COUNTIFS"),
        category: Category::Lookup,
        text: Say("Hány sorban teljesül mindegyik feltétel.", "In how many rows all conditions hold."),
        params: &[p("miben", "look in", Takes::Column), p("feltétel", "condition", Takes::Any)],
        repeat: 2,
        gives: NUMBER,
        rows: None,
        example: (
            "count_ifs({00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[],\">300\")",
            "2",
        ),
        run: |cx, a| together(cx, a, a, |rows| whole(rows.len() as i64)),
    },
    Function {
        id: "sum_ifs",
        name: Say("SZUMHATÖBB", "SUMIFS"),
        category: Category::Lookup,
        text: Say(
            "Azokat a számokat adja össze, amelyeknek a sorában mindegyik feltétel teljesül.",
            "Adds the numbers of the rows all conditions hold in.",
        ),
        params: &[
            p("mit ad össze", "add", Takes::NumberColumn),
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
        ],
        repeat: 2,
        gives: NUMBER,
        rows: None,
        example: (
            "sum_ifs({00000000000000000000000000000004}[],{00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[],\">200\")",
            "1000",
        ),
        run: |cx, a| {
            together(cx, a, &a[1..], |rows| {
                picked(cx, &a[0], rows)?.into_iter().try_fold(Number::ZERO, Number::plus).map(Val::Number)
            })
        },
    },
    Function {
        id: "average_ifs",
        name: Say("ÁTLAGHATÖBB", "AVERAGEIFS"),
        category: Category::Lookup,
        text: Say(
            "Azoknak a számoknak az átlaga, amelyeknek a sorában mindegyik feltétel teljesül.",
            "The mean of the numbers of the rows all conditions hold in.",
        ),
        params: &[
            p("minek az átlaga", "mean of", Takes::NumberColumn),
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
        ],
        repeat: 2,
        gives: NUMBER,
        rows: None,
        example: (
            "average_ifs({00000000000000000000000000000004}[],{00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[],\">200\")",
            "500",
        ),
        run: |cx, a| together(cx, a, &a[1..], |rows| mean(&picked(cx, &a[0], rows)?).map(Val::Number)),
    },
    Function {
        id: "max_ifs",
        name: Say("MAXHA", "MAXIFS"),
        category: Category::Lookup,
        text: Say(
            "A legnagyobb szám vagy legkésőbbi dátum azokban a sorokban, ahol mindegyik feltétel teljesül.",
            "The largest number or latest date of the rows all conditions hold in.",
        ),
        params: &[
            p("minek a legnagyobbja", "largest of", Takes::Column),
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
        ],
        repeat: 2,
        gives: Gives::As(0, 99),
        rows: None,
        example: (
            "max_ifs({00000000000000000000000000000004}[],{00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[],\">200\")",
            "700",
        ),
        run: |cx, a| extreme(cx, a, true),
    },
    Function {
        id: "min_ifs",
        name: Say("MINHA", "MINIFS"),
        category: Category::Lookup,
        text: Say(
            "A legkisebb szám vagy legkorábbi dátum azokban a sorokban, ahol mindegyik feltétel teljesül.",
            "The smallest number or earliest date of the rows all conditions hold in.",
        ),
        params: &[
            p("minek a legkisebbje", "smallest of", Takes::Column),
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
        ],
        repeat: 2,
        gives: Gives::As(0, 99),
        rows: None,
        example: (
            "min_ifs({00000000000000000000000000000004}[],{00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[],\">200\")",
            "300",
        ),
        run: |cx, a| extreme(cx, a, false),
    },
    Function {
        id: "pmt",
        name: Say("RÉSZLET", "PMT"),
        category: Category::Finance,
        text: Say(
            "A hitel egyenletes részlete egy időszakra; amit fizet, negatív. Havi részlethez a havi kamat kell. Időszak végén: 0 vagy semmi, az elején: 1.",
            "The even payment of a loan for one period; what is paid is negative. Monthly payments need the monthly rate. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("időszakok", "periods", Takes::Number),
            p("jelenérték", "present value", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("pmt(1%,12,1000)", "-88.8487886783417"),
        run: |cx, a| {
            let [r, n, pv, fv, w] = given(cx, a)?;
            float(payment(r, n, pv, fv, w)?)
        },
    },
    Function {
        id: "fv",
        name: Say("JBÉ", "FV"),
        category: Category::Finance,
        text: Say(
            "Mennyi lesz a végén ennyi egyenletes befizetésből. Időszak végén: 0 vagy semmi, az elején: 1.",
            "What even payments grow to. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("időszakok", "periods", Takes::Number),
            p("részlet", "payment", Takes::Number),
            maybe("jelenérték", "present value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("fv(0,12,-100)", "1200"),
        run: |cx, a| {
            let [r, n, p, pv, w] = given(cx, a)?;
            float(future(r, n, p, pv, w))
        },
    },
    Function {
        id: "pv",
        name: Say("MÉ", "PV"),
        category: Category::Finance,
        text: Say(
            "Mennyit ér ma ennyi egyenletes befizetés. Időszak végén: 0 vagy semmi, az elején: 1.",
            "What even payments are worth today. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("időszakok", "periods", Takes::Number),
            p("részlet", "payment", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("pv(0,12,-100)", "1200"),
        run: |cx, a| {
            let [r, n, p, fv, w] = given(cx, a)?;
            float(-(fv + p * grown(r, n, w)) / (1.0 + r).powf(n))
        },
    },
    Function {
        id: "nper",
        name: Say("PER.SZÁM", "NPER"),
        category: Category::Finance,
        text: Say(
            "Hány időszak alatt fizethető vissza. Időszak végén: 0 vagy semmi, az elején: 1.",
            "In how many periods it is paid back. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("részlet", "payment", Takes::Number),
            p("jelenérték", "present value", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("nper(0,-100,1200)", "12"),
        run: |cx, a| {
            let [r, p, pv, fv, w] = given(cx, a)?;
            periods(r, p, pv, fv, w)
        },
    },
    Function {
        id: "rate",
        name: Say("RÁTA", "RATE"),
        category: Category::Finance,
        text: Say(
            "Az egy időszakra jutó kamatláb. Időszak végén: 0 vagy semmi, az elején: 1.",
            "The rate of one period. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("időszakok", "periods", Takes::Number),
            p("részlet", "payment", Takes::Number),
            p("jelenérték", "present value", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("rate(1,-110,100)", "0.1"),
        run: |cx, a| {
            let [n, p, pv, fv, w] = given(cx, a)?;
            solved(|r| future(r, n, p, pv, w) + fv)
        },
    },
    Function {
        id: "ipmt",
        name: Say("RRÉSZLET", "IPMT"),
        category: Category::Finance,
        text: Say(
            "Az ennyiedik részletből a kamat. Időszak végén: 0 vagy semmi, az elején: 1.",
            "The interest within one of the payments. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("hányadik", "which", Takes::Number),
            p("időszakok", "periods", Takes::Number),
            p("jelenérték", "present value", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("ipmt(1%,1,12,1000)", "-10"),
        run: |cx, a| float(interest(given(cx, a)?)?.0),
    },
    Function {
        id: "ppmt",
        name: Say("PRÉSZLET", "PPMT"),
        category: Category::Finance,
        text: Say(
            "Az ennyiedik részletből a tőke. Időszak végén: 0 vagy semmi, az elején: 1.",
            "What is paid off within one of the payments. At the end of a period: 0 or none, at its start: 1.",
        ),
        params: &[
            p("kamatláb", "rate", Takes::Number),
            p("hányadik", "which", Takes::Number),
            p("időszakok", "periods", Takes::Number),
            p("jelenérték", "present value", Takes::Number),
            maybe("jövőérték", "future value", Takes::Number),
            maybe("mikor", "when", Takes::Number),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("ppmt(1%,1,12,1000)", "-78.8487886783417"),
        run: |cx, a| {
            let (interest, all) = interest(given(cx, a)?)?;
            float(all - interest)
        },
    },
    Function {
        id: "npv",
        name: Say("NMÉ", "NPV"),
        category: Category::Finance,
        text: Say(
            "Jövőbeli befizetések és kifizetések mai értéke; az első egy időszak múlva esedékes.",
            "Today's worth of money to come and to go; the first is due after one period.",
        ),
        params: &[p("kamatláb", "rate", Takes::Number), p("pénzmozgás", "cash flow", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("npv(10%,110,121)", "200"),
        run: |cx, a| {
            let (r, all) = (cx.number(&a[0])?.float(), flows(cx, &a[1..])?);
            if r <= -1.0 {
                return Err(Why::new("bad_rate"));
            }
            float(worth(r, &all) / (1.0 + r))
        },
    },
    Function {
        id: "irr",
        name: Say("BMR", "IRR"),
        category: Category::Finance,
        text: Say(
            "A befektetés belső megtérülési rátája; az első pénzmozgás a befektetés, negatív számmal.",
            "The rate of return of an investment; the first cash flow is what was put in, as a negative number.",
        ),
        params: &[p("pénzmozgás", "cash flow", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: None,
        example: ("irr(-100,110)", "0.1"),
        run: |cx, a| {
            let all = flows(cx, a)?;
            solved(|r| worth(r, &all))
        },
    },
];

fn whole(n: i64) -> Result<Val, Why> {
    Ok(Val::Number(Number::whole(n)))
}

fn float(f: f64) -> Result<Val, Why> {
    Number::from_float(f).map(Val::Number)
}

/// For a logarithm.
fn positive(cx: &Cx, n: &Node) -> Result<f64, Why> {
    let n = cx.number(n)?;
    if n.is_zero() || n.is_negative() { Err(Why::new("bad_log")) } else { Ok(n.float()) }
}

fn some<T>(all: Vec<T>) -> Result<Vec<T>, Why> {
    if all.is_empty() { Err(Why::new("no_values")) } else { Ok(all) }
}

/// To a multiple of a step. A step of another sign than the number only makes
/// sense where the number is the negative one, as in Excel.
fn stepped(cx: &Cx, a: &[Node], how: fn(Number) -> Result<Number, Why>) -> Result<Val, Why> {
    let (n, step) = (cx.number(&a[0])?, cx.number(&a[1])?);
    if n.is_zero() {
        return whole(0);
    }
    if step.is_negative() && !n.is_negative() {
        return Err(Why::new("bad_step"));
    }
    how(n.over(step)?)?.times(step).map(Val::Number)
}

/// The numbers of a column in some rows: what is empty is left out.
fn picked(cx: &Cx, of: &Node, rows: &[u32]) -> Result<Vec<Number>, Why> {
    let of = cx.list(of)?;
    let mut out = vec![];
    for i in rows {
        match of.values.get(*i as usize) {
            Some(Ok(Val::Number(n))) => out.push(*n),
            Some(Err(w)) if w.code != "empty" => return Err(w.clone()),
            _ => {}
        }
    }
    Ok(out)
}

fn sum_product(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    cx.once(&a[0], None, || {
        let all = a.iter().map(|n| cx.list(n)).collect::<Result<Vec<_>, _>>()?;
        let rows = all[0].values.len();
        if all.iter().any(|l| l.values.len() != rows) {
            return Err(Why::new("other_size"));
        }
        let mut sum = Number::ZERO;
        'rows: for i in 0..rows {
            let mut is = Number::whole(1);
            for l in &all {
                match &l.values[i] {
                    Ok(Val::Number(n)) => is = is.times(*n)?,
                    Err(w) if w.code != "empty" => return Err(w.clone()),
                    _ => continue 'rows,
                }
            }
            sum = sum.plus(is)?;
        }
        Ok(Val::Number(sum))
    })
}

fn ranked(cx: &Cx, a: &[Node], largest: bool) -> Result<Val, Why> {
    let list = cx.list(&a[0])?;
    let all = list.sorted()?;
    let n = usize::try_from(cx.number(&a[1])?.trunc()).ok().filter(|n| (1..=all.len()).contains(n));
    let n = n.ok_or(Why::new("no_such_place"))?;
    Ok(Val::Number(all[if largest { all.len() - n } else { n - 1 }]))
}

fn rank(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (n, list) = (cx.number(&a[0])?, cx.list(&a[1])?);
    let up = a.get(2).map(|n| cx.number(n)).transpose()?.is_some_and(|n| !n.is_zero());
    let all = list.sorted()?;
    let less = all.partition_point(|m| m.order(n).is_lt());
    let most = all.partition_point(|m| m.order(n).is_le());
    if less == most {
        return Err(Why::new("not_found"));
    }
    whole(if up { less } else { all.len() - most } as i64 + 1)
}

fn percentile(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (list, share) = (cx.list(&a[0])?, cx.number(&a[1])?);
    if share.is_negative() || share.order(Number::whole(1)).is_gt() {
        return Err(Why::new("bad_share"));
    }
    let all = list.sorted()?;
    if all.is_empty() {
        return Err(Why::new("no_values"));
    }
    let at = share.times(Number::whole(all.len() as i64 - 1))?;
    let below = at.trunc();
    let (low, high) = (all[below as usize], all[(below as usize + 1).min(all.len() - 1)]);
    let part = at.plus(Number::whole(-below))?;
    low.plus(high.plus(low.minus())?.times(part)?).map(Val::Number)
}

fn mode(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let all = some(cx.numbers(a)?)?;
    let mut times: HashMap<String, usize> = HashMap::new();
    for n in &all {
        *times.entry(n.text()).or_default() += 1;
    }
    let most = times.values().copied().max().unwrap_or(0);
    let first = all.into_iter().find(|n| most > 1 && times[&n.text()] == most);
    first.map(Val::Number).ok_or(Why::new("none_twice"))
}

/// The standard deviation; `less` is 1 for a sample.
fn spread(cx: &Cx, a: &[Node], less: usize) -> Result<Val, Why> {
    let all = some(cx.numbers(a)?)?;
    if all.len() <= less {
        return Err(Why::new("too_few"));
    }
    let middle = mean(&all)?;
    let mut sum = Number::ZERO;
    for n in &all {
        let off = n.plus(middle.minus())?;
        sum = sum.plus(off.times(off)?)?;
    }
    sum.over(Number::whole((all.len() - less) as i64))?.root().map(Val::Number)
}

/// The rows all conditions hold in, given as columns each with its condition;
/// computed once for the same conditions.
fn together(
    cx: &Cx,
    a: &[Node],
    pairs: &[Node],
    f: impl FnOnce(&[u32]) -> Result<Val, Why>,
) -> Result<Val, Why> {
    let wants = pairs.chunks(2).map(|two| by(cx, &two[1])).collect::<Result<Vec<_>, _>>()?;
    // By the length of each, so that two sets of texts are never one.
    let key: String = wants.iter().map(alike).map(|t| format!("{}:{t}", t.len())).collect();
    cx.once(&a[0], Some(&Val::Text(key)), || {
        let size = cx.list(&a[0])?.values.len();
        let mut rows: Option<Vec<u32>> = None;
        for (two, want) in pairs.chunks(2).zip(&wants) {
            let list = cx.list(&two[0])?;
            if list.values.len() != size {
                return Err(Why::new("other_size"));
            }
            // Both in the order of the rows.
            let here = holding(cx, &list, want)?;
            rows = Some(match rows {
                None => here,
                Some(r) => r.into_iter().filter(|i| here.binary_search(i).is_ok()).collect(),
            });
        }
        f(&rows.unwrap_or_default())
    })
}

fn extreme(cx: &Cx, a: &[Node], largest: bool) -> Result<Val, Why> {
    together(cx, a, &a[1..], |rows| {
        let of = cx.list(&a[0])?;
        let mut is = Val::Empty;
        for i in rows {
            let v = match &of.values[*i as usize] {
                Ok(v @ (Val::Number(_) | Val::Date(_) | Val::Moment(_))) => v,
                Err(w) if w.code != "empty" => return Err(w.clone()),
                _ => continue,
            };
            let order = v.order(&is, cx.language);
            if is.is_empty() || if largest { order.is_gt() } else { order.is_lt() } {
                is = v.clone();
            }
        }
        Ok(is)
    })
}

/// Where counting begins: at 1, which is 0 here.
fn start(cx: &Cx, n: Option<&Node>) -> Result<usize, Why> {
    let n = n.map(|n| cx.number(n)).transpose()?.map_or(1, Number::trunc);
    usize::try_from(n - 1).map_err(|_| Why::new("bad_start"))
}

fn found(cx: &Cx, a: &[Node], exact: bool) -> Result<Val, Why> {
    let signs = |t: String| -> Vec<char> {
        // Letter by letter, so that places stay as they are.
        t.chars().map(|c| if exact { c } else { c.to_lowercase().next().unwrap_or(c) }).collect()
    };
    let (mut what, text) = (signs(cx.text(&a[0])?), signs(cx.text(&a[1])?));
    let from = start(cx, a.get(2))?;
    let like = !exact && what.iter().any(|c| matches!(c, '*' | '?'));
    if like {
        what.push('*');
    }
    let is = |i: &usize| if like { wild(&what, &text[*i..]) } else { text[*i..].starts_with(&what) };
    (from..=text.len()).find(is).map_or(Err(Why::new("no_such_text")), |i| whole(i as i64 + 1))
}

fn replace(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let t: Vec<char> = cx.text(&a[0])?.chars().collect();
    let from = start(cx, a.get(1))?.min(t.len());
    let to = from.saturating_add(length(cx, a.get(2))?).min(t.len());
    let new = cx.text(&a[3])?;
    Ok(Val::Text(t[..from].iter().copied().chain(new.chars()).chain(t[to..].iter().copied()).collect()))
}

fn proper(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let mut out = String::new();
    let mut within = false;
    for c in cx.text(&a[0])?.chars() {
        if within {
            out.extend(c.to_lowercase());
        } else {
            out.extend(c.to_uppercase());
        }
        within = c.is_alphabetic();
    }
    Ok(Val::Text(out))
}

fn text_join(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (between, without) = (cx.text(&a[0])?, cx.truth(&a[1])?);
    let (mut out, mut first) = (String::new(), true);
    for v in cx.every(&a[2..]) {
        let t = match v {
            Ok(v) => v.words(cx.language),
            // A row that has none as something in it is empty.
            Err((w, true)) if w.code == "empty" => String::new(),
            Err((w, _)) => return Err(w),
        };
        if without && t.is_empty() {
            continue;
        }
        if !std::mem::take(&mut first) {
            out.push_str(&between);
        }
        out.push_str(&t);
        over_long(out.len())?;
    }
    Ok(Val::Text(out))
}

/// What stands before and after a separator.
fn around(cx: &Cx, a: &[Node]) -> Result<(String, String), Why> {
    let (t, sep) = (cx.text(&a[0])?, cx.text(&a[1])?);
    let which = a.get(2).map(|n| cx.number(n)).transpose()?.map_or(1, Number::trunc);
    if which == 0 {
        return Err(Why::new("bad_start"));
    }
    let n = usize::try_from(which.unsigned_abs() - 1).unwrap_or(usize::MAX);
    let none = Why::new("no_such_text");
    if sep.is_empty() {
        return Err(none);
    }
    let at = if which > 0 { t.match_indices(&sep[..]).nth(n) } else { t.rmatch_indices(&sep[..]).nth(n) };
    let (at, _) = at.ok_or(none)?;
    Ok((t[..at].into(), t[at + sep.len()..].into()))
}

/// A text read as this user would type it.
fn parsed(cx: &Cx, n: &Node, kind: Kind, or: &'static str) -> Result<Val, Why> {
    cx.there(n)?;
    let t = cx.language.read(kind, cx.text(n)?.trim()).ok();
    t.and_then(|t| Val::of(kind, &t)).ok_or(Why::new(or))
}

fn month_end(y: i64, m: i64) -> Result<i64, Why> {
    m.checked_add(1).and_then(|m| day_of(y, m, 0)).ok_or(Why::new("no_date"))
}

/// So many months later; the last day where there is no such one.
fn in_months(day: i64, n: i64) -> Result<i64, Why> {
    let (y, m, d) = civil(day);
    let m = m.saturating_add(n);
    let end = month_end(y, m)?;
    Ok(day_of(y, m, d).filter(|d| *d <= end).unwrap_or(end))
}

fn holidays(cx: &Cx, n: Option<&Node>) -> Result<Option<std::sync::Arc<List>>, Why> {
    n.map(|n| cx.list(n)).transpose()
}

fn network_days(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (x, y) = (cx.day(&a[0])?, cx.day(&a[1])?);
    let (from, to) = (x.min(y), x.max(y));
    let weeks = (to - from + 1) / 7;
    let mut n = weeks * 5 + (from + weeks * 7..=to).filter(|d| weekday(*d) < 5).count() as i64;
    if let Some(free) = holidays(cx, a.get(2))? {
        for (i, v) in free.values.iter().enumerate() {
            let d = match v {
                Ok(Val::Date(d)) => *d,
                Ok(Val::Moment(m)) => m.div_euclid(DAY),
                _ => continue,
            };
            // One that is there twice counts once.
            let first = free.rows(&Val::Date(d)).first().is_none_or(|f| *f as usize == i);
            n -= i64::from(first && (from..=to).contains(&d) && weekday(d) < 5);
        }
    }
    whole(if x <= y { n } else { -n })
}

fn workday(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (mut d, mut left) = (cx.day(&a[0])?, cx.number(&a[1])?.trunc());
    let free = holidays(cx, a.get(2))?;
    let step = left.signum();
    while left != 0 {
        d += step;
        if !is_day(d) {
            return Err(Why::new("no_date"));
        }
        if weekday(d) < 5 && free.as_ref().is_none_or(|l| l.rows(&Val::Date(d)).is_empty()) {
            left -= step;
        }
    }
    Ok(Val::Date(d))
}

fn iso_week(d: i64) -> i64 {
    // That of its Thursday, which is in the year the week belongs to. The
    // last days there are have one in a year that is not.
    let thursday = d - weekday(d) + 3;
    let first = day_of(civil(thursday).0, 1, 1).unwrap_or(thursday);
    (thursday - first) / 7 + 1
}

fn week_num(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let d = cx.day(&a[0])?;
    let first = day_of(civil(d).0, 1, 1).ok_or(Why::new("no_date"))?;
    let before = match a.get(1).map(|n| cx.number(n)).transpose()?.map_or(1, Number::trunc) {
        1 => (weekday(first) + 1) % 7,
        2 => weekday(first),
        21 => return whole(iso_week(d)),
        _ => return Err(Why::new("bad_week_type")),
    };
    whole((d - first + before) / 7 + 1)
}

/// Since midnight.
fn seconds(cx: &Cx, n: &Node) -> Result<i64, Why> {
    Ok(match cx.there(n)? {
        Val::Moment(m) => m.rem_euclid(DAY) / 1_000_000,
        _ => 0,
    })
}

fn date_dif(cx: &Cx, a: &[Node]) -> Result<Val, Why> {
    let (from, to, unit) = (cx.day(&a[0])?, cx.day(&a[1])?, cx.text(&a[2])?.to_lowercase());
    if from > to {
        return Err(Why::new("wrong_order"));
    }
    let (x, y) = (civil(from), civil(to));
    let months = (y.0 - x.0) * 12 + y.1 - x.1 - i64::from(y.2 < x.2);
    whole(match &unit[..] {
        "y" => months / 12,
        "m" => months,
        "d" => to - from,
        "ym" => months % 12,
        "md" => to - in_months(from, months)?,
        "yd" => to - in_months(from, months / 12 * 12)?,
        _ => return Err(Why::new("bad_unit")),
    })
}

/// The numbers a function of money is given; those left out are 0.
fn given<const N: usize>(cx: &Cx, a: &[Node]) -> Result<[f64; N], Why> {
    let mut out = [0.0; N];
    for (o, n) in out.iter_mut().zip(a) {
        *o = cx.number(n)?.float();
    }
    Ok(out)
}

/// What 1 in each period grows to.
fn grown(r: f64, n: f64, when: f64) -> f64 {
    // As (1+r)^n - 1, but exact where the rate is small.
    let all = if r == 0.0 { n } else { (n * r.ln_1p()).exp_m1() / r };
    if when == 0.0 { all } else { all * (1.0 + r) }
}

fn future(r: f64, n: f64, payment: f64, pv: f64, when: f64) -> f64 {
    -(pv * (1.0 + r).powf(n) + payment * grown(r, n, when))
}

fn payment(r: f64, n: f64, pv: f64, fv: f64, when: f64) -> Result<f64, Why> {
    if r <= -1.0 {
        return Err(Why::new("bad_rate"));
    }
    let by = grown(r, n, when);
    if by == 0.0 { Err(Why::new("div0")) } else { Ok(-(pv * (1.0 + r).powf(n) + fv) / by) }
}

fn periods(r: f64, payment: f64, pv: f64, fv: f64, when: f64) -> Result<Val, Why> {
    if r == 0.0 {
        return if payment == 0.0 { Err(Why::new("div0")) } else { float(-(pv + fv) / payment) };
    }
    let p = if when == 0.0 { payment } else { payment * (1.0 + r) };
    let by = (p - fv * r) / (p + pv * r);
    // The payments do not even cover the interest.
    if r <= -1.0 || by.is_nan() || by <= 0.0 { Err(Why::new("never")) } else { float(by.ln() / r.ln_1p()) }
}

/// The interest within a payment, and the whole of it.
fn interest([r, which, n, pv, fv, when]: [f64; 6]) -> Result<(f64, f64), Why> {
    if which < 1.0 || which > n {
        return Err(Why::new("no_such_place"));
    }
    let all = payment(r, n, pv, fv, when)?;
    let owed = future(r, which - 1.0, all, pv, when);
    Ok(match when {
        0.0 => (owed * r, all),
        // Paid at once, before any interest.
        _ if which == 1.0 => (0.0, all),
        _ => (owed * r / (1.0 + r), all),
    })
}

fn flows(cx: &Cx, a: &[Node]) -> Result<Vec<f64>, Why> {
    Ok(some(cx.numbers(a)?)?.into_iter().map(Number::float).collect())
}

/// Of money that moves now, after one period, after two…
fn worth(r: f64, all: &[f64]) -> f64 {
    all.iter().rev().fold(0.0, |sum, v| sum / (1.0 + r) + v)
}

/// The rate at which `f` is 0: of several the nearest to 0.
fn solved(f: impl Fn(f64) -> f64) -> Result<Val, Why> {
    // Outwards from 0, in steps that grow, as rates are mostly small.
    let at = |i: i32| 1.1_f64.powi(i) * 1e-4 - 1e-4;
    let sides = [(1.0, 1000.0), (-1.0, 0.9999)];
    let mut found: Option<(f64, f64)> = None;
    for (sign, end) in sides {
        let mut i = 0;
        while at(i) < end {
            let (x, y) = (sign * at(i), sign * at(i + 1).min(end));
            let (a, b) = (f(x), f(y));
            if a.is_finite() && b.is_finite() && (a == 0.0 || (a < 0.0) != (b < 0.0)) {
                if found.is_none_or(|(o, _)| x.abs() < o.abs()) {
                    found = Some((x, y));
                }
                break;
            }
            i += 1;
        }
    }
    let (mut x, mut y) = found.ok_or(Why::new("no_rate"))?;
    let low = f(x) < 0.0;
    if f(x) == 0.0 {
        return float(x);
    }
    for _ in 0..200 {
        let m = f64::midpoint(x, y);
        if (f(m) < 0.0) == low { x = m } else { y = m }
    }
    // The last digits are those of the search.
    Number::from_float(y)?.round(12, Round::Near).map(Val::Number)
}
