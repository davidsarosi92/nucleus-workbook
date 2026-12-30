// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! The parts a program is put together from.
//!
//! A program built on this one adds its own [`Part`]s here; nothing here
//! knows of them.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::commands::Open;
use crate::fault::Fault;

/// What a command does: takes its request, gives its answer or says why not.
pub type Command = Box<dyn Fn(&Value) -> Result<Value, Fault> + Send + Sync>;

/// Something the core can do, added as one.
pub trait Part {
    /// Its name, one of its own.
    fn name(&self) -> &'static str;
    /// Adds its commands.
    fn register(&self, r: &mut Registry) -> Result<(), Taken>;
}

/// The name of a part or a command was there already.
#[derive(Debug, PartialEq, Eq)]
pub struct Taken(pub String);

impl fmt::Display for Taken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is added twice", self.0)
    }
}

impl std::error::Error for Taken {}

/// The parts there are, and the commands they brought.
#[derive(Default)]
pub struct Registry {
    parts: Vec<&'static str>,
    commands: BTreeMap<&'static str, Command>,
    books: Arc<Open>,
}

impl Registry {
    /// With the core's own part in it.
    pub fn new() -> Result<Self, Taken> {
        let mut r = Self::default();
        r.add(&crate::Book)?;
        Ok(r)
    }

    /// The workbooks that are open, for the commands of any part.
    pub fn books(&self) -> Arc<Open> {
        Arc::clone(&self.books)
    }

    /// Adds a part with all it brings. A program whose parts do not go
    /// together is not to be started: after an error the registry is of no use.
    pub fn add(&mut self, part: &dyn Part) -> Result<(), Taken> {
        let name = part.name();
        if self.parts.contains(&name) {
            return Err(Taken(name.into()));
        }
        self.parts.push(name);
        part.register(self)
    }

    /// Adds a command, by a name of its own: `part.what`.
    pub fn command(
        &mut self,
        name: &'static str,
        f: impl Fn(&Value) -> Result<Value, Fault> + Send + Sync + 'static,
    ) -> Result<(), Taken> {
        if self.commands.contains_key(name) {
            return Err(Taken(name.into()));
        }
        self.commands.insert(name, Box::new(f));
        Ok(())
    }

    /// The parts, in the order they were added.
    pub fn parts(&self) -> &[&'static str] {
        &self.parts
    }

    /// Carries out the command that `request` names in `do`. `parts` is
    /// answered here: which parts there are.
    pub fn answer(&self, request: &Value) -> Result<Value, Fault> {
        let name = request["do"].as_str().ok_or("a request names its command in `do`")?;
        if name == "parts" {
            return Ok(json!(self.parts));
        }
        let command = self.commands.get(name).ok_or_else(|| format!("no command `{name}`"))?;
        command(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Greeter(&'static str, &'static str);

    impl Part for Greeter {
        fn name(&self) -> &'static str {
            self.0
        }
        fn register(&self, r: &mut Registry) -> Result<(), Taken> {
            r.command(self.1, |q| Ok(json!(format!("hello, {}", q["to"].as_str().ok_or("to whom?")?))))
        }
    }

    #[test]
    fn a_part_from_outside_is_asked_like_the_core() {
        let mut r = Registry::new().unwrap();
        r.add(&Greeter("greeter", "greeter.hello")).unwrap();
        assert_eq!(r.parts(), ["book", "greeter"]);
        assert_eq!(r.answer(&json!({"do": "parts"})).unwrap(), json!(["book", "greeter"]));
        assert_eq!(r.answer(&json!({"do": "greeter.hello", "to": "Anna"})).unwrap(), "hello, Anna");
        assert_eq!(r.answer(&json!({"do": "greeter.hello"})).unwrap_err().text, "to whom?");
    }

    #[test]
    fn nothing_takes_the_place_of_another() {
        let mut r = Registry::new().unwrap();
        assert_eq!(r.add(&Greeter("book", "x.y")), Err(Taken("book".into())));
        assert_eq!(r.add(&Greeter("x", "engine.version")), Err(Taken("engine.version".into())));
    }

    #[test]
    fn what_is_not_there_is_said() {
        let r = Registry::new().unwrap();
        assert_eq!(r.answer(&json!({"do": "no.such"})).unwrap_err().text, "no command `no.such`");
        assert!(r.answer(&json!({})).is_err());
    }
}
