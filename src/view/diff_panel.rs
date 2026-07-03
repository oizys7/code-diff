use crate::app::DiffResult;
use egui::{Align, Color32, FontFamily, Layout, RichText};

fn mono(s: &str) -> RichText {
    RichText::new(s).family(FontFamily::Monospace)
}

fn line_marker(old: Option<usize>, new: Option<usize>) -> String {
    match (old, new) {
        (Some(o), Some(n)) => format!("{:>5}  {:<5}", o + 1, n + 1),
        (Some(o), None) => format!("{:>5}       ", o + 1),
        (None, Some(n)) => format!("       {:<5}", n + 1),
        (None, None) => String::new(),
    }
}

fn cell(ui: &mut egui::Ui, width: f32, align: Align, text: RichText) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, ui.available_height()),
        Layout::top_down(align),
        |ui| {
            ui.set_min_width(width);
            ui.label(text);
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

            let avail_w = ui.available_width();
            let mid_w = 110.0;
            let gap = 4.0;
            let side_w = ((avail_w - mid_w - gap * 2.0) / 2.0).max(50.0);
            let origin_x = ui.cursor().left();

            let gray = Color32::GRAY;
            let red = Color32::RED;
            let green = Color32::GREEN;

            for c in td.iter_all_changes() {
                let v = c.value().trim_end();

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;

                    match c.tag() {
                        ChangeTag::Equal => {
                            cell(ui, side_w, Align::LEFT, mono(v));
                            cell(ui, mid_w, Align::Center, mono(&line_marker(c.old_index(), c.new_index())).color(gray));
                            cell(ui, side_w, Align::LEFT, mono(v));
                        }
                        ChangeTag::Delete => {
                            cell(ui, side_w, Align::LEFT, mono(v).color(red));
                            cell(ui, mid_w, Align::Center, mono(&line_marker(c.old_index(), None)).color(gray));
                            cell(ui, side_w, Align::LEFT, mono(""));
                        }
                        ChangeTag::Insert => {
                            cell(ui, side_w, Align::LEFT, mono(""));
                            cell(ui, mid_w, Align::Center, mono(&line_marker(None, c.new_index())).color(gray));
                            cell(ui, side_w, Align::LEFT, mono(v).color(green));
                        }
                    }
                });
            }

            let clip = ui.clip_rect();
            let y0 = clip.top().max(0.0);
            let y1 = clip.bottom();
            let sep = Color32::from_gray(80);
            ui.painter().vline(origin_x + side_w + gap / 2.0, y0..=y1, (1.0, sep));
            ui.painter().vline(origin_x + side_w + gap + mid_w + gap / 2.0, y0..=y1, (1.0, sep));
        });
}
