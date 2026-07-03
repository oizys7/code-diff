use crate::app::DiffResult;
use egui::{Align, FontFamily, RichText};

fn mono(s: &str) -> RichText {
    RichText::new(s).family(FontFamily::Monospace)
}

fn line_no(n: Option<usize>) -> String {
    format!("{:>5}", n.unwrap_or(0) + 1)
}

fn col(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let desired_size = egui::vec2(width, ui.available_height());
    let _ = ui.allocate_ui_with_layout(
        desired_size,
        egui::Layout::left_to_right(Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            add(ui);
        },
    );
}

pub fn show(ui: &mut egui::Ui, diff: &DiffResult) {
    use similar::{ChangeTag, TextDiff};

    let td = TextDiff::from_lines(&diff.old_text, &diff.new_text);

    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.label(format!("--- {}  +++ {}", diff.left_path, diff.right_path));
            ui.separator();

            let avail = ui.available_width();
            let mid_w = 110.0;
            let gap = 4.0;
            let side_w = ((avail - mid_w - gap * 2.0) / 2.0).max(50.0);

            let origin_x = ui.cursor().left();
            let sep = egui::Color32::from_gray(80);

            for c in td.iter_all_changes() {
                let v = c.value().trim_end();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    // Each column gets a fixed-width child Ui with left-aligned content
                    match c.tag() {
                        ChangeTag::Equal => {
                            col(ui, side_w, |ui| {
                                ui.add(
                                    egui::Label::new(mono(v))
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, mid_w, |ui| {
                                ui.add(egui::Label::new(
                                    mono(&format!(
                                        "{} {:<5}",
                                        line_no(c.old_index()),
                                        c.new_index().unwrap_or(0) + 1
                                    ))
                                    .color(egui::Color32::GRAY),
                                ));
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, side_w, |ui| {
                                ui.add(
                                    egui::Label::new(mono(v))
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            });
                        }
                        ChangeTag::Delete => {
                            col(ui, side_w, |ui| {
                                ui.add(
                                    egui::Label::new(mono(v).color(egui::Color32::RED))
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, mid_w, |ui| {
                                ui.add(egui::Label::new(
                                    mono(&format!("{} {:5}", line_no(c.old_index()), ""))
                                        .color(egui::Color32::GRAY),
                                ));
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, side_w, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                        }
                        ChangeTag::Insert => {
                            col(ui, side_w, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, mid_w, |ui| {
                                ui.add(egui::Label::new(
                                    mono(&format!(
                                        "{:5} {:<5}",
                                        "",
                                        c.new_index().unwrap_or(0) + 1
                                    ))
                                    .color(egui::Color32::GRAY),
                                ));
                            });
                            col(ui, gap, |ui| {
                                ui.add(egui::Label::new(mono(" ")));
                            });
                            col(ui, side_w, |ui| {
                                ui.add(
                                    egui::Label::new(mono(v).color(egui::Color32::GREEN))
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                );
                            });
                        }
                    }
                });
            }

            // Vertical separators
            let clip = ui.clip_rect();
            let y0 = clip.top().max(0.0);
            let y1 = clip.bottom();
            ui.painter()
                .vline(origin_x + side_w + gap / 2.0, y0..=y1, (1.0, sep));
            ui.painter().vline(
                origin_x + side_w + mid_w + gap + gap / 2.0,
                y0..=y1,
                (1.0, sep),
            );
        });
}
