//! MIDI keyboard input via `midir` (hot-plug aware refresh, note + sustain events).

use midir::{Ignore, MidiInput, MidiInputConnection};
use std::sync::mpsc::Sender;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MidiMsg {
    NoteOn(u8, u8),
    NoteOff(u8),
    Sustain(bool),
}

pub struct MidiManager {
    ports: Vec<String>,
    connection: Option<MidiInputConnection<()>>,
    pub connected: Option<String>,
    pub error: Option<String>,
}

impl MidiManager {
    pub fn new() -> Self {
        let mut manager = Self {
            ports: Vec::new(),
            connection: None,
            connected: None,
            error: None,
        };
        manager.refresh_ports();
        manager
    }

    pub fn ports(&self) -> &[String] {
        &self.ports
    }

    /// Enumerate available MIDI input ports.
    pub fn refresh_ports(&mut self) -> &[String] {
        self.ports.clear();
        match MidiInput::new("OpenKeySynth") {
            Ok(input) => {
                for port in input.ports() {
                    if let Ok(name) = input.port_name(&port) {
                        self.ports.push(name);
                    }
                }
                self.error = None;
            }
            Err(err) => {
                self.error = Some(format!("MIDI unavailable: {err}"));
            }
        }
        &self.ports
    }

    /// Connect to a port by name (or index 0 fallback when `name` is not found).
    pub fn connect(&mut self, name: &str, tx: Sender<MidiMsg>) -> Result<(), String> {
        self.disconnect();
        let mut input = MidiInput::new("OpenKeySynth").map_err(|e| format!("MIDI init failed: {e}"))?;
        input.ignore(Ignore::SysexAndTime);
        let ports = input.ports();
        let mut names: Vec<String> = Vec::with_capacity(ports.len());
        for port in &ports {
            names.push(input.port_name(port).unwrap_or_else(|_| "MIDI input".to_string()));
        }
        let idx = names
            .iter()
            .position(|n| n == name)
            .or_else(|| if ports.is_empty() { None } else { Some(0) })
            .ok_or_else(|| "No MIDI input device found".to_string())?;
        let port = &ports[idx];
        let selected_name = names[idx].clone();
        let connection = input
            .connect(
                port,
                "openkeysynth-input",
                move |_timestamp, message, _| {
                    if let Some(&status) = message.first() {
                        match status & 0xF0 {
                            0x90 if message.len() >= 3 => {
                                let pitch = message[1] & 0x7F;
                                let velocity = message[2] & 0x7F;
                                if velocity > 0 {
                                    let _ = tx.send(MidiMsg::NoteOn(pitch, velocity));
                                } else {
                                    let _ = tx.send(MidiMsg::NoteOff(pitch));
                                }
                            }
                            0x80 if message.len() >= 3 => {
                                let _ = tx.send(MidiMsg::NoteOff(message[1] & 0x7F));
                            }
                            0xB0 if message.len() >= 3 && message[1] == 64 => {
                                let _ = tx.send(MidiMsg::Sustain(message[2] >= 64));
                            }
                            _ => {}
                        }
                    }
                },
                (),
            )
            .map_err(|e| format!("Could not open MIDI port '{selected_name}': {e}"))?;
        self.connection = Some(connection);
        self.connected = Some(selected_name);
        self.ports = names;
        self.error = None;
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.connection = None;
        self.connected = None;
    }
}

impl Default for MidiManager {
    fn default() -> Self {
        Self::new()
    }
}
