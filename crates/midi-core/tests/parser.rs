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

// ---- Step 3: Control Change ----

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

#[test]
fn all_control_change_controllers_are_returned() {
    let mut parser = Parser::new();

    for controller in 0..128 {
        let channel = controller % 16;
        let value = 127 - controller;

        assert_eq!(parser.push(0xB0 | channel), None);
        assert_eq!(parser.push(controller), None);
        assert_eq!(
            parser.push(value),
            Some(MidiEvent::ControlChange {
                channel,
                controller,
                value,
            })
        );
    }
}

#[test]
fn unsupported_midi_messages_are_ignored() {
    let mut parser = Parser::new();
    let unsupported_channel_messages: &[(u8, &[u8])] = &[
        (0xA0, &[60, 100]), // Polyphonic Key Pressure
        (0xC0, &[10]),      // Program Change
        (0xD0, &[100]),     // Channel Pressure
        (0xE0, &[0, 64]),   // Pitch Bend
    ];

    for channel in 0..16 {
        for &(status, data) in unsupported_channel_messages {
            let status = status | channel;
            assert_eq!(parser.push(status), None, "status {status:#04x}");
            for &byte in data {
                assert_eq!(parser.push(byte), None, "status {status:#04x}");
            }
        }
    }

    let system_messages: &[&[u8]] = &[
        &[0xF0, 0x7D, 0x01, 0xF7], // System Exclusive
        &[0xF1, 0x12],             // MIDI Time Code Quarter Frame
        &[0xF2, 0x01, 0x02],       // Song Position Pointer
        &[0xF3, 0x03],             // Song Select
        &[0xF6],                   // Tune Request
        &[0xF8],                   // Timing Clock
        &[0xFA],                   // Start
        &[0xFB],                   // Continue
        &[0xFC],                   // Stop
        &[0xFE],                   // Active Sensing
        &[0xFF],                   // System Reset
    ];
    for &message in system_messages {
        for &byte in message {
            assert_eq!(parser.push(byte), None, "message {message:02X?}");
        }
    }

    // Real-time bytes can arrive between the bytes of a Note On.
    assert_eq!(parser.push(0x90), None);
    assert_eq!(parser.push(0xF8), None);
    assert_eq!(parser.push(60), None);
    assert_eq!(parser.push(0xFE), None);
    assert_eq!(
        parser.push(100),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100,
        })
    );
}

#[test]
fn unsupported_message_after_note_on_does_not_reuse_old_status() {
    let mut parser = Parser::new();

    // First, establish a valid status byte with a normal Note On.
    assert_eq!(parser.push(0x90), None);
    assert_eq!(parser.push(60), None);
    assert_eq!(
        parser.push(100),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100,
        })
    );

    // Unsupported non-realtime messages clear/replace the previous status,
    // so their data bytes must be ignored instead of parsed as Note On.
    for byte in [0xE0, 0, 64] {
        assert_eq!(parser.push(byte), None, "Pitch Bend byte {byte:#04x}");
    }
    for byte in [0xC0, 10] {
        assert_eq!(parser.push(byte), None, "Program Change byte {byte:#04x}");
    }
    for byte in [0xF0, 0x7D, 0x01, 0xF7] {
        assert_eq!(parser.push(byte), None, "SysEx byte {byte:#04x}");
    }

    // A subsequent valid Note On should still be parsed normally.
    assert_eq!(parser.push(0x90), None);
    assert_eq!(parser.push(64), None);
    assert_eq!(
        parser.push(90),
        Some(MidiEvent::NoteOn {
            channel: 0,
            note: 64,
            velocity: 90,
        })
    );
}
