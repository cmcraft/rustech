use eframe::egui;
use egui_multiselect::MultiSelect;
use egui_notify::Toasts;
use egui_extras::{TableBuilder, Column};

use std::collections::HashMap;
use std::u8;

use num_format::{Locale, ToFormattedString};
use tinyfiledialogs::YesNo;

mod rustech_web;
mod rustech_storage;


#[derive(Default)]
pub struct RusTech {
    available_eras: Vec<String>,
    available_eras_temp: Vec<String>,
    available_eras_options: Vec<String>,
    available_eras_max_opt: u8,
    factions: Vec<String>,
    factions_temp: Vec<String>,
    factions_options: Vec<String>,
    factions_max_opt: u8,
    max_bv: String,
    max_cost: String,
    max_intro: String,
    max_tons: String,

    min_bv: String,
    min_cost: String,
    min_intro: String,
    min_tons: String,

    name: String,
    production_eras: Vec<String>,
    production_eras_temp: Vec<String>,
    production_eras_options: Vec<String>,
    production_eras_max_opt: u8,
    roles: Vec<String>,
    roles_temp: Vec<String>,
    roles_options: Vec<String>,
    roles_max_opt: u8,
    rules: Vec<String>,
    rules_temp: Vec<String>,
    rules_options: Vec<String>,
    rules_max_opt: u8,
    sub_types: Vec<String>,
    sub_types_temp: Vec<String>,
    sub_types_options: Vec<String>,
    sub_types_max_opt: u8,
    technologies: Vec<String>,
    technologies_temp: Vec<String>,
    technologies_options: Vec<String>,
    technologies_max_opt: u8,
    unit_types: Vec<String>,
    unit_types_temp: Vec<String>,
    unit_types_options: Vec<String>,
    unit_types_max_opt: u8,

    toasted: bool,
    toasts: Toasts,
    advanced_options: bool,
    query: HashMap<String, Vec<String>>,
    search_result: rustech_web::Response,
    current_unit: Option<rustech_web::Unit>,
    gunnery: u32,
    piloting: u32,
    calculated_bv: f32,
    custom_bv: bool,
    lance: HashMap<usize, rustech_web::Unit>,
    bv_total: u32,
    cost_total: u64,
    tonnage_total: f32,
}

