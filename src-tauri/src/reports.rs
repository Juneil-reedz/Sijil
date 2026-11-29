//! Dashboard figures, exports, and the sample data used to try Sijil out.

use crate::academics::{current_term, term_name};
use crate::api::{Paths, User};
use crate::auth::audit;
use crate::db::{err, rows, Args, Res};
use crate::enroll::{assessment, grade_search};
use crate::students::write_csv;
use rusqlite::{params, Connection};
use serde_json::{json, Value};

pub fn dashboard(c: &Connection) -> Res<Value> {
    let Some(term) = current_term(c) else {
        let n: i64 = c.query_row("SELECT COUNT(*) FROM students", [], |r| r.get(0)).map_err(err)?;
        return Ok(json!({ "term": null, "students": n }));
    };
    let count = |sql: &str| -> Res<i64> { c.query_row(sql, [term], |r| r.get(0)).map_err(err) };
    let enrolled = count("SELECT COUNT(*) FROM enrollments WHERE term_id=?1 AND status='enrolled'")?;
    let drafts = count("SELECT COUNT(*) FROM enrollments WHERE term_id=?1 AND status='draft'")?;
    let today: f64 = c.query_row("SELECT COALESCE(SUM(amount),0) FROM payments WHERE voided=0 AND date(paid_at)=date('now','localtime')", [], |r| r.get(0)).map_err(err)?;
    let receipts: i64 = c.query_row("SELECT COUNT(*) FROM payments WHERE voided=0 AND date(paid_at)=date('now','localtime')", [], |r| r.get(0)).map_err(err)?;
    let mut unpaid = 0.0;
    for e in rows(c, "SELECT id FROM enrollments WHERE term_id=?1 AND status='enrolled'", [term])? {
        unpaid += assessment(c, e["id"].as_i64().unwrap_or(0))?["balance"].as_f64().unwrap_or(0.0).max(0.0);
    }
    let by_program = rows(
        c,
        r#"SELECT COALESCE(p.name, 'No program') AS "name", COUNT(*) AS "n" FROM enrollments e LEFT JOIN programs p ON p.id=e.program_id
           WHERE e.term_id=?1 AND e.status='enrolled' GROUP BY p.id ORDER BY "n" DESC"#,
        [term],
    )?;
    let full = rows(
        c,
        r#"SELECT * FROM (SELECT s.code AS "subject", x.code, x.capacity,
             (SELECT COUNT(*) FROM enrollment_subjects es JOIN enrollments e ON e.id=es.enrollment_id WHERE es.section_id=x.id AND e.status IN ('draft','enrolled')) AS "taken"
           FROM sections x JOIN subjects s ON s.id=x.subject_id WHERE x.term_id=?1) WHERE "taken" * 1.0 / capacity >= 0.85 ORDER BY "taken" * 1.0 / capacity DESC LIMIT 5"#,
        [term],
    )?;
    let students: i64 = c.query_row("SELECT COUNT(*) FROM students WHERE status='active'", [], |r| r.get(0)).map_err(err)?;
    Ok(json!({ "term": term_name(c, term), "termId": term, "enrolled": enrolled, "drafts": drafts, "today": today, "receipts": receipts,
               "unpaid": unpaid, "byProgram": by_program, "full": full, "students": students }))
}

pub fn export_grades(c: &Connection, p: &Paths, a: &Args) -> Res<Value> {
    let r = grade_search(c, a)?;
    let data = r["rows"].as_array().cloned().unwrap_or_default();
    write_csv(
        p,
        "grades",
        &["Student no.", "Last name", "First name", "Program", "Year", "School year", "Semester", "Subject", "Title", "Units", "Grade"],
        &["no", "last", "first", "program", "year", "schoolYear", "semester", "subject", "title", "units", "grade"],
        &data,
    )
}

// ---------- sample data ----------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as f64) / ((1u64 << 31) as f64)
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[((self.next() * v.len() as f64) as usize).min(v.len() - 1)]
    }
}

