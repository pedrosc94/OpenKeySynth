//! Built-in public-domain arrangements, written in a compact beat-notation DSL.

use crate::model::{parse_pitch, Hand, Note, Song};

struct Arranger {
    bpm: f32,
    notes: Vec<Note>,
}

impl Arranger {
    fn new(bpm: f32) -> Self {
        Self {
            bpm,
            notes: Vec::new(),
        }
    }

    /// Append a sequence of (`"C4"`, beats) or (`"C4+E4+G4"`, beats) starting at `start_beat`.
    /// A pitch of `"r"` or `"-"` is a rest. Returns the next free beat.
    fn seq(&mut self, hand: Hand, start_beat: f32, items: &[(&str, f32)]) -> f32 {
        let beat = 60.0 / self.bpm;
        let mut b = start_beat;
        for (name, beats) in items {
            let start = b * beat;
            let dur = (*beats * beat * 0.94).max(0.06);
            if *name != "r" && *name != "-" {
                for part in name.split('+') {
                    if let Some(pitch) = parse_pitch(part) {
                        self.notes.push(Note {
                            pitch,
                            start,
                            duration: dur,
                            velocity: 92,
                            hand,
                            finger: None,
                            track: if hand == Hand::Left { 0 } else { 1 },
                        });
                    }
                }
            }
            b += beats;
        }
        b
    }

    /// Sequence that starts at `start_beat` and returns the end beat.
    fn run(&mut self, hand: Hand, start_beat: f32, items: &[(&str, f32)]) -> f32 {
        self.seq(hand, start_beat, items)
    }
}

fn song(
    id: &str,
    title: &str,
    composer: &str,
    category: &str,
    description: &str,
    difficulty: u8,
    bpm: f32,
    ts: (u8, u8),
    notes: Vec<Note>,
) -> Song {
    Song::new_builtin(
        id,
        title,
        composer,
        category,
        description,
        difficulty,
        bpm,
        ts.0,
        ts.1,
        notes,
    )
}

fn ode_to_joy() -> Song {
    let mut a = Arranger::new(112.0);
    let rh: [(&str, f32); 4] = [("E4", 1.0), ("E4", 1.0), ("F4", 1.0), ("G4", 1.0)];
    let rh2: [(&str, f32); 4] = [("G4", 1.0), ("F4", 1.0), ("E4", 1.0), ("D4", 1.0)];
    let rh3: [(&str, f32); 4] = [("C4", 1.0), ("C4", 1.0), ("D4", 1.0), ("E4", 1.0)];
    let mut b = 0.0;
    // A section (bars 1-8)
    b = a.run(Hand::Right, b, &rh);
    b = a.run(Hand::Right, b, &rh2);
    b = a.run(Hand::Right, b, &rh3);
    b = a.run(Hand::Right, b, &[("E4", 1.5), ("D4", 0.5), ("D4", 2.0)]);
    b = a.run(Hand::Right, b, &rh);
    b = a.run(Hand::Right, b, &rh2);
    b = a.run(Hand::Right, b, &rh3);
    b = a.run(Hand::Right, b, &[("D4", 1.5), ("C4", 0.5), ("C4", 2.0)]);
    // B section (bars 9-16)
    let b_rh1: [(&str, f32); 4] = [("D4", 1.0), ("D4", 1.0), ("E4", 1.0), ("C4", 1.0)];
    let b_rh2: [(&str, f32); 5] = [
        ("D4", 1.0),
        ("E4", 0.5),
        ("F4", 0.5),
        ("E4", 1.0),
        ("C4", 1.0),
    ];
    let b_rh3: [(&str, f32); 5] = [
        ("D4", 1.0),
        ("E4", 0.5),
        ("F4", 0.5),
        ("E4", 1.0),
        ("D4", 1.0),
    ];
    b = a.run(Hand::Right, b, &b_rh1);
    b = a.run(Hand::Right, b, &b_rh2);
    b = a.run(Hand::Right, b, &b_rh3);
    b = a.run(Hand::Right, b, &[("C4", 1.0), ("D4", 1.0), ("G3", 2.0)]);
    b = a.run(Hand::Right, b, &b_rh1);
    b = a.run(Hand::Right, b, &b_rh2);
    b = a.run(Hand::Right, b, &b_rh3);
    b = a.run(Hand::Right, b, &[("C4", 1.0), ("D4", 1.0), ("C4", 2.0)]);
    debug_assert!((b - 64.0).abs() < 0.01);

    let lh = [
        "C3+G3", "C3+G3", "C3+G3", "G2+D3", "C3+G3", "C3+G3", "C3+G3", "C3+G3",
        "G2+D3", "C3+G3", "G2+D3", "G2+D3", "G2+D3", "C3+G3", "G2+D3", "C3+G3",
    ];
    for (i, chord) in lh.iter().enumerate() {
        a.seq(Hand::Left, i as f32 * 4.0, &[(chord, 4.0)]);
    }

    song(
        "ode-to-joy",
        "Ode to Joy",
        "Ludwig van Beethoven",
        "Classical",
        "The famous theme from Symphony No. 9, arranged for both hands.",
        1,
        112.0,
        (4, 4),
        a.notes,
    )
}