impl RusTech {
    pub fn name() -> &'static str {
        "BattleTech Organizer"
    }
    pub fn new() -> Self {
        Self {
            advanced_options: false,
            available_eras: Vec::new(),
            available_eras_temp: Vec::new(),
            available_eras_options: vec![
               "Age of War".into(),
                "Star League".into(),
                "Early Succession War".into(),
                "Late Succession War - LosTech".into(),
                "Late Succession War - Renaissance".into(),
                "Clan Invasion".into(),
                "Civil War".into(),
                "Jihad".into(),
                "Early Republic".into(),
                "Late Republic".into(),
                "Dark Age".into(),
                "ilClan".into(),
            ],
            available_eras_max_opt: u8::MAX,

            factions: Vec::new(),
            factions_temp: Vec::new(),
            factions_options: vec![
                "Capellan Confederation".into(),
                "ComStar".into(),
                "Draconis Combine".into(),
                "Federated Commonwealth".into(),
                "Federated Suns".into(),
                "Free Rasalhague Republic".into(),
                "Free Worlds League".into(),
                "Inner Sphere General".into(),
                "Lyran Alliance".into(),
                "Lyran Commonwealth".into(),
                "Republic of the Sphere".into(),
                "St. Ives Compact".into(),
                "Tamar Pact".into(),
                "Terran Hegemony".into(),
                "Vesper Marches".into(),
                "Word of Blake".into(),
                
            ],
            factions_max_opt: u8::MAX,
            max_bv: String::new(),
            max_cost: String::new(),
            max_intro: String::new(),
            max_tons: String::new(),
        
            min_bv: String::new(),
            min_cost: String::new(),
            min_intro: String::new(),
            min_tons: String::new(),
        
            name: String::new(),

            production_eras: Vec::new(),
            production_eras_temp: Vec::new(),
            production_eras_options: vec![
                "Age of War".into(),
                "Star League".into(),
                "Early Succession War".into(),
                "Late Succession War - LosTech".into(),
                "Late Succession War - Renaissance".into(),
                "Clan Invasion".into(),
                "Civil War".into(),
                "Jihad".into(),
                "Early Republic".into(),
                "Late Republic".into(),
                "Dark Age".into(),
                "ilClan".into(),
            ],
            production_eras_max_opt: u8::MAX,

            roles: Vec::new(),
            roles_temp: Vec::new(),
            roles_options: vec![
                "Ambusher".into(),
                "Attack".into(),
                "Brawler".into(),
                "Dogfighter".into(),
                "Fast Dogfighter".into(),
                "Fire-Support".into(),
                "Intercepter".into(),
                "Juggernaut".into(),
                "Missle Boat".into(),
                "None".into(),
                "Scout".into(),
                "Skirmisher".into(),
                "Sniper".into(),
                "Striker".into(),
                "Transport".into(),
            ],
            roles_max_opt: u8::MAX,

            rules: Vec::new(),
            rules_temp: Vec::new(),
            rules_options: vec![
                "Introductory".into(),
                "Standard".into(),
                "Advanced".into(),
                "Experimental".into(),
                "Unknown ".into(),
            ],
            rules_max_opt: u8::MAX,

            sub_types: Vec::new(),
            sub_types_temp: Vec::new(),
            sub_types_options: vec![
                "Aerospace Fighter".into(),
                "Airship".into(),
                "Battle Armor".into(),
                "BattleMech".into(),
                "Conventional Fighter".into(),
                "Conventional Infantry - Beast".into(),
                "Conventional Infantry - Foot".into(),
                "Conventional Infantry - Jump".into(),
                "Conventional Infantry - Motorized".into(),
                "Conventional Infantry - Mechanized (Hover)".into(),
                "Conventional Infantry - Mechanized (SCUBA)".into(),
                "Conventional Infantry - Mechanized (Tracked)".into(),
                "Conventional Infantry - Mechanized (VTOL)".into(),
                "Conventional Infantry - Mechanized (Wheeled)".into(),
                "DropShip".into(),
                "Fixed Wing".into(),
                "Fortress".into(),
                "Gun Emplacement".into(),
                "Hover".into(),
                "Hybrid".into(),
                "IndustrialMech".into(),
                "JumpShip".into(),
                "LAM".into(),
                "Large Naval".into(),
                "Mobile Structure".into(),
                "Naval".into(),
                "OmniFighter".into(),
                "OmniMech".into(),
                "OmniVehicle - Fixed Wing".into(),
                "OmniVehicle - Hover".into(),
                "OmniVehicle - Rail".into(),
                "OmniVehicle - Tracked".into(),
                "OmniVehicle - VTOL".into(),
                "OmniVehicle - Wheeled".into(),
                "ProtoMech".into(),
                "QuadVee".into(),
                "Rail".into(),
                "Satellite".into(),
                "Small Craft".into(),
                "Space Station".into(),
                "Standard Building".into(),
                "Submarine".into(),
                "Tracked".into(),
                "VTOL".into(),
                "Warship".into(),
                "Wheeled".into(),
                "WiGE".into(),
            ],
            sub_types_max_opt: u8::MAX,

            technologies: Vec::new(),
            technologies_temp: Vec::new(),
            technologies_options: vec![
                "Inner Sphere".into(),
                "Clan".into(),
                "Mixed".into(),
                "Primitive ".into(),
            ],
            technologies_max_opt: u8::MAX,

            unit_types: Vec::new(),
            unit_types_temp: Vec::new(),
            unit_types_options: vec![
                "BattleMech".into(),
                "Combat Vehicle".into(),
                "Aerospace".into(),
                "Infantry".into(),
                "IndustrialMech".into(),
                "Protomech".into(),
                "Support Vehicle".into(),
                "Advanced Aerospace".into(),
                "Advanced Support".into(),
                "Building".into(),
                "Unknown ".into(),
            ],
            unit_types_max_opt: u8::MAX,
            
            toasted: false,
            toasts: Toasts::default(),
            query: HashMap::new(),
            search_result: rustech_web::Response::default(),
            current_unit: None,
            gunnery: 4,
            piloting: 5,
            custom_bv: false,
            calculated_bv: f32::default(),
            lance: HashMap::new(),
            bv_total: 0,
            cost_total: 0,
            tonnage_total: 0.0,
        }
    }
}

