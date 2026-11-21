use std::io;

use midir::MidiInput;

fn main() {
    let input = MidiInput::new("midilog").expect("Could not create MIDI-Input");
    let ports = input.ports();
    for port in &ports {
        let name = input.port_name(port).expect("Could not get port name");
        println!("{name}");
        println!("{}", port.id());
    }
    if ports.is_empty() {
        println!("No available ports")
    }
    let mut buffer = String::new();
    
    loop {
        io::stdin().read_line(&mut buffer).expect("Expected input");
        if !buffer.is_empty() {
            return ()
        }
    }
}
