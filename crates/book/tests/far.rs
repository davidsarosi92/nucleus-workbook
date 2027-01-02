// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Formulas that read other sheets: a changed input is seen wherever it
//! counts, and what is held is always what is there.

use std::collections::BTreeMap;

use workbook_book::{Change, Entry, Id, Kind, Language, Rules, Set, Workbook};

use Language::{En, Hu};

struct Book {
    b: Workbook,
    goods: Id,
    orders: Id,
    /// Name, price; good, customer, pieces.
    g: Vec<Id>,
    o: Vec<Id>,
}

fn sheet(b: &mut Workbook, name: &str, columns: &[(&str, Kind)]) -> (Id, Vec<Id>) {
    let s = b.change(&Change::AddSheet { name: name.into(), before: None }).unwrap()[0];
    let of = |(name, kind): &(&str, Kind)| {
        let (name, rules) = ((*name).into(), Rules::default());
        b.change(&Change::AddColumn { sheet: s, name, kind: *kind, rules, before: None }).unwrap()[0]
    };
    let c = columns.iter().map(of).collect();
    (s, c)
}

fn add(b: &mut Workbook, sheet: Id, columns: &[Id], rows: &[Vec<String>]) -> Vec<Id> {
    let of = |r: &Vec<String>| {
        let all = columns.iter().copied().zip(r.iter().cloned());
        all.filter(|v| !v.1.is_empty()).collect::<BTreeMap<_, _>>()
    };
    let rows = rows.iter().map(of).collect();
    b.change(&Change::AddRows { sheet, rows, before: None }).unwrap()
}

impl Book {
    fn new(goods_n: usize, orders_n: usize) -> Self {
        let mut b = Workbook::in_memory().unwrap();
        let (goods, g) = sheet(&mut b, "Goods", &[("Name", Kind::Text), ("Price", Kind::Number)]);
        let columns = [("Good", Kind::Text), ("Customer", Kind::Text), ("Pieces", Kind::Number)];
        let (orders, o) = sheet(&mut b, "Orders", &columns);
        let rows: Vec<_> =
            (0..goods_n).map(|i| vec![format!("Good {i}"), (i * 7 % 50).to_string()]).collect();
        add(&mut b, goods, &g, &rows);
        let n = goods_n.max(1);
        let rows: Vec<_> = (0..orders_n)
            .map(|i| vec![format!("good {}", i * 13 % n), format!("C{}", i % 7), (i % 9 + 1).to_string()])
            .collect();
        add(&mut b, orders, &o, &rows);
        Self { b, goods, orders, g, o }
    }

    fn column(&mut self, sheet: Id, name: &str, text: &str) -> Id {
        let (name, rules) = (name.into(), Rules::default());
        let add = Change::AddColumn { sheet, name, kind: Kind::Text, rules, before: None };
        let column = self.b.change(&add).unwrap()[0];
        let text = Some(text.to_string());
        self.b.change(&Change::SetFormula { column, text, language: En }).unwrap_or_else(|f| panic!("{f:?}"));
        column
    }

    fn wrong(&mut self, column: Id, text: &str) -> &'static str {
        let text = Some(text.to_string());
        self.b.change(&Change::SetFormula { column, text, language: En }).unwrap_err().code
    }

    /// The values of a column, or why there is none.
    fn all(&mut self, column: Id) -> Vec<String> {
        let sheet = if self.b.columns(self.goods).any(|c| c.id == column) { self.goods } else { self.orders };
        let (v, n) = self.b.view(sheet).unwrap();
        let at = self.b.columns_seen(v).unwrap().iter().position(|c| c.id == column).unwrap();
        let rows = self.b.rows(v, 0, n).unwrap();
        let ids: Vec<Id> = rows.iter().map(|r| r.0).collect();
        let mut out: Vec<String> =
            rows.into_iter().map(|mut r| r.1.swap_remove(at).unwrap_or_default()).collect();
        for (i, j, code, _) in self.b.reasons(v, &ids).unwrap() {
            if j == at {
                out[i] = format!("!{code}");
            }
        }
        self.b.close_view(v);
        out
    }

    fn set(&mut self, sheet: Id, row: Id, column: Id, value: &str) {
        let value = (!value.is_empty()).then(|| value.to_string());
        self.b.change(&Change::SetCells { sheet, cells: vec![Set { row, column, value }] }).unwrap();
    }

    fn ids(&mut self, sheet: Id) -> Vec<Id> {
        let (v, n) = self.b.view(sheet).unwrap();
        let ids = self.b.ids(v, 0, n).unwrap();
        self.b.close_view(v);
        ids
    }
}

