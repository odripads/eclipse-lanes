// Short, deterministic synthesized cues embedded in memory as mono PCM.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
pub struct Audio {
    clips: Vec<Sound>,
    pub muted: bool,
}
impl Audio {
    pub async fn new() -> Self {
        let mut clips = Vec::new();
        for (freq, end, len, noise) in [
            (500., 890., 0.13, 0.),
            (230., 62., 0.16, 0.35),
            (300., 740., 0.36, 0.13),
            (660., 1320., 0.31, 0.),
            (180., 45., 0.85, 0.15),
            (392., 784., 1.2, 0.),
        ] {
            let n = (len * 22050.) as u32;
            let mut b = b"RIFF".to_vec();
            b.extend((36 + n * 2).to_le_bytes());
            b.extend(b"WAVEfmt ");
            for i in [16u32, 65537, 22050, 44100, 1048578] {
                b.extend(i.to_le_bytes())
            }
            b.extend(b"data");
            b.extend((n * 2).to_le_bytes());
            let mut phase = 0f32;
            let mut seed = 42u32;
            for i in 0..n {
                let t = i as f32 / n as f32;
                phase += std::f32::consts::TAU * (freq + (end - freq) * t) / 22050.;
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let v = phase.sin()
                    + 0.27 * (phase * 1.5).sin()
                    + noise * (seed as f32 / 2147483648. - 1.);
                b.extend(
                    ((v * (1. - t).powi(2) * (t * 60.).min(1.) * 11800.) as i16).to_le_bytes(),
                );
            }
            clips.push(load_sound_from_bytes(&b).await.unwrap());
        }
        Self {
            clips,
            muted: false,
        }
    }
    pub fn cue(&self, i: usize) {
        if !self.muted {
            play_sound(
                &self.clips[i],
                PlaySoundParams {
                    looped: false,
                    volume: if i == 1 { 0.22 } else { 0.52 },
                },
            )
        }
    }
}
