//! Enrollment (loads, rules, assessment), payments, grades and grade search.

use crate::academics::{current_term, hm12, overlaps, term_name, with_schedules, SECTION_SQL};
use crate::api::User;
use crate::auth::audit;
use crate::db::{self, err, row, row_req, rows, Args, Res};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

fn need_term(c: &Connection, a: &Args) -> Res<i64> {
    a.opt_i64("termId").or_else(|| current_term(c)).ok_or_else(|| "Set up a school year and semester first (School setup → School years).".to_string())
}

fn is_pass(g: &str) -> bool {
    g.parse::<f64>().map(|x| (1.0..=3.0).contains(&x)).unwrap_or(false)
}

/// Subject ids the student has passed in an enrolled term other than `term`.
fn passed(c: &Connection, student: i64, term: i64) -> Res<Vec<i64>> {
    let r = rows(
        c,
        r#"SELECT x.subject_id AS "s", es.grade AS "g" FROM enrollment_subjects es JOIN enrollments e ON e.id = es.enrollment_id
           JOIN sections x ON x.id = es.section_id WHERE e.student_id = ?1 AND e.status = 'enrolled' AND e.term_id <> ?2 AND es.grade IS NOT NULL"#,
        params![student, term],
    )?;
    Ok(r.iter().filter(|v| is_pass(v["g"].as_str().unwrap_or(""))).filter_map(|v| v["s"].as_i64()).collect())
}

fn enrollment_id(c: &Connection, student: i64, term: i64) -> Res<Option<i64>> {
    c.query_row("SELECT id FROM enrollments WHERE student_id = ?1 AND term_id = ?2", [student, term], |r| r.get(0)).optional().map_err(err)
}

