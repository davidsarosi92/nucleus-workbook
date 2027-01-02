// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Formulas in both languages, computed by nucleus.

use workbook_book::engine::Engine;
use workbook_book::formula::functions::{Function, Gives, Takes, all};
use workbook_book::formula::{
    Build, Dialect, Known, Place, Type, accept, describe, from_code, needing, read, reason, show, write,
};
use workbook_book::{Id, Kind, Language};

use Language::{En, Hu};

const NOW: &str = "2026-12-30 14:05:00";

/// A sheet's columns, and a table of the same.
struct Sheet {
    e: Engine,
    known: Vec<Known>,
}

impl Sheet {
    fn new(columns: &[(&str, Kind)], rows: &[&str]) -> Self {
        let mut e = Engine::in_memory().unwrap();
        let known: Vec<Known> = columns
            .iter()
            .enumerate()
            .map(|(i, (name, kind))| Known {
                id: Id::new(),
                name: (*name).into(),
                sheet: String::new(),
                near: true,
                kind: *kind,
                field: format!("f{i}"),
                formula: None,
                marks: None,
                out: None,
                deleted: false,
            })
            .collect();
        let fields: String = known.iter().map(|k| format!(", {} {}", k.field, k.kind.sql())).collect();
        e.rows(&format!("CREATE TABLE t (n int PRIMARY KEY{fields})"), &[]).unwrap();
        for (i, r) in rows.iter().enumerate() {
            e.rows(&format!("INSERT INTO t VALUES ({i}, {r})"), &[]).unwrap();
        }
        Self { e, known }
    }

    /// Adds a column with this formula.
    fn column(&mut self, name: &str, text: &str, l: Language) -> Type {
        let f = accept(text, l, Place::Row, None, &self.known).unwrap_or_else(|f| panic!("{text}: {f:?}"));
        self.known.push(Known {
            id: Id::new(),
            name: name.into(),
            sheet: String::new(),
            near: true,
            kind: f.gives.kind(),
            field: "none".into(),
            formula: Some(f.stored),
            marks: None,
            out: None,
            deleted: false,
        });
        f.gives
    }

    /// The values, or why there is none.
    fn all(&mut self, text: &str, l: Language, place: Place) -> Vec<String> {
        let f = accept(text, l, place, None, &self.known).unwrap_or_else(|f| panic!("{text}: {f:?}"));
        let sql = Build {
            known: &self.known,
            language: l,
            now: NOW,
            table: "t",
            far: &std::collections::HashMap::new(),
        }
        .sql(&f.stored, place)
        .unwrap();
        assert_eq!(sql.gives, f.gives);
        let order = if place == Place::Row { " ORDER BY n" } else { "" };
        let sql = format!("SELECT ({})::text, {} FROM t{order}", sql.value, sql.why);
        let rows = self.e.rows(&sql, &[]).unwrap_or_else(|f| panic!("{text}: {f}\n{sql}"));
        rows.into_iter()
            .map(|r| match (&r[0], &r[1]) {
                (v, None) => v.clone().unwrap_or("-".into()),
                (None, Some(w)) => format!("! {}", reason(&from_code(w), l, &self.known)),
                both => panic!("a value and a reason: {both:?}"),
            })
            .collect()
    }

    fn row(&mut self, text: &str, l: Language) -> Vec<String> {
        self.all(text, l, Place::Row)
    }

    fn sum(&mut self, text: &str, l: Language) -> String {
        self.all(text, l, Place::Summary).remove(0)
    }

    fn refused(&self, text: &str, l: Language, place: Place) -> (String, u64, u64) {
        let f = accept(text, l, place, None, &self.known).expect_err(text);
        (f.code.into(), f.with["at"].as_u64().unwrap(), f.with["length"].as_u64().unwrap())
    }
}

