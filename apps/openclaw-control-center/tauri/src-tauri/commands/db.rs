use rusqlite::{Connection, Result as SqlResult};
use std::path::PathBuf;

pub fn get_db_path() -> SqlResult<PathBuf> {
    let mut path = dirs::data_dir().ok_or_else(|| rusqlite::Error::InvalidPath)?;
    path.push("openclaw");
    path.push("control-center.db");
    Ok(path)
}

pub fn initialize_db() -> SqlResult<()> {
    let db_path = get_db_path()?;
    if let Some(parent) = db_path.parent() { std::fs::create_dir_all(parent).ok(); }
    let conn = Connection::open(db_path)?;
    conn.execute("CREATE TABLE IF NOT EXISTS skills (id INTEGER PRIMARY KEY, name TEXT NOT NULL, version TEXT NOT NULL, installed BOOLEAN NOT NULL, enabled BOOLEAN NOT NULL)", [],).unwrap_or_else(|_| Ok(()));
    conn.execute("CREATE TABLE IF NOT EXISTS gateways (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, url TEXT NOT NULL, token TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'unknown')", [],).unwrap_or_else(|_| Ok(()));
    conn.execute("CREATE TABLE IF NOT EXISTS cronjobs (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE, kind TEXT NOT NULL, schedule TEXT NOT NULL, enabled BOOLEAN NOT NULL DEFAULT true, last_run TEXT, next_run TEXT)", [],).unwrap_or_else(|_| Ok(()));
    conn.execute("CREATE TABLE IF NOT EXISTS memory_index (id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE, last_access TEXT NOT NULL)", [],).unwrap_or_else(|_| Ok(()));
    Ok(())
}
