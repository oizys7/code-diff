 use crate::app::App;
 use crate::state::FileStatus;
 
pub fn show(ui: &mut egui::Ui, app: &mut App) {
    ui.label("Changed Files");
    ui.add_space(3.0);
    ui.separator();
    ui.add_space(3.0);

    let _ = egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;

             for (i, file) in app.files.iter().enumerate() {
                 let is_selected = app.selected_file_index == Some(i);
                 let (icon, color) = match file.status {
                     FileStatus::Added => ("+", egui::Color32::GREEN),
                     FileStatus::Modified => ("~", egui::Color32::from_rgb(230, 180, 0)),
                     FileStatus::Deleted => ("-", egui::Color32::RED),
                 };

                 ui.horizontal(|ui| {
                     ui.colored_label(color, icon);
                     if ui.selectable_label(is_selected, &file.path).clicked() {
                         app.selected_file_index = Some(i);
                     }
                 });
             }

             // Ensure a minimum clickable area at bottom for deselect
             let (_rect, gap) = ui.allocate_at_least(
                 egui::vec2(ui.available_width(), 60.0),
                 egui::Sense::click(),
             );
             if gap.clicked() {
                 app.selected_file_index = None;
             }
         });
 }
