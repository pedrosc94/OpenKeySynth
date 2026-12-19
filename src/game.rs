//! Gameplay state machine: watch / practice / performance, judging, scoring, loops.

use crate::model::{Hand, HandFilter, Note, Song, HIGHEST_PITCH, LOWEST_PITCH};

pub const STATUS_PENDING: u8 = 0;
pub const STATUS_HIT: u8 = 1;
pub const STATUS_MISSED: u8 = 2;
pub const STATUS_AUTO: u8 = 3;

pub const EARLY_WINDOW: f32 = 0.16;
pub const LATE_WINDOW: f32 = 0.18;
pub const PERFECT_WINDOW: f32 = 0.04;
pub const GOOD_WINDOW: f32 = 0.085;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayMode {
    Watch,
    Practice,
    Performance,
}

impl PlayMode {
    pub fn label(self) -> &'static str {
        match self {
            PlayMode::Watch => "Watch & Listen",
            PlayMode::Practice => "Practice",
            PlayMode::Performance => "Play a Song",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PlayMode::Watch => "Watch",
            PlayMode::Practice => "Practice",
            PlayMode::Performance => "Performance",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            PlayMode::Watch => "Sit back and watch the notes fall as the song plays itself.",
            PlayMode::Practice => "The song waits for you. Keys glow until you play them.",
            PlayMode::Performance => "Keep the beat, hit every note and chase a high score.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judge {
    Perfect,
    Good,
    Ok,
    Miss,
    Wrong,
}

impl Judge {
    pub fn index(self) -> usize {
        match self {
            Judge::Perfect => 0,
            Judge::Good => 1,
            Judge::Ok => 2,
            Judge::Miss => 3,
            Judge::Wrong => 4,
        }
    }

    pub fn points(self) -> u32 {
        match self {
            Judge::Perfect => 100,
            Judge::Good => 75,
            Judge::Ok => 45,
            Judge::Miss | Judge::Wrong => 0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Judge::Perfect => "Perfect",
            Judge::Good => "Good",
            Judge::Ok => "OK",
            Judge::Miss => "Miss",
            Judge::Wrong => "Wrong note",
        }
    }
}

pub fn timing_judge(abs_delta: f32) -> Judge {
    if abs_delta <= PERFECT_WINDOW {
        Judge::Perfect
    } else if abs_delta <= GOOD_WINDOW {
        Judge::Good
    } else {
        Judge::Ok
    }
}

pub fn stars_for_accuracy(accuracy: f32) -> u8 {
    if accuracy >= 0.95 {
        3
    } else if accuracy >= 0.85 {
        2
    } else if accuracy >= 0.65 {
        1
    } else {
        0
    }
}

#[derive(Clone, Debug)]
pub struct Feedback {
    pub judge: Judge,
    pub pitch: u8,
    /// Seconds since spawned; animation fades out by 0.9s.
    pub age: f32,
}

#[derive(Clone, Debug)]
pub enum GameEvent {
    PlayAuto {
        pitch: u8,
        velocity: u8,
        /// Real-time seconds to hold before release.
        duration: f32,
        hand: Hand,
    },
}

#[derive(Clone, Debug)]
pub struct ResultSummary {
    pub mode: PlayMode,
    pub hand: HandFilter,
    pub speed: f32,
    pub score: u32,
    pub accuracy: f32,
    pub stars: u8,
    pub max_combo: u32,
    pub hits: u32,
    pub counts: [u32; 5],
    pub scored_total: u32,
    pub new_best: bool,
    pub improved_stars: bool,
    pub previous_best: u32,
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub song_idx: usize,
    pub mode: PlayMode,
    pub hand: HandFilter,
    pub speed: f32,
    pub lead_in: f32,
    pub position: f32,
    /// One status byte per song note (STATUS_*).
    pub status: Vec<u8>,
    /// Which piano pitches are playable on the user's current input (computer keyboard
    /// range / bound slots). Notes outside it auto-play like the excluded hand.
    pub playable: [bool; 88],
    pub auto_cursor: usize,
    pub miss_cursor: usize,
    pub judged: u32,
    pub hits: u32,
    pub earned: u32,
    pub max_points: u32,
    pub scored_total: u32,
    pub combo: u32,
    pub max_combo: u32,
    /// [Perfect, Good, OK, Miss, Wrong]
    pub counts: [u32; 5],
    pub practice_blocked: bool,
    pub loop_a: Option<f32>,
    pub loop_b: Option<f32>,
    pub loop_on: bool,
    pub feedback: Vec<Feedback>,
    pub wrong_flash: f32,
    pub finished: bool,
}

impl PlayerState {
    pub fn new(
        song: &Song,
        song_idx: usize,
        mode: PlayMode,
        hand: HandFilter,
        speed: f32,
        lead_in: f32,
    ) -> Self {
        let mut state = Self {
            song_idx,
            mode,
            hand,
            speed: speed.clamp(0.25, 2.0),
            lead_in: lead_in.max(0.0),
            position: -lead_in,
            status: vec![STATUS_PENDING; song.notes.len()],
            playable: [true; 88],
            auto_cursor: 0,
            miss_cursor: 0,
            judged: 0,
            hits: 0,
            earned: 0,
            max_points: 0,
            scored_total: 0,
            combo: 0,
            max_combo: 0,
            counts: [0; 5],
            practice_blocked: false,
            loop_a: None,
            loop_b: None,
            loop_on: false,
            feedback: Vec::new(),
            wrong_flash: 0.0,
            finished: false,
        };
        state.reset(song);
        state
    }