/// *Done when* of milestone 2.1.
#[test]
fn each_function_passes_in_both_languages() {
    let mut s = Sheet::new(&[("a", Kind::Number)], &["1"]);
    // Those that look things up need other sheets: `far.rs`.
    for f in all().filter(|f| !f.example.0.contains("[]")) {
        let n = read(f.example.0, Dialect::Stored, &[]).unwrap();
        for (l, other) in [(Hu, En), (En, Hu)] {
            let text = write(&n, Dialect::Of(l), &[]);
            assert!(text.starts_with(&format!("{}(", f.name.of(l))), "{text}");
            assert_eq!(s.row(&text, l), [f.example.1], "{text}");
            // What one writes the other reads.
            let stored = accept(&text, l, Place::Row, None, &[]).unwrap().stored;
            assert_eq!(stored, f.example.0);
            let theirs = show(&stored, other, &[]).unwrap();
            assert_eq!(accept(&theirs, other, Place::Row, None, &[]).unwrap().stored, stored);
        }
        // The English name is known in Hungarian too.
        let english = format!("{}(", f.name.of(En));
        let text = write(&n, Dialect::Of(Hu), &[]).replacen(&format!("{}(", f.name.of(Hu)), &english, 1);
        assert_eq!(accept(&text, Hu, Place::Row, None, &[]).unwrap().stored, f.example.0);
    }
    for l in [Hu, En] {
        let told = describe(l);
        assert_eq!(told.as_array().unwrap().len(), all().count());
        assert!(told.as_array().unwrap().iter().all(|f| f["example"].as_str().unwrap().len() > 3));
    }
}

/// What Excel gives for the same, and where there is none the reason.
#[test]
fn what_people_know_from_excel_is_as_there() {
    let mut s = Sheet::new(&[("a", Kind::Number)], &["1"]);
    for (text, is) in [
        ("=CEILING(-2.5, 2)", "-2"),
        ("=CEILING(-2.5, -2)", "-4"),
        ("=FLOOR(-2.5, 2)", "-4"),
        ("=CEILING(4.35, 0.05)", "4.35"),
        ("=MROUND(1232.5, 5)", "1235"),
        ("=CEILING(2.5, -2)", "! The step cannot be negative."),
        ("=MODE.SNGL(1, 2)", "! No number is there more than once."),
        ("=STDEV.S(1)", "! This needs two numbers at least."),
        ("=EDATE(DATE(2024,2,29), 12)", "2025-02-28"),
        ("=EDATE(DATE(2026,3,31), -1)", "2026-02-28"),
        ("=EOMONTH(DATE(2023,12,5), 2)", "2024-02-29"),
        ("=NETWORKDAYS(DATE(2027,1,3), DATE(2026,12,28))", "-5"),
        ("=NETWORKDAYS(DATE(2026,1,1), DATE(2026,12,31))", "261"),
        ("=WORKDAY(DATE(2027,1,2), -1)", "2027-01-01"),
        ("=WEEKNUM(DATE(2026,1,4))", "2"),
        ("=WEEKNUM(DATE(2026,1,4), 2)", "1"),
        ("=ISOWEEKNUM(DATE(2024,12,30))", "1"),
        ("=ISOWEEKNUM(DATE(2020,12,31))", "53"),
        ("=DATEDIF(DATE(2026,1,31), DATE(2026,2,28), \"m\")", "0"),
        ("=DATEDIF(DATE(1990,5,20), DATE(2026,12,30), \"ym\")", "7"),
        ("=DATEDIF(DATE(1990,5,20), DATE(2026,12,30), \"md\")", "10"),
        ("=DATEDIF(DATE(2026,2,1), DATE(2026,1,1), \"d\")", "! The start is later than the end."),
        ("=FIND(\"B\", \"abc\")", "! This is not in the text."),
        ("=SEARCH(\"B\", \"abcb\", 3)", "4"),
        ("=TEXTBEFORE(\"a-b-c\", \"-\", 2)", "a-b"),
        ("=VALUE(\"x\")", "! This text is no number."),
        ("=REPT(\"ab\", 1000000)", "! The result is too long a text."),
        ("=ROUND(PMT(5%/12, 360, 200000), 2)", "-1073.64"),
        ("=ROUND(PV(8%/12, 240, 500), 2)", "-59777.15"),
        ("=ROUND(FV(6%/12, 10, -200, -500, 1), 2)", "2581.4"),
        ("=ROUND(NPER(1%, -100, -1000, 10000, 1), 4)", "59.6739"),
        ("=ROUND(RATE(48, -200, 8000) * 100, 4)", "0.7701"),
        ("=ROUND(NPV(10%, -10000, 3000, 4200, 6800), 2)", "1188.44"),
        ("=ROUND(IRR(-70000, 12000, 15000, 18000, 21000, 26000) * 100, 2)", "8.66"),
        ("=ROUND(IPMT(10%/12, 1, 36, 8000), 2)", "-66.67"),
        ("=ROUND(PPMT(10%/12, 1, 24, 2000), 2)", "-75.62"),
        ("=IRR(1, 2)", "! No rate gives this."),
        ("=NPER(10%, -5, 100)", "! With such payments it is never paid back."),
    ] {
        assert_eq!(s.row(text, En), [is], "{text}");
    }
    assert_eq!(s.row("=ÉRTÉK(\"1234,5\")", Hu), ["1234.5"]);
}

