use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PromptContext {
    pub user_message: String,
    pub conversation_history: Vec<(String, String)>, // (role, content)
    pub retrieved_memories: Vec<String>,
    pub current_app: Option<String>,
    pub selected_text: Option<String>,
}

pub struct PromptPipeline {
    system_prompt: String,
}

impl PromptPipeline {
    pub fn new() -> Self {
        let system_prompt = r#"You are a helpful, privacy-respecting AI assistant running locally on macOS.
You have access to the user's files and can help with:
- Answering questions
- Writing code
- Organizing information
- Automating tasks
- Providing summaries

Always be concise and direct. Never suggest cloud services.
Be aware of the current app context when available."#.to_string();

        Self { system_prompt }
    }
    
    pub fn build_prompt(&self, context: &PromptContext) -> String {
        let mut prompt = String::new();
        
        // System prompt
        prompt.push_str(&self.system_prompt);
        prompt.push_str("\n\n");
        
        // Context injection
        if let Some(app) = &context.current_app {
            prompt.push_str(&format!("Current app: {}\n", app));
        }
        
        if let Some(text) = &context.selected_text {
            prompt.push_str(&format!("Selected text:\n{}\n\n", text));
        }
        
        // Conversation history
        if !context.conversation_history.is_empty() {
            prompt.push_str("Previous messages:\n");
            for (role, msg) in &context.conversation_history {
                prompt.push_str(&format!("{}: {}\n", role, msg));
            }
            prompt.push_str("\n");
        }
        
        // Retrieved memories
        if !context.retrieved_memories.is_empty() {
            prompt.push_str("Relevant information from your notes:\n");
            for memory in &context.retrieved_memories {
                prompt.push_str(&format!("- {}\n", memory));
            }
            prompt.push_str("\n");
        }
        
        // User message
        prompt.push_str(&format!("User: {}\nAssistant:", context.user_message));
        
        prompt
    }
}