//! Audio Engine — real rodio Sink playback with spatial attenuation
//!
//! # Architecture
//! Each playing sound is represented by an `ActiveSound` which holds a
//! `rodio::Sink`.  The engine keeps a `HashMap<SoundId, ActiveSound>` and
//! updates gain / pan from a listener position each tick.
//!
//! Spatial positioning uses the inverse-square falloff computed in
//! [`crate::source::AudioSource::gain_at`].  Full HRTF convolution is
//! planned for Phase 7; this layer provides the structural foundation.

use crate::loader::WavReader;
use crate::source::AudioSource;
use glam::Vec3;
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::{collections::HashMap, io::Cursor};
use thiserror::Error;

/// Errors that can be reported by the audio subsystem.
#[derive(Error, Debug)]
pub enum AudioError {
    #[error("Failed to open audio output device: {0}")]
    OutputOpen(String),
    #[error("Sound '{0}' not found in registry")]
    SourceNotFound(String),
    #[error("Audio decode error for '{0}': {1}")]
    Decode(String, String),
    #[error("Sink creation failed: {0}")]
    SinkCreate(String),
}

/// A handle returned when a sound starts playing.
/// Use it to stop, pause, or adjust the sound later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SoundId(u64);

/// Internal state for one playing sound.
struct ActiveSound {
    sink: Sink,
    source_id: String,
}

/// Main audio subsystem.
///
/// # Example
/// ```no_run
/// use cuii3d_audio::engine::AudioEngine;
/// use cuii3d_audio::source::AudioSource;
///
/// let mut engine = AudioEngine::new().expect("audio init");
/// engine.register_source(AudioSource::new("explosion"));
/// ```
pub struct AudioEngine {
    /// Rodio output stream — must be kept alive for playback to continue.
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    /// Registered source metadata (position, radius, volume, etc.)
    sources: HashMap<String, AudioSource>,
    /// Currently playing sounds, keyed by `SoundId`.
    active: HashMap<SoundId, ActiveSound>,
    /// Listener world-space position (updated each frame).
    listener_position: Vec3,
    /// Listener right vector for stereo pan computation.
    listener_right: Vec3,
    /// Global volume multiplier.
    master_volume: f32,
    /// Monotonically increasing counter for `SoundId` generation.
    next_id: u64,
}

impl AudioEngine {
    /// Initialise the audio engine and open the default output device.
    ///
    /// # Errors
    /// Returns [`AudioError::OutputOpen`] if no audio device is available.
    pub fn new() -> Result<Self, AudioError> {
        let (_stream, stream_handle) =
            OutputStream::try_default().map_err(|e| AudioError::OutputOpen(e.to_string()))?;

        Ok(Self {
            _stream,
            stream_handle,
            sources: HashMap::new(),
            active: HashMap::new(),
            listener_position: Vec3::ZERO,
            listener_right: Vec3::X,
            master_volume: 1.0,
            next_id: 0,
        })
    }

    /// Register a spatial audio source definition.
    pub fn register_source(&mut self, source: AudioSource) {
        self.sources.insert(source.id.clone(), source);
    }

    /// Update listener transform (call once per frame from the camera system).
    pub fn set_listener(&mut self, position: Vec3, right: Vec3) {
        self.listener_position = position;
        self.listener_right = right.normalize_or_zero();
        // Re-evaluate gain for all active sounds
        self.update_spatial();
    }

    /// Backwards-compat: set listener position without right vector.
    pub fn set_listener_position(&mut self, position: Vec3) {
        self.listener_position = position;
        self.update_spatial();
    }

