//! Safety copies of the database.

use crate::api::User;
use crate::auth::audit;
use crate::db::{err, Args, Res};
use rusqlite::{backup::Backup, Connection, MAIN_DB};
use serde_json::{json, Value};
use std::path::Path;
use std::time::Duration;

fn copy_to(conn: &Connection, file: &Path) -> Res<()> {
    let mut dst = Connection::open(file).map_err(err)?;
    let b = Backup::new(conn, &mut dst).map_err(err)?;
    b.run_to_completion(256, Duration::from_millis(0), None).map_err(err)
}

/// One copy per day, made on the first start; the newest 30 are kept.
pub fn daily(conn: &Connection, dir: &Path) -> Res<()> {
    let file = dir.join(format!("sijil-{}.db", chrono::Local::now().format("%Y-%m-%d")));
    if !file.exists() {
        copy_to(conn, &file)?;
    }
    let mut all: Vec<_> = std::fs::read_dir(dir).map_err(err)?.flatten().map(|e| e.path()).filter(|p| p.extension().map(|x| x == "db").unwrap_or(false)).collect();
    all.sort();
    while all.len() > 30 {
        let _ = std::fs::remove_file(all.remove(0));
    }
    Ok(())
}

pub fn now(conn: &Connection, dir: &Path) -> Res<String> {
    let name = format!("sijil-{}.db", chrono::Local::now().format("%Y-%m-%d-%H%M%S"));
    copy_to(conn, &dir.join(&name))?;
    Ok(name)
}

pub fn list(dir: &Path) -> Res<Value> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir).map_err(err)?.flatten() {
        let p = e.path();
        if p.extension().map(|x| x == "db").unwrap_or(false) {
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            out.push(json!({ "name": p.file_name().map(|n| n.to_string_lossy().to_string()), "size": size }));
        }
    }
    out.sort_by(|a, b| b["name"].as_str().cmp(&a["name"].as_str()));
    Ok(json!(out))
}

pub fn restore(conn: &mut Connection, u: &User, dir: &Path, a: &Args) -> Res<Value> {
    let name = a.str("name", "Backup")?;
    if name.contains(['/', '\\']) || !name.ends_with(".db") {
        return Err("Choose a backup from the list.".into());
    }
    let file = dir.join(&name);
    if !file.exists() {
        return Err("That backup no longer exists.".into());
    }
    // Keep what is there now, in case the restore was a mistake.
    let before = now(conn, dir)?;
    conn.restore(MAIN_DB, &file, None::<fn(rusqlite::backup::Progress)>).map_err(err)?;
    crate::db::prepare(conn)?;
    audit(conn, Some(u.id), "Restored backup", &format!("{name} (previous data saved as {before})"));
    Ok(json!({ "restored": name, "savedAs": before }))
}
