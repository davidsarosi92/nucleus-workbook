// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! A page with places for a row's values: an offer, a delivery note, a sheet
//! of labels. It belongs to a sheet; what is on it is put together here, how
//! it is drawn is the window's.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::computed::now;
use crate::engine::{Engine, Row};
use crate::look::Look;
use crate::step::Step;
use crate::{Column, Fault, Id, Kind, Language, Workbook};

pub const PAGES: &str = "CREATE TABLE IF NOT EXISTS wb_page (id uuid PRIMARY KEY, sheet uuid NOT NULL, \
     name text NOT NULL, form text NOT NULL, deleted boolean NOT NULL)";

/// Lines a page may have.
const BLOCKS: usize = 200;
/// Characters of a line.
const LONG: usize = 10_000;
/// The least a label measures, in millimetres.
const LEAST: f64 = 10.0;

/// The paper it is printed on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Paper {
    /// 210 by 297 mm.
    #[default]
    A4,
    /// 8.5 by 11 inches.
    Letter,
}

/// What a line of a page is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Is {
    /// Words and values.
    #[default]
    Text,
    /// A line across.
    Line,
    /// Room as high as a line of its size.
    Space,
}

/// Where the words of a line stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    /// As one reads.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// At the other side.
    Right,
}

fn usual() -> f64 {
    11.0
}

/// One line of a page. Its `text` is as the user writes it, with names of
/// columns between braces, or as it is stored, with their ids.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    /// What it is.
    #[serde(default)]
    pub is: Is,
    /// `{Name}` is a column's value, `{today}` the day, `{{` a brace.
    #[serde(default)]
    pub text: String,
    /// Of its letters, in points.
    #[serde(default = "usual")]
    pub size: f64,
    /// Heavier letters.
    #[serde(default)]
    pub bold: bool,
    /// Where it stands.
    #[serde(default)]
    pub align: Align,
}

/// A page: its paper, how many labels are on it, and the lines of each.
/// Measures are in millimetres.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// What it is printed on.
    #[serde(default)]
    pub paper: Paper,
    /// On its longer side.
    #[serde(default)]
    pub lying: bool,
    /// Labels side by side.
    pub across: u32,
    /// Labels one below another.
    pub down: u32,
    /// Left and right.
    pub margin_x: f64,
    /// Above and below.
    pub margin_y: f64,
    /// Between labels side by side.
    #[serde(default)]
    pub gap_x: f64,
    /// Between labels one below another.
    #[serde(default)]
    pub gap_y: f64,
    /// Within a label.
    #[serde(default)]
    pub pad: f64,
    /// Its lines.
    pub blocks: Vec<Block>,
}

/// A page of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Lasting.
    pub id: Id,
    /// Whose rows fill it.
    pub sheet: Id,
    /// As shown.
    pub name: String,
    /// As it is stored.
    pub form: Form,
    /// Not shown any more; it can come back.
    pub deleted: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Part {
    Words(String),
    Column(Id),
    Today,
}

/// The parts of a line, by what `find` makes of a name.
fn parts(text: &str, find: impl Fn(&str) -> Result<Part, Fault>) -> Result<Vec<Part>, Fault> {
    let (mut out, mut words, mut left) = (vec![], String::new(), text);
    while let Some(at) = left.find(['{', '}']) {
        words += &left[..at];
        let two = left[at..].starts_with("{{") || left[at..].starts_with("}}");
        if two || left[at..].starts_with('}') {
            words.push_str(&left[at..=at]);
            left = &left[at + if two { 2 } else { 1 }..];
            continue;
        }
        let end = left[at..]
            .find('}')
            .ok_or_else(|| Fault::new("open_brace", "a name that begins with { has to end with }".into()))?;
        if !words.is_empty() {
            out.push(Part::Words(std::mem::take(&mut words)));
        }
        out.push(find(left[at + 1..at + end].trim())?);
        left = &left[at + end + 1..];
    }
    words += left;
    if !words.is_empty() {
        out.push(Part::Words(words));
    }
    Ok(out)
}

fn stored(text: &str) -> Result<Vec<Part>, Fault> {
    parts(text, |name| Ok(if name == "today" { Part::Today } else { Part::Column(name.parse()?) }))
}

fn write(parts: &[Part], name: impl Fn(Id) -> String, today: &str) -> String {
    let one = |p: &Part| match p {
        Part::Words(w) => w.replace('{', "{{").replace('}', "}}"),
        Part::Column(id) => format!("{{{}}}", name(*id)),
        Part::Today => format!("{{{today}}}"),
    };
    parts.iter().map(one).collect()
}

