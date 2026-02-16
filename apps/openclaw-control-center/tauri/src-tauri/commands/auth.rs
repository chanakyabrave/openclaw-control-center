use tauri::command;

#[command]
fn login(_user: String, _pass: String) -> bool { true }
