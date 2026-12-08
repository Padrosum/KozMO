//! Procedural background music: "Kozmik Sükûnet", an original ambient piece
//! composed and rendered entirely in code (no samples, no recordings, no
//! third-party material). It carries the project's own license.
//!
//! The piece is a 128-second seamless loop: an eight-chord progression in D
//! minor (Dorian colour) played twice, the second time with a busier bell
//! melody. Layers: a slowly breathing detuned pad, a sine bass, FM bells with a
//! ping-pong echo, a faint filtered "cosmic wind" and a stereo Schroeder
//! reverb. Everything that would spill past the end (pad releases, bell tails,
//! echoes, reverb) is wrapped to the start, so the loop has no seam.

use bevy::{
    audio::{Decodable, Source, Volume},
    prelude::*,
    reflect::TypePath,
};
use std::{
    f32::consts::TAU,
    num::{NonZeroU16, NonZeroU32},
    sync::Arc,
    time::Duration,
};

/// Sample rate of the rendered music. Ambient material has little energy above
/// 10 kHz, so 32 kHz keeps the loop small (~16 MB as 16-bit stereo).
pub const MUSIC_SAMPLE_RATE: u32 = 32_000;
const CHORD_SECS: f32 = 8.0;

/// One chord: a bass note and the pad voicing, as MIDI note numbers.
struct Chord {
    bass: f32,
    voices: [f32; 5],
}

/// Dm9 · B♭maj7(#11) · Fmaj9 · Cadd9 · Gm9 · B♭maj9 · Asus4 · A7
const PROGRESSION: [Chord; 8] = [
    Chord {
        bass: 38.0,
        voices: [50.0, 53.0, 57.0, 60.0, 64.0],
    },
    Chord {
        bass: 34.0,
        voices: [50.0, 53.0, 57.0, 62.0, 64.0],
    },
    Chord {
        bass: 41.0,
        voices: [53.0, 57.0, 60.0, 64.0, 67.0],
    },
    Chord {
        bass: 36.0,
        voices: [52.0, 55.0, 60.0, 62.0, 67.0],
    },
    Chord {
        bass: 43.0,
        voices: [50.0, 53.0, 57.0, 58.0, 62.0],
    },
    Chord {
        bass: 34.0,
        voices: [50.0, 53.0, 57.0, 58.0, 60.0],
    },
    Chord {
        bass: 33.0,
        voices: [52.0, 57.0, 62.0, 64.0, 69.0],
    },
    Chord {
        bass: 33.0,
        voices: [52.0, 57.0, 61.0, 64.0, 67.0],
    },
];
const PASSES: usize = 2;

/// Length of the loop in seconds.
pub fn loop_secs() -> f32 {
    CHORD_SECS * (PROGRESSION.len() * PASSES) as f32
}

/// Interleaved 16-bit PCM, decoded to `f32` by `bevy_audio` while playing.
#[derive(Asset, TypePath, Clone)]
pub struct MusicAsset {
    pub samples: Arc<[i16]>,
    pub sample_rate: u32,
    pub channels: u16,
}

pub struct MusicDecoder {
    samples: Arc<[i16]>,
    cursor: usize,
    sample_rate: u32,
    channels: u16,
}

impl Iterator for MusicDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let s = *self.samples.get(self.cursor)?;
        self.cursor += 1;
        Some(s as f32 / i16::MAX as f32)
    }
}

impl Source for MusicDecoder {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.cursor))
    }

    fn channels(&self) -> NonZeroU16 {
        NonZeroU16::new(self.channels).unwrap_or(NonZeroU16::MIN)
    }

    fn sample_rate(&self) -> NonZeroU32 {
        NonZeroU32::new(self.sample_rate).unwrap_or(NonZeroU32::MIN)
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() / self.channels.max(1) as usize;
        Some(Duration::from_secs_f64(
            frames as f64 / self.sample_rate as f64,
        ))
    }
}

impl Decodable for MusicAsset {
    type Decoder = MusicDecoder;

    fn decoder(&self) -> MusicDecoder {
        MusicDecoder {
            samples: Arc::clone(&self.samples),
            cursor: 0,
            sample_rate: self.sample_rate,
            channels: self.channels,
        }
    }
}

// ---------------------------------------------------------------------------
// Composition
// ---------------------------------------------------------------------------

fn midi_hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

/// Small deterministic generator so the piece is identical on every machine.
struct Rng(u64);

impl Rng {
    fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    fn unit(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.next_u32() as usize % items.len()]
    }
}

