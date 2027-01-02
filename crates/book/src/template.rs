// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Templates: workbooks without data, to begin others with. Any workbook can
//! be saved as one, and a few come with the program.

use std::collections::{BTreeMap, HashMap};

use crate::Id;
use crate::again::Source;
use crate::fault::Fault;
use crate::kind::{Kind, Rules};
use crate::look::Look;
use crate::place::Place;
use crate::step::{Column, Saved, Sheet, Step};
use crate::style::{Style, Target};
use crate::typed::Language;
use crate::workbook::{Change, Workbook};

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
            steps.extend(self.card(s.id).map(|c| Step::Card { sheet: s.id, card: Some(c) }));
            steps.extend(self.slice_without_texts(s.id).map(|p| Step::Slice { sheet: s.id, slice: Some(p) }));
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
    /// What came in and what went out.
    Money,
    /// Who does what, and by when.
    Tasks,
}

/// In English and Hungarian.
type Text = (&'static str, &'static str);

/// What is done once the sheets are there; sheets and columns by their English names.
enum Then {
    /// What a column takes is what another sheet's column has.
    From(&'static str, &'static str, &'static str, &'static str),
    /// A new column of a sheet, before another, by a formula.
    Computed(&'static str, Text, &'static str, Text),
    /// The sum of a column stands below it.
    Sum(&'static str, &'static str),
    /// Rows in a colour where a formula gives yes.
    Mark(&'static str, Text, &'static str),
}
use Then::{Computed, From, Mark, Sum};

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
            amount("At first", "Nyitó készlet"),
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
            needed(col("Order number", "Rendelésszám", Kind::Text, 120.0)),
            col("Ordered on", "Rendelés napja", Kind::Date, 120.0),
            col("Customer", "Vevő", Kind::Text, 130.0),
            col("Product", "Termék", Kind::Text, 130.0),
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

