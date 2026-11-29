//! Student records.

use crate::academics::current_term;
use crate::api::{Paths, User};
use crate::auth::audit;
use crate::db::{err, row_req, rows, Args, Res};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

const LIST_SQL: &str = r#"SELECT s.id, s.student_no AS "no", s.last_name AS "last", s.first_name AS "first", s.middle_name AS "middle",
     s.suffix, s.sex, s.birthdate, s.address, s.contact, s.email, s.guardian_name AS "guardian", s.guardian_contact AS "guardianContact",
     s.program_id AS "programId", p.code AS "program", p.name AS "programName", s.year_level AS "year", s.status, s.notes,
     (SELECT e.status FROM enrollments e WHERE e.student_id = s.id AND e.term_id = ?1) AS "enrollment"
   FROM students s LEFT JOIN programs p ON p.id = s.program_id"#;

pub fn list(c: &Connection, a: &Args) -> Res<Value> {
    let term = current_term(c).unwrap_or(0);
    let q = a.text("q").to_lowercase();
    let prog = a.opt_i64("programId");
    let status = a.text("status");
    let all = rows(c, &format!("{LIST_SQL} ORDER BY s.last_name, s.first_name"), [term])?;
    let toks: Vec<String> = q.split_whitespace().map(str::to_string).collect();
    let out: Vec<Value> = all
        .into_iter()
        .filter(|s| prog.map(|p| s["programId"].as_i64() == Some(p)).unwrap_or(true))
        .filter(|s| status.is_empty() || s["status"].as_str() == Some(status.as_str()))
        .filter(|s| {
            let hay = format!("{} {} {} {}", s["first"].as_str().unwrap_or(""), s["last"].as_str().unwrap_or(""), s["no"].as_str().unwrap_or(""), s["no"].as_str().unwrap_or("").replace('-', "")).to_lowercase();
            toks.iter().all(|t| hay.contains(t.as_str()))
        })
        .collect();
    Ok(json!(out))
}

/// Quick search by name or school ID for the enrollment finder.
pub fn find(c: &Connection, a: &Args) -> Res<Value> {
    let q = a.text("q");
    let mut list = list(c, &Args(&json!({ "q": q })))?.as_array().cloned().unwrap_or_default();
    let qq = q.trim().to_string();
    list.sort_by_key(|s| !s["no"].as_str().unwrap_or("").starts_with(&qq));
    list.truncate(8);
    Ok(json!(list))
}

pub fn get(c: &Connection, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Student")?;
    let term = current_term(c).unwrap_or(0);
    let mut s = row_req(c, &format!("{LIST_SQL} WHERE s.id = ?2"), params![term, id], "That student")?;
    let g: Option<f64> = c
        .query_row(
            r#"SELECT SUM(CAST(es.grade AS REAL) * sub.units) / NULLIF(SUM(sub.units), 0)
               FROM enrollment_subjects es JOIN enrollments e ON e.id = es.enrollment_id JOIN sections x ON x.id = es.section_id
               JOIN subjects sub ON sub.id = x.subject_id
               WHERE e.student_id = ?1 AND e.status = 'enrolled' AND es.grade GLOB '[0-9]*'"#,
            [id],
            |r| r.get(0),
        )
        .map_err(err)?;
    s["gwa"] = json!(g);
    s["history"] = json!(rows(
        c,
        r#"SELECT t.school_year AS "schoolYear", t.semester, e.status, e.year_level AS "year",
             (SELECT COUNT(*) FROM enrollment_subjects es WHERE es.enrollment_id = e.id) AS "subjects"
           FROM enrollments e JOIN terms t ON t.id = e.term_id WHERE e.student_id = ?1 ORDER BY t.school_year DESC, t.semester DESC"#,
        [id],
    )?);
    Ok(s)
}

pub fn next_no(c: &Connection) -> Res<String> {
    let year = chrono::Local::now().format("%Y").to_string();
    let last: Option<String> = c
        .query_row("SELECT student_no FROM students WHERE student_no LIKE ?1 ORDER BY student_no DESC LIMIT 1", [format!("{year}-%")], |r| r.get(0))
        .ok();
    let n = last.and_then(|s| s[5..].parse::<i64>().ok()).unwrap_or(0) + 1;
    Ok(format!("{year}-{n:05}"))
}

