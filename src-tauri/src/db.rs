//! Opening the database, the schema, and small helpers for turning rows into JSON
//! and reading arguments sent by the screens.

use rusqlite::types::ValueRef;
use rusqlite::{Connection, Params};
use serde_json::{Map, Value};
use std::path::Path;

pub type Res<T> = Result<T, String>;

pub fn err<E: std::fmt::Display>(e: E) -> String {
    let s = e.to_string();
    // Turn SQLite's wording into something a registrar can act on.
    if s.contains("UNIQUE constraint failed") {
        let field = s.rsplit('.').next().unwrap_or("value").replace('_', " ");
        return format!("That {field} is already used. Choose another.");
    }
    if s.contains("FOREIGN KEY constraint failed") {
        return "This record is still used elsewhere, so it can't be removed. Mark it inactive instead.".into();
    }
    s
}

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE IF NOT EXISTS users (
  id INTEGER PRIMARY KEY,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  full_name TEXT NOT NULL,
  role TEXT NOT NULL CHECK (role IN ('admin','registrar','cashier')),
  password_hash TEXT NOT NULL,
  active INTEGER NOT NULL DEFAULT 1,
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  last_login TEXT
);

CREATE TABLE IF NOT EXISTS audit_log (
  id INTEGER PRIMARY KEY,
  at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  user_id INTEGER REFERENCES users(id),
  action TEXT NOT NULL,
  detail TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS programs (
  id INTEGER PRIMARY KEY,
  code TEXT NOT NULL UNIQUE COLLATE NOCASE,
  name TEXT NOT NULL,
  department TEXT NOT NULL DEFAULT '',
  years INTEGER NOT NULL DEFAULT 4,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS subjects (
  id INTEGER PRIMARY KEY,
  code TEXT NOT NULL UNIQUE COLLATE NOCASE,
  title TEXT NOT NULL,
  units REAL NOT NULL DEFAULT 3,
  lec_hours REAL NOT NULL DEFAULT 3,
  lab_hours REAL NOT NULL DEFAULT 0,
  lab_fee REAL NOT NULL DEFAULT 0,
  description TEXT NOT NULL DEFAULT '',
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS prerequisites (
  subject_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  prereq_id INTEGER NOT NULL REFERENCES subjects(id) ON DELETE CASCADE,
  PRIMARY KEY (subject_id, prereq_id),
  CHECK (subject_id <> prereq_id)
);

CREATE TABLE IF NOT EXISTS curriculum (
  program_id INTEGER NOT NULL REFERENCES programs(id) ON DELETE CASCADE,
  subject_id INTEGER NOT NULL REFERENCES subjects(id),
  year_level INTEGER NOT NULL,
  semester TEXT NOT NULL CHECK (semester IN ('1st','2nd','Summer')),
  PRIMARY KEY (program_id, subject_id)
);

CREATE TABLE IF NOT EXISTS terms (
  id INTEGER PRIMARY KEY,
  school_year TEXT NOT NULL,
  semester TEXT NOT NULL CHECK (semester IN ('1st','2nd','Summer')),
  start_date TEXT,
  end_date TEXT,
  enrollment_open INTEGER NOT NULL DEFAULT 0,
  is_current INTEGER NOT NULL DEFAULT 0,
  UNIQUE (school_year, semester)
);

CREATE TABLE IF NOT EXISTS sections (
  id INTEGER PRIMARY KEY,
  term_id INTEGER NOT NULL REFERENCES terms(id),
  subject_id INTEGER NOT NULL REFERENCES subjects(id),
  code TEXT NOT NULL,
  instructor TEXT NOT NULL DEFAULT '',
  capacity INTEGER NOT NULL DEFAULT 40,
  UNIQUE (term_id, subject_id, code)
);

CREATE TABLE IF NOT EXISTS schedules (
  id INTEGER PRIMARY KEY,
  section_id INTEGER NOT NULL REFERENCES sections(id) ON DELETE CASCADE,
  day TEXT NOT NULL CHECK (day IN ('Mon','Tue','Wed','Thu','Fri','Sat','Sun')),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL,
  room TEXT NOT NULL DEFAULT '',
  CHECK (end_time > start_time)
);

CREATE TABLE IF NOT EXISTS students (
  id INTEGER PRIMARY KEY,
  student_no TEXT NOT NULL UNIQUE COLLATE NOCASE,
  last_name TEXT NOT NULL,
  first_name TEXT NOT NULL,
  middle_name TEXT NOT NULL DEFAULT '',
  suffix TEXT NOT NULL DEFAULT '',
  sex TEXT NOT NULL DEFAULT '',
  birthdate TEXT,
  address TEXT NOT NULL DEFAULT '',
  contact TEXT NOT NULL DEFAULT '',
  email TEXT NOT NULL DEFAULT '',
  guardian_name TEXT NOT NULL DEFAULT '',
  guardian_contact TEXT NOT NULL DEFAULT '',
  program_id INTEGER REFERENCES programs(id),
  year_level INTEGER NOT NULL DEFAULT 1,
  status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','inactive','graduated','dropped')),
  notes TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  updated_at TEXT NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS enrollments (
  id INTEGER PRIMARY KEY,
  student_id INTEGER NOT NULL REFERENCES students(id),
  term_id INTEGER NOT NULL REFERENCES terms(id),
  program_id INTEGER REFERENCES programs(id),
  year_level INTEGER NOT NULL,
  status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft','enrolled','cancelled')),
  max_units REAL NOT NULL,
  tuition_rate REAL NOT NULL,
  discount_pct REAL NOT NULL DEFAULT 0,
  discount_note TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  enrolled_at TEXT,
  created_by INTEGER REFERENCES users(id),
  UNIQUE (student_id, term_id)
);

CREATE TABLE IF NOT EXISTS enrollment_subjects (
  id INTEGER PRIMARY KEY,
  enrollment_id INTEGER NOT NULL REFERENCES enrollments(id) ON DELETE CASCADE,
  section_id INTEGER NOT NULL REFERENCES sections(id),
  grade TEXT,
  remarks TEXT NOT NULL DEFAULT '',
  UNIQUE (enrollment_id, section_id)
);

CREATE TABLE IF NOT EXISTS fee_items (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  amount REAL NOT NULL,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS scholarships (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  pct REAL NOT NULL CHECK (pct >= 0 AND pct <= 100),
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS enrollment_fees (
  id INTEGER PRIMARY KEY,
  enrollment_id INTEGER NOT NULL REFERENCES enrollments(id) ON DELETE CASCADE,
  name TEXT NOT NULL,
  amount REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS payments (
  id INTEGER PRIMARY KEY,
  enrollment_id INTEGER NOT NULL REFERENCES enrollments(id),
  or_no TEXT NOT NULL UNIQUE COLLATE NOCASE,
  amount REAL NOT NULL CHECK (amount > 0),
  method TEXT NOT NULL DEFAULT 'Cash',
  reference TEXT NOT NULL DEFAULT '',
  paid_at TEXT NOT NULL DEFAULT (datetime('now','localtime')),
  received_by INTEGER REFERENCES users(id),
  note TEXT NOT NULL DEFAULT '',
  voided INTEGER NOT NULL DEFAULT 0,
  void_reason TEXT NOT NULL DEFAULT ''
);

CREATE INDEX IF NOT EXISTS idx_students_name ON students(last_name, first_name);
CREATE INDEX IF NOT EXISTS idx_sections_term ON sections(term_id);
CREATE INDEX IF NOT EXISTS idx_enrollments_term ON enrollments(term_id);
CREATE INDEX IF NOT EXISTS idx_es_section ON enrollment_subjects(section_id);
CREATE INDEX IF NOT EXISTS idx_payments_enrollment ON payments(enrollment_id);
CREATE INDEX IF NOT EXISTS idx_audit_at ON audit_log(at);
"#;

const DEFAULT_SETTINGS: &[(&str, &str)] = &[
    ("schoolName", "Kulliyatud Dirasat Al Islamiyya"),
    ("schoolNameEn", "College of Islamic Studies"),
    ("schoolNameAr", "كلية الدراسات الإسلامية"),
    ("schoolAddress", ""),
    ("registrarName", ""),
    ("tuitionPerUnit", "450"),
    ("maxUnits", "26"),
    ("jumuahStart", "11:30"),
    ("jumuahEnd", "13:30"),
    ("currentTermId", ""),
];

/// The first account. The administrator changes both in School setup → Admin account.
pub const DEFAULT_ADMIN: (&str, &str) = ("admin", "admin123");

pub fn open(path: &Path) -> Res<Connection> {
    let conn = Connection::open(path).map_err(err)?;
    prepare(&conn)?;
    Ok(conn)
}

pub fn open_memory() -> Res<Connection> {
    let conn = Connection::open_in_memory().map_err(err)?;
    prepare(&conn)?;
    Ok(conn)
}

pub fn prepare(conn: &Connection) -> Res<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA busy_timeout = 4000;")
        .map_err(err)?;
    conn.execute_batch(SCHEMA).map_err(err)?;
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(err)?;
    if version < 1 {
        for (k, v) in DEFAULT_SETTINGS {
            conn.execute("INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)", (k, v)).map_err(err)?;
        }
        conn.execute_batch("PRAGMA user_version = 1").map_err(err)?;
    }
    let users: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0)).map_err(err)?;
    if users == 0 {
        conn.execute(
            "INSERT INTO users (username, full_name, role, password_hash) VALUES (?1, 'Administrator', 'admin', ?2)",
            (DEFAULT_ADMIN.0, crate::auth::hash(DEFAULT_ADMIN.1)?),
        )
        .map_err(err)?;
    }
    Ok(())
}

fn to_json(v: ValueRef<'_>) -> Value {
    match v {
        ValueRef::Null => Value::Null,
        ValueRef::Integer(i) => Value::from(i),
        ValueRef::Real(f) => serde_json::Number::from_f64(f).map(Value::Number).unwrap_or(Value::Null),
        ValueRef::Text(t) => Value::String(String::from_utf8_lossy(t).into_owned()),
        ValueRef::Blob(_) => Value::Null,
    }
}

/// Runs a query and returns each row as a JSON object keyed by column name
/// (write `AS "camelName"` in the SQL to choose the key).
pub fn rows<P: Params>(conn: &Connection, sql: &str, params: P) -> Res<Vec<Value>> {
    let mut stmt = conn.prepare_cached(sql).map_err(err)?;
    let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    let mut out = Vec::new();
    let mut q = stmt.query(params).map_err(err)?;
    while let Some(r) = q.next().map_err(err)? {
        let mut m = Map::new();
        for (i, n) in names.iter().enumerate() {
            m.insert(n.clone(), to_json(r.get_ref(i).map_err(err)?));
        }
        out.push(Value::Object(m));
    }
    Ok(out)
}

pub fn row<P: Params>(conn: &Connection, sql: &str, params: P) -> Res<Option<Value>> {
    Ok(rows(conn, sql, params)?.into_iter().next())
}

pub fn row_req<P: Params>(conn: &Connection, sql: &str, params: P, what: &str) -> Res<Value> {
    row(conn, sql, params)?.ok_or_else(|| format!("{what} was not found. It may have been removed."))
}

pub fn setting(conn: &Connection, key: &str) -> String {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).unwrap_or_default()
}

pub fn setting_f64(conn: &Connection, key: &str, fallback: f64) -> f64 {
    setting(conn, key).trim().parse().unwrap_or(fallback)
}

/// Reads the arguments the screens send, with friendly messages when something is missing.
pub struct Args<'a>(pub &'a Value);

impl<'a> Args<'a> {
    fn get(&self, k: &str) -> Option<&'a Value> {
        self.0.get(k).filter(|v| !v.is_null())
    }
    pub fn has(&self, k: &str) -> bool {
        self.get(k).is_some()
    }
    pub fn str(&self, k: &str, label: &str) -> Res<String> {
        match self.opt_str(k) {
            Some(s) if !s.is_empty() => Ok(s),
            _ => Err(format!("{label} is required.")),
        }
    }
    /// A trimmed string, or empty when missing.
    pub fn text(&self, k: &str) -> String {
        self.opt_str(k).unwrap_or_default()
    }
    pub fn opt_str(&self, k: &str) -> Option<String> {
        self.get(k).map(|v| match v {
            Value::String(s) => s.trim().to_string(),
            other => other.to_string(),
        })
    }
    pub fn opt_date(&self, k: &str) -> Option<String> {
        self.opt_str(k).filter(|s| !s.is_empty())
    }
    pub fn i64(&self, k: &str, label: &str) -> Res<i64> {
        self.opt_i64(k).ok_or_else(|| format!("{label} is required."))
    }
    pub fn opt_i64(&self, k: &str) -> Option<i64> {
        self.get(k).and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
    }
    pub fn f64(&self, k: &str, label: &str) -> Res<f64> {
        self.opt_f64(k).ok_or_else(|| format!("{label} must be a number."))
    }
    pub fn opt_f64(&self, k: &str) -> Option<f64> {
        self.get(k).and_then(|v| v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())))
    }
    pub fn bool(&self, k: &str) -> bool {
        self.get(k).map(|v| v.as_bool().unwrap_or_else(|| v.as_i64() == Some(1))).unwrap_or(false)
    }
}