#[test]
fn what_is_written_is_understood() {
    let mut s = Sheet::new(
        &[
            ("Price", Kind::Number),
            ("Price net", Kind::Number),
            ("Állapot", Kind::Choice),
            ("a]b (Ft)", Kind::Number),
            ("True value", Kind::Number),
        ],
        &["10, 8, 'kész', 3, 4"],
    );
    for (l, text, is, again) in [
        (En, "=1+2*3", "7", "=1 + 2 * 3"),
        (En, "(1+2)*3", "9", "=(1 + 2) * 3"),
        (En, "=-2^2", "4", "=-2^2"),
        (En, "=2^3^2", "64", "=2^3^2"),
        (En, "=2^-1", "0.5", "=2^-1"),
        (En, "=10-4-3", "3", "=10 - 4 - 3"),
        (En, "=50%*8", "4", "=50% * 8"),
        (En, "=-5%", "-0.05", "=-5%"),
        (En, "=\"a\"&1.5&TRUE", "a1.5TRUE", "=\"a\" & 1.5 & TRUE"),
        (Hu, "=\"a\"&1,5&igaz", "a1,5IGAZ", "=\"a\" & 1,5 & IGAZ"),
        (Hu, "=1.5+,5", "2", "=1,5 + 0,5"),
        (Hu, "=max(1,5;2)", "2", "=MAX(1,5; 2)"),
        (En, "=max(1,5;2)", "5", "=MAX(1, 5, 2)"),
        (En, "= price NET + Price", "18", "=Price net + Price"),
        (En, "=[a]]b (ft)]*2", "6", "=[a]]b (Ft)] * 2"),
        (En, "=[true value]", "4", "=[True value]"),
        (Hu, "=HA(állapot=\"KÉSZ\";1;0)", "1", "=HA(Állapot = \"KÉSZ\"; 1; 0)"),
        (En, "=\"say \"\"hi\"\"\"", "say \"hi\"", "=\"say \"\"hi\"\"\""),
        (En, "=\"it's \\ {x}\"", "it's \\ {x}", "=\"it's \\ {x}\""),
        (Hu, "=\"b\"<\"á\"", "false", "=\"b\" < \"á\""),
        (Hu, "=kerek.fel(1,21;1)", "1.3", "=KEREK.FEL(1,21; 1)"),
        (En, "=0.1+0.2=0.3", "true", "=0.1 + 0.2 = 0.3"),
        (En, "=1/3*3=1", "true", "=1 / 3 * 3 = 1"),
        (En, "=DATE(2026,12,30)+3", "2027-01-02", "=DATE(2026, 12, 30) + 3"),
        (En, "=TODAY()-DATE(2026,12,1)", "29", "=TODAY() - DATE(2026, 12, 1)"),
        (En, "=NOW()+0.5", "2026-12-31 02:05:00", "=NOW() + 0.5"),
        (En, "=NOW()-TODAY()", "0.586805555555556", "=NOW() - TODAY()"),
        (En, "=TODAY()<NOW()", "true", "=TODAY() < NOW()"),
        (Hu, "=\"Ma: \"&MA()", "Ma: 2026. 12. 30.", "=\"Ma: \" & MA()"),
        (En, "=if(1>2,5)", "-", "=IF(1 > 2, 5)"),
        (En, "=if(1<2,\"\",5)", "-", "=IF(1 < 2, \"\", 5)"),
    ] {
        assert_eq!(s.row(text, l), [is], "{text}");
        let stored = accept(text, l, Place::Row, None, &s.known).unwrap().stored;
        assert_eq!(show(&stored, l, &s.known).unwrap(), again);
    }
}

