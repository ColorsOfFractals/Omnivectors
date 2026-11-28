use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};
use rustfft::{num_complex::Complex32, FftPlanner};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const FFT_SIZE: usize = 2048;

#[derive(Clone, Copy, Debug, Default)]
pub struct AudioFrame {
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
    pub rms: f32,
    pub connected: bool,
}

#[derive(Clone, Copy)]
struct Snapshot {
    frame: AudioFrame,
    updated: Instant,
}

static AUDIO: OnceLock<Arc<Mutex<Snapshot>>> = OnceLock::new();

pub fn snapshot() -> AudioFrame {
    AUDIO
        .get()
        .and_then(|state| {
            state.try_lock().ok().map(|s| {
                if s.updated.elapsed() < Duration::from_millis(500) {
                    s.frame
                } else {
                    AudioFrame::default()
                }
            })
        })
        .unwrap_or_default()
}

pub fn start() {
    AUDIO.get_or_init(|| {
        let state = Arc::new(Mutex::new(Snapshot {
            frame: AudioFrame::default(),
            updated: Instant::now(),
        }));

        let worker = Arc::clone(&state);

        std::thread::spawn(move || {
            if let Err(error) = run(&worker) {
                eprintln!("[AUDIO] {error}");
            }
        });

        state
    });
}

fn publish(state: &Mutex<Snapshot>, levels: [f32; 4]) {
    if let Ok(mut s) = state.lock() {
        s.frame = AudioFrame {
            bass: levels[0],
            mid: levels[1],
            high: levels[2],
            rms: levels[3],
            connected: true,
        };
        s.updated = Instant::now();
    }
}

fn capture<T>(
    device: &Device,
    config: &StreamConfig,
    tx: SyncSender<Vec<f32>>,
    convert: fn(T) -> f32,
) -> Result<Stream, cpal::Error>
where
    T: cpal::SizedSample + Copy + 'static,
{
    let channels = config.channels as usize;

    device.build_input_stream(
        config.clone(),
        move |data: &[T], _| {
            let mono: Vec<f32> = data
                .chunks_exact(channels)
                .map(|frame| {
                    frame.iter().map(|&sample| convert(sample)).sum::<f32>() / channels as f32
                })
                .collect();

            // Never block the audio callback.
            let _ = tx.try_send(mono);
        },
        |error| eprintln!("[AUDIO ERROR] {error}"),
        None,
    )
}

fn run(state: &Mutex<Snapshot>) -> Result<(), Box<dyn std::error::Error>> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or("No default playback device")?;

    let supported = device.default_output_config()?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let rate = config.sample_rate as f32;

    println!("[AUDIO] {}", device.description()?.name());
    println!("[AUDIO] {} Hz / {} channels", rate, config.channels);

    let (tx, rx) = sync_channel::<Vec<f32>>(16);

    let stream = match format {
        SampleFormat::F32 => capture(&device, &config, tx, |v: f32| v)?,
        SampleFormat::I16 => capture(&device, &config, tx, |v: i16| v as f32 / 32768.0)?,
        SampleFormat::U16 => capture(&device, &config, tx, |v: u16| {
            (v as f32 - 32768.0) / 32768.0
        })?,
        other => return Err(format!("Unsupported format: {other:?}").into()),
    };

    stream.play()?;

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_SIZE);

    let window: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (FFT_SIZE - 1) as f32).cos())
        .collect();

    let mut pending = Vec::<f32>::with_capacity(FFT_SIZE * 2);
    let mut spectrum = vec![Complex32::new(0.0, 0.0); FFT_SIZE];
    let mut scratch = vec![Complex32::new(0.0, 0.0); fft.get_inplace_scratch_len()];

    let mut levels = [0.0_f32; 4];

    println!("[AUDIO] Background FFT engine online");

    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(samples) => {
                pending.extend(samples);

                while pending.len() >= FFT_SIZE {
                    let rms = (pending[..FFT_SIZE].iter().map(|x| x * x).sum::<f32>()
                        / FFT_SIZE as f32)
                        .sqrt();

                    for i in 0..FFT_SIZE {
                        spectrum[i] = Complex32::new(pending[i] * window[i], 0.0);
                    }

                    fft.process_with_scratch(&mut spectrum, &mut scratch);

                    let mut energy = [0.0_f32; 3];

                    for (i, bin) in spectrum.iter().enumerate().take(FFT_SIZE / 2).skip(1) {
                        let hz = i as f32 * rate / FFT_SIZE as f32;

                        let band = match hz {
                            x if x < 20.0 => continue,
                            x if x < 250.0 => 0,
                            x if x < 4000.0 => 1,
                            x if x <= 20000.0 => 2,
                            _ => continue,
                        };

                        energy[band] += bin.norm_sqr();
                    }

                    let norm = FFT_SIZE as f32;

                    let next = [
                        energy[0].sqrt() * 2.0 / norm,
                        energy[1].sqrt() * 2.0 / norm,
                        energy[2].sqrt() * 2.0 / norm,
                        rms,
                    ];

                    for i in 0..4 {
                        levels[i] = levels[i] * 0.65 + next[i] * 0.35;
                    }

                    pending.drain(..FFT_SIZE / 2);
                    publish(state, levels);
                }
            }

            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                pending.clear();

                for level in &mut levels {
                    *level *= 0.65;
                }

                publish(state, levels);
            }

            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err("Audio capture disconnected".into());
            }
        }
    }
}
