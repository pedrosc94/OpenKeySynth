//! MIDI file (.mid / .midi) import built on `midly`.

use crate::model::{assign_fingers, Hand, Note, Song, SongOrigin, HIGHEST_PITCH, LOWEST_PITCH, MIDDLE_C};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use std::collections::{HashMap, VecDeque};
use std::path::Path;

struct RawNote {
    start_tick: u64,
    end_tick: u64,
    pitch: u8,
    velocity: u8,
    track: usize,
}

struct TempoSegment {
    tick: u64,
    sec: f64,
    us_per_quarter: f64,
}

fn tick_to_sec(tick: u64, tpq: f64, segments: &[TempoSegment]) -> f64 {
    let idx = match segments.partition_point(|s| s.tick <= tick) {
        0 => 0,
        n => n - 1,
    };
    let seg = &segments[idx];
    seg.sec + (tick.saturating_sub(seg.tick)) as f64 / tpq * seg.us_per_quarter / 1_000_000.0
}

fn is_generic_track_name(name: &str) -> bool {
    let lower = name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return true;
    }
    lower.starts_with("track")
        || lower.starts_with("piano")
        || lower.starts_with("grand piano")
        || lower.starts_with("acoustic grand")
        || lower == "melody"
        || lower == "right hand"
        || lower == "left hand"
}

