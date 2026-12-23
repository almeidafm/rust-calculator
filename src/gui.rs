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
            ui.heading("Hello World!");
        });
    }
}