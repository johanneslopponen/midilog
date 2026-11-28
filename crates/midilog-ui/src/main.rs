use eframe::egui::{
    self, FontData, FontFamily, FontId, FontInsert, FontPriority, InsertFontFamily, RichText,
};
use midir::MidiInput;
use std::sync::{Arc, Mutex};

struct MidirCallbackData {
    parser: midi_core::Parser,
    state: chord::NoteState,
    current_chord: Arc<Mutex<Option<chord::Chord>>>,
    ctx: egui::Context,
}

struct MidiLogApp {
    current_chord: Arc<Mutex<Option<chord::Chord>>>,
    _connection: midir::MidiInputConnection<MidirCallbackData>,
}

impl MidiLogApp {
    fn new(context: &eframe::CreationContext<'_>) -> Self {
        context.egui_ctx.add_font(FontInsert::new(
            "chord_font",
            FontData::from_static(include_bytes!("assets/lilyjazz-chord.otf")),
            vec![InsertFontFamily {
                family: FontFamily::Name("chord".into()),
                priority: FontPriority::Highest,
            }],
        ));
        let input = MidiInput::new("midilog").expect("Could not create MIDI-Input");
        let ports = input.ports();
        for port in &ports {
            let name = input.port_name(port).expect("Could not get port name");
            println!("{name}");
        }
        let port = ports.first().expect("No MIDI port available");

        let current_chord = Arc::new(Mutex::new(None));
        let callback_data = MidirCallbackData {
            parser: midi_core::Parser::new(),
            state: chord::NoteState::new(),
            current_chord: Arc::clone(&current_chord),
            ctx: context.egui_ctx.clone(),
        };

        let _connection = input
            .connect(port, "Piano", feed_event, callback_data)
            .expect("Failed to connect to MIDI port");

        Self {
            current_chord,
            _connection,
        }
    }
}

impl eframe::App for MidiLogApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let chord = *self.current_chord.lock().unwrap();
        let chord_font = FontId::new(28.0, FontFamily::Name("chord".into()));

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(RichText::new("Chord Analyzer").font(chord_font.clone()));
            if let Some(chord) = chord {
                ui.heading(RichText::new(format!("{chord}")).font(chord_font));
            }
        });
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "midilog-ui",
        native_options,
        Box::new(|cc| Ok(Box::new(MidiLogApp::new(cc)))),
    )
}
fn feed_event(_time: u64, bytes: &[u8], data: &mut MidirCallbackData) -> () {
    for &byte in bytes {
        if let Some(event) = data.parser.push(byte) {
            data.state.update_held(event);
            *data.current_chord.lock().unwrap() = chord::Chord::recognize(&data.state);
            data.ctx.request_repaint();
        }
    }
}
