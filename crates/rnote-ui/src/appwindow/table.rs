use crate::RnAppWindow;
use gettextrs::gettext;
use gtk4::{glib, glib::clone, prelude::*};
use rnote_compose::{Style, shapes::{Line, Shape}};
use rnote_engine::strokes::{
    Stroke, shapestroke::ShapeStroke, textstroke::{TextStroke, TextStyle},
};

const MAX_DIMENSION: usize = 12;
const MAX_CELL_CHARS: usize = 120;

pub(super) fn show(window: &RnAppWindow) {
    let Some(canvas) = window.active_tab_canvas() else { return; };
    let input = gtk4::TextView::new();
    input.set_accepts_tab(true);
    input.set_monospace(true);
    let scroller = gtk4::ScrolledWindow::builder().child(&input).vexpand(true).build();
    let description = gtk4::Label::new(Some(&gettext(
        "Enter one row per line and separate cells with tabs. Leave blank for a 2 × 2 grid.",
    )));
    description.set_wrap(true);
    let status = gtk4::Label::new(None);
    status.set_wrap(true);
    let insert = gtk4::Button::with_label(&gettext("Insert Table"));
    insert.add_css_class("suggested-action");
    insert.set_halign(gtk4::Align::End);
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.append(&description);
    content.append(&scroller);
    content.append(&status);
    content.append(&insert);
    let dialog = gtk4::Window::builder()
        .title(gettext("Insert Table"))
        .modal(true)
        .transient_for(window)
        .default_width(480)
        .default_height(280)
        .child(&content)
        .build();
    insert.connect_clicked(clone!(
        #[weak]
        dialog,
        #[weak]
        canvas,
        #[weak]
        input,
        #[weak]
        status,
        move |_| {
            let buffer = input.buffer();
            let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), true);
            let Some(rows) = parse_rows(&text) else {
                status.set_label(&gettext(
                    "Use up to 12 rows, 12 columns, and 120 characters per cell.",
                ));
                return;
            };
            let origin = canvas.determine_stroke_import_pos(None);
            let strokes = table_strokes(&rows, origin);
            let flags = canvas.engine_mut().import_generated_content(
                strokes.into_iter().map(|stroke| (stroke, None)).collect(),
                false,
            );
            canvas.emit_handle_widget_flags(flags);
            dialog.destroy();
        }
    ));
    dialog.present();
    input.grab_focus();
}

fn parse_rows(input: &str) -> Option<Vec<Vec<&str>>> {
    if input.is_empty() {
        return Some(vec![vec!["", ""], vec!["", ""]]);
    }
    let rows = input.lines().map(|line| line.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();
    (rows.len() <= MAX_DIMENSION && rows.iter().all(|row| {
        row.len() <= MAX_DIMENSION && row.iter().all(|cell| cell.chars().count() <= MAX_CELL_CHARS)
    })).then_some(rows)
}

fn table_strokes(rows: &[Vec<&str>], origin: na::Vector2<f64>) -> Vec<Stroke> {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let cell_width = 144.0;
    let mut styles = TextStyle::default();
    styles.font_size = 15.0;
    styles.set_max_width(Some(cell_width - 16.0));
    let mut strokes = Vec::new();
    let line = |start, end| Stroke::ShapeStroke(ShapeStroke::new(
        Shape::Line(Line::new(origin + start, origin + end)), Style::default(),
    ));
    let right = cell_width * cols as f64;
    let mut y = 0.0;
    for row in rows {
        strokes.push(line(na::vector![0.0, y], na::vector![right, y]));
        let height = row.iter().map(|cell| {
            let characters = cell.chars().count().max(1);
            16.0 + 20.0 * characters.div_ceil(8) as f64
        }).fold(36.0, f64::max);
        for (column, cell) in row.iter().enumerate() {
            if !cell.is_empty() {
                strokes.push(Stroke::TextStroke(TextStroke::new(
                    cell.to_string(), origin + na::vector![column as f64 * cell_width + 8.0, y + 8.0],
                    styles.clone(),
                )));
            }
        }
        y += height;
    }
    strokes.push(line(na::vector![0.0, y], na::vector![right, y]));
    for column in 0..=cols {
        let x = cell_width * column as f64;
        strokes.push(line(na::vector![x, 0.0], na::vector![x, y]));
    }
    strokes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_editable_text_cells_and_grid_for_ragged_rows() {
        let rows = parse_rows("Subject\tCount\nDrawing").unwrap();
        let strokes = table_strokes(&rows, na::vector![0.0, 0.0]);
        assert_eq!(strokes.iter().filter(|stroke| matches!(stroke, Stroke::ShapeStroke(_))).count(), 6);
        let cells = strokes.iter().filter_map(|stroke| match stroke {
            Stroke::TextStroke(cell) => Some(cell.text.as_str()),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(cells, ["Subject", "Count", "Drawing"]);
        assert!(parse_rows(&"x".repeat(121)).is_none());
    }
}
