use super::RnAppWindow;
use crate::RnCanvasWrapper;
use adw::prelude::*;
use anyhow::{Context, ensure};
use gettextrs::gettext;
use gtk4::gio;
use rnote_engine::engine::onenote;
use std::process::Command;

impl RnAppWindow {
    pub(super) async fn import_onenote(&self, file: &gio::File) -> anyhow::Result<()> {
        let path = file.path().context("Choose a local OneNote file")?;
        let imported = gio::spawn_blocking(move || onenote::load(&path))
            .await
            .map_err(|_| anyhow::anyhow!("OneNote import interrupted"))??;
        let (wrapper, new_tab) = self.document_import_tab();
        let canvas = wrapper.canvas();
        if new_tab {
            self.append_wrapper_new_tab(&wrapper);
        }
        let flags = canvas.engine_mut().load_snapshot(imported.snapshot);
        canvas.set_empty(false);
        canvas.set_unsaved_changes(true);
        self.handle_widget_flags(flags, &canvas);
        self.refresh_page_rail();
        if imported.warnings > 0 {
            let message = gettext("Some OneNote content could not be imported. The source notebook is available for reference.");
            self.overlays().toast_overlay().add_toast(adw::Toast::new(&message));
        }
        Ok(())
    }

    pub(super) async fn import_document_text(&self, file: &gio::File) -> anyhow::Result<()> {
        let path = file.path().context("Choose a local document to import")?;
        let text = if path.extension().is_some_and(|ext| {
            ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
        }) {
            let (bytes, _) = file.load_bytes_future().await?;
            let text = std::str::from_utf8(&bytes)?;
            text.strip_prefix('\u{feff}').unwrap_or(text).to_owned()
        } else {
            gio::spawn_blocking(move || -> anyhow::Result<String> {
                let output = Command::new("python3")
                    .args(["-I", "-c", include_str!("import_text.py")])
                    .arg(path)
                    .output()
                    .context("Python 3 is required to import DOCX, ODT, and HTML")?;
                ensure!(
                    output.status.success(),
                    "Document import failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                );
                Ok(String::from_utf8(output.stdout)?)
            })
            .await
            .map_err(|_| anyhow::anyhow!("Document import interrupted"))??
        };

        let (wrapper, new_tab) = self.document_import_tab();
        let canvas = wrapper.canvas();
        // Imported text can be longer than a single page.
        if new_tab {
            self.append_wrapper_new_tab(&wrapper);
        }
        let flags = canvas
            .engine_mut()
            .set_doc_layout(rnote_engine::document::Layout::ContinuousVertical);
        self.handle_widget_flags(flags, &canvas);
        canvas.load_in_text(text, Some(na::vector![36.0, 36.0]))?;
        canvas.set_empty(false);
        canvas.set_unsaved_changes(true);
        Ok(())
    }

    fn document_import_tab(&self) -> (RnCanvasWrapper, bool) {
        if let Some(wrapper) = self.active_tab_wrapper() {
            let canvas = wrapper.canvas();
            if canvas.empty() && !canvas.unsaved_changes() && canvas.output_file().is_none() {
                return (wrapper, false);
            }
        }
        (self.new_canvas_wrapper(), true)
    }

}
