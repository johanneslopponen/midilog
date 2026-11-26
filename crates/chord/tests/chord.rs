//! Tests for chord recognition and formatting in `chord`.
//!
//! Conventions follow Carl Brandt & Clinton Roemer, *Standardized Chord Symbol
//! Notation* (1976), with sharp pitch-class spellings (`C`, `C#`, …, `B`):
//!
//! - Triads:   `C`, `Cm`, `Caug`, `Cdim`, `Csus2`, `Csus4`
//! - Sevenths: `C7`, `Cmaj7`, `Cm7`, `Cm7(b5)`, `Cdim7`
//! - Sixths:   `C6`
//! - Ninths:   `C9`, `Cmaj9`, `Cm9`, `Cadd9`
//! - Slash:    `<root><quality>/<bass>` whenever `bass != root`
//!
//! Ambiguous/symmetric pitch-class sets (augmented triads, diminished 7ths,
//! sus2/sus4 pairs, and major 6th / minor 7th pairs like `C6` vs `Am7/C`)
//! prefer the bass note as root when possible, and otherwise the candidate
//! root closest above the bass.

use chord::{Chord, NoteState, PitchClass, PitchClassSet};
use midi_core::MidiEvent;

const NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// Base MIDI octave (C3 = 48) so all inversions and 9ths stay comfortably in 0..128.
const C3: u8 = 48;

fn note_on(note: u8) -> MidiEvent {
    MidiEvent::NoteOn {
        channel: 0,
        note,
        velocity: 100,
    }
}

fn note_off(note: u8) -> MidiEvent {
    MidiEvent::NoteOff {
        channel: 0,
        note,
        velocity: 0,
    }
}

fn state_from_notes(notes: &[u8]) -> NoteState {
    let mut state = NoteState::new();
    for &note in notes {
        state.update_held(note_on(note));
    }
    state
}

fn recognize_str(notes: &[u8]) -> Option<String> {
    let state = state_from_notes(notes);
    Chord::recognize(&state).map(|c| c.to_string())
}

/// Build an ascending MIDI voicing for `intervals` above `root_midi` in the given
/// inversion (`0` = root position, `1` = 1st inversion, etc.).
/// `notes[0]` is always the lowest note, so its pitch class is `(root + intervals[inv]) % 12`.
fn voicing(root_midi: u8, intervals: &[u8], inversion: usize) -> Vec<u8> {
    let n = intervals.len();
    let inv = inversion % n;
    let mut notes = Vec::with_capacity(n);
    for i in 0..n {
        let mut note = root_midi + intervals[(inv + i) % n];
        if let Some(&prev) = notes.last() {
            while note <= prev {
                note += 12;
            }
        }
        notes.push(note);
    }
    notes
}

fn expected_symbol(root_pc: u8, suffix: &str, bass_pc: u8) -> String {
    let root = NOTE_NAMES[(root_pc % 12) as usize];
    let bass = NOTE_NAMES[(bass_pc % 12) as usize];
    if root_pc % 12 == bass_pc % 12 {
        format!("{root}{suffix}")
    } else {
        format!("{root}{suffix}/{bass}")
    }
}

/// Assert every key (0..12) and every inversion (`0..intervals.len()`) for an
/// unambiguous chord quality.
fn assert_all_keys_and_inversions(intervals: &[u8], suffix: &str) {
    for root_pc in 0..12u8 {
        for inv in 0..intervals.len() {
            let notes = voicing(C3 + root_pc, intervals, inv);
            let bass_pc = (root_pc + intervals[inv]) % 12;
            let expected = expected_symbol(root_pc, suffix, bass_pc);
            assert_eq!(
                recognize_str(&notes).as_deref(),
                Some(expected.as_str()),
                "root={} ({root_pc}), inv={inv}, notes={notes:?}",
                NOTE_NAMES[root_pc as usize],
            );
        }
    }
}

// ---- Step 1: NoteState, PitchClass, PitchClassSet, and non-chords ----

#[test]
fn pitch_class_from_note_and_display_cover_all_midi_notes() {
    for note in 0..128u8 {
        let pc = PitchClass::from_note(note);
        assert_eq!(pc.to_string(), NOTE_NAMES[(note % 12) as usize]);
    }
}

