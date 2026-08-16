use eframe::egui::{self};
use std::path::*;

pub fn launch_gui(){
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))));

}

#[derive(Default)]
struct MyEguiApp {
    pub step_path: Option<PathBuf>,
    pub step_path_string: String,
    pub footprint_path: Option<PathBuf>,
    pub footprint_path_string: String,
}

impl MyEguiApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            step_path:              None,
            step_path_string:       "".to_owned(),
            footprint_path:         None,
            footprint_path_string:  "".to_owned(),
        }
    }
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_global_style.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
}

use rfd::FileDialog;

fn build_file_output_panel(ui: &mut egui::Ui, step_output_dir: &mut Option<PathBuf>, step_path_string: &mut String, footprint_output_dir: &mut Option<PathBuf>, footprint_path_string: &mut String){

    ui.horizontal(|ui|{
        ui.add(egui::TextEdit::singleline(step_path_string)
            .hint_text("STEP File Path")
        );

        if step_path_string.is_empty() {
            *step_output_dir = None;
            
        } else {
            *step_output_dir = Some(PathBuf::from("footprint_path_string"));
        }
        
        if ui.add(egui::Button::new("Browse")).clicked() {
            *step_output_dir = FileDialog::new()
            .set_directory(&step_path_string)
            .pick_folder();
            *step_path_string = step_output_dir.as_ref().map(|value| value.display().to_string()).unwrap_or_default();
        };
    });

    ui.horizontal(|ui|{
        ui.add(egui::TextEdit::singleline(footprint_path_string)
            .hint_text("Footprint File Path")
        );
        
        if footprint_path_string.is_empty() {
            *footprint_output_dir = None;
            
        } else {
            *footprint_output_dir = Some(PathBuf::from("footprint_path_string"));
        }
        
        if ui.add(egui::Button::new("Browse")).clicked() {
            *footprint_output_dir = FileDialog::new()
            .set_directory(&footprint_path_string)
            .pick_folder();
            *footprint_path_string = footprint_output_dir.as_ref().map(|value| value.display().to_string()).unwrap_or_default();
            
        };
        
    });
    
}


impl eframe::App for MyEguiApp {
   fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        egui::Panel::right("cad_view").show(ui, |ui|{
            ui.heading("right");
            egui::Panel::top("footprint").show(ui, |ui|{
                ui.heading("Footprint");
            });
            egui::Panel::top("step-model").show(ui, |ui|{
                ui.heading("Step Model");
            })
        });
        egui::Panel::bottom("outputs").show(ui, |ui| build_file_output_panel(ui, &mut self.step_path, &mut self.step_path_string, &mut self.footprint_path, &mut self.footprint_path_string));
        egui::CentralPanel::default().show(ui, |ui|{
            ui.heading("left");
       });
   }
}