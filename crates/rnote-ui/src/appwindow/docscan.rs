use crate::RnAppWindow;
use gettextrs::gettext;
use gtk4::{gdk, glib, glib::clone, prelude::*};
use image::{DynamicImage, ImageFormat, RgbaImage};
use na::{SMatrix, SVector};
use std::{cell::RefCell, io::Cursor, rc::Rc};

type Point = (f64, f64);

pub(super) async fn open(window: RnAppWindow) {
    let Some(canvas) = window.active_tab_canvas() else { return; };
    let filter = gtk4::FileFilter::new();
    filter.add_pixbuf_formats();
    let picker = gtk4::FileDialog::builder()
        .title(gettext("Open Document Photo"))
        .modal(true)
        .default_filter(&filter)
        .build();
    let Ok(file) = picker.open_future(Some(&window)).await else { return; };
    let Ok(stream) = file.read_future(glib::Priority::DEFAULT).await else {
        window.overlays().dispatch_toast_error(&gettext("Could not open the document photo."));
        return;
    };
    let Ok(pixbuf) = gtk4::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(&stream, 2400, 2400, true).await else {
        window.overlays().dispatch_toast_error(&gettext("Could not read the document photo."));
        return;
    };
    let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
    let Ok(png) = pixbuf.save_to_bufferv("png", &[]) else {
        window.overlays().dispatch_toast_error(&gettext("Could not read the document photo."));
        return;
    };
    let texture = gdk::Texture::for_pixbuf(&pixbuf);
    let width = f64::from(texture.width());
    let height = f64::from(texture.height());
    let dialog = gtk4::Window::builder().title(gettext("Crop Document Photo"))
        .default_width(720).default_height(620)
        .transient_for(&window).modal(true).build();
    let content = gtk4::Box::new(gtk4::Orientation::Vertical, 10);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.set_margin_start(12);
    content.set_margin_end(12);
    let instructions = gettext("Select four corners clockwise, starting at the top left.");
    let status = gtk4::Label::new(Some(&instructions));
    status.set_wrap(true);
    content.append(&status);
    let picture = gtk4::Picture::for_paintable(&texture);
    picture.set_content_fit(gtk4::ContentFit::Contain);
    let overlay = gtk4::Overlay::builder().child(&picture).vexpand(true).build();
    let marks = gtk4::DrawingArea::builder().hexpand(true).vexpand(true).build();
    overlay.add_overlay(&marks);
    content.append(&overlay);
    let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    buttons.set_halign(gtk4::Align::End);
    let reset = gtk4::Button::with_label(&gettext("Reset Corners"));
    let import = gtk4::Button::with_label(&gettext("Insert Scan"));
    import.add_css_class("suggested-action");
    import.set_sensitive(false);
    buttons.append(&reset);
    buttons.append(&import);
    content.append(&buttons);
    dialog.set_child(Some(&content));

    let points = Rc::new(RefCell::new(Vec::<Point>::new()));
    let fit = move |w: i32, h: i32| {
        let scale = (f64::from(w) / width).min(f64::from(h) / height);
        ((f64::from(w) - width * scale) / 2.0, (f64::from(h) - height * scale) / 2.0, scale)
    };
    marks.set_draw_func(clone!(#[strong] points, move |_, cx, w, h| {
        let (left, top, scale) = fit(w, h);
        let points = points.borrow();
        cx.set_source_rgb(0.39, 0.28, 0.85);
        cx.set_line_width(3.0);
        for (index, &(x, y)) in points.iter().enumerate() {
            let x = left + x * scale;
            let y = top + y * scale;
            if index == 0 { cx.move_to(x, y); } else { cx.line_to(x, y); }
        }
        if points.len() == 4 { cx.close_path(); }
        let _ = cx.stroke();
        for &(x, y) in points.iter() {
            cx.arc(left + x * scale, top + y * scale, 5.0, 0.0, std::f64::consts::TAU);
            let _ = cx.fill();
        }
    }));
    let click = gtk4::GestureClick::new();
    click.set_button(gdk::BUTTON_PRIMARY);
    click.connect_pressed(clone!(#[weak] marks, #[weak] import, #[strong] points,
        move |_, _, x, y| {
            let (left, top, scale) = fit(marks.width(), marks.height());
            if scale <= 0.0 { return; }
            let (x, y) = ((x - left) / scale, (y - top) / scale);
            let mut points = points.borrow_mut();
            if points.len() < 4 && (0.0..width).contains(&x) && (0.0..height).contains(&y) {
                points.push((x, y));
                marks.queue_draw();
                import.set_sensitive(points.len() == 4);
            }
        }
    ));
    marks.add_controller(click);
    reset.connect_clicked(clone!(
        #[weak]
        marks,
        #[weak]
        import,
        #[weak]
        status,
        #[strong]
        points,
        move |_| {
            points.borrow_mut().clear();
            marks.queue_draw();
            status.set_text(&instructions);
            import.set_sensitive(false);
        }
    ));
    let png = Rc::new(png);
    import.connect_clicked(clone!(#[weak] dialog, #[weak] status, #[weak] reset, #[weak] canvas, move |button| {
        let Ok(corners) = <[Point; 4]>::try_from(points.borrow().as_slice()) else { return; };
        button.set_sensitive(false);
        reset.set_sensitive(false);
        status.set_text(&gettext("Correcting perspective…"));
        let png = png.as_ref().clone();
        let (sender, receiver) = futures::channel::oneshot::channel();
        rayon::spawn(move || {
            let corrected = image::load_from_memory(&png).ok()
                .and_then(|photo| rectify(&photo.to_rgba8(), corners))
                .and_then(|photo| {
                    let mut result = Cursor::new(Vec::new());
                    DynamicImage::ImageRgba8(photo).write_to(&mut result, ImageFormat::Png).ok()?;
                    Some(result.into_inner())
                });
            let _ = sender.send(corrected);
        });
        let button = button.downgrade();
        let dialog = dialog.downgrade();
        glib::spawn_future_local(async move {
            let result = receiver.await.ok().flatten();
            let Some(dialog) = dialog.upgrade().filter(|dialog| dialog.is_visible()) else { return; };
            if let Some(bytes) = result
                && canvas.load_in_bitmapimage_bytes(bytes, None, true).await.is_ok()
            {
                dialog.destroy();
            } else {
                status.set_text(&gettext("Could not insert the scan. Reset the corners and check their order."));
                reset.set_sensitive(true);
                if let Some(button) = button.upgrade() { button.set_sensitive(true); }
            }
        });
    }));
    dialog.present();
}

