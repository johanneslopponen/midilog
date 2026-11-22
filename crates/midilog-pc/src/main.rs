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
    let _connection = input.connect(port, "Piano", print_event, parser);
    loop {
        io::stdin().read_line(&mut buffer).expect("Expected input");
        if !buffer.is_empty() {
            return ();
        }
    }
}

fn print_event(time: u64, bytes: &[u8], parser: &mut midi_core::Parser) -> () {
    for byte in bytes {
        if let Some(event) = parser.push(*byte) {
            println!("{time}{},{:?}", "µs", event)
        }
    }
}