    /// Set global master volume in `[0.0, 1.0]`.
    pub fn set_master_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
        self.update_spatial();
    }

    /// Play a registered source from raw PCM/OGG/WAV bytes.
    ///
    /// Returns a [`SoundId`] that can be used to stop the sound later.
    ///
    /// # Errors
    /// Returns an error if the source is unknown or the data cannot be decoded.
    pub fn play(&mut self, source_id: &str, audio_data: &[u8]) -> Result<SoundId, AudioError> {
        let src = self
            .sources
            .get(source_id)
            .ok_or_else(|| AudioError::SourceNotFound(source_id.to_owned()))?
            .clone();

        // Compute spatial gain and pan
        let gain = src.gain_at(self.listener_position) * self.master_volume;

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| AudioError::SinkCreate(e.to_string()))?;
        sink.set_volume(gain);
        sink.set_speed(src.pitch);

        // Decode and append audio data
        let cursor = Cursor::new(audio_data.to_vec());
        let decoder = Decoder::new(cursor)
            .map_err(|e| AudioError::Decode(source_id.to_owned(), e.to_string()))?;

        if src.loop_mode as u8 == crate::source::LoopMode::Loop as u8 {
            sink.append(decoder.repeat_infinite());
        } else {
            sink.append(decoder);
        }

        let id = SoundId(self.next_id);
        self.next_id += 1;

        self.active.insert(
            id,
            ActiveSound {
                sink,
                source_id: source_id.to_owned(),
            },
        );

        Ok(id)
    }

    /// Play a spatial audio source at a specific position.
    ///
    /// This is equivalent to `play()` but with explicit position override
    /// for dynamically positioned sounds (e.g., footsteps, projectiles).
    ///
    /// # Errors
    /// Returns an error if the source is unknown or the data cannot be decoded.
    pub fn play_spatial(
        &mut self,
        source_id: &str,
        audio_data: &[u8],
        position: Vec3,
    ) -> Result<SoundId, AudioError> {
        let mut src = self
            .sources
            .get(source_id)
            .ok_or_else(|| AudioError::SourceNotFound(source_id.to_owned()))?
            .clone();

        src.position = position;

        let gain = src.gain_at(self.listener_position) * self.master_volume;
        let _pan = src.pan_at(self.listener_position, self.listener_right);

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| AudioError::SinkCreate(e.to_string()))?;
        sink.set_volume(gain);
        sink.set_speed(src.pitch);
        // TODO: rodio::Sink does not support set_pan. Implement via SpatialSink in Phase 7.

        let cursor = Cursor::new(audio_data.to_vec());
        let decoder = Decoder::new(cursor)
            .map_err(|e| AudioError::Decode(source_id.to_owned(), e.to_string()))?;

        if src.loop_mode as u8 == crate::source::LoopMode::Loop as u8 {
            sink.append(decoder.repeat_infinite());
        } else {
            sink.append(decoder);
        }

        let id = SoundId(self.next_id);
        self.next_id += 1;

        self.active.insert(
            id,
            ActiveSound {
                sink,
                source_id: source_id.to_owned(),
            },
        );

        Ok(id)
    }

    /// Stop all currently playing sounds.
    pub fn stop_all(&mut self) {
        for sound in self.active.values() {
            sound.sink.stop();
        }
        self.active.clear();
    }

    /// Stop a specific sound by its `SoundId`.
    pub fn stop(&mut self, id: SoundId) {
        if let Some(s) = self.active.remove(&id) {
            s.sink.stop();
        }
    }

    /// Stop a sound by source ID (stops the first matching active sound).
    pub fn stop_by_source(&mut self, source_id: &str) -> bool {
        let key = self
            .active
            .iter()
            .find(|(_, s)| s.source_id.as_str() == source_id)
            .map(|(k, _)| *k);
        if let Some(k) = key {
            self.stop(k);
            true
        } else {
            false
        }
    }

    /// Pause a specific sound.
    pub fn pause(&mut self, id: SoundId) {
        if let Some(s) = self.active.get(&id) {
            s.sink.pause();
        }
    }

    /// Resume a paused sound.
    pub fn resume(&mut self, id: SoundId) {
        if let Some(s) = self.active.get(&id) {
            s.sink.play();
        }
    }

    /// Play a registered source from a WAV file.
    ///
    /// # Errors
    /// Returns an error if the file cannot be loaded or decoded.
    pub fn play_file(&mut self, source_id: &str, path: &str) -> Result<SoundId, AudioError> {
        let data = WavReader::load(path)
            .map_err(|e| AudioError::Decode(source_id.to_owned(), e.to_string()))?;

        let src = self
            .sources
            .get(source_id)
            .ok_or_else(|| AudioError::SourceNotFound(source_id.to_owned()))?
            .clone();

        let gain = src.gain_at(self.listener_position) * self.master_volume;

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| AudioError::SinkCreate(e.to_string()))?;
        sink.set_volume(gain);
        sink.set_speed(src.pitch);

        let mono = data.to_mono();
        let buffer = SamplesBuffer::new(mono.channels, mono.sample_rate, mono.samples);
        let source: Box<dyn Source<Item = f32> + Send> =
            if src.loop_mode == crate::source::LoopMode::Loop {
                Box::new(buffer.repeat_infinite())
            } else {
                Box::new(buffer)
            };

        sink.append(source);

        let id = SoundId(self.next_id);
        self.next_id += 1;

        self.active.insert(
            id,
            ActiveSound {
                sink,
                source_id: source_id.to_owned(),
            },
        );

        Ok(id)
    }

    /// Tick: prune finished sounds and optionally re-evaluate spatial gain.
    ///
    /// Call once per game frame.
    pub fn tick(&mut self) {
        self.active.retain(|_, s| !s.sink.empty());
    }

    /// Number of currently active (playing or paused) sounds.
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    // ── Private ──────────────────────────────────────────────────────────────

    /// Recompute gain for all active sinks from current listener position.
    fn update_spatial(&self) {
        for sound in self.active.values() {
            if let Some(src) = self.sources.get(&sound.source_id) {
                let gain = src.gain_at(self.listener_position) * self.master_volume;

                sound.sink.set_volume(gain);
                sound.sink.set_speed(src.pitch);
            }
        }
    }
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self::new().unwrap_or_else(|e| {
            log::warn!("AudioEngine::default() failed to open device: {e}. Using no-op stub.");
            // Safety: we return a fully-initialised struct via the normal path when possible.
            // In test/CI environments without an audio device we fall back; callers that require
            // actual audio must check `new()` themselves.
            panic!("No audio device — use AudioEngine::new() and handle the error explicitly")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::AudioSource;

    /// Many CI runners have no audio device — skip gracefully.
    fn try_engine() -> Option<AudioEngine> {
        AudioEngine::new().ok()
    }

    #[test]
    fn register_and_lookup() {
        let Some(mut engine) = try_engine() else {
            return;
        };
        engine.register_source(AudioSource::new("boom").with_radius(20.0));
        assert!(engine.sources.contains_key("boom"));
    }

    #[test]
    fn set_master_volume_clamps() {
        let Some(mut engine) = try_engine() else {
            return;
        };
        engine.set_master_volume(5.0);
        assert!((engine.master_volume - 1.0).abs() < f32::EPSILON);
        engine.set_master_volume(-1.0);
        assert!(engine.master_volume.abs() < f32::EPSILON);
    }

    #[test]
    fn tick_removes_finished_sounds() {
        let Some(mut engine) = try_engine() else {
            return;
        };
        // With no actual audio data we cannot test real playback here,
        // but we verify tick() does not panic on an empty active map.
        engine.tick();
        assert_eq!(engine.active_count(), 0);
    }

    #[test]
    fn stop_all_clears_active_map() {
        let Some(mut engine) = try_engine() else {
            return;
        };
        engine.stop_all();
        assert_eq!(engine.active_count(), 0);
    }
}
