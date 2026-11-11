//! Håller reda på nedtryckta toner och känner igen ackord.

#![cfg_attr(not(test), no_std)]

/// Mängd av tonklasser (C=bit 0 … B=bit 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PitchClassSet(pub u16);

/// Nedtryckta toner som bitmask över alla 128 MIDI-toner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoteState {
    held: u128,
}

impl NoteState {
    pub fn pitch_classes(&self) -> PitchClassSet {
        let mut set = 0u16;
        for note in 0..128u32 {
            if self.held & (1 << note) != 0 {
                set |= 1 << (note % 12);
            }
        }
        PitchClassSet(set)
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