#[test]
fn each_function_reads_the_other_sheet() {
    let mut k = Book::new(3, 0);
    let (orders, o) = (k.orders, k.o.clone());
    let rows = [["good 1", "Anna", "3"], ["Good 2", "Béla", "10"], ["None", "anna", "5"], ["", "Cili", ""]];
    let rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|v| (*v).to_string()).collect()).collect();
    add(&mut k.b, orders, &o, &rows);
    let mut is = |text: &str| {
        let c = k.column(k.orders, "T", text);
        let all = k.all(c).join("|");
        k.b.undo().unwrap();
        k.b.undo().unwrap();
        all
    };
    assert_eq!(is("=XLOOKUP(Good, Goods[Name], Goods[Price])"), "7|14|!not_found|!empty");
    assert_eq!(is("=XLOOKUP(Good, Goods[Name], Goods[Price], 0) * Pieces"), "21|140|0|!empty");
    assert_eq!(is("=SUMIF(Orders[Customer], Customer, Orders[Pieces])"), "8|10|8|0");
    assert_eq!(is("=COUNTIF(Orders[Customer], Customer)"), "2|1|2|1");
    assert_eq!(is("=AVERAGEIF(Orders[Customer], Customer, Orders[Pieces])"), "4|10|4|!no_values");
    assert_eq!(is("=SUMIF(Goods[Price], \">=7\")"), "21|21|21|21");
    assert_eq!(is("=COUNTIF(Orders[Customer], \"<>anna\")"), "2|2|2|2");
    assert_eq!(is("=COUNTIF(Orders[Customer], \"*l?*\")"), "2|2|2|2");
    assert_eq!(is("=COUNTIF(Orders[Pieces], \"=\")"), "1|1|1|1");
    assert_eq!(
        is("=COUNTIF(Orders[Pieces], \">x\")"),
        "!bad_condition|!bad_condition|!bad_condition|!bad_condition"
    );
    assert_eq!(is("=Pieces / SUM(orders[pieces]) * 18"), "3|10|5|!empty");
    assert_eq!(is("=COUNT(Goods[Price]) + COUNTA(Goods[Name]) + MAX(Goods[Price])"), "20|20|20|20");
    let every = |t: &str| [t; 4].join("|");
    // Pieces are 3, 10, 5 and an empty one.
    for (text, all) in [
        ("=SUMIFS(Orders[Pieces], Orders[Customer], Customer, Orders[Pieces], \">3\")", "5|10|5|0"),
        ("=COUNTIFS(Orders[Customer], Customer, Orders[Pieces], \">3\")", "1|1|1|0"),
        ("=AVERAGEIFS(Orders[Pieces], Orders[Customer], Customer)", "4|10|4|!no_values"),
        ("=MAXIFS(Orders[Pieces], Orders[Customer], Customer)", "5|10|5|-"),
        ("=RANK.EQ(Pieces, Orders[Pieces])", "3|1|2|!empty"),
        ("=RANK.EQ(Pieces, Orders[Pieces], 1)", "1|3|2|!empty"),
        ("=IFNA(XLOOKUP(Good, Goods[Name], Goods[Price]), 0)", "7|14|0|!empty"),
    ] {
        assert_eq!(is(text).replace("||", "|-|"), all.trim_end_matches('-'), "{text}");
    }
    for (text, all) in [
        ("=MINIFS(Orders[Pieces], Orders[Customer], \"anna\")", "3"),
        ("=LARGE(Orders[Pieces], 2)", "5"),
        ("=SMALL(Orders[Pieces], 1)", "3"),
        ("=SMALL(Orders[Pieces], 4)", "!no_such_place"),
        ("=PERCENTILE.INC(Orders[Pieces], 0.75)", "7.5"),
        ("=PRODUCT(Orders[Pieces])", "150"),
        ("=SUMPRODUCT(Orders[Pieces], Orders[Pieces])", "134"),
        ("=COUNTBLANK(Orders[Good])", "1"),
        ("=TEXTJOIN(\", \", TRUE, Goods[Name])", "Good 0, Good 1, Good 2"),
    ] {
        assert_eq!(is(text), every(all), "{text}");
    }
    // Read and written in both languages.
    let known = k.b.known_columns(k.orders);
    let row = workbook_book::formula::Place::Row;
    let f = workbook_book::formula::accept(
        "=xkeres(Good; GOODS[name]; Goods[Price]; 1,5)",
        Hu,
        row,
        None,
        &known,
    );
    let f = f.unwrap();
    let shown = |l| workbook_book::formula::show(&f.stored, l, &known).unwrap();
    assert_eq!(shown(Hu), "=XKERES(Good; Goods[Name]; Goods[Price]; 1,5)");
    assert_eq!(shown(En), "=XLOOKUP(Good, Goods[Name], Goods[Price], 1.5)");
}

