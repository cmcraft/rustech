mod rustech;

use std::sync::Arc;
use eframe::egui;

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 1200.0])
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native(
        rustech::RusTech::name(),
        options,
        Box::new(|cc| {
            let mut font_def = egui::FontDefinitions::default();
            egui_phosphor::add_to_fonts(&mut font_def, egui_phosphor::Variant::Regular);
            for data in font_def.font_data.values_mut() {
                let font_data = Arc::get_mut(data).unwrap();
                font_data.tweak.scale = 1.0;
            }

            cc.egui_ctx.set_fonts(font_def);
            cc.egui_ctx
                .style_mut(|style| style.spacing.item_spacing = egui::vec2(8.0, 5.0));
            Ok(Box::new(rustech::RusTech::new()))
        }),
    )
    .unwrap();
}