impl Form {
    fn check(&self) -> Result<(), Fault> {
        let (w, h) = match self.paper {
            Paper::A4 => (210.0, 297.0),
            Paper::Letter => (215.9, 279.4),
        };
        let (w, h) = if self.lying { (h, w) } else { (w, h) };
        let all = [self.margin_x, self.margin_y, self.gap_x, self.gap_y, self.pad];
        let size = |whole: f64, margin: f64, gap: f64, n: u32| {
            (whole - 2.0 * margin - gap * f64::from(n.saturating_sub(1))) / f64::from(n)
        };
        let fits = (1..=20).contains(&self.across)
            && (1..=50).contains(&self.down)
            && all.iter().all(|m| (0.0..=100.0).contains(m))
            && size(w, self.margin_x, self.gap_x, self.across) - 2.0 * self.pad >= LEAST / 2.0
            && size(h, self.margin_y, self.gap_y, self.down) - 2.0 * self.pad >= LEAST / 2.0
            && size(w, self.margin_x, self.gap_x, self.across) >= LEAST
            && size(h, self.margin_y, self.gap_y, self.down) >= LEAST;
        if !fits {
            return Err(Fault::new("page_size", "labels of that size do not fit on the paper".into()));
        }
        let long = self.blocks.len() > BLOCKS || self.blocks.iter().any(|b| b.text.chars().count() > LONG);
        if long || self.blocks.iter().any(|b| !(4.0..=96.0).contains(&b.size)) {
            return Err(Fault::new("page_long", "too much for a page".into()).with("limit", BLOCKS));
        }
        Ok(())
    }
}

/// Every page, those deleted too.
pub fn pages(e: &mut Engine) -> Result<Vec<Page>, Fault> {
    let sql = "SELECT id::text, sheet::text, name, form, deleted::text FROM wb_page ORDER BY lower(name), id";
    e.rows(sql, &[])?
        .into_iter()
        .map(|r| {
            let [id, sheet, name, form, deleted] = <[_; 5]>::try_from(r).map_err(|_| "five are asked for")?;
            let text = |v: Option<String>| v.ok_or("a page without a part");
            Ok(Page {
                id: text(id)?.parse()?,
                sheet: text(sheet)?.parse()?,
                name: text(name)?,
                form: serde_json::from_str(&text(form)?).map_err(|e| e.to_string())?,
                deleted: text(deleted)? == "true",
            })
        })
        .collect()
}

/// Puts one down; as it was before.
pub fn go(e: &mut Engine, p: Page) -> Result<Page, Fault> {
    let old = pages(e)?.into_iter().find(|o| o.id == p.id);
    e.rows(
        "INSERT INTO wb_page VALUES ($1::uuid, $2::uuid, $3, $4, $5::boolean) ON CONFLICT (id) DO UPDATE \
         SET name = excluded.name, form = excluded.form, deleted = excluded.deleted",
        &[
            &p.id.to_string(),
            &p.sheet.to_string(),
            &p.name,
            &json!(p.form).to_string(),
            &p.deleted.to_string(),
        ],
    )?;
    Ok(old.unwrap_or(Page { deleted: true, ..p }))
}

impl Workbook {
    /// The pages of a sheet.
    pub fn pages_of(&self, sheet: Id) -> impl Iterator<Item = &Page> {
        self.every_page().iter().filter(move |p| p.sheet == sheet && !p.deleted)
    }

