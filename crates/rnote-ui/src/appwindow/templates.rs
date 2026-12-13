use super::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{gio, glib, glib::clone};
use rnote_engine::document::{
    DocumentConfig, Format, Layout, background::PatternStyle, format::Orientation,
};
use std::collections::BTreeMap;

const KEY: &str = "notebook-templates";
type Templates = BTreeMap<String, String>;

// Keep each configuration independent: an unreadable entry should neither
// block other templates nor get erased when the user saves a new one.
fn read_config(value: &str) -> Option<DocumentConfig> {
    let cfg: DocumentConfig = serde_json::from_str(value).ok()?;
    let format = cfg.format;
    ((Format::WIDTH_MIN..=Format::WIDTH_MAX).contains(&format.width())
        && (Format::HEIGHT_MIN..=Format::HEIGHT_MAX).contains(&format.height())
        && (Format::DPI_MIN..=Format::DPI_MAX).contains(&format.dpi())
        && cfg
            .background
            .pattern_size
            .iter()
            .all(|n| *n > 0. && n.is_finite()))
    .then_some(cfg)
}

fn describe(cfg: &DocumentConfig) -> String {
    let layout = match cfg.layout {
        Layout::FixedSize => gettext("Fixed Size"),
        Layout::ContinuousVertical => gettext("Vertical scroll"),
        Layout::SemiInfinite => gettext("Semi-infinite"),
        Layout::Infinite => gettext("Infinite canvas"),
    };
    let ruling = match cfg.background.pattern {
        PatternStyle::None => gettext("Plain"),
        PatternStyle::Lines => gettext("Lines"),
        PatternStyle::Grid => gettext("Grid"),
        PatternStyle::Dots => gettext("Dots"),
        PatternStyle::IsometricGrid => gettext("Isometric grid"),
        PatternStyle::IsometricDots => gettext("Isometric dots"),
    };
    let orientation = match cfg.format.orientation() {
        Orientation::Portrait => gettext("Portrait"),
        Orientation::Landscape => gettext("Landscape"),
    };
    let mm = cfg.format.size() * (25.4 / cfg.format.dpi());
    format!(
        "{layout} · {ruling} · {orientation} · {:.0} × {:.0} mm",
        mm.x, mm.y
    )
}

impl RnAppWindow {
    pub(crate) async fn save_notebook_template(&self) {
        let Some(canvas) = self.active_tab_canvas() else {
            return;
        };
        let Some(settings) = self.app().app_settings() else {
            return;
        };
        let config = canvas.engine_ref().document.config.clone();
        let name = gtk4::Entry::builder()
            .placeholder_text(gettext("Template name"))
            .max_length(80)
            .activates_default(true)
            .build();
        let dialog =
            adw::AlertDialog::new(Some(&gettext("Save as Template")), Some(&describe(&config)));
        dialog.set_extra_child(Some(&name));
        dialog.add_response("cancel", &gettext("Cancel"));
        dialog.add_response("save", &gettext("Save Template"));
        dialog.set_default_response(Some("save"));
        dialog.set_close_response("cancel");
        dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        dialog.set_response_enabled("save", false);
        name.connect_changed(clone!(
            #[weak]
            dialog,
            move |entry| dialog.set_response_enabled("save", !entry.text().trim().is_empty())
        ));
        dialog.set_focus(Some(&name));
        if dialog.choose_future(Some(self)).await != "save" {
            return;
        }
        let name = name.text().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let mut saved = settings.get::<Templates>(KEY);
        if saved.contains_key(&name) {
            let replace = adw::AlertDialog::new(Some(&gettext("Replace template?")), Some(&name));
            replace.add_response("cancel", &gettext("Cancel"));
            replace.add_response("replace", &gettext("Replace"));
            replace.set_response_appearance("replace", adw::ResponseAppearance::Destructive);
            replace.set_default_response(Some("cancel"));
            replace.set_close_response("cancel");
            if replace.choose_future(Some(self)).await != "replace" {
                return;
            }
            saved = settings.get::<Templates>(KEY);
        }
        let result = serde_json::to_string(&config).ok().is_some_and(|encoded| {
            saved.insert(name, encoded);
            settings.set(KEY, saved).is_ok()
        });
        if result {
            self.overlays()
                .toast_overlay()
                .add_toast(adw::Toast::new(&gettext(
                    "Template saved. Find it in New Notebook → My Templates.",
                )));
        } else {
            self.overlays()
                .dispatch_toast_error(&gettext("Could not save the notebook template."));
        }
    }
}

/// The existing layout picker remains the default. Templates are an optional
/// second page and never silently replace a built-in layout.
pub(super) struct TemplatePicker {
    stack: gtk4::Stack,
    rows: Vec<(adw::ActionRow, DocumentConfig)>,
}

