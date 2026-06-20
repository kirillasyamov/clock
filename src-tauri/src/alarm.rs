use rodio::{OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use std::sync::LazyLock;

static ALARM_TX: LazyLock<Mutex<Option<mpsc::Sender<()>>>> =
    LazyLock::new(|| Mutex::new(None));

pub fn init() {
    let (tx, rx) = mpsc::channel();
    *ALARM_TX.lock().unwrap() = Some(tx);

    thread::spawn(move || {
        let (_stream, stream_handle) = match OutputStream::try_default() {
            Ok(s) => s,
            Err(_) => return,
        };
        let sink = match Sink::try_new(&stream_handle) {
            Ok(s) => s,
            Err(_) => return,
        };

        loop {
            if rx.recv().is_err() {
                break;
            }

            // Stop any ongoing playback immediately
            sink.stop();
            sink.clear();

            let alarm_path = alarm_path();
            let played = if alarm_path.exists() {
                match File::open(&alarm_path) {
                    Ok(file) => match rodio::Decoder::new(BufReader::new(file)) {
                        Ok(source) => {
                            sink.append(source);
                            true
                        }
                        Err(_) => false,
                    },
                    Err(_) => false,
                }
            } else {
                false
            };

            if !played {
                sink.append(DingSource::new(1500.0, Duration::from_millis(300)));
            }

            // Resume playback (stop() pauses the sink)
            sink.play();

            // Do NOT block — sink plays in background, next Play interrupts it
        }
    });
}

pub fn trigger() {
    if let Some(tx) = ALARM_TX.lock().unwrap().as_ref() {
        tx.send(()).ok();
    }
}

fn alarm_path() -> PathBuf {
    // Check source assets first (works in dev and when running from target/)
    let src_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("sound.mp3");
    if src_path.exists() {
        return src_path;
    }
    // Fallback: look next to executable (for installed/bundled app)
    let mut path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("assets");
    path.push("sound.mp3");
    path
}

/// Generates a bell-like "ding" tone — two harmonics with exponential decay.
struct DingSource {
    freq: f32,
    sample_rate: u32,
    num_samples: usize,
    pos: usize,
}

impl DingSource {
    fn new(freq: f32, duration: Duration) -> Self {
        let sample_rate = 44100;
        let num_samples = (duration.as_secs_f32() * sample_rate as f32) as usize;
        DingSource {
            freq,
            sample_rate,
            num_samples,
            pos: 0,
        }
    }
}

impl Iterator for DingSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pos >= self.num_samples {
            return None;
        }
        let t = self.pos as f32 / self.sample_rate as f32;
        // Exponential decay for a bell-like envelope
        let decay = (-t * 9.0).exp();
        // Main tone + a harmonic at ~5/3 for metallic richness
        let sample = (2.0 * std::f32::consts::PI * self.freq * t).sin()
            + 0.4 * (2.0 * std::f32::consts::PI * self.freq * 1.667 * t).sin();
        self.pos += 1;
        Some(sample * decay * 0.4)
    }
}

impl Source for DingSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.num_samples.saturating_sub(self.pos))
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.num_samples as f32 / self.sample_rate as f32,
        ))
    }
}