/// Load and parse a .mid/.midi file from disk.
pub fn load_song_from_path(path: &Path) -> Result<Song, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "mid" | "midi" | "kar") {
        return Err(format!(
            "'{}' is not a MIDI file (.mid or .midi)",
            path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read file: {e}"))?;
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported Song");
    let origin_path = std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned();
    parse_song(&bytes, stem, Some(origin_path))
}

/// Parse raw SMF bytes into a playable [`Song`].
pub fn parse_song(bytes: &[u8], fallback_title: &str, origin_path: Option<String>) -> Result<Song, String> {
    let smf = Smf::parse(bytes).map_err(|e| format!("Invalid MIDI data: {e}"))?;
    let tpq = match smf.header.timing {
        Timing::Metrical(t) => t.as_int() as f64,
        Timing::Timecode(_, _) => return Err("SMPTE-timed MIDI files are not supported".into()),
    };
    if tpq <= 0.0 {
        return Err("MIDI file has no ticks-per-quarter-note resolution".into());
    }

    // Tempo + time signature + names.
    let mut raw_tempos: Vec<(u64, f64)> = Vec::new();
    let mut time_sig: Option<(u8, u8)> = None;
    let mut track_names: Vec<String> = vec![String::new(); smf.tracks.len()];
    let mut title_meta: Option<String> = None;

    // Per-track raw notes.
    let mut raw_notes: Vec<RawNote> = Vec::new();
    let mut max_tick: u64 = 0;

    for (track_idx, track) in smf.tracks.iter().enumerate() {
        let mut tick: u64 = 0;
        let mut open: HashMap<(u8, u8), VecDeque<(u64, u8)>> = HashMap::new();
        for event in track {
            tick += event.delta.as_int() as u64;
            max_tick = max_tick.max(tick);
            match &event.kind {
                TrackEventKind::Midi { channel, message } => {
                    let ch = channel.as_int();
                    match message {
                        MidiMessage::NoteOn { key, vel } => {
                            let pitch = key.as_int();
                            let velocity = vel.as_int();
                            if velocity > 0 {
                                open.entry((ch, pitch))
                                    .or_default()
                                    .push_back((tick, velocity));
                            } else {
                                close_earliest(&mut open, ch, pitch, tick, track_idx, &mut raw_notes);
                            }
                        }
                        MidiMessage::NoteOff { key, .. } => {
                            close_earliest(
                                &mut open,
                                ch,
                                key.as_int(),
                                tick,
                                track_idx,
                                &mut raw_notes,
                            );
                        }
                        _ => {}
                    }
                }
                TrackEventKind::Meta(meta) => match meta {
                    MetaMessage::Tempo(us) => {
                        let us = us.as_int() as f64;
                        if us > 0.0 {
                            raw_tempos.push((tick, us));
                        }
                    }
                    MetaMessage::TimeSignature(num, den_pow, _, _) => {
                        if time_sig.is_none() && *num > 0 {
                            let den = 1u8 << (*den_pow).min(6);
                            time_sig = Some((*num, den));
                        }
                    }
                    MetaMessage::TrackName(bytes) => {
                        let name = String::from_utf8_lossy(bytes).trim().to_string();
                        if !name.is_empty() {
                            if track_idx == 0 && !is_generic_track_name(&name) {
                                title_meta = Some(name.clone());
                            }
                            if track_names[track_idx].is_empty() {
                                track_names[track_idx] = name;
                            }
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        // Close dangling notes at the end of the track.
        for ((ch, pitch), queue) in open.iter_mut() {
            let _ = ch;
            while let Some((start_tick, velocity)) = queue.pop_front() {
                raw_notes.push(RawNote {
                    start_tick,
                    end_tick: tick.max(start_tick + (tpq as u64 / 4).max(1)),
                    pitch: *pitch,
                    velocity,
                    track: track_idx,
                });
            }
        }
    }

    if raw_notes.is_empty() {
        return Err("This MIDI file contains no notes".into());
    }

    // Build tempo map.
    raw_tempos.sort_by_key(|(tick, _)| *tick);
    let mut segments: Vec<TempoSegment> = Vec::new();
    // Collapse duplicate ticks (keep last).
    let mut collapsed: Vec<(u64, f64)> = Vec::new();
    for (tick, us) in raw_tempos {
        if let Some(last) = collapsed.last_mut()
            && last.0 == tick
        {
            last.1 = us;
            continue;
        }
        collapsed.push((tick, us));
    }
    let mut cur_tick = 0u64;
    let mut cur_sec = 0.0f64;
    let mut cur_us = 500_000.0f64;
    if collapsed.first().map(|(t, _)| *t).unwrap_or(0) > 0 {
        segments.push(TempoSegment {
            tick: 0,
            sec: 0.0,
            us_per_quarter: cur_us,
        });
    }
    for (tick, us) in collapsed {
        if tick > cur_tick {
            cur_sec += (tick - cur_tick) as f64 / tpq * cur_us / 1_000_000.0;
            cur_tick = tick;
        }
        cur_us = us;
        segments.push(TempoSegment {
            tick: cur_tick,
            sec: cur_sec,
            us_per_quarter: cur_us,
        });
    }
    if segments.is_empty() {
        segments.push(TempoSegment {
            tick: 0,
            sec: 0.0,
            us_per_quarter: 500_000.0,
        });
    }
    let bpm = (60_000_000.0 / segments[0].us_per_quarter) as f32;
    let _ = max_tick;

    // Track register averages for hand assignment.
    let mut track_sum: HashMap<usize, (f64, usize)> = HashMap::new();
    for n in &raw_notes {
        let entry = track_sum.entry(n.track).or_insert((0.0, 0));
        entry.0 += n.pitch as f64;
        entry.1 += 1;
    }
    let mut averages: Vec<(usize, f64)> = track_sum
        .iter()
        .filter(|(_, (_, count))| *count > 0)
        .map(|(t, (sum, count))| (*t, sum / *count as f64))
        .collect();
    averages.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    let use_tracks = averages.len() >= 2
        && averages.last().unwrap().1 - averages.first().unwrap().1 > 8.0;
    let (low_avg, high_avg) = if use_tracks {
        (averages.first().unwrap().1, averages.last().unwrap().1)
    } else {
        (0.0, 0.0)
    };
    let track_hand = |track: usize| -> Option<Hand> {
        if !use_tracks {
            return None;
        }
        let avg = averages.iter().find(|(t, _)| *t == track).map(|(_, a)| *a)?;
        if avg <= (low_avg + high_avg) / 2.0 {
            Some(Hand::Left)
        } else {
            Some(Hand::Right)
        }
    };

    // Convert raw notes to seconds.
    let mut converted: Vec<Note> = Vec::with_capacity(raw_notes.len());
    let mut first_start = f64::INFINITY;
    for raw in &raw_notes {
        let start_sec = tick_to_sec(raw.start_tick, tpq, &segments);
        first_start = first_start.min(start_sec);
    }
    for raw in raw_notes {
        let start_sec = tick_to_sec(raw.start_tick, tpq, &segments) - first_start;
        let end_sec = tick_to_sec(raw.end_tick, tpq, &segments) - first_start;
        let mut pitch = raw.pitch;
        while pitch < LOWEST_PITCH {
            pitch = pitch.saturating_add(12);
        }
        while pitch > HIGHEST_PITCH {
            pitch = pitch.saturating_sub(12);
        }
        if !(LOWEST_PITCH..=HIGHEST_PITCH).contains(&pitch) {
            continue;
        }
        let hand = track_hand(raw.track).unwrap_or(if pitch < MIDDLE_C {
            Hand::Left
        } else {
            Hand::Right
        });
        let duration = ((end_sec - start_sec) as f32).max(0.06);
        converted.push(Note {
            pitch,
            start: start_sec as f32,
            duration,
            velocity: raw.velocity.clamp(20, 127),
            hand,
            finger: None,
            track: raw.track.min(255) as u8,
        });
    }
    if converted.is_empty() {
        return Err("This MIDI file has no playable notes".into());
    }
    converted.sort_by(|a, b| {
        a.start
            .partial_cmp(&b.start)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.pitch.cmp(&b.pitch))
    });

    // Deduplicate near-identical notes (common in multi-track MIDI exports).
    let mut notes: Vec<Note> = Vec::with_capacity(converted.len());
    for note in converted {
        let dup = notes.last().is_some_and(|prev| {
            prev.pitch == note.pitch && (note.start - prev.start).abs() < 0.015
        });
        if !dup {
            notes.push(note);
        }
    }
    if notes.len() > 8000 {
        notes.truncate(8000);
    }
    assign_fingers(&mut notes);

    let last_end = notes.iter().map(Note::end).fold(0.0f32, f32::max);
    let duration = last_end.max(1.0) + 1.6;
    let active_span = (last_end - 0.5).max(1.0);
    let nps = notes.len() as f32 / active_span;
    let difficulty = if nps < 1.0 {
        1
    } else if nps < 2.0 {
        2
    } else if nps < 3.2 {
        3
    } else if nps < 4.8 {
        4
    } else {
        5
    };

    let title = title_meta.unwrap_or_else(|| fallback_title.to_string());
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = if title.is_empty() {
        "Imported Song".to_string()
    } else {
        title
    };
    let origin_path = origin_path.unwrap_or_else(|| format!("memory:{}", title));
    let id = format!("file:{}", origin_path.to_ascii_lowercase());
    let (ts_num, ts_den) = time_sig.unwrap_or((4, 4));

    Ok(Song {
        id,
        title,
        composer: "Imported MIDI".to_string(),
        category: "Imported".to_string(),
        description: format!(
            "Imported from {}. {} notes, {} BPM.",
            Path::new(&origin_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("MIDI file"),
            notes.len(),
            bpm.round() as i32
        ),
        difficulty,
        bpm: bpm.clamp(20.0, 400.0),
        time_sig_num: ts_num,
        time_sig_den: ts_den,
        notes,
        duration,
        origin: SongOrigin::Imported { path: origin_path },
    })
}

fn close_earliest(
    open: &mut HashMap<(u8, u8), VecDeque<(u64, u8)>>,
    channel: u8,
    pitch: u8,
    tick: u64,
    track: usize,
    out: &mut Vec<RawNote>,
) {
    if let Some(queue) = open.get_mut(&(channel, pitch))
        && let Some((start_tick, velocity)) = queue.pop_front()
    {
        out.push(RawNote {
            start_tick,
            end_tick: tick.max(start_tick + 1),
            pitch,
            velocity,
            track,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midly::{Format, Header, TrackEvent};

    fn test_midi() -> Vec<u8> {
        let mut track: Vec<TrackEvent> = Vec::new();
        // Tempo 120 BPM (500000 us), 4/4
        track.push(TrackEvent { delta: 0.into(), kind: TrackEventKind::Meta(MetaMessage::Tempo(500_000.into())) });
        track.push(TrackEvent { delta: 0.into(), kind: TrackEventKind::Meta(MetaMessage::TimeSignature(3, 2, 24, 8)) });
        let on = |pitch: u8, vel: u8| TrackEventKind::Midi {
            channel: 0.into(),
            message: MidiMessage::NoteOn { key: pitch.into(), vel: vel.into() },
        };
        let off = |pitch: u8| TrackEventKind::Midi {
            channel: 0.into(),
            message: MidiMessage::NoteOff { key: pitch.into(), vel: 0.into() },
        };
        // 480 ticks = 1 beat = 0.5 s at 120 BPM
        track.push(TrackEvent { delta: 0.into(), kind: on(60, 90) });
        track.push(TrackEvent { delta: 480.into(), kind: off(60) });
        track.push(TrackEvent { delta: 0.into(), kind: on(64, 80) });
        track.push(TrackEvent { delta: 480.into(), kind: off(64) });
        track.push(TrackEvent { delta: 0.into(), kind: on(36, 70) });
        track.push(TrackEvent { delta: 480.into(), kind: off(36) });
        let smf = Smf {
            header: Header::new(Format::SingleTrack, Timing::Metrical(480.into())),
            tracks: vec![track],
        };
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn parses_notes_timing_and_metadata() {
        let bytes = test_midi();
        let song = parse_song(&bytes, "Test Song", Some("C:/x/test.mid".into())).unwrap();
        assert_eq!(song.title, "Test Song");
        assert_eq!(song.bpm.round() as i32, 120);
        assert_eq!((song.time_sig_num, song.time_sig_den), (3, 4));
        assert_eq!(song.notes.len(), 3);
        assert!((song.notes[0].start - 0.0).abs() < 0.001);
        assert!((song.notes[0].duration - 0.5).abs() < 0.001);
        assert!((song.notes[1].start - 0.5).abs() < 0.001);
        assert!((song.notes[2].start - 1.0).abs() < 0.001);
        // Low note goes to left hand, high notes to right hand.
        let low = song.notes.iter().find(|n| n.pitch == 36).unwrap();
        let high = song.notes.iter().find(|n| n.pitch == 64).unwrap();
        assert_eq!(low.hand, Hand::Left);
        assert_eq!(high.hand, Hand::Right);
        assert!(low.finger.is_some());
        assert!(song.id.starts_with("file:"));
    }

    #[test]
    fn rejects_non_midi_and_empty_midi() {
        assert!(parse_song(b"not a midi file", "x", None).is_err());
        let smf = Smf {
            header: Header::new(Format::SingleTrack, Timing::Metrical(480.into())),
            tracks: vec![vec![]],
        };
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        assert!(parse_song(&bytes, "empty", None).is_err());
    }
}
