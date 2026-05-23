use std::collections::VecDeque;

pub struct Memory {
    short_term: VecDeque<String>, // Last 10 messages
    max_short_term: usize,
}

impl Memory {
    pub fn new() -> Self {
        Self {
            short_term: VecDeque::with_capacity(10),
            max_short_term: 10,
        }
    }
    
    pub fn add_to_short_term(&mut self, message: String) {
        if self.short_term.len() >= self.max_short_term {
            self.short_term.pop_front();
        }
        self.short_term.push_back(message);
    }
    
    pub fn get_recent(&self) -> Vec<String> {
        self.short_term.iter().cloned().collect()
    }
    
    pub fn clear(&mut self) {
        self.short_term.clear();
    }
}