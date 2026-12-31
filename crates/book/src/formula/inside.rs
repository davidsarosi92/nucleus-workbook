// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The functions we add to nucleus: a formula of one row, and the sums that
//! never stop a whole statement because one number is too large.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

use nucleus_sql::decimal::Decimal;
use nucleus_sql::ext::{
    Accumulator, Aggregate, ArgInfo, CallContext, Module, Registry, ScalarFunction, Signature, Volatility,
};
use nucleus_sql::{DataType, Error, Result, Value};

use super::far::{self, List};
use super::functions::{mean, middle};
use super::number::Number;
use super::program::Program;
use super::run::{Cx, Memo};
use super::syntax::{Dialect, Node, read};
use super::value::{Val, Why};
use super::words;
use crate::Id;

/// The engine's functions and ours.
pub fn registry() -> Arc<Registry> {
    static R: OnceLock<Arc<Registry>> = OnceLock::new();
    Arc::clone(R.get_or_init(|| {
        let mut r = Registry::clone(&nucleus_embedded::registry());
        r.add(&Workbook).expect("our functions have names of their own");
        Arc::new(r)
    }))
}

struct Workbook;

impl Module for Workbook {
    fn name(&self) -> &str {
        "workbook"
    }

    fn register(&self, r: &mut Registry) -> Result<()> {
        for (name, gives) in [
            ("wb_number", Gives::Value(DataType::Numeric)),
            ("wb_text", Gives::Value(DataType::Text)),
            ("wb_date", Gives::Value(DataType::Date)),
            ("wb_moment", Gives::Value(DataType::Timestamp)),
            ("wb_truth", Gives::Value(DataType::Bool)),
            ("wb_why", Gives::Why),
            ("wb_fault", Gives::Fault),
        ] {
            r.add_function(&[name], Arc::new(Formula { name, gives }))?;
        }
        r.add_function(&["wb_out"], Arc::new(IsOut))?;
        for (name, of) in [("wb_sum", Of::Sum), ("wb_mean", Of::Mean), ("wb_median", Of::Median)] {
            r.add_aggregate(&[name], Arc::new(Many { name, of }))?;
        }
        Ok(())
    }
}

/// Whether a row's cell of a column is left out of calculations.
struct IsOut;

impl ScalarFunction for IsOut {
    fn name(&self) -> &str {
        "wb_out"
    }

    fn arity(&self) -> RangeInclusive<usize> {
        2..=2
    }

    fn resolve(&self, args: &[ArgInfo]) -> Result<Signature> {
        Ok(Signature::keep(args.len(), Some(DataType::Bool)))
    }

    fn volatility(&self) -> Volatility {
        // Another set has another number.
        Volatility::Immutable
    }

    fn call(&self, _: &CallContext<'_>, args: &[Value]) -> Result<Value> {
        thread_local!(static LAST: RefCell<Option<(i64, Arc<crate::leave::Out>)>> = const { RefCell::new(None) });
        let [Value::Int(n), Value::Ext(_, id)] = args else {
            return Err(Error::invalid_text("a number and a row"));
        };
        let id = <[u8; 16]>::try_from(&id[..]).map_err(|_| Error::invalid_text("a row's id"))?;
        LAST.with_borrow_mut(|last| {
            if last.as_ref().is_none_or(|l| l.0 != *n) {
                let out = crate::leave::numbered(*n).ok_or_else(|| Error::invalid_text("no such cells"))?;
                *last = Some((*n, out));
            }
            Ok(Value::Bool(last.as_ref().is_some_and(|l| l.1.has(Id(id)))))
        })
    }
}

enum Gives {
    Value(DataType),
    /// Why there is no value.
    Why,
    /// The same, but none where only something is empty.
    Fault,
}

/// A formula of one row.
struct Formula {
    name: &'static str,
    gives: Gives,
}

/// A program read.
struct Ready {
    program: Program,
    now: i64,
    before: Vec<(Id, Node)>,
    is: Node,
    far: HashMap<Id, Arc<List>>,
    memo: Memo,
}

impl Ready {
    fn read(text: &str) -> std::result::Result<Self, String> {
        let program: Program = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let node = |t: &str| read(t, Dialect::Stored, &[]).map_err(|f| f.text);
        let before = program
            .before
            .iter()
            .map(|(id, t)| Ok((*id, node(t)?)))
            .collect::<std::result::Result<_, String>>()?;
        let is = node(&program.is)?;
        let now = moment(&program.now).ok_or("no moment")?;
        let held = |(id, n): &(Id, i64)| Ok((*id, far::numbered(*n).ok_or("a column let go")?));
        let far = program.far.iter().map(held).collect::<std::result::Result<_, String>>()?;
        Ok(Self { now, before, is, far, memo: Memo::default(), program })
    }
}

/// `2026-12-30 14:05:00`.
pub(crate) fn moment(t: &str) -> Option<i64> {
    let t = crate::kind::Kind::Moment.check(t).ok()?;
    let n: Vec<i64> = t.split(['-', ' ', ':']).filter_map(|p| p.parse().ok()).collect();
    let day = super::value::day_of(n[0], n[1], n[2])?;
    Some(day * super::value::DAY + ((n[3] * 60 + n[4]) * 60 + n[5]) * 1_000_000)
}

/// Programs read already: the same one is called for every row.
fn ready(text: &str) -> Result<Rc<Ready>> {
    thread_local!(static READ: RefCell<HashMap<String, Rc<Ready>>> = RefCell::default());
    READ.with_borrow_mut(|all| {
        if let Some(r) = all.get(text) {
            return Ok(Rc::clone(r));
        }
        let r = Rc::new(Ready::read(text).map_err(|e| Error::invalid_text(format!("a formula: {e}")))?);
        // A whole column is held no longer than a few statements need it.
        if all.len() >= 64 || !r.far.is_empty() && all.values().filter(|r| !r.far.is_empty()).count() >= 8 {
            all.clear();
        }
        all.insert(text.to_string(), Rc::clone(&r));
        Ok(r)
    })
}

