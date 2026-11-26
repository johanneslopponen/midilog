//! Platform-independent MIDI parsing.
//!
//! No IO here: the crate takes bytes and returns events.
//! Timestamps are passed in from outside (e.g. microseconds from midir or embassy-time).

#![cfg_attr(not(test), no_std)]

/// A parsed MIDI event. Extend as needed.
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

/// An event with a timestamp in microseconds.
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

// TODO Change IF statements to a match statement
impl Parser {
    pub fn new() -> Self {
        Self {
            data: [None; 2],
            status: None,
        }
    }
    pub fn push(&mut self, byte: u8) -> Option<MidiEvent> {
        if byte >= 0xF8 {
            // ignore timing clock
            return None;
        }
        if is_status(byte) {
            self.status = Some(byte);
            return None;
        }
        match self.status {
            None => None,
            Some(status) => {
                // Handle the case where we have a status byte
                match status & 0xF0 {
                    0x80 => {
                        // Note Off
                        if self.data[0].is_none() {
                            self.data[0] = Some(byte);
                            None
                        } else {
                            self.data[1] = Some(byte);
                            let event = Some(MidiEvent::NoteOff {
                                channel: status & 0x0F,
                                note: self.data[0]?,
                                velocity: self.data[1]?,
                            });
                            self.data = [None; 2];
                            event
                        }
                    }
                    0x90 => {
                        // Note On
                        if self.data[0].is_none() {
                            self.data[0] = Some(byte);
                            None
                        } else {
                            self.data[1] = Some(byte);
                            // If velocity is 0, treat as NoteOff
                            if self.data[1]? == 0 {
                                let event = Some(MidiEvent::NoteOff {
                                    channel: status & 0x0F,
                                    note: self.data[0]?,
                                    velocity: self.data[1]?,
                                });
                                self.data = [None; 2];
                                return event;
                            }
                            let event = Some(MidiEvent::NoteOn {
                                channel: status & 0x0F,
                                note: self.data[0]?,
                                velocity: self.data[1]?,
                            });
                            self.data = [None; 2];
                            event
                        }
                    }
                    0xB0 => {
                        // Control Change
                        if self.data[0].is_none() {
                            self.data[0] = Some(byte);
                            None
                        } else {
                            self.data[1] = Some(byte);
                            let event = Some(MidiEvent::ControlChange {
                                channel: status & 0x0f,
                                controller: self.data[0]?,
                                value: self.data[1]?,
                            });
                            self.data = [None; 2];
                            event
                        }
                    }
                    _ => None,
                }
            }
        }
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self::new()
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