pub fn save(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let no = match a.opt_str("no").filter(|s| !s.is_empty()) {
        Some(n) => n,
        None => next_no(c)?,
    };
    let last = a.str("last", "Last name")?;
    let first = a.str("first", "First name")?;
    let year = a.opt_i64("year").unwrap_or(1);
    if !(1..=8).contains(&year) {
        return Err("Year level must be from 1 to 8.".into());
    }
    let status = a.opt_str("status").filter(|s| !s.is_empty()).unwrap_or_else(|| "active".into());
    if !["active", "inactive", "graduated", "dropped"].contains(&status.as_str()) {
        return Err("Choose a valid status.".into());
    }
    let email = a.text("email");
    if !email.is_empty() && !email.contains('@') {
        return Err("Check the email address.".into());
    }
    let prog = a.opt_i64("programId");
    let vals = params![no, last, first, a.text("middle"), a.text("suffix"), a.text("sex"), a.opt_date("birthdate"), a.text("address"),
        a.text("contact"), email, a.text("guardian"), a.text("guardianContact"), prog, year, status, a.text("notes")];
    let id = match a.opt_i64("id") {
        Some(id) => {
            c.execute(
                "UPDATE students SET student_no=?1, last_name=?2, first_name=?3, middle_name=?4, suffix=?5, sex=?6, birthdate=?7, address=?8,
                 contact=?9, email=?10, guardian_name=?11, guardian_contact=?12, program_id=?13, year_level=?14, status=?15, notes=?16,
                 updated_at=datetime('now','localtime') WHERE id=?17",
                rusqlite::params_from_iter(vals.iter().copied().chain(std::iter::once(&id as &dyn rusqlite::ToSql))),
            )
            .map_err(err)?;
            id
        }
        None => {
            c.execute(
                "INSERT INTO students (student_no, last_name, first_name, middle_name, suffix, sex, birthdate, address, contact, email,
                 guardian_name, guardian_contact, program_id, year_level, status, notes) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
                vals,
            )
            .map_err(|e| {
                let m = err(e);
                if m.contains("already used") { format!("Student number {no} is already used.") } else { m }
            })?;
            c.last_insert_rowid()
        }
    };
    audit(c, Some(u.id), "Saved student", &format!("{no} {last}, {first}"));
    Ok(json!({ "id": id, "no": no }))
}

pub fn delete(c: &Connection, u: &User, a: &Args) -> Res<Value> {
    let id = a.i64("id", "Student")?;
    let n: i64 = c.query_row("SELECT COUNT(*) FROM enrollments WHERE student_id = ?1", [id], |r| r.get(0)).map_err(err)?;
    if n > 0 {
        return Err("This student has enrollment records. Set the status to Inactive instead.".into());
    }
    c.execute("DELETE FROM students WHERE id = ?1", [id]).map_err(err)?;
    audit(c, Some(u.id), "Deleted student", &id.to_string());
    Ok(Value::Null)
}

pub fn csv_cell(v: &Value) -> String {
    let s = match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

pub fn write_csv(p: &Paths, name: &str, head: &[&str], keys: &[&str], data: &[Value]) -> Res<Value> {
    let mut out = String::from("\u{feff}");
    out.push_str(&head.join(","));
    out.push('\n');
    for r in data {
        out.push_str(&keys.iter().map(|k| csv_cell(&r[*k])).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    let file = p.exports.join(format!("{name}-{}.csv", chrono::Local::now().format("%Y-%m-%d-%H%M")));
    std::fs::write(&file, &out).map_err(err)?;
    Ok(json!({ "path": file.to_string_lossy(), "csv": out, "rows": data.len() }))
}

pub fn export(c: &Connection, p: &Paths) -> Res<Value> {
    let data = list(c, &Args(&json!({})))?;
    write_csv(
        p,
        "students",
        &["Student no.", "Last name", "First name", "Middle name", "Sex", "Program", "Year", "Status", "Contact", "Email", "Guardian"],
        &["no", "last", "first", "middle", "sex", "program", "year", "status", "contact", "email", "guardian"],
        data.as_array().map(|v| v.as_slice()).unwrap_or(&[]),
    )
}