const SUBJECTS: &[(&str, &str, f64, f64, &[&str])] = &[
    ("QUR 101", "Tajweed al-Qur'an I", 3.0, 0.0, &[]), ("QUR 102", "Tajweed al-Qur'an II", 3.0, 0.0, &["QUR 101"]),
    ("ISL 101", "Tawheed (Islamic Creed)", 3.0, 0.0, &[]), ("ARB 101", "Nahw (Arabic Grammar) I", 3.0, 0.0, &[]),
    ("ARB 102", "Nahw (Arabic Grammar) II", 3.0, 0.0, &["ARB 101"]), ("FIQ 101", "Fiqh al-Ibadat", 3.0, 0.0, &[]),
    ("GE 1", "Understanding the Self", 3.0, 0.0, &[]), ("GE 4", "Mathematics in the Modern World", 3.0, 0.0, &[]),
    ("GE 5", "Purposive Communication", 3.0, 0.0, &[]), ("NSTP 1", "National Service Training 1", 3.0, 0.0, &[]),
    ("NSTP 2", "National Service Training 2", 3.0, 0.0, &["NSTP 1"]), ("PE 1", "Physical Education 1", 2.0, 0.0, &[]),
    ("QUR 201", "Tafseer I", 3.0, 0.0, &["QUR 101"]), ("ISL 201", "Seerah an-Nabawiyyah", 3.0, 0.0, &["ISL 101"]),
    ("ARB 201", "Sarf (Morphology)", 3.0, 0.0, &["ARB 102"]), ("FIQ 201", "Fiqh al-Mu'amalat", 3.0, 0.0, &["FIQ 101"]),
    ("HAD 201", "Mustalah al-Hadith", 3.0, 0.0, &["ISL 101"]), ("GE 8", "Ethics", 3.0, 0.0, &[]), ("PE 3", "Physical Education 3", 2.0, 0.0, &[]),
    ("IFN 210", "Principles of Islamic Banking", 3.0, 0.0, &["FIQ 101"]), ("ITC 101", "Computer Fundamentals", 3.0, 800.0, &[]),
];
const STUDENTS: &[(&str, &str, &str, i64, &str)] = &[
    ("Abdulrahman", "Macarambon", "ABIS", 2, "Male"), ("Aisha", "Mangondato", "ABSH", 2, "Female"), ("Norhaya", "Ampaso", "BALT", 1, "Female"),
    ("Jamal", "Lucman", "ABIS", 2, "Male"), ("Fatima", "Sarip", "ABIS", 1, "Female"), ("Yusuf", "Pacasum", "BSIF", 2, "Male"),
    ("Maryam", "Mamalinta", "ABSH", 1, "Female"), ("Ibrahim", "Abdullah", "ABIS", 2, "Male"), ("Khadija", "Usman", "BALT", 2, "Female"),
    ("Omar", "Tomawis", "ABIS", 1, "Male"), ("Sittie", "Disomimba", "ABSH", 2, "Female"), ("Amina", "Guro", "BALT", 1, "Female"),
    ("Hamza", "Hassan", "BSIF", 1, "Male"), ("Zainab", "Kalim", "ABIS", 2, "Female"), ("Bilal", "Balindong", "ABSH", 1, "Male"),
    ("Rahima", "Mindalano", "BSIF", 2, "Female"), ("Faisal", "Dagalangit", "ABIS", 1, "Male"), ("Najiba", "Alonto", "BALT", 2, "Female"),
];
const Y1S1: &[&str] = &["QUR 101", "ISL 101", "ARB 101", "FIQ 101", "GE 1", "GE 4", "NSTP 1"];
const Y1S2: &[&str] = &["QUR 102", "ARB 102", "GE 5", "PE 1", "NSTP 2"];

