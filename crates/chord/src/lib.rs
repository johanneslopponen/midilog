//! Tracks pressed keys and recognizes chords.

#![cfg_attr(not(test), no_std)]

use midi_core::MidiEvent;

/// Set of pitch classes (C = bit 0 … B = bit 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PitchClassSet(pub u16);

/// Pressed keys as a bitmask over all 128 MIDI notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoteState {
    held: u128,
}

impl NoteState {
    pub fn new() -> Self {
        Self { held: 0 }
    }
    pub fn pitch_classes(&self) -> PitchClassSet {
        let mut set = 0u16;
        for note in 0..128u32 {
            if self.held & (1 << note) != 0 {
                set |= 1 << (note % 12);
            }
        }
        PitchClassSet(set)
    }
    pub fn update_held(&mut self, event: MidiEvent) {
        match event {
            MidiEvent::NoteOn { note, .. } => {
                self.held |= 1u128 << note;
            }
            MidiEvent::NoteOff { note, .. } => {
                self.held &= !(1u128 << note);
            }
            MidiEvent::ControlChange { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_has_no_pitch_classes() {
        assert_eq!(NoteState::default().pitch_classes(), PitchClassSet(0));
    }
}
