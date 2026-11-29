//! The administrator account, signing in, and the audit log.

use crate::api::{Paths, User};
use crate::db::{self, err, rows, Args, Res};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

pub fn hash(pw: &str) -> Res<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(pw.as_bytes(), &salt).map(|h| h.to_string()).map_err(err)
}

fn verify(pw: &str, h: &str) -> bool {
    PasswordHash::new(h).map(|ph| Argon2::default().verify_password(pw.as_bytes(), &ph).is_ok()).unwrap_or(false)
}

pub fn audit(conn: &Connection, user_id: Option<i64>, action: &str, detail: &str) {
    let _ = conn.execute(
        "INSERT INTO audit_log (user_id, action, detail) VALUES (?1, ?2, ?3)",
        params![user_id, action, detail],
    );
}

pub fn boot(conn: &Connection, user: Option<&User>, paths: &Paths) -> Res<Value> {
    Ok(json!({
        "user": user,
        "schoolName": db::setting(conn, "schoolName"),
        "schoolNameEn": db::setting(conn, "schoolNameEn"),
        "schoolNameAr": db::setting(conn, "schoolNameAr"),
        "dataFolder": paths.data.to_string_lossy(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub fn login(conn: &Connection, a: &Args) -> Res<User> {
    let username = a.str("username", "Your username")?;
    let pw = a.text("password");
    if pw.is_empty() {
        return Err("Enter your password.".into());
    }
    let found: Option<(i64, String, String, String, String, i64)> = conn
        .query_row(
            "SELECT id, username, full_name, role, password_hash, active FROM users WHERE username = ?1",
            [&username],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((id, username, full_name, role, h, active)) = found else {
        return Err("The username or password is wrong.".into());
    };
    if !verify(&pw, &h) {
        audit(conn, Some(id), "Failed sign-in", "");
        return Err("The username or password is wrong.".into());
    }
    if active == 0 {
        return Err("This account has been turned off.".into());
    }
    conn.execute("UPDATE users SET last_login = datetime('now','localtime') WHERE id = ?1", [id]).map_err(err)?;
    audit(conn, Some(id), "Signed in", "");
    Ok(User { id, username, full_name, role })
}

/// Changes the administrator's username and/or password. The current password is always required.
pub fn change_account(conn: &Connection, u: &User, a: &Args) -> Res<User> {
    let h: String = conn.query_row("SELECT password_hash FROM users WHERE id = ?1", [u.id], |r| r.get(0)).map_err(err)?;
    if !verify(&a.text("current"), &h) {
        return Err("Your current password is wrong.".into());
    }
    let username = a.str("username", "Username")?;
    if username.contains(char::is_whitespace) {
        return Err("A username can't contain spaces.".into());
    }
    let pw = a.text("password");
    if !pw.is_empty() {
        if pw.chars().count() < 6 {
            return Err("Use a new password of at least 6 characters.".into());
        }
        if pw != a.text("confirm") {
            return Err("The new passwords don't match.".into());
        }
        conn.execute("UPDATE users SET password_hash = ?1 WHERE id = ?2", params![hash(&pw)?, u.id]).map_err(err)?;
    }
    let full_name = a.opt_str("fullName").filter(|s| !s.is_empty()).unwrap_or_else(|| u.full_name.clone());
    conn.execute("UPDATE users SET username = ?1, full_name = ?2 WHERE id = ?3", params![username, full_name, u.id]).map_err(err)?;
    let what = match (username != u.username, !pw.is_empty()) {
        (true, true) => "Changed username and password",
        (true, false) => "Changed username",
        (false, true) => "Changed password",
        _ => "Updated account",
    };
    audit(conn, Some(u.id), what, &username);
    Ok(User { id: u.id, username, full_name, role: u.role.clone() })
}

pub fn audit_log(conn: &Connection, a: &Args) -> Res<Value> {
    let q = format!("%{}%", a.text("search"));
    let limit = a.opt_i64("limit").unwrap_or(200).clamp(1, 2000);
    Ok(json!(rows(
        conn,
        r#"SELECT l.id, l.at, l.action, l.detail FROM audit_log l
           WHERE l.action LIKE ?1 OR l.detail LIKE ?1 ORDER BY l.id DESC LIMIT ?2"#,
        params![q, limit],
    )?))
}