    pub fn reconfigure(&mut self, song: &Song, mode: PlayMode, hand: HandFilter, speed: f32, lead_in: f32) {
        self.mode = mode;
        self.hand = hand;
        self.speed = speed.clamp(0.25, 2.0);
        self.lead_in = lead_in.max(0.0);
        self.reset(song);
    }

    /// Reset playback to the start (loop region is preserved).
    pub fn reset(&mut self, song: &Song) {
        self.status.clear();
        self.status.resize(song.notes.len(), STATUS_PENDING);
        self.position = -self.lead_in;
        self.auto_cursor = 0;
        self.miss_cursor = 0;
        self.judged = 0;
        self.hits = 0;
        self.earned = 0;
        self.combo = 0;
        self.max_combo = 0;
        self.counts = [0; 5];
        self.practice_blocked = false;
        self.feedback.clear();
        self.wrong_flash = 0.0;
        self.finished = false;
        self.recompute_scored_total(song);
    }

    pub fn is_playable_pitch(&self, pitch: u8) -> bool {
        if !(LOWEST_PITCH..=HIGHEST_PITCH).contains(&pitch) {
            return false;
        }
        self.playable[(pitch - LOWEST_PITCH) as usize]
    }

    /// True when pressing `note` is the user's responsibility: its hand is being
    /// practised and its pitch is inside the current playable input range.
    pub fn note_is_user_played(&self, note: &Note) -> bool {
        self.hand.includes(note.hand) && self.is_playable_pitch(note.pitch)
    }

    /// True when a falling note should render dimmed as background/auto-play.
    /// Watch keeps the selected hand bright even though the app plays everything.
    pub fn note_is_background(&self, note: &Note) -> bool {
        match self.mode {
            PlayMode::Watch => !self.hand.includes(note.hand),
            PlayMode::Practice | PlayMode::Performance => !self.note_is_user_played(note),
        }
    }

    fn recompute_scored_total(&mut self, song: &Song) {
        self.scored_total = song
            .notes
            .iter()
            .enumerate()
            .filter(|(i, n)| {
                self.note_is_user_played(n)
                    || matches!(
                        self.status.get(*i).copied(),
                        Some(STATUS_HIT) | Some(STATUS_MISSED)
                    )
            })
            .count() as u32;
        self.max_points = self.scored_total * Judge::Perfect.points();
    }

    /// Update which pitches the user can play (for example after moving the computer
    /// keyboard range). Notes that became unplayable stop counting toward the score
    /// and no longer block Practice.
    pub fn set_playable(&mut self, song: &Song, playable: [bool; 88]) {
        if self.playable == playable {
            return;
        }
        self.playable = playable;
        for (i, note) in song.notes.iter().enumerate() {
            if self.status[i] == STATUS_PENDING
                && !self.note_is_user_played(note)
                && note.start < self.position - 0.0005
            {
                self.status[i] = STATUS_AUTO;
            }
        }
        self.recompute_scored_total(song);
        self.practice_blocked = self.mode == PlayMode::Practice
            && self
                .next_pending_included(song)
                .is_some_and(|t| t <= self.position + 0.0005);
    }

    pub fn hits_and_misses(&self) -> u32 {
        self.counts[Judge::Perfect.index()]
            + self.counts[Judge::Good.index()]
            + self.counts[Judge::Ok.index()]
            + self.counts[Judge::Miss.index()]
    }

