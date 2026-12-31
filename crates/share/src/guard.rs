// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

//! What the hub sees to by itself, whatever program a device runs: who changed
//! what and when, and that what is locked stays (`PLAN.md` §10, 4.3).
//!
//! Both are triggers that run with the hub's own rights: a device can neither
//! read the log nor write into it. A change is one of a user's only if it was
//! typed: what a formula gives is computed by each device, and is no news.

/// The hub's log. Not synced: a device asks for what it shows.
pub const LOG: &str = "wb_log";
/// So many entries of it are given at once.
pub const AT_ONCE: usize = 100;
/// The error of a change of something locked.
pub const LOCKED: &str = "WB001";
/// The sheets' descriptions whose changes are in the log too.
const DESCRIBED: [&str; 3] = ["wb_sheet", "wb_column", "wb_formula"];

/// The statements that make the log and the functions; again they do nothing.
///
/// Texts are cut at 1000 letters. `cells`: by field, what was there and what is.
pub fn make() -> [String; 6] {
    let part = |of: &str| format!("substr({of}, strpos({of}, chr(10)) + 1)");
    [
        format!(
            "CREATE TABLE IF NOT EXISTS {LOG} (id uuid PRIMARY KEY DEFAULT uuidv7(), at timestamptz NOT NULL DEFAULT now(),
                device text, what text NOT NULL, of text NOT NULL, row_id uuid, cells json NOT NULL)"
        ),
        format!("CREATE INDEX IF NOT EXISTS {LOG}_row ON {LOG} (row_id, id)"),
        "CREATE INDEX IF NOT EXISTS wb_style_locked ON wb_style (sheet) WHERE locked = 'true'".into(),
        // Whether the field `k` was typed into. A cell's mark is why it has no
        // value, a line's end, and its own formula: empty for a typed value.
        format!(
            "CREATE OR REPLACE FUNCTION wb_typed(k text, o json, n json) RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    c record;
    mark text;
BEGIN
    SELECT w.field, f.formula, f.marks INTO c FROM wb_column w LEFT JOIN wb_formula f ON f.id = w.id
        WHERE w.field = k OR f.marks = k LIMIT 1;
    IF NOT FOUND THEN
        RETURN true;    -- its column comes after it
    END IF;
    IF c.marks = k THEN
        RETURN {} IS DISTINCT FROM {};
    END IF;
    mark := CASE WHEN c.marks IS NULL THEN NULL ELSE coalesce(n ->> c.marks, o ->> c.marks) END;
    IF mark IS NULL THEN
        RETURN c.formula IS NULL;
    END IF;
    RETURN {} = '';
END $$",
            part("(o ->> k)"),
            part("(n ->> k)"),
            part("mark")
        ),
        format!(
            "CREATE OR REPLACE FUNCTION wb_logged() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    c record;
    o json := '{{}}';
    n json := '{{}}';
    d json := '{{}}';
    some boolean := TG_OP <> 'UPDATE';
BEGIN
    IF TG_OP <> 'INSERT' THEN o := to_json(OLD); END IF;
    IF TG_OP <> 'DELETE' THEN n := to_json(NEW); END IF;
    FOR c IN SELECT key FROM json_each(CASE WHEN TG_OP = 'DELETE' THEN o ELSE n END) LOOP
        CONTINUE WHEN c.key IN ('id', 'place') OR (o ->> c.key) IS NOT DISTINCT FROM (n ->> c.key);
        CONTINUE WHEN TG_TABLE_NAME LIKE 's\\_%' AND NOT wb_typed(c.key, o, n);
        d := d || json_build_object(c.key, json_build_array(left(o ->> c.key, 1000), left(n ->> c.key, 1000)));
        some := true;
    END LOOP;
    IF some THEN
        INSERT INTO {LOG} (device, what, of, row_id, cells) VALUES
            (session_user, lower(TG_OP), TG_TABLE_NAME, coalesce(n ->> 'id', o ->> 'id')::uuid, d);
    END IF;
    RETURN NULL;
END $$"
        ),
        format!(
            "CREATE OR REPLACE FUNCTION wb_guarded() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER AS $$
DECLARE
    c record;
    o json;
    n json := '{{}}';
    is_locked text;
    of uuid := substr(TG_TABLE_NAME, 3)::uuid;
BEGIN
    IF NOT EXISTS (SELECT 1 FROM wb_style WHERE sheet = of AND locked = 'true')
        AND NOT EXISTS (SELECT 1 FROM wb_style WHERE at = 'b' AND locked = 'true') THEN
        IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
        RETURN NEW;
    END IF;
    o := to_json(OLD);
    IF TG_OP <> 'DELETE' THEN n := to_json(NEW); END IF;
    FOR c IN SELECT w.id, w.field, f.marks FROM wb_column w LEFT JOIN wb_formula f ON f.id = w.id
             WHERE w.sheet = of AND NOT w.deleted LOOP
        CONTINUE WHEN TG_OP = 'UPDATE'
            AND ((o ->> c.field) IS NOT DISTINCT FROM (n ->> c.field) OR NOT wb_typed(c.field, o, n))
            AND (c.marks IS NULL OR (o ->> c.marks) IS NOT DISTINCT FROM (n ->> c.marks) OR NOT wb_typed(c.marks, o, n));
        -- Of the cell, else its row, its column, the sheet, the workbook.
        is_locked := coalesce(
            (SELECT locked FROM wb_style WHERE at = 'x' || replace(OLD.id::text, '-', '') || replace(c.id::text, '-', '')),
            (SELECT locked FROM wb_style WHERE at = 'r' || replace(OLD.id::text, '-', '')),
            (SELECT locked FROM wb_style WHERE at = 'c' || replace(c.id::text, '-', '')),
            (SELECT locked FROM wb_style WHERE at = 's' || replace(of::text, '-', '')),
            (SELECT locked FROM wb_style WHERE at = 'b'));
        IF is_locked = 'true' THEN
            RAISE EXCEPTION 'it is locked' USING ERRCODE = '{LOCKED}';
        END IF;
    END LOOP;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    RETURN NEW;
END $$"
        ),
    ]
}

/// The statements that have the table `t` seen to; `sheet`: it is one's.
pub fn over(t: &str, sheet: bool) -> Vec<String> {
    let logged = format!(
        "CREATE OR REPLACE TRIGGER wb_logged AFTER INSERT OR UPDATE OR DELETE ON {t} FOR EACH ROW EXECUTE FUNCTION wb_logged()"
    );
    if sheet {
        let guarded = format!(
            "CREATE OR REPLACE TRIGGER wb_guarded BEFORE UPDATE OR DELETE ON {t} FOR EACH ROW EXECUTE FUNCTION wb_guarded()"
        );
        vec![logged, guarded]
    } else if DESCRIBED.contains(&t) {
        vec![logged]
    } else {
        vec![]
    }
}
