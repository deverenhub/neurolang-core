/// Sensory Stream Traits — Vision, Audio, Haptic, Coordinator
///
/// Mirrors: neurolang/sensory/interfaces/streams.py
///
/// Phase A: Stubs return random/zero data.
/// Phase B: Connect to real hardware (OpenCV, PyAudio, pressure arrays).

/// A single frame/sample from a sensory stream.
#[derive(Debug, Clone)]
pub struct SensoryFrame {
    pub data: Vec<f64>,
    pub shape: Vec<usize>,
    pub timestamp_ms: f64,
    pub stream_name: String,
}

/// Integrated result from multiple synchronized streams.
#[derive(Debug, Clone)]
pub struct IntegratedSensorData {
    pub frames: Vec<SensoryFrame>,
    pub confidence: f64,
    pub timestamp_ms: f64,
}

/// Base trait for all sensory streams.
pub trait SensoryStreamTrait {
    /// Connect to a data source (camera, mic, sensor).
    fn connect(&mut self) -> Result<(), SensoryError>;

    /// Read one frame/sample. Returns None if disconnected.
    fn read(&self) -> Option<SensoryFrame>;

    /// Check if stream is actively connected.
    fn is_active(&self) -> bool;

    /// Get the stream's data shape (e.g., [3, 480, 640] for RGB).
    fn shape(&self) -> Vec<usize>;

    /// Stream identifier name.
    fn name(&self) -> &str;

    /// Disconnect from source.
    fn disconnect(&mut self);
}

/// Coordinator that synchronizes multiple streams with temporal binding.
pub trait SensoryCoordinatorTrait {
    /// Register a stream with an attention weight.
    fn add_stream(&mut self, name: String, weight: f64);

    /// Read from all active streams, aligned to a common timestamp.
    fn read_all(&self) -> IntegratedSensorData;

    /// Number of currently active streams.
    fn active_count(&self) -> usize;

    /// Set the temporal binding window in milliseconds.
    fn set_binding_window(&mut self, ms: f64);
}

#[derive(Debug)]
pub enum SensoryError {
    ConnectionFailed(String),
    DeviceNotFound(String),
    UnsupportedFormat(String),
}

impl std::fmt::Display for SensoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SensoryError::ConnectionFailed(msg) => write!(f, "Connection failed: {msg}"),
            SensoryError::DeviceNotFound(msg) => write!(f, "Device not found: {msg}"),
            SensoryError::UnsupportedFormat(msg) => write!(f, "Unsupported format: {msg}"),
        }
    }
}

// ── Stubs ─────────────────────────────────────────────────

pub struct StubVisionStream {
    active: bool,
    width: usize,
    height: usize,
    channels: usize,
}

impl StubVisionStream {
    pub fn new(width: usize, height: usize, channels: usize) -> Self {
        Self { active: false, width, height, channels }
    }
}

impl SensoryStreamTrait for StubVisionStream {
    fn connect(&mut self) -> Result<(), SensoryError> {
        self.active = true;
        Ok(())
    }

    fn read(&self) -> Option<SensoryFrame> {
        if !self.active { return None; }
        let size = self.channels * self.height * self.width;
        Some(SensoryFrame {
            data: vec![0.0; size], // Stub: zeros
            shape: vec![self.channels, self.height, self.width],
            timestamp_ms: 0.0,
            stream_name: "vision".to_string(),
        })
    }

    fn is_active(&self) -> bool { self.active }
    fn shape(&self) -> Vec<usize> { vec![self.channels, self.height, self.width] }
    fn name(&self) -> &str { "vision" }
    fn disconnect(&mut self) { self.active = false; }
}

pub struct StubAudioStream {
    active: bool,
    sample_rate: usize,
    channels: usize,
}

impl StubAudioStream {
    pub fn new(sample_rate: usize, channels: usize) -> Self {
        Self { active: false, sample_rate, channels }
    }
}

impl SensoryStreamTrait for StubAudioStream {
    fn connect(&mut self) -> Result<(), SensoryError> {
        self.active = true;
        Ok(())
    }

    fn read(&self) -> Option<SensoryFrame> {
        if !self.active { return None; }
        Some(SensoryFrame {
            data: vec![0.0; self.channels * self.sample_rate],
            shape: vec![self.channels, self.sample_rate],
            timestamp_ms: 0.0,
            stream_name: "audio".to_string(),
        })
    }

    fn is_active(&self) -> bool { self.active }
    fn shape(&self) -> Vec<usize> { vec![self.channels, self.sample_rate] }
    fn name(&self) -> &str { "audio" }
    fn disconnect(&mut self) { self.active = false; }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vision_lifecycle() {
        let mut vs = StubVisionStream::new(640, 480, 3);
        assert!(!vs.is_active());
        assert!(vs.read().is_none());

        vs.connect().unwrap();
        assert!(vs.is_active());
        let frame = vs.read().unwrap();
        assert_eq!(frame.shape, vec![3, 480, 640]);

        vs.disconnect();
        assert!(!vs.is_active());
    }

    #[test]
    fn test_audio_stream() {
        let mut audio = StubAudioStream::new(48000, 2);
        audio.connect().unwrap();
        let frame = audio.read().unwrap();
        assert_eq!(frame.data.len(), 2 * 48000);
    }
}
