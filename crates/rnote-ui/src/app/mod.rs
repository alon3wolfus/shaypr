// Modules
mod appactions;
mod notebookhome;
mod touchsetup;

// Imports
use crate::{
    RnAppMenu, RnAppWindow, RnCanvas, RnCanvasMenu, RnCanvasWrapper, RnColorPicker, RnIconPicker,
    RnMainHeader, RnOverlays, RnPenPicker, RnPensSideBar, RnSettingsPanel, RnSidebar,
    RnStrokeContentPreview, RnStrokeWidthPicker, RnUnitEntry, RnWorkspaceBrowser,
    colorpicker::RnColorPad, colorpicker::RnColorSetter, config, penssidebar::RnBrushPage,
    penssidebar::RnEraserPage, penssidebar::RnSelectorPage, penssidebar::RnShaperPage,
    penssidebar::RnToolsPage, penssidebar::RnTypewriterPage, settingspanel::RnPenShortcutRow,
    strokewidthpicker::RnStrokeWidthPreview, strokewidthpicker::RnStrokeWidthSetter,
    strokewidthpicker::StrokeWidthPreviewStyle, workspacebrowser::RnFileRow,
    workspacebrowser::RnWorkspacesBar, workspacebrowser::workspacesbar::RnWorkspaceRow,
};
use adw::subclass::prelude::AdwApplicationImpl;
use gtk4::{WindowGroup, gio, glib, glib::clone, prelude::*, subclass::prelude::*};

mod imp {
    use super::*;

    #[derive(Debug)]
    pub(crate) struct RnApp {
        pub(crate) app_settings: Option<gio::Settings>,
        recovery_checked: std::cell::Cell<bool>,
    }

