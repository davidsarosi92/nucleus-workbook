// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The register of functions. One entry says all there is to know of one: the
//! library, the completion, the help and part of the tests are made from it.
//!
//! Names and behaviour are those of Excel, which people know; where ours
//! differs, the entry's text says so.

use super::far::List;
use super::number::{Number, Round};
use super::run::{Cx, over_long};
use super::syntax::Node;
use super::value::{DAY, Type, Val, Why, civil, day_of, is_day, weekday};
use super::{Known, Say, pattern};
use crate::Id;
use crate::kind::Kind;
use crate::typed::Language;

/// Where a function stands in the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    /// Counting with numbers.
    Mathematics,
    /// What many values are like.
    Statistics,
    /// Conditions.
    Logic,
    /// Texts.
    Text,
    /// Days and moments.
    Time,
    /// Other rows and sheets.
    Lookup,
    /// Loans and investments.
    Finance,
}

impl Category {
    /// Lasting.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mathematics => "mathematics",
            Self::Statistics => "statistics",
            Self::Logic => "logic",
            Self::Text => "text",
            Self::Time => "time",
            Self::Lookup => "lookup",
            Self::Finance => "finance",
        }
    }
}

/// What a parameter takes, and what an empty value is to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// A number; without it there is no result.
    Number,
    /// Numbers; empty ones are left out.
    Numbers,
    /// Numbers, days or moments, all of one type; empty ones are left out.
    Ordered,
    /// A day or a moment; without it there is no result.
    Day,
    /// Anything, as a text; an empty one is one of no letters.
    Text,
    /// Yes or no; an empty one is no.
    Truth,
    /// All rows of a column.
    Column,
    /// All rows of a column of numbers.
    NumberColumn,
    /// Anything.
    Any,
    /// Anything, and whole columns too.
    Many,
}

impl Takes {
    /// Whether nothing but a whole column may stand there.
    pub fn is_column(self) -> bool {
        matches!(self, Self::Column | Self::NumberColumn)
    }

    /// Whether a whole column may stand there.
    pub fn whole_too(self) -> bool {
        self.is_column() || matches!(self, Self::Numbers | Self::Ordered | Self::Many)
    }
}

/// A parameter.
pub struct Param {
    /// As the help shows it.
    pub name: Say,
    /// What may go into it.
    pub takes: Takes,
    /// Whether it can be left out.
    pub optional: bool,
}

/// The type of a result.
#[derive(Clone, Copy, Debug)]
pub enum Gives {
    /// Always this.
    One(Type),
    /// That of the arguments, from the first of these on, by so many; they
    /// have to be of one type.
    As(usize, usize),
}

/// How a function that takes many rows does so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rows {
    /// Added.
    Sum,
    /// Their mean.
    Average,
    /// The one in the middle.
    Median,
    /// The smallest or earliest.
    Min,
    /// The largest or latest.
    Max,
    /// Numbers and dates.
    Count,
    /// All that is not empty.
    CountAll,
}

/// A function.
pub struct Function {
    /// Lasting: what is stored.
    pub id: &'static str,
    /// As it is written.
    pub name: Say,
    /// Where it stands in the library.
    pub category: Category,
    /// What it does.
    pub text: Say,
    /// In order.
    pub params: &'static [Param],
    /// So many of the last parameters may be given again and again.
    pub repeat: usize,
    /// What it gives.
    pub gives: Gives,
    /// If it can take a column of many rows, how.
    pub rows: Option<Rows>,
    /// As it is stored, and its result in its one form.
    pub example: (&'static str, &'static str),
    /// Computes it. An argument is computed only when it is asked for.
    pub run: fn(&Cx, &[Node]) -> Result<Val, Why>,
}

impl std::fmt::Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.id)
    }
}

impl Function {
    /// The parameter an argument is for.
    pub fn param(&self, i: usize) -> Option<&Param> {
        let n = self.params.len();
        match i {
            i if i < n => Some(&self.params[i]),
            _ if self.repeat > 0 => Some(&self.params[n - self.repeat + (i - n) % self.repeat]),
            _ => None,
        }
    }

    /// Whether it can be called with `n` arguments.
    pub fn takes(&self, n: usize) -> bool {
        let least = self.params.iter().filter(|p| !p.optional).count();
        let whole = self.repeat < 2 || n.saturating_sub(self.params.len()).is_multiple_of(self.repeat);
        n >= least && (n <= self.params.len() || self.repeat > 0 && whole)
    }
}

/// By its lasting name.
pub fn by_id(id: &str) -> Option<&'static Function> {
    all().find(|f| f.id == id)
}

/// By a name as it is typed: the language's or the English one, whatever its
/// capitals and accents.
pub fn by_name(l: Language, name: &str) -> Option<&'static Function> {
    let plain = crate::alphabet::plain(name);
    let is = |l: Language| all().find(|f| crate::alphabet::plain(f.name.of(l)) == plain);
    is(l).or_else(|| is(Language::En))
}