/// A value of the database's.
fn from(v: &Value) -> std::result::Result<Val, Why> {
    Ok(match v {
        Value::Null => Val::Empty,
        Value::Numeric(d) => Val::Number(Number::of(d.mantissa(), d.scale()).ok_or(Why::new("too_large"))?),
        Value::Int(n) => Val::Number(Number::whole(*n)),
        Value::Text(t) => Val::Text(t.clone()),
        Value::Date(d) => Val::Date((*d).into()),
        Value::Timestamp(m) => Val::Moment(*m),
        Value::Bool(b) => Val::Truth(*b),
        _ => return Err(Why::new("no_result")),
    })
}

fn decimal(n: Number) -> Result<Value> {
    let (m, s) = n.parts();
    Ok(Value::Numeric(Decimal::new(m, s)?))
}

fn into(v: Val) -> Result<Value> {
    Ok(match v {
        v if v.is_empty() => Value::Null,
        Val::Empty => Value::Null,
        Val::Number(n) => decimal(n)?,
        Val::Text(t) => Value::Text(t),
        Val::Date(d) => Value::Date(i32::try_from(d).unwrap_or_default()),
        Val::Moment(m) => Value::Timestamp(m),
        Val::Truth(b) => Value::Bool(b),
    })
}

impl ScalarFunction for Formula {
    fn name(&self) -> &str {
        self.name
    }

    fn arity(&self) -> RangeInclusive<usize> {
        1..=2000
    }

    fn resolve(&self, args: &[ArgInfo]) -> Result<Signature> {
        let ty = match self.gives {
            Gives::Value(ty) => ty,
            _ => DataType::Text,
        };
        Ok(Signature::keep(args.len(), Some(ty)))
    }

    fn strict(&self) -> bool {
        false
    }

    fn volatility(&self) -> Volatility {
        Volatility::Immutable
    }

    fn call(&self, _: &CallContext<'_>, args: &[Value]) -> Result<Value> {
        let [Value::Text(program), args @ ..] = args else {
            return Err(Error::invalid_text("a formula comes first"));
        };
        let r = ready(program)?;
        let p = &r.program;
        let values = HashMap::with_capacity(p.columns.len());
        let mut cx = Cx { language: p.language, now: r.now, values, far: &r.far, cells: None, memo: &r.memo };
        if p.reasons {
            for (c, two) in p.columns.iter().zip(args.chunks(2)) {
                let v = match two {
                    [_, Value::Text(why)] => Err(words::from_code(why)),
                    _ => from(&two[0]),
                };
                cx.values.insert(*c, v);
            }
        } else {
            let mut args = args.iter();
            for c in &p.columns {
                let (Some(v), own) = (args.next(), p.own.contains(c)) else { break };
                let is = match own.then(|| args.next()).flatten() {
                    // Something of its own: the column's formula is not asked.
                    Some(Value::Text(mark)) => match crate::own::parts(mark).0 {
                        "" => from(v),
                        why => Err(words::from_code(why)),
                    },
                    Some(_) if r.before.iter().any(|b| b.0 == *c) => continue,
                    _ => from(v),
                };
                cx.values.insert(*c, is);
            }
        }
        for (c, n) in &r.before {
            if cx.values.contains_key(c) {
                continue;
            }
            let v = cx.value(n);
            cx.values.insert(*c, v);
        }
        let is = cx.value(&r.is);
        match (&self.gives, is) {
            (Gives::Value(_), Ok(v)) => into(v),
            (Gives::Fault, Err(w)) if w.code == "empty" => Ok(Value::Null),
            (Gives::Why | Gives::Fault, Err(w)) => Ok(Value::Text(words::code(&w))),
            _ => Ok(Value::Null),
        }
    }
}

#[derive(Clone, Copy)]
enum Of {
    Sum,
    Mean,
    Median,
}

/// Over many rows.
struct Many {
    name: &'static str,
    of: Of,
}

impl Aggregate for Many {
    fn name(&self) -> &str {
        self.name
    }

    fn arity(&self) -> RangeInclusive<usize> {
        1..=1
    }

    fn resolve(&self, args: &[ArgInfo]) -> Result<Signature> {
        Ok(Signature::keep(args.len(), Some(DataType::Numeric)))
    }

    fn start(&self) -> Box<dyn Accumulator> {
        Box::new(State { of: self.of, sum: Ok(Number::ZERO), count: 0, all: vec![] })
    }
}

struct State {
    of: Of,
    sum: std::result::Result<Number, Why>,
    count: i64,
    /// For the one in the middle.
    all: Vec<Number>,
}

impl Accumulator for State {
    fn add(&mut self, args: &[Value]) -> Result<()> {
        if let Some(Ok(Val::Number(n))) = args.first().map(from) {
            match self.of {
                Of::Median => self.all.push(n),
                _ => self.sum = self.sum.clone().and_then(|s| s.plus(n)),
            }
            self.count += 1;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<Value> {
        let is = match self.of {
            Of::Sum => self.sum.clone(),
            Of::Mean if self.count == 0 => mean(&[]),
            Of::Mean => self.sum.clone().and_then(|s| s.over(Number::whole(self.count))),
            Of::Median => middle(std::mem::take(&mut self.all)),
        };
        is.map_or(Ok(Value::Null), decimal)
    }
}
