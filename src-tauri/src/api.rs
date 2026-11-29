//! One entry point for every screen: `dispatch(cmd, args)`.
//! Everything except signing in needs the administrator to be signed in.

use crate::db::{err, Args, Res};
use crate::{academics, auth, backup, enroll, reports, students};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i64,
    pub username: String,
    pub full_name: String,
    pub role: String,
}

#[derive(Debug, Clone)]
pub struct Paths {
    pub data: PathBuf,
    pub db: PathBuf,
    pub backups: PathBuf,
    pub exports: PathBuf,
}

impl Paths {
    pub fn in_dir(dir: PathBuf) -> Self {
        Paths { db: dir.join("sijil.db"), backups: dir.join("backups"), exports: dir.join("exports"), data: dir }
    }
    pub fn ensure(&self) -> Res<()> {
        for d in [&self.data, &self.backups, &self.exports] {
            std::fs::create_dir_all(d).map_err(err)?;
        }
        Ok(())
    }
}

pub struct AppState {
    pub conn: Mutex<Connection>,
    pub user: Mutex<Option<User>>,
    pub paths: Paths,
}

impl AppState {
    pub fn open(paths: Paths) -> Res<Self> {
        paths.ensure()?;
        let conn = crate::db::open(&paths.db)?;
        // A safety copy on the first start of each day.
        let _ = backup::daily(&conn, &paths.backups);
        Ok(AppState { conn: Mutex::new(conn), user: Mutex::new(None), paths })
    }
}

pub fn dispatch(state: &AppState, cmd: &str, args: &Value) -> Res<Value> {
    let mut guard = state.conn.lock().map_err(|_| "The database is busy. Try again.".to_string())?;
    let c: &mut Connection = &mut guard;
    let a = Args(args);

    match cmd {
        "boot" => {
            let user = state.user.lock().map_err(err)?.clone();
            return auth::boot(c, user.as_ref(), &state.paths);
        }
        "login" => {
            let u = auth::login(c, &a)?;
            *state.user.lock().map_err(err)? = Some(u.clone());
            return Ok(json!(u));
        }
        "logout" => {
            if let Some(u) = state.user.lock().map_err(err)?.take() {
                auth::audit(c, Some(u.id), "Signed out", "");
            }
            return Ok(Value::Null);
        }
        _ => {}
    }

    let user = state.user.lock().map_err(err)?.clone().ok_or("You were signed out. Please sign in again.")?;
    let u = &user;
    let p = &state.paths;

    let out = match cmd {
        "change_account" => {
            let nu = auth::change_account(c, u, &a)?;
            *state.user.lock().map_err(err)? = Some(nu.clone());
            Ok(json!(nu))
        }
        "audit_log" => auth::audit_log(c, &a),

        "settings" => academics::settings(c),
        "save_settings" => academics::save_settings(c, u, &a),
        "programs" => academics::programs(c),
        "save_program" => academics::save_program(c, u, &a),
        "delete_program" => academics::delete_program(c, u, &a),
        "subjects" => academics::subjects(c),
        "save_subject" => academics::save_subject(c, u, &a),
        "delete_subject" => academics::delete_subject(c, u, &a),
        "terms" => academics::terms(c),
        "save_term" => academics::save_term(c, u, &a),
        "delete_term" => academics::delete_term(c, u, &a),
        "set_current_term" => academics::set_current_term(c, u, &a),
        "fee_items" => academics::fee_items(c),
        "save_fee_item" => academics::save_fee_item(c, u, &a),
        "delete_fee_item" => academics::delete_fee_item(c, u, &a),
        "scholarships" => academics::scholarships(c),
        "save_scholarship" => academics::save_scholarship(c, u, &a),
        "delete_scholarship" => academics::delete_scholarship(c, u, &a),
        "sections" => academics::sections(c, &a),
        "save_section" => academics::save_section(c, u, &a),
        "delete_section" => academics::delete_section(c, u, &a),

        "students" => students::list(c, &a),
        "student" => students::get(c, &a),
        "find_students" => students::find(c, &a),
        "next_student_no" => students::next_no(c).map(Value::from),
        "save_student" => students::save(c, u, &a),
        "delete_student" => students::delete(c, u, &a),
        "export_students" => students::export(c, p),

        "enrollment" => enroll::get(c, &a),
        "offerings" => enroll::offerings(c, &a),
        "add_subject" => enroll::add_subject(c, u, &a),
        "add_block" => enroll::add_block(c, u, &a),
        "drop_subject" => enroll::drop_subject(c, u, &a),
        "set_scholarship" => enroll::set_scholarship(c, u, &a),
        "confirm_enrollment" => enroll::confirm(c, u, &a),
        "cancel_enrollment" => enroll::cancel(c, u, &a),
        "accounts" => enroll::accounts(c, &a),
        "add_payment" => enroll::add_payment(c, u, &a),
        "void_payment" => enroll::void_payment(c, u, &a),
        "payments_today" => enroll::payments_today(c),
        "roster" => enroll::roster(c, &a),
        "save_grades" => enroll::save_grades(c, u, &a),
        "grade_search" => enroll::grade_search(c, &a),

        "dashboard" => reports::dashboard(c),
        "export_grades" => reports::export_grades(c, p, &a),
        // Sample data only exists in the development bridge, for testing.
        #[cfg(feature = "devbridge")]
        "load_sample" => reports::load_sample(c, u),

        "backup_now" => backup::now(c, &p.backups).map(Value::from),
        "list_backups" => backup::list(&p.backups),
        "restore_backup" => backup::restore(c, u, &p.backups, &a),
        "open_folder" => Ok(json!(match a.text("which").as_str() {
            "backups" => p.backups.to_string_lossy().to_string(),
            "exports" => p.exports.to_string_lossy().to_string(),
            _ => p.data.to_string_lossy().to_string(),
        })),
        _ => Err(format!("Unknown command: {cmd}")),
    };
    out
}
