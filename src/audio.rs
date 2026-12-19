//! Real-time polyphonic piano-style synth built on `cpal`.
//! Audio commands flow over an mpsc channel into the output callback.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

const TABLE_SIZE: usize = 2048;
const TABLE_MASK: usize = TABLE_SIZE - 1;

pub enum AudioCmd {
    NoteOn {
        pitch: u8,
        velocity: u8,
        hold_secs: Option<f32>,
    },
    NoteOff {
        pitch: u8,
    },
    AllOff,
    Click {
        accent: bool,
        volume: f32,
    },
    Sustain(bool),
}

pub struct AudioEngine {
    tx: Option<Sender<AudioCmd>>,
    volume: Arc<AtomicU32>,
    pub device_name: Option<String>,
    pub sample_rate: u32,
    pub error: Option<String>,
    _stream: Option<Stream>,
}

impl AudioEngine {
    pub fn new(initial_volume: f32) -> Self {
        let (tx, rx) = mpsc::channel();
        let volume = Arc::new(AtomicU32::new(initial_volume.clamp(0.0, 1.0).to_bits()));
        match Self::try_start(rx, volume.clone()) {
            Ok((stream, name, sample_rate)) => Self {
                tx: Some(tx),
                volume,
                device_name: Some(name),
                sample_rate,
                error: None,
                _stream: Some(stream),
            },
            Err(err) => Self {
                tx: None,
                volume,
                device_name: None,
                sample_rate: 0,
                error: Some(err),
                _stream: None,
            },
        }
    }

    fn try_start(
        rx: Receiver<AudioCmd>,
        volume: Arc<AtomicU32>,
    ) -> Result<(Stream, String, u32), String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "No audio output device found".to_string())?;
        let name = device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "Default output".to_string());
        let supported = device
            .default_output_config()
            .map_err(|e| format!("No output format available: {e}"))?;
        let sample_rate = supported.sample_rate();
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let stream = match sample_format {
            SampleFormat::F32 => build_stream::<f32>(&device, config, rx, volume),
            SampleFormat::F64 => build_stream::<f64>(&device, config, rx, volume),
            SampleFormat::I16 => build_stream::<i16>(&device, config, rx, volume),
            SampleFormat::I32 => build_stream::<i32>(&device, config, rx, volume),
            SampleFormat::U16 => build_stream::<u16>(&device, config, rx, volume),
            SampleFormat::U32 => build_stream::<u32>(&device, config, rx, volume),
            SampleFormat::I8 => build_stream::<i8>(&device, config, rx, volume),
            SampleFormat::U8 => build_stream::<u8>(&device, config, rx, volume),
            other => Err(format!("Unsupported audio sample format: {other:?}")),
        }?;
        stream
            .play()
            .map_err(|e| format!("Could not start audio stream: {e}"))?;
        Ok((stream, name, sample_rate))
    }

    pub fn is_available(&self) -> bool {
        self.tx.is_some()
    }

    pub fn set_volume(&self, volume: f32) {
        self.volume
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    fn send(&self, cmd: AudioCmd) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(cmd);
        }
    }

    /// User-held note (released with [`note_off`]).
    pub fn note_on(&self, pitch: u8, velocity: u8) {
        self.send(AudioCmd::NoteOn {
            pitch,
            velocity,
            hold_secs: None,
        });
    }

    pub fn note_off(&self, pitch: u8) {
        self.send(AudioCmd::NoteOff { pitch });
    }

    /// Self-releasing note used for automatic playback.
    pub fn play_auto(&self, pitch: u8, velocity: u8, hold_secs: f32) {
        self.send(AudioCmd::NoteOn {
            pitch,
            velocity,
            hold_secs: Some(hold_secs.max(0.03)),
        });
    }

    pub fn all_off(&self) {
        self.send(AudioCmd::AllOff);
    }

    pub fn click(&self, accent: bool, volume: f32) {
        self.send(AudioCmd::Click { accent, volume });
    }

    /// Sustain pedal (MIDI CC64).
    pub fn sustain(&self, on: bool) {
        self.send(AudioCmd::Sustain(on));
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    rx: Receiver<AudioCmd>,
    volume: Arc<AtomicU32>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;
    let mut synth = Synth::new(sample_rate);
    let err_fn = |_err| {};
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                synth.process(data, channels, &rx, &volume);
            },
            err_fn,
            None,
        )
        .map_err(|e| format!("Failed to open audio output: {e}"))
}

fn midi_to_freq(pitch: u8) -> f32 {
    440.0 * 2.0_f32.powf((pitch as f32 - 69.0) / 12.0)
}