#[test]
fn what_makes_no_sense_is_refused() {
    let mut k = Book::new(3, 3);
    let c = k.column(k.orders, "Price", "=XLOOKUP(Good, Goods[Name], Goods[Price])");
    for (text, code) in [
        ("=Goods[Price]", "needs_sum"),
        ("=Goods[Price] * 2", "needs_sum"),
        ("=Nothing[Price]", "elsewhere"),
        ("=SUM(Goods[Cost])", "no_such_name"),
        ("=XLOOKUP(Good, Good, Goods[Price])", "needs_whole"),
        ("=XLOOKUP(Good, Goods[Name], Orders[Pieces])", "other_sheet"),
        ("=XLOOKUP(Pieces, Goods[Name], Goods[Price])", "mixed_types"),
        ("=SUMIF(Goods[Name], Good)", "wrong_type"),
        ("=LARGE(Goods[Name], 1)", "wrong_type"),
        ("=MAXIFS(Goods[Name], Goods[Price], 1)", "wrong_type"),
        ("=SUMIFS(Goods[Price], Orders[Good], Good)", "other_sheet"),
        ("=SUM(Orders[Price])", "circle"),
    ] {
        assert_eq!(k.wrong(c, text), code, "{text}");
    }
    // Round by the other sheet.
    let sold = k.column(k.goods, "Sold", "=SUMIF(Orders[Good], Name, Orders[Price])");
    assert_eq!(k.wrong(c, "=XLOOKUP(Good, Goods[Name], Goods[Sold])"), "circle");
    assert_eq!(k.all(sold), ["0", "7", "14"]);
}

/// What the formulas are to give, worked out here.
fn wanted(k: &mut Book) -> [Vec<String>; 3] {
    let read = |b: &mut Workbook, s: Id, n: usize| -> Vec<Vec<String>> {
        let (v, all) = b.view(s).unwrap();
        let rows = b.rows(v, 0, all).unwrap();
        b.close_view(v);
        rows.into_iter().map(|r| r.1.into_iter().take(n).map(Option::unwrap_or_default).collect()).collect()
    };
    let (goods, orders) = (read(&mut k.b, k.goods, 2), read(&mut k.b, k.orders, 3));
    let price = |name: &str| {
        if name.is_empty() {
            return Err("!empty".to_string());
        }
        let g = goods.iter().find(|g| g[0].to_lowercase() == name.to_lowercase());
        g.map(|g| g[1].clone()).ok_or("!not_found".to_string())
    };
    let total: Vec<Result<i64, String>> = orders
        .iter()
        .map(|o| {
            let p = price(&o[0])?;
            match (p.parse::<i64>(), o[2].parse::<i64>()) {
                (Ok(p), Ok(n)) => Ok(p * n),
                _ => Err("!empty".into()),
            }
        })
        .collect();
    let sold = goods.iter().map(|g| {
        if g[0].is_empty() {
            return "!empty".to_string();
        }
        let its = orders.iter().zip(&total).filter(|(o, _)| o[0].to_lowercase() == g[0].to_lowercase());
        // One without a price is a reason, one that is empty is left out.
        let mut sum = 0;
        for (_, t) in its {
            match t {
                Ok(t) => sum += t,
                Err(e) if e == "!empty" => {}
                Err(e) => return e.clone(),
            }
        }
        sum.to_string()
    });
    let sold: Vec<String> = sold.collect();
    let all: i64 = total.iter().flatten().sum();
    let any = total.iter().find_map(|t| t.as_ref().err().filter(|e| *e != "!empty").cloned());
    let share = goods.iter().map(|_| any.clone().unwrap_or_else(|| all.to_string())).collect();
    [total.into_iter().map(|t| t.map_or_else(|e| e, |t| t.to_string())).collect(), sold, share]
}

