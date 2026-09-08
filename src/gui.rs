use eframe::{egui::{self, WidgetType::DragValue}, wgpu::wgc::{command::PassErrorScope::SetStencilReference, resource::TextureViewNotRenderableReason::Dimension}};
use std::path::*;
use strum::VariantArray;

use crate::ipcstd::{
    self, PackageType,

    };

pub fn launch_gui(){
    let native_options = eframe::NativeOptions::default();
    eframe::run_native("My egui App", native_options, Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))));

}

#[derive(Default)]
struct MyEguiApp {
    step_path: Option<PathBuf>,
    step_path_string: String,
    pub footprint_path: Option<PathBuf>,
    pub footprint_path_string: String,
    pub package: ipcstd::Package,
    package_type_buf: usize,
    epad: bool,

}

impl MyEguiApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            step_path:              None,
            step_path_string:       "".to_owned(),
            footprint_path:         None,
            footprint_path_string:  "".to_owned(),
            ..Default::default()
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


fn build_cad_view_panel(ui: &mut egui::Ui){

    ui.heading("right");
    egui::Panel::top("footprint").show(ui, |ui|{
        ui.heading("Footprint");
    });
    egui::Panel::top("step-model").show(ui, |ui|{
        ui.heading("Step Model");
    });
    egui::Panel::bottom("Save").show(ui, |ui|{
        if ui.add(egui::Button::new("SAVE")).clicked(){
        //TODO: save the footprint and step file
    }
});

}

impl eframe::App for MyEguiApp {
   fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        egui::Panel::right("cad_view").show(ui, |ui| build_cad_view_panel(ui));
        
        egui::Panel::bottom("outputs").show(ui, |ui| build_file_output_panel(ui, &mut self.step_path, &mut self.step_path_string, &mut self.footprint_path, &mut self.footprint_path_string));
        


        /**********************
        Dimension Input pannel
        **********************/

        egui::CentralPanel::default().show(ui, |ui|{
            ui.heading("left");


            egui::ComboBox::from_label("Package").show_index(ui, &mut self.package_type_buf, PackageType::VARIANTS.len(),|i| format!("{:?}", PackageType::VARIANTS[i]));

            //need to make sure this returns correctly
            self.package.package_type = PackageType::from_repr(self.package_type_buf).unwrap_or_else(||{
                self.package_type_buf = 0;
                PackageType::ResC
            });

            ui.group(|ui|{
                ui.add(egui::Label::new("Major Package Dimensions"));
                ui.horizontal( |ui|{
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.d_pin_pin_length)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("Pin-Pin Width (D)"));
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.capital_e_pin_pin_width)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("Pin-Pin Length (E)"));
                });
                ui.horizontal( |ui|{
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.a_height)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("Package Height (A)"));
                });
            });

            ui.group(|ui|{
                ui.add(egui::Label::new("Pin Dimensions"));
                ui.horizontal( |ui|{
                    if self.package.package_type.as_ref(){
                        ui.disable();
                    }
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.l_pin_foot_length)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("# of Pins"));
                    
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.b_pin_width)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("Pin Width (b)"));
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.e_pitch)
                        .suffix(" mm")
                        .min_decimals(2)
                        );
                    ui.add(egui::Label::new("Pin Pitch (e)"));
                });

                if (self.package.package_type != PackageType::ResC){
                    ui.disable();
                }
                ui.horizontal( |ui|{
                    ui.add(egui::DragValue::new(&mut self.package.dimensions.l_pin_foot_length)
                        .suffix(" mm")
                        .min_decimals(2)
                        );

                    ui.add(egui::Label::new("Pin Heel-Toe Length (L)"));
                });
            });


            ui.group(|ui|{
                ui.add(egui::Label::new("Thermal Pad Dimensions"));

                ui.add(egui::Checkbox::new(&mut self.package.dimensions.has_e_pad, "Has E-pad"));
                
                ui.scope(|ui|{

                    if !self.package.dimensions.has_e_pad{
                        ui.disable();
                    }

                    ui.horizontal( |ui|{
                        ui.add(egui::DragValue::new(&mut self.package.dimensions.p_pad_leng)
                            .suffix(" mm")
                            .min_decimals(2)
                            );
                        ui.add(egui::Label::new("Pad Length (p)"));
                        ui.add(egui::DragValue::new(&mut self.package.dimensions.p1_pad_width)
                            .suffix(" mm")
                            .min_decimals(2)
                            );
                        ui.add(egui::Label::new("Pad Width (p1)"));
                    });
                });
            });

        });
       
   }
}