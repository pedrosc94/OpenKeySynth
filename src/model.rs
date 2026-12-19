//! Song / note data model shared by the library, importer, audio and gameplay.

use serde::{Deserialize, Serialize};

pub const LOWEST_PITCH: u8 = 21; // A0
pub const HIGHEST_PITCH: u8 = 108; // C8
pub const MIDDLE_C: u8 = 60;

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum Hand {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandFilter {
    Both,
    Left,
    Right,
}

impl Hand {
    pub fn label(self) -> &'static str {
        match self {
            Hand::Left => "Left hand",
            Hand::Right => "Right hand",
        }
    }
}

impl HandFilter {
    pub fn includes(self, hand: Hand) -> bool {
        match self {
            HandFilter::Both => true,
            HandFilter::Left => hand == Hand::Left,
            HandFilter::Right => hand == Hand::Right,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            HandFilter::Both => "Both hands",
            HandFilter::Left => "Left hand",
            HandFilter::Right => "Right hand",
        }
    }

    pub fn next(self) -> Self {
        match self {
            HandFilter::Both => HandFilter::Left,
            HandFilter::Left => HandFilter::Right,
            HandFilter::Right => HandFilter::Both,
        }
    }
}

 #[derive(Clone, Debug)]
 pub struct Note {
    pub pitch: u8,
    pub start: f32,
    pub duration: f32,
    pub velocity: u8,
    pub hand: Hand,
    pub finger: Option<u8>,
    #[allow(dead_code)]
    pub track: u8,
}

impl Note {
    pub fn end(&self) -> f32 {
        self.start + self.duration
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SongOrigin {
    Builtin,
    Imported { path: String },
}

#[derive(Clone, Debug)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub composer: String,
    pub category: String,
    pub description: String,
    /// 1 (beginner) .. 5 (expert)
    pub difficulty: u8,
    pub bpm: f32,
    pub time_sig_num: u8,
    #[allow(dead_code)]
    pub time_sig_den: u8,
    pub notes: Vec<Note>,
    pub duration: f32,
    pub origin: SongOrigin,
}

impl Song {
    pub fn new_builtin(
        id: &str,
        title: &str,
        composer: &str,
        category: &str,
        description: &str,
        difficulty: u8,
        bpm: f32,
        time_sig_num: u8,
        time_sig_den: u8,
        mut notes: Vec<Note>,
    ) -> Self {
        notes.sort_by(|a, b| {
            a.start
                .partial_cmp(&b.start)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.pitch.cmp(&b.pitch))
        });
        notes.retain(|n| n.duration > 0.01);
        assign_fingers(&mut notes);
        let duration = notes
            .iter()
            .map(Note::end)
            .fold(0.0f32, f32::max)
            .max(1.0)
            + 1.6;
        Song {
            id: id.to_string(),
            title: title.to_string(),
            composer: composer.to_string(),
            category: category.to_string(),
            description: description.to_string(),
            difficulty: difficulty.clamp(1, 5),
            bpm,
            time_sig_num,
            time_sig_den,
            notes,
            duration,
            origin: SongOrigin::Builtin,
        }
    }

    pub fn is_builtin(&self) -> bool {
        matches!(self.origin, SongOrigin::Builtin)
    }

    pub fn difficulty_label(&self) -> &'static str {
        match self.difficulty {
            1 => "Beginner",
            2 => "Easy",
            3 => "Intermediate",
            4 => "Advanced",
            _ => "Expert",
        }
    }

    pub fn beat_len(&self) -> f32 {
        60.0 / self.bpm.max(20.0)
    }

    /// Color seed derived from the song id.
    pub fn color_seed(&self) -> u64 {
        let mut hash: u64 = 1469598103934665603;
        for b in self.id.bytes() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(1099511628211);
        }
        hash
    }
}

pub fn note_name(pitch: u8) -> String {
    let idx = (pitch % 12) as usize;
    let octave = (pitch as i32 / 12) - 1;
    format!("{}{}", NOTE_NAMES[idx], octave)
}

pub fn note_letter(pitch: u8) -> &'static str {
    NOTE_NAMES[(pitch % 12) as usize]
}