#[test]
fn note_state_tracks_press_release_bass_and_ignores_cc() {
    let mut state = NoteState::new();
    assert_eq!(state.bass(), None);
    assert_eq!(Chord::recognize(&state), None);

    // Press C3, E3, G3 -> C major
    state.update_held(note_on(48));
    state.update_held(note_on(52));
    state.update_held(note_on(55));
    assert_eq!(state.bass(), Some(PitchClass::C));
    assert_eq!(
        Chord::recognize(&state).map(|c| c.to_string()).as_deref(),
        Some("C")
    );

    // ControlChange does not alter held notes
    state.update_held(MidiEvent::ControlChange {
        channel: 0,
        controller: 64,
        value: 127,
    });
    assert_eq!(state.bass(), Some(PitchClass::C));

    // Add C4 and release C3 -> now first inversion C/E
    state.update_held(note_on(60));
    state.update_held(note_off(48));
    assert_eq!(state.bass(), Some(PitchClass::E));
    assert_eq!(
        Chord::recognize(&state).map(|c| c.to_string()).as_deref(),
        Some("C/E")
    );

    // Release remaining notes -> empty again
    state.update_held(note_off(52));
    state.update_held(note_off(55));
    state.update_held(note_off(60));
    assert_eq!(state.bass(), None);
    assert_eq!(Chord::recognize(&state), None);
}

#[test]
fn note_state_ignores_out_of_range_midi_notes() {
    // Valid boundary note 127 (G9) must still be tracked normally.
    let mut state = NoteState::new();
    state.update_held(note_on(127));
    assert_eq!(state.bass(), Some(PitchClass::G));
    state.update_held(note_off(127));
    assert_eq!(state.bass(), None);

    // Hold C3, E3, G3 (C major) and feed invalid notes >= 128.
    // Neither NoteOn nor NoteOff may panic (shift overflow) or wrap mod 128
    // (e.g. 128 -> 0, or 176 = 128 + 48 -> C3).
    state.update_held(note_on(48));
    state.update_held(note_on(52));
    state.update_held(note_on(55));
    let before = state;

    for invalid in [128u8, 176, 200, 255] {
        state.update_held(note_on(invalid));
        assert_eq!(state, before, "NoteOn({invalid}) must be ignored");
        state.update_held(note_off(invalid));
        assert_eq!(state, before, "NoteOff({invalid}) must be ignored");
    }
}

#[test]
fn pitch_class_set_rotate_wraps_mod_12() {
    // F major = {F(5), A(9), C(0)} rotated by F(5) -> {0, 4, 7}
    let f_major = PitchClassSet((1 << 5) | (1 << 9) | (1 << 0));
    assert_eq!(
        f_major.rotate(PitchClass::F),
        PitchClassSet((1 << 0) | (1 << 4) | (1 << 7))
    );
}

#[test]
fn non_chords_return_none() {
    assert_eq!(recognize_str(&[]), None);
    assert_eq!(recognize_str(&[60]), None); // single note
    assert_eq!(recognize_str(&[60, 64]), None); // major third dyad
    assert_eq!(recognize_str(&[60, 67]), None); // perfect fifth dyad
    assert_eq!(recognize_str(&[48, 60, 72]), None); // octaves only
    assert_eq!(recognize_str(&[60, 61, 62]), None); // chromatic cluster
}

#[test]
fn octave_doublings_and_wide_voicings_are_recognized() {
    // Spread C major across multiple octaves with doubled root and fifth
    assert_eq!(
        recognize_str(&[36, 43, 48, 52, 55, 60]).as_deref(),
        Some("C")
    );
    // Open voicing C/E
    assert_eq!(recognize_str(&[40, 60, 67, 72]).as_deref(), Some("C/E"));
    // Wide voicing Am/E
    assert_eq!(recognize_str(&[40, 57, 60, 72]).as_deref(), Some("Am/E"));
}

// ---- Step 2: Triads (all 12 keys, all inversions, all 6 qualities) ----

#[test]
fn major_triads_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7], "");
}

#[test]
fn minor_triads_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 3, 7], "m");
}

#[test]
fn diminished_triads_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 3, 6], "dim");
}

#[test]
fn augmented_triads_all_keys_and_inversions() {
    // Augmented triads are symmetric every 4 semitones (Caug == Eaug == G#aug),
    // so every inversion resolves to a root-position augmented triad on the bass.
    let intervals = [0, 4, 8];
    for root_pc in 0..12u8 {
        for inv in 0..intervals.len() {
            let notes = voicing(C3 + root_pc, &intervals, inv);
            let bass_pc = (root_pc + intervals[inv]) % 12;
            let expected = format!("{}aug", NOTE_NAMES[bass_pc as usize]);
            assert_eq!(
                recognize_str(&notes).as_deref(),
                Some(expected.as_str()),
                "root={} ({root_pc}), inv={inv}, notes={notes:?}",
                NOTE_NAMES[root_pc as usize],
            );
        }
    }
}

