
use crate::app::App;
use crate::state::Mode;

fn folder_picker(ui: &mut egui::Ui, label: &str, path: &mut String) {
    ui.horizontal(|ui| {
        ui.label(label);
        let btn_label = if path.is_empty() {
            "Select..."
        } else {
            path.as_str()
        };
        if ui.button(btn_label).clicked() {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                *path = folder.display().to_string();
            }
        }
    });
}

fn combo_picker(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    options: &[(String, String)],
    selected: &mut String,
) {
    ui.horizontal(|ui| {
        ui.label(label);

        let display = if selected.is_empty() {
            "Select...".to_string()
        } else {
            options
                .iter()
                .find(|(v, _)| v == selected)
                .map(|(_, d)| d.clone())
                .unwrap_or_else(|| selected.clone())
        };

        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(display)
            .show_ui(ui, |ui| {
                for (value, display) in options {
                    ui.selectable_value(selected, value.clone(), display.as_str());
                }
            });
    });
}

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut app.mode, Mode::Git, "Git Diff");
            ui.selectable_value(&mut app.mode, Mode::Folder, "Folder Diff");
        });

        ui.separator();

        match app.mode {
            Mode::Git => {
                let old_repo = app.git_config.repo_path.clone();
                folder_picker(ui, "Repository:", &mut app.git_config.repo_path);
                if app.git_config.repo_path != old_repo && !app.git_config.repo_path.is_empty() {
                    app.refresh_branches();
                }

                if let Some(ref msg) = app.error_message {
                    ui.colored_label(egui::Color32::RED, msg);
                }

                if app.branches.is_empty() && app.git_config.repo_path.is_empty() {
                    ui.label("Select a repository");
                } else if app.branches.is_empty() {
                    ui.colored_label(egui::Color32::YELLOW, "No local branches found");
                }

                ui.label("Side A:");
                let branch_opts: Vec<_> = app
                    .branches
                    .iter()
                    .map(|b| (b.clone(), b.clone()))
                    .collect();
                let old_ba = app.git_config.branch_a.clone();
                combo_picker(
                    ui,
                    "branch_a",
                    "Branch:",
                    &branch_opts,
                    &mut app.git_config.branch_a,
                );
                if app.git_config.branch_a != old_ba {
                    app.refresh_commits("a");
                }
                combo_picker(
                    ui,
                    "commit_a",
                    "Commit:",
                    &app.commits_a,
                    &mut app.git_config.commit_a,
                );

                ui.label("Side B:");
                let old_bb = app.git_config.branch_b.clone();
                combo_picker(
                    ui,
                    "branch_b",
                    "Branch:",
                    &branch_opts,
                    &mut app.git_config.branch_b,
                );
                if app.git_config.branch_b != old_bb {
                    app.refresh_commits("b");
                }
                combo_picker(
                    ui,
                    "commit_b",
                    "Commit:",
                    &app.commits_b,
                    &mut app.git_config.commit_b,
                );

                if !app.git_config.commit_a.is_empty() && !app.git_config.commit_b.is_empty() {
                    app.refresh_diff();
                }
            }
            Mode::Folder => {
                folder_picker(ui, "Directory A:", &mut app.folder_config.dir_a);
                folder_picker(ui, "Directory B:", &mut app.folder_config.dir_b);
            }
        }
    });
}