fn make_table(harmonics: &[(u8, f32)]) -> Vec<f32> {
    let mut table = vec![0.0f32; TABLE_SIZE];
    for (i, slot) in table.iter_mut().enumerate() {
        let x = i as f32 / TABLE_SIZE as f32 * std::f32::consts::TAU;
        let mut sum = 0.0;
        for &(h, amp) in harmonics {
            sum += amp * (x * h as f32).sin();
        }
        *slot = sum;
    }
    let peak = table
        .iter()
        .fold(0.0f32, |m, &v| m.max(v.abs()))
        .max(1e-6);
    for v in &mut table {
        *v /= peak;
    }
    table
}

struct Voice {
    pitch: u8,
    phase: f32,
    inc: f32,
    phase2: f32,
    inc2: f32,
    age: f32,
    amp: f32,
    bright_mix: f32,
    decay_tau: f32,
    release_age: Option<f32>,
    release_tau: f32,
    hold_samples: Option<u64>,
    pan_l: f32,
    pan_r: f32,
    sustained: bool,
    dead: bool,
}

impl Voice {
    fn new(pitch: u8, velocity: u8, hold_secs: Option<f32>, sample_rate: f32) -> Self {
        let freq = midi_to_freq(pitch);
        let vel = (velocity as f32 / 127.0).clamp(0.05, 1.0);
        let pitch_boost = 1.0 + (60.0 - pitch as f32).max(0.0) / 150.0;
        let amp = 0.24 * vel.powf(1.25) * pitch_boost;
        let decay_tau = (2.5 * (261.63 / freq).powf(0.35)).clamp(0.65, 4.2);
        let release_tau = (0.16 * (261.63 / freq).powf(0.2)).clamp(0.06, 0.26);
        let pan = ((pitch as f32 - 64.0) / 64.0 * 0.38).clamp(-1.0, 1.0);
        let pan_l = ((1.0 - pan) * 0.5).sqrt() * 0.82;
        let pan_r = ((1.0 + pan) * 0.5).sqrt() * 0.82;
        Self {
            pitch,
            phase: 0.0,
            inc: freq / sample_rate,
            phase2: 0.0,
            // Slightly detuned second "string" for warmth.
            inc2: freq * 1.0018 / sample_rate,
            age: 0.0,
            amp,
            bright_mix: (0.3 + 0.6 * vel).min(1.0),
            decay_tau,
            release_age: None,
            release_tau,
            hold_samples: hold_secs.map(|s| (s * sample_rate) as u64),
            pan_l,
            pan_r,
            sustained: false,
            dead: false,
        }
    }

    fn start_release(&mut self) {
        if self.release_age.is_none() {
            self.release_age = Some(0.0);
            self.hold_samples = None;
        }
    }

    fn next(&mut self, dt: f32, bright: &[f32], mellow: &[f32]) -> f32 {
        self.age += dt;
        if let Some(hold) = &mut self.hold_samples {
            if *hold == 0 {
                self.hold_samples = None;
                if self.release_age.is_none() {
                    self.release_age = Some(0.0);
                }
            } else {
                *hold -= 1;
            }
        }
        let rel = match &mut self.release_age {
            Some(ra) => {
                *ra += dt;
                (-*ra / self.release_tau).exp()
            }
            None => 1.0,
        };
        let attack = (self.age / 0.005).min(1.0);
        let decay = (-self.age / self.decay_tau).exp();
        let env = self.amp * attack * decay * rel;
        if env < 1e-4 && self.age > 0.05 {
            self.dead = true;
        }
        let b = (self.bright_mix * (-self.age / 0.3).exp()).clamp(0.0, 1.0);
        let idx = ((self.phase * TABLE_SIZE as f32) as usize) & TABLE_MASK;
        let idx2 = ((self.phase2 * TABLE_SIZE as f32) as usize) & TABLE_MASK;
        let wave = mellow[idx] * (1.0 - b) + bright[idx] * b + mellow[idx2] * 0.35 * b;
        self.phase += self.inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.phase2 += self.inc2;
        if self.phase2 >= 1.0 {
            self.phase2 -= 1.0;
        }
        wave * env
    }
}

struct Click {
    age: f32,
    freq: f32,
    amp: f32,
    dead: bool,
}

struct Synth {
    sample_rate: f32,
    bright: Vec<f32>,
    mellow: Vec<f32>,
    voices: Vec<Voice>,
    clicks: Vec<Click>,
    volume_current: f32,
    sustain: bool,
}