#[test]
fn a_changed_input_is_seen_in_every_sheet_that_depends_on_it() {
    let mut k = Book::new(12, 60);
    let total = k.column(k.orders, "Total", "=XLOOKUP(Good, Goods[Name], Goods[Price]) * Pieces");
    let sold = k.column(k.goods, "Sold", "=SUMIF(Orders[Good], Name, Orders[Total])");
    let all = k.column(k.goods, "All", "=SUM(Orders[Total])");
    // A cell of its own formula among typed ones, that reads the other sheet.
    let (goods, orders, g, o) = (k.goods, k.orders, k.g.clone(), k.o.clone());
    let mut seed = 5_u64;
    let mut dice = |n: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((seed >> 33) % n as u64) as usize
    };
    // The formulas themselves are never undone here.
    let first = k.b.undoable();
    for round in 0..120 {
        let (gs, os) = (k.ids(goods), k.ids(orders));
        match dice(9) {
            0 | 1 => k.set(goods, gs[dice(gs.len())], g[1], ["", "3", "40", "11"][dice(4)]),
            2 => k.set(goods, gs[dice(gs.len())], g[0], &format!("Good {}", dice(14))),
            3 => k.set(orders, os[dice(os.len())], o[2], ["", "3", "8"][dice(3)]),
            4 => k.set(orders, os[dice(os.len())], o[0], &format!("good {}", dice(12))),
            5 => {
                drop(add(&mut k.b, orders, &o, &[vec![format!("Good {}", dice(12)), "X".into(), "2".into()]]))
            }
            6 if gs.len() > 6 => {
                let rows = vec![gs[dice(gs.len())]];
                k.b.change(&Change::DeleteRows { sheet: goods, rows }).map(drop).unwrap();
            }
            7 if k.b.undoable() > first => drop(k.b.undo().unwrap()),
            _ => drop(k.b.redo().unwrap()),
        }
        let is = [k.all(total), k.all(sold), k.all(all)];
        assert_eq!(is, wanted(&mut k), "round {round}");
    }
}

#[test]
fn single_cells_follow_too() {
    let mut k = Book::new(5, 10);
    let how = Entry { language: En, column: "C".into(), lenient: false };
    let v = k.b.view(k.orders).unwrap().0;
    // The pieces of the third order are the price of a good, that of a good the pieces of another.
    k.b.enter_formula(
        v,
        (2, 2),
        "=XLOOKUP(\"Good 3\", Goods[Name], Goods[Price]) + 1",
        &how,
        Some(false),
        false,
    )
    .unwrap();
    k.b.close_view(v);
    let sold = k.column(k.goods, "Sold", "=SUMIF(Orders[Good], Name, Orders[Pieces])");
    let (gs, was) = (k.ids(k.goods), k.all(sold));
    let g = k.g.clone();
    assert_eq!(k.all(k.o[2])[2], "22");
    k.set(k.goods, gs[3], g[1], "100");
    assert_eq!(k.all(k.o[2])[2], "101");
    let now = k.all(sold);
    let sum = |v: &[String]| v.iter().map(|v| v.parse::<i64>().unwrap()).sum::<i64>();
    assert_eq!(sum(&now) - sum(&was), 79);
    k.b.undo().unwrap();
    assert_eq!((k.all(k.o[2])[2].as_str(), k.all(sold)), ("22", was));
    // The other way round it would need itself.
    let v = k.b.view(k.goods).unwrap().0;
    let f = k.b.enter_formula(v, (3, 1), "=SUM(Orders[Pieces])", &how, Some(false), false);
    assert_eq!(f.unwrap_err().code, "circle");
    assert_eq!(k.all(k.o[2])[2], "22");
    // A sheet that goes leaves a reason, and comes back.
    let c = k.column(k.orders, "Price", "=XLOOKUP(Good, Goods[Name], Goods[Price])");
    let was = k.all(c);
    k.b.change(&Change::DeleteSheet { sheet: k.goods }).unwrap();
    assert!(k.all(c).iter().all(|v| v == "!no_column"));
    k.b.undo().unwrap();
    assert_eq!(k.all(c), was);
}

