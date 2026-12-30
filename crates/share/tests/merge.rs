// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Two people's changes of one row, case by case (`PLAN.md` D4, D5).

mod world;

use nucleus_client::{Client, sync};
use nucleus_embedded::{Database, MEMORY};
use world::{make_device, make_hub, open, run};

const ROW: &str = "018f0000-0000-7000-8000-000000000001";

struct Two {
    hub: Database,
    h: Client,
    // Closed after their sessions.
    d: [Client; 2],
    _dbs: [Database; 2],
}

impl Two {
    fn new() -> Self {
        let hub = Database::open(MEMORY, "history=1h").unwrap();
        let mut h = open(&hub);
        make_hub(&mut h);
        run(&mut h, &format!("INSERT INTO s VALUES ('{ROW}', 'a0', 'b0', NULL, 'd0')"));
        let dbs = [(); 2].map(|()| Database::open(MEMORY, "").unwrap());
        let mut t = Self { d: [open(&dbs[0]), open(&dbs[1])], hub, h, _dbs: dbs };
        for i in 0..2 {
            make_device(&mut t.d[i]);
            t.round(i);
        }
        t
    }

    fn round(&mut self, i: usize) {
        sync::round(&mut self.d[i], &mut open(&self.hub), None).unwrap();
    }

    /// Both change the row knowing nothing of each other; the first's comes first.
    fn meet(first: &str, second: &str) -> Self {
        let mut t = Self::new();
        run(&mut t.d[0], first);
        run(&mut t.d[1], second);
        for i in [0, 1, 0] {
            t.round(i);
        }
        assert_eq!(t.sheet(0), t.sheet(1));
        assert_eq!(run(&mut t.h, "SELECT a, b, c, d FROM s"), t.sheet(0));
        t
    }

    fn sheet(&mut self, i: usize) -> Vec<Vec<String>> {
        run(&mut self.d[i], "SELECT a, b, c, d FROM s")
    }

    fn lost(&mut self, i: usize) -> Vec<Vec<String>> {
        run(&mut self.d[i], "SELECT col, mine, theirs FROM wb_lost ORDER BY col")
    }

    fn refused(&mut self, i: usize) -> usize {
        run(&mut self.d[i], "SELECT code FROM nc_sync_refused").len()
    }
}

#[test]
fn different_cells_both_stay() {
    let mut t = Two::meet("UPDATE s SET a = 'a1'", "UPDATE s SET b = 'b2'");
    assert_eq!(t.sheet(0), [["a1", "b2", "NULL", "d0"]]);
    assert!(t.lost(1).is_empty() && t.refused(1) == 0);
}

#[test]
fn of_the_same_cell_the_first_stays_and_the_second_is_noted() {
    let mut t = Two::meet("UPDATE s SET a = 'a1'", "UPDATE s SET a = 'a2', b = 'b2'");
    assert_eq!(t.sheet(0), [["a1", "b2", "NULL", "d0"]], "its other cell is taken");
    assert_eq!(t.lost(1), [["a", "a2", "a1"]]);
    assert_eq!(t.refused(1), 0);
}

#[test]
fn the_same_value_from_both_is_no_conflict() {
    let mut t = Two::meet("UPDATE s SET a = 'x'", "UPDATE s SET a = 'x'");
    assert_eq!(t.sheet(0), [["x", "b0", "NULL", "d0"]]);
    assert!(t.lost(1).is_empty());
}

#[test]
fn empty_is_a_value_like_any_other() {
    let mut t = Two::meet("UPDATE s SET a = NULL, c = 'c1'", "UPDATE s SET a = 'a2', c = 'c2', d = NULL");
    assert_eq!(t.sheet(0), [["NULL", "b0", "c1", "NULL"]]);
    assert_eq!(t.lost(1), [["a", "a2", "NULL"], ["c", "c2", "c1"]]);
}

#[test]
fn deleted_on_one_side_and_changed_on_the_other_is_refused() {
    let mut t = Two::meet("DELETE FROM s", "UPDATE s SET a = 'a2'");
    assert!(t.sheet(1).is_empty());
    assert_eq!(t.refused(1), 1);
    let mut t = Two::meet("UPDATE s SET a = 'a1'", "DELETE FROM s");
    assert_eq!(t.sheet(1), [["a1", "b0", "NULL", "d0"]], "the row comes back");
    assert_eq!(t.refused(1), 1);
}

#[test]
fn deleted_by_both_is_no_conflict() {
    let mut t = Two::meet("DELETE FROM s", "DELETE FROM s");
    assert!(t.sheet(1).is_empty() && t.refused(1) == 0);
}

/// D5's *Overwrite with mine*: an ordinary change, if the cell still holds
/// what the question showed.
#[test]
fn overwriting_is_asked_again_if_the_cell_changed_meanwhile() {
    let mut t = Two::meet("UPDATE s SET a = 'a1'", "UPDATE s SET a = 'a2'");
    run(&mut t.d[1], "UPDATE s SET a = 'a2' WHERE a = 'a1'");
    run(&mut t.d[1], "DELETE FROM wb_lost");
    t.round(1);
    t.round(0);
    assert_eq!(t.sheet(0), [["a2", "b0", "NULL", "d0"]]);
    assert!(t.lost(0).is_empty(), "answered, the question is gone");

    let mut t = Two::meet("UPDATE s SET a = 'a1'", "UPDATE s SET a = 'a2'");
    run(&mut t.d[0], "UPDATE s SET a = 'a3'");
    run(&mut t.d[1], "UPDATE s SET a = 'a2' WHERE a = 'a1'");
    t.round(0);
    t.round(1);
    assert_eq!(t.sheet(1), [["a3", "b0", "NULL", "d0"]]);
    assert_eq!(t.lost(1).last().unwrap(), &["a", "a2", "a3"], "asked again, with the new one");
}

/// A sheet's structure changes while a device is away with changes of its own.
#[test]
fn a_new_column_loses_nothing_of_a_device_that_was_away() {
    let mut t = Two::new();
    run(&mut t.d[0], "UPDATE s SET a = 'a1'");
    run(&mut t.h, "ALTER TABLE s ADD COLUMN e text");
    run(&mut t.h, "UPDATE s SET b = 'b9', e = 'e9'");
    t.round(0);
    t.round(0);
    assert_eq!(run(&mut t.d[0], "SELECT a, b, e FROM s"), [["a1", "b9", "e9"]]);
}