impl eframe::App for RusTech {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_pixels_per_point(1.5);

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::Grid::new("unit_details_bottom_grid").show(ui, |ui|{
                if ui.button("Quit").clicked() {
                    std::process::exit(0);
                }
                if ui.button(format!("Load Lance")).clicked(){
                                
                    let filename: String = rustech_storage::open_file();
                    if filename != "null".to_string(){
                        self.lance = rustech_storage::file_to_data(&filename).expect("We're fucked!");
                    }
                }
            });
        });
        egui::TopBottomPanel::bottom("bottom_panel").show(ctx, |ui| {
            egui::Grid::new("search_grid").min_col_width(100.0).striped(true).show(ui, |ui|{
                ui.label("Variant or Model:");
                let name_box = ui.text_edit_singleline(&mut self.name);
                if name_box.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)){
                    self.query.insert("Name".to_string(), Vec::from([self.name.clone()]));
                    self.search_result = rustech_web::retrieve_html(self.query.clone());
                } else if name_box.lost_focus() {
                    self.query.insert("Name".to_string(), Vec::from([self.name.clone()]));
                };
                ui.end_row();

                ui.label("Min Tonnage:");
                if ui.text_edit_singleline(&mut self.min_tons).changed(){
                    self.query.insert("MinTons".to_string(), Vec::from([self.min_tons.clone()]));
                };
                ui.label("Max Tonnage:");
                if ui.text_edit_singleline(&mut self.max_tons).changed(){
                    self.query.insert("MaxTons".to_string(), Vec::from([self.max_tons.clone()]));
                };
                ui.end_row();

                ui.label("Min BV:");
                if ui.text_edit_singleline(&mut self.min_bv).changed(){
                    self.query.insert("MinBV".to_string(), Vec::from([self.min_bv.clone()]));
                };
                ui.label("Max BV:");
                if ui.text_edit_singleline(&mut self.max_bv).changed(){
                    self.query.insert("MaxBV".to_string(), Vec::from([self.max_bv.clone()]));
                };
                ui.end_row();

                ui.label("Min Intro:");
                if ui.text_edit_singleline(&mut self.min_intro).changed(){
                    self.query.insert("MinIntro".to_string(), Vec::from([self.min_intro.clone()]));
                };
                ui.label("Max Intro:");
                if ui.text_edit_singleline(&mut self.max_intro).changed(){
                    self.query.insert("MaxIntro".to_string(), Vec::from([self.max_intro.clone()]));
                };
                ui.end_row();

                ui.label("Min Cost:");
                if ui.text_edit_singleline(&mut self.min_cost).changed(){
                    self.query.insert("MinCost".to_string(), Vec::from([self.min_cost.clone()]));
                };
                ui.label("Max Cost:");
                if ui.text_edit_singleline(&mut self.max_cost).changed(){
                    self.query.insert("MaxCost".to_string(), Vec::from([self.max_cost.clone()]));
                };
                ui.end_row();

                if ui.button("Search").clicked() {
                    self.search_result = rustech_web::retrieve_html(self.query.clone());
                }
                if ui.button("Advanced Options").clicked(){
                    self.advanced_options = true;
                }
                ui.end_row();

            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.advanced_options {
                self.show_advanced_options(ctx);
            }
            if self.current_unit.is_some(){
                self.show_unit_details(ctx);
            }
            if !self.lance.is_empty(){
                self.show_lance(ctx);
            }
            if self.custom_bv {
                self.edit_skills(ctx);
            }
            if self.search_result.units.is_empty(){
                // nothing?
            } else{
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Grid::new("result_grid").show(ui, |ui|{
                        for mut unit in self.search_result.units.clone(){
                            if ui.add(egui::Label::new(&unit.name).sense(egui::Sense::click())).clicked(){
                                unit.default_skills = Some(HashMap::from([("Gunnery".to_string(), 4 as u32), ("Piloting".to_string(), 5 as u32)]));
                                self.current_unit = Some(unit);
                            };
                            ui.end_row();
                        }
                    });
                });
            }
        });
    }
}

