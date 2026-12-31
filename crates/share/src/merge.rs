// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! Two people's changes of one row, met at the hub (`PLAN.md` D4, D5, §5.1).
//!
//! Changes of different cells both stay. Of two changes of the same cell the
//! first to arrive stays, and the hub notes the other in [`LOST`], in the
//! transaction that let it go: so it is noted exactly once, whatever becomes
//! of the answer, and comes to its author by sync like anything else.

/// The hub's table of values that came second. Synced to their authors.
pub const LOST: &str = "wb_lost";

/// Makes [`LOST`] at the hub. The values are text, `NULL` for an empty cell:
/// a `json` column's `null` would come to the devices as no value at all.
/// `whole` is the row as its author had it.
pub fn make_lost() -> String {
    format!(
        "CREATE TABLE IF NOT EXISTS {LOST} (id uuid PRIMARY KEY DEFAULT uuidv7(), author text NOT NULL,
            at timestamptz NOT NULL DEFAULT now(), sheet text NOT NULL, row_id uuid NOT NULL,
            col text NOT NULL, mine text, theirs text, whole text NOT NULL)"
    )
}

/// The statements that make `sheet`'s rows meet by their cells. `sheet` is a
/// table's inner name, made by the program: letters, digits and `_`. Its key
/// is the column `id`.
///
/// The second cannot run in a transaction block, so a hub stopped between them
/// has no rule yet: both may be run again, and no device is let in before.
pub fn by_cell(sheet: &str) -> [String; 2] {
    assert!(sheet.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'), "an inner name: {sheet}");
    [
        format!(
            "CREATE OR REPLACE FUNCTION wb_merge_{sheet}(before json, server json, device json) RETURNS json
LANGUAGE plpgsql AS $$
DECLARE
    c record;
    merged json := server;
BEGIN
    IF 'null'::json = server AND 'null'::json = device THEN
        RETURN server;    -- deleted by both
    END IF;
    IF 'null'::json IN (before, server, device) THEN
        RAISE EXCEPTION 'the row was deleted on one side and changed on the other' USING ERRCODE = '23N01';
    END IF;
    FOR c IN SELECT key, value AS mine, before -> key AS was, server -> key AS theirs FROM json_each(device) LOOP
        CONTINUE WHEN c.mine IS NOT DISTINCT FROM c.was        -- not changed here
                   OR c.mine IS NOT DISTINCT FROM c.theirs;    -- the same from both
        IF c.theirs IS DISTINCT FROM c.was THEN
            INSERT INTO {LOST} (author, sheet, row_id, col, mine, theirs, whole)
            VALUES (current_user, '{sheet}', (server ->> 'id')::uuid, c.key, device ->> c.key, server ->> c.key, device::text);
        ELSE
            merged := merged || json_build_object(c.key, c.mine);
        END IF;
    END LOOP;
    RETURN merged;
END $$"
        ),
        format!("ALTER TABLE {sheet} SET (sync_conflict = 'merge:wb_merge_{sheet}')"),
    ]
}