/// Fills an empty database with an Islamic college's sample programs, subjects, classes, students and grades.
pub fn load_sample(c: &mut Connection, u: &User) -> Res<Value> {
    let n: i64 = c.query_row("SELECT COUNT(*) FROM students", [], |r| r.get(0)).map_err(err)?;
    if n > 0 {
        return Err("Sample data can only be added to an empty database. This one already has students.".into());
    }
    let tx = c.transaction().map_err(err)?;
    let ex = |sql: &str, p: &[&dyn rusqlite::ToSql]| -> Res<i64> {
        tx.execute(sql, p).map_err(err)?;
        Ok(tx.last_insert_rowid())
    };
    for (code, name) in [("ABIS", "AB Islamic Studies"), ("ABSH", "AB Shari'ah"), ("BALT", "Bachelor in Arabic Language Teaching"), ("BSIF", "BS Islamic Finance")] {
        ex("INSERT OR IGNORE INTO programs (code, name, years) VALUES (?1, ?2, 4)", &[&code, &name])?;
    }
    for (code, title, units, lab, _) in SUBJECTS {
        ex("INSERT OR IGNORE INTO subjects (code, title, units, lec_hours, lab_fee) VALUES (?1, ?2, ?3, ?3, ?4)", &[code, title, units, lab])?;
    }
    let sid = |code: &str| -> Res<i64> { tx.query_row("SELECT id FROM subjects WHERE code=?1", [code], |r| r.get(0)).map_err(err) };
    for (code, _, _, _, pre) in SUBJECTS {
        for p in *pre {
            tx.execute("INSERT OR IGNORE INTO prerequisites (subject_id, prereq_id) VALUES (?1, ?2)", [sid(code)?, sid(p)?]).map_err(err)?;
        }
    }
    for (name, amt) in [("Registration", 300.0), ("Library", 250.0), ("Athletics", 150.0), ("Medical & dental", 120.0), ("School ID", 100.0), ("Masjid & da'wah fund", 100.0)] {
        ex("INSERT INTO fee_items (name, amount) VALUES (?1, ?2)", &[&name, &amt])?;
    }
    for (name, pct) in [("Zakat-funded grant", 100.0), ("Yateem (orphan) grant", 100.0), ("Hafiz al-Qur'an", 50.0), ("Academic (Dean's list)", 25.0), ("Sibling discount", 10.0)] {
        ex("INSERT INTO scholarships (name, pct) VALUES (?1, ?2)", &[&name, &pct])?;
    }
    let term = |sy: &str, sem: &str, open: i64| -> Res<i64> {
        tx.execute("INSERT OR IGNORE INTO terms (school_year, semester, enrollment_open) VALUES (?1, ?2, ?3)", params![sy, sem, open]).map_err(err)?;
        tx.execute("UPDATE terms SET enrollment_open=?3 WHERE school_year=?1 AND semester=?2", params![sy, sem, open]).map_err(err)?;
        tx.query_row("SELECT id FROM terms WHERE school_year=?1 AND semester=?2", [sy, sem], |r| r.get(0)).map_err(err)
    };
    let t1 = term("2025-2026", "1st", 0)?;
    let t2 = term("2025-2026", "2nd", 0)?;
    let t3 = term("2026-2027", "1st", 1)?;
    tx.execute("UPDATE settings SET value=?1 WHERE key='currentTermId'", [t3.to_string()]).map_err(err)?;

    // Past classes, so students have grades to search and prerequisites to meet.
    let mut past = std::collections::HashMap::new();
    for (t, list) in [(t1, Y1S1), (t2, Y1S2)] {
        for code in list {
            let id = ex("INSERT INTO sections (term_id, subject_id, code, instructor, capacity) VALUES (?1, ?2, 'ABIS-1A', '', 60)", &[&t, &sid(code)?])?;
            past.insert((t, *code), id);
        }
    }
    // This semester's classes.
    let cur: &[(&str, &str, &str, i64, &[(&str, &str, &str, &str)])] = &[
        ("ARB 102", "ABIS-2A", "Ustadh Ibrahim Lucman", 40, &[("Mon", "08:00", "09:30", "R-201"), ("Wed", "08:00", "09:30", "R-201")]),
        ("ARB 201", "ABIS-2A", "Ustadh Ibrahim Lucman", 40, &[("Tue", "13:30", "15:00", "R-201"), ("Thu", "13:30", "15:00", "R-201")]),
        ("QUR 201", "ABIS-2A", "Shaykh Yusuf Macarambon", 35, &[("Tue", "08:00", "09:30", "Qur'an Hall"), ("Thu", "08:00", "09:30", "Qur'an Hall")]),
        ("QUR 201", "ABIS-2B", "Ustadha Maryam Sarip", 35, &[("Mon", "13:30", "15:00", "Qur'an Hall"), ("Wed", "13:30", "15:00", "Qur'an Hall")]),
        ("ISL 201", "ABIS-2A", "Dr. Anwar Pacasum", 40, &[("Mon", "10:00", "11:30", "R-105"), ("Wed", "10:00", "11:30", "R-105")]),
        ("FIQ 201", "ABIS-2A", "Ustadh Omar Tomawis", 40, &[("Tue", "10:00", "11:30", "R-204"), ("Thu", "10:00", "11:30", "R-204")]),
        ("HAD 201", "ABIS-2A", "Dr. Anwar Pacasum", 40, &[("Fri", "08:00", "11:00", "R-105")]),
        ("GE 8", "GE-2C", "Mr. Faisal Usman", 45, &[("Sat", "08:00", "11:00", "R-302")]),
        ("PE 3", "PE-2A", "Coach Bilal Hassan", 50, &[("Sat", "13:00", "15:00", "Gym")]),
        ("IFN 210", "BSIF-2A", "Dr. Rahima Mamalinta", 40, &[("Mon", "15:30", "17:00", "R-210"), ("Wed", "15:30", "17:00", "R-210")]),
        ("ITC 101", "IT-1A", "Mr. Jamal Abdullah", 30, &[("Fri", "14:00", "17:00", "ComLab 1")]),
        ("ARB 101", "ABIS-1A", "Ustadha Najiba Ampaso", 40, &[("Mon", "08:00", "09:30", "R-202"), ("Wed", "08:00", "09:30", "R-202")]),
        ("QUR 101", "ABIS-1A", "Shaykh Yusuf Macarambon", 35, &[("Tue", "13:30", "15:00", "Qur'an Hall"), ("Thu", "13:30", "15:00", "Qur'an Hall")]),
        ("ISL 101", "ABIS-1A", "Dr. Anwar Pacasum", 40, &[("Tue", "10:00", "11:30", "R-105"), ("Thu", "10:00", "11:30", "R-105")]),
        ("GE 1", "GE-1A", "Ms. Haifa Disomimba", 45, &[("Fri", "14:00", "17:00", "R-301")]),
    ];
    let mut now_ids = std::collections::HashMap::new();
    for (code, sec, ins, cap, times) in cur {
        let id = ex("INSERT INTO sections (term_id, subject_id, code, instructor, capacity) VALUES (?1, ?2, ?3, ?4, ?5)", &[&t3, &sid(code)?, sec, ins, cap])?;
        for (d, s, e, r) in *times {
            ex("INSERT INTO schedules (section_id, day, start_time, end_time, room) VALUES (?1, ?2, ?3, ?4, ?5)", &[&id, d, s, e, r])?;
        }
        now_ids.insert((*code, *sec), id);
    }
    let rate: f64 = 450.0;
    let fees: f64 = 1020.0;
    let mut rng = Rng(20261129);
    let pool = ["1.00", "1.25", "1.25", "1.50", "1.50", "1.75", "1.75", "1.75", "2.00", "2.00", "2.25", "2.50", "2.75", "3.00", "5.00", "INC"];
    for (i, (first, last, prog, year, sex)) in STUDENTS.iter().enumerate() {
        let pid: i64 = tx.query_row("SELECT id FROM programs WHERE code=?1", [prog], |r| r.get(0)).map_err(err)?;
        let no = format!("2026-{:05}", 1040 + i * 13);
        let contact = format!("0917 555 {:04}", 1200 + i * 37);
        let s = ex(
            "INSERT INTO students (student_no, last_name, first_name, sex, program_id, year_level, contact, guardian_name) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            &[&no, last, first, sex, &pid, year, &contact, &format!("Hadji {} {}", first.chars().next().unwrap_or('A'), last)],
        )?;
        if *year >= 2 {
            for (t, list) in [(t1, Y1S1), (t2, Y1S2)] {
                let e = ex("INSERT INTO enrollments (student_id, term_id, program_id, year_level, status, max_units, tuition_rate, enrolled_at, created_by) VALUES (?1, ?2, ?3, 1, 'enrolled', 26, ?4, datetime('now','-200 days'), ?5)", &[&s, &t, &pid, &rate, &u.id])?;
                for code in list {
                    let mut g = *rng.pick(&pool);
                    if i == 0 {
                        g = if *code == "ARB 102" { "5.00" } else if matches!(g, "5.00" | "INC") { "1.75" } else { g };
                    }
                    ex("INSERT INTO enrollment_subjects (enrollment_id, section_id, grade) VALUES (?1, ?2, ?3)", &[&e, &past[&(t, *code)], &g])?;
                }
                ex("INSERT INTO payments (enrollment_id, or_no, amount, method, paid_at, received_by) VALUES (?1, ?2, ?3, 'Cash', datetime('now','-190 days'), ?4)",
                    &[&e, &format!("OR-{}", 100000 + i * 10 + t as usize), &(fees + rate * list.iter().map(|c| SUBJECTS.iter().find(|x| x.0 == *c).map(|x| x.2).unwrap_or(3.0)).sum::<f64>()), &u.id])?;
            }
        }
        // About half of the class is already enrolled this semester.
        if i % 2 == 1 {
            let load: Vec<(&str, &str)> = if *year >= 2 { vec![("ISL 201", "ABIS-2A"), ("FIQ 201", "ABIS-2A"), ("QUR 201", "ABIS-2B"), ("GE 8", "GE-2C")] } else { vec![("ARB 101", "ABIS-1A"), ("QUR 101", "ABIS-1A"), ("ISL 101", "ABIS-1A"), ("GE 1", "GE-1A")] };
            let e = ex("INSERT INTO enrollments (student_id, term_id, program_id, year_level, status, max_units, tuition_rate, enrolled_at, created_by) VALUES (?1, ?2, ?3, ?4, 'enrolled', 26, ?5, datetime('now','localtime'), ?6)", &[&s, &t3, &pid, year, &rate, &u.id])?;
            tx.execute("INSERT INTO enrollment_fees (enrollment_id, name, amount) SELECT ?1, name, amount FROM fee_items WHERE active=1", [e]).map_err(err)?;
            for k in &load {
                ex("INSERT INTO enrollment_subjects (enrollment_id, section_id) VALUES (?1, ?2)", &[&e, &now_ids[k]])?;
            }
            if i % 4 == 1 {
                ex("INSERT INTO payments (enrollment_id, or_no, amount, method, received_by) VALUES (?1, ?2, 3000, 'Cash', ?3)", &[&e, &format!("OR-{}", 104100 + i), &u.id])?;
            }
        }
    }
    tx.commit().map_err(err)?;
    audit(c, Some(u.id), "Added sample data", "");
    Ok(json!({ "students": STUDENTS.len(), "term": term_name(c, t3) }))
}