impl Synth {
    fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            bright: make_table(&[(1, 1.0), (2, 0.62), (3, 0.4), (4, 0.26), (5, 0.17)]),
            mellow: make_table(&[(1, 1.0), (2, 0.34), (3, 0.11)]),
            voices: Vec::with_capacity(64),
            clicks: Vec::with_capacity(8),
            volume_current: 0.75,
            sustain: false,
        }
    }

    fn handle(&mut self, cmd: AudioCmd) {
        match cmd {
            AudioCmd::NoteOn {
                pitch,
                velocity,
                hold_secs,
            } => {
                if self.voices.len() >= 96 {
                    self.voices.remove(0);
                }
                self.voices
                    .push(Voice::new(pitch, velocity, hold_secs, self.sample_rate));
            }
            AudioCmd::NoteOff { pitch } => {
                for voice in &mut self.voices {
                    if voice.pitch == pitch {
                        if self.sustain && voice.release_age.is_none() && voice.hold_samples.is_none() {
                            voice.sustained = true;
                        } else {
                            voice.start_release();
                        }
                    }
                }
            }
            AudioCmd::Sustain(on) => {
                self.sustain = on;
                if !on {
                    for voice in &mut self.voices {
                        if voice.sustained {
                            voice.sustained = false;
                            voice.start_release();
                        }
                    }
                }
            }
            AudioCmd::AllOff => {
                for voice in &mut self.voices {
                    voice.start_release();
                }
                for click in &mut self.clicks {
                    click.amp = 0.0;
                }
            }
            AudioCmd::Click { accent, volume } => {
                if self.clicks.len() < 16 {
                    self.clicks.push(Click {
                        age: 0.0,
                        freq: if accent { 1760.0 } else { 1175.0 },
                        amp: volume.clamp(0.0, 1.0) * if accent { 0.5 } else { 0.32 },
                        dead: false,
                    });
                }
            }
        }
    }

    fn next_sample(&mut self, dt: f32) -> (f32, f32) {
        let mut left = 0.0f32;
        let mut right = 0.0f32;
        let bright = &self.bright;
        let mellow = &self.mellow;
        for voice in &mut self.voices {
            let s = voice.next(dt, bright, mellow);
            left += s * voice.pan_l;
            right += s * voice.pan_r;
        }
        let tau = std::f32::consts::TAU;
        for click in &mut self.clicks {
            click.age += dt;
            if click.age >= 0.085 {
                click.dead = true;
                continue;
            }
            let env = (-click.age / 0.018).exp();
            let s = (tau * click.freq * click.age).sin() * click.amp * env;
            left += s;
            right += s;
        }
        self.voices.retain(|v| !v.dead);
        self.clicks.retain(|c| !c.dead);
        (left, right)
    }

    fn process<T: SizedSample + FromSample<f32>>(
        &mut self,
        data: &mut [T],
        channels: usize,
        rx: &Receiver<AudioCmd>,
        volume: &AtomicU32,
    ) {
        while let Ok(cmd) = rx.try_recv() {
            self.handle(cmd);
        }
        let target_volume = f32::from_bits(volume.load(Ordering::Relaxed)).clamp(0.0, 1.0);
        let dt = 1.0 / self.sample_rate;
        let channels = channels.max(1);
        for frame in data.chunks_mut(channels) {
            let (mut l, mut r) = self.next_sample(dt);
            self.volume_current += (target_volume - self.volume_current) * 0.002;
            // Soft-knee limiter keeps dense chords warm instead of clipping.
            l = (l * 0.72 * self.volume_current).tanh() * 0.9;
            r = (r * 0.72 * self.volume_current).tanh() * 0.9;
            if channels == 1 {
                frame[0] = T::from_sample((l + r) * 0.5);
            } else {
                frame[0] = T::from_sample(l);
                frame[1] = T::from_sample(r);
                let mono = (l + r) * 0.5;
                for sample in frame.iter_mut().skip(2) {
                    *sample = T::from_sample(mono);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frequency_and_table_sanity() {
        assert!((midi_to_freq(69) - 440.0).abs() < 0.01);
        assert!((midi_to_freq(81) - 880.0).abs() < 0.05);
        let table = make_table(&[(1, 1.0), (2, 0.5)]);
        let peak = table.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
        assert!((peak - 1.0).abs() < 1e-5);
    }

    #[test]
    fn voice_eventually_dies() {
        let mut synth = Synth::new(48000.0);
        synth.handle(AudioCmd::NoteOn { pitch: 60, velocity: 100, hold_secs: Some(0.05) });
        assert_eq!(synth.voices.len(), 1);
        let dt = 1.0 / 48000.0;
        for _ in 0..(48000 * 8) {
            let _ = synth.next_sample(dt);
            if synth.voices.is_empty() {
                break;
            }
        }
        assert!(synth.voices.is_empty());
    }
}