    pub fn accuracy(&self) -> f32 {
        match self.mode {
            PlayMode::Watch => 1.0,
            PlayMode::Performance => {
                // Accuracy over judged notes so far (equals earned / max points at song end).
                if self.judged == 0 {
                    1.0
                } else {
                    let possible = self.judged as f32 * Judge::Perfect.points() as f32;
                    (self.earned as f32 / possible).clamp(0.0, 1.0)
                }
            }
            PlayMode::Practice => {
                let hits = self.hits as f32;
                let wrong = self.counts[Judge::Wrong.index()] as f32;
                let missed = self.counts[Judge::Miss.index()] as f32;
                let denom = hits + wrong + missed;
                if denom <= 0.0 {
                    1.0
                } else {
                    (hits / denom).clamp(0.0, 1.0)
                }
            }
        }
    }

    pub fn stars(&self) -> u8 {
        match self.mode {
            PlayMode::Performance => stars_for_accuracy(self.accuracy()),
            PlayMode::Practice => 0,
            PlayMode::Watch => 0,
        }
    }

    /// Progress 0..=1 over scored notes (performance/practice) or over time (watch).
    pub fn progress(&self, song: &Song) -> f32 {
        match self.mode {
            PlayMode::Watch => (self.position / song.duration.max(0.1)).clamp(0.0, 1.0),
            _ => {
                if self.scored_total == 0 {
                    0.0
                } else {
                    ((self.hits_and_misses() as f32) / self.scored_total as f32).clamp(0.0, 1.0)
                }
            }
        }
    }

    /// Earliest pending note the user has to play.
    fn next_pending_included(&self, song: &Song) -> Option<f32> {
        for (i, note) in song.notes.iter().enumerate() {
            if self.note_is_user_played(note) && self.status[i] == STATUS_PENDING {
                return Some(note.start);
            }
        }
        None
    }

    fn should_auto(&self, note: &Note) -> bool {
        match self.mode {
            // Watch & Listen always lets the computer play everything; a single selected
            // hand stays bright while the other dims to the background.
            PlayMode::Watch => true,
            // Practice / Performance auto-play the other hand and any note outside
            // the current playable keyboard range.
            PlayMode::Practice | PlayMode::Performance => !self.note_is_user_played(note),
        }
    }

    /// True when `pitch` belongs to the auto-played (background) hand around the given
    /// timing window, so pressing it is free play instead of a wrong note. A pending note
    /// in the hand you are practising always takes priority.
    fn excluded_hand_owns_pitch(&self, song: &Song, pitch: u8, lo_time: f32, hi_time: f32) -> bool {
        if self.hand == HandFilter::Both {
            return false;
        }
        let lo = song.notes.partition_point(|n| n.start < lo_time);
        let hi = song.notes.partition_point(|n| n.start <= hi_time);
        let mut other = false;
        for i in lo..hi {
            let note = &song.notes[i];
            if note.pitch != pitch
                || self.status[i] == STATUS_HIT
                || self.status[i] == STATUS_MISSED
            {
                continue;
            }
            if self.note_is_user_played(note) {
                if self.status[i] == STATUS_PENDING {
                    return false;
                }
            } else {
                other = true;
            }
        }
        other
    }

    fn active_loop(&self) -> Option<(f32, f32)> {
        if self.mode == PlayMode::Performance || !self.loop_on {
            return None;
        }
        match (self.loop_a, self.loop_b) {
            (Some(a), Some(b)) if b > a + 0.2 => Some((a, b)),
            _ => None,
        }
    }