fn twinkle() -> Song {
    let mut a = Arranger::new(104.0);
    let bars: [[(&str, f32); 4]; 12] = [
        [("C4", 1.0), ("C4", 1.0), ("G4", 1.0), ("G4", 1.0)],
        [("A4", 1.0), ("A4", 1.0), ("G4", 2.0), ("r", 0.0)],
        [("F4", 1.0), ("F4", 1.0), ("E4", 1.0), ("E4", 1.0)],
        [("D4", 1.0), ("D4", 1.0), ("C4", 2.0), ("r", 0.0)],
        [("G4", 1.0), ("G4", 1.0), ("F4", 1.0), ("F4", 1.0)],
        [("E4", 1.0), ("E4", 1.0), ("D4", 2.0), ("r", 0.0)],
        [("G4", 1.0), ("G4", 1.0), ("F4", 1.0), ("F4", 1.0)],
        [("E4", 1.0), ("E4", 1.0), ("D4", 2.0), ("r", 0.0)],
        [("C4", 1.0), ("C4", 1.0), ("G4", 1.0), ("G4", 1.0)],
        [("A4", 1.0), ("A4", 1.0), ("G4", 2.0), ("r", 0.0)],
        [("F4", 1.0), ("F4", 1.0), ("E4", 1.0), ("E4", 1.0)],
        [("D4", 1.0), ("D4", 1.0), ("C4", 2.0), ("r", 0.0)],
    ];
    for (i, bar) in bars.iter().enumerate() {
        a.run(Hand::Right, i as f32 * 4.0, bar);
    }
    let lh = [
        "C3+G3", "C3+G3", "F2+C3", "C3+G3", "G2+D3", "G2+D3", "G2+D3", "G2+D3",
        "C3+G3", "C3+G3", "F2+C3", "C3+G3",
    ];
    for (i, chord) in lh.iter().enumerate() {
        a.seq(Hand::Left, i as f32 * 4.0, &[(chord, 4.0)]);
    }
    song(
        "twinkle",
        "Twinkle, Twinkle, Little Star",
        "Traditional",
        "Traditional",
        "A first piano piece: melody in the right hand, simple chords in the left.",
        1,
        104.0,
        (4, 4),
        a.notes,
    )
}