struct Note {
    start: f32,
    midi: f32,
    velocity: f32,
    pan: f32,
}

/// Bell melody: chord tones lifted to the A4–E6 register on a half-second
/// grid. The second pass is busier and answers the first.
fn compose_melody() -> Vec<Note> {
    let mut rng = Rng(0x6b6f_7a6d_6f21_2026);
    let mut notes = Vec::new();
    for pass in 0..PASSES {
        for (i, chord) in PROGRESSION.iter().enumerate() {
            let chord_start = (pass * PROGRESSION.len() + i) as f32 * CHORD_SECS;
            let mut pitches: Vec<f32> = chord
                .voices
                .iter()
                .flat_map(|&v| [v + 12.0, v + 24.0])
                .filter(|&p| (69.0..=88.0).contains(&p))
                .collect();
            pitches.sort_by(f32::total_cmp);
            pitches.dedup();
            let count = if pass == 0 {
                2 + rng.next_u32() as usize % 2
            } else {
                3 + rng.next_u32() as usize % 3
            };
            let mut slots: Vec<u32> = (0..14).collect();
            let mut prev: Option<usize> = None;
            for _ in 0..count {
                let slot = slots.remove(rng.next_u32() as usize % slots.len());
                // Prefer stepping to a neighbouring chord tone for a singing line.
                let idx = match prev {
                    Some(p) if rng.unit() < 0.7 => {
                        let step = rng.pick(&[-1i32, 1, 1, 2]);
                        (p as i32 + step).clamp(0, pitches.len() as i32 - 1) as usize
                    }
                    _ => rng.next_u32() as usize % pitches.len(),
                };
                prev = Some(idx);
                notes.push(Note {
                    start: chord_start + 0.5 + slot as f32 * 0.5,
                    midi: pitches[idx],
                    velocity: 0.55 + rng.unit() * 0.45,
                    pan: rng.unit() * 1.2 - 0.6,
                });
            }
        }
    }
    notes
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

const TABLE_BITS: u32 = 12;
const TABLE_LEN: usize = 1 << TABLE_BITS;

struct Tables {
    sine: Vec<f32>,
    warm: Vec<f32>,
}

impl Tables {
    fn new() -> Self {
        let sine: Vec<f32> = (0..=TABLE_LEN)
            .map(|i| (i as f32 / TABLE_LEN as f32 * TAU).sin())
            .collect();
        // Soft, band-limited saw-like tone: eight harmonics falling off steeply.
        let mut warm: Vec<f32> = (0..=TABLE_LEN)
            .map(|i| {
                let x = i as f32 / TABLE_LEN as f32 * TAU;
                (1..=8)
                    .map(|n| (n as f32 * x).sin() / (n as f32).powf(1.7))
                    .sum()
            })
            .collect();
        let peak = warm.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        warm.iter_mut().for_each(|v| *v /= peak);
        Self { sine, warm }
    }

    #[inline]
    fn read(table: &[f32], phase: f32) -> f32 {
        let pos = phase.rem_euclid(1.0) * TABLE_LEN as f32;
        let i = pos as usize;
        let frac = pos - i as f32;
        table[i] + (table[i + 1] - table[i]) * frac
    }
}

fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Stereo buffer that wraps writes past the end back to the start.
struct LoopBuffer {
    left: Vec<f32>,
    right: Vec<f32>,
}

impl LoopBuffer {
    fn new(frames: usize) -> Self {
        Self {
            left: vec![0.0; frames],
            right: vec![0.0; frames],
        }
    }
    #[inline]
    fn add(&mut self, frame: i64, l: f32, r: f32) {
        let n = self.left.len() as i64;
        let i = frame.rem_euclid(n) as usize;
        self.left[i] += l;
        self.right[i] += r;
    }
}

fn pan_gains(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * 0.25 * std::f32::consts::PI;
    (a.cos(), a.sin())
}

fn render_pad_and_bass(buf: &mut LoopBuffer, tables: &Tables, rate: f32) {
    const ATTACK: f32 = 3.0;
    const PRE: f32 = 1.5;
    const RELEASE_START: f32 = 6.5;
    const RELEASE: f32 = 4.0;
    let detune = [-7.0f32, 0.0, 7.0];
    for pass in 0..PASSES {
        for (i, chord) in PROGRESSION.iter().enumerate() {
            let t0 = (pass * PROGRESSION.len() + i) as f32 * CHORD_SECS;
            let first = ((t0 - PRE) * rate) as i64;
            let last = ((t0 + RELEASE_START + RELEASE) * rate) as i64;
            let voice_hz: Vec<[f32; 3]> = chord
                .voices
                .iter()
                .map(|&v| {
                    let f = midi_hz(v);
                    detune.map(|c| f * 2f32.powf(c / 1200.0))
                })
                .collect();
            let bass_hz = midi_hz(chord.bass);
            for frame in first..last {
                let t = frame as f32 / rate;
                let tau = t - t0;
                let env = smoothstep((tau + PRE) / ATTACK)
                    * (1.0 - smoothstep((tau - RELEASE_START) / RELEASE));
                if env <= 0.0 {
                    continue;
                }
                // Slow "breathing" of the pad brightness.
                let bright = 0.45 + 0.3 * (TAU * 0.06 * t).sin();
                let (mut l, mut r) = (0.0f32, 0.0f32);
                for (v, hz) in voice_hz.iter().enumerate() {
                    let spread = (v as f32 / 4.0) * 1.2 - 0.6;
                    for (k, &f) in hz.iter().enumerate() {
                        let ph = f * t + v as f32 * 0.137 + k as f32 * 0.311;
                        let s = Tables::read(&tables.warm, ph) * bright
                            + Tables::read(&tables.sine, ph) * (1.0 - bright);
                        let pan = (spread + (k as f32 - 1.0) * 0.35).clamp(-1.0, 1.0);
                        let (gl, gr) = pan_gains(pan);
                        l += s * gl;
                        r += s * gr;
                    }
                }
                let bass = Tables::read(&tables.sine, bass_hz * t) * 0.8
                    + Tables::read(&tables.sine, bass_hz * 2.0 * t) * 0.15;
                let pad_gain = 0.034 * env;
                let bass_gain = 0.085 * env;
                buf.add(
                    frame,
                    l * pad_gain + bass * bass_gain,
                    r * pad_gain + bass * bass_gain,
                );
            }
        }
    }
}

fn render_bells(buf: &mut LoopBuffer, tables: &Tables, rate: f32, notes: &[Note]) {
    const LENGTH: f32 = 6.0;
    // Ping-pong echo: (delay seconds, gain, goes to the opposite side?)
    let taps = [
        (0.0f32, 1.0f32, false),
        (0.75, 0.32, true),
        (1.5, 0.14, false),
    ];
    for note in notes {
        let f = midi_hz(note.midi);
        let (gl, gr) = pan_gains(note.pan);
        let start = (note.start * rate) as i64;
        let frames = (LENGTH * rate) as i64;
        for n in 0..frames {
            let t = n as f32 / rate;
            let amp = (t / 0.004).min(1.0) * (-t / 1.9).exp();
            let index = 2.2 * (-t / 0.5).exp() + 0.15;
            let modulator = Tables::read(&tables.sine, f * 3.5 * t);
            let carrier = Tables::read(&tables.sine, f * t + index * modulator / TAU);
            let s = carrier * amp * note.velocity * 0.15;
            for &(delay, gain, cross) in &taps {
                let (l, r) = if cross { (gr, gl) } else { (gl, gr) };
                buf.add(
                    start + n + (delay * rate) as i64,
                    s * gain * l,
                    s * gain * r,
                );
            }
        }
    }
}

fn render_wind(buf: &mut LoopBuffer, rate: f32) {
    let frames = buf.left.len();
    let total = frames as f32 / rate;
    let mut rng = Rng(0x5eed_c0de_2026_1208);
    // Band-passed noise (two one-pole low-passes subtracted): an airy hiss
    // around 150-1500 Hz, never a rumble.
    let coef = |hz: f32| 1.0 - (-TAU * hz / rate).exp();
    let (lo, hi) = (coef(150.0), coef(1500.0));
    let mut state = [[0.0f32; 2]; 2];
    // Two passes so the filter state at the loop start matches the end.
    for pass in 0..2 {
        for i in 0..frames {
            let t = i as f32 / rate;
            // Whole number of swells per loop keeps the seam smooth.
            let swell = 0.5 - 0.5 * (TAU * 4.0 * t / total).cos();
            let mut out = [0.0f32; 2];
            for (ch, st) in state.iter_mut().enumerate() {
                let x = rng.unit() * 2.0 - 1.0;
                st[0] += hi * (x - st[0]);
                st[1] += lo * (x - st[1]);
                out[ch] = st[0] - st[1];
            }
            if pass == 1 {
                let g = 0.035 * (0.2 + 0.8 * swell);
                buf.left[i] += out[0] * g;
                buf.right[i] += out[1] * g;
            }
        }
    }
}

/// One-pole high-pass at `hz`, run twice over the loop so it has no seam.
fn high_pass(channel: &mut [f32], rate: f32, hz: f32) {
    let a = (-TAU * hz / rate).exp();
    let (mut prev_x, mut prev_y) = (0.0f32, 0.0f32);
    let dry: Vec<f32> = channel.to_vec();
    for pass in 0..2 {
        for (i, &x) in dry.iter().enumerate() {
            let y = a * (prev_y + x - prev_x);
            prev_x = x;
            prev_y = y;
            if pass == 1 {
                channel[i] = y;
            }
        }
    }
}

struct Comb {
    buf: Vec<f32>,
    pos: usize,
    store: f32,
}

impl Comb {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len],
            pos: 0,
            store: 0.0,
        }
    }
    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp: f32) -> f32 {
        let out = self.buf[self.pos];
        self.store = out * (1.0 - damp) + self.store * damp;
        self.buf[self.pos] = input + self.store * feedback;
        self.pos = (self.pos + 1) % self.buf.len();
        out
    }
}