fn rectify(photo: &RgbaImage, corners: [Point; 4]) -> Option<RgbaImage> {
    for i in 0..4 {
        let (ax, ay) = corners[i];
        let (bx, by) = corners[(i + 1) % 4];
        let (cx, cy) = corners[(i + 2) % 4];
        if (bx - ax) * (cy - by) - (by - ay) * (cx - bx) <= 1.0 {
            return None;
        }
    }
    let distance = |i: usize, j: usize| {
        (corners[i].0 - corners[j].0).hypot(corners[i].1 - corners[j].1)
    };
    let width = distance(0, 1).max(distance(3, 2)).ceil().clamp(2.0, 2400.0) as u32;
    let height = distance(0, 3).max(distance(1, 2)).ceil().clamp(2.0, 2400.0) as u32;
    let mut matrix = SMatrix::<f64, 8, 8>::zeros();
    let mut values = SVector::<f64, 8>::zeros();
    for (i, ((u, v), (x, y))) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
        .into_iter().zip(corners).enumerate()
    {
        matrix.row_mut(2 * i).copy_from_slice(&[u, v, 1., 0., 0., 0., -u * x, -v * x]);
        matrix.row_mut(2 * i + 1).copy_from_slice(&[0., 0., 0., u, v, 1., -u * y, -v * y]);
        values[2 * i] = x;
        values[2 * i + 1] = y;
    }
    let h = matrix.lu().solve(&values)?;
    Some(RgbaImage::from_fn(width, height, |x, y| {
        let (u, v) = (f64::from(x) / f64::from(width - 1), f64::from(y) / f64::from(height - 1));
        let denominator = h[6] * u + h[7] * v + 1.;
        let sx = ((h[0] * u + h[1] * v + h[2]) / denominator).round() as u32;
        let sy = ((h[3] * u + h[4] * v + h[5]) / denominator).round() as u32;
        *photo.get_pixel(sx.min(photo.width() - 1), sy.min(photo.height() - 1))
    }))
}

#[cfg(test)]
mod tests {
    #[test]
    fn maps_four_corners_and_rejects_crossed_order() {
        let photo = image::RgbaImage::from_fn(16, 16, |x, y| image::Rgba([x as u8, y as u8, 0, 255]));
        let corners = [(3., 2.), (13., 4.), (12., 13.), (1., 11.)];
        let output = super::rectify(&photo, corners).unwrap();
        assert_eq!(output.get_pixel(0, 0), photo.get_pixel(3, 2));
        assert_eq!(output.get_pixel(output.width() - 1, output.height() - 1), photo.get_pixel(12, 13));
        assert!(super::rectify(&photo, [corners[0], corners[2], corners[1], corners[3]]).is_none());
    }
}
