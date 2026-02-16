use tauri::command;

#[command]
fn list_gateways() -> Vec<String> { vec!["gateway1"] }

#[command]
fn add_gateway(_g: String) -> String { String::from("ok") }

#[command]
fn get_gateway() -> String { String::from("{}") }

#[command]
fn update_gateway(_g: String) -> String { String::from("ok") }

#[command]
fn remove_gateway(_id: i64) -> String { String::from("ok") }

#[command]
async fn test_gateway_connection(_id: i64) -> bool { true }
