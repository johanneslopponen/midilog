use eframe::egui::{
    self, FontData, FontFamily, FontId, FontInsert, FontPriority, InsertFontFamily, RichText,
};

fn main() -> eframe::Result {
    let mut name = "Arthur".to_owned();
    let mut age = 42;
    let native_options = eframe::NativeOptions::default();
    eframe::run_ui_native("midilog-ui", native_options, move |ui, _frame| {
        ui.ctx().add_font(FontInsert::new(
            "chord_font",
            FontData::from_static(include_bytes!("assets/lilyjazz-chord.otf")),
            vec![InsertFontFamily {
                family: FontFamily::Name("chord".into()),
                priority: FontPriority::Highest,
            }],
        ));
        egui::CentralPanel::default().show(ui, |ui| {
            let chordfont = FontId::new(28.0, FontFamily::Name("chord".into()));
            ui.heading(
                RichText::new("My egui Application for testing a music font")
                    .font(chordfont.clone()),
            );
            ui.horizontal(|ui| {
                let name_label = ui.label("Your name: ");
                ui.text_edit_singleline(&mut name)
                    .labelled_by(name_label.id);
            });
            ui.add(egui::Slider::new(&mut age, 0..=120).text("age"));
            if ui.button("Increment").clicked() {
                age += 1;
            }
            ui.label(
                RichText::new(format!("Hello '{}', age {}", name, age)).font(chordfont.clone()),
            );
        });
    })
}