struct Allpass {
    buf: Vec<f32>,
    pos: usize,
}

impl Allpass {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len],
            pos: 0,
        }
    }
    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.pos];
        let out = delayed - input;
        self.buf[self.pos] = input + delayed * 0.5;
        self.pos = (self.pos + 1) % self.buf.len();
        out
    }
}

/// Schroeder/Freeverb-style reverb. Run over the loop twice and keep the
/// second pass, so the tail from the end flows into the start.
fn apply_reverb(channel: &mut [f32], rate: f32, offset: usize) {
    let scale = rate / 44_100.0;
    let sizes = [1557usize, 1617, 1491, 1422, 1277, 1356];
    let mut combs: Vec<Comb> = sizes
        .iter()
        .map(|&s| Comb::new(((s + offset) as f32 * scale) as usize))
        .collect();
    let mut allpasses: Vec<Allpass> = [556usize, 441, 341]
        .iter()
        .map(|&s| Allpass::new(((s + offset) as f32 * scale) as usize))
        .collect();
    let dry: Vec<f32> = channel.to_vec();
    for pass in 0..2 {
        for (i, &x) in dry.iter().enumerate() {
            let input = x * 0.015;
            let mut wet: f32 = combs.iter_mut().map(|c| c.process(input, 0.86, 0.3)).sum();
            for ap in &mut allpasses {
                wet = ap.process(wet);
            }
            if pass == 1 {
                channel[i] = x * 0.82 + wet;
            }
        }
    }
}

