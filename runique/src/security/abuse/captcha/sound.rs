//! The puzzle for whoever can't see the image: four series of beeps to count.
//! Tones rather than a voice: the same sound serves every language.
use rand::RngExt;

const SAMPLE_RATE: u32 = 8_000;
const SERIES: usize = 4;
const MAX_BEEPS: u32 = 5;
const LOUDNESS: f64 = 0.6;
/// The noise under the beeps, against a program that only looks for silence.
const NOISE: f64 = 0.06;

pub(super) struct Sound {
    /// A mono WAV file, 16 bits.
    pub(super) wav: Vec<u8>,
    /// The number of beeps of each series, one digit each.
    pub(super) code: String,
}

impl Sound {
    pub(super) fn draw() -> Self {
        let mut rng = rand::rng();
        let counts: [u32; SERIES] = std::array::from_fn(|_| rng.random_range(1..=MAX_BEEPS));
        Self {
            wav: wav(&samples(&counts, &mut rng)),
            code: counts.iter().map(u32::to_string).collect(),
        }
    }
}

fn samples(counts: &[u32], rng: &mut impl RngExt) -> Vec<i16> {
    let mut wave = Vec::new();
    silence(&mut wave, 0.4);
    for count in counts {
        let pitch = rng.random_range(450.0..900.0);
        for _ in 0..*count {
            beep(&mut wave, pitch, rng.random_range(0.14..0.19));
            silence(&mut wave, rng.random_range(0.15..0.21));
        }
        silence(&mut wave, 1.1);
    }
    wave.into_iter()
        .map(|level: f64| {
            let noisy = level + rng.random_range(-NOISE..NOISE);
            (noisy * f64::from(i16::MAX)) as i16
        })
        .collect()
}

fn sample_count(seconds: f64) -> u32 {
    (seconds * f64::from(SAMPLE_RATE)) as u32
}

fn silence(wave: &mut Vec<f64>, seconds: f64) {
    wave.extend((0..sample_count(seconds)).map(|_| 0.0));
}

/// A tone that rises and falls over 10 ms: cut short, it would click.
fn beep(wave: &mut Vec<f64>, pitch: f64, seconds: f64) {
    let count = sample_count(seconds);
    let edge = f64::from(sample_count(0.01));
    wave.extend((0..count).map(|i| {
        let time = f64::from(i) / f64::from(SAMPLE_RATE);
        let fade = (f64::from(i.min(count - i)) / edge).min(1.0);
        (time * pitch * std::f64::consts::TAU).sin() * LOUDNESS * fade
    }));
}

fn wav(samples: &[i16]) -> Vec<u8> {
    let data_size = (samples.len() * 2) as u32;
    let mut file = Vec::with_capacity(samples.len() * 2 + 44);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data_size).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16_u32.to_le_bytes());
    // PCM, one channel.
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    file.extend_from_slice(&2_u16.to_le_bytes());
    file.extend_from_slice(&16_u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&data_size.to_le_bytes());
    file.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    file
}

#[cfg(test)]
#[path = "tests/sound.rs"]
mod tests;
