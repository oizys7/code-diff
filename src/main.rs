 mod app;
 mod git_source;
 mod state;
 mod view;

 fn main() -> Result<(), eframe::Error> {
     let options = eframe::NativeOptions {
         viewport: egui::ViewportBuilder::default()
             .with_inner_size([1200.0, 800.0]),
         ..Default::default()
     };

     eframe::run_native(
         "code-diff",
         options,
         Box::new(|cc| {
             let mut fonts = egui::FontDefinitions::default();

             if let Ok(data) = std::fs::read(r"C:\Windows\Fonts\simhei.ttf") {
                 fonts.font_data.insert(
                     "simhei".into(),
                     std::sync::Arc::new(egui::FontData::from_owned(data)),
                 );
                 if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                     list.push("simhei".into());
                 }
                 if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                     list.push("simhei".into());
                 }
             }

             if let Ok(data) = std::fs::read("JetBrainsMono-Regular.ttf") {
                 fonts.font_data.insert(
                     "jetbrains-mono".into(),
                     std::sync::Arc::new(egui::FontData::from_owned(data)),
                 );
                 if let Some(list) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                     list.insert(0, "jetbrains-mono".into());
                 }
             }

             cc.egui_ctx.set_fonts(fonts);
             cc.egui_ctx.set_debug_on_hover(true);
             Ok(Box::new(app::App::default()))
         }),
     )
 }
