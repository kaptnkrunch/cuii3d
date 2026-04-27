//! Audio loading system
//!
//! Provides functionality for loading WAV files and managing raw audio samples.

use std::fs::File;
use std::io::Read;
use thiserror::Error;
use cuii3d_math::basic;

/// Errors that can occur in audio loading
#[derive(Error, Debug)]
pub enum AudioLoadError {
    #[error("Failed to open audio file: {0}")]
    FileOpen(String),
    
    #[error("Failed to decode audio: {0}")]
    Decode(String),
    
    #[error("Invalid WAV format: {0}")]
    InvalidWav(String),
}

/// Sound data containing raw audio samples
#[derive(Clone, Debug)]
pub struct SoundData {
    /// Raw audio samples (f32, -1.0 to 1.0)
    pub samples: Vec<f32>,
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Number of channels (1 = mono, 2 = stereo)
    pub channels: u16,
}

impl Default for SoundData {
    fn default() -> Self {
        Self::new()
    }
}

impl SoundData {
    pub fn new() -> Self {
        Self {
            samples: Vec::new(),
            sample_rate: 44100,
            channels: 1,
        }
    }
    
    pub fn duration(&self) -> f32 {
        let samples_per_channel = self.samples.len() as f32 / self.channels as f32;
        samples_per_channel / self.sample_rate as f32
    }
    
    pub fn to_mono(&self) -> Self {
        if self.channels as u32 == 1 {
            return self.clone();
        }
        
        let mut mono_samples = Vec::with_capacity(self.samples.len() / self.channels as usize);
        for chunk in self.samples.chunks(self.channels as usize) {
            let sum: f32 = chunk.iter().sum();
            mono_samples.push(sum / chunk.len() as f32);
        }
        
        SoundData {
            samples: mono_samples,
            sample_rate: self.sample_rate,
            channels: 1,
        }
    }
}

/// WAV file reader using hound
pub struct WavReader;

impl WavReader {
    /// Load a WAV file and return SoundData
    pub fn load(path: &str) -> Result<SoundData, AudioLoadError> {
        let mut file = File::open(path).map_err(|e| AudioLoadError::FileOpen(e.to_string()))?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer).map_err(|e| AudioLoadError::FileOpen(e.to_string()))?;
        
        let cursor = std::io::Cursor::new(buffer);
        let reader = hound::WavReader::new(cursor)
            .map_err(|e: hound::Error| AudioLoadError::InvalidWav(e.to_string()))?;
        
        let spec = reader.spec();
        let sample_rate = spec.sample_rate;
        let channels = spec.channels;
        
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Int => {
                let max_value = (1u32 << (spec.bits_per_sample as u32 - 1)) as f32;
                match spec.bits_per_sample {
                    8 => {
                        reader.into_samples::<i8>()
                            .filter_map(|s: Result<i8, _>| s.ok())
                            .map(|s: i8| s as f32 / max_value)
                            .collect()
                    }
                    16 => {
                        reader.into_samples::<i16>()
                            .filter_map(|s: Result<i16, _>| s.ok())
                            .map(|s: i16| s as f32 / max_value)
                            .collect()
                    }
                    24 => {
                        reader.into_samples::<i32>()
                            .filter_map(|s: Result<i32, _>| s.ok())
                            .map(|s: i32| s as f32 / max_value)
                            .collect()
                    }
                    32 => {
                        reader.into_samples::<i32>()
                            .filter_map(|s: Result<i32, _>| s.ok())
                            .map(|s: i32| s as f32 / max_value)
                            .collect()
                    }
                    _ => return Err(AudioLoadError::InvalidWav(format!("Unsupported bit depth: {}", spec.bits_per_sample))),
                }
            }
            hound::SampleFormat::Float => {
                reader.into_samples::<f32>()
                    .filter_map(|s: Result<f32, _>| s.ok())
                    .collect()
            }
        };
        
        Ok(SoundData {
            samples,
            sample_rate,
            channels,
        })
    }
    
    pub async fn load_async(path: &str) -> Result<SoundData, AudioLoadError> {
        let path = path.to_string();
        let result: Result<SoundData, AudioLoadError> = 
            tokio::task::spawn_blocking(move || WavReader::load(&path))
                .await
                .map_err(|e| AudioLoadError::Decode(e.to_string()))?;
        result
    }
}