    /// Advance the clock and internal note state. Returns audio events for auto-played notes.
    pub fn advance(&mut self, song: &Song, dt: f32) -> Vec<GameEvent> {
        let mut events = Vec::new();
        if self.finished {
            return events;
        }
        let dt = dt.clamp(0.0, 0.08);
        let step = dt * self.speed;
        let loop_region = self.active_loop();

        // Reached (or already past) the loop end — for example right after pressing Ctrl+2.
        // In Practice, a note starting exactly at the loop end is played before wrapping.
        if let Some((a, b)) = loop_region
            && self.position >= b - 0.0005
        {
            let pending_at_end = self.mode == PlayMode::Practice
                && self
                    .next_pending_included(song)
                    .is_some_and(|t| t <= b + 0.0005);
            if !pending_at_end {
                self.wrap_loop(song, a, b);
                return events;
            }
        }

        match self.mode {
            PlayMode::Watch => {
                let mut want = self.position + step;
                if let Some((a, b)) = loop_region
                    && self.position < b
                    && want >= b
                {
                    self.position = b;
                    self.process_auto(song, &mut events);
                    self.wrap_loop(song, a, b);
                    return events;
                }
                want = want.min(song.duration);
                self.position = want;
                self.process_auto(song, &mut events);
                if self.position >= song.duration {
                    self.finished = true;
                }
            }
            PlayMode::Performance => {
                self.position = (self.position + step).min(song.duration);
                self.process_auto(song, &mut events);
                self.process_misses(song);
                if self.position >= song.duration {
                    self.finished = true;
                }
            }
            PlayMode::Practice => {
                if self.practice_blocked {
                    // Frozen on a note onset; still allow auto notes at/before this point.
                    self.process_auto(song, &mut events);
                    return events;
                }
                let mut want = self.position + step;
                if let Some((a, b)) = loop_region
                    && self.position < b
                    && want >= b
                {
                    match self.next_pending_included(song) {
                        // A pending note at/before the loop end must be played before wrapping.
                        Some(t) if t <= b + 0.0005 => want = want.min(t),
                        _ => {
                            self.position = b;
                            self.process_auto(song, &mut events);
                            self.wrap_loop(song, a, b);
                            return events;
                        }
                    }
                }
                if let Some(t) = self.next_pending_included(song) {
                    want = want.min(t);
                }
                self.position = want.min(song.duration);
                self.process_auto(song, &mut events);
                self.practice_blocked = self
                    .next_pending_included(song)
                    .is_some_and(|t| t <= self.position + 0.0005);
                if self.position >= song.duration {
                    self.finished = true;
                }
            }
        }
        events
    }

    fn process_auto(&mut self, song: &Song, events: &mut Vec<GameEvent>) {
        while self.auto_cursor < song.notes.len()
            && song.notes[self.auto_cursor].start <= self.position + 0.0005
        {
            let i = self.auto_cursor;
            self.auto_cursor += 1;
            let note = &song.notes[i];
            if self.status[i] == STATUS_PENDING && self.should_auto(note) {
                let duration = (note.duration / self.speed.max(0.1)).max(0.06);
                events.push(GameEvent::PlayAuto {
                    pitch: note.pitch,
                    velocity: note.velocity,
                    duration,
                    hand: note.hand,
                });
                self.status[i] = STATUS_AUTO;
            }
        }
    }

    fn process_misses(&mut self, song: &Song) {
        while self.miss_cursor < song.notes.len()
            && song.notes[self.miss_cursor].start < self.position - LATE_WINDOW
        {
            let i = self.miss_cursor;
            self.miss_cursor += 1;
            let note = &song.notes[i];
            if self.note_is_user_played(note) && self.status[i] == STATUS_PENDING {
                self.status[i] = STATUS_MISSED;
                self.judged += 1;
                self.counts[Judge::Miss.index()] += 1;
                self.combo = 0;
                self.wrong_flash = 0.3;
                self.feedback.push(Feedback {
                    judge: Judge::Miss,
                    pitch: note.pitch,
                    age: 0.0,
                });
            }
        }
    }

    fn wrap_loop(&mut self, song: &Song, a: f32, b: f32) {
        let start_idx = song.notes.partition_point(|n| n.start < a - 0.0005);
        let end_idx = song.notes.partition_point(|n| n.start < b - 0.0005);
        for status in &mut self.status[start_idx..end_idx] {
            *status = STATUS_PENDING;
        }
        self.auto_cursor = start_idx;
        self.miss_cursor = start_idx;
        self.position = a;
        self.practice_blocked = false;
        self.feedback.clear();
    }

