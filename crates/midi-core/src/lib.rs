//! Plattformsoberoende MIDI-tolkning.
//!
//! Ingen IO här: craten tar emot bytes och ger tillbaka händelser.
//! Tidsstämplar skickas in utifrån (t.ex. mikrosekunder från midir eller embassy-time).

#![cfg_attr(not(test), no_std)]

/// En tolkad MIDI-händelse. Utöka efter behov.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiEvent {
    NoteOn { channel: u8, note: u8, velocity: u8 },
    NoteOff { channel: u8, note: u8, velocity: u8 },
    ControlChange { channel: u8, controller: u8, value: u8 },
}

/// En händelse med tidsstämpel i mikrosekunder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedEvent {
    pub timestamp_us: u64,
    pub event: MidiEvent,
}

pub struct Parser {
    todo!()
}

impl Parser {
    pub fn new();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_are_comparable() {
        let a = MidiEvent::NoteOn { channel: 0, note: 60, velocity: 100 };
        assert_eq!(a, a);
    }
}