    fn today(&self) -> &'static str {
        match self.language() {
            Language::Hu => "ma",
            Language::En => "today",
        }
    }

    /// As the user writes it.
    pub(crate) fn describe_pages(&self, sheet: Id) -> Vec<Value> {
        let name =
            |id: Id| self.columns(sheet).find(|c| c.id == id).map_or_else(|| "?".into(), |c| c.name.clone());
        let show = |f: &Form| {
            let mut f = f.clone();
            for b in &mut f.blocks {
                b.text = stored(&b.text).map_or_else(|_| b.text.clone(), |p| write(&p, name, self.today()));
            }
            f
        };
        self.pages_of(sheet).map(|p| json!({"id": p.id, "name": p.name, "form": show(&p.form)})).collect()
    }

    /// What a user wrote, as it is stored.
    fn read_page(&self, sheet: Id, form: &Form) -> Result<Form, Fault> {
        form.check()?;
        let columns: Vec<&Column> = self.columns(sheet).collect();
        let find = |name: &str| {
            let is = name.to_lowercase();
            if let Some(c) = columns.iter().find(|c| c.name.to_lowercase() == is) {
                return Ok(Part::Column(c.id));
            }
            // In either language, as the page may come from another's workbook.
            if is == "ma" || is == "today" {
                return Ok(Part::Today);
            }
            Err(Fault::new("no_such_name", format!("no column {name:?}")).with("name", name))
        };
        let mut form = form.clone();
        for b in &mut form.blocks {
            b.text = if b.is == Is::Text {
                write(&parts(&b.text, find)?, |id| id.to_string(), "today")
            } else {
                String::new()
            };
        }
        Ok(form)
    }

    /// A page, new or changed. Of a sheet no two have the same name.
    pub(crate) fn plan_page(
        &self,
        id: Option<Id>,
        sheet: Id,
        name: &str,
        form: &Form,
    ) -> Result<(Vec<Step>, Vec<Id>), Fault> {
        self.sheet(sheet)?;
        if self.shape(sheet).is_some() {
            return Err(Fault::new("is_a_summary", "it has no rows of its own".into()));
        }
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(Fault::new("no_name", "it has no name".into()));
        }
        if name.chars().count() > 100 {
            return Err(Fault::new("long_name", "too long a name".into()).with("limit", 100));
        }
        let taken = |p: &&Page| Some(p.id) != id && p.name.to_lowercase() == name.to_lowercase();
        if self.pages_of(sheet).any(|p| taken(&p)) {
            return Err(Fault::new("name_taken", format!("there is a page {name:?}")).with("name", name));
        }
        let old = match id {
            None => None,
            Some(id) => Some(self.page(id)?),
        };
        let new = id.unwrap_or_else(Id::new);
        let page = Page { id: new, sheet, name, form: self.read_page(sheet, form)?, deleted: false };
        Ok((if old == Some(&page) { vec![] } else { vec![Step::Page(page)] }, vec![new]))
    }

    pub(crate) fn page(&self, id: Id) -> Result<&Page, Fault> {
        let p = self.every_page().iter().find(|p| p.id == id && !p.deleted);
        p.ok_or_else(|| Fault::new("no_such_page", "no such page".into()))
    }

    /// The lines of a page as `form` has them, for rows of a window: filled,
    /// or null for one that has nothing but empty places in it. Values are as
    /// the cells show them.
    pub fn fill_page(
        &mut self,
        view: u64,
        form: &Form,
        from: usize,
        count: usize,
        l: Language,
    ) -> Result<Vec<Vec<Option<String>>>, Fault> {
        let sheet = self.sheet_of(view)?;
        self.speak(l);
        let form = self.read_page(sheet, form)?;
        let ids = self.ids(view, from, from.saturating_add(count))?;
        // A window of its own: the user's may hide columns.
        let (whole, _) = self.view(sheet)?;
        self.set_look(whole, Look::default(), Some(ids.clone()), None);
        let rows = (|| {
            let looks = self.looks(whole, &ids)?;
            self.shown(whole, 0, ids.len(), l, usize::MAX, Some(&looks))
        })();
        let columns: Vec<Id> = self.columns(sheet).map(|c| c.id).collect();
        self.close_view(whole);
        let now = now();
        let today = l.show(Kind::Date, now.get(..10).unwrap_or(&now));
        let blocks = form.blocks.iter().map(|b| stored(&b.text)).collect::<Result<Vec<_>, _>>()?;
        let fill = |r: &Row, p: &Vec<Part>| -> Option<String> {
            let (mut text, mut places, mut any) = (String::new(), false, false);
            for part in p {
                match part {
                    Part::Words(w) => {
                        text += w;
                        any |= !w.trim().is_empty();
                    }
                    Part::Today => {
                        text += &today;
                        any = true;
                    }
                    Part::Column(id) => {
                        places = true;
                        let v =
                            columns.iter().position(|c| c == id).and_then(|i| r[i].as_deref()).unwrap_or("");
                        any |= !v.is_empty();
                        text += v;
                    }
                }
            }
            (any || !places).then_some(text)
        };
        Ok(rows?.iter().map(|(_, r)| blocks.iter().map(|p| fill(r, p)).collect()).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braces_and_names() {
        let find = |n: &str| Ok(if n == "x" { Part::Today } else { Part::Words(format!("<{n}>")) });
        let read = |t: &str| parts(t, find);
        let w = |t: &str| Part::Words(t.into());
        assert_eq!(read("a {x} b").unwrap(), [w("a "), Part::Today, w(" b")]);
        assert_eq!(read("{{x}} {x}}").unwrap(), [w("{x} "), Part::Today, w("}")]);
        assert_eq!(read("").unwrap(), []);
        assert_eq!(read("a {x").unwrap_err().code, "open_brace");
        let all = [w("{ and }"), Part::Today];
        assert_eq!(write(&all, |_| String::new(), "x"), "{{ and }}{x}");
        assert_eq!(read("{{ and }}{x}").unwrap(), all);
    }

    #[test]
    fn labels_have_to_fit() {
        let form = |across, down, margin: f64| -> Form {
            serde_json::from_value(
                json!({"across": across, "down": down, "margin_x": margin, "margin_y": margin, "blocks": []}),
            )
            .unwrap()
        };
        assert!(form(3, 8, 0.0).check().is_ok() && form(1, 1, 20.0).check().is_ok());
        assert_eq!(form(20, 1, 10.0).check().unwrap_err().code, "page_size");
        assert_eq!(form(0, 1, 10.0).check().unwrap_err().code, "page_size");
    }
}
