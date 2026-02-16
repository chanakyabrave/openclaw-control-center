use rusqlite::{Connection, Result as SqlResult};
use tauri::command;
use dirs;
use std::path::PathBuf;

// Define data models
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Skill {
    pub id: Option<i64>,
    pub name: String,
    pub version: String,
    pub installed: bool,
    pub enabled: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Gateway {
    pub id: Option<i64>,
    pub name: String,
    pub url: String,
    pub token: String,
    pub status: String, // e.g., "online", "offline", "testing"
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct CronJob {
    pub id: Option<i64>,
    pub name: String,
    pub kind: String, // e.g., "at", "every", "cron"
    pub schedule: String, // JSON string for schedule details
    pub enabled: bool,
    pub last_run: Option<String>, // ISO 8601
    pub next_run: Option<String>, // ISO 8601
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct MemoryIndex {
    pub id: Option<i64>,
    pub path: String,
    pub last_access: String, // ISO 8601
}

// Helper to get DB path
fn get_db_path() -> SqlResult<PathBuf> {
    let mut path = dirs::data_dir().ok_or_else(|| rusqlite::Error::InvalidPath)?;
    path.push("openclaw");
    path.push("control-center.db");
    std::fs::create_dir_all(&path.parent().unwrap())?;
    Ok(path)
}

#[command]
fn initialize_db() -> SqlResult<()> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;

    // Skills table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS skills (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            version TEXT NOT NULL,
            installed BOOLEAN NOT NULL,
            enabled BOOLEAN NOT NULL
        )",
        [],
    )?;

    // Gateways table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS gateways (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            url TEXT NOT NULL,
            token TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'unknown'
        )",
        [],
    )?;

    // CronJobs table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS cronjobs (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL UNIQUE,
            kind TEXT NOT NULL,
            schedule TEXT NOT NULL, -- JSON string
            enabled BOOLEAN NOT NULL DEFAULT true,
            last_run TEXT, -- ISO 8601
            next_run TEXT -- ISO 8601
        )",
        [],
    )?;

    // MemoryIndex table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS memory_index (
            id INTEGER PRIMARY KEY,
            path TEXT NOT NULL UNIQUE,
            last_access TEXT NOT NULL -- ISO 8601
        )",
        [],
    )?;

    Ok(())
}

// Skills commands
#[command]
fn list_skills() -> SqlResult<Vec<Skill>> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, name, version, installed, enabled FROM skills")?;
    let skill_rows = stmt.query_map(rusqlite::params![], |row| {
        Ok(Skill {
            id: row.get(0)?,
            name: row.get(1)?,
            version: row.get(2)?,
            installed: row.get(3)?,
            enabled: row.get(4)?,
        })
    })?;
    skill_rows.collect()
}

#[command]
fn add_skill(skill: Skill) -> SqlResult<Skill> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "INSERT INTO skills (name, version, installed, enabled) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![skill.name, skill.version, skill.installed, skill.enabled],
    )?;
    let id = conn.last_insert_rowid();
    Ok(Skill { id: Some(id), ..skill })
}

#[command]
fn update_skill(skill: Skill) -> SqlResult<Skill> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "UPDATE skills SET name = ?1, version = ?2, installed = ?3, enabled = ?4 WHERE id = ?5",
        rusqlite::params![skill.name, skill.version, skill.installed, skill.enabled, skill.id.unwrap()],
    )?;
    Ok(skill)
}

#[command]
fn remove_skill(id: i64) -> SqlResult<usize> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute("DELETE FROM skills WHERE id = ?1", rusqlite::params![id])
}

// Gateway commands
#[command]
fn list_gateways() -> SqlResult<Vec<Gateway>> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, name, url, token, status FROM gateways")?;
    let gateway_rows = stmt.query_map(rusqlite::params![], |row| {
        Ok(Gateway {
            id: row.get(0)?,
            name: row.get(1)?,
            url: row.get(2)?,
            token: row.get(3)?,
            status: row.get(4)?,
        })
    })?;
    gateway_rows.collect()
}

#[command]
fn add_gateway(gateway: Gateway) -> SqlResult<Gateway> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "INSERT INTO gateways (name, url, token, status) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![gateway.name, gateway.url, gateway.token, gateway.status],
    )?;
    let id = conn.last_insert_rowid();
    Ok(Gateway { id: Some(id), ..gateway })
}

#[command]
fn update_gateway(gateway: Gateway) -> SqlResult<Gateway> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "UPDATE gateways SET name = ?1, url = ?2, token = ?3, status = ?4 WHERE id = ?5",
        rusqlite::params![gateway.name, gateway.url, gateway.token, gateway.status, gateway.id.unwrap()],
    )?;
    Ok(gateway)
}

#[command]
fn remove_gateway(id: i64) -> SqlResult<usize> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute("DELETE FROM gateways WHERE id = ?1", rusqlite::params![id])
}

