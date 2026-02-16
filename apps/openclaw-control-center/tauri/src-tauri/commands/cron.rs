use tauri::command;

#[command]
fn list_cron_jobs() -> Vec<String> { vec!["cron1"] }

#[command]
fn add_cron_job(_j: String) -> String { String::from("ok") }

#[command]
fn update_cron_job(_j: String) -> String { String::from("ok") }

#[command]
fn remove_cron_job(_id: i64) -> String { String::from("ok") }

#[command]
async fn run_cron_job(_id: i64) -> bool { true }
