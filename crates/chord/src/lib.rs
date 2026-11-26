//! Tracks pressed keys and recognizes chords.

#![cfg_attr(not(test), no_std)]

use core::fmt::{self};

use midi_core::MidiEvent;

const MAJOR: u16 = (1 << 0) | (1 << 4) | (1 << 7);
const MINOR: u16 = (1 << 0) | (1 << 3) | (1 << 7);
const AUGMENTED: u16 = (1 << 0) | (1 << 4) | (1 << 8);
const DIMINISHED: u16 = (1 << 0) | (1 << 3) | (1 << 6);
const SUSTWO: u16 = (1 << 0) | (1 << 2) | (1 << 7);
const SUSFOUR: u16 = (1 << 0) | (1 << 5) | (1 << 7);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    root: PitchClass,
    quality: ChordQuality,
    bass: PitchClass,
}
impl Chord {
    pub fn recognize(state: &NoteState) -> Option<Self> {
        let bass = state.bass()?;
        let set = state.pitch_classes();
        for r in 0..12 {
            let root = PitchClass::from_note(bass as u8 + r);
            let rotated = set.rotate(root);
            if let Some(quality) = ChordQuality::lookup(rotated) {
                return Some(Chord {
                    root,
                    quality,
                    bass,
                });
            }
        }
        None
    }
}

impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for ChordQuality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suffix = match self {
            Self::Major => "",
            Self::Minor => "m",
            Self::Augmented => "aug",
            Self::Diminished => "dim",
            Self::SusTwo => "sus2",
            Self::SusFour => "sus4",
        };
        f.write_str(suffix)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let root = self.root;
        let quality = self.quality;
        let bass = self.bass;
        write!(f, "{}{}", root, quality)?;
        if root != bass {
            write!(f, "/{}", bass)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PitchClass {
    C = 0,
    Cs,
    D,
    Ds,
    E,
    F,
    Fs,
    G,
    Gs,
    A,
    As,
    B,
}
impl PitchClass {
    pub fn from_note(note: u8) -> Self {
        match note % 12 {
            0 => Self::C,
            1 => Self::Cs,
            2 => Self::D,
            3 => Self::Ds,
            4 => Self::E,
            5 => Self::F,
            6 => Self::Fs,
            7 => Self::G,
            8 => Self::Gs,
            9 => Self::A,
            10 => Self::As,
            _ => Self::B,
        }
    }
}
impl PitchClass {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::Cs => "C#",
            Self::D => "D",
            Self::Ds => "D#",
            Self::E => "E",
            Self::F => "F",
            Self::Fs => "F#",
            Self::G => "G",
            Self::Gs => "G#",
            Self::A => "A",
            Self::As => "A#",
            Self::B => "B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordQuality {
    Major,
    Minor,
    Augmented,
    Diminished,
    SusTwo,
    SusFour,
}

impl ChordQuality {
    pub fn lookup(intervals: PitchClassSet) -> Option<ChordQuality> {
        match intervals.0 {
            MAJOR => Some(ChordQuality::Major),
            MINOR => Some(ChordQuality::Minor),
            AUGMENTED => Some(ChordQuality::Augmented),
            DIMINISHED => Some(ChordQuality::Diminished),
            SUSTWO => Some(ChordQuality::SusTwo),
            SUSFOUR => Some(ChordQuality::SusFour),
            _ => None,
        }
    }
}

/// Set of pitch classes (C = bit 0 … B = bit 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PitchClassSet(pub u16);

impl PitchClassSet {
    pub fn rotate(&self, candidate_root: PitchClass) -> Self {
        let r = candidate_root as u8;
        Self(((self.0 >> r) | (self.0 << (12 - r))) & 0x0fff)
    }
}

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
    pub fn bass(&self) -> Option<PitchClass> {
        if self.held != 0 {
            let lowest_note = self.held.trailing_zeros() as u8;
            return Some(PitchClass::from_note(lowest_note % 12));
        }
        None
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
