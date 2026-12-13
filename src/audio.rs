//! Procedural sound effects, synthesized at startup (no audio files to ship).
//! Reuses the WAVsynth approach from snake2: square-wave tones + filtered
//! noise bursts for clicks, spins, and gunshots.

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

pub struct SoundBoard {
    click: Sound,
    spin: Sound,
    bang: Sound,
    dry_click: Sound,
    jam: Sound,
    heal: Sound,
    item: Sound,
    win: Sound,
    lose: Sound,
    chip: Sound,
    heartbeat: Sound,
    muted: bool,
}

const SAMPLE_RATE: u32 = 22050;

impl SoundBoard {
    pub async fn new() -> SoundBoard {
        SoundBoard {
            click: make_tone_seq(&[(880.0, 0.05)]).await,
            spin: make_noise_seq(&[(0.35, 0.5)]).await,
            bang: make_bang().await,
            dry_click: make_noise_seq(&[(0.05, 0.9)]).await,
            jam: make_tone_seq(&[(220.0, 0.09), (180.0, 0.12)]).await,
            heal: make_tone_seq(&[(523.0, 0.08), (784.0, 0.12)]).await,
            item: make_tone_seq(&[(659.0, 0.06), (988.0, 0.10)]).await,
            win: make_tone_seq(&[(523.0, 0.10), (659.0, 0.10), (784.0, 0.10), (1047.0, 0.20)]).await,
            lose: make_tone_seq(&[(392.0, 0.12), (330.0, 0.12), (262.0, 0.12), (196.0, 0.28)]).await,
            chip: make_tone_seq(&[(1568.0, 0.05), (2093.0, 0.07)]).await,
            heartbeat: make_tone_seq(&[(55.0, 0.10), (55.0, 0.08)]).await,
            muted: false,
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn play(&self, name: &str) {
        if self.muted {
            return;
        }
        let sound = match name {
            "click" => &self.click,
            "spin" => &self.spin,
            "bang" => &self.bang,
            "dry_click" => &self.dry_click,
            "jam" => &self.jam,
            "heal" => &self.heal,
            "item" => &self.item,
            "win" => &self.win,
            "lose" => &self.lose,
            "chip" => &self.chip,
            "heartbeat" => &self.heartbeat,
            _ => return,
        };
        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume: 0.45,
            },
        );
    }
}

fn tone(freq: f32, seconds: f32) -> Vec<u8> {
    let samples = (seconds * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(samples * 2);
    for i in 0..samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let phase = (t * freq).fract();
        let square = if phase < 0.5 { 1.0f32 } else { -1.0f32 };
        let frac = i as f32 / samples.max(1) as f32;
        let envelope = frac.min(1.0) * (1.0 - frac * 0.6);
        let sample = (square * envelope * 0.32 * i16::MAX as f32) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

fn noise(seconds: f32, gain: f32) -> Vec<u8> {
    let samples = (seconds * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(samples * 2);
    let mut state: u32 = 0x1234_5678;
    let mut lowpass: f32 = 0.0;
    for i in 0..samples {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let white = (state as i32 as f32 / i32::MAX as f32) - 0.5;
        lowpass += (white - lowpass) * 0.4;
        let frac = i as f32 / samples.max(1) as f32;
        let envelope = (1.0 - frac) * (0.4 + 0.6 * frac.min(1.0));
        let sample = (lowpass * envelope * gain * 2.0 * i16::MAX as f32) as i16;
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

async fn make_tone_seq(notes: &[(f32, f32)]) -> Sound {
    let mut pcm = Vec::new();
    for &(freq, secs) in notes {
        pcm.extend_from_slice(&tone(freq, secs));
    }
    make_sound(pcm).await
}

async fn make_noise_seq(notes: &[(f32, f32)]) -> Sound {
    let mut pcm = Vec::new();
    for &(secs, gain) in notes {
        pcm.extend_from_slice(&noise(secs, gain));
    }
    make_sound(pcm).await
}

async fn make_bang() -> Sound {
    // Short noise crack + low thump: concatenate noise burst then a low tone.
    let mut pcm = noise(0.18, 0.9);
    pcm.extend_from_slice(&tone(90.0, 0.22));
    make_sound(pcm).await
}

async fn make_sound(pcm: Vec<u8>) -> Sound {
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + pcm.len()) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(&pcm);
    load_sound_from_bytes(&wav)
        .await
        .expect("generated WAV should always load")
}
