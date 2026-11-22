use chord::ChordQuality;
use midir::MidiInput;
use std::io;

fn main() {
    let input = MidiInput::new("midilog").expect("Could not create MIDI-Input");
    let ports = input.ports();
    for port in &ports {
        let name = input.port_name(port).expect("Could not get port name");
        println!("{name}");
        println!("{}", port.id());
    }
    if ports.is_empty() {
        eprintln!("No available ports");
        panic!("No MIDI port available");
    }
    let mut buffer = String::new();

    let port = &ports[0];
    let parser = midi_core::Parser::new();
    let state = chord::NoteState::new();
    let _connection = input.connect(port, "Piano", feed_event, (parser, state));
    loop {
        io::stdin().read_line(&mut buffer).expect("Expected input");
        if !buffer.is_empty() {
            return ();
        }
    }
}

fn feed_event(
    _time: u64,
    bytes: &[u8],
    (parser, state): &mut (midi_core::Parser, chord::NoteState),
) -> () {
    for byte in bytes {
        if let Some(event) = parser.push(*byte) {
            state.update_held(event);
            let class = state.pitch_classes();
            let quality = ChordQuality::lookup(class);
            println!("{:?}", quality);
        }
    }
}