#[test]
fn what_cannot_be_is_said_with_its_place() {
    let s = Sheet::new(&[("Név", Kind::Text), ("Ár", Kind::Number), ("Nap", Kind::Date)], &[]);
    for (l, place, text, code, at, length) in [
        (Hu, Place::Row, "=KEREKÍTÉS(Ár, 2)", "semicolon", 13, 1),
        (Hu, Place::Row, "=Ár *", "formula_ends", 5, 0),
        (Hu, Place::Row, "=(Ár + 1", "open_bracket", 1, 1),
        (Hu, Place::Row, "=SZUM(Ár", "open_bracket", 5, 1),
        (Hu, Place::Row, "=\"x", "open_text", 1, 2),
        (Hu, Place::Row, "=[Ár", "open_name", 1, 3),
        (Hu, Place::Row, "=Ár + Ára", "no_such_name", 6, 3),
        (Hu, Place::Row, "=😀", "unexpected", 1, 2),
        (Hu, Place::Row, "=\"😀\" & Ára", "no_such_name", 8, 3),
        (Hu, Place::Row, "=SZUMM(1)", "no_such_function", 1, 5),
        (Hu, Place::Row, "=HA(IGAZ)", "arguments", 1, 8),
        (Hu, Place::Row, "=Ár * Név", "wrong_type", 6, 3),
        (Hu, Place::Row, "=HA(Ár;1;2)", "wrong_type", 4, 2),
        (Hu, Place::Row, "=HA(Ár>1;1;\"a\")", "mixed_types", 1, 14),
        (Hu, Place::Row, "=Nap + Nap", "mixed_types", 1, 9),
        (Hu, Place::Row, "=Ár = Név", "mixed_types", 1, 8),
        (Hu, Place::Row, "=ÉV(Ár)", "wrong_type", 4, 2),
        (Hu, Place::Row, "=Ár[1]", "elsewhere", 1, 2),
        (Hu, Place::Row, "=1 2", "unexpected", 3, 1),
        (En, Place::Row, "=1234567890123456789012345678901", "number_long", 1, 31),
        (Hu, Place::Summary, "=Ár * 2", "needs_sum", 1, 2),
        (Hu, Place::Summary, "=SZUM(Ár * MAX(Ár))", "rows_twice", 6, 12),
        (Hu, Place::Summary, "=ÁTLAG(Ár; 1)", "one_column", 1, 12),
    ] {
        assert_eq!(s.refused(text, l, place), (code.into(), at, length), "{text}");
    }
    let deep = format!("={}1{}", "(".repeat(5000), ")".repeat(3000));
    let chain = format!("=1{}", "+1".repeat(4000));
    let minus = format!("={}1", "-".repeat(8000));
    for t in [&deep, &chain, &minus] {
        let f = accept(t, En, Place::Row, None, &[]).unwrap_err();
        assert_eq!(f.code, "formula_deep");
    }
    assert_eq!(accept(&"1".repeat(9000), En, Place::Row, None, &[]).unwrap_err().code, "formula_long");
}

#[test]
fn a_row_that_cannot_be_computed_stops_no_other() {
    let mut s = Sheet::new(
        &[("Price", Kind::Number), ("Quantity", Kind::Number), ("Note", Kind::Text)],
        &[
            "10, 2, 'a'",
            "10, NULL, NULL",
            "NULL, 0, ''",
            "99999999999999999999999999999, 1e5, 'c'",
            "6, 4, 'd'",
        ],
    );
    assert_eq!(s.column("Total", "=Price*Quantity", En), Type::Number);
    let gone = "! “Quantity” is empty in this row.";
    let price = "! “Price” is empty in this row.";
    let large = "! The result is too large a number.";
    assert_eq!(s.row("=Total", En), ["20", gone, price, large, "24"]);
    s.column("Per one", "=Total/Quantity^2", En);
    assert_eq!(s.row("=[Per one] + 1", En), ["6", gone, price, large, "2.5"]);
    assert_eq!(s.row("=IFERROR(Total, 0)", En), ["20", "0", "0", "0", "24"]);
    assert_eq!(
        s.row("=Price/Quantity", Hu),
        [
            "5",
            "! „Quantity” üres ebben a sorban.",
            "! „Price” üres ebben a sorban.",
            "999999999999999999999999.99999",
            "1.5"
        ]
    );
    assert_eq!(s.row("=1/Quantity", En)[2], "! Nothing can be divided by zero.");
    assert_eq!(s.row("=SUM(Price,Quantity)", En)[..3], ["12", "10", "0"]);
    assert_eq!(s.row("=ISBLANK(Note)", En), ["false", "true", "true", "false", "false"]);
    assert_eq!(s.row("=Note=\"\"", En), ["false", "true", "true", "false", "false"]);
    assert_eq!(s.row("=\"<\"&Note&\">\"", En), ["<a>", "<>", "<>", "<c>", "<d>"]);
    assert_eq!(s.row("=Quantity", En), ["2", "-", "0", "100000", "4"], "an empty one is empty, not wrong");
    // The engine sorts and filters by what is computed.
    let f = accept("=Total", En, Place::Row, None, &s.known).unwrap();
    let sql =
        Build { known: &s.known, language: En, now: NOW, table: "t", far: &std::collections::HashMap::new() }
            .sql(&f.stored, Place::Row)
            .unwrap();
    let sql = format!("SELECT n::text FROM t WHERE {0} > 1 ORDER BY {0} DESC", sql.value);
    assert_eq!(s.e.rows(&sql, &[]).unwrap(), [[Some("4".to_string())], [Some("0".into())]]);
}

