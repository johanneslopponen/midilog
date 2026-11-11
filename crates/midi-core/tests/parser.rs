//! Tests for the MIDI parser in midi-core.
//!
//! The parser takes one byte at a time (as they arrive from midir or USB)
//! and returns an event once a complete message has arrived.
//!
//! MIDI background for Note On (3 bytes):
//!   byte 0: status   = 0x90 | channel   (channel 0–15, high nibble 0x9 = Note On)
//!   byte 1: note number (0–127, middle C = 60)
//!   byte 2: velocity  (0–127)

use midi_core::{MidiEvent, Parser};

// ---- Step 1: complete Note On messages ----

#[test]
fn note_on_is_returned_after_third_byte() {
    let mut parser = Parser::new();

    assert_eq!(parser.push(0x90), None);
    assert_eq!(parser.push(60), None);
    assert_eq!(
        parser.push(100),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100
        })
    );
}

#[test]
fn note_on_channel_comes_from_low_nibble_of_status() {
    let mut parser = Parser::new();

    parser.push(0x93);
    parser.push(64);
    assert_eq!(
        parser.push(80),
        Some(MidiEvent::NoteOn {
            channel: 3,
            note: 64,
            velocity: 80
        })
    );
}

#[test]
fn two_note_ons_in_a_row() {
    let mut parser = Parser::new();

    parser.push(0x90);
    parser.push(60);
    assert_eq!(
        parser.push(100),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100
        })
    );

    assert_eq!(parser.push(0x90), None);
    assert_eq!(parser.push(67), None);
    assert_eq!(
        parser.push(90),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 67,
            velocity: 90
        })
    );
}