    /// Register a key press at the current position. Returns the judgment, if the mode scores.
    /// In Watch mode (and when not playing), this is free play and returns `None`.
    pub fn press(&mut self, song: &Song, pitch: u8, _velocity: u8) -> Option<Judge> {
        if self.finished {
            return None;
        }
        match self.mode {
            PlayMode::Watch => None,
            PlayMode::Practice => {
                if !self.is_playable_pitch(pitch) {
                    return None;
                }
                if self.excluded_hand_owns_pitch(
                    song,
                    pitch,
                    self.position - 0.06,
                    self.position + 0.06,
                ) {
                    return None;
                }
                let lo = song.notes.partition_point(|n| n.start < self.position - 0.06);
                let hi = song.notes.partition_point(|n| n.start <= self.position + 0.06);
                let found = (lo..hi).find(|&i| {
                    self.status[i] == STATUS_PENDING
                        && self.note_is_user_played(&song.notes[i])
                        && song.notes[i].pitch == pitch
                });
                if let Some(i) = found {
                    self.status[i] = STATUS_HIT;
                    self.judged += 1;
                    self.hits += 1;
                    self.earned += Judge::Perfect.points();
                    self.counts[Judge::Perfect.index()] += 1;
                    self.combo += 1;
                    self.max_combo = self.max_combo.max(self.combo);
                    self.feedback.push(Feedback {
                        judge: Judge::Perfect,
                        pitch,
                        age: 0.0,
                    });
                    self.practice_blocked = self
                        .next_pending_included(song)
                        .is_some_and(|t| t <= self.position + 0.0005);
                    Some(Judge::Perfect)
                } else {
                    self.counts[Judge::Wrong.index()] += 1;
                    self.combo = 0;
                    self.wrong_flash = 0.3;
                    self.feedback.push(Feedback {
                        judge: Judge::Wrong,
                        pitch,
                        age: 0.0,
                    });
                    Some(Judge::Wrong)
                }
            }
            PlayMode::Performance => {
                if !self.is_playable_pitch(pitch) {
                    return None;
                }
                if self.excluded_hand_owns_pitch(
                    song,
                    pitch,
                    self.position - LATE_WINDOW,
                    self.position + EARLY_WINDOW,
                ) {
                    return None;
                }
                let lo = song.notes.partition_point(|n| n.start < self.position - LATE_WINDOW);
                let hi = song.notes.partition_point(|n| n.start <= self.position + EARLY_WINDOW);
                let mut best: Option<(usize, f32)> = None;
                for i in lo..hi {
                    if self.status[i] == STATUS_PENDING
                        && self.note_is_user_played(&song.notes[i])
                        && song.notes[i].pitch == pitch
                    {
                        let delta = (song.notes[i].start - self.position).abs();
                        if best.is_none_or(|(_, best_delta)| delta < best_delta) {
                            best = Some((i, delta));
                        }
                    }
                }
                if let Some((i, delta)) = best {
                    let judge = timing_judge(delta);
                    self.status[i] = STATUS_HIT;
                    self.judged += 1;
                    self.hits += 1;
                    self.earned += judge.points();
                    self.counts[judge.index()] += 1;
                    self.combo += 1;
                    self.max_combo = self.max_combo.max(self.combo);
                    self.feedback.push(Feedback {
                        judge,
                        pitch,
                        age: 0.0,
                    });
                    Some(judge)
                } else {
                    self.counts[Judge::Wrong.index()] += 1;
                    self.combo = 0;
                    self.earned = self.earned.saturating_sub(10);
                    self.wrong_flash = 0.3;
                    self.feedback.push(Feedback {
                        judge: Judge::Wrong,
                        pitch,
                        age: 0.0,
                    });
                    Some(Judge::Wrong)
                }
            }
        }
    }

    /// Practice only: skip the note(s) the song is waiting on.
    pub fn skip_practice(&mut self, song: &Song) -> bool {
        if self.mode != PlayMode::Practice || !self.practice_blocked {
            return false;
        }
        let hi = song.notes.partition_point(|n| n.start <= self.position + 0.02);
        let lo = song.notes.partition_point(|n| n.start < self.position - 0.06);
        let mut skipped = false;
        for i in lo..hi {
            if self.status[i] == STATUS_PENDING && self.note_is_user_played(&song.notes[i]) {
                self.status[i] = STATUS_MISSED;
                self.judged += 1;
                self.counts[Judge::Miss.index()] += 1;
                self.combo = 0;
                self.feedback.push(Feedback {
                    judge: Judge::Miss,
                    pitch: song.notes[i].pitch,
                    age: 0.0,
                });
                skipped = true;
            }
        }
        self.practice_blocked = false;
        skipped
    }

    /// Seek in Watch mode only (also works while paused).
    pub fn seek_watch(&mut self, song: &Song, pos: f32) {
        if self.mode != PlayMode::Watch {
            return;
        }
        let pos = pos.clamp(0.0, (song.duration - 0.05).max(0.0));
        self.position = pos;
        for (i, note) in song.notes.iter().enumerate() {
            self.status[i] = if note.start < pos {
                STATUS_AUTO
            } else {
                STATUS_PENDING
            };
        }
        self.auto_cursor = song.notes.partition_point(|n| n.start < pos);
        self.finished = false;
    }

    /// Set loop start at the current position. Returns a status message for the UI toast.
    pub fn set_loop_a(&mut self, song: &Song) -> String {
        let pos = self.position.clamp(0.0, (song.duration - 0.6).max(0.0));
        self.loop_a = Some(pos);
        if let Some(b) = self.loop_b
            && b <= pos + 0.4
        {
            self.loop_b = None;
            self.loop_on = false;
        }
        format!("Loop start set at {}", format_time_short(pos))
    }