#[test]
fn below_the_rows_a_column_is_all_its_values() {
    let rows =
        ["10, 2, 'a', '2026-01-05'", "20, NULL, '', NULL", "30, 4, 'b', '2025-03-01'", "NULL, 1, NULL, NULL"];
    let columns =
        [("Price", Kind::Number), ("Quantity", Kind::Number), ("Note", Kind::Text), ("Day", Kind::Date)];
    let mut s = Sheet::new(&columns, &rows);
    s.column("Total", "=Price*Quantity", En);
    for (text, is) in [
        ("=SUM(Price)", "60"),
        ("=SUM(Total)", "140"),
        ("=SUM(Price * Quantity) * 27%", "37.8"),
        ("=ROUND(AVERAGE(Quantity), 1)", "2.3"),
        ("=MEDIAN(Price)", "20"),
        ("=MIN(Day)", "2025-03-01"),
        ("=MAX(Price, Quantity, 35)", "35"),
        ("=MAX(SUM(Price), SUM(Quantity))", "60"),
        ("=COUNT(Price, Quantity, 5)", "7"),
        ("=COUNT(Note)", "0"),
        ("=COUNTA(Note)", "2"),
        ("=IF(SUM(Price) > 50, \"much\", \"little\")", "much"),
        ("=SUM(Price) / COUNTA(Price)", "20"),
        ("=SUM(IF(Price > 15, 1, 0))", "! A value it needs is empty in this row."),
        ("=1 + 2", "3"),
        ("=SUM(1 / (Price - 10))", "! Nothing can be divided by zero."),
        ("=IFERROR(SUM(1 / (Price - 10)), -1)", "-1"),
    ] {
        if text.contains("Price > 15") {
            // The row without a price is left out, as one without a value.
            assert_eq!(s.sum(text, En), "2");
            continue;
        }
        assert_eq!(s.sum(text, En), is, "{text}");
    }
    s.e.rows("UPDATE t SET f0 = 999999999999999999999999999999", &[]).unwrap();
    assert_eq!(s.sum("=SUM(Price)", En), "! The result is too large a number.");
    assert_eq!(s.sum("=MAX(Price)", En), "999999999999999999999999999999");
    s.e.rows("DELETE FROM t", &[]).unwrap();
    assert_eq!(s.sum("=SUM(Price)", En), "0");
    assert_eq!(s.sum("=AVERAGE(Price)", En), "! There is no value to count with.");
    assert_eq!(s.sum("=MEDIAN(Price)", En), "! There is no value to count with.");
    assert_eq!(s.sum("=MAX(Price)", En), "-");
}

#[test]
fn a_circle_is_refused_and_shown() {
    let mut s = Sheet::new(&[("a", Kind::Number)], &["1"]);
    s.column("b", "=a+1", En);
    s.column("c", "=b*2", En);
    s.column("d", "=c+b", En);
    let id = |n: &str| s.known.iter().find(|k| k.name == n).unwrap().id;
    let f = accept("=d+1", En, Place::Row, Some(id("b")), &s.known).unwrap_err();
    assert_eq!(f.code, "circle");
    let names = f.with["names"].as_array().unwrap();
    assert!(names.first() == names.last() && names[0] == "b" && names.len() >= 3, "{names:?}");
    assert_eq!(
        accept("=b", En, Place::Row, Some(id("b")), &s.known).unwrap_err().with["names"],
        serde_json::json!(["b", "b"])
    );
    accept("=a*3", En, Place::Row, Some(id("b")), &s.known).unwrap();
    assert_eq!(needing(id("b"), &s.known), [id("c"), id("d")]);
    assert_eq!(needing(id("d"), &s.known), []);
    // Two devices have each made a half of one.
    let (a, c) = (id("b"), id("c"));
    s.known[1].formula = Some(format!("{{{}}}", c.plain()));
    let sql =
        Build { known: &s.known, language: En, now: NOW, table: "t", far: &std::collections::HashMap::new() };
    assert_eq!(sql.sql(&format!("{{{}}}", a.plain()), Place::Row).unwrap_err().code, "circle");
    // A renamed column keeps its formulas; one that is gone is said.
    s.known[0].name = "Új név".into();
    s.known[1].formula = None;
    let stored = format!("{{{}}}*2", s.known[0].id.plain());
    assert_eq!(show(&stored, Hu, &s.known).unwrap(), "=Új név * 2");
    s.known[0].deleted = true;
    let sql =
        Build { known: &s.known, language: En, now: NOW, table: "t", far: &std::collections::HashMap::new() };
    assert_eq!(sql.sql(&stored, Place::Row).unwrap_err().code, "no_column");
}