fn mary_had_a_little_lamb() -> Song {
    let mut a = Arranger::new(104.0);
    let bars: [[(&str, f32); 4]; 8] = [
        [("E4", 1.0), ("D4", 1.0), ("C4", 1.0), ("D4", 1.0)],
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0)],
        [("D4", 1.0), ("D4", 1.0), ("D4", 2.0), ("r", 0.0)],
        [("E4", 1.0), ("G4", 1.0), ("G4", 2.0), ("r", 0.0)],
        [("E4", 1.0), ("D4", 1.0), ("C4", 1.0), ("D4", 1.0)],
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0)],
        [("D4", 1.0), ("D4", 1.0), ("E4", 1.0), ("D4", 1.0)],
        [("C4", 4.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
    ];
    for (i, bar) in bars.iter().enumerate() {
        a.run(Hand::Right, i as f32 * 4.0, bar);
    }
    let lh = [
        "C3+G3", "C3+G3", "G2+D3", "G2+D3", "C3+G3", "C3+G3", "G2+D3", "C3+G3",
    ];
    for (i, chord) in lh.iter().enumerate() {
        a.seq(Hand::Left, i as f32 * 4.0, &[(chord, 4.0)]);
    }
    song(
        "mary-lamb",
        "Mary Had a Little Lamb",
        "Traditional",
        "Traditional",
        "A gentle nursery-rhyme tune for absolute beginners.",
        1,
        104.0,
        (4, 4),
        a.notes,
    )
}