pub(super) const fn p(hu: &'static str, en: &'static str, takes: Takes) -> Param {
    Param { name: Say(hu, en), takes, optional: false }
}

pub(super) const fn maybe(hu: &'static str, en: &'static str, takes: Takes) -> Param {
    Param { name: Say(hu, en), takes, optional: true }
}

pub(super) const NUMBER: Gives = Gives::One(Type::Number);
pub(super) const TEXT: Gives = Gives::One(Type::Text);
pub(super) const TRUTH: Gives = Gives::One(Type::Truth);
pub(super) const DATE: Gives = Gives::One(Type::Date);

/// The columns in the examples of functions that look things up.
pub fn example_columns(l: Language) -> Vec<Known> {
    let of = |(i, (sheet, name)): (usize, (Say, Say))| Known {
        id: Id((i as u128 + 1).to_be_bytes()),
        name: name.of(l).into(),
        sheet: sheet.of(l).into(),
        near: false,
        kind: Kind::Text,
        field: String::new(),
        formula: None,
        marks: None,
        out: None,
        deleted: false,
    };
    let (goods, orders) = (Say("Áruk", "Goods"), Say("Rendelések", "Orders"));
    let all = [
        (goods, Say("Név", "Name")),
        (goods, Say("Ár", "Price")),
        (orders, Say("Vevő", "Customer")),
        (orders, Say("Összeg", "Total")),
    ];
    all.into_iter().enumerate().map(of).collect()
}

/// The rows of a column that a condition holds in: a value, or as a text
/// `>5`, `<>Anna`, `Bolt*`.
pub(super) fn holding(cx: &Cx, list: &List, by: &Val) -> Result<Vec<u32>, Why> {
    let Val::Text(t) = by else { return Ok(list.rows(by).to_vec()) };
    let signs = [">=", "<=", "<>", ">", "<", "="];
    let sign = signs.into_iter().find(|s| t.starts_with(s)).unwrap_or("");
    let rest = &t[sign.len()..];
    let all = list.values.iter().enumerate().filter_map(|(i, v)| Some((i as u32, v.as_ref().ok()?)));
    let Some(first) = all.clone().map(|v| v.1).find(|v| !v.is_empty()) else { return Ok(vec![]) };
    let kind = match first {
        Val::Number(_) => Kind::Number,
        Val::Date(_) => Kind::Date,
        Val::Moment(_) => Kind::Moment,
        Val::Truth(_) => Kind::Truth,
        _ => Kind::Text,
    };
    if rest.is_empty() {
        // `=` finds the empty ones, `<>` the others.
        return Ok(all.filter(|v| v.1.is_empty() == (sign != "<>")).map(|v| v.0).collect());
    }
    if kind == Kind::Text && matches!(sign, "" | "=" | "<>") && rest.contains(['*', '?']) {
        let like: Vec<char> = rest.to_lowercase().chars().collect();
        let is =
            |v: &Val| matches!(v, Val::Text(t) if wild(&like, &t.to_lowercase().chars().collect::<Vec<_>>()));
        return Ok(all.filter(|v| is(v.1) == (sign != "<>")).map(|v| v.0).collect());
    }
    // A date may be meant by a day where the column has moments.
    let read = |k: Kind| cx.language.read(k, rest).ok().and_then(|t| Val::of(k, &t));
    let want = read(kind).or_else(|| read(Kind::Date).filter(|_| kind == Kind::Moment));
    let Some(want) = want else {
        // As a value it is only not there; compared it makes no sense.
        return if matches!(sign, "" | "=") { Ok(vec![]) } else { Err(Why::new("bad_condition")) };
    };
    if matches!(sign, "" | "=") {
        return Ok(list.rows(&want).to_vec());
    }
    let holds = |v: &Val| {
        if sign == "<>" {
            return !v.same(&want);
        }
        let is = v.order(&want, cx.language);
        !v.is_empty()
            && match sign {
                ">=" => is.is_ge(),
                "<=" => is.is_le(),
                ">" => is.is_gt(),
                _ => is.is_lt(),
            }
    };
    Ok(all.filter(|v| holds(v.1)).map(|v| v.0).collect())
}

/// Whether a text is as a pattern says: `*` is anything, `?` one sign.
pub(super) fn wild(like: &[char], t: &[char]) -> bool {
    let (mut p, mut i, mut back) = (0, 0, None);
    while i < t.len() {
        match like.get(p) {
            Some('*') => {
                back = Some((p, i));
                p += 1;
            }
            Some(c) if *c == '?' || *c == t[i] => {
                p += 1;
                i += 1;
            }
            _ => match back {
                Some((star, at)) => {
                    back = Some((star, at + 1));
                    p = star + 1;
                    i = at + 1;
                }
                None => return false,
            },
        }
    }
    like[p..].iter().all(|c| *c == '*')
}