#[test]
fn sus2_triads_all_keys_and_inversions() {
    // Xsus2 shares pitch classes with (X+7)sus4:
    //   inv 0 (bass = X):   bass is root -> Xsus2
    //   inv 1 (bass = X+2): nearest valid root above bass is X+7 (+5) -> (X+7)sus4/(X+2)
    //   inv 2 (bass = X+7): bass is root of sus4 -> (X+7)sus4
    let intervals = [0, 2, 7];
    for root_pc in 0..12u8 {
        let inv0 = voicing(C3 + root_pc, &intervals, 0);
        assert_eq!(
            recognize_str(&inv0).as_deref(),
            Some(expected_symbol(root_pc, "sus2", root_pc).as_str()),
        );

        let inv1 = voicing(C3 + root_pc, &intervals, 1);
        assert_eq!(
            recognize_str(&inv1).as_deref(),
            Some(expected_symbol(root_pc + 7, "sus4", root_pc + 2).as_str()),
        );

        let inv2 = voicing(C3 + root_pc, &intervals, 2);
        assert_eq!(
            recognize_str(&inv2).as_deref(),
            Some(expected_symbol(root_pc + 7, "sus4", root_pc + 7).as_str()),
        );
    }
}

#[test]
fn sus4_triads_all_keys_and_inversions() {
    // Xsus4 shares pitch classes with (X+5)sus2:
    //   inv 0 (bass = X):   bass is root -> Xsus4
    //   inv 1 (bass = X+5): bass is root of sus2 -> (X+5)sus2
    //   inv 2 (bass = X+7): nearest valid root above bass is X (+5) -> Xsus4/(X+7)
    let intervals = [0, 5, 7];
    for root_pc in 0..12u8 {
        let inv0 = voicing(C3 + root_pc, &intervals, 0);
        assert_eq!(
            recognize_str(&inv0).as_deref(),
            Some(expected_symbol(root_pc, "sus4", root_pc).as_str()),
        );

        let inv1 = voicing(C3 + root_pc, &intervals, 1);
        assert_eq!(
            recognize_str(&inv1).as_deref(),
            Some(expected_symbol(root_pc + 5, "sus2", root_pc + 5).as_str()),
        );

        let inv2 = voicing(C3 + root_pc, &intervals, 2);
        assert_eq!(
            recognize_str(&inv2).as_deref(),
            Some(expected_symbol(root_pc, "sus4", root_pc + 7).as_str()),
        );
    }
}

// ---- Step 3: Seventh chords (all 12 keys, all 4 inversions) ----
//
// Intervals from root (semitones):
//   Dominant 7th   ("7"):      0, 4, 7, 10
//   Major 7th      ("maj7"):   0, 4, 7, 11
//   Minor 7th      ("m7"):     0, 3, 7, 10
//   Half-dim 7th   ("m7(b5)"): 0, 3, 6, 10
//   Diminished 7th ("dim7"):   0, 3, 6, 9  (symmetric every 3 semitones)

#[test]
fn dominant_7th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7, 10], "7");
}

#[test]
fn major_7th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7, 11], "maj7");
}

#[test]
fn minor_7th_all_keys_and_inversions() {
    // Xm7 shares pitch classes with (X+3)6 (e.g. Am7 == C6):
    //   inv 0 (bass = X):    bass is root -> Xm7
    //   inv 1 (bass = X+3):  bass is root of (X+3)6 -> (X+3)6 (not Xm7/(X+3))
    //   inv 2 (bass = X+7):  nearest valid root above bass is X (+5 vs +8) -> Xm7/(X+7)
    //   inv 3 (bass = X+10): nearest valid root above bass is X (+2 vs +5) -> Xm7/(X+10)
    let intervals = [0, 3, 7, 10];
    for root_pc in 0..12u8 {
        for inv in 0..intervals.len() {
            let notes = voicing(C3 + root_pc, &intervals, inv);
            let bass_pc = (root_pc + intervals[inv]) % 12;
            let expected = if inv == 1 {
                expected_symbol(root_pc + 3, "6", bass_pc)
            } else {
                expected_symbol(root_pc, "m7", bass_pc)
            };
            assert_eq!(
                recognize_str(&notes).as_deref(),
                Some(expected.as_str()),
                "root={} ({root_pc}), inv={inv}, notes={notes:?}",
                NOTE_NAMES[root_pc as usize],
            );
        }
    }
}