impl RusTech {
    fn integer_edit_field(ui: &mut egui::Ui, value: &mut u32) -> egui::Response {
        let mut tmp_value = format!("{}", value);
        let res = ui.text_edit_singleline(&mut tmp_value);
        if let Ok(result) = tmp_value.parse() {
            *value = result;
        }
        res
    }

    fn get_bv_multiplier(gunnery: &u32, piloting: &u32) -> f32 {

        //  0    1    2    3    4    5    6    7     8
        //0 2.42 2.31 2.21 2.10 1.93 1.75 1.68 1.590 1.500
        //1 2.21 2.11 2.02 1.92 1.76 1.60 1.54 1.446 1.380
        //2 1.93 1.85 1.76 1.68 1.54 1.40 1.35 1.280 1.210
        //3 1.66 1.58 1.51 1.44 1.32 1.20 1.16 1.100 1.040
        //4 1.38 1.32 1.26 1.20 1.10 1.00 0.95 0.900 0.850
        //5 1.31 1.19 1.13 1.08 0.99 0.90 0.86 0.810 0.770
        //6 1.24 1.12 1.07 1.02 0.94 0.85 0.81 0.770 0.720
        //7 1.17 1.06 1.01 0.96 0.88 0.80 0.76 0.720 0.680
        //8 1.10 0.99 0.95 0.90 0.83 0.75 0.71 0.680 0.640
        let bv_table: HashMap<(u32,u32), f32> = HashMap::from([
            ((0,0), 2.42 ),((0,1), 2.31 ),((0,2), 2.21 ),((0,3), 2.10 ),((0,4), 1.93 ),((0,5), 1.75 ),((0,6), 1.68 ),((0,7), 1.590 ),((0,8), 1.500 ),
            ((1,0), 2.21 ),((1,1), 2.11 ),((1,2), 2.02 ),((1,3), 1.92 ),((1,4), 1.76 ),((1,5), 1.60 ),((1,6), 1.54 ),((1,7), 1.446 ),((1,8), 1.380 ),
            ((2,0), 1.93 ),((2,1), 1.85 ),((2,2), 1.76 ),((2,3), 1.68 ),((2,4), 1.54 ),((2,5), 1.40 ),((2,6), 1.35 ),((2,7), 1.280 ),((2,8), 1.210 ),
            ((3,0), 1.66 ),((3,1), 1.58 ),((3,2), 1.51 ),((3,3), 1.44 ),((3,4), 1.32 ),((3,5), 1.20 ),((3,6), 1.16 ),((3,7), 1.100 ),((3,8), 1.040 ),
            ((4,0), 1.38 ),((4,1), 1.32 ),((4,2), 1.26 ),((4,3), 1.20 ),((4,4), 1.10 ),((4,5), 1.00 ),((4,6), 0.95 ),((4,7), 0.900 ),((4,8), 0.850 ),
            ((5,0), 1.31 ),((5,1), 1.19 ),((5,2), 1.13 ),((5,3), 1.08 ),((5,4), 0.99 ),((5,5), 0.90 ),((5,6), 0.86 ),((5,7), 0.810 ),((5,8), 0.770 ),
            ((6,0), 1.24 ),((6,1), 1.12 ),((6,2), 1.07 ),((6,3), 1.02 ),((6,4), 0.94 ),((6,5), 0.85 ),((6,6), 0.81 ),((6,7), 0.770 ),((6,8), 0.720 ),
            ((7,0), 1.17 ),((7,1), 1.06 ),((7,2), 1.01 ),((7,3), 0.96 ),((7,4), 0.88 ),((7,5), 0.80 ),((7,6), 0.76 ),((7,7), 0.720 ),((7,8), 0.680 ),
            ((8,0), 1.10 ),((8,1), 0.99 ),((8,2), 0.95 ),((8,3), 0.90 ),((8,4), 0.83 ),((8,5), 0.75 ),((8,6), 0.71 ),((8,7), 0.680 ),((8,8), 0.640 ),]);

        let multiplier = bv_table.get(&(gunnery.clone(), piloting.clone())).unwrap().to_owned();

        return multiplier;
    }

