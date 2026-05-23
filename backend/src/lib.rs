pub mod ai;
pub mod embeddings;
pub mod search;
pub mod voice;
pub mod workflows;
pub mod storage;
pub mod ipc;
pub mod macos_integration;
pub mod utils;

pub use storage::Database;
pub use ipc::IPCServer;