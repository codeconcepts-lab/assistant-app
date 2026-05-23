use cpal::traits::{DeviceTrait, HostTrait};
use tracing::info;

pub struct SpeechToText {
    device: cpal::Device,
}

impl SpeechToText {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let host = cpal::default_host();
        let device = host.default_input_device()
            .ok_or("No input device available")?;
        
        info!("Using audio device: {}", device.name()?);
        
        Ok(Self { device })
    }
    
    pub async fn transcribe(
        &self,
        _audio_data: Vec<f32>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // TODO: Integrate whisper.cpp for transcription
        
        Ok("Transcribed text will go here".to_string())
    }
}