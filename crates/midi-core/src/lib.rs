//! Plattformsoberoende MIDI-tolkning.
//!
//! Ingen IO här: craten tar emot bytes och ger tillbaka händelser.
//! Tidsstämplar skickas in utifrån (t.ex. mikrosekunder från midir eller embassy-time).

#![cfg_attr(not(test), no_std)]

/// En tolkad MIDI-händelse. Utöka efter behov.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiEvent {
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    ControlChange {
        channel: u8,
        controller: u8,
        value: u8,
    },
}

/// En händelse med tidsstämpel i mikrosekunder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedEvent {
    pub timestamp_us: u64,
    pub event: MidiEvent,
}

pub struct Parser {
    data: [Option<u8>; 2],
    status: Option<u8>, // used to remember latest status byte
}

fn is_status(byte: u8) -> bool {
    byte >= 0x80
}

impl Parser {
    pub fn new() -> Self {
        Self {
            data: [None; 2],
            status: None,
        }
    }
    pub fn push(&mut self, byte: u8) -> Option<MidiEvent> {
        if is_status(byte) {
            self.status = Some(byte);
            self.data = [None; 2];
            None
        } else if self.data[0].is_none() {
            self.data[0] = Some(byte);
            None
        } else {
            self.data[1] = Some(byte);
            let event = Some(MidiEvent::NoteOn {
                channel: self.status? & 0x0F,
                note: self.data[0]?,
                velocity: self.data[1]?,
            });
            self.data = [None; 2];
            event
            
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_comparable() {
        let a = MidiEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100,
        };
        assert_eq!(a, a);
    }
}