#[command]
async fn test_gateway_connection(gateway_id: i64) -> SqlResult<bool> {
    // TODO: Implement actual connection test logic
    // For now, simulate success/failure based on ID
    println!("Simulating connection test for Gateway ID: {}", gateway_id);
    Ok(gateway_id % 2 == 0) // Succeed for even IDs, fail for odd
}

// CronJob commands
#[command]
fn list_cron_jobs() -> SqlResult<Vec<CronJob>> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, name, kind, schedule, enabled, last_run, next_run FROM cronjobs")?;
    let cron_rows = stmt.query_map(rusqlite::params![], |row| {
        Ok(CronJob {
            id: row.get(0)?,
            name: row.get(1)?,
            kind: row.get(2)?,
            schedule: row.get(3)?,
            enabled: row.get(4)?,
            last_run: row.get(5)?,
            next_run: row.get(6)?,
        })
    })?;
    cron_rows.collect()
}

#[command]
fn add_cron_job(job: CronJob) -> SqlResult<CronJob> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "INSERT INTO cronjobs (name, kind, schedule, enabled, last_run, next_run) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![job.name, job.kind, job.schedule, job.enabled, job.last_run, job.next_run],
    )?;
    let id = conn.last_insert_rowid();
    Ok(CronJob { id: Some(id), ..job })
}

#[command]
fn update_cron_job(job: CronJob) -> SqlResult<CronJob> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "UPDATE cronjobs SET name = ?1, kind = ?2, schedule = ?3, enabled = ?4, last_run = ?5, next_run = ?6 WHERE id = ?7",
        rusqlite::params![job.name, job.kind, job.schedule, job.enabled, job.last_run, job.next_run, job.id.unwrap()],
    )?;
    Ok(job)
}

#[command]
fn remove_cron_job(id: i64) -> SqlResult<usize> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute("DELETE FROM cronjobs WHERE id = ?1", rusqlite::params![id])
}

#[command]
async fn run_cron_job(id: i64) -> SqlResult<bool> {
    // TODO: Implement actual job execution logic
    println!("Simulating execution of Cron Job ID: {}", id);
    Ok(true) // Always simulate success for now
}

// MemoryIndex commands
#[command]
fn list_memory_indices() -> SqlResult<Vec<MemoryIndex>> {
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    let mut stmt = conn.prepare("SELECT id, path, last_access FROM memory_index")?;
    let mem_rows = stmt.query_map(rusqlite::params![], |row| {
        Ok(MemoryIndex {
            id: row.get(0)?,
            path: row.get(1)?,
            last_access: row.get(2)?,
        })
    })?;
    mem_rows.collect()
}

#[command]
fn add_memory_index_entry(path: String) -> SqlResult<MemoryIndex> {
    // Simplistic: set last_access to now
    let now = chrono::Utc::now().to_rfc3339();
    let db_path = get_db_path()?;
    let conn = Connection::open(db_path)?;
    conn.execute(
        "INSERT INTO memory_index (path, last_access) VALUES (?1, ?2)",
        rusqlite::params![path, now],
    )?;
    let id = conn.last_insert_rowid();
    Ok(MemoryIndex { id: Some(id), path, last_access: now })
}

// Reading actual memory files (MEMORIES.md etc) is complex and likely involves file system ops and parsing.
// For MVP, let's assume a command to read a specific file stub.
#[command]
fn read_memory_file(file_path: String) -> SqlResult<String> {
    // This is a placeholder. Real implementation would read from disk.
    // For now, let's return dummy data or simulate reading.
    println!("Attempting to read memory file: {}", file_path);
    let mut path = get_db_path()?;
    path.pop(); // remove db file name
    path.push(&file_path);

    if path.exists() {
        std::fs::read_to_string(path).map_err(|e| rusqlite::Error::ExecuteReturnedResults(e.into()))
    } else {
        Ok("File not found or not accessible.".to_string())
    }
}

// Log commands
#[command]
fn fetch_logs() -> SqlResult<Vec<String>> {
    // TODO: Implement actual log fetching logic (e.g., from a log file or system journal)
    println!("Fetching logs (simulated)");
    Ok(vec![
        "INFO: Application started".to_string(),
        "WARN: Low disk space detected".to_string(),
        "ERROR: Failed to connect to database".to_string(),
    ])
}

// Auth commands
#[command]
fn login(username: String, password_hash: String) -> SqlResult<bool> {
    // TODO: Implement actual authentication logic
    // For MVP, simulate a successful login
    println!("Simulating login for user: {}", username);
    Ok(username == "admin" && password_hash == "hashed_password_placeholder")
}

// New commands
#[command]
fn get_app_data_dir() -> SqlResult<String> {
    let path = get_db_path()?;
    Ok(path.parent().unwrap().to_str().unwrap().to_string())
}
