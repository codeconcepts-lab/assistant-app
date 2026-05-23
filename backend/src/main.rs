use tracing::info;
use std::sync::Arc;

mod ai;
mod embeddings;
mod search;
mod voice;
mod workflows;
mod storage;
mod ipc;
mod macos_integration;
mod utils;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    utils::logging::init_tracing();
    
    info!("Starting Assistant Backend");
    
    // Initialize database
    let db = storage::Database::new("~/.assistant/data.db")?;
    db.initialize_schema()?;
    let db = Arc::new(db);
    
    // Initialize IPC server
    let ipc_server = ipc::IPCServer::new(3001);
    ipc_server.start(db.clone()).await?;
    
    info!("Backend running on localhost:3001");
    
    // Keep alive
    tokio::signal::ctrl_c().await?;
    info!("Shutting down gracefully");
    
    Ok(())
}