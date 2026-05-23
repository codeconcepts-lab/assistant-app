use tracing::info;

pub struct TextToSpeech;

impl TextToSpeech {
    pub async fn synthesize(text: &str) -> Result<(), Box<dyn std::error::Error>> {
        info!("Synthesizing: {}", text);
        
        // TODO: Use system AVSpeechSynthesizer via FFI or Piper
        // For MVP, can use macOS system speech
        
        Ok(())
    }
}