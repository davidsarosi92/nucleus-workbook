// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Templates: workbooks without data, to begin others with. Any workbook can
//! be saved as one, and a few come with the program.

use crate::Id;
use crate::again::Source;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::look::Look;
use crate::place::Place;
use crate::step::{Column, Saved, Sheet, Step};
use crate::style::{Style, Target};
use crate::typed::Language;
use crate::workbook::Workbook;

/// The extension of a template's file.
pub const EXTENSION: &str = "ncwt";

impl Workbook {
    /// Another workbook with its sheets, columns, rules, looks and ways of
    /// looking, but none of its rows: what is filtered by is a value too, and
    /// stays out.
    pub fn without_rows(&self) -> Result<Self, Fault> {
        let mut steps = vec![];
        let look = |l: &Look| Look { filters: vec![], ..l.clone() };
        for s in self.sheets() {
            steps.extend([Step::Table(s.id), Step::Sheet(s.clone())]);
            for c in self.columns(s.id) {
                steps.push(Step::Field { sheet: s.id, field: c.field.clone(), kind: c.kind });
                // Without rows nothing is a cell's own; free cells have a place for it.
                let marks = c.marks.clone().filter(|_| c.kind == Kind::Free);
                if let Some(field) = marks.clone() {
                    steps.push(Step::Field { sheet: s.id, field, kind: Kind::Text });
                }
                steps.push(Step::Column(Column { marks, ..c.clone() }));
            }
            let views = self.every_saved().filter(|v| v.sheet == s.id && !v.deleted);
            steps.extend(views.map(|v| Step::View(Saved { look: look(&v.look), ..v.clone() })));
            steps.extend(self.pages_of(s.id).cloned().map(Step::Page));
            if let Some(shape) = self.shape(s.id) {
                // What is filtered or computed can tell of the rows.
                let mut shape = shape.clone();
                shape.ask.filters.clear();
                shape.ask.only = None;
                steps.push(Step::Shape { sheet: s.id, shape: Some(shape) });
            }
            // Where a sheet is linked to is not for others either.
            if let Some(from) = self.source(s.id).filter(|f| f.link.is_none()) {
                // The file's name may tell whose it was.
                let source = Source { file: String::new(), ..from.clone() };
                steps.push(Step::Source { sheet: s.id, source: Some(source) });
            }
            let styles: Vec<(Target, Style)> = self
                .wide_styles()
                .iter()
                .filter(|(t, _)| match t {
                    Target::Sheet(id) => *id == s.id,
                    Target::Column(id) => self.columns(s.id).any(|c| c.id == *id),
                    _ => false,
                })
                .map(|(t, s)| (*t, s.clone()))
                .collect();
            steps.push(Step::Styles { sheet: s.id, styles });
            steps.extend(self.conditions_of(s.id).cloned().map(Step::Condition));
        }
        steps.extend(self.named.iter().filter(|n| !n.deleted).cloned().map(Step::Named));
        if let (Some(s), Some(first)) = (self.wide_styles().get(&Target::Book), self.sheets().next()) {
            steps.push(Step::Styles { sheet: first.id, styles: vec![(Target::Book, s.clone())] });
        }
        let mut new = Self::in_memory()?;
        new.go(steps)?;
        Ok(new)
    }
}

/// Those that come with the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Own {
    /// What there is, and what came and went.
    Stock,
    /// Who ordered what, and what became of it.
    Orders,
    /// Who worked when.
    WorkingTime,
}

/// A column: its name in English and Hungarian, what it holds, what can be
/// chosen, how it looks, and how wide it is.
struct Col {
    name: (&'static str, &'static str),
    kind: Kind,
    choices: &'static [(&'static str, &'static str)],
    style: &'static [(&'static str, &'static str)],
    width: f64,
    rules: fn(&mut Rules),
}

const fn col(en: &'static str, hu: &'static str, kind: Kind, width: f64) -> Col {
    Col { name: (en, hu), kind, choices: &[], style: &[], width, rules: |_| {} }
}

const fn choice(en: &'static str, hu: &'static str, choices: &'static [(&'static str, &'static str)]) -> Col {
    Col { choices, ..col(en, hu, Kind::Choice, 120.0) }
}

const fn needed(c: Col) -> Col {
    Col { rules: |r| r.required = true, ..c }
}

const fn from_zero(c: Col) -> Col {
    Col { rules: |r| r.min = Some("0".into()), ..c }
}

const GROUPED: &[(&str, &str)] = &[("grouped", "true")];

const fn amount(en: &'static str, hu: &'static str) -> Col {
    Col { style: GROUPED, ..col(en, hu, Kind::Number, 110.0) }
}