    pub fn set_loop_b(&mut self, song: &Song) -> String {
        let pos = self.position.clamp(0.0, (song.duration - 0.2).max(0.0));
        let a = self.loop_a.unwrap_or(0.0);
        if pos <= a + 0.4 {
            return "Move past the loop start before setting the end".to_string();
        }
        self.loop_a = Some(a);
        self.loop_b = Some(pos);
        self.loop_on = true;
        format!(
            "Looping {} – {}",
            format_time_short(a),
            format_time_short(pos)
        )
    }

    pub fn clear_loop(&mut self) {
        self.loop_a = None;
        self.loop_b = None;
        self.loop_on = false;
    }

    pub fn toggle_loop(&mut self) -> Option<bool> {
        if self.loop_a.is_some() && self.loop_b.is_some() {
            self.loop_on = !self.loop_on;
            Some(self.loop_on)
        } else {
            None
        }
    }

    pub fn tick_animations(&mut self, dt: f32) {
        self.wrong_flash = (self.wrong_flash - dt).max(0.0);
        for fb in &mut self.feedback {
            fb.age += dt;
        }
        self.feedback.retain(|fb| fb.age < 0.9);
    }

    pub fn has_active_animation(&self) -> bool {
        !self.feedback.is_empty() || self.wrong_flash > 0.0
    }