/// Composes and renders the whole loop at `sample_rate`.
pub fn render_theme(sample_rate: u32) -> MusicAsset {
    let rate = sample_rate as f32;
    let frames = (loop_secs() * rate) as usize;
    let tables = Tables::new();
    let mut buf = LoopBuffer::new(frames);
    render_pad_and_bass(&mut buf, &tables, rate);
    render_bells(&mut buf, &tables, rate, &compose_melody());
    render_wind(&mut buf, rate);
    apply_reverb(&mut buf.left, rate, 0);
    apply_reverb(&mut buf.right, rate, 23);
    high_pass(&mut buf.left, rate, 35.0);
    high_pass(&mut buf.right, rate, 35.0);

    // Normalise to -3 dBFS, then a gentle soft clip as a safety net.
    let peak = buf
        .left
        .iter()
        .chain(&buf.right)
        .fold(0.0f32, |m, v| m.max(v.abs()))
        .max(1e-6);
    let gain = 0.707 / peak;
    let mut samples = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        for v in [buf.left[i], buf.right[i]] {
            let x = (v * gain).tanh();
            samples.push((x * i16::MAX as f32) as i16);
        }
    }
    MusicAsset {
        samples: samples.into(),
        sample_rate,
        channels: 2,
    }
}

/// Writes the asset as a 16-bit PCM WAV file (for listening and inspection).
#[cfg(test)]
pub fn write_wav(asset: &MusicAsset, path: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let data_len = (asset.samples.len() * 2) as u32;
    let block_align = asset.channels * 2;
    let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + data_len).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&asset.channels.to_le_bytes())?;
    out.write_all(&asset.sample_rate.to_le_bytes())?;
    out.write_all(&(asset.sample_rate * block_align as u32).to_le_bytes())?;
    out.write_all(&block_align.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&data_len.to_le_bytes())?;
    for s in asset.samples.iter() {
        out.write_all(&s.to_le_bytes())?;
    }
    out.flush()
}

// ---------------------------------------------------------------------------
// Playback
// ---------------------------------------------------------------------------

