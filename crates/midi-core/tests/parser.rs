//! Tester för MIDI-parsern i midi-core.
//!
//! Parsern tar emot en byte i taget (som de kommer från midir eller USB)
//! och returnerar en händelse när ett komplett meddelande har kommit in.
//!
//! MIDI-bakgrund för Note On (3 bytes):
//!   byte 0: status  = 0x90 | kanal   (kanal 0–15, övre nibble 0x9 = Note On)
//!   byte 1: tonnummer (0–127, mitt-C = 60)
//!   byte 2: velocity  (0–127)

use midi_core::{MidiEvent, Parser};

// ---- Steg 1: kompletta Note On-meddelanden ----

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
