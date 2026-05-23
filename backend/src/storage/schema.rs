pub const INIT_SQL: &str = r#"
-- Conversations
CREATE TABLE IF NOT EXISTS conversations (
    id TEXT PRIMARY KEY,
    title TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Messages
CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
    content TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    tokens_used INTEGER,
    FOREIGN KEY (conversation_id) REFERENCES conversations(id)
);

-- File Index
CREATE TABLE IF NOT EXISTS indexed_files (
    id TEXT PRIMARY KEY,
    file_path TEXT UNIQUE NOT NULL,
    file_type TEXT,
    file_size INTEGER,
    content_hash TEXT,
    indexed_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- File Chunks (for semantic search)
CREATE TABLE IF NOT EXISTS file_chunks (
    id TEXT PRIMARY KEY,
    file_id TEXT NOT NULL,
    chunk_index INTEGER,
    content TEXT,
    tokens INTEGER,
    embedding_id TEXT,
    FOREIGN KEY (file_id) REFERENCES indexed_files(id)
);

-- Workflows
CREATE TABLE IF NOT EXISTS workflows (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    definition JSON NOT NULL,
    enabled BOOLEAN DEFAULT 1,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Workflow Executions
CREATE TABLE IF NOT EXISTS workflow_executions (
    id TEXT PRIMARY KEY,
    workflow_id TEXT NOT NULL,
    triggered_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    status TEXT CHECK (status IN ('pending', 'running', 'completed', 'failed')),
    result JSON,
    FOREIGN KEY (workflow_id) REFERENCES workflows(id)
);

-- Settings
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_messages_conversation_id 
    ON messages(conversation_id);
CREATE INDEX IF NOT EXISTS idx_file_chunks_file_id 
    ON file_chunks(file_id);
CREATE INDEX IF NOT EXISTS idx_indexed_files_path 
    ON indexed_files(file_path);
"#;