pub fn is_black_key(pitch: u8) -> bool {
    matches!(pitch % 12, 1 | 3 | 6 | 8 | 10)
}

/// Rough piano fingering: 1 = thumb .. 5 = little finger.
/// Groups simultaneous notes into chords and spreads fingers across them; single notes
/// follow a smoothed hand position and a mirror rule for the left hand.
pub fn assign_fingers(notes: &mut [Note]) {
    for hand in [Hand::Left, Hand::Right] {
        let mut indices: Vec<usize> = notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.hand == hand)
            .map(|(i, _)| i)
            .collect();
        indices.sort_by(|&a, &b| {
            notes[a]
                .start
                .partial_cmp(&notes[b].start)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(notes[a].pitch.cmp(&notes[b].pitch))
        });

        let mut hand_pos: Option<f32> = None;
        let mut i = 0;
        while i < indices.len() {
            let onset = notes[indices[i]].start;
            let mut j = i + 1;
            while j < indices.len() && notes[indices[j]].start - onset < 0.045 {
                j += 1;
            }
            let mut cluster: Vec<usize> = indices[i..j].to_vec();
            cluster.sort_by_key(|&k| notes[k].pitch);
            let center = cluster.iter().map(|&k| notes[k].pitch as f32).sum::<f32>()
                / cluster.len() as f32;

            let pos = match hand_pos {
                None => center,
                Some(p) if (center - p).abs() > 5.5 => center,
                Some(p) => p + (center - p) * 0.35,
            };
            hand_pos = Some(pos);

            let n = cluster.len();
            for (rank, &k) in cluster.iter().enumerate() {
                let pitch = notes[k].pitch as f32;
                let finger = if n == 1 {
                    match hand {
                        Hand::Right => 3.0 + (pitch - pos) * 0.55,
                        Hand::Left => 3.0 - (pitch - pos) * 0.55,
                    }
                } else {
                    let t = rank as f32 / (n - 1) as f32;
                    match hand {
                        Hand::Right => 1.0 + 4.0 * t,
                        Hand::Left => 5.0 - 4.0 * t,
                    }
                };
                notes[k].finger = Some(finger.round().clamp(1.0, 5.0) as u8);
            }
            i = j;
        }
    }
}

/// Parse scientific pitch notation ("C4", "F#5", "Bb3") to a MIDI pitch.
pub fn parse_pitch(s: &str) -> Option<u8> {
    let s = s.trim();
    let mut chars = s.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let mut semi = match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let mut rest: String = chars.collect();
    if rest.starts_with('#') {
        semi += 1;
        rest.remove(0);
    } else if rest.starts_with('b') {
        semi -= 1;
        rest.remove(0);
    }
    let octave: i32 = rest.parse().ok()?;
    let pitch = (octave + 1) * 12 + semi;
    if (0..=127).contains(&pitch) {
        Some(pitch as u8)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_parsing_and_names() {
        assert_eq!(parse_pitch("C4"), Some(60));
        assert_eq!(parse_pitch("A0"), Some(21));
        assert_eq!(parse_pitch("C8"), Some(108));
        assert_eq!(parse_pitch("F#5"), Some(78));
        assert_eq!(parse_pitch("Bb3"), Some(58));
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(61), "C#4");
        assert_eq!(note_name(21), "A0");
        assert!(is_black_key(61));
        assert!(!is_black_key(60));
    }

    #[test]
    fn chords_get_distinct_fingers() {
        let mut notes = vec![
            Note { pitch: 60, start: 0.0, duration: 1.0, velocity: 90, hand: Hand::Right, finger: None, track: 0 },
            Note { pitch: 64, start: 0.0, duration: 1.0, velocity: 90, hand: Hand::Right, finger: None, track: 0 },
            Note { pitch: 67, start: 0.0, duration: 1.0, velocity: 90, hand: Hand::Right, finger: None, track: 0 },
        ];
        assign_fingers(&mut notes);
        let fingers: Vec<u8> = notes.iter().map(|n| n.finger.unwrap()).collect();
        assert_eq!(fingers, vec![1, 3, 5]);
    }
}
