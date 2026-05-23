use rusqlite::{Connection, params, Result as SqlResult};
use uuid::Uuid;
use chrono::Utc;
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        let conn = Connection::open(path)?;
        Ok(Self { conn })
    }
    
    pub fn initialize_schema(&self) -> SqlResult<()> {
        self.conn.execute_batch(super::schema::INIT_SQL)?;
        Ok(())
    }
    
    pub fn save_message(
        &self,
        conversation_id: &str,
        role: &str,
        content: &str,
    ) -> SqlResult<String> {
        let message_id = Uuid::new_v4().to_string();
        
        self.conn.execute(
            "INSERT INTO messages (id, conversation_id, role, content) 
             VALUES (?1, ?2, ?3, ?4)",
            params![&message_id, conversation_id, role, content],
        )?;
        
        Ok(message_id)
    }
    
    pub fn get_conversation_history(
        &self,
        conversation_id: &str,
        limit: usize,
    ) -> SqlResult<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT role, content FROM messages 
             WHERE conversation_id = ?1 
             ORDER BY created_at DESC 
             LIMIT ?2"
        )?;
        
        let messages = stmt.query_map(params![conversation_id, limit as i32], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
            .collect::<Result<Vec<_>, _>>()?;
        
        Ok(messages.into_iter().rev().collect())
    }
    
    pub fn create_conversation(&self, title: &str) -> SqlResult<String> {
        let id = Uuid::new_v4().to_string();
        
        self.conn.execute(
            "INSERT INTO conversations (id, title) VALUES (?1, ?2)",
            params![&id, title],
        )?;
        
        Ok(id)
    }
}