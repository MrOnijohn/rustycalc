use std::os::fd::AsRawFd;

use eframe::egui::{self, TextBuffer};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "rustycalc",
        options,
        Box::new(|_cc| Ok(Box::<CalculatorApp>::default())),
    )
}

struct CalculatorApp {
    display: String,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            display: "0".to_owned(),
        }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(&self.display);

            egui::Grid::new("button_grid").show(ui, |ui| {
                for button in ["<-", "AC", "x^", "+"] {
                    if ui.button(button).clicked() {
                        self.button_pressed(button);
                    }
                }
                ui.end_row();
                for button in ["1", "2", "3", "-"] {
                    if ui.button(button).clicked() {
                        self.button_pressed(button);
                    }
                }
                ui.end_row();
                for button in ["4", "5", "6", "*"] {
                    if ui.button(button).clicked() {
                        self.button_pressed(button);
                    }
                }
                ui.end_row();
                for button in ["7", "8", "9", "/"] {
                    if ui.button(button).clicked() {
                        self.button_pressed(button);
                    }
                }
                ui.end_row();
                for button in ["9", "0", ".", "+/-"] {
                    if ui.button(button).clicked() {
                        self.button_pressed(button);
                    }
                }
            });
        });
    }
}

impl CalculatorApp {
    fn button_pressed(&mut self, button: &str) {
        match button {
            "<-" => {
                if self.display.len() > 1 {
                    self.display.pop();
                } else {
                    self.display = "0".to_owned();
                }
            }
            "AC" => self.display = "0".to_owned(),
            "x^" => self.display.push('^'),
            "+/-" => {
                if self.display.starts_with('-') {
                    self.display.remove(0);
                } else {
                    self.display.insert(0, '-');
                };
            }
            "=" => todo!(),
            "." => todo!(),
            "+" | "-" | "*" | "/" => self.display = format!("{} {} ", self.display, button),
            _ => {
                if self.display == "0" {
                    self.display = button.to_owned()
                } else {
                    self.display.push_str(button);
                }
            }
        }
    }
}
