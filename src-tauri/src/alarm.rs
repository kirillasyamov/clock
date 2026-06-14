use rodio::{source::SineWave, OutputStream, Sink, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Mutex;
use std::thread;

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

            let alarm_path = alarm_path();
            let played = if alarm_path.exists() {
                match File::open(&alarm_path) {
                    Ok(file) => match rodio::Decoder::new(BufReader::new(file)) {
                        Ok(source) => {
                            sink.append(source);
                            sink.sleep_until_end();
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
                let beep_source = SineWave::new(880.0)
                    .take_duration(std::time::Duration::from_millis(500))
                    .amplify(0.5);
                sink.append(beep_source);
                sink.sleep_until_end();
            }
        }
    });
}

fn alarm_path() -> PathBuf {
    #[cfg(debug_assertions)]
    {
        let dev_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("alarm.wav");
        if dev_path.exists() {
            return dev_path;
        }
    }
    let mut path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("assets");
    path.push("alarm.wav");
    path
}

pub fn trigger() {
    if let Some(tx) = ALARM_TX.lock().unwrap().as_ref() {
        tx.send(()).ok();
    }
}
