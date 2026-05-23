use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Workflow {
    pub id: String,
    pub name: String,
    pub triggers: Vec<Trigger>,
    pub actions: Vec<Action>,
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Trigger {
    #[serde(rename = "time")]
    Time { value: String }, // HH:MM format
    
    #[serde(rename = "app_launch")]
    AppLaunch { app_name: String },
    
    #[serde(rename = "voice_command")]
    VoiceCommand { phrase: String },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Action {
    #[serde(rename = "open_app")]
    OpenApp { name: String },
    
    #[serde(rename = "open_file")]
    OpenFile { path: String },
    
    #[serde(rename = "run_script")]
    RunScript { script: String },
    
    #[serde(rename = "notify")]
    Notify { title: String, message: String },
}

pub struct WorkflowEngine {
    workflows: Vec<Workflow>,
}

impl WorkflowEngine {
    pub fn new() -> Self {
        Self {
            workflows: Vec::new(),
        }
    }
    
    pub fn add_workflow(&mut self, workflow: Workflow) {
        self.workflows.push(workflow);
    }
    
    pub async fn execute_action(&self, action: &Action) -> Result<(), Box<dyn std::error::Error>> {
        match action {
            Action::OpenApp { name } => {
                // TODO: Use AppleScript or system APIs
                println!("Would open app: {}", name);
            }
            Action::OpenFile { path } => {
                println!("Would open file: {}", path);
            }
            Action::RunScript { script } => {
                println!("Would run script: {}", script);
            }
            Action::Notify { title, message } => {
                println!("Notification - {}: {}", title, message);
            }
        }
        
        Ok(())
    }
}