/// The numbers in the rows a condition holds in.
fn chosen(cx: &Cx, a: &[Node], by: &Val) -> Result<Vec<Number>, Why> {
    let of = cx.list(a.get(2).unwrap_or(&a[0]))?;
    let mut out = vec![];
    for i in holding(cx, &*cx.list(&a[0])?, by)? {
        match of.values.get(i as usize) {
            Some(Ok(Val::Number(n))) => out.push(*n),
            Some(Err(w)) if w.code != "empty" => return Err(w.clone()),
            _ => {}
        }
    }
    Ok(out)
}

/// A condition's value: without it there is no result.
pub(super) fn by(cx: &Cx, n: &Node) -> Result<Val, Why> {
    cx.there(n)
}

/// All there are, in the order of the library.
pub fn all() -> impl Iterator<Item = &'static Function> + Clone {
    FUNCTIONS.iter().chain(super::more::MORE)
}

/// The first ones; the others are in `more`.
static FUNCTIONS: &[Function] = &[
    Function {
        id: "sum",
        name: Say("SZUM", "SUM"),
        category: Category::Mathematics,
        text: Say("Összeadja a számokat. Az üreseket kihagyja.", "Adds numbers. Empty ones are left out."),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: Some(Rows::Sum),
        example: ("sum(1,2,3.5)", "6.5"),
        run: |cx, a| cx.numbers(a)?.into_iter().try_fold(Number::ZERO, Number::plus).map(Val::Number),
    },
    Function {
        id: "round",
        name: Say("KEREKÍTÉS", "ROUND"),
        category: Category::Mathematics,
        text: Say(
            "Kerekít ennyi tizedesjegyre; a felet a nullától távolabb.",
            "Rounds to so many decimals; a half goes away from zero.",
        ),
        params: &[p("szám", "number", Takes::Number), p("tizedesjegyek", "decimals", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("round(2.345,2)", "2.35"),
        run: |cx, a| rounded(cx, a, Round::Near),
    },
    Function {
        id: "round_up",
        name: Say("KEREK.FEL", "ROUNDUP"),
        category: Category::Mathematics,
        text: Say("Kerekít, mindig a nullától távolabb.", "Rounds, always away from zero."),
        params: &[p("szám", "number", Takes::Number), p("tizedesjegyek", "decimals", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("round_up(2.341,2)", "2.35"),
        run: |cx, a| rounded(cx, a, Round::Up),
    },
    Function {
        id: "round_down",
        name: Say("KEREK.LE", "ROUNDDOWN"),
        category: Category::Mathematics,
        text: Say("Kerekít, mindig a nulla felé.", "Rounds, always towards zero."),
        params: &[p("szám", "number", Takes::Number), p("tizedesjegyek", "decimals", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("round_down(2.349,2)", "2.34"),
        run: |cx, a| rounded(cx, a, Round::Down),
    },
    Function {
        id: "abs",
        name: Say("ABS", "ABS"),
        category: Category::Mathematics,
        text: Say("A szám az előjele nélkül.", "A number without its sign."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("abs(-7.5)", "7.5"),
        run: |cx, a| Ok(Val::Number(cx.number(&a[0])?.abs())),
    },
    Function {
        id: "mod",
        name: Say("MARADÉK", "MOD"),
        category: Category::Mathematics,
        text: Say(
            "Az osztás maradéka; előjele az osztóé.",
            "What is left after a division; it has the sign of the divisor.",
        ),
        params: &[p("szám", "number", Takes::Number), p("osztó", "divisor", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("mod(-7,3)", "2"),
        run: |cx, a| cx.number(&a[0])?.rest(cx.number(&a[1])?).map(Val::Number),
    },
    Function {
        id: "power",
        name: Say("HATVÁNY", "POWER"),
        category: Category::Mathematics,
        text: Say("A szám hatványa.", "A number raised to a power."),
        params: &[p("szám", "number", Takes::Number), p("kitevő", "power", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("power(2,10)", "1024"),
        run: |cx, a| cx.number(&a[0])?.power(cx.number(&a[1])?).map(Val::Number),
    },
    Function {
        id: "sqrt",
        name: Say("GYÖK", "SQRT"),
        category: Category::Mathematics,
        text: Say("A szám négyzetgyöke.", "The square root of a number."),
        params: &[p("szám", "number", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("sqrt(16)", "4"),
        run: |cx, a| cx.number(&a[0])?.root().map(Val::Number),
    },
    Function {
        id: "average",
        name: Say("ÁTLAG", "AVERAGE"),
        category: Category::Statistics,
        text: Say("A számok átlaga. Az üreseket kihagyja.", "The mean of numbers. Empty ones are left out."),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: Some(Rows::Average),
        example: ("average(1,2,6)", "3"),
        run: |cx, a| mean(&cx.numbers(a)?).map(Val::Number),
    },
    Function {
        id: "min",
        name: Say("MIN", "MIN"),
        category: Category::Statistics,
        text: Say(
            "A legkisebb szám vagy a legkorábbi dátum. Az üreseket kihagyja.",
            "The smallest number or the earliest date. Empty ones are left out.",
        ),
        params: &[p("érték", "value", Takes::Ordered)],
        repeat: 1,
        gives: Gives::As(0, 1),
        rows: Some(Rows::Min),
        example: ("min(3,1,2)", "1"),
        run: |cx, a| Ok(cx.all(a)?.into_iter().min_by(|a, b| a.order(b, cx.language)).unwrap_or(Val::Empty)),
    },
    Function {
        id: "max",
        name: Say("MAX", "MAX"),
        category: Category::Statistics,
        text: Say(
            "A legnagyobb szám vagy a legkésőbbi dátum. Az üreseket kihagyja.",
            "The largest number or the latest date. Empty ones are left out.",
        ),
        params: &[p("érték", "value", Takes::Ordered)],
        repeat: 1,
        gives: Gives::As(0, 1),
        rows: Some(Rows::Max),
        example: ("max(3,1,2)", "3"),
        run: |cx, a| Ok(cx.all(a)?.into_iter().max_by(|a, b| a.order(b, cx.language)).unwrap_or(Val::Empty)),
    },
    Function {
        id: "count",
        name: Say("DARAB", "COUNT"),
        category: Category::Statistics,
        text: Say("Hány szám vagy dátum van.", "How many numbers or dates there are."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 1,
        gives: NUMBER,
        rows: Some(Rows::Count),
        example: ("count(1,\"a\",3)", "2"),
        run: |cx, a| {
            let is = |v: &Result<Val, _>| matches!(v, Ok(Val::Number(_) | Val::Date(_) | Val::Moment(_)));
            Ok(Val::Number(Number::whole(cx.every(a).iter().filter(|v| is(v)).count() as i64)))
        },
    },
    Function {
        id: "count_all",
        name: Say("DARAB2", "COUNTA"),
        category: Category::Statistics,
        text: Say("Hány érték nem üres.", "How many values are not empty."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 1,
        gives: NUMBER,
        rows: Some(Rows::CountAll),
        example: ("count_all(1,\"a\",\"\")", "2"),
        run: |cx, a| Ok(Val::Number(Number::whole(cx.all(a)?.len() as i64))),
    },
    Function {
        id: "median",
        name: Say("MEDIÁN", "MEDIAN"),
        category: Category::Statistics,
        text: Say(
            "A középső szám nagyság szerint. Az üreseket kihagyja.",
            "The number in the middle by size. Empty ones are left out.",
        ),
        params: &[p("szám", "number", Takes::Numbers)],
        repeat: 1,
        gives: NUMBER,
        rows: Some(Rows::Median),
        example: ("median(1,9,2,4)", "3"),
        run: |cx, a| middle(cx.numbers(a)?).map(Val::Number),
    },
    Function {
        id: "if",
        name: Say("HA", "IF"),
        category: Category::Logic,
        text: Say(
            "Az egyik érték, ha a feltétel igaz, különben a másik; anélkül üres.",
            "One value if a condition holds, else the other; without that, empty.",
        ),
        params: &[
            p("feltétel", "condition", Takes::Truth),
            p("ha igaz", "if true", Takes::Any),
            maybe("ha nem", "if not", Takes::Any),
        ],
        repeat: 0,
        gives: Gives::As(1, 1),
        rows: None,
        example: ("if(5>3,\"more\",\"less\")", "more"),
        run: |cx, a| {
            if cx.truth(&a[0])? { cx.value(&a[1]) } else { a.get(2).map_or(Ok(Val::Empty), |n| cx.value(n)) }
        },
    },
    Function {
        id: "ifs",
        name: Say("HAELSŐIGAZ", "IFS"),
        category: Category::Logic,
        text: Say(
            "Az első igaz feltételhez tartozó érték.",
            "The value that belongs to the first condition that holds.",
        ),
        params: &[p("feltétel", "condition", Takes::Truth), p("érték", "value", Takes::Any)],
        repeat: 2,
        gives: Gives::As(1, 2),
        rows: None,
        example: ("ifs(1>2,\"a\",2>1,\"b\")", "b"),
        run: |cx, a| {
            for two in a.chunks(2) {
                if cx.truth(&two[0])? {
                    return cx.value(&two[1]);
                }
            }
            Err(Why::new("none_holds"))
        },
    },
    Function {
        id: "and",
        name: Say("ÉS", "AND"),
        category: Category::Logic,
        text: Say("Igaz, ha mindegyik feltétel igaz.", "True if all conditions hold."),
        params: &[p("feltétel", "condition", Takes::Truth)],
        repeat: 1,
        gives: TRUTH,
        rows: None,
        example: ("and(1<2,2<3)", "true"),
        run: |cx, a| {
            for n in a {
                if !cx.truth(n)? {
                    return Ok(Val::Truth(false));
                }
            }
            Ok(Val::Truth(true))
        },
    },
    Function {
        id: "or",
        name: Say("VAGY", "OR"),
        category: Category::Logic,
        text: Say("Igaz, ha legalább az egyik feltétel igaz.", "True if at least one condition holds."),
        params: &[p("feltétel", "condition", Takes::Truth)],
        repeat: 1,
        gives: TRUTH,
        rows: None,
        example: ("or(1>2,2<3)", "true"),
        run: |cx, a| {
            for n in a {
                if cx.truth(n)? {
                    return Ok(Val::Truth(true));
                }
            }
            Ok(Val::Truth(false))
        },
    },
    Function {
        id: "not",
        name: Say("NEM", "NOT"),
        category: Category::Logic,
        text: Say("Igaz, ha a feltétel nem igaz.", "True if a condition does not hold."),
        params: &[p("feltétel", "condition", Takes::Truth)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("not(1>2)", "true"),
        run: |cx, a| Ok(Val::Truth(!cx.truth(&a[0])?)),
    },
    Function {
        id: "if_error",
        name: Say("HAHIBA", "IFERROR"),
        category: Category::Logic,
        text: Say(
            "Az érték, vagy ha nem számítható ki, a másik.",
            "A value, or the other one if it cannot be computed.",
        ),
        params: &[p("érték", "value", Takes::Any), p("ha hiba", "if error", Takes::Any)],
        repeat: 0,
        gives: Gives::As(0, 1),
        rows: None,
        example: ("if_error(1/0,0)", "0"),
        run: |cx, a| cx.value(&a[0]).or_else(|_| cx.value(&a[1])),
    },
    Function {
        id: "is_blank",
        name: Say("ÜRES", "ISBLANK"),
        category: Category::Logic,
        text: Say("Igaz, ha az érték üres.", "True if a value is empty."),
        params: &[p("érték", "value", Takes::Any)],
        repeat: 0,
        gives: TRUTH,
        rows: None,
        example: ("is_blank(\"\")", "true"),
        run: |cx, a| Ok(Val::Truth(cx.value(&a[0])?.is_empty())),
    },
    Function {
        id: "concat",
        name: Say("FŰZ", "CONCAT"),
        category: Category::Text,
        text: Say("Egymás után írja a szövegeket.", "Writes texts one after the other."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 1,
        gives: TEXT,
        rows: None,
        example: ("concat(\"No. \",12)", "No. 12"),
        run: |cx, a| {
            let mut out = String::new();
            for n in a {
                out.push_str(&cx.text(n)?);
                over_long(out.len())?;
            }
            Ok(Val::Text(out))
        },
    },
    Function {
        id: "left",
        name: Say("BAL", "LEFT"),
        category: Category::Text,
        text: Say(
            "A szöveg eleje: ennyi karakter, vagy egy.",
            "The start of a text: so many characters, or one.",
        ),
        params: &[p("szöveg", "text", Takes::Text), maybe("hossz", "length", Takes::Number)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("left(\"Budapest\",4)", "Buda"),
        run: |cx, a| {
            let n = length(cx, a.get(1))?;
            Ok(Val::Text(cx.text(&a[0])?.chars().take(n).collect()))
        },
    },
    Function {
        id: "right",
        name: Say("JOBB", "RIGHT"),
        category: Category::Text,
        text: Say(
            "A szöveg vége: ennyi karakter, vagy egy.",
            "The end of a text: so many characters, or one.",
        ),
        params: &[p("szöveg", "text", Takes::Text), maybe("hossz", "length", Takes::Number)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("right(\"Budapest\",4)", "pest"),
        run: |cx, a| {
            let (t, n) = (cx.text(&a[0])?, length(cx, a.get(1))?);
            let skip = t.chars().count().saturating_sub(n);
            Ok(Val::Text(t.chars().skip(skip).collect()))
        },
    },
    Function {
        id: "mid",
        name: Say("KÖZÉP", "MID"),
        category: Category::Text,
        text: Say(
            "A szöveg része: az ennyiedik karaktertől ennyi.",
            "Part of a text: from this character on, so many.",
        ),
        params: &[
            p("szöveg", "text", Takes::Text),
            p("kezdet", "start", Takes::Number),
            p("hossz", "length", Takes::Number),
        ],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("mid(\"Budapest\",3,2)", "da"),
        run: |cx, a| {
            let from = cx.number(&a[1])?.trunc();
            let from = usize::try_from(from - 1).map_err(|_| Why::new("bad_start"))?;
            let n = length(cx, a.get(2))?;
            Ok(Val::Text(cx.text(&a[0])?.chars().skip(from).take(n).collect()))
        },
    },
    Function {
        id: "len",
        name: Say("HOSSZ", "LEN"),
        category: Category::Text,
        text: Say("Hány karakterből áll a szöveg.", "How many characters a text has."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("len(\"alma\")", "4"),
        run: |cx, a| Ok(Val::Number(Number::whole(cx.text(&a[0])?.chars().count() as i64))),
    },
    Function {
        id: "trim",
        name: Say("KIMETSZ", "TRIM"),
        category: Category::Text,
        text: Say(
            "Elhagyja a szóközöket a szöveg két végéről, és belül egyet hagy.",
            "Drops the spaces at both ends of a text, and leaves one between words.",
        ),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("trim(\"  a   b \")", "a b"),
        run: |cx, a| {
            let t = cx.text(&a[0])?;
            Ok(Val::Text(t.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")))
        },
    },
    Function {
        id: "upper",
        name: Say("NAGYBETŰS", "UPPER"),
        category: Category::Text,
        text: Say("Csupa nagybetűvel.", "In capitals."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("upper(\"őz\")", "ŐZ"),
        run: |cx, a| Ok(Val::Text(cx.text(&a[0])?.to_uppercase())),
    },
    Function {
        id: "lower",
        name: Say("KISBETŰS", "LOWER"),
        category: Category::Text,
        text: Say("Csupa kisbetűvel.", "In small letters."),
        params: &[p("szöveg", "text", Takes::Text)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("lower(\"ŐZ\")", "őz"),
        run: |cx, a| Ok(Val::Text(cx.text(&a[0])?.to_lowercase())),
    },
    Function {
        id: "substitute",
        name: Say("HELYETTE", "SUBSTITUTE"),
        category: Category::Text,
        text: Say(
            "Kicserél egy szövegrészt mindenhol, vagy csak az ennyiedik helyen.",
            "Replaces a part of a text everywhere, or only the time given.",
        ),
        params: &[
            p("szöveg", "text", Takes::Text),
            p("mit", "what", Takes::Text),
            p("mire", "with", Takes::Text),
            maybe("hányadikat", "which", Takes::Number),
        ],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("substitute(\"a-b-c\",\"-\",\"+\",2)", "a-b+c"),
        run: |cx, a| {
            let (t, old, new) = (cx.text(&a[0])?, cx.text(&a[1])?, cx.text(&a[2])?);
            let which = a.get(3).map(|n| cx.number(n)).transpose()?.map(Number::trunc);
            if which.is_some_and(|w| w < 1) {
                return Err(Why::new("bad_start"));
            }
            if old.is_empty() {
                return Ok(Val::Text(t));
            }
            let mut out = String::new();
            let mut rest = 0;
            for (i, (at, _)) in t.match_indices(&old[..]).enumerate() {
                if which.is_none_or(|w| w == i as i64 + 1) {
                    out.push_str(&t[rest..at]);
                    out.push_str(&new);
                    rest = at + old.len();
                    over_long(out.len())?;
                }
            }
            out.push_str(&t[rest..]);
            Ok(Val::Text(out))
        },
    },
    Function {
        id: "text",
        name: Say("SZÖVEG", "TEXT"),
        category: Category::Text,
        text: Say(
            "Szám vagy dátum szövegként, a minta formájában: 0 # , . % illetve y m d h s, minden nyelven így.",
            "A number or a date as a text in the form of a pattern: 0 # , . % or y m d h s, so in every language.",
        ),
        params: &[p("érték", "value", Takes::Any), p("minta", "pattern", Takes::Text)],
        repeat: 0,
        gives: TEXT,
        rows: None,
        example: ("text(date(2026,12,30),\"yyyy/mm/dd\")", "2026/12/30"),
        run: |cx, a| pattern::text(&cx.value(&a[0])?, &cx.text(&a[1])?, cx.language).map(Val::Text),
    },
    Function {
        id: "today",
        name: Say("MA", "TODAY"),
        category: Category::Time,
        text: Say("A mai nap.", "The day it is."),
        params: &[],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("today()", "2026-12-30"),
        run: |cx, _| Ok(Val::Date(cx.now.div_euclid(DAY))),
    },
    Function {
        id: "now",
        name: Say("MOST", "NOW"),
        category: Category::Time,
        text: Say("A mai nap és az idő.", "The day and the time it is."),
        params: &[],
        repeat: 0,
        gives: Gives::One(Type::Moment),
        rows: None,
        example: ("now()", "2026-12-30 14:05:00"),
        run: |cx, _| Ok(Val::Moment(cx.now)),
    },
    Function {
        id: "year",
        name: Say("ÉV", "YEAR"),
        category: Category::Time,
        text: Say("A dátum éve.", "The year of a date."),
        params: &[p("dátum", "date", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("year(date(2026,12,30))", "2026"),
        run: |cx, a| Ok(Val::Number(Number::whole(civil(cx.day(&a[0])?).0))),
    },
    Function {
        id: "month",
        name: Say("HÓNAP", "MONTH"),
        category: Category::Time,
        text: Say("A dátum hónapja, 1-től 12-ig.", "The month of a date, 1 to 12."),
        params: &[p("dátum", "date", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("month(date(2026,12,30))", "12"),
        run: |cx, a| Ok(Val::Number(Number::whole(civil(cx.day(&a[0])?).1))),
    },
    Function {
        id: "day",
        name: Say("NAP", "DAY"),
        category: Category::Time,
        text: Say("A dátum napja a hónapban.", "The day of a date in its month."),
        params: &[p("dátum", "date", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("day(date(2026,12,30))", "30"),
        run: |cx, a| Ok(Val::Number(Number::whole(civil(cx.day(&a[0])?).2))),
    },
    Function {
        id: "date",
        name: Say("DÁTUM", "DATE"),
        category: Category::Time,
        text: Say(
            "Dátum az évből, hónapból és napból. A túl nagy hónap vagy nap a következőbe megy át.",
            "A date of a year, a month and a day. A month or day too large goes on into the next.",
        ),
        params: &[
            p("év", "year", Takes::Number),
            p("hónap", "month", Takes::Number),
            p("nap", "day", Takes::Number),
        ],
        repeat: 0,
        gives: DATE,
        rows: None,
        example: ("date(2026,14,1)", "2027-02-01"),
        run: |cx, a| {
            let n = |i: usize| cx.number(&a[i]).map(|n| n.trunc().clamp(-10_000_000, 10_000_000));
            day_of(n(0)?, n(1)?, n(2)?).map(Val::Date).ok_or(Why::new("no_date"))
        },
    },
    Function {
        id: "weekday",
        name: Say("HÉT.NAPJA", "WEEKDAY"),
        category: Category::Time,
        text: Say(
            "Hányadik nap a héten. Típus: 1 vagy semmi: vasárnap az 1; 2: hétfő az 1; 3: hétfő a 0.",
            "Which day of the week. Type: 1 or none: Sunday is 1; 2: Monday is 1; 3: Monday is 0.",
        ),
        params: &[p("dátum", "date", Takes::Day), maybe("típus", "type", Takes::Number)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("weekday(date(2026,12,30),2)", "3"),
        run: |cx, a| {
            let d = weekday(cx.day(&a[0])?);
            let n = match a.get(1).map(|n| cx.number(n)).transpose()?.map_or(1, Number::trunc) {
                1 => (d + 1) % 7 + 1,
                2 => d + 1,
                3 => d,
                _ => return Err(Why::new("bad_type")),
            };
            Ok(Val::Number(Number::whole(n)))
        },
    },
    Function {
        id: "days",
        name: Say("NAPOK", "DAYS"),
        category: Category::Time,
        text: Say("Hány nap telik el a kezdettől a végéig.", "How many days pass from the start to the end."),
        params: &[p("vége", "end", Takes::Day), p("kezdete", "start", Takes::Day)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("days(date(2026,12,30),date(2026,12,1))", "29"),
        run: |cx, a| Ok(Val::Number(Number::whole(cx.day(&a[0])? - cx.day(&a[1])?))),
    },
    Function {
        id: "xlookup",
        name: Say("XKERES", "XLOOKUP"),
        category: Category::Lookup,
        text: Say(
            "Megkeres egy értéket egy lap oszlopában, és ugyanannak a sornak egy másik értékét adja. Az elsőt, ha több is van.",
            "Finds a value in a column of a sheet, and gives another one of the same row. The first, if there are more.",
        ),
        params: &[
            p("keresett érték", "value", Takes::Any),
            p("miben", "look in", Takes::Column),
            p("mit ad", "give", Takes::Column),
            maybe("ha nincs", "if none", Takes::Any),
        ],
        repeat: 0,
        gives: Gives::As(2, 1),
        rows: None,
        example: (
            "xlookup(\"Bolt\",{00000000000000000000000000000001}[],{00000000000000000000000000000002}[])",
            "25",
        ),
        run: |cx, a| {
            let v = by(cx, &a[0])?;
            match cx.list(&a[1])?.rows(&v).first() {
                Some(i) => cx.list(&a[2])?.values.get(*i as usize).cloned().unwrap_or(Ok(Val::Empty)),
                None => a.get(3).map_or(Err(Why::new("not_found")), |n| cx.value(n)),
            }
        },
    },
    Function {
        id: "sum_if",
        name: Say("SZUMHA", "SUMIF"),
        category: Category::Lookup,
        text: Say(
            "Azokat a számokat adja össze, amelyeknek a sorában teljesül a feltétel. A feltétel egy érték, vagy szövegként például \">5\" vagy \"Cs*\".",
            "Adds the numbers of the rows a condition holds in. The condition is a value, or a text such as \">5\" or \"Bo*\".",
        ),
        params: &[
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
            maybe("mit ad össze", "add", Takes::Column),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: (
            "sum_if({00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[])",
            "1200",
        ),
        run: |cx, a| {
            let v = by(cx, &a[1])?;
            cx.once(&a[0], Some(&v), || {
                chosen(cx, a, &v)?.into_iter().try_fold(Number::ZERO, Number::plus).map(Val::Number)
            })
        },
    },
    Function {
        id: "count_if",
        name: Say("DARABTELI", "COUNTIF"),
        category: Category::Lookup,
        text: Say(
            "Hány sorban teljesül a feltétel. A feltétel egy érték, vagy szövegként például \">5\" vagy \"Cs*\".",
            "In how many rows a condition holds. It is a value, or a text such as \">5\" or \"Bo*\".",
        ),
        params: &[p("miben", "look in", Takes::Column), p("feltétel", "condition", Takes::Any)],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: ("count_if({00000000000000000000000000000003}[],\"Anna\")", "3"),
        run: |cx, a| {
            let v = by(cx, &a[1])?;
            cx.once(&a[0], Some(&v), || {
                Ok(Val::Number(Number::whole(holding(cx, &*cx.list(&a[0])?, &v)?.len() as i64)))
            })
        },
    },
    Function {
        id: "average_if",
        name: Say("ÁTLAGHA", "AVERAGEIF"),
        category: Category::Lookup,
        text: Say(
            "Azoknak a számoknak az átlaga, amelyeknek a sorában teljesül a feltétel.",
            "The mean of the numbers of the rows a condition holds in.",
        ),
        params: &[
            p("miben", "look in", Takes::Column),
            p("feltétel", "condition", Takes::Any),
            maybe("minek az átlaga", "mean of", Takes::Column),
        ],
        repeat: 0,
        gives: NUMBER,
        rows: None,
        example: (
            "average_if({00000000000000000000000000000003}[],\"Anna\",{00000000000000000000000000000004}[])",
            "400",
        ),
        run: |cx, a| {
            let v = by(cx, &a[1])?;
            cx.once(&a[0], Some(&v), || mean(&chosen(cx, a, &v)?).map(Val::Number))
        },
    },
];

fn rounded(cx: &Cx, a: &[Node], how: Round) -> Result<Val, Why> {
    cx.number(&a[0])?.round(cx.number(&a[1])?.trunc(), how).map(Val::Number)
}

/// A length given, or 1.
pub(super) fn length(cx: &Cx, n: Option<&Node>) -> Result<usize, Why> {
    let n = n.map(|n| cx.number(n)).transpose()?.map_or(1, Number::trunc);
    usize::try_from(n).map_err(|_| Why::new("bad_length"))
}

/// Of some numbers.
pub fn mean(all: &[Number]) -> Result<Number, Why> {
    if all.is_empty() {
        return Err(Why::new("no_values"));
    }
    all.iter().copied().try_fold(Number::ZERO, Number::plus)?.over(Number::whole(all.len() as i64))
}

/// The one in the middle, or the mean of the two there.
pub fn middle(mut all: Vec<Number>) -> Result<Number, Why> {
    all.sort_by(|a, b| a.order(*b));
    let n = all.len();
    if n % 2 == 1 {
        Ok(all[n / 2])
    } else {
        mean(&all[n.max(1) / 2 - usize::from(n > 0)..(n / 2 + 1).min(n)])
    }
}

/// A day some days later; parts of a day do not count for one.
pub fn later(day: i64, by: Number) -> Result<Val, Why> {
    let d = day.checked_add(by.trunc()).filter(|d| is_day(*d));
    d.map(Val::Date).ok_or(Why::new("no_date"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn no_name_means_two_functions() {
        for l in [Language::Hu, Language::En] {
            let mut names: HashMap<String, &str> = HashMap::new();
            for f in all() {
                for n in [f.name.of(l), f.name.of(Language::En)] {
                    let was = names.insert(crate::alphabet::plain(n), f.id);
                    assert!(was.is_none_or(|w| w == f.id), "{n}: {was:?} and {}", f.id);
                    assert!(std::ptr::eq(by_name(l, n).unwrap(), f));
                }
            }
        }
        assert_eq!(by_name(Language::Hu, "atlag").unwrap().id, "average");
        assert!(by_name(Language::En, "ATLAG").is_none());
        let ids: std::collections::HashSet<_> = all().map(|f| f.id).collect();
        assert_eq!(ids.len(), all().count());
    }

    #[test]
    fn so_many_arguments_are_taken() {
        let takes = |id: &str| (0..9).filter(|n| by_id(id).unwrap().takes(*n)).collect::<Vec<_>>();
        assert_eq!(takes("sum"), [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(takes("ifs"), [2, 4, 6, 8]);
        assert_eq!(takes("if"), [2, 3]);
        assert_eq!(takes("today"), [0]);
    }
}
