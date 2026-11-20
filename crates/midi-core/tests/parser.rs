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

// ---- Step 2: Note Off ----
//
// There are two ways to release a key in MIDI:
//   1. Note Off: status 0x80 | channel, then note and velocity.
//   2. Note On with velocity 0. Many instruments (probably the P-45 too)
//      only send this. It must be parsed as NoteOff with velocity 0.

#[test]
fn note_off_status_gives_note_off() {
    let mut parser = Parser::new();

    assert_eq!(parser.push(0x85), None);
    assert_eq!(parser.push(60), None);
    assert_eq!(
        parser.push(40),
        Some(MidiEvent::NoteOff {
            channel: 5,
            note: 60,
            velocity: 40
        })
    );
}

#[test]
fn note_on_with_velocity_zero_is_note_off() {
    let mut parser = Parser::new();

    parser.push(0x90);
    parser.push(60);
    assert_eq!(
        parser.push(0),
        Some(MidiEvent::NoteOff {
            channel: 0,
            note: 60,
            velocity: 0
        })
    );
}

#[test]
fn press_and_release_same_key() {
    let mut parser = Parser::new();

    parser.push(0x90);
    parser.push(64);
    assert_eq!(
        parser.push(100),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 64,
            velocity: 100
        })
    );

    parser.push(0x80);
    parser.push(64);
    assert_eq!(
        parser.push(64),
        Some(MidiEvent::NoteOff {
            channel: 0,
            note: 64,
            velocity: 64
        })
    );
}

// ---- Step 3: Sustain pedal (Control Change 64) ----

#[test]
fn sustain_pedal_press_is_returned_after_third_byte() {
    let mut parser = Parser::new();

    assert_eq!(parser.push(0xB0), None);
    assert_eq!(parser.push(64), None);
    assert_eq!(
        parser.push(127),
        Some(MidiEvent::ControlChange {
            channel: 0,
            controller: 64,
            value: 127,
        })
    );
}

#[test]
fn sustain_pedal_release_is_returned_with_its_channel() {
    let mut parser = Parser::new();

    assert_eq!(parser.push(0xB3), None);
    assert_eq!(parser.push(64), None);
    assert_eq!(
        parser.push(0),
        Some(MidiEvent::ControlChange {
            channel: 3,
            controller: 64,
            value: 0,
        })
    );
}
