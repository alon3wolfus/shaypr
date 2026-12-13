//! Private crash checkpoints for untitled tabs. Never make a checkpoint the
//! canvas output file: Save As and the notebook library must not see it as a note.
use super::RnCanvas;
use crate::{RnAppWindow, config};
use adw::{prelude::*, subclass::prelude::ObjectSubclassIsExt};
use anyhow::Context;
use gettextrs::gettext;
use gtk4::{gdk, glib};
use rnote_engine::{
    Engine,
    engine::{EngineSnapshot, export::SelectionExportFormat},
};
use std::{
    cell::{Cell, RefCell},
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, SystemTime},
};

const INTERVAL: Duration = Duration::from_secs(5);

fn directory() -> PathBuf {
    let root = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| glib::home_dir().join(".local/state"));
    root.join(config::APP_ID).join("drafts")
}

fn candidates(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        result => result?,
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if let Some(id) = name
            .to_str()
            .and_then(|s| s.strip_prefix("draft-"))
            .and_then(|s| s.strip_suffix(".rnote"))
            && glib::uuid_string_is_valid(id)
            && entry.file_type()?.is_file()
        {
            files.push((entry.metadata()?.modified()?, entry.path()));
        }
    }
    files.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
    Ok(files.into_iter().map(|(_, path)| path).collect())
}

// A checkpoint is never replaced until the complete new file has been synced.
// Holding the file lock keeps another session from offering an active draft.
fn stage(dir: &Path, bytes: &[u8]) -> anyhow::Result<tempfile::NamedTempFile> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.as_file().try_lock()?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    Ok(file)
}

fn open_checkpoint(path: &Path) -> anyhow::Result<Option<(File, SystemTime, Vec<u8>)>> {
    let mut file = File::open(path)?;
    match file.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let modified = file.metadata()?.modified()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some((file, modified, bytes)))
}

#[derive(Debug)]
pub(super) struct Draft {
    path: PathBuf,
    file: RefCell<Option<File>>,
    scheduled: Cell<bool>,
    dirty: Cell<bool>,
    retired: Cell<bool>,
}

impl Draft {
    fn new(path: PathBuf, file: Option<File>) -> Rc<Self> {
        Rc::new(Self {
            path,
            file: RefCell::new(file),
            scheduled: Cell::new(false),
            dirty: Cell::new(false),
            retired: Cell::new(false),
        })
    }

    fn remove(&self) -> std::io::Result<()> {
        self.retired.set(true);
        if self.file.borrow().is_some() {
            fs::remove_file(&self.path)?;
            self.file.take();
        }
        Ok(())
    }

    fn publish(&self, staged: tempfile::NamedTempFile) -> anyhow::Result<()> {
        // Only the GTK thread publishes. An in-flight write cannot resurrect a
        // draft that was saved or deliberately discarded during serialization.
        if !self.retired.get() {
            let file = staged
                .persist(&self.path)
                .context("Publishing draft checkpoint")?;
            self.file.replace(Some(file));
        }
        Ok(())
    }

    async fn checkpoint(&self, canvas: &RnCanvas) -> anyhow::Result<()> {
        let job = canvas
            .engine_ref()
            .save_as_rnote_bytes("draft.rnote".into());
        let bytes = job.await??;
        let dir = self
            .path
            .parent()
            .context("Missing draft directory")?
            .to_owned();
        let staged = blocking::unblock(move || stage(&dir, &bytes)).await?;
        self.publish(staged)
    }
}

impl RnCanvas {
    pub(super) fn checkpoint_draft(&self) {
        if self.output_file().is_some() {
            return;
        }
        let draft = self
            .imp()
            .draft
            .borrow_mut()
            .get_or_insert_with(|| {
                let name = format!("draft-{}.rnote", glib::uuid_string_random());
                Draft::new(directory().join(name), None)
            })
            .clone();
        draft.dirty.set(true);
        if draft.scheduled.replace(true) {
            return;
        }

        let weak = self.downgrade();
        glib::spawn_future_local(async move {
            let mut failed = false;
            while draft.dirty.get() && !draft.retired.get() {
                glib::timeout_future(if failed {
                    Duration::from_secs(30)
                } else {
                    INTERVAL
                })
                .await;
                let Some(canvas) = weak.upgrade() else { break };
                if draft.retired.get()
                    || canvas.output_file().is_some()
                    || !canvas.unsaved_changes()
                {
                    break;
                }
                draft.dirty.set(false);
                match draft.checkpoint(&canvas).await {
                    Ok(()) => failed = false,
                    Err(error) => {
                        tracing::warn!(?error, "Couldn't checkpoint unsaved draft");
                        if !failed
                            && !draft.retired.get()
                            && let Some(window) = canvas.root().and_downcast::<RnAppWindow>()
                        {
                            window.overlays().dispatch_toast_error(&gettext(
                                "Couldn't back up this draft. Use Save As to keep your changes.",
                            ));
                        }
                        failed = true;
                        draft.dirty.set(true);
                    }
                }
            }
            draft.scheduled.set(false);
        });
    }