impl TemplatePicker {
    pub(super) fn append(window: &RnAppWindow, content: &gtk4::Box, choices: &gtk4::Grid) -> Self {
        let stack = gtk4::Stack::builder().vhomogeneous(false).build();
        stack.add_titled(choices, Some("layouts"), &gettext("Layouts"));
        let switcher = gtk4::StackSwitcher::builder()
            .stack(&stack)
            .halign(gtk4::Align::Center)
            .build();
        let list = gtk4::ListBox::builder()
            .selection_mode(gtk4::SelectionMode::Browse)
            .css_classes(["boxed-list"])
            .build();
        let mut rows = Vec::new();
        if let Some(settings) = window.app().app_settings() {
            for (name, encoded) in settings.get::<Templates>(KEY) {
                let Some(config) = read_config(&encoded) else {
                    continue;
                };
                let row = adw::ActionRow::builder()
                    .title(glib::markup_escape_text(&name))
                    .title_lines(1)
                    .subtitle(describe(&config))
                    .selectable(true)
                    .activatable(true)
                    .build();
                let remove = gtk4::Button::builder()
                    .icon_name("user-trash-symbolic")
                    .css_classes(["flat"])
                    .valign(gtk4::Align::Center)
                    .tooltip_text(format!("{} {name}", gettext("Delete template")))
                    .build();
                remove.connect_clicked(clone!(
                    #[weak]
                    window,
                    #[weak]
                    row,
                    #[weak]
                    list,
                    #[weak]
                    switcher,
                    #[weak]
                    stack,
                    #[strong]
                    settings,
                    move |_| {
                        glib::spawn_future_local(clone!(
                            #[strong]
                            window,
                            #[strong]
                            row,
                            #[strong]
                            list,
                            #[strong]
                            switcher,
                            #[strong]
                            stack,
                            #[strong]
                            settings,
                            #[strong]
                            name,
                            async move {
                                if delete_template(&window, &settings, &name).await {
                                    list.remove(&row);
                                    if let Some(first) = list.row_at_index(0) {
                                        if list.selected_row().is_none() {
                                            list.select_row(Some(&first));
                                        }
                                    } else {
                                        stack.set_visible_child_name("layouts");
                                        switcher.set_visible(false);
                                    }
                                }
                            }
                        ));
                    }
                ));
                row.add_suffix(&remove);
                list.append(&row);
                rows.push((row, config));
            }
        }
        if let Some((first, _)) = rows.first() {
            stack.add_titled(&list, Some("templates"), &gettext("My Templates"));
            list.select_row(Some(first));
            content.append(&switcher);
        } else {
            let prompt = gtk4::Label::new(Some(&gettext("Choose a layout for this notebook.")));
            prompt.set_xalign(0.0);
            prompt.set_wrap(true);
            content.append(&prompt);
        }
        content.append(&stack);
        Self { stack, rows }
    }

    pub(super) fn selection(&self) -> Option<DocumentConfig> {
        if self.stack.visible_child_name().as_deref() != Some("templates") {
            return None;
        }
        self.rows
            .iter()
            .find(|(row, _)| row.parent().is_some() && row.is_selected())
            .map(|(_, config)| config.clone())
    }
}

async fn delete_template(window: &RnAppWindow, settings: &gio::Settings, name: &str) -> bool {
    let body = format!(
        "{}\n{}",
        name,
        gettext("Existing notebooks will stay unchanged.")
    );
    let dialog = adw::AlertDialog::new(Some(&gettext("Delete template?")), Some(&body));
    dialog.add_response("cancel", &gettext("Cancel"));
    dialog.add_response("delete", &gettext("Delete Template"));
    dialog.set_response_appearance("delete", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    if dialog.choose_future(Some(window)).await != "delete" {
        return false;
    }
    let mut saved = settings.get::<Templates>(KEY);
    saved.remove(name);
    if settings.set(KEY, saved).is_err() {
        window
            .overlays()
            .dispatch_toast_error(&gettext("Could not delete the notebook template."));
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_round_trip_paper_and_layout_only() {
        let mut config = DocumentConfig {
            layout: Layout::FixedSize,
            ..Default::default()
        };
        config.format.set_width(1200.);
        config.format.set_height(800.);
        config.format.set_dpi(144.);
        config.background.pattern = PatternStyle::Grid;
        config.background.pattern_size = na::vector![18., 24.];
        let encoded = serde_json::to_string(&config).unwrap();
        let restored = read_config(&encoded).unwrap();
        assert_eq!(restored.layout, Layout::FixedSize);
        assert_eq!(restored.format.orientation(), Orientation::Landscape);
        assert_eq!(
            restored.background.pattern_size,
            config.background.pattern_size
        );
        assert_eq!(restored.background.pattern, PatternStyle::Grid);
        assert_eq!(restored.format.dpi(), 144.);
        assert!(!encoded.contains("stroke_components"));
        assert!(read_config("invalid").is_none());
        assert!(read_config(r#"{"format":{"width":0}}"#).is_none());
    }
}
