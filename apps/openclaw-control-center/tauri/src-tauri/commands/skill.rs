use tauri::command;

#[command]
fn list_skills() -> Vec<String> {
  vec!["OpenClaw Skill Placeholder v0.1"]
}

#[command]
fn get_db_path() -> String {
  // Expose DB path for debugging/integration; in real app, use app data dir
  let path = std::env::var("OPENCLAW_DB_PATH").unwrap_or_else(|_| "/Users/Shared/openclaw/control-center.db".to_string());
  path
}