    fn show_advanced_options(&mut self, ctx: &egui::Context){
        let viewport_id = egui::ViewportId::from_hash_of(format!("advanced_options_viewport"));
        let viewport_builder = egui::ViewportBuilder::default()
            .with_inner_size((340.0, 800.0))
            .with_title(format!("Advanced Options"));

        // This function is like eframe::App::update, except it can access ExampleApp as well
        let viewport_cb = |ctx: &egui::Context, _| {
            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.label("Rules:");
                    ui.add(MultiSelect::new(
                        format!("Rules: {}", &self.rules_max_opt),
                        &mut self.rules_temp,
                        &mut self.rules,
                        &self.rules_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.rules_max_opt,
                        &mut self.toasted,
                    ));
                    if self.rules.is_empty() {
                        self.query.remove("Rules");
                    } else {
                        self.query.insert("Rules".to_string(), self.rules.clone());
                    }

                    ui.label("Technology:");
                    ui.add(MultiSelect::new(
                        format!("Technology: {}", &self.technologies_max_opt),
                        &mut self.technologies_temp,
                        &mut self.technologies,
                        &self.technologies_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.technologies_max_opt,
                        &mut self.toasted,
                    ));
                    if self.technologies.is_empty(){
                        self.query.remove("Technologies");
                    }else{
                        self.query.insert("Technologies".to_string(), self.technologies.clone());
                    }

                    ui.label("Production Eras:");
                    ui.add(MultiSelect::new(
                        format!("Production Eras: {}", &self.production_eras_max_opt),
                        &mut self.production_eras_temp,
                        &mut self.production_eras,
                        &self.production_eras_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.production_eras_max_opt,
                        &mut self.toasted,
                    ));
                    if self.production_eras.is_empty(){
                        self.query.remove("Eras");
                    } else{
                        self.query.insert("Eras".to_string(), self.production_eras.clone());
                    }

                    ui.label("Availability Eras:");
                    ui.add(MultiSelect::new(
                        format!("Availability Eras: {}", &self.available_eras_max_opt),
                        &mut self.available_eras_temp,
                        &mut self.available_eras,
                        &self.available_eras_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.available_eras_max_opt,
                        &mut self.toasted,
                    ));
                    if self.available_eras.is_empty(){
                        self.query.remove("AvailableEras");
                    }else{
                        self.query.insert("AvailableEras".to_string(), self.available_eras.clone());
                    }

                    ui.label("Unit Types:");
                    ui.add(MultiSelect::new(
                        format!("Unit Types: {}", &self.unit_types_max_opt),
                        &mut self.unit_types_temp,
                        &mut self.unit_types,
                        &self.unit_types_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.unit_types_max_opt,
                        &mut self.toasted,
                    ));
                    if self.unit_types.is_empty() {
                        self.query.remove("Types");
                    }else{
                        self.query.insert("Types".to_string(), self.unit_types.clone());
                    }

                    ui.label("Sub Types:");
                    ui.add(MultiSelect::new(
                        format!("Sub Types: {}", &self.sub_types_max_opt),
                        &mut self.sub_types_temp,
                        &mut self.sub_types,
                        &self.sub_types_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.sub_types_max_opt,
                        &mut self.toasted,
                    ));
                    if self.sub_types.is_empty(){
                        self.query.remove("SubTypes");
                    }else{
                        self.query.insert("SubTypes".to_string(), self.sub_types.clone());
                    }

                    ui.label("Factions:");
                    ui.add(MultiSelect::new(
                        format!("Factions: {}", &self.factions_max_opt),
                        &mut self.factions_temp,
                        &mut self.factions,
                        &self.factions_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.factions_max_opt,
                        &mut self.toasted,
                    ));
                    if self.factions.is_empty(){
                        self.query.remove("Factions");
                    }else{
                        self.query.insert("Factions".to_string(), self.factions.clone());
                    }

                    ui.label("Roles:");
                    ui.add(MultiSelect::new(
                        format!("Roles: {}", &self.roles_max_opt),
                        &mut self.roles_temp,
                        &mut self.roles,
                        &self.roles_options,
                        |ui, _text| ui.selectable_label(false, _text),
                        &self.roles_max_opt,
                        &mut self.toasted,
                    ));
                    if self.roles.is_empty(){
                        self.query.remove("Roles");
                    }else{
                        self.query.insert("Roles".to_string(), self.roles.clone());
                    }
                });
            });

            if self.toasted {
                let caption = "Too many selections!";
                self.toasts.custom(
                    caption,
                    egui_phosphor::regular::LIGHTBULB.to_owned(),
                    egui::Color32::from_rgba_premultiplied(0, 255, 0, 255),
                );
                self.toasted = false;
            }

            self.toasts.show(ctx);

            egui::TopBottomPanel::bottom("advanced_bottom_panel").show(ctx, |ui| {
                if ui.button("Close").clicked()
                || ctx.input(|i| i.viewport().close_requested()){
                    self.advanced_options = false;
                }
            });
        };
        ctx.show_viewport_immediate(viewport_id, viewport_builder, viewport_cb);
    }

    fn show_unit_details(&mut self, ctx: &egui::Context){
        let unit: rustech_web::Unit = self.current_unit.as_ref().unwrap().clone();
        let viewport_id = egui::ViewportId::from_hash_of(format!("unit_details"));
        let viewport_builder = egui::ViewportBuilder::default()
            .with_inner_size((200.0, 390.0))
            .with_title(format!("Unit Details: {}", &unit.name));

        // This function is like eframe::App::update, except it can access ExampleApp as well
        let viewport_cb = |ctx: &egui::Context, _| {
            egui::CentralPanel::default().show(ctx, |ui| {
                TableBuilder::new(ui)
                    .column(Column::auto().resizable(false))
                    .column(Column::remainder())
                    .body(|mut body| {
                        
                            body.row(30.0, |mut row| {
                                row.col(|ui| {
                                    ui.label("ID: ");
                                    ui.label("Class: ");
                                    ui.label("Variant: ");
                                    ui.label("Tonnage: ");
                                    ui.label("Gunnery: ");
                                    ui.label("Piloting: ");
                                    ui.label("Battle Value: ");
                                    ui.label("Role: ");
                                    ui.label("Technology: ");
                                    ui.label("Cost: ");
                                    ui.label("Rules: ");
                                    ui.label("Date Introduced: ");
                                    ui.label("Unit Type: ");
                                });
                                row.col(|ui| {
                                    ui.label(&unit.id.to_string());
                                    ui.label(&unit.class);
                                    ui.label(unit.variant.as_ref().unwrap());
                                    ui.label(&unit.formated_tonnage);
                                    ui.label(match &unit.current_skills {
                                        Some(skills) => skills["Gunnery"].to_string(),
                                        None => match &unit.default_skills {
                                            Some(skills) => skills["Gunnery"].to_string(),
                                            None => "4".to_string(),
                                        },
                                    });
                                    ui.label(match &unit.current_skills {
                                        Some(skills) => skills["Piloting"].to_string(),
                                        None => match &unit.default_skills {
                                            Some(skills) => skills["Piloting"].to_string(),
                                            None => "5".to_string(),
                                        },
                                    });
                                    ui.label(match unit.current_battle_value {
                                        Some(bv) => bv.to_formatted_string(&Locale::en),
                                        None => unit.default_battle_value.to_formatted_string(&Locale::en),
                                    });
                                    ui.label(unit.role.name.as_ref().unwrap());
                                    ui.label(&unit.technology.name);
                                    ui.label(&unit.cost.to_formatted_string(&Locale::en));
                                    ui.label(&unit.rules);
                                    ui.label(&unit.date_introduced);
                                    ui.label(&unit.unit_type.name);
                                });
                            });
                        
                    });
            });

            egui::TopBottomPanel::bottom("unit_details_bottom_panel").show(ctx, |ui| {
                egui::Grid::new("unit_details_bottom_grid").show(ui, |ui|{
                    if ui.button("Close").clicked()
                    || ctx.input(|i| i.viewport().close_requested()){
                        self.custom_bv = false;
                        self.current_unit = None;
                    }
                    if ui.button("Add").clicked(){
                        let mut id: usize = 1;
                        while self.lance.contains_key(&id){
                            id = &id + 1;
                        }
                    self.lance.insert(id, self.current_unit.as_ref().unwrap().clone());
                    }
                    if ui.button("Edit Skills").clicked(){
                        self.custom_bv = true;
                    }
                });
            });
        };
        ctx.show_viewport_immediate(viewport_id, viewport_builder, viewport_cb);
    }

    fn edit_skills(&mut self, ctx: &egui::Context){
        let mut unit: rustech_web::Unit = self.current_unit.as_ref().unwrap().clone();

        let viewport_id = egui::ViewportId::from_hash_of(format!("edit_unit_details"));
        let viewport_builder = egui::ViewportBuilder::default()
            .with_inner_size((200.0, 390.0))
            .with_title(format!("Edit Unit Details: {}", &unit.name));

        let viewport_cb = |ctx: &egui::Context, _| { 
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.label("Default Battle Value: ");
                ui.label(unit.default_battle_value.to_string());

                ui.label("Gunnery: ");
                Self::integer_edit_field(ui, &mut self.gunnery);
                
                ui.label("Piloting: ");
                Self::integer_edit_field(ui, &mut self.piloting);
                
                
                //if ui.button("Calculate").clicked(){
                    if self.gunnery < 9 && self.piloting < 9{
                        self.calculated_bv = &(unit.default_battle_value as f32) * &Self::get_bv_multiplier(&self.gunnery,&self.piloting).clone();
                    } else {
                        ui.label(egui::RichText::new("Skills must be between 0 and 8").color(egui::Color32::from_rgb(255, 50, 50)));
                    }
                //}

                ui.label("Calculated Battle Value: ");
                ui.label(format!("{}", self.calculated_bv.round()));
            });

            if self.toasted {
                let caption = "Skills: 0-8";
                self.toasts.custom(
                    caption,
                    egui_phosphor::regular::LIGHTBULB.to_owned(),
                    egui::Color32::from_rgba_premultiplied(0, 255, 0, 255),
                );
                self.toasted = false;
            }
            self.toasts.show(ctx);

            egui::TopBottomPanel::bottom("edit_unit_details_bottom_panel").show(ctx, |ui| {
                egui::Grid::new("edit_unit_details_bottom_grid").show(ui, |ui|{
                    if ui.button("Close").clicked(){
                        self.custom_bv = false;
                    }
                    if ui.button("Save").clicked(){
                        let default = &mut HashMap::from([("Gunnery".to_string(), 4 as u32), ("Piloting".to_string(), 5 as u32)]);
                        let skills = unit.current_skills.as_mut().unwrap_or(default);
                        skills.insert("Gunnery".to_string(), self.gunnery);
                        skills.insert("Piloting".to_string(), self.piloting);
                        unit.current_skills = Some(skills.to_owned());
                        unit.current_battle_value = Some(self.calculated_bv.round() as u32);
                        self.current_unit = Some(unit.clone());
                        self.custom_bv = false;
                    }
                });
            });
        };
        ctx.show_viewport_immediate(viewport_id, viewport_builder, viewport_cb);
    }

    fn show_lance(&mut self, ctx: &egui::Context){
        let mut lance: HashMap<usize, rustech_web::Unit> = self.lance.clone();
        let mut cols = lance.len();
        self.bv_total = 0;
        self.cost_total = 0;
        self.tonnage_total = 0.0;
        let viewport_id = egui::ViewportId::from_hash_of(format!("lance"));
        let viewport_builder = egui::ViewportBuilder::default()
            .with_inner_size((450.0, 390.0))
            .with_title(format!("Lance Members: {}", &cols));

        // This function is like eframe::App::update, except it can access ExampleApp as well
        let viewport_cb = |ctx: &egui::Context, _| {
            lance = self.lance.clone();
            egui::TopBottomPanel::top("lance_top_panel").show(ctx, |ui| {
                egui::Grid::new("lance_top_grid").show(ui, |ui|{
                    if ui.button(format!("Save Lance")).clicked(){
                        if YesNo::Yes == rustech_storage::confirm("Do you want to Save your Lance?") {
                            let full_path: String = rustech_storage::save_file();
                            let _ = rustech_storage::data_to_file(&full_path, &lance);
                        }
                    }
                    if ui.button(format!("Load Lance")).clicked(){
                            
                        let filename: String = rustech_storage::open_file();
                        if filename != "null".to_string(){
                            self.lance = rustech_storage::file_to_data(&filename).expect("We're fucked!");
                            cols = lance.len();
                        }
                        
                    }
                    if ui.button("Clear Lance").clicked(){
                        if YesNo::Yes == rustech_storage::confirm("Scrub Lance?"){
                            self.lance.clear();
                        }
                    }
                });
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                TableBuilder::new(ui)
                    .columns(Column::auto().resizable(false), cols + 1)
                    .body(|mut body| {
                            body.row(30.0, |mut row| {
                                row.col(|ui| {
                                    ui.label("ID: ");
                                    ui.label("Class: ");
                                    ui.label("Variant: ");
                                    ui.label("Tonnage: ");
                                    ui.label("Gunnery");
                                    ui.label("Piloting");
                                    ui.label("Battle Value: ");
                                    ui.label("Role: ");
                                    ui.label("Technology: ");
                                    ui.label("Cost: ");
                                    ui.label("Rules: ");
                                    ui.label("Date Introduced: ");
                                    ui.label("Unit Type: ");
                                });
                                for key in lance.keys(){
                                    if let Some(unit) = lance.get(&key){
                                        row.col(|ui| {
                                            ui.label(&unit.id.to_string());
                                            ui.label(&unit.class);
                                            ui.label(unit.variant.as_ref().unwrap());
                                            ui.label(&unit.formated_tonnage);
                                            ui.label(match &unit.current_skills {
                                                Some(skills) => skills["Gunnery"].to_string(),
                                                None => match &unit.default_skills {
                                                    Some(skills) => skills["Gunnery"].to_string(),
                                                    None => "4".to_string(),
                                                },
                                            });
                                            ui.label(match &unit.current_skills {
                                                Some(skills) => skills["Piloting"].to_string(),
                                                None => match &unit.default_skills {
                                                    Some(skills) => skills["Piloting"].to_string(),
                                                    None => "5".to_string(),
                                                },
                                            });
                                            ui.label(match unit.current_battle_value {
                                                Some(bv) => bv.to_formatted_string(&Locale::en),
                                                None => unit.default_battle_value.to_formatted_string(&Locale::en),
                                            });
                                            ui.label(unit.role.name.as_ref().unwrap());
                                            ui.label(&unit.technology.name);
                                            ui.label(&unit.cost.to_formatted_string(&Locale::en));
                                            ui.label(&unit.rules);
                                            ui.label(&unit.date_introduced);
                                            ui.label(&unit.unit_type.name);
                                        });

                                        self.bv_total = match unit.current_battle_value {
                                            Some(bv) => bv +self.bv_total,
                                            None => unit.default_battle_value + self.bv_total,
                                        };
                                        self.cost_total = &self.cost_total + &unit.cost;
                                        self.tonnage_total = &self.tonnage_total + &unit.tonnage;
                                    }
                                }
                            });
                    });
            });

            egui::TopBottomPanel::bottom("lance_bottom_panel").show(ctx, |ui| {
                egui::Grid::new("lance_bottom_grid").show(ui, |ui|{

                    ui.label(format!("Total Battle Value: {}", &self.bv_total));
                    ui.label(format!("Total Tonnage: {}", &self.tonnage_total));
                    ui.label(format!("Total Cost: {}", &self.cost_total.to_formatted_string(&Locale::en)));
                    ui.end_row();
                });
                egui::Grid::new("lance_remove_bottom_grid").show(ui, |ui|{
                    for id in lance.keys(){
                        let variant = &lance.get(id).unwrap().variant.as_ref().unwrap();
                        if ui.button(format!("❌ {variant}")).clicked(){
                            if YesNo::Yes == rustech_storage::confirm(format!("Are you sure you want to remove {variant} from your Lance?").as_str()){
                                self.lance.remove(id);
                            }
                        }
                    }
                    lance = self.lance.clone();
                    ui.end_row();
                    for id in lance.keys(){
                        let variant = &lance.get(id).unwrap().variant.as_ref().unwrap();
                        if ui.button(format!("🔎 {variant}")).clicked(){
                            self.current_unit = lance.get(id).cloned();
                        }
                    }
                });
            });
        };
        ctx.show_viewport_immediate(viewport_id, viewport_builder, viewport_cb);
    }
}