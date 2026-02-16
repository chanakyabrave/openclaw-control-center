use tauri::command;

#[command]
fn read_memory_file(file_path: String) -> String {
    format!("Content of {} (mock)", file_path)
}