/// Creates the draft enrollment the first time a subject is added, copying today's rates.
fn ensure_enrollment(c: &Connection, u: &User, student: i64, term: i64) -> Res<i64> {
    if let Some(id) = enrollment_id(c, student, term)? {
        let st: String = c.query_row("SELECT status FROM enrollments WHERE id=?1", [id], |r| r.get(0)).map_err(err)?;
        if st == "cancelled" {
            c.execute("UPDATE enrollments SET status='draft' WHERE id=?1", [id]).map_err(err)?;
        }
        return Ok(id);
    }
    let (status, program, year): (String, Option<i64>, i64) = c
        .query_row("SELECT status, program_id, year_level FROM students WHERE id = ?1", [student], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(|_| "That student was not found.".to_string())?;
    if status != "active" {
        return Err(format!("This student is {status}. Set the status back to Active in Students before enrolling."));
    }
    let open: bool = c.query_row("SELECT enrollment_open FROM terms WHERE id=?1", [term], |r| r.get(0)).map_err(err)?;
    if !open {
        return Err(format!("Enrollment for {} is closed. Open it in School setup → School years.", term_name(c, term)));
    }
    c.execute(
        "INSERT INTO enrollments (student_id, term_id, program_id, year_level, status, max_units, tuition_rate, created_by) VALUES (?1, ?2, ?3, ?4, 'draft', ?5, ?6, ?7)",
        params![student, term, program, year, db::setting_f64(c, "maxUnits", 26.0), db::setting_f64(c, "tuitionPerUnit", 0.0), u.id],
    )
    .map_err(err)?;
    let id = c.last_insert_rowid();
    c.execute("INSERT INTO enrollment_fees (enrollment_id, name, amount) SELECT ?1, name, amount FROM fee_items WHERE active = 1", [id]).map_err(err)?;
    Ok(id)
}

pub fn assessment(c: &Connection, eid: i64) -> Res<Value> {
    let (rate, pct, note, status): (f64, f64, String, String) = c
        .query_row("SELECT tuition_rate, discount_pct, discount_note, status FROM enrollments WHERE id=?1", [eid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(err)?;
    let (units, lab): (f64, f64) = c
        .query_row(
            "SELECT COALESCE(SUM(s.units),0), COALESCE(SUM(s.lab_fee),0) FROM enrollment_subjects es JOIN sections x ON x.id=es.section_id JOIN subjects s ON s.id=x.subject_id WHERE es.enrollment_id=?1",
            [eid],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(err)?;
    let fees = rows(c, "SELECT name, amount FROM enrollment_fees WHERE enrollment_id=?1 ORDER BY id", [eid])?;
    let misc: f64 = fees.iter().filter_map(|f| f["amount"].as_f64()).sum();
    let tuition = units * rate;
    let discount = (tuition * pct / 100.0 * 100.0).round() / 100.0;
    let total = tuition + lab + misc - discount;
    let paid: f64 = c.query_row("SELECT COALESCE(SUM(amount),0) FROM payments WHERE enrollment_id=?1 AND voided=0", [eid], |r| r.get(0)).map_err(err)?;
    Ok(json!({ "units": units, "rate": rate, "tuition": tuition, "lab": lab, "fees": fees, "misc": misc, "pct": pct, "scholarship": note,
               "discount": discount, "total": total, "paid": paid, "balance": total - paid, "status": status }))
}

/// The student's enrollment for a term: their load, assessment and payments.
pub fn get(c: &Connection, a: &Args) -> Res<Value> {
    let student = a.i64("studentId", "Student")?;
    let term = need_term(c, a)?;
    let s = crate::students::get(c, &Args(&json!({ "id": student })))?;
    let Some(eid) = enrollment_id(c, student, term)? else {
        return Ok(json!({ "student": s, "termId": term, "term": term_name(c, term), "enrollment": null, "items": [], "assessment": null, "payments": [] }));
    };
    let items = rows(
        c,
        &format!("{SECTION_SQL} JOIN enrollment_subjects es ON es.section_id = x.id WHERE es.enrollment_id = ?1 ORDER BY s.code"),
        [eid],
    )?;
    let items = with_schedules(c, items)?;
    let e = row_req(c, r#"SELECT id, status, max_units AS "maxUnits", enrolled_at AS "enrolledAt", discount_note AS "scholarship" FROM enrollments WHERE id=?1"#, [eid], "The enrollment")?;
    Ok(json!({ "student": s, "termId": term, "term": term_name(c, term), "enrollment": e, "items": items,
               "assessment": assessment(c, eid)?, "payments": payments_of(c, eid)? }))
}

fn payments_of(c: &Connection, eid: i64) -> Res<Vec<Value>> {
    rows(c, r#"SELECT id, or_no AS "or", amount, method, reference, paid_at AS "paidAt", voided, void_reason AS "voidReason" FROM payments WHERE enrollment_id=?1 ORDER BY id"#, [eid])
}

/// Every class this semester, each marked whether it can be added to this student's load and why not.
pub fn offerings(c: &Connection, a: &Args) -> Res<Value> {
    let student = a.i64("studentId", "Student")?;
    let term = need_term(c, a)?;
    let list = with_schedules(c, rows(c, &format!("{SECTION_SQL} WHERE x.term_id = ?1 ORDER BY s.code, x.code"), [term])?)?;
    let eid = enrollment_id(c, student, term)?;
    let mine: Vec<Value> = match eid {
        Some(e) => with_schedules(c, rows(c, &format!("{SECTION_SQL} JOIN enrollment_subjects es ON es.section_id=x.id WHERE es.enrollment_id=?1"), [e])?)?,
        None => vec![],
    };
    let passed = passed(c, student, term)?;
    let max = match eid {
        Some(e) => c.query_row("SELECT max_units FROM enrollments WHERE id=?1", [e], |r| r.get(0)).map_err(err)?,
        None => db::setting_f64(c, "maxUnits", 26.0),
    };
    let units: f64 = mine.iter().filter_map(|m| m["units"].as_f64()).sum();
    let prereqs = rows(c, r#"SELECT p.subject_id AS "s", p.prereq_id AS "p", x.code FROM prerequisites p JOIN subjects x ON x.id=p.prereq_id"#, [])?;
    let out: Vec<Value> = list
        .into_iter()
        .filter(|x| !mine.iter().any(|m| m["id"] == x["id"]))
        .map(|mut x| {
            let (st, why) = check(&x, &mine, &passed, &prereqs, units, max, &[]);
            x["status"] = json!(st);
            x["why"] = json!(why);
            x
        })
        .collect();
    Ok(json!(out))
}

/// ok | pre (needs a prerequisite, can be overridden) | bad (can't be added) | hide (already passed or in the load)
fn check(x: &Value, mine: &[Value], passed: &[i64], prereqs: &[Value], units: f64, max: f64, overrides: &[i64]) -> (&'static str, String) {
    let sid = x["subjectId"].as_i64().unwrap_or(0);
    if passed.contains(&sid) {
        return ("hide", "Already passed".into());
    }
    if mine.iter().any(|m| m["subjectId"].as_i64() == Some(sid)) {
        return ("hide", "Already in the load".into());
    }
    let missing: Vec<&str> = prereqs
        .iter()
        .filter(|p| p["s"].as_i64() == Some(sid) && !passed.contains(&p["p"].as_i64().unwrap_or(0)))
        .filter_map(|p| p["code"].as_str())
        .collect();
    if !missing.is_empty() && !overrides.contains(&x["id"].as_i64().unwrap_or(0)) {
        return ("pre", format!("Needs {} first", missing.join(", ")));
    }
    if x["taken"].as_i64().unwrap_or(0) >= x["capacity"].as_i64().unwrap_or(0) {
        return ("bad", "Section is full".into());
    }
    for m in mine {
        for t in x["times"].as_array().into_iter().flatten() {
            for u in m["times"].as_array().into_iter().flatten() {
                let g = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
                if overlaps(&g(t, "day"), &g(t, "start"), &g(t, "end"), &g(u, "day"), &g(u, "start"), &g(u, "end")) {
                    return ("bad", format!("Same time as {} ({} {})", m["subject"].as_str().unwrap_or(""), g(u, "day"), hm12(&g(u, "start"))));
                }
            }
        }
    }
    if units + x["units"].as_f64().unwrap_or(0.0) > max {
        return ("bad", format!("Over the {max}-unit limit"));
    }
    ("ok", String::new())
}

fn add_one(c: &Connection, u: &User, student: i64, term: i64, section: i64, reason: &str) -> Res<Value> {
    let x = with_schedules(c, rows(c, &format!("{SECTION_SQL} WHERE x.id = ?1 AND x.term_id = ?2"), [section, term])?)?
        .into_iter()
        .next()
        .ok_or("That class is not offered this semester.")?;
    let eid = ensure_enrollment(c, u, student, term)?;
    let mine = with_schedules(c, rows(c, &format!("{SECTION_SQL} JOIN enrollment_subjects es ON es.section_id=x.id WHERE es.enrollment_id=?1"), [eid])?)?;
    let units: f64 = mine.iter().filter_map(|m| m["units"].as_f64()).sum();
    let max: f64 = c.query_row("SELECT max_units FROM enrollments WHERE id=?1", [eid], |r| r.get(0)).map_err(err)?;
    let prereqs = rows(c, r#"SELECT p.subject_id AS "s", p.prereq_id AS "p", x.code FROM prerequisites p JOIN subjects x ON x.id=p.prereq_id"#, [])?;
    let over = if reason.is_empty() { vec![] } else { vec![section] };
    let (st, why) = check(&x, &mine, &passed(c, student, term)?, &prereqs, units, max, &over);
    if st != "ok" {
        return Err(why);
    }
    c.execute("INSERT INTO enrollment_subjects (enrollment_id, section_id, remarks) VALUES (?1, ?2, ?3)", params![eid, section, reason]).map_err(err)?;
    let label = format!("{} {}", x["subject"].as_str().unwrap_or(""), x["code"].as_str().unwrap_or(""));
    audit(c, Some(u.id), if reason.is_empty() { "Added subject" } else { "Added subject (prerequisite overridden)" }, &format!("student {student}: {label} {reason}"));
    Ok(json!({ "label": label, "subject": x["subject"], "title": x["title"], "units": units + x["units"].as_f64().unwrap_or(0.0) }))
}

pub fn add_subject(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    add_one(c, u, a.i64("studentId", "Student")?, term, a.i64("sectionId", "Class")?, &a.text("reason"))
}

/// Adds every class of a block section (e.g. ABIS-2A) that fits.
pub fn add_block(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let student = a.i64("studentId", "Student")?;
    let code = a.str("code", "Block section")?.to_uppercase();
    let ids: Vec<i64> = rows(c, "SELECT id FROM sections WHERE term_id=?1 AND code=?2", params![term, code])?.iter().filter_map(|r| r["id"].as_i64()).collect();
    if ids.is_empty() {
        return Err(format!("There is no block {code} this semester."));
    }
    let (mut added, mut skipped) = (vec![], vec![]);
    for id in ids {
        match add_one(c, u, student, term, id, "") {
            Ok(v) => added.push(v["label"].clone()),
            Err(e) => skipped.push(e),
        }
    }
    Ok(json!({ "added": added, "skipped": skipped }))
}

fn editable(c: &Connection, eid: i64) -> Res<()> {
    let paid: i64 = c.query_row("SELECT COUNT(*) FROM payments WHERE enrollment_id=?1 AND voided=0", [eid], |r| r.get(0)).map_err(err)?;
    let _ = paid;
    Ok(())
}

pub fn drop_subject(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let student = a.i64("studentId", "Student")?;
    let section = a.i64("sectionId", "Class")?;
    let eid = enrollment_id(c, student, term)?.ok_or("This student has no load this semester.")?;
    editable(c, eid)?;
    let graded: Option<String> = c.query_row("SELECT grade FROM enrollment_subjects WHERE enrollment_id=?1 AND section_id=?2", [eid, section], |r| r.get(0)).optional().map_err(err)?.flatten();
    if graded.map(|g| !g.is_empty()).unwrap_or(false) {
        return Err("This subject already has a grade, so it can't be removed. Encode DRP in Grades instead.".into());
    }
    let n = c.execute("DELETE FROM enrollment_subjects WHERE enrollment_id=?1 AND section_id=?2", [eid, section]).map_err(err)?;
    if n == 0 {
        return Err("That subject is not in the load.".into());
    }
    audit(c, Some(u.id), "Removed subject", &format!("student {student}: class {section}"));
    Ok(Value::Null)
}

pub fn set_scholarship(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let student = a.i64("studentId", "Student")?;
    let eid = ensure_enrollment(c, u, student, term)?;
    let (name, pct) = match a.opt_i64("scholarshipId") {
        Some(id) => c.query_row("SELECT name, pct FROM scholarships WHERE id=?1", [id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?))).map_err(|_| "That scholarship was not found.".to_string())?,
        None => (String::new(), 0.0),
    };
    c.execute("UPDATE enrollments SET discount_pct=?1, discount_note=?2 WHERE id=?3", params![pct, name, eid]).map_err(err)?;
    audit(c, Some(u.id), "Set scholarship", &format!("student {student}: {name} {pct}%"));
    assessment(c, eid)
}

pub fn confirm(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let student = a.i64("studentId", "Student")?;
    let eid = enrollment_id(c, student, term)?.ok_or("Add at least one subject first.")?;
    let n: i64 = c.query_row("SELECT COUNT(*) FROM enrollment_subjects WHERE enrollment_id=?1", [eid], |r| r.get(0)).map_err(err)?;
    if n == 0 {
        return Err("Add at least one subject first.".into());
    }
    c.execute("UPDATE enrollments SET status='enrolled', enrolled_at=COALESCE(enrolled_at, datetime('now','localtime')) WHERE id=?1", [eid]).map_err(err)?;
    audit(c, Some(u.id), "Confirmed enrollment", &format!("student {student}, {} subjects", n));
    get(c, a)
}

pub fn cancel(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let student = a.i64("studentId", "Student")?;
    let eid = enrollment_id(c, student, term)?.ok_or("There is no enrollment to cancel.")?;
    let paid: f64 = c.query_row("SELECT COALESCE(SUM(amount),0) FROM payments WHERE enrollment_id=?1 AND voided=0", [eid], |r| r.get(0)).map_err(err)?;
    if paid > 0.0 {
        return Err("This enrollment has payments. Void them in Cashier first.".into());
    }
    c.execute("DELETE FROM enrollment_subjects WHERE enrollment_id=?1 AND (grade IS NULL OR grade='')", [eid]).map_err(err)?;
    c.execute("UPDATE enrollments SET status='cancelled' WHERE id=?1", [eid]).map_err(err)?;
    audit(c, Some(u.id), "Cancelled enrollment", &format!("student {student}"));
    Ok(Value::Null)
}

// ---------- cashier ----------

pub fn accounts(c: &Connection, a: &Args) -> Res<Value> {
    let term = need_term(c, a)?;
    let q = a.text("q").to_lowercase();
    let list = rows(
        c,
        r#"SELECT e.id, e.status, s.id AS "studentId", s.student_no AS "no", s.last_name AS "last", s.first_name AS "first", p.code AS "program", e.year_level AS "year"
           FROM enrollments e JOIN students s ON s.id=e.student_id LEFT JOIN programs p ON p.id=e.program_id
           WHERE e.term_id=?1 AND e.status IN ('draft','enrolled') ORDER BY s.last_name, s.first_name"#,
        [term],
    )?;
    let mut out = vec![];
    for mut r in list {
        let hay = format!("{} {} {} {}", r["first"].as_str().unwrap_or(""), r["last"].as_str().unwrap_or(""), r["no"].as_str().unwrap_or(""), r["no"].as_str().unwrap_or("").replace('-', "")).to_lowercase();
        if !q.split_whitespace().all(|t| hay.contains(t)) {
            continue;
        }
        let id = r["id"].as_i64().unwrap_or(0);
        r["assessment"] = assessment(c, id)?;
        r["payments"] = json!(payments_of(c, id)?);
        out.push(r);
    }
    Ok(json!(out))
}

pub fn add_payment(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let eid = a.i64("enrollmentId", "Enrollment")?;
    let amount = a.f64("amount", "Amount")?;
    let or = a.str("or", "OR number")?.to_uppercase();
    let method = a.opt_str("method").filter(|s| !s.is_empty()).unwrap_or_else(|| "Cash".into());
    let bal = assessment(c, eid)?["balance"].as_f64().unwrap_or(0.0);
    if amount <= 0.0 {
        return Err("Enter an amount above zero.".into());
    }
    if amount > bal + 0.005 {
        return Err(format!("That is more than the balance of ₱{bal:.2}."));
    }
    c.execute(
        "INSERT INTO payments (enrollment_id, or_no, amount, method, reference, received_by, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![eid, or, amount, method, a.text("reference"), u.id, a.text("note")],
    )
    .map_err(|e| {
        let m = err(e);
        if m.contains("already used") { format!("OR number {or} was already used.") } else { m }
    })?;
    audit(c, Some(u.id), "Recorded payment", &format!("{or} {amount:.2} enrollment {eid}"));
    Ok(json!({ "or": or, "amount": amount, "assessment": assessment(c, eid)? }))
}

pub fn void_payment(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Payment")?;
    let reason = a.str("reason", "The reason for voiding")?;
    let or: String = c.query_row("SELECT or_no FROM payments WHERE id=?1 AND voided=0", [id], |r| r.get(0)).map_err(|_| "That payment was not found or is already void.".to_string())?;
    c.execute("UPDATE payments SET voided=1, void_reason=?1 WHERE id=?2", params![reason, id]).map_err(err)?;
    audit(c, Some(u.id), "Voided payment", &format!("{or}: {reason}"));
    Ok(json!({ "or": or }))
}

pub fn payments_today(c: &Connection) -> Res<Value> {
    Ok(json!(rows(
        c,
        r#"SELECT p.or_no AS "or", p.amount, p.method, p.paid_at AS "paidAt", s.last_name AS "last", s.first_name AS "first"
           FROM payments p JOIN enrollments e ON e.id=p.enrollment_id JOIN students s ON s.id=e.student_id
           WHERE p.voided=0 AND date(p.paid_at)=date('now','localtime') ORDER BY p.id DESC"#,
        [],
    )?))
}

// ---------- grades ----------

pub const GRADES: &[&str] = &["1.00", "1.25", "1.50", "1.75", "2.00", "2.25", "2.50", "2.75", "3.00", "5.00", "INC", "DRP"];

pub fn normalize_grade(g: &str) -> Res<Option<String>> {
    let g = g.trim().to_uppercase();
    if g.is_empty() {
        return Ok(None);
    }
    let n = match g.parse::<f64>() {
        Ok(x) => format!("{x:.2}"),
        Err(_) => g,
    };
    if GRADES.contains(&n.as_str()) { Ok(Some(n)) } else { Err(format!("“{n}” isn't a valid grade. Use 1.00–3.00, 5.00, INC or DRP.")) }
}

pub fn roster(c: &Connection, a: &Args) -> Res<Value> {
    let section = a.i64("sectionId", "Class")?;
    let x = with_schedules(c, rows(c, &format!("{SECTION_SQL} WHERE x.id=?1"), [section])?)?.into_iter().next().ok_or("That class was not found.")?;
    let list = rows(
        c,
        r#"SELECT es.id, es.grade, s.id AS "studentId", s.student_no AS "no", s.last_name AS "last", s.first_name AS "first", p.code AS "program", e.year_level AS "year", e.status
           FROM enrollment_subjects es JOIN enrollments e ON e.id=es.enrollment_id JOIN students s ON s.id=e.student_id LEFT JOIN programs p ON p.id=e.program_id
           WHERE es.section_id=?1 AND e.status IN ('draft','enrolled') ORDER BY s.last_name, s.first_name"#,
        [section],
    )?;
    Ok(json!({ "section": x, "students": list }))
}

pub fn save_grades(c: &mut Connection, u: &User, a: &Args) -> Res<Value> {
    let items = a.0.get("grades").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let tx = c.transaction().map_err(err)?;
    let mut n = 0;
    for it in &items {
        let id = it.get("id").and_then(|v| v.as_i64()).ok_or("A grade row is missing its id.")?;
        let g = normalize_grade(it.get("grade").and_then(|v| v.as_str()).unwrap_or(""))?;
        n += tx.execute("UPDATE enrollment_subjects SET grade=?1 WHERE id=?2", params![g, id]).map_err(err)?;
    }
    tx.commit().map_err(err)?;
    audit(c, Some(u.id), "Saved grades", &format!("{n} rows, class {}", a.text("sectionId")));
    Ok(json!({ "saved": n }))
}

/// Grades across any school year and semester, with filters.
pub fn grade_search(c: &Connection, a: &Args) -> Res<Value> {
    let q = a.text("q").to_lowercase();
    let sy = a.text("schoolYear");
    let sem = a.text("semester");
    let prog = a.opt_i64("programId");
    let subj = a.opt_i64("subjectId");
    let res = a.text("result");
    let all = rows(
        c,
        r#"SELECT es.grade, s.id AS "studentId", s.student_no AS "no", s.last_name AS "last", s.first_name AS "first", p.code AS "program", e.program_id AS "programId", e.year_level AS "year",
             t.school_year AS "schoolYear", t.semester, sub.id AS "subjectId", sub.code AS "subject", sub.title, sub.units
           FROM enrollment_subjects es JOIN enrollments e ON e.id=es.enrollment_id JOIN students s ON s.id=e.student_id
           LEFT JOIN programs p ON p.id=e.program_id JOIN terms t ON t.id=e.term_id JOIN sections x ON x.id=es.section_id JOIN subjects sub ON sub.id=x.subject_id
           WHERE e.status='enrolled'
           ORDER BY (es.grade IS NULL OR es.grade=''), t.school_year DESC, CASE t.semester WHEN 'Summer' THEN 3 WHEN '2nd' THEN 2 ELSE 1 END DESC, s.last_name, s.first_name, sub.code"#,
        [],
    )?;
    let list: Vec<Value> = all
        .into_iter()
        .filter(|r| {
            let hay = format!("{} {} {} {}", r["first"].as_str().unwrap_or(""), r["last"].as_str().unwrap_or(""), r["no"].as_str().unwrap_or(""), r["no"].as_str().unwrap_or("").replace('-', "")).to_lowercase();
            q.split_whitespace().all(|t| hay.contains(t))
        })
        .filter(|r| sy.is_empty() || r["schoolYear"].as_str() == Some(sy.as_str()))
        .filter(|r| sem.is_empty() || r["semester"].as_str() == Some(sem.as_str()))
        .filter(|r| prog.map(|p| r["programId"].as_i64() == Some(p)).unwrap_or(true))
        .filter(|r| subj.map(|p| r["subjectId"].as_i64() == Some(p)).unwrap_or(true))
        .filter(|r| {
            let g = r["grade"].as_str().unwrap_or("");
            match res.as_str() {
                "pass" => is_pass(g),
                "fail" => g == "5.00",
                "inc" => g == "INC",
                "drp" => g == "DRP",
                "none" => g.is_empty(),
                _ => true,
            }
        })
        .collect();
    let nums: Vec<(f64, f64)> = list.iter().filter_map(|r| r["grade"].as_str().and_then(|g| g.parse::<f64>().ok()).map(|g| (g, r["units"].as_f64().unwrap_or(0.0)))).collect();
    let u: f64 = nums.iter().map(|x| x.1).sum();
    let gwa = if u > 0.0 { Some(nums.iter().map(|x| x.0 * x.1).sum::<f64>() / u) } else { None };
    let passed = nums.iter().filter(|x| x.0 <= 3.0).count();
    let failinc = list.iter().filter(|r| matches!(r["grade"].as_str(), Some("5.00") | Some("INC"))).count();
    let years = rows(c, r#"SELECT DISTINCT school_year AS "y" FROM terms ORDER BY school_year DESC"#, [])?;
    Ok(json!({ "rows": list, "gwa": gwa, "numeric": nums.len(), "passed": passed, "failInc": failinc,
               "years": years.iter().map(|y| y["y"].clone()).collect::<Vec<_>>() }))
}

#[allow(dead_code)]
pub fn enrollment_row(c: &Connection, id: i64) -> Res<Option<Value>> {
    row(c, "SELECT * FROM enrollments WHERE id=?1", [id])
}