type Page = ((&'static str, &'static str), &'static [Col]);

const STOCK: &[Page] = &[
    (
        ("Items", "Cikkek"),
        &[
            needed(col("Item number", "Cikkszám", Kind::Text, 120.0)),
            col("Name", "Megnevezés", Kind::Text, 240.0),
            choice(
                "Unit",
                "Egység",
                &[("piece", "db"), ("kg", "kg"), ("litre", "liter"), ("metre", "méter"), ("box", "doboz")],
            ),
            col("Place", "Tárolóhely", Kind::Text, 120.0),
            amount("In stock", "Készlet"),
            from_zero(amount("At least", "Minimum")),
            from_zero(amount("Unit price", "Egységár")),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
    (
        ("Movements", "Mozgások"),
        &[
            needed(col("Day", "Nap", Kind::Date, 110.0)),
            needed(col("Item number", "Cikkszám", Kind::Text, 120.0)),
            choice("Direction", "Irány", &[("in", "be"), ("out", "ki")]),
            from_zero(amount("Amount", "Mennyiség")),
            col("Document", "Bizonylat", Kind::Text, 140.0),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
];

const ORDERS: &[Page] = &[
    (
        ("Orders", "Rendelések"),
        &[
            needed(col("Order number", "Rendelésszám", Kind::Text, 130.0)),
            col("Ordered on", "Rendelés napja", Kind::Date, 120.0),
            col("Customer", "Vevő", Kind::Text, 200.0),
            col("Product", "Termék", Kind::Text, 220.0),
            from_zero(amount("Amount", "Mennyiség")),
            from_zero(amount("Unit price", "Egységár")),
            col("Due on", "Határidő", Kind::Date, 120.0),
            choice(
                "State",
                "Állapot",
                &[
                    ("new", "új"),
                    ("in progress", "folyamatban"),
                    ("sent", "elküldve"),
                    ("done", "teljesítve"),
                    ("cancelled", "lemondva"),
                ],
            ),
            col("Paid", "Fizetve", Kind::Truth, 90.0),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
    (
        ("Customers", "Vevők"),
        &[
            needed(col("Name", "Név", Kind::Text, 200.0)),
            col("Address", "Cím", Kind::Text, 260.0),
            col("E-mail", "E-mail", Kind::Text, 200.0),
            col("Phone", "Telefon", Kind::Text, 130.0),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
];

const WORKING_TIME: &[Page] = &[
    (
        ("Working time", "Munkaidő"),
        &[
            needed(col("Name", "Név", Kind::Text, 180.0)),
            needed(Col { style: &[("dates", "weekday")], ..col("Day", "Nap", Kind::Date, 200.0) }),
            col("From", "Kezdés", Kind::Text, 80.0),
            col("To", "Vége", Kind::Text, 80.0),
            Col { style: &[("decimals", "2")], ..from_zero(amount("Hours", "Óra")) },
            choice(
                "Kind",
                "Fajta",
                &[
                    ("work", "munka"),
                    ("overtime", "túlóra"),
                    ("holiday", "szabadság"),
                    ("sick leave", "betegség"),
                ],
            ),
            col("Task", "Feladat", Kind::Text, 240.0),
        ],
    ),
    (
        ("People", "Dolgozók"),
        &[
            needed(col("Name", "Név", Kind::Text, 180.0)),
            col("Post", "Munkakör", Kind::Text, 180.0),
            from_zero(amount("Hours a week", "Heti óraszám")),
            col("Since", "Belépés", Kind::Date, 120.0),
        ],
    ),
];

/// Puts one of the program's own into a workbook.
pub fn put(own: Own, l: Language, b: &mut Workbook) -> Result<(), Fault> {
    let pages = match own {
        Own::Stock => STOCK,
        Own::Orders => ORDERS,
        Own::WorkingTime => WORKING_TIME,
    };
    let say = |(en, hu): (&str, &str)| if l == Language::Hu { hu.to_string() } else { en.to_string() };
    let mut steps = vec![];
    let places = Place::between(None, None, pages.len()).ok_or("no room for sheets")?;
    for ((name, columns), place) in pages.iter().zip(places) {
        let sheet = Id::new();
        steps.push(Step::Table(sheet));
        steps.push(Step::Sheet(Sheet { id: sheet, name: say(*name), place, deleted: false }));
        let (mut look, mut styles) = (Look { frozen: 1, ..Look::default() }, vec![]);
        let places = Place::between(None, None, columns.len()).ok_or("no room for columns")?;
        for (c, place) in columns.iter().zip(places) {
            let id = Id::new();
            let mut rules = Rules::default();
            (c.rules)(&mut rules);
            rules.choices = c.choices.iter().map(|v| say(*v)).collect();
            let rules = rules.checked(c.kind)?;
            let field = format!("c_{}", id.plain());
            steps.push(Step::Field { sheet, field: field.clone(), kind: c.kind });
            let name = say(c.name);
            steps.push(Step::Column(Column {
                id,
                sheet,
                name,
                place,
                deleted: false,
                kind: c.kind,
                field,
                rules,
                formula: None,
                below: None,
                marks: None,
            }));
            look.widths.insert(id, c.width);
            if !c.style.is_empty() {
                let of = c.style.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string()));
                styles.push((Target::Column(id), Style::of(of)?));
            }
        }
        steps.push(Step::Styles { sheet, styles });
        steps.push(Step::View(Saved { id: sheet, sheet, name: String::new(), look, deleted: false }));
    }
    b.go(steps).map(drop)
}
