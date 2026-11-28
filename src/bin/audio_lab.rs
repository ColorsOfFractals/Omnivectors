use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};
use rustfft::{num_complex::Complex32, FftPlanner};
use std::sync::mpsc::{sync_channel, SyncSender};
use std::time::{Duration, Instant};

const FFT_SIZE: usize = 2048;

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

fn meter(value: f32) -> String {
    let db = 20.0 * value.max(0.000001).log10();
    let normalized = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    let filled = (normalized * 24.0).round() as usize;

    format!("[{}{}]", "#".repeat(filled), ".".repeat(24 - filled))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== OMNIVECTORS | SYSTEM AUDIO LAB ===");

    let host = cpal::default_host();

    let device = host
        .default_output_device()
        .ok_or("No default playback device")?;

    let supported = device.default_output_config()?;
    let format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let rate = config.sample_rate as f32;

    println!("[HOST] {:?}", host.id());
    println!("[DEVICE] {}", device.description()?.name());
    println!("[FORMAT] {:?}", format);
    println!("[RATE] {} Hz", rate);
    println!("[CHANNELS] {}", config.channels);
    println!("[FFT] {} samples", FFT_SIZE);
    println!("[BIN WIDTH] {:.2} Hz", rate / FFT_SIZE as f32);

    let (tx, rx) = sync_channel::<Vec<f32>>(16);

    // On Windows, CPAL's WASAPI backend supports
    // loopback capture from an output device.
    let stream = match format {
        SampleFormat::F32 => capture(&device, &config, tx, |v: f32| v)?,
        SampleFormat::I16 => capture(&device, &config, tx, |v: i16| v as f32 / 32768.0)?,
        SampleFormat::U16 => capture(&device, &config, tx, |v: u16| {
            (v as f32 - 32768.0) / 32768.0
        })?,
        other => {
            return Err(format!("Unsupported sample format: {other:?}").into());
        }
    };

    stream.play()?;

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_SIZE);

    let window: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (FFT_SIZE - 1) as f32).cos())
        .collect();

    let mut pending = Vec::<f32>::with_capacity(FFT_SIZE * 2);
    let mut spectrum = vec![Complex32::new(0.0, 0.0); FFT_SIZE];

    let mut levels = [0.0_f32; 4];
    let mut frames = 0_u64;
    let mut packets = 0_u64;
    let mut peak_rms = 0.0_f32;

    let start = Instant::now();
    let mut last_report = Instant::now();

    println!("\n[CAPTURE] Play music now.");
    println!("[CAPTURE] Listening for 20 seconds.\n");

    while start.elapsed() < Duration::from_secs(20) {
        if let Ok(samples) = rx.recv_timeout(Duration::from_millis(100)) {
            packets += 1;
            pending.extend(samples);

            while pending.len() >= FFT_SIZE {
                let rms = (pending[..FFT_SIZE].iter().map(|x| x * x).sum::<f32>()
                    / FFT_SIZE as f32)
                    .sqrt();

                peak_rms = peak_rms.max(rms);

                for i in 0..FFT_SIZE {
                    spectrum[i] = Complex32::new(pending[i] * window[i], 0.0);
                }

                fft.process(&mut spectrum);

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

                // 50% overlap for smoother frequency analysis.
                pending.drain(..FFT_SIZE / 2);
                frames += 1;
            }
        } else {
            // Decay gracefully when the endpoint stops
            // delivering packets during silence.
            pending.clear();

            for level in &mut levels {
                *level *= 0.65;
            }
        }

        if last_report.elapsed() >= Duration::from_millis(250) {
            println!(
                "BASS {} MID {} HIGH {} RMS {:.4}",
                meter(levels[0]),
                meter(levels[1]),
                meter(levels[2]),
                levels[3],
            );

            last_report = Instant::now();
        }
    }

    drop(stream);

    println!("\n=== AUDIO LAB RESULTS ===");
    println!("[PACKETS] {packets}");
    println!("[FFT FRAMES] {frames}");
    println!("[PEAK RMS] {:.6}", peak_rms);

    if frames > 0 && peak_rms > 0.0001 {
        println!("[PASS] Non-silent playback audio analyzed.");
    } else {
        println!("[CHECK] No usable audio signal detected.");
        println!("[CHECK] Verify music is playing on the selected endpoint.");
    }

    Ok(())
}