/// `cargo test --release -p workbook-book --test far -- --ignored --nocapture`
#[test]
#[ignore = "measures"]
fn how_long_many_rows_take() {
    use std::time::Instant;
    let mut k = Book::new(20_000, 200_000);
    let t = Instant::now();
    let total = k.column(k.orders, "Total", "=XLOOKUP(Good, Goods[Name], Goods[Price]) * Pieces");
    let sold = k.column(k.goods, "Sold", "=SUMIF(Orders[Good], Name, Orders[Total])");
    println!("formulas set: {:?}", t.elapsed());
    let t = Instant::now();
    k.all(total);
    println!("200,000 looked up among 20,000: {:?}", t.elapsed());
    let t = Instant::now();
    k.all(sold);
    println!("20,000 sums of 200,000: {:?}", t.elapsed());
    let (gs, g) = (k.ids(k.goods), k.g.clone());
    let t = Instant::now();
    k.set(k.goods, gs[5], g[1], "9");
    println!("one price changed: {:?}", t.elapsed());
    let v = k.b.view(k.goods).unwrap().0;
    let t = Instant::now();
    k.b.rows(v, 0, 50).unwrap();
    println!("50 rows seen: {:?}", t.elapsed());
}

#[test]
fn a_column_has_its_values_from_another_sheet() {
    let mut k = Book::new(5, 10);
    let (g, o, goods, orders) = (k.g.clone(), k.o.clone(), k.goods, k.orders);
    let from = |c: Id| Rules { from: Some(c), ..Rules::default() };
    // Of its own sheet, of another kind, or round: no.
    for (column, of) in [(o[0], o[1]), (o[0], g[1])] {
        let f = k.b.change(&Change::SetRules { column, rules: from(of) }).unwrap_err();
        assert_eq!(f.code, "rule_does_not_fit");
    }
    k.b.change(&Change::SetRules { column: o[0], rules: from(g[0]) }).unwrap();
    let f = k.b.change(&Change::SetRules { column: g[0], rules: from(o[0]) }).unwrap_err();
    assert_eq!(f.code, "rule_does_not_fit");

    let os = k.ids(orders);
    let bad = |b: &mut Workbook, value: &str| {
        let cells = vec![Set { row: os[0], column: o[0], value: Some(value.into()) }];
        b.change(&Change::SetCells { sheet: orders, cells })
    };
    let f = bad(&mut k.b, "Hammer").unwrap_err();
    assert_eq!((f.code, f.with["sheet"].as_str()), ("not_there", Some("Goods")));
    // Letters' size does not matter; one that is new there may be used at once.
    bad(&mut k.b, "GOOD 2").unwrap();
    add(&mut k.b, goods, &g, &[vec!["Hammer".into(), "99".into()]]);
    bad(&mut k.b, "Hammer").unwrap();

    // What is brought over is a formula, and another name there is one here.
    let price = k.b.bring_over(o[0], g[1], En).unwrap();
    let c = k.b.columns(orders).find(|c| c.id == price).unwrap();
    assert_eq!((c.name.as_str(), c.kind), ("Price", Kind::Number));
    let was = k.all(price);
    assert_eq!(was[0], "99");
    let hammer = *k.ids(goods).last().unwrap();
    k.set(goods, hammer, g[0], "Mallet");
    assert_eq!((k.all(o[0])[0].as_str(), k.all(price)), ("Mallet", was.clone()));
    k.b.undo().unwrap();
    assert_eq!((k.all(o[0])[0].as_str(), k.all(price)), ("Hammer", was));

    let all = k.b.choices_from(o[0], "ham", 10).unwrap();
    assert_eq!(all["values"], serde_json::json!(["Hammer"]));
    assert_eq!(k.b.choices_from(o[0], "", 2).unwrap()["all"], false);
}