/// Music sits under the sound effects.
const MUSIC_GAIN: f32 = 0.42;
const FADE_IN_SECS: f32 = 4.0;

#[derive(Resource, Default)]
pub struct MusicState {
    rendering: Option<std::thread::JoinHandle<MusicAsset>>,
    handle: Option<Handle<MusicAsset>>,
    player: Option<Entity>,
    fade: f32,
}

#[derive(Component)]
pub struct MusicPlayer;

pub fn start_music_render(mut commands: Commands) {
    let rendering = std::thread::Builder::new()
        .name("kozmo-music".into())
        .spawn(|| render_theme(MUSIC_SAMPLE_RATE))
        .ok();
    commands.insert_resource(MusicState {
        rendering,
        ..default()
    });
}

pub fn drive_music(
    mut commands: Commands,
    mut state: ResMut<MusicState>,
    mut assets: ResMut<Assets<MusicAsset>>,
    runtime: Res<crate::plugins::GameRuntimeState>,
    time: Res<Time>,
    mut sinks: Query<&mut AudioSink, With<MusicPlayer>>,
) {
    if state.rendering.as_ref().is_some_and(|h| h.is_finished()) {
        if let Some(Ok(asset)) = state.rendering.take().map(|h| h.join()) {
            info!(
                "Arka plan müziği hazır: {:.0} sn döngü, {} Hz stereo",
                loop_secs(),
                asset.sample_rate
            );
            state.handle = Some(assets.add(asset));
        }
    }
    let wanted = runtime.audio_enabled && runtime.music_enabled;
    match (wanted, state.player) {
        (true, None) => {
            if let Some(handle) = state.handle.clone() {
                state.fade = 0.0;
                let entity = commands
                    .spawn((
                        MusicPlayer,
                        AudioPlayer(handle),
                        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
                    ))
                    .id();
                state.player = Some(entity);
            }
        }
        (false, Some(entity)) => {
            commands.entity(entity).despawn();
            state.player = None;
        }
        _ => {}
    }
    if state.player.is_some() {
        state.fade = (state.fade + time.delta_secs() / FADE_IN_SECS).min(1.0);
        let volume = runtime.audio_volume.clamp(0.0, 1.0) * MUSIC_GAIN * smoothstep(state.fade);
        for mut sink in &mut sinks {
            sink.set_volume(Volume::Linear(volume));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_is_clean_loud_enough_and_loops_without_a_seam() {
        // Low rate keeps the debug-build test fast; the maths is rate-independent.
        let asset = render_theme(8_000);
        let s = &asset.samples;
        assert_eq!(s.len(), (loop_secs() * 8_000.0) as usize * 2);
        let peak = s.iter().map(|v| v.unsigned_abs()).max().unwrap() as f32 / i16::MAX as f32;
        assert!(peak > 0.5 && peak <= 0.72, "peak {peak}");
        let rms = (s
            .iter()
            .map(|&v| (v as f32 / i16::MAX as f32).powi(2))
            .sum::<f32>()
            / s.len() as f32)
            .sqrt();
        assert!(rms > 0.05, "too quiet: rms {rms}");
        // The jump across the loop point is no larger than ordinary sample steps.
        let step = |a: i16, b: i16| (a as i32 - b as i32).unsigned_abs();
        let typical = s
            .chunks(2)
            .collect::<Vec<_>>()
            .windows(2)
            .map(|w| step(w[0][0], w[1][0]))
            .max()
            .unwrap();
        let seam = step(s[s.len() - 2], s[0]);
        assert!(seam <= typical, "seam {seam} > typical max step {typical}");
    }

    #[test]
    fn melody_is_deterministic_and_in_register() {
        let a = compose_melody();
        let b = compose_melody();
        assert_eq!(a.len(), b.len());
        assert!(a
            .iter()
            .zip(&b)
            .all(|(x, y)| x.midi == y.midi && x.start == y.start));
        assert!(a.iter().all(|n| (69.0..=88.0).contains(&n.midi)));
        assert!(a.iter().all(|n| n.start >= 0.0 && n.start < loop_secs()));
    }

    /// `KOZMO_MUSIC_WAV=/path/out.wav cargo test -p dominion-game --release music_export -- --ignored`
    #[test]
    #[ignore]
    fn music_export() {
        let path = std::env::var("KOZMO_MUSIC_WAV").unwrap_or_else(|_| "kozmo-muzik.wav".into());
        write_wav(
            &render_theme(MUSIC_SAMPLE_RATE),
            std::path::Path::new(&path),
        )
        .unwrap();
    }
}