/// Any formula, written in one language, is the same in the other, and gives
/// a value or a reason, never an error of the database.
#[test]
fn any_formula_goes_from_language_to_language() {
    let columns = [
        ("Ár", Kind::Number),
        ("Ár net", Kind::Number),
        ("a [x]", Kind::Text),
        ("Nap", Kind::Date),
        ("Most", Kind::Moment),
        ("Igaz", Kind::Truth),
    ];
    let mut s = Sheet::new(
        &columns,
        &[
            "1.5, -20, 'szöveg', '2026-02-28', '2026-02-28 10:00:00', true",
            "NULL, NULL, NULL, NULL, NULL, NULL",
            "99999999999999999999999999999.9, 0.000000000000000000000000000001, 'é', '9999-12-31', '0001-01-01 00:00:00', false",
            "0, 1, '', '0001-01-01', '9999-12-31 23:59:59', true",
        ],
    );
    let mut x = std::env::var("FORMULA_SEED").map_or(7, |s| s.parse().unwrap()) | 1_u64;
    let mut next = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x as usize % n
    };
    fn any(next: &mut impl FnMut(usize) -> usize, ty: usize, deep: usize) -> String {
        // 0 number, 1 text, 2 date, 3 truth
        if deep == 0 || next(4) == 0 {
            return match (ty, next(4)) {
                (0, 0) => "[Ár]".into(),
                (0, 1) => "Ár net".into(),
                (0, 2) => format!("{}.{}", next(1000), next(100)),
                (0, _) => next(40).to_string(),
                (1, 0) => "\"\"".into(),
                (1, 1) => "\"x\"\"; ,y\"".into(),
                (1, _) => "[a [x]]]".into(),
                (2, 0) => "Most".into(),
                (2, _) => "Nap".into(),
                (_, 0) => "FALSE".into(),
                (_, _) => "[Igaz]".into(),
            };
        }
        if ty != 2 && next(3) == 0 {
            let two = |next: &mut _, op: &str, t| {
                format!("{}{op}{}", any(next, t, deep - 1), any(next, t, deep - 1))
            };
            return match ty {
                0 => {
                    let op = ["+", "-", "*", "/", "^"][next(5)];
                    let sign = ["", "-", "("][next(3)];
                    format!("{sign}{}{}", two(next, op, 0), if sign == "(" { ")%" } else { "" })
                }
                1 => {
                    let t = next(2);
                    two(next, "&", t)
                }
                _ => {
                    let t = next(3);
                    let op = ["=", "<>", "<", ">", "<=", ">="][next(6)];
                    format!("({})", two(next, op, t))
                }
            };
        }
        let gives = |f: &Function| match f.gives {
            Gives::One(Type::Text) => 1,
            Gives::One(Type::Date | Type::Moment) => 2,
            Gives::One(Type::Truth) => 3,
            Gives::As(..) if f.params[0].takes != Takes::Ordered => 9,
            _ => 0,
        };
        let fit: Vec<_> = all()
            .filter(|f| !f.params.iter().any(|p| p.takes.is_column()))
            .filter(|f| gives(f) == ty || gives(f) == 9 && ty != 2)
            .collect();
        let f = fit[next(fit.len())];
        let more = (0..9).filter(|n| f.takes(*n)).take(3).collect::<Vec<_>>();
        let n = more[next(more.len())];
        let args: Vec<String> = (0..n)
            .map(|i| {
                let t = match f.param(i).unwrap().takes {
                    Takes::Number | Takes::Numbers | Takes::Ordered => 0,
                    Takes::Day => 2,
                    Takes::Text => 1,
                    Takes::Truth => 3,
                    Takes::Any if gives(f) == 9 => ty,
                    _ => next(4),
                };
                any(next, t, deep - 1)
            })
            .collect();
        format!("{}({})", f.name.of(En), args.join(","))
    }
    let runs = std::env::var("FORMULA_RUNS").map_or(1500, |s| s.parse().unwrap());
    let mut good = 0;
    for _ in 0..runs {
        let ty = next(4);
        let text = any(&mut next, ty, 3);
        // A day and a moment do not always go together.
        let en = match accept(&text, En, Place::Row, None, &s.known) {
            Ok(f) => f,
            Err(f) => {
                assert!(matches!(f.code, "mixed_types" | "wrong_type"), "{text}: {f:?}");
                continue;
            }
        };
        good += 1;
        let hu = show(&en.stored, Hu, &s.known).unwrap();
        let back = accept(&hu, Hu, Place::Row, None, &s.known).unwrap_or_else(|f| panic!("{hu}: {f:?}"));
        assert_eq!(back, en, "{text}\n{hu}");
        assert_eq!(s.row(&text, En).len(), 4);
        s.row(&hu, Hu);
    }
    assert!(good > runs / 2, "{good} of {runs}");
}

