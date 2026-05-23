use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use crate::storage::Database;

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub message: String,
    pub conversation_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub response: String,
    pub conversation_id: String,
}

pub struct IPCServer {
    port: u16,
}

impl IPCServer {
    pub fn new(port: u16) -> Self {
        Self { port }
    }
    
    pub async fn start(self, db: Arc<Database>) -> Result<(), Box<dyn std::error::Error>> {
        let app = Router::new()
            .route("/health", get(health_check))
            .route("/chat", post(handle_chat))
            .with_state(db)
            .layer(tower_http::cors::CorsLayer::permissive());
        
        let listener = tokio::net::TcpListener::bind(
            format!("127.0.0.1:{}", self.port)
        ).await?;
        
        tracing::info!("IPC Server listening on localhost:{}", self.port);
        
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}

async fn health_check() -> &'static str {
    "OK"
}

async fn handle_chat(
    State(_db): State<Arc<Database>>,
    Json(req): Json<ChatRequest>,
) -> Json<ChatResponse> {
    // TODO: Implement chat logic
    Json(ChatResponse {
        response: "Not yet implemented".to_string(),
        conversation_id: uuid::Uuid::new_v4().to_string(),
    })
}