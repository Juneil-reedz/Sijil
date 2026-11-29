//! School settings, programs, subjects, school years, fees, scholarships and class offerings.

use crate::api::User;
use crate::auth::audit;
use crate::db::{self, err, row_req, rows, Args, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Map, Value};

const SETTING_KEYS: &[&str] = &[
    "schoolName", "schoolNameEn", "schoolNameAr", "schoolAddress", "registrarName", "tuitionPerUnit", "maxUnits",
    "jumuahStart", "jumuahEnd",
];

pub fn settings(c: &Connection) -> Res<Value> {
    let mut m = Map::new();
    for r in rows(c, "SELECT key, value FROM settings", [])? {
        if let (Some(k), Some(v)) = (r["key"].as_str(), r.get("value")) {
            m.insert(k.to_string(), v.clone());
        }
    }
    Ok(Value::Object(m))
}

pub fn valid_time(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() == 5 && b[2] == b':' && t[..2].parse::<u8>().map(|h| h < 24).unwrap_or(false) && t[3..].parse::<u8>().map(|m| m < 60).unwrap_or(false)
}

pub fn save_settings(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let obj = a.0.as_object().ok_or("Nothing to save.")?;
    for (k, v) in obj {
        if !SETTING_KEYS.contains(&k.as_str()) {
            continue;
        }
        let val = match v {
            Value::String(s) => s.trim().to_string(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        match k.as_str() {
            "schoolName" if val.is_empty() => return Err("The school name can't be empty.".into()),
            "tuitionPerUnit" if val.parse::<f64>().map(|x| x < 0.0).unwrap_or(true) => {
                return Err("Tuition per unit must be a number, 0 or more.".into())
            }
            "maxUnits" if val.parse::<f64>().map(|x| x <= 0.0).unwrap_or(true) => {
                return Err("Max units must be a number above 0.".into())
            }
            "jumuahStart" | "jumuahEnd" if !valid_time(&val) => return Err("Use a time like 11:30 for the Jumu'ah block.".into()),
            _ => {}
        }
        c.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value", params![k, val])
            .map_err(err)?;
    }
    if db::setting(c, "jumuahEnd") <= db::setting(c, "jumuahStart") {
        return Err("The Jumu'ah block must end after it starts.".into());
    }
    audit(c, Some(u.id), "Saved school settings", "");
    settings(c)
}

// ---------- programs ----------

pub fn programs(c: &Connection) -> Res<Value> {
    Ok(json!(rows(
        c,
        r#"SELECT p.id, p.code, p.name, p.department, p.years, p.active,
             (SELECT COUNT(*) FROM students s WHERE s.program_id = p.id AND s.status = 'active') AS "students"
           FROM programs p ORDER BY p.active DESC, p.code"#,
        [],
    )?))
}

pub fn save_program(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let code = a.str("code", "Program code")?.to_uppercase();
    let name = a.str("name", "Program name")?;
    let years = a.opt_i64("years").unwrap_or(4).clamp(1, 8);
    let active = !a.has("active") || a.bool("active");
    let id = match a.opt_i64("id") {
        Some(id) => {
            c.execute("UPDATE programs SET code=?1, name=?2, department=?3, years=?4, active=?5 WHERE id=?6",
                params![code, name, a.text("department"), years, active, id]).map_err(err)?;
            id
        }
        None => {
            c.execute("INSERT INTO programs (code, name, department, years) VALUES (?1, ?2, ?3, ?4)",
                params![code, name, a.text("department"), years]).map_err(err)?;
            c.last_insert_rowid()
        }
    };
    audit(c, Some(u.id), "Saved program", &code);
    Ok(json!({ "id": id }))
}

pub fn delete_program(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Program")?;
    let used: i64 = c.query_row("SELECT COUNT(*) FROM students WHERE program_id = ?1", [id], |r| r.get(0)).map_err(err)?;
    if used > 0 {
        return Err(format!("{used} student(s) are in this program. Mark it inactive instead."));
    }
    c.execute("DELETE FROM programs WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted program", &id.to_string());
    Ok(Value::Null)
}

// ---------- subjects ----------

pub fn subjects(c: &Connection) -> Res<Value> {
    let mut list = rows(
        c,
        r#"SELECT id, code, title, units, lab_fee AS "labFee", description, active FROM subjects ORDER BY active DESC, code"#,
        [],
    )?;
    let pre = rows(c, r#"SELECT p.subject_id AS "s", p.prereq_id AS "p", x.code FROM prerequisites p JOIN subjects x ON x.id = p.prereq_id"#, [])?;
    for s in list.iter_mut() {
        let id = s["id"].as_i64();
        let mine: Vec<&Value> = pre.iter().filter(|r| r["s"].as_i64() == id).collect();
        s["prereqIds"] = json!(mine.iter().map(|r| r["p"].clone()).collect::<Vec<_>>());
        s["prereqs"] = json!(mine.iter().map(|r| r["code"].clone()).collect::<Vec<_>>());
    }
    Ok(json!(list))
}

pub fn save_subject(c: &mut Connection, u: &User, a: &Args) -> Res<Value> {
    let code = a.str("code", "Subject code")?.to_uppercase();
    let title = a.str("title", "Subject title")?;
    let units = a.f64("units", "Units")?;
    if !(0.0..=12.0).contains(&units) {
        return Err("Units must be between 0 and 12.".into());
    }
    let lab_fee = a.opt_f64("labFee").unwrap_or(0.0).max(0.0);
    let active = !a.has("active") || a.bool("active");
    let prereqs: Vec<i64> = a.0.get("prereqIds").and_then(|v| v.as_array()).map(|v| v.iter().filter_map(|x| x.as_i64()).collect()).unwrap_or_default();
    let tx = c.transaction().map_err(err)?;
    let id = match a.opt_i64("id") {
        Some(id) => {
            tx.execute("UPDATE subjects SET code=?1, title=?2, units=?3, lab_fee=?4, description=?5, active=?6 WHERE id=?7",
                params![code, title, units, lab_fee, a.text("description"), active, id]).map_err(err)?;
            id
        }
        None => {
            tx.execute("INSERT INTO subjects (code, title, units, lec_hours, lab_fee, description) VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
                params![code, title, units, lab_fee, a.text("description")]).map_err(err)?;
            tx.last_insert_rowid()
        }
    };
    tx.execute("DELETE FROM prerequisites WHERE subject_id = ?1", [id]).map_err(err)?;
    for p in prereqs {
        if p == id {
            return Err("A subject can't be its own prerequisite.".into());
        }
        tx.execute("INSERT OR IGNORE INTO prerequisites (subject_id, prereq_id) VALUES (?1, ?2)", [id, p]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    audit(c, Some(u.id), "Saved subject", &code);
    Ok(json!({ "id": id }))
}

pub fn delete_subject(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Subject")?;
    let used: i64 = c.query_row("SELECT COUNT(*) FROM sections WHERE subject_id = ?1", [id], |r| r.get(0)).map_err(err)?;
    if used > 0 {
        return Err("This subject has classes. Mark it inactive instead.".into());
    }
    c.execute("DELETE FROM curriculum WHERE subject_id = ?1", [id]).map_err(err)?;
    c.execute("DELETE FROM subjects WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted subject", &id.to_string());
    Ok(Value::Null)
}

// ---------- school years and semesters ----------

pub fn current_term(c: &Connection) -> Option<i64> {
    db::setting(c, "currentTermId").parse().ok().filter(|id: &i64| {
        c.query_row("SELECT 1 FROM terms WHERE id = ?1", [*id], |_| Ok(())).optional().ok().flatten().is_some()
    })
}

pub fn term_name(c: &Connection, id: i64) -> String {
    c.query_row("SELECT semester, school_year FROM terms WHERE id = ?1", [id], |r| {
        let sem: String = r.get(0)?;
        let sy: String = r.get(1)?;
        Ok(if sem == "Summer" { format!("Summer, SY {sy}") } else { format!("{sem} Semester, SY {sy}") })
    })
    .unwrap_or_default()
}

pub fn terms(c: &Connection) -> Res<Value> {
    let cur = current_term(c);
    let mut list = rows(
        c,
        r#"SELECT t.id, t.school_year AS "schoolYear", t.semester, t.start_date AS "startDate", t.end_date AS "endDate",
             t.enrollment_open AS "open",
             (SELECT COUNT(*) FROM enrollments e WHERE e.term_id = t.id AND e.status = 'enrolled') AS "enrolled"
           FROM terms t ORDER BY t.school_year DESC, CASE t.semester WHEN 'Summer' THEN 3 WHEN '2nd' THEN 2 ELSE 1 END DESC"#,
        [],
    )?;
    for t in list.iter_mut() {
        let id = t["id"].as_i64().unwrap_or(0);
        t["current"] = json!(Some(id) == cur);
        t["name"] = json!(term_name(c, id));
    }
    Ok(json!(list))
}

pub fn save_term(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let sy = a.str("schoolYear", "School year")?.replace(['–', '—'], "-");
    let ok = sy.len() == 9 && sy.as_bytes()[4] == b'-' && sy[..4].parse::<i32>().ok().zip(sy[5..].parse::<i32>().ok()).map(|(x, y)| y == x + 1).unwrap_or(false);
    if !ok {
        return Err("Write the school year like 2026-2027.".into());
    }
    let sem = a.str("semester", "Semester")?;
    if !["1st", "2nd", "Summer"].contains(&sem.as_str()) {
        return Err("Choose 1st, 2nd or Summer.".into());
    }
    let open = !a.has("open") || a.bool("open");
    let id = match a.opt_i64("id") {
        Some(id) => {
            c.execute("UPDATE terms SET school_year=?1, semester=?2, start_date=?3, end_date=?4, enrollment_open=?5 WHERE id=?6",
                params![sy, sem, a.opt_date("startDate"), a.opt_date("endDate"), open, id]).map_err(err)?;
            id
        }
        None => {
            c.execute("INSERT INTO terms (school_year, semester, start_date, end_date, enrollment_open) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![sy, sem, a.opt_date("startDate"), a.opt_date("endDate"), open]).map_err(err)?;
            c.last_insert_rowid()
        }
    };
    if current_term(c).is_none() || a.bool("makeCurrent") {
        c.execute("UPDATE settings SET value = ?1 WHERE key = 'currentTermId'", [id.to_string()]).map_err(err)?;
    }
    audit(c, Some(u.id), "Saved school year", &term_name(c, id));
    Ok(json!({ "id": id, "name": term_name(c, id) }))
}

pub fn set_current_term(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Semester")?;
    row_req(c, "SELECT id FROM terms WHERE id = ?1", [id], "That semester")?;
    c.execute("UPDATE settings SET value = ?1 WHERE key = 'currentTermId'", [id.to_string()]).map_err(err)?;
    audit(c, Some(u.id), "Changed current semester", &term_name(c, id));
    Ok(json!({ "name": term_name(c, id) }))
}

pub fn delete_term(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Semester")?;
    let used: i64 = c.query_row("SELECT (SELECT COUNT(*) FROM sections WHERE term_id = ?1) + (SELECT COUNT(*) FROM enrollments WHERE term_id = ?1)", [id], |r| r.get(0)).map_err(err)?;
    if used > 0 {
        return Err("This semester already has classes or enrollments, so it can't be removed.".into());
    }
    let name = term_name(c, id);
    c.execute("DELETE FROM terms WHERE id = ?1", [id]).map_err(err)?;
    if current_term(c).is_none() {
        c.execute("UPDATE settings SET value = '' WHERE key = 'currentTermId'", []).map_err(err)?;
    }
    audit(c, Some(u.id), "Deleted semester", &name);
    Ok(Value::Null)
}

// ---------- fees and scholarships ----------

pub fn fee_items(c: &Connection) -> Res<Value> {
    Ok(json!(rows(c, "SELECT id, name, amount, active FROM fee_items ORDER BY active DESC, id", [])?))
}

pub fn save_fee_item(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let name = a.str("name", "Fee name")?;
    let amount = a.f64("amount", "Amount")?;
    if amount < 0.0 {
        return Err("The amount can't be negative.".into());
    }
    let active = !a.has("active") || a.bool("active");
    match a.opt_i64("id") {
        Some(id) => c.execute("UPDATE fee_items SET name=?1, amount=?2, active=?3 WHERE id=?4", params![name, amount, active, id]),
        None => c.execute("INSERT INTO fee_items (name, amount) VALUES (?1, ?2)", params![name, amount]),
    }
    .map_err(err)?;
    audit(c, Some(u.id), "Saved fee", &format!("{name} {amount:.2}"));
    Ok(Value::Null)
}

pub fn delete_fee_item(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Fee")?;
    c.execute("DELETE FROM fee_items WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted fee", &id.to_string());
    Ok(Value::Null)
}

pub fn scholarships(c: &Connection) -> Res<Value> {
    Ok(json!(rows(c, "SELECT id, name, pct, active FROM scholarships ORDER BY active DESC, pct DESC, name", [])?))
}

pub fn save_scholarship(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let name = a.str("name", "Scholarship name")?;
    let pct = a.f64("pct", "Discount")?;
    if !(0.0..=100.0).contains(&pct) {
        return Err("The discount must be from 0 to 100%.".into());
    }
    let active = !a.has("active") || a.bool("active");
    match a.opt_i64("id") {
        Some(id) => c.execute("UPDATE scholarships SET name=?1, pct=?2, active=?3 WHERE id=?4", params![name, pct, active, id]),
        None => c.execute("INSERT INTO scholarships (name, pct) VALUES (?1, ?2)", params![name, pct]),
    }
    .map_err(err)?;
    audit(c, Some(u.id), "Saved scholarship", &format!("{name} {pct}%"));
    Ok(Value::Null)
}

pub fn delete_scholarship(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Scholarship")?;
    c.execute("DELETE FROM scholarships WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted scholarship", &id.to_string());
    Ok(Value::Null)
}

// ---------- class offerings ----------

pub fn schedules_of(c: &Connection, section_id: i64) -> Res<Vec<Value>> {
    rows(
        c,
        r#"SELECT day, start_time AS "start", end_time AS "end", room FROM schedules WHERE section_id = ?1
           ORDER BY CASE day WHEN 'Mon' THEN 1 WHEN 'Tue' THEN 2 WHEN 'Wed' THEN 3 WHEN 'Thu' THEN 4 WHEN 'Fri' THEN 5 WHEN 'Sat' THEN 6 ELSE 7 END, start_time"#,
        [section_id],
    )
}

pub const SECTION_SQL: &str = r#"SELECT x.id, x.term_id AS "termId", x.subject_id AS "subjectId", x.code, x.instructor, x.capacity,
     s.code AS "subject", s.title, s.units, s.lab_fee AS "labFee",
     (SELECT COUNT(*) FROM enrollment_subjects es JOIN enrollments e ON e.id = es.enrollment_id
        WHERE es.section_id = x.id AND e.status IN ('draft','enrolled')) AS "taken"
   FROM sections x JOIN subjects s ON s.id = x.subject_id"#;

pub fn with_schedules(c: &Connection, mut list: Vec<Value>) -> Res<Vec<Value>> {
    for s in list.iter_mut() {
        let id = s["id"].as_i64().unwrap_or(0);
        s["times"] = json!(schedules_of(c, id)?);
    }
    Ok(list)
}

pub fn sections(c: &Connection, a: &Args) -> Res<Value> {
    let term = a.opt_i64("termId").or_else(|| current_term(c));
    let Some(term) = term else { return Ok(json!([])) };
    let list = rows(c, &format!("{SECTION_SQL} WHERE x.term_id = ?1 ORDER BY s.code, x.code"), [term])?;
    Ok(json!(with_schedules(c, list)?))
}

fn mins(t: &str) -> i64 {
    t[..2].parse::<i64>().unwrap_or(0) * 60 + t[3..].parse::<i64>().unwrap_or(0)
}

pub fn overlaps(a_day: &str, a_s: &str, a_e: &str, b_day: &str, b_s: &str, b_e: &str) -> bool {
    a_day == b_day && mins(a_s) < mins(b_e) && mins(b_s) < mins(a_e)
}

pub fn hm12(t: &str) -> String {
    let h = t[..2].parse::<i64>().unwrap_or(0);
    let ap = if h >= 12 { "PM" } else { "AM" };
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{h12}:{} {ap}", &t[3..])
}

pub fn save_section(c: &mut Connection, u: &User, a: &Args) -> Res<Value> {
    let term = a.opt_i64("termId").or_else(|| current_term(c)).ok_or("Add a school year and semester first (School setup → School years).")?;
    let subject = a.i64("subjectId", "Subject")?;
    let code = a.str("code", "Section code")?.to_uppercase();
    let instructor = a.text("instructor");
    let capacity = a.opt_i64("capacity").unwrap_or(40);
    if !(1..=500).contains(&capacity) {
        return Err("Capacity must be from 1 to 500.".into());
    }
    let times: Vec<(String, String, String, String)> = a
        .0
        .get("times")
        .and_then(|v| v.as_array())
        .map(|v| {
            v.iter()
                .map(|t| {
                    let g = |k: &str| t.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
                    (g("day"), g("start"), g("end"), g("room"))
                })
                .collect()
        })
        .unwrap_or_default();
    if times.is_empty() {
        return Err("Add at least one day and time for this class.".into());
    }
    let (js, je) = (db::setting(c, "jumuahStart"), db::setting(c, "jumuahEnd"));
    for (i, (d, s, e, _)) in times.iter().enumerate() {
        if !["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].contains(&d.as_str()) {
            return Err(format!("Choose a day for schedule row {}.", i + 1));
        }
        if !super::academics::valid_time(s) || !super::academics::valid_time(e) {
            return Err(format!("Enter a start and end time for schedule row {}.", i + 1));
        }
        if e <= s {
            return Err(format!("Row {}: the class must end after it starts.", i + 1));
        }
        if valid_time(&js) && valid_time(&je) && overlaps(d, s, e, "Fri", &js, &je) {
            return Err(format!("Friday {}–{} is the Jumu'ah prayer block. Choose another time.", hm12(&js), hm12(&je)));
        }
        for (d2, s2, e2, _) in times.iter().skip(i + 1) {
            if overlaps(d, s, e, d2, s2, e2) {
                return Err("Two of this class's schedule rows overlap.".into());
            }
        }
    }
    let me = a.opt_i64("id").unwrap_or(0);
    // Room and instructor double-booking in the same semester.
    let others = rows(
        c,
        r#"SELECT x.code, s.code AS "subject", x.instructor, t.day, t.start_time AS "start", t.end_time AS "end", t.room
           FROM schedules t JOIN sections x ON x.id = t.section_id JOIN subjects s ON s.id = x.subject_id
           WHERE x.term_id = ?1 AND x.id <> ?2"#,
        params![term, me],
    )?;
    for (d, s, e, room) in &times {
        for o in &others {
            let (od, os, oe) = (o["day"].as_str().unwrap_or(""), o["start"].as_str().unwrap_or(""), o["end"].as_str().unwrap_or(""));
            if !overlaps(d, s, e, od, os, oe) {
                continue;
            }
            let label = format!("{} {}", o["subject"].as_str().unwrap_or(""), o["code"].as_str().unwrap_or(""));
            if !room.is_empty() && o["room"].as_str().map(|r| r.eq_ignore_ascii_case(room)).unwrap_or(false) {
                return Err(format!("Room {room} is already used by {label} on {d} {}–{}.", hm12(os), hm12(oe)));
            }
            if !instructor.is_empty() && o["instructor"].as_str().map(|r| r.eq_ignore_ascii_case(&instructor)).unwrap_or(false) {
                return Err(format!("{instructor} already teaches {label} on {d} {}–{}.", hm12(os), hm12(oe)));
            }
        }
    }
    let tx = c.transaction().map_err(err)?;
    let id = if me > 0 {
        let taken: i64 = tx.query_row("SELECT COUNT(*) FROM enrollment_subjects es JOIN enrollments e ON e.id=es.enrollment_id WHERE es.section_id=?1 AND e.status IN ('draft','enrolled')", [me], |r| r.get(0)).map_err(err)?;
        if capacity < taken {
            return Err(format!("{taken} students already hold seats, so capacity can't go below {taken}."));
        }
        tx.execute("UPDATE sections SET subject_id=?1, code=?2, instructor=?3, capacity=?4 WHERE id=?5", params![subject, code, instructor, capacity, me]).map_err(err)?;
        tx.execute("DELETE FROM schedules WHERE section_id=?1", [me]).map_err(err)?;
        me
    } else {
        tx.execute("INSERT INTO sections (term_id, subject_id, code, instructor, capacity) VALUES (?1, ?2, ?3, ?4, ?5)", params![term, subject, code, instructor, capacity]).map_err(err)?;
        tx.last_insert_rowid()
    };
    for (d, s, e, room) in &times {
        tx.execute("INSERT INTO schedules (section_id, day, start_time, end_time, room) VALUES (?1, ?2, ?3, ?4, ?5)", params![id, d, s, e, room]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let subj: String = c.query_row("SELECT code FROM subjects WHERE id=?1", [subject], |r| r.get(0)).map_err(err)?;
    audit(c, Some(u.id), if me > 0 { "Updated class" } else { "Added class" }, &format!("{subj} {code}"));
    Ok(json!({ "id": id, "label": format!("{subj} {code}") }))
}

pub fn delete_section(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Class")?;
    let taken: i64 = c.query_row("SELECT COUNT(*) FROM enrollment_subjects WHERE section_id = ?1", [id], |r| r.get(0)).map_err(err)?;
    if taken > 0 {
        return Err(format!("{taken} student(s) have this class in their load. Remove it from their loads first."));
    }
    c.execute("DELETE FROM sections WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted class", &id.to_string());
    Ok(Value::Null)
}
