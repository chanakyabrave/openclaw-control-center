use tauri::{Manager, Builder};

mod commands {
    pub mod skill;
    pub mod gateway;
    pub mod cron;
    pub mod memory;
    pub mod logs;
    pub mod auth;
    pub mod db; // New module for DB initialization
}

fn main() {
    // Initialize the database first
    if let Err(e) = commands::db::initialize_db() {
        eprintln!("Failed to initialize database: {}", e);
        // Consider how to handle this failure mode gracefully in a real app
        // For now, we'll proceed but commands requiring DB might fail.
    }

    Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::skill::list_skills,
            commands::skill::add_skill, // Added
            commands::skill::update_skill, // Added
            commands::skill::remove_skill, // Added
            commands::gateway::list_gateways, // Changed from get_gateway
            commands::gateway::add_gateway, // Added
            commands::gateway::update_gateway, // Added
            commands::gateway::remove_gateway, // Added
            commands::gateway::test_gateway_connection, // Added
            commands::cron::list_cron_jobs, // Changed from list_cron
            commands::cron::add_cron_job, // Added
            commands::cron::update_cron_job, // Added
            commands::cron::remove_cron_job, // Added
            commands::cron::run_cron_job, // Added
            commands::memory::read_memory_file, // Changed from read_memory
            commands::memory::list_memory_indices, // Added
            commands::memory::add_memory_index_entry, // Added
            commands::logs::fetch_logs,
            commands::auth::login,
            commands::db::get_db_path, // Added
            commands::db::get_app_data_dir, // Added
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