#[test]
fn half_diminished_7th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 3, 6, 10], "m7(b5)");
}

#[test]
fn diminished_7th_all_keys_and_inversions() {
    // Diminished 7ths are symmetric every 3 semitones (Cdim7 == D#dim7 == F#dim7 == Adim7),
    // so every inversion resolves to a root-position dim7 on the bass.
    let intervals = [0, 3, 6, 9];
    for root_pc in 0..12u8 {
        for inv in 0..intervals.len() {
            let notes = voicing(C3 + root_pc, &intervals, inv);
            let bass_pc = (root_pc + intervals[inv]) % 12;
            let expected = format!("{}dim7", NOTE_NAMES[bass_pc as usize]);
            assert_eq!(
                recognize_str(&notes).as_deref(),
                Some(expected.as_str()),
                "root={} ({root_pc}), inv={inv}, notes={notes:?}",
                NOTE_NAMES[root_pc as usize],
            );
        }
    }
}

// ---- Step 4: Ninth chords (all 12 keys, all inversions) ----
//
// Intervals from root (semitones; 9th = 14 = 2 mod 12):
//   Dominant 9th ("9"):    0, 4, 7, 10, 14
//   Major 9th    ("maj9"): 0, 4, 7, 11, 14
//   Minor 9th    ("m9"):   0, 3, 7, 10, 14
//   Added 9th    ("add9"): 0, 4, 7, 14     (triad + 9th, no 7th)

#[test]
fn dominant_9th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7, 10, 14], "9");
}

#[test]
fn major_9th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7, 11, 14], "maj9");
}

#[test]
fn minor_9th_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 3, 7, 10, 14], "m9");
}

#[test]
fn add9_all_keys_and_inversions() {
    assert_all_keys_and_inversions(&[0, 4, 7, 14], "add9");
}

// ---- Step 5: Major 6th chords & C6 vs Am7/C tie-breaking ----
//
// Intervals from root (semitones):
//   Major 6th ("6"): 0, 4, 7, 9
//
// X6 shares pitch classes with (X+9)m7 (e.g. C6 == Am7):
//   inv 0 (bass = X):   bass is root -> X6 (prefers C6 over Am7/C)
//   inv 1 (bass = X+4): nearest valid root above bass is X+9 (+5 vs +8) -> (X+9)m7/(X+4)
//   inv 2 (bass = X+7): nearest valid root above bass is X+9 (+2 vs +5) -> (X+9)m7/(X+7)
//   inv 3 (bass = X+9): bass is root of (X+9)m7 -> (X+9)m7 (prefers Am7 over C6/A)

#[test]
fn major_6th_all_keys_and_inversions() {
    let intervals = [0, 4, 7, 9];
    for root_pc in 0..12u8 {
        let inv0 = voicing(C3 + root_pc, &intervals, 0);
        assert_eq!(
            recognize_str(&inv0).as_deref(),
            Some(expected_symbol(root_pc, "6", root_pc).as_str()),
        );

        let inv1 = voicing(C3 + root_pc, &intervals, 1);
        assert_eq!(
            recognize_str(&inv1).as_deref(),
            Some(expected_symbol(root_pc + 9, "m7", root_pc + 4).as_str()),
        );

        let inv2 = voicing(C3 + root_pc, &intervals, 2);
        assert_eq!(
            recognize_str(&inv2).as_deref(),
            Some(expected_symbol(root_pc + 9, "m7", root_pc + 7).as_str()),
        );

        let inv3 = voicing(C3 + root_pc, &intervals, 3);
        assert_eq!(
            recognize_str(&inv3).as_deref(),
            Some(expected_symbol(root_pc + 9, "m7", root_pc + 9).as_str()),
        );
    }
}

#[test]
fn c6_vs_am7_tie_breaking() {
    // {C, E, G, A} with C in bass -> C6 (root-position 6th beats Am7/C)
    assert_eq!(recognize_str(&[48, 52, 55, 57]).as_deref(), Some("C6"));
    // {A, C, E, G} with A in bass -> Am7 (root-position m7 beats C6/A)
    assert_eq!(recognize_str(&[45, 48, 52, 55]).as_deref(), Some("Am7"));
    // Other bass notes resolve to nearest candidate root above bass (A)
    assert_eq!(recognize_str(&[52, 55, 57, 60]).as_deref(), Some("Am7/E"));
    assert_eq!(recognize_str(&[55, 57, 60, 64]).as_deref(), Some("Am7/G"));
}