fn jingle_bells() -> Song {
    let mut a = Arranger::new(124.0);
    let bars: [[(&str, f32); 7]; 16] = [
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("G4", 1.0), ("C4", 1.5), ("D4", 0.5), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 4.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("F4", 1.0), ("F4", 1.0), ("F4", 1.5), ("F4", 0.5), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("F4", 1.0), ("E4", 1.0), ("E4", 1.0), ("E4", 0.5), ("E4", 0.5), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("D4", 1.0), ("D4", 1.0), ("E4", 1.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("D4", 2.0), ("G4", 2.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("E4", 1.0), ("E4", 2.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 1.0), ("G4", 1.0), ("C4", 1.5), ("D4", 0.5), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E4", 4.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("F4", 1.0), ("F4", 1.0), ("F4", 1.5), ("F4", 0.5), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("F4", 1.0), ("E4", 1.0), ("E4", 1.0), ("E4", 0.5), ("E4", 0.5), ("r", 0.0), ("r", 0.0)],
        [("G4", 1.0), ("G4", 1.0), ("F4", 1.0), ("D4", 1.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("C4", 4.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
    ];
    for (i, bar) in bars.iter().enumerate() {
        a.run(Hand::Right, i as f32 * 4.0, bar);
    }
    let lh = [
        "C3+G3", "C3+G3", "C3+G3", "C3+G3", "F2+C3", "C3+G3", "G2+D3", "G2+D3",
        "C3+G3", "C3+G3", "C3+G3", "C3+G3", "F2+C3", "C3+G3", "G2+D3", "C3+G3",
    ];
    for (i, chord) in lh.iter().enumerate() {
        a.seq(Hand::Left, i as f32 * 4.0, &[(chord, 4.0)]);
    }
    song(
        "jingle-bells",
        "Jingle Bells",
        "James Lord Pierpont",
        "Traditional",
        "The cheerful winter chorus, with a steady left-hand accompaniment.",
        1,
        124.0,
        (4, 4),
        a.notes,
    )
}

fn happy_birthday() -> Song {
    let mut a = Arranger::new(116.0);
    let b = a.run(
        Hand::Right,
        0.0,
        &[
            ("G4", 0.5), ("G4", 0.5), ("A4", 1.0), ("G4", 1.0), ("C5", 1.0), ("B4", 2.0),
            ("G4", 0.5), ("G4", 0.5), ("A4", 1.0), ("G4", 1.0), ("D5", 1.0), ("C5", 2.0),
            ("G4", 0.5), ("G4", 0.5), ("G5", 1.0), ("E5", 1.0), ("C5", 1.0), ("B4", 1.0), ("A4", 1.0),
            ("F5", 0.5), ("F5", 0.5), ("E5", 1.0), ("C5", 1.0), ("D5", 1.0), ("C5", 3.0),
        ],
    );
    debug_assert!(b > 24.0);
    let lh: &[(f32, &str, f32)] = &[
        (0.0, "C3+G3", 3.0),
        (3.0, "G2+D3", 1.5),
        (4.5, "C3+G3", 1.5),
        (6.0, "G2+D3", 3.0),
        (9.0, "C3+G3", 3.0),
        (12.0, "C3+G3", 3.0),
        (15.0, "F2+C3", 1.5),
        (16.5, "G2+D3", 1.5),
        (18.0, "G2+D3", 1.0),
        (19.0, "C3+G3", 2.0),
        (21.0, "F2+C3", 2.0),
        (23.0, "G2+D3", 1.0),
        (24.0, "C3+G3", 3.0),
    ];
    for (start, chord, dur) in lh {
        a.seq(Hand::Left, *start, &[(chord, *dur)]);
    }
    song(
        "happy-birthday",
        "Happy Birthday to You",
        "Patty & Mildred Hill",
        "Traditional",
        "The classic celebration song — great for a quick sight-read.",
        1,
        116.0,
        (4, 4),
        a.notes,
    )
}

fn minuet_in_g() -> Song {
    let mut a = Arranger::new(112.0);
    let section: [[(&str, f32); 6]; 8] = [
        [("D5", 1.0), ("G4", 0.5), ("A4", 0.5), ("B4", 0.5), ("C5", 0.5), ("r", 0.0)],
        [("D5", 1.0), ("G4", 1.0), ("G4", 1.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("E5", 1.0), ("C5", 0.5), ("D5", 0.5), ("E5", 0.5), ("F#5", 0.5), ("r", 0.0)],
        [("G5", 1.0), ("G4", 1.0), ("G4", 1.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
        [("C5", 1.0), ("D5", 0.5), ("C5", 0.5), ("B4", 0.5), ("A4", 0.5), ("r", 0.0)],
        [("B4", 1.0), ("C5", 0.5), ("B4", 0.5), ("A4", 0.5), ("G4", 0.5), ("r", 0.0)],
        [("F#4", 1.0), ("G4", 0.5), ("A4", 0.5), ("B4", 0.5), ("G4", 0.5), ("r", 0.0)],
        [("A4", 2.0), ("D4", 1.0), ("r", 0.0), ("r", 0.0), ("r", 0.0), ("r", 0.0)],
    ];
    let lh = [
        "G2+D3", "G2+D3", "C3+G3", "G2+D3", "C3+G3", "G2+D3", "D3+A3", "D3+A3",
    ];
    for repeat in 0..2 {
        let base = repeat as f32 * 24.0;
        for (i, bar) in section.iter().enumerate() {
            a.run(Hand::Right, base + i as f32 * 3.0, bar);
        }
        for (i, chord) in lh.iter().enumerate() {
            a.seq(Hand::Left, base + i as f32 * 3.0, &[(chord, 3.0)]);
        }
    }
    song(
        "minuet-in-g",
        "Minuet in G Major",
        "Christian Petzold (attr. J. S. Bach)",
        "Classical",
        "A graceful Baroque minuet with a singing right-hand melody.",
        2,
        112.0,
        (3, 4),
        a.notes,
    )
}

fn prelude_in_c() -> Song {
    let mut a = Arranger::new(72.0);
    let chords: [(&str, [&str; 8]); 12] = [
        ("C", ["C3", "E3", "G3", "C4", "E4", "G4", "C5", "E5"]),
        ("Am", ["A2", "C3", "E3", "A3", "C4", "E4", "A4", "C5"]),
        ("F", ["F2", "A2", "C3", "F3", "A3", "C4", "F4", "A4"]),
        ("G", ["G2", "B2", "D3", "G3", "B3", "D4", "G4", "B4"]),
        ("C", ["C3", "E3", "G3", "C4", "E4", "G4", "C5", "E5"]),
        ("Am", ["A2", "C3", "E3", "A3", "C4", "E4", "A4", "C5"]),
        ("Dm", ["D3", "F3", "A3", "D4", "F4", "A4", "D5", "F5"]),
        ("G7", ["G2", "B2", "D3", "G3", "B3", "D4", "F4", "G4"]),
        ("C", ["C3", "E3", "G3", "C4", "E4", "G4", "C5", "E5"]),
        ("F", ["F2", "A2", "C3", "F3", "A3", "C4", "F4", "A4"]),
        ("G", ["G2", "B2", "D3", "G3", "B3", "D4", "G4", "B4"]),
        ("C", ["C3", "E3", "G3", "C4", "E4", "G4", "C5", "E5"]),
    ];
    for (bar, (_, tones)) in chords.iter().enumerate() {
        let base = bar as f32 * 4.0;
        for half in 0..2 {
            let h = base + half as f32 * 2.0;
            for (i, tone) in tones.iter().take(4).enumerate() {
                a.seq(Hand::Left, h + i as f32 * 0.25, &[(tone, 0.22)]);
            }
            for (i, tone) in tones.iter().skip(4).enumerate() {
                a.seq(Hand::Right, h + 1.0 + i as f32 * 0.25, &[(tone, 0.22)]);
            }
        }
    }
    song(
        "prelude-in-c",
        "Prelude in C Major, BWV 846",
        "Johann Sebastian Bach",
        "Classical",
        "The beloved broken-chord prelude from The Well-Tempered Clavier.",
        3,
        72.0,
        (4, 4),
        a.notes,
    )
}

fn fur_elise() -> Song {
    let mut a = Arranger::new(150.0); // eighth-note beat, 3/8
    let motif: [(&str, f32); 6] = [
        ("E5", 0.5), ("D#5", 0.5), ("E5", 0.5), ("D#5", 0.5), ("E5", 0.5), ("B4", 0.5),
    ];
    let answer: [(&str, f32); 4] = [("D5", 0.5), ("C5", 0.5), ("A4", 1.5), ("r", 0.5)];
    let arp_u1: [(&str, f32); 6] = [
        ("C4", 0.5), ("E4", 0.5), ("A4", 0.5), ("B4", 0.5), ("E4", 0.5), ("G#4", 0.5),
    ];
    let arp_u2: [(&str, f32); 6] = [
        ("B4", 0.5), ("C5", 0.5), ("E4", 0.5), ("E5", 0.5), ("D#5", 0.5), ("E5", 0.5),
    ];
    let lh_a: [(&str, f32); 6] = [
        ("A2", 0.5), ("E3", 0.5), ("A3", 0.5), ("E3", 0.5), ("A3", 0.5), ("E3", 0.5),
    ];
    let lh_e: [(&str, f32); 6] = [
        ("E2", 0.5), ("E3", 0.5), ("G#3", 0.5), ("E3", 0.5), ("G#3", 0.5), ("E3", 0.5),
    ];
    for repeat in 0..2 {
        let base = repeat as f32 * 24.0;
        let mut b = base;
        b = a.run(Hand::Right, b, &motif);
        b = a.run(Hand::Right, b, &answer);
        b = a.run(Hand::Right, b, &motif);
        b = a.run(Hand::Right, b, &answer);
        b = a.run(Hand::Right, b, &arp_u1);
        b = a.run(Hand::Right, b, &arp_u2);
        b = a.run(Hand::Right, b, &motif);
        b = a.run(Hand::Right, b, &[("D5", 0.5), ("C5", 0.5), ("A4", 1.5), ("r", 0.5)]);
        debug_assert!((b - base - 24.0).abs() < 0.01);
        a.run(Hand::Left, base + 6.0, &lh_a);
        a.run(Hand::Left, base + 9.0, &lh_e);
        a.run(Hand::Left, base + 12.0, &lh_a);
        a.run(Hand::Left, base + 15.0, &lh_e);
        a.run(Hand::Left, base + 18.0, &lh_a);
        a.run(Hand::Left, base + 21.0, &lh_a);
    }
    song(
        "fur-elise",
        "Für Elise (Opening)",
        "Ludwig van Beethoven",
        "Classical",
        "The iconic A-minor bagatelle, simplified into a flowing two-hand study.",
        3,
        150.0,
        (3, 8),
        a.notes,
    )
}

fn canon_in_d() -> Song {
    let mut a = Arranger::new(78.0);
    let d = ["D3", "A3", "D4", "F#4", "A4", "F#4", "D4", "A3"];
    let chord_a = ["A2", "E3", "A3", "C#4", "E4", "C#4", "A3", "E3"];
    let bm = ["B2", "F#3", "B3", "D4", "F#4", "D4", "B3", "F#3"];
    let fsm = ["F#2", "C#3", "F#3", "A3", "C#4", "A3", "F#3", "C#3"];
    let g = ["G2", "D3", "G3", "B3", "D4", "B3", "G3", "D3"];
    let progression = [d, chord_a, bm, fsm, g, d, g, chord_a];
    for (bar, chord) in progression.iter().enumerate() {
        for (i, pitch) in chord.iter().enumerate() {
            a.seq(Hand::Left, bar as f32 * 4.0 + i as f32 * 0.5, &[(pitch, 0.46)]);
        }
    }
    // Second pass of the progression
    for (bar, chord) in progression.iter().enumerate() {
        for (i, pitch) in chord.iter().enumerate() {
            a.seq(
                Hand::Left,
                32.0 + bar as f32 * 4.0 + i as f32 * 0.5,
                &[(pitch, 0.46)],
            );
        }
    }
    // Final D major chord
    for (i, pitch) in ["D3", "A3", "D4", "F#4"].iter().enumerate() {
        a.seq(Hand::Left, 64.0 + i as f32 * 0.5, &[(pitch, 0.46)]);
    }
    for (i, pitch) in ["A4", "D5", "F#5", "A5"].iter().enumerate() {
        a.seq(Hand::Right, 64.0 + i as f32 * 0.5, &[(pitch, 1.8)]);
    }

    let rh_phrase1: [[(&str, f32); 2]; 8] = [
        [("F#5", 2.0), ("E5", 2.0)],
        [("D5", 2.0), ("C#5", 2.0)],
        [("B4", 2.0), ("A4", 2.0)],
        [("B4", 2.0), ("C#5", 2.0)],
        [("D5", 2.0), ("B4", 2.0)],
        [("A4", 2.0), ("B4", 2.0)],
        [("B4", 2.0), ("D5", 2.0)],
        [("C#5", 2.0), ("E5", 2.0)],
    ];
    for (bar, bar_notes) in rh_phrase1.iter().enumerate() {
        a.run(Hand::Right, bar as f32 * 4.0, bar_notes);
    }
    let rh_phrase2: [[(&str, f32); 2]; 8] = [
        [("F#5", 2.0), ("A5", 2.0)],
        [("E5", 2.0), ("C#5", 2.0)],
        [("D5", 2.0), ("B4", 2.0)],
        [("C#5", 2.0), ("A4", 2.0)],
        [("B4", 2.0), ("D5", 2.0)],
        [("A4", 2.0), ("F#4", 2.0)],
        [("G4", 2.0), ("B4", 2.0)],
        [("A4", 2.0), ("C#5", 2.0)],
    ];
    for (bar, bar_notes) in rh_phrase2.iter().enumerate() {
        a.run(Hand::Right, 32.0 + bar as f32 * 4.0, bar_notes);
    }
    song(
        "canon-in-d",
        "Canon in D (Excerpt)",
        "Johann Pachelbel",
        "Classical",
        "The timeless wedding canon: flowing left-hand arpeggios under a sweet melody.",
        2,
        78.0,
        (4, 4),
        a.notes,
    )
}

fn greensleeves() -> Song {
    let mut a = Arranger::new(150.0); // eighth-note beat, 6/8
    let melody: [(&str, f32); 31] = [
        ("A4", 1.0), ("C5", 2.0), ("D5", 1.0), ("E5", 2.0), ("F5", 1.0),
        ("E5", 2.0), ("D5", 1.0), ("B4", 2.0), ("G4", 1.0),
        ("A4", 2.0), ("B4", 1.0), ("C5", 2.0), ("A4", 1.0),
        ("A4", 2.0), ("G#4", 1.0), ("A4", 3.0),
        ("C5", 2.0), ("D5", 1.0), ("E5", 2.0), ("F5", 1.0),
        ("E5", 2.0), ("D5", 1.0), ("B4", 2.0), ("G4", 1.0),
        ("A4", 2.0), ("B4", 1.0), ("C5", 2.0), ("B4", 1.0),
        ("A4", 2.0), ("G#4", 1.0), ("A4", 3.0),
    ];
    a.run(Hand::Right, 0.0, &melody);
    let lh: &[(f32, &str, f32)] = &[
        (1.0, "A2+E3", 6.0),
        (7.0, "G2+D3", 6.0),
        (13.0, "A2+E3", 6.0),
        (19.0, "E2+B2", 6.0),
        (25.0, "A2+E3", 6.0),
        (31.0, "G2+D3", 6.0),
        (37.0, "A2+E3", 6.0),
        (43.0, "E2+B2", 6.0),
        (49.0, "A2+E3", 6.0),
    ];
    for (start, chord, dur) in lh {
        a.seq(Hand::Left, *start, &[(chord, *dur)]);
    }
    song(
        "greensleeves",
        "Greensleeves",
        "Traditional English",
        "Traditional",
        "A haunting old melody in 6/8 with long left-hand chords.",
        2,
        150.0,
        (6, 8),
        a.notes,
    )
}

fn moonlight_sonata() -> Song {
    let mut a = Arranger::new(160.0); // triplet-eighth beat, 4/4 (12 beats per bar)
    // (bass, arpeggio triad) per bar
    let bars: [(&str, [&str; 3]); 8] = [
        ("C#2", ["G#3", "C#4", "E4"]),
        ("C#2", ["G#3", "C#4", "E4"]),
        ("F#2", ["A3", "C#4", "F#4"]),
        ("F#2", ["A3", "C#4", "F#4"]),
        ("A2", ["A3", "C#4", "E4"]),
        ("A2", ["A3", "C#4", "E4"]),
        ("G#2", ["G#3", "C4", "D#4"]),
        ("C#2", ["G#3", "C#4", "E4"]),
    ];
    for (bar, (bass, arp)) in bars.iter().enumerate() {
        let base = bar as f32 * 12.0;
        a.seq(Hand::Left, base, &[(bass, 12.0)]);
        for i in 0..12 {
            a.seq(Hand::Right, base + i as f32, &[(arp[i % 3], 1.6)]);
        }
    }
    // Gentle top-line melody in the second half.
    let melody: &[(f32, &str, f32)] = &[
        (48.0, "C#5", 10.0),
        (60.0, "B4", 10.0),
        (72.0, "A4", 10.0),
        (84.0, "G#4", 10.0),
    ];
    for (start, pitch, dur) in melody {
        a.seq(Hand::Right, *start, &[(pitch, *dur)]);
    }
    song(
        "moonlight-sonata",
        "Moonlight Sonata (Opening)",
        "Ludwig van Beethoven",
        "Classical",
        "The famous triplet arpeggios of the first movement, Op. 27 No. 2.",
        3,
        160.0,
        (4, 4),
        a.notes,
    )
}

/// All built-in songs, in library order.
pub fn builtin_songs() -> Vec<Song> {
    vec![
        ode_to_joy(),
        twinkle(),
        mary_had_a_little_lamb(),
        jingle_bells(),
        happy_birthday(),
        minuet_in_g(),
        canon_in_d(),
        greensleeves(),
        prelude_in_c(),
        fur_elise(),
        moonlight_sonata(),
    ]
}