    pub(crate) fn forget_draft(&self) {
        if let Some(draft) = self.imp().draft.take()
            && let Err(error) = draft.remove()
        {
            tracing::warn!(?error, "Couldn't remove draft checkpoint");
            if let Some(window) = self.root().and_downcast::<RnAppWindow>() {
                window
                    .overlays()
                    .dispatch_toast_error(&gettext("Couldn't remove the local recovery copy."));
            }
        }
    }
}

impl RnAppWindow {
    pub(crate) async fn offer_draft_recovery(&self) {
        let result = blocking::unblock(|| candidates(&directory())).await;
        let paths = match result {
            Ok(paths) => paths,
            Err(error) => {
                tracing::warn!(?error, "Couldn't check draft directory");
                self.overlays()
                    .dispatch_toast_error(&gettext("Couldn't check for unsaved drafts."));
                return;
            }
        };
        for path in paths {
            if !self.is_visible() {
                break;
            }
            if let Err(error) = self.offer_one_draft(path.clone()).await {
                tracing::warn!(?error, ?path, "Couldn't recover draft");
                self.overlays().dispatch_toast_error(&format!(
                    "{} {}",
                    gettext("Couldn't recover this draft. The file was kept at"),
                    path.display()
                ));
            }
        }
    }

    async fn offer_one_draft(&self, path: PathBuf) -> anyhow::Result<()> {
        let source = path.clone();
        let Some((file, modified, bytes)) =
            blocking::unblock(move || open_checkpoint(&source)).await?
        else {
            return Ok(());
        };
        let snapshot = EngineSnapshot::load_from_rnote_bytes(bytes).await?;
        let when: chrono::DateTime<chrono::Local> = modified.into();
        let dialog = adw::AlertDialog::new(
            Some(&gettext("Recover unsaved notebook?")),
            Some(&format!(
                "{} {}\n{}",
                gettext("Local copy from"),
                when.format("%e %b %Y, %H:%M"),
                gettext(
                    "Restore opens an unsaved tab. Choose Later to keep the copy for next time."
                )
            )),
        );
        if let Ok(Ok(Some(bytes))) =
            Engine::generate_snapshot_thumbnail(&snapshot, 240, SelectionExportFormat::Png).await
            && let Ok(texture) = gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes))
        {
            let preview = gtk4::Image::from_paintable(Some(&texture));
            preview.set_pixel_size(160);
            dialog.set_extra_child(Some(&preview));
        }
        dialog.add_response("later", &gettext("Later"));
        dialog.add_response("discard", &gettext("Discard"));
        dialog.add_response("restore", &gettext("Restore"));
        dialog.set_default_response(Some("restore"));
        dialog.set_close_response("later");
        dialog.set_response_appearance("restore", adw::ResponseAppearance::Suggested);
        dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
        if !self.is_visible() {
            return Ok(());
        }
        let draft = Draft::new(path, Some(file));
        match dialog.choose_future(Some(self)).await.as_str() {
            "discard" => draft.remove()?,
            "restore" => {
                let canvas = self
                    .active_tab_canvas()
                    .filter(|c| c.empty() && !c.unsaved_changes() && c.output_file().is_none())
                    .unwrap_or_else(|| {
                        let wrapper = self.new_canvas_wrapper();
                        self.append_wrapper_new_tab(&wrapper);
                        wrapper.canvas()
                    });
                let mut flags = canvas.engine_mut().load_snapshot(snapshot);
                flags |= canvas
                    .engine_mut()
                    .set_scale_factor(canvas.scale_factor() as f64);
                canvas.imp().draft.replace(Some(draft));
                canvas.set_empty(false);
                canvas.set_unsaved_changes(true);
                self.handle_widget_flags(flags, &canvas);
                self.refresh_page_rail();
                if let Some(action) = self.lookup_action("show-editor") {
                    action.activate(None);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoints_replace_atomically_and_skip_live_or_unrelated_files() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("drafts");
        let path = dir.join(format!("draft-{}.rnote", glib::uuid_string_random()));
        let draft = Draft::new(path.clone(), None);
        assert!(candidates(&dir).unwrap().is_empty());
        draft.publish(stage(&dir, b"first").unwrap()).unwrap();
        let pending = stage(&dir, b"second").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert!(open_checkpoint(&path).unwrap().is_none());
        draft.publish(pending).unwrap();
        fs::write(dir.join("private.rnote"), b"unrelated").unwrap();
        fs::write(dir.join("draft-incomplete.rnote"), b"partial").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
            std::os::unix::fs::symlink(
                &path,
                dir.join(format!("draft-{}.rnote", glib::uuid_string_random())),
            )
            .unwrap();
        }
        assert_eq!(candidates(&dir).unwrap(), [path.clone()]);
        drop(draft);
        let (file, _, bytes) = open_checkpoint(&path).unwrap().unwrap();
        assert_eq!(bytes, b"second");
        let restored = Draft::new(path.clone(), Some(file));
        let late_write = stage(&dir, b"obsolete").unwrap();
        restored.remove().unwrap();
        restored.publish(late_write).unwrap();
        assert!(!path.exists());
        assert!(candidates(&dir).unwrap().is_empty());
        assert_eq!(fs::read(dir.join("private.rnote")).unwrap(), b"unrelated");
    }
}