const MONEY: &[Page] = &[
    (
        ("Money", "Pénzmozgás"),
        &[
            needed(col("Day", "Nap", Kind::Date, 110.0)),
            col("What for", "Megnevezés", Kind::Text, 260.0),
            col("Category", "Kategória", Kind::Text, 150.0),
            from_zero(amount("In", "Bevétel")),
            from_zero(amount("Out", "Kiadás")),
            choice(
                "Paid by",
                "Fizetés módja",
                &[("cash", "készpénz"), ("card", "kártya"), ("transfer", "átutalás")],
            ),
            col("Document", "Bizonylat", Kind::Text, 140.0),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
    (
        ("Categories", "Kategóriák"),
        &[
            needed(col("Name", "Név", Kind::Text, 180.0)),
            from_zero(amount("Planned", "Terv")),
            col("Note", "Megjegyzés", Kind::Text, 240.0),
        ],
    ),
];

const TASKS: &[Page] = &[
    (
        ("Tasks", "Feladatok"),
        &[
            needed(col("Task", "Feladat", Kind::Text, 300.0)),
            col("Who", "Felelős", Kind::Text, 160.0),
            col("Due on", "Határidő", Kind::Date, 120.0),
            choice(
                "Importance",
                "Fontosság",
                &[("high", "magas"), ("normal", "közepes"), ("low", "alacsony")],
            ),
            choice(
                "State",
                "Állapot",
                &[
                    ("to do", "teendő"),
                    ("in progress", "folyamatban"),
                    ("waiting", "várakozik"),
                    ("done", "kész"),
                ],
            ),
            col("Note", "Megjegyzés", Kind::Text, 300.0),
        ],
    ),
    (
        ("People", "Emberek"),
        &[
            needed(col("Name", "Név", Kind::Text, 180.0)),
            col("E-mail", "E-mail", Kind::Text, 200.0),
            col("Phone", "Telefon", Kind::Text, 130.0),
        ],
    ),
];

const STOCK_THEN: &[Then] = &[
    From("Movements", "Item number", "Items", "Item number"),
    Computed(
        "Movements",
        ("Name", "Megnevezés"),
        "Direction",
        (
            "=IF(ISBLANK([Item number]), \"\", XLOOKUP([Item number], Items[Item number], Items[Name], \"\"))",
            "=HA(ÜRES(Cikkszám); \"\"; XKERES(Cikkszám; Cikkek[Cikkszám]; Cikkek[Megnevezés]; \"\"))",
        ),
    ),
    Computed(
        "Movements",
        ("Change", "Változás"),
        "Document",
        (
            "=IF(OR(ISBLANK(Amount), ISBLANK(Direction)), 0, IF(Direction=\"in\", Amount, -Amount))",
            "=HA(VAGY(ÜRES(Mennyiség); ÜRES(Irány)); 0; HA(Irány=\"be\"; Mennyiség; -Mennyiség))",
        ),
    ),
    Computed(
        "Items",
        ("In stock", "Készlet"),
        "At least",
        (
            "=IF(ISBLANK([At first]), 0, [At first]) + SUMIF(Movements[Item number], [Item number], Movements[Change])",
            "=HA(ÜRES([Nyitó készlet]); 0; [Nyitó készlet]) + SZUMHA(Mozgások[Cikkszám]; Cikkszám; Mozgások[Változás])",
        ),
    ),
    Computed(
        "Items",
        ("Value", "Érték"),
        "Note",
        (
            "=IF(ISBLANK([Unit price]), 0, [In stock]*[Unit price])",
            "=HA(ÜRES(Egységár); 0; Készlet*Egységár)",
        ),
    ),
    Sum("Items", "Value"),
    Mark(
        "Items",
        (
            "=IF(ISBLANK([At least]), FALSE, [In stock]<[At least])",
            "=HA(ÜRES(Minimum); HAMIS; Készlet<Minimum)",
        ),
        "orange",
    ),
];

const ORDERS_THEN: &[Then] = &[
    From("Orders", "Customer", "Customers", "Name"),
    Computed(
        "Orders",
        ("Total", "Összesen"),
        "Due on",
        (
            "=IF(OR(ISBLANK(Amount), ISBLANK([Unit price])), 0, Amount*[Unit price])",
            "=HA(VAGY(ÜRES(Mennyiség); ÜRES(Egységár)); 0; Mennyiség*Egységár)",
        ),
    ),
    Sum("Orders", "Total"),
    Mark(
        "Orders",
        (
            "=IF(OR(ISBLANK([Due on]), ISBLANK(State)), FALSE, AND([Due on]<TODAY(), OR(State=\"new\", State=\"in progress\")))",
            "=HA(VAGY(ÜRES(Határidő); ÜRES(Állapot)); HAMIS; ÉS(Határidő<MA(); VAGY(Állapot=\"új\"; Állapot=\"folyamatban\")))",
        ),
        "orange",
    ),
    Computed(
        "Customers",
        ("Ordered", "Rendelt"),
        "Note",
        (
            "=SUMIF(Orders[Customer], Name, Orders[Total])",
            "=SZUMHA(Rendelések[Vevő]; Név; Rendelések[Összesen])",
        ),
    ),
];

const WORKING_TIME_THEN: &[Then] = &[
    From("Working time", "Name", "People", "Name"),
    Sum("Working time", "Hours"),
    Computed(
        "People",
        ("Hours worked", "Ledolgozott óra"),
        "Since",
        (
            "=SUMIF([Working time][Name], Name, [Working time][Hours])",
            "=SZUMHA(Munkaidő[Név]; Név; Munkaidő[Óra])",
        ),
    ),
];

const MONEY_THEN: &[Then] = &[
    From("Money", "Category", "Categories", "Name"),
    Sum("Money", "In"),
    Sum("Money", "Out"),
    Computed(
        "Categories",
        ("In", "Bevétel"),
        "Note",
        (
            "=SUMIF(Money[Category], Name, Money[In])",
            "=SZUMHA(Pénzmozgás[Kategória]; Név; Pénzmozgás[Bevétel])",
        ),
    ),
    Computed(
        "Categories",
        ("Out", "Kiadás"),
        "Note",
        (
            "=SUMIF(Money[Category], Name, Money[Out])",
            "=SZUMHA(Pénzmozgás[Kategória]; Név; Pénzmozgás[Kiadás])",
        ),
    ),
    Sum("Categories", "In"),
    Sum("Categories", "Out"),
    Mark(
        "Categories",
        ("=IF(ISBLANK(Planned), FALSE, Out>Planned)", "=HA(ÜRES(Terv); HAMIS; Kiadás>Terv)"),
        "orange",
    ),
];

const TASKS_THEN: &[Then] = &[
    From("Tasks", "Who", "People", "Name"),
    Mark(
        "Tasks",
        (
            "=IF(ISBLANK([Due on]), FALSE, AND([Due on]<TODAY(), IF(ISBLANK(State), TRUE, State<>\"done\")))",
            "=HA(ÜRES(Határidő); HAMIS; ÉS(Határidő<MA(); HA(ÜRES(Állapot); IGAZ; Állapot<>\"kész\")))",
        ),
        "orange",
    ),
    Computed(
        "People",
        ("Tasks", "Feladatok"),
        "E-mail",
        ("=COUNTIF(Tasks[Who], Name)", "=DARABTELI(Feladatok[Felelős]; Név)"),
    ),
];

/// Puts one of the program's own into a workbook.
pub fn put(own: Own, l: Language, b: &mut Workbook) -> Result<(), Fault> {
    let (pages, then) = match own {
        Own::Stock => (STOCK, STOCK_THEN),
        Own::Orders => (ORDERS, ORDERS_THEN),
        Own::WorkingTime => (WORKING_TIME, WORKING_TIME_THEN),
        Own::Money => (MONEY, MONEY_THEN),
        Own::Tasks => (TASKS, TASKS_THEN),
    };
    let (mut sheets, mut ids) = (HashMap::new(), HashMap::new());
    let say = |(en, hu): (&str, &str)| if l == Language::Hu { hu.to_string() } else { en.to_string() };
    let mut steps = vec![];
    let places = Place::between(None, None, pages.len()).ok_or("no room for sheets")?;
    for ((name, columns), place) in pages.iter().zip(places) {
        let sheet = Id::new();
        sheets.insert(name.0, sheet);
        steps.push(Step::Table(sheet));
        steps.push(Step::Sheet(Sheet { id: sheet, name: say(*name), place, deleted: false }));
        let (mut look, mut styles) = (Look { frozen: 1, ..Look::default() }, vec![]);
        let places = Place::between(None, None, columns.len()).ok_or("no room for columns")?;
        for (c, place) in columns.iter().zip(places) {
            let id = Id::new();
            ids.insert((name.0, c.name.0), id);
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
    b.go(steps)?;
    for t in then {
        match *t {
            From(sheet, column, there, source) => {
                let column = ids[&(sheet, column)];
                let c = b.columns(sheets[sheet]).find(|c| c.id == column).ok_or("no such column")?;
                let rules = Rules { from: Some(ids[&(there, source)]), ..c.rules.clone() };
                b.change(&Change::SetRules { column, rules })?;
            }
            Computed(at, name, before, text) => {
                let sheet = sheets[at];
                // What it holds is what its formula gives.
                let (kind, rules) = (Kind::Text, Rules::default());
                let before = Some(ids[&(at, before)]);
                let new = Change::AddColumn { sheet, name: say(name), kind, rules, before };
                let column = b.change(&new)?[0];
                b.change(&Change::SetFormula { column, text: Some(say(text)), language: l })?;
                let kind = b.columns(sheet).find(|c| c.id == column).map(|c| c.kind);
                if kind == Some(Kind::Number) {
                    let of = GROUPED.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string()));
                    b.go(vec![Step::Styles {
                        sheet,
                        styles: vec![(Target::Column(column), Style::of(of)?)],
                    }])?;
                }
                ids.insert((at, name.0), column);
            }
            Sum(sheet, column) => {
                let (column, by) = (ids[&(sheet, column)], Some("sum".into()));
                b.change(&Change::SetBelow { column, text: None, by, every: false, language: l })?;
            }
            Mark(sheet, text, colour) => {
                let style = BTreeMap::from([("fill".into(), colour.into())]);
                let (sheet, text) = (sheets[sheet], say(text));
                b.change(&Change::SetCondition {
                    id: None,
                    sheet,
                    columns: vec![],
                    text,
                    style,
                    language: l,
                })?;
            }
        }
    }
    Ok(())
}
