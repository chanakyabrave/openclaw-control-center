use tauri::command;

#[command]
fn fetch_logs() -> Vec<String> {
  vec!["INFO: started", "INFO: ok"]
}
