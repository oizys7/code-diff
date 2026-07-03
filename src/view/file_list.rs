use crate::app::App;
use crate::state::FileStatus;

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    ui.label("Changed Files");
    ui.add_space(3.0);

    // ── Filter combo ──
    let summary = match (
        app.file_filter.added,
        app.file_filter.modified,
        app.file_filter.deleted,
    ) {
        (true, true, true) => "All types",
        (true, true, false) => "Added, Modified",
        (true, false, true) => "Added, Deleted",
        (false, true, true) => "Modified, Deleted",
        (true, false, false) => "Added only",
        (false, true, false) => "Modified only",
        (false, false, true) => "Deleted only",
        (false, false, false) => "None",
    };

    egui::ComboBox::from_id_salt("file_type_filter")
        .selected_text(summary)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            ui.checkbox(&mut app.file_filter.added, "+ Added");
            ui.checkbox(&mut app.file_filter.modified, "~ Modified");
            ui.checkbox(&mut app.file_filter.deleted, "- Deleted");
        });

    ui.separator();
    ui.add_space(3.0);

    // ── Build displayed indices (display row -> real index) ──
    let show_added = app.file_filter.added;
    let show_modified = app.file_filter.modified;
    let show_deleted = app.file_filter.deleted;

    let display_indices: Vec<usize> = app
        .files
        .iter()
        .enumerate()
        .filter(|(_, f)| match f.status {
            FileStatus::Added => show_added,
            FileStatus::Modified => show_modified,
            FileStatus::Deleted => show_deleted,
        })
        .map(|(i, _)| i)
        .collect();

    // If selected file is hidden by filter, deselect
    if let Some(sel) = app.selected_file_index {
        if !display_indices.contains(&sel) {
            app.selected_file_index = None;
        }
    }

    let _ = egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;

            for &real_idx in &display_indices {
                let file = &app.files[real_idx];
                let is_selected = app.selected_file_index == Some(real_idx);
                let (icon, color) = match file.status {
                    FileStatus::Added => ("+", egui::Color32::GREEN),
                    FileStatus::Modified => ("~", egui::Color32::from_rgb(230, 180, 0)),
                    FileStatus::Deleted => ("-", egui::Color32::RED),
                };

                ui.horizontal(|ui| {
                    ui.colored_label(color, icon);
                    if ui.selectable_label(is_selected, &file.path).clicked() {
                        app.selected_file_index = Some(real_idx);
                    }
                });
            }

            // Clickable area at bottom to deselect
            let (_rect, gap) =
                ui.allocate_at_least(egui::vec2(ui.available_width(), 60.0), egui::Sense::click());
            if gap.clicked() {
                app.selected_file_index = None;
            }
        });
}
