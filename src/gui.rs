use eframe::egui;

pub fn gui() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("Calculator", native_options, Box::new(|cc| Ok(Box::new(CalculatorApp::new(cc)))));
}

#[derive(Default)]
struct CalculatorApp {}

impl CalculatorApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for CalculatorApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("0");

            let spacing = 5.0;
            let columns = 4.0;
            let rows = 5.0;

            let button_width =
                (ui.available_width() - spacing * (columns - 1.0)) / columns;

            let button_height =
                (ui.available_height() - spacing * (rows - 1.0)) / rows;

            ui.spacing_mut().item_spacing = egui::vec2(spacing, spacing);

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [button_width * 2.0 + spacing, button_height],
                        egui::Button::new("C"),
                    );
                    ui.add_sized([button_width, button_height], egui::Button::new("<-"));
                    ui.add_sized([button_width, button_height], egui::Button::new("/"));
                });

                for row in [
                    ["7", "8", "9", "*"],
                    ["4", "5", "6", "-"],
                    ["1", "2", "3", "+"],
                ] {
                    ui.horizontal(|ui| {
                        for label in row {
                            ui.add_sized(
                                [button_width, button_height],
                                egui::Button::new(label),
                            );
                        }
                    });
                }

                ui.horizontal(|ui| {
                    ui.add_sized([button_width, button_height], egui::Button::new("0"));
                    ui.add_sized([button_width, button_height], egui::Button::new("."));
                    ui.add_sized(
                        [button_width * 2.0 + spacing, button_height],
                        egui::Button::new("="),
                    );
                });
            });
        });
    }
}