#[cfg(test)]
mod tests {
    use crate::api::User;
    use crate::db::{open_memory, Args};
    use serde_json::json;

    fn admin() -> User {
        User { id: 1, username: "admin".into(), full_name: "Administrator".into(), role: "admin".into() }
    }

    #[test]
    fn default_admin_can_sign_in() {
        let c = open_memory().unwrap();
        assert!(crate::auth::login(&c, &Args(&json!({ "username": "admin", "password": "admin123" }))).is_ok());
        assert!(crate::auth::login(&c, &Args(&json!({ "username": "admin", "password": "nope" }))).is_err());
    }

    #[test]
    fn enrollment_rules_hold() {
        let mut c = open_memory().unwrap();
        let u = admin();
        super::load_sample(&mut c, &u).unwrap();
        let offers = crate::enroll::offerings(&c, &Args(&json!({ "studentId": 1 }))).unwrap();
        let find = |subj: &str, code: &str| offers.as_array().unwrap().iter().find(|o| o["subject"] == subj && o["code"] == code).unwrap().clone();
        // ARB 102 was failed, so ARB 201 needs an override.
        assert_eq!(find("ARB 201", "ABIS-2A")["status"], "pre");
        let fiq = find("FIQ 201", "ABIS-2A")["id"].as_i64().unwrap();
        let had = find("HAD 201", "ABIS-2A")["id"].as_i64().unwrap();
        crate::enroll::add_subject(&c, &u, &Args(&json!({ "studentId": 1, "sectionId": fiq }))).unwrap();
        // QUR 201 ABIS-2A is Tue/Thu 8:00–9:30 and FIQ 201 is Tue/Thu 10:00, so both fit; HAD 201 is Friday.
        crate::enroll::add_subject(&c, &u, &Args(&json!({ "studentId": 1, "sectionId": had }))).unwrap();
        // The same subject can't be added twice.
        assert!(crate::enroll::add_subject(&c, &u, &Args(&json!({ "studentId": 1, "sectionId": fiq }))).is_err());
        let e = crate::enroll::confirm(&c, &u, &Args(&json!({ "studentId": 1 }))).unwrap();
        let a = &e["assessment"];
        assert_eq!(a["units"].as_f64().unwrap(), 6.0);
        assert_eq!(a["total"].as_f64().unwrap(), 6.0 * 450.0 + 1020.0);
        let eid = e["enrollment"]["id"].as_i64().unwrap();
        crate::enroll::add_payment(&c, &u, &Args(&json!({ "enrollmentId": eid, "amount": 1000, "or": "A1" }))).unwrap();
        assert!(crate::enroll::add_payment(&c, &u, &Args(&json!({ "enrollmentId": eid, "amount": 10, "or": "a1" }))).is_err());
        assert!(crate::enroll::add_payment(&c, &u, &Args(&json!({ "enrollmentId": eid, "amount": 999999, "or": "A2" }))).is_err());
    }

    #[test]
    fn jumuah_block_is_kept_free() {
        let mut c = open_memory().unwrap();
        let u = admin();
        super::load_sample(&mut c, &u).unwrap();
        let r = crate::academics::save_section(&mut c, &u, &Args(&json!({ "subjectId": 1, "code": "T-1", "times": [{ "day": "Fri", "start": "12:00", "end": "13:00", "room": "" }] })));
        assert!(r.unwrap_err().contains("Jumu'ah"));
    }
}
