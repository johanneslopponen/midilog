use eframe::egui;

fn main() -> eframe::Result {
    let mut name = "Arthur".to_owned();
    let mut age = 42;
    let native_options = eframe::NativeOptions::default();
    eframe::run_ui_native("midilog-ui", native_options, move |ui, _frame| {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("My egui Application");
            ui.horizontal(|ui| {
                let name_label = ui.label("Your name: ");
                ui.text_edit_singleline(&mut name)
                    .labelled_by(name_label.id);
            });
            ui.add(egui::Slider::new(&mut age, 0..=120).text("age"));
            if ui.button("Increment").clicked() {
                age += 1;
            }
            ui.label(format!("Hello '{name}', age {age}"));
        });
    })
}