#[test]
fn it_is_asked_for_by_command() {
    use serde_json::json;
    let r = workbook_book::Registry::new().unwrap();
    let home = std::env::temp_dir().join(format!("wb-formula-{}", Id::new()));
    r.answer(&json!({"do": "desk.at", "folder": home})).unwrap();
    let book = r.answer(&json!({"do": "book.new", "sheet": "S"})).unwrap();
    let of = |mut q: serde_json::Value| {
        q["book"] = book.clone();
        r.answer(&q)
    };
    let sheet = of(json!({"do": "book.describe"})).unwrap()["sheets"][0]["id"].clone();
    let add = json!({"what": "add_column", "sheet": sheet, "name": "Ár", "kind": "number", "before": null});
    let id = of(json!({"do": "book.change", "change": add})).unwrap()["new"][0].clone();
    let ask = |text: &str| of(json!({"do": "formula.read", "sheet": sheet, "language": "hu", "text": text}));
    let f = ask("=ár*1,27").unwrap();
    let plain = id.as_str().unwrap().replace('-', "");
    assert_eq!(f, json!({"stored": format!("{{{plain}}}*1.27"), "gives": "number"}));
    let show = json!({"do": "formula.show", "sheet": sheet, "language": "en", "stored": f["stored"]});
    assert_eq!(of(show).unwrap(), "=Ár * 1.27");
    assert_eq!(ask("=ára").unwrap_err().code, "no_such_name");
    let all = r.answer(&json!({"do": "formula.functions", "language": "hu"})).unwrap();
    assert_eq!((&all[0]["name"], &all[0]["english"]), (&json!("SZUM"), &json!("SUM")));
    of(json!({"do": "book.close", "lose": true})).unwrap();
    std::fs::remove_dir_all(home).unwrap();
}

/// Help for a text, with the caret where `|` stands.
fn helped(text: &str, l: Language) -> serde_json::Value {
    let columns = [
        ("Price", Kind::Number),
        ("Price net", Kind::Number),
        ("Name", Kind::Text),
        ("Átlagos ár", Kind::Number),
        ("a+b", Kind::Date),
    ];
    let s = Sheet::new(&columns, &[]);
    let caret = text.split('|').next().unwrap().encode_utf16().count();
    workbook_book::formula::help(&text.replace('|', ""), caret, l, None, &s.known, false)
}

fn offered(h: &serde_json::Value) -> Vec<&str> {
    h["offers"].as_array().unwrap().iter().map(|o| o["insert"].as_str().unwrap()).collect()
}

