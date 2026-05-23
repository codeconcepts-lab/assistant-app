use notify::{Watcher, RecursiveMode, Notify, watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use uuid::Uuid;
use tracing::info;

pub struct FileIndexer {
    watch_paths: Vec<PathBuf>,
    indexed_files: Vec<String>, // File paths
}

impl FileIndexer {
    pub fn new() -> Self {
        Self {
            watch_paths: vec![
                PathBuf::from("~/Documents"),
                PathBuf::from("~/Desktop"),
                PathBuf::from("~/Downloads"),
            ],
            indexed_files: Vec::new(),
        }
    }
    
    pub fn index_directory(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        info!("Indexing directory: {:?}", path);
        
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                self.index_file(&path)?;
            } else if path.is_dir() && !self.is_hidden(&path) {
                let _ = self.index_directory(&path);
            }
        }
        
        Ok(())
    }
    
    fn index_file(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let file_id = Uuid::new_v4().to_string();
        self.indexed_files.push(path.to_string_lossy().to_string());
        
        info!("Indexed file: {:?} (id: {})", path, file_id);
        
        // TODO: Extract text from file and generate embeddings
        
        Ok(())
    }
    
    fn is_hidden(&self, path: &Path) -> bool {
        path.file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.starts_with('.'))
            .unwrap_or(false)
    }
}