    pub fn build_summary(&self, _song: &Song) -> ResultSummary {
        let accuracy = self.accuracy();
        let stars = self.stars();
        ResultSummary {
            mode: self.mode,
            hand: self.hand,
            speed: self.speed,
            score: self.earned,
            accuracy,
            stars,
            max_combo: self.max_combo,
            hits: self.hits,
            counts: self.counts,
            scored_total: self.scored_total,
            new_best: false,
            improved_stars: false,
            previous_best: 0,
        }
    }
}

pub fn format_time_short(secs: f32) -> String {
    let secs = secs.max(0.0);
    let m = (secs / 60.0).floor() as u32;
    let s = secs - m as f32 * 60.0;
    format!("{m}:{s:04.1}")
}

pub fn format_time(secs: f32) -> String {
    let secs = secs.max(0.0);
    let m = (secs / 60.0).floor() as u32;
    let s = (secs - m as f32 * 60.0).floor() as u32;
    format!("{m}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Note;

    fn test_song(notes: Vec<(u8, f32, f32, Hand)>) -> Song {
        let notes: Vec<Note> = notes
            .into_iter()
            .map(|(pitch, start, duration, hand)| Note {
                pitch,
                start,
                duration,
                velocity: 90,
                hand,
                finger: None,
                track: 0,
            })
            .collect();
        Song::new_builtin("test", "Test", "Test", "Test", "", 1, 120.0, 4, 4, notes)
    }

    fn advance_for(p: &mut PlayerState, song: &Song, seconds: f32) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let mut remaining = seconds;
        while remaining > 0.0001 {
            let dt = remaining.min(0.02);
            events.extend(p.advance(song, dt));
            remaining -= dt;
        }
        events
    }

    #[test]
    fn performance_judges_and_scores() {
        let song = test_song(vec![
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
            (64, 2.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Performance, HandFilter::Both, 1.0, 0.0);
        assert_eq!(p.scored_total, 3);
        assert_eq!(p.max_points, 300);
        // Start at -0.0: first note on time
        assert_eq!(p.press(&song, 60, 100), Some(Judge::Perfect));
        // Advance to 1.06 -> second note Good
        advance_for(&mut p, &song, 1.06);
        assert!((p.position - 1.06).abs() < 0.01);
        assert_eq!(p.press(&song, 62, 100), Some(Judge::Good));
        // Advance past third note -> missed
        advance_for(&mut p, &song, 1.2);
        assert_eq!(p.counts[Judge::Miss.index()], 1);
        // Wrong note
        advance_for(&mut p, &song, 0.1);
        assert_eq!(p.press(&song, 70, 100), Some(Judge::Wrong));
        assert_eq!(p.combo, 0);
        assert_eq!(p.max_combo, 2);
        assert!(p.accuracy() > 0.4 && p.accuracy() < 0.7);
        let summary = p.build_summary(&song);
        assert_eq!(summary.hits, 2);
        assert_eq!(summary.counts[Judge::Perfect.index()], 1);
        assert_eq!(summary.counts[Judge::Good.index()], 1);
        assert_eq!(summary.counts[Judge::Miss.index()], 1);
    }

    #[test]
    fn performance_auto_plays_excluded_hand() {
        let song = test_song(vec![
            (48, 0.0, 0.5, Hand::Left),
            (60, 0.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Performance, HandFilter::Right, 1.0, 0.0);
        assert_eq!(p.scored_total, 1);
        let events = p.advance(&song, 0.01);
        assert_eq!(events.len(), 1);
        match &events[0] {
            GameEvent::PlayAuto { pitch, hand, .. } => {
                assert_eq!(*pitch, 48);
                assert_eq!(*hand, Hand::Left);
            }
        }
        assert_eq!(p.status[0], STATUS_AUTO);
        assert_eq!(p.status[1], STATUS_PENDING);
        // Pressing an auto-played hand pitch is free play: no judgment, no wrong count.
        assert_eq!(p.press(&song, 48, 100), None);
        assert_eq!(p.counts[Judge::Wrong.index()], 0);
        // An unrelated pitch is still judged wrong.
        assert_eq!(p.press(&song, 70, 100), Some(Judge::Wrong));
    }

    #[test]
    fn practice_single_hand_auto_plays_other_hand() {
        let song = test_song(vec![
            (48, 0.0, 0.5, Hand::Left),
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Practice, HandFilter::Right, 1.0, 0.0);
        assert_eq!(p.scored_total, 2);
        let events = advance_for(&mut p, &song, 0.5);
        let auto: Vec<(u8, Hand)> = events
            .iter()
            .filter_map(|e| match e {
                GameEvent::PlayAuto { pitch, hand, .. } => Some((*pitch, *hand)),
            })
            .collect();
        assert_eq!(auto, vec![(48, Hand::Left)]);
        assert_eq!(p.status[0], STATUS_AUTO);
        assert!(p.practice_blocked, "should wait for the right-hand note");
        // Pressing the auto-played left-hand key must not count as a wrong key.
        assert_eq!(p.press(&song, 48, 100), None);
        assert_eq!(p.counts[Judge::Wrong.index()], 0);
        assert!(p.practice_blocked);
        // The practising hand still advances normally.
        assert_eq!(p.press(&song, 60, 100), Some(Judge::Perfect));
        assert!(!p.practice_blocked);
        advance_for(&mut p, &song, 1.1);
        assert_eq!(p.status[1], STATUS_HIT);
        assert_eq!(p.status[2], STATUS_PENDING);
        assert!(p.practice_blocked, "should wait for the next right-hand note");
        assert!((p.position - 1.0).abs() < 0.01);
    }

    #[test]
    fn performance_auto_plays_notes_outside_playable_range() {
        let song = test_song(vec![
            (48, 0.0, 0.5, Hand::Left),
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
        ]);
        let mut mask = [false; 88];
        mask[(60 - 21) as usize] = true;
        let mut p = PlayerState::new(&song, 0, PlayMode::Performance, HandFilter::Both, 1.0, 0.0);
        p.set_playable(&song, mask);
        assert_eq!(p.scored_total, 1);
        assert_eq!(p.max_points, 100);
        let events = p.advance(&song, 0.01);
        assert!(matches!(
            events.as_slice(),
            [GameEvent::PlayAuto { pitch: 48, .. }]
        ));
        assert_eq!(p.status[0], STATUS_AUTO);
        assert_eq!(p.status[1], STATUS_PENDING);
        // Out-of-range pitches are free play, not wrong notes.
        assert_eq!(p.press(&song, 48, 100), None);
        assert_eq!(p.counts[Judge::Wrong.index()], 0);
        assert_eq!(p.press(&song, 60, 100), Some(Judge::Perfect));
        // The unplayable right-hand note at 1.0 auto-plays and never misses.
        let events = advance_for(&mut p, &song, 1.2);
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::PlayAuto { pitch: 62, .. }
        )));
        assert_eq!(p.status[2], STATUS_AUTO);
        assert_eq!(p.counts[Judge::Miss.index()], 0);
    }

    #[test]
    fn practice_does_not_wait_for_out_of_range_note() {
        let song = test_song(vec![
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
        ]);
        let mut mask = [false; 88];
        mask[(60 - 21) as usize] = true;
        let mut p = PlayerState::new(&song, 0, PlayMode::Practice, HandFilter::Both, 1.0, 0.0);
        p.set_playable(&song, mask);
        assert_eq!(p.scored_total, 1);
        advance_for(&mut p, &song, 0.5);
        assert!(p.practice_blocked, "waits for the playable note");
        assert_eq!(p.press(&song, 60, 100), Some(Judge::Perfect));
        let events = advance_for(&mut p, &song, 1.2);
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::PlayAuto { pitch: 62, .. }
        )));
        assert_eq!(p.status[1], STATUS_AUTO);
        assert!(!p.practice_blocked);
    }