    impl Default for RnApp {
        fn default() -> Self {
            let default_source = gio::SettingsSchemaSource::default();
            let schema = default_source
                .as_ref()
                .and_then(|source| source.lookup(config::APP_ID, true))
                .or_else(|| {
                    let schemas = crate::env::data_dir().ok()?.join("glib-2.0/schemas");
                    gio::SettingsSchemaSource::from_directory(
                        schemas, default_source.as_ref(), false,
                    )
                    .ok()?
                    .lookup(config::APP_ID, false)
                });
            let app_settings = schema.map(|schema| {
                gio::Settings::new_full(&schema, None::<&gio::SettingsBackend>, None)
            });

            Self {
                app_settings,
                recovery_checked: std::cell::Cell::new(false),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RnApp {
        const NAME: &'static str = "RnApp";
        type Type = super::RnApp;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for RnApp {}

    impl ApplicationImpl for RnApp {
        fn startup(&self) {
            let obj = self.obj();
            self.parent_startup();

            self.setup_buildables();
            obj.setup_actions();
            obj.setup_action_accels();
        }

        fn activate(&self) {
            self.parent_activate();

            // init and show a new window
            self.new_appwindow_init_show(None);
        }

        fn open(&self, files: &[gio::File], hint: &str) {
            self.parent_open(files, hint);

            let input_file = files.first().cloned();
            if let Some(appwindow) = self
                .obj()
                .active_window()
                .map(|w| w.downcast::<RnAppWindow>().unwrap())
            {
                if let Some(input_file) = input_file {
                    glib::spawn_future_local(clone!(
                        #[weak]
                        appwindow,
                        async move {
                            if let Some(action) = appwindow.lookup_action("show-editor") {
                                action.activate(None);
                            }
                            appwindow.open_file_w_dialogs(input_file, None, true).await;
                        }
                    ));
                }
            } else {
                self.new_appwindow_init_show(input_file);
            }
        }
    }

    impl GtkApplicationImpl for RnApp {}

    impl AdwApplicationImpl for RnApp {}

    impl RnApp {
        /// Custom buildable Widgets need to register
        fn setup_buildables(&self) {
            RnAppWindow::static_type();
            RnOverlays::static_type();
            RnCanvasWrapper::static_type();
            RnCanvas::static_type();
            RnColorPicker::static_type();
            RnColorSetter::static_type();
            RnColorPad::static_type();
            RnCanvasMenu::static_type();
            RnSettingsPanel::static_type();
            RnAppMenu::static_type();
            RnMainHeader::static_type();
            RnPensSideBar::static_type();
            RnBrushPage::static_type();
            RnShaperPage::static_type();
            RnEraserPage::static_type();
            RnSelectorPage::static_type();
            RnTypewriterPage::static_type();
            RnToolsPage::static_type();
            RnWorkspaceBrowser::static_type();
            RnWorkspacesBar::static_type();
            RnFileRow::static_type();
            RnWorkspaceRow::static_type();
            RnUnitEntry::static_type();
            RnIconPicker::static_type();
            RnPenShortcutRow::static_type();
            RnStrokeWidthPicker::static_type();
            RnStrokeWidthSetter::static_type();
            RnStrokeWidthPreview::static_type();
            StrokeWidthPreviewStyle::static_type();
            RnStrokeContentPreview::static_type();
            RnSidebar::static_type();
            RnPenPicker::static_type();
        }

        /// Initializes and shows a new app window
        pub(crate) fn new_appwindow_init_show(&self, input_file: Option<gio::File>) {
            let appwindow = RnAppWindow::new(self.obj().upcast_ref::<gtk4::Application>());
            appwindow.init();
            if let Some(settings) = self.obj().app_settings() {
                super::touchsetup::apply_accent(&appwindow, &settings.string("editor-accent"));
                let dock = gio::Settings::create_action(&settings, "pen-dock-position");
                appwindow.add_action(&dock);
                settings.connect_changed(
                    Some("pen-dock-position"),
                    clone!(
                        #[weak]
                        appwindow,
                        move |settings, _| {
                            appwindow.overlays().place_pen_dock(&settings.string("pen-dock-position"), appwindow.righthanded());
                        }
                    ),
                );
                appwindow.connect_notify_local(
                    Some("righthanded"),
                    clone!(
                        #[strong]
                        settings,
                        move |window, _| {
                            window.overlays().place_pen_dock(&settings.string("pen-dock-position"), window.righthanded());
                        }
                    ),
                );
                appwindow.overlays().place_pen_dock(&settings.string("pen-dock-position"), appwindow.righthanded());
                let shape = gio::SimpleAction::new_stateful(
                    "hold-to-shape", None, &settings.boolean("hold-to-shape").to_variant(),
                );
                shape.connect_change_state(move |action, state| {
                    if let Some(state) = state.and_then(|value| value.get::<bool>())
                        && settings.set_boolean("hold-to-shape", state).is_ok()
                    {
                        action.set_state(&state.to_variant());
                    }
                });
                appwindow.add_action(&shape);
            }
            let relocate = gio::SimpleAction::new("relocate-writing-region", None);
            relocate.connect_activate(clone!(
                #[weak]
                appwindow,
                move |_, _| {
                    if let Some(canvas) = appwindow.active_tab_canvas() {
                        canvas.relocate_writing_region();
                    }
                }
            ));
            appwindow.add_action(&relocate);
            let calibrate = gio::SimpleAction::new("calibrate-touch", None);
            calibrate.connect_activate(clone!(
                #[weak]
                appwindow,
                move |_, _| {
                    if let Some(settings) = appwindow.app().app_settings() {
                        super::touchsetup::present(&appwindow, settings);
                    }
                }
            ));
            appwindow.add_action(&calibrate);
            for (name, ruled) in [("plain-paper", false), ("ruled-paper", true)] {
                let paper = gio::SimpleAction::new(name, None);
                paper.connect_activate(clone!(
                    #[weak]
                    appwindow,
                    move |_, _| {
                        use rnote_engine::document::background::PatternStyle;
                        let Some(canvas) = appwindow.active_tab_canvas() else {
                            return;
                        };
                        let mut engine = canvas.engine_mut();
                        engine.document.config.format.show_borders = true;
                        engine.document.config.background.pattern = if ruled {
                            PatternStyle::Lines
                        } else {
                            PatternStyle::None
                        };
                        let mut flags = engine.background_rendering_regenerate();
                        flags.store_modified = true;
                        drop(engine);
                        appwindow.handle_widget_flags(flags, &canvas);
                        appwindow.refresh_ui();
                    }
                ));
                appwindow.add_action(&paper);
            }
            for (name, front) in [("selection-front", true), ("selection-back", false)] {
                let action = gio::SimpleAction::new(name, None);
                action.connect_activate(clone!(
                    #[weak]
                    appwindow,
                    move |_, _| {
                        if let Some(canvas) = appwindow.active_tab_canvas() {
                            let flags = canvas.engine_mut().restack_selection(front);
                            appwindow.handle_widget_flags(flags, &canvas);
                        }
                    }
                ));
                appwindow.add_action(&action);
            }
            let markdown = gio::SimpleAction::new("export-markdown", None);
            markdown.connect_activate(clone!(
                #[weak]
                appwindow,
                move |_, _| {
                    if let Some(canvas) = appwindow.active_tab_canvas() {
                        glib::spawn_future_local(async move {
                            crate::dialogs::export::export_typed_markdown(&appwindow, &canvas).await;
                        });
                    }
                }
            ));
            appwindow.add_action(&markdown);
            let rotate_page = gio::SimpleAction::new("rotate-page", None);
            rotate_page.connect_activate(clone!(
                #[weak]
                appwindow,
                move |_, _| {
                    let Some(canvas) = appwindow.active_tab_canvas() else {
                        return;
                    };
                    let mut format = canvas.engine_ref().document.config.format;
                    let (width, height) = (format.width(), format.height());
                    if width == height {
                        return;
                    }
                    format.set_width(height);
                    format.set_height(width);
                    let flags = canvas.engine_mut().set_doc_format(format);
                    appwindow.handle_widget_flags(flags, &canvas);
                    appwindow.refresh_page_rail();
                }
            ));
            appwindow.add_action(&rotate_page);
            // create a window group for each app window
            // to make modals only impact the current app
            // window.
            // See issue #1461
            super::notebookhome::install(&appwindow, input_file.is_some());
            let window_group = WindowGroup::new();
            window_group.add_window(&appwindow);

            appwindow.present();

            if let Some(settings) = self.obj().app_settings()
                && !settings.boolean("toolbar-setup-complete")
            {
                super::touchsetup::present(&appwindow, settings);
            }

            // Open an explicitly requested file first. Recovered notebooks
            // always remain unsaved drafts and never replace that file.
            let check_drafts = !self.recovery_checked.replace(true);
            glib::spawn_future_local(clone!(
                #[weak]
                appwindow,
                async move {
                    if let Some(input_file) = input_file {
                        appwindow.open_file_w_dialogs(input_file, None, false).await;
                    }
                    if check_drafts {
                        appwindow.offer_draft_recovery().await;
                    }
                }
            ));
        }
    }
}

glib::wrapper! {
    pub(crate) struct RnApp(ObjectSubclass<imp::RnApp>)
        @extends gio::Application, gtk4::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl Default for RnApp {
    fn default() -> Self {
        Self::new()
    }
}

impl RnApp {
    pub(crate) fn new() -> Self {
        glib::Object::builder()
            .property("application-id", config::APP_ID)
            .property("resource-base-path", config::APP_IDPATH)
            .property("flags", gio::ApplicationFlags::HANDLES_OPEN)
            .property("register-session", true)
            .build()
    }

    /// Returns the app settings, if the schema is found in the compiled gschema. If not, returns None.
    ///
    /// Callers that query the settings should implement good default fallback accordingly
    pub(crate) fn app_settings(&self) -> Option<gio::Settings> {
        self.imp().app_settings.clone()
    }

    pub(crate) fn settings_schema_found(&self) -> bool {
        self.app_settings().is_some()
    }

    pub(crate) fn new_appwindow_init_show(&self) {
        self.imp().new_appwindow_init_show(None);
    }
}