#[test]
fn names_are_offered_while_they_are_typed() {
    let h = helped("=atl|", Hu);
    assert_eq!(offered(&h), ["Átlagos ár", "ÁTLAG()", "ÁTLAGHA()", "ÁTLAGHATÖBB()", "PÁRATLANE()"]);
    assert_eq!((h["choose"].as_bool(), h["offers"][1]["back"].as_u64()), (Some(true), Some(1)));
    assert_eq!(h["word"], serde_json::json!({"at": 1, "length": 3}));
    // The English name finds it too.
    assert!(offered(&helped("=1+sum|", Hu)).contains(&"SZUM()"));
    // Before brackets only the name is put in.
    assert!(offered(&helped("=su|(Price)", En)).contains(&"SUM"));
    // At the beginning of a value the columns, but none is chosen yet.
    let h = helped("=Price*|", En);
    assert_eq!(offered(&h), ["Price", "Price net", "Name", "Átlagos ár", "[a+b]"]);
    assert_eq!(h["choose"], false);
    // A whole name is not replaced by a longer one unasked.
    let h = helped("=Price|", En);
    assert_eq!((offered(&h), &h["choose"]), (vec!["Price net"], &false.into()));
    for nothing in ["=1|", "=\"pri|", "=Price |", "=(1)|", "|"] {
        assert!(offered(&helped(nothing, En)).is_empty(), "{nothing}");
    }
}

#[test]
fn the_parameter_at_the_caret_is_told() {
    let now = |text: &str, l| {
        let h = helped(text, l);
        (h["call"]["id"].as_str().map(String::from), h["call"]["now"].as_u64())
    };
    let of = |f: &str, n| (Some(f.to_string()), Some(n));
    assert_eq!(now("=ROUND(Price, |", En), of("round", 1));
    assert_eq!(now("=ROUND(ABS(Price|), 2)", En), of("abs", 0));
    assert_eq!(now("=ROUND(ABS(Price)|, 2)", En), of("round", 0));
    assert_eq!(now("=KEREKÍTÉS(1,5; |2)", Hu), of("round", 1));
    assert_eq!(now("=ROUND((1+2)|", En), of("round", 0));
    assert_eq!(now("=ROUND(1, 2)|", En).0, None);
    // Those of a fitting kind come first.
    let first = |t: &str| offered(&helped(t, En))[0].to_string();
    assert_eq!(
        (first("=YEAR(|"), first("=LEFT(|"), first("=ABS(|")),
        ("[a+b]".into(), "Name".into(), "Price".into())
    );
}

#[test]
fn the_same_column_has_the_same_colour() {
    let h = helped("=Price+[a+b]*Price-Pr&\"Price\"+Nonsense|", En);
    let marks = h["marks"].as_array().unwrap();
    let is: Vec<_> = marks.iter().map(|m| (m["is"].as_str().unwrap(), m["color"].as_u64())).collect();
    let expected =
        [("column", Some(0)), ("column", Some(1)), ("column", Some(0)), ("unknown", None), ("text", None)];
    assert_eq!(is, expected);
    // Letters are counted as the window counts them.
    let h = helped("=\"😀\"&Price|", En);
    assert_eq!(h["marks"][1]["at"], 6);
}

#[test]
fn what_was_likely_meant_is_told() {
    let s = Sheet::new(&[("Mennyiség", Kind::Number)], &[]);
    let like = |text: &str, l| {
        let f = accept(text, l, Place::Row, None, &s.known).unwrap_err();
        f.with.get("like").and_then(|l| l.as_str()).map(String::from)
    };
    assert_eq!(like("=SZUMM(1)", Hu).as_deref(), Some("SZUM"));
    assert_eq!(like("=ROUDN(1)", En).as_deref(), Some("ROUND"));
    assert_eq!(like("=Menyiség*2", Hu).as_deref(), Some("Mennyiség"));
    assert_eq!(like("=Xyzzyx*2", Hu), None);
}

/// Whatever stands there and wherever the caret is, there is an answer.
#[test]
fn help_never_fails() {
    let signs = [
        "=", "(", ")", ";", ",", "\"", "[", "]", "1", ".", "Price", "Price n", "ÁTLAG", "SUM", " ", "😀",
        "{", "ő",
    ];
    let mut seed = 7_u64;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    let s = Sheet::new(&[("Price", Kind::Number), ("Price net", Kind::Text)], &[]);
    for _ in 0..20_000 {
        let text: String = (0..next(9)).map(|_| signs[next(signs.len())]).collect();
        let caret = next(text.encode_utf16().count() + 3);
        let h = workbook_book::formula::help(
            &text,
            caret,
            if next(2) == 0 { En } else { Hu },
            None,
            &s.known,
            false,
        );
        for m in h["marks"].as_array().unwrap() {
            let end = m["at"].as_u64().unwrap() + m["length"].as_u64().unwrap();
            assert!(end as usize <= text.encode_utf16().count(), "{text}");
        }
    }
}