    #[test]
    fn practice_waits_for_correct_keys() {
        let song = test_song(vec![
            (60, 0.0, 0.5, Hand::Right),
            (64, 1.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Practice, HandFilter::Both, 1.0, 0.0);
        advance_for(&mut p, &song, 0.5);
        assert!((p.position - 0.0).abs() < 0.001);
        assert!(p.practice_blocked);
        // Wrong key does not advance
        assert_eq!(p.press(&song, 61, 100), Some(Judge::Wrong));
        assert!(p.practice_blocked);
        // Correct key unblocks and plays
        assert_eq!(p.press(&song, 60, 100), Some(Judge::Perfect));
        assert!(!p.practice_blocked);
        let events = advance_for(&mut p, &song, 1.2);
        assert!((p.position - 1.0).abs() < 0.001);
        assert!(p.practice_blocked);
        assert!(events.is_empty());
        assert!(p.skip_practice(&song));
        assert!(!p.practice_blocked);
        assert_eq!(p.counts[Judge::Miss.index()], 1);
    }

    #[test]
    fn watch_loops_section() {
        let song = test_song(vec![
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
            (64, 2.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Watch, HandFilter::Both, 1.0, 0.0);
        p.loop_a = Some(0.0);
        p.loop_b = Some(1.5);
        p.loop_on = true;
        let mut played = Vec::new();
        for ev in advance_for(&mut p, &song, 4.0) {
            let GameEvent::PlayAuto { pitch, .. } = ev;
            played.push(pitch);
        }
        // Note at 0.0 and 1.0 should play, then loop before 2.0, repeatedly.
        assert!(played.iter().all(|&p| p != 64));
        assert!(played.iter().filter(|&&p| p == 60).count() >= 2);
        assert!(played.iter().filter(|&&p| p == 62).count() >= 2);
    }

    #[test]
    fn loop_end_set_at_current_position_wraps_immediately() {
        let song = test_song(vec![
            (60, 0.0, 0.5, Hand::Right),
            (62, 1.0, 0.5, Hand::Right),
            (64, 2.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Watch, HandFilter::Both, 1.0, 0.0);
        advance_for(&mut p, &song, 0.8);
        p.set_loop_a(&song);
        advance_for(&mut p, &song, 0.7);
        let msg = p.set_loop_b(&song);
        assert!(msg.starts_with("Looping"), "unexpected message: {msg}");
        assert!(p.loop_on);
        assert!((p.loop_b.unwrap() - 1.5).abs() < 0.02);
        // Next tick must jump back to loop start rather than running past loop end.
        p.advance(&song, 0.02);
        assert!(p.position < 1.0, "position {} did not wrap", p.position);
        // Keep running for several loops and confirm position never exceeds loop end.
        for _ in 0..200 {
            p.advance(&song, 0.02);
            assert!(p.position <= p.loop_b.unwrap() + 0.001);
        }
    }

    #[test]
    fn watch_hand_filter_auto_plays_all_hands() {
        let song = test_song(vec![
            (48, 0.0, 0.5, Hand::Left),
            (60, 0.0, 0.5, Hand::Right),
        ]);
        let mut p = PlayerState::new(&song, 0, PlayMode::Watch, HandFilter::Right, 1.0, 0.0);
        let events = p.advance(&song, 0.05);
        let pitches: Vec<u8> = events
            .iter()
            .filter_map(|e| match e {
                GameEvent::PlayAuto { pitch, .. } => Some(*pitch),
            })
            .collect();
        // Watch mode plays the whole song; the hand filter only affects the visual focus.
        assert_eq!(pitches, vec![48, 60]);
        assert_eq!(p.status[0], STATUS_AUTO);
        assert_eq!(p.status[1], STATUS_AUTO);
    }

    #[test]
    fn timing_judgments_and_stars() {
        assert_eq!(timing_judge(0.02), Judge::Perfect);
        assert_eq!(timing_judge(0.06), Judge::Good);
        assert_eq!(timing_judge(0.12), Judge::Ok);
        assert_eq!(stars_for_accuracy(0.96), 3);
        assert_eq!(stars_for_accuracy(0.86), 2);
        assert_eq!(stars_for_accuracy(0.70), 1);
        assert_eq!(stars_for_accuracy(0.50), 0);
    }
}
