// Modules
mod actions;
mod appsettings;
mod docscan;
mod document_import;
mod imp;
mod new_notebook;
mod table;
mod templates;
mod writing_desk;

// Imports
use crate::{
    FileType, RnApp, RnCanvas, RnCanvasWrapper, RnMainHeader, RnOverlays, RnSidebar, config,
    dialogs, env,
};
use adw::{prelude::*, subclass::prelude::*};
use core::cell::{Ref, RefMut};
use gettextrs::gettext;
use gtk4::{Application, IconTheme, Widget, gdk, gio, glib};
use rnote_compose::Color;
use rnote_engine::document::DocumentConfig;
use rnote_engine::engine::{EngineConfig, EngineConfigShared};
use rnote_engine::ext::GdkRGBAExt;
use rnote_engine::pens::PenStyle;
use rnote_engine::pens::pensconfig::brushconfig::BrushStyle;
use rnote_engine::pens::pensconfig::shaperconfig::ShaperStyle;
use rnote_engine::{WidgetFlags, engine::EngineTask};
use std::path::Path;
use tracing::{debug, error};

glib::wrapper! {
    pub(crate) struct RnAppWindow(ObjectSubclass<imp::RnAppWindow>)
        @extends Widget, gtk4::Window, adw::Window, gtk4::ApplicationWindow, adw::ApplicationWindow,
        @implements gio::ActionGroup, gio::ActionMap, gtk4::Accessible, gtk4::Buildable,
                    gtk4::ConstraintTarget, gtk4::Native, gtk4::Root, gtk4::ShortcutManager;
}

const NAVIGATION_IDLE: std::time::Duration = std::time::Duration::from_millis(1200);

#[derive(Debug)]
struct TouchNavigation {
    contacts: std::collections::HashSet<usize>,
    released: Option<std::time::Instant>,
}

impl TouchNavigation {
    fn new(first: usize, second: usize) -> Self {
        Self {
            contacts: [first, second].into(),
            released: None,
        }
    }

    fn press(&mut self, id: usize) {
        self.contacts.insert(id);
        self.released = None;
    }

    fn release(&mut self, id: usize, now: std::time::Instant) -> bool {
        if self.contacts.remove(&id) && self.contacts.is_empty() {
            self.released = Some(now);
            return true;
        }
        false
    }

    fn expired(&self, now: std::time::Instant) -> bool {
        self.released
            .is_some_and(|t| now.duration_since(t) >= NAVIGATION_IDLE)
    }
}

#[test]
fn navigation_waits_for_last_lift_and_restarts_after_more_panning() {
    use std::time::{Duration, Instant};
    let mut nav = TouchNavigation::new(1, 2);
    let t = Instant::now();
    assert!(!nav.release(2, t));
    assert!(!nav.expired(t + NAVIGATION_IDLE));
    assert!(nav.release(1, t));
    assert!(!nav.expired(t + Duration::from_millis(1199)));
    nav.press(3);
    assert!(!nav.expired(t + NAVIGATION_IDLE));
    assert!(nav.release(3, t + NAVIGATION_IDLE));
    assert!(!nav.expired(t + NAVIGATION_IDLE));
    assert!(nav.expired(t + NAVIGATION_IDLE * 2));
}

impl RnAppWindow {
    const AUTOSAVE_INTERVAL_DEFAULT: u32 = 30;
    const PERIODIC_CONFIGSAVE_INTERVAL: u32 = 10;

    pub(crate) fn new(app: &Application) -> Self {
        glib::Object::builder().property("application", app).build()
    }

    pub(crate) fn engine_config(&self) -> &EngineConfigShared {
        &self.imp().engine_config
    }

    pub(crate) fn document_config_preset_ref(&self) -> Ref<'_, DocumentConfig> {
        self.imp().document_config_preset.borrow()
    }

    pub(crate) fn document_config_preset_mut(&self) -> RefMut<'_, DocumentConfig> {
        self.imp().document_config_preset.borrow_mut()
    }

    #[allow(unused)]
    pub(crate) fn pen_sounds(&self) -> bool {
        self.property::<bool>("pen-sounds")
    }

    #[allow(unused)]
    pub(crate) fn set_pen_sounds(&self, pen_sounds: bool) {
        self.set_property("pen-sounds", pen_sounds.to_value());
    }

    #[allow(unused)]
    pub(crate) fn snap_positions(&self) -> bool {
        self.property::<bool>("snap-positions")
    }

    #[allow(unused)]
    pub(crate) fn set_snap_positions(&self, snap_positions: bool) {
        self.set_property("snap-positions", snap_positions.to_value());
    }

    #[allow(unused)]
    pub(crate) fn pen_style(&self) -> PenStyle {
        PenStyle::from_variant(&self.property::<glib::Variant>("pen-style")).unwrap()
    }

    #[allow(unused)]
    pub(crate) fn set_pen_style(&self, pen_style: PenStyle) {
        self.set_property("pen-style", pen_style.to_variant().to_value());
    }

    #[allow(unused)]
    pub(crate) fn autosave(&self) -> bool {
        self.property::<bool>("autosave")
    }

    #[allow(unused)]
    pub(crate) fn set_autosave(&self, autosave: bool) {
        self.set_property("autosave", autosave.to_value());
    }

    #[allow(unused)]
    pub(crate) fn autosave_interval_secs(&self) -> u32 {
        self.property::<u32>("autosave-interval-secs")
    }

    #[allow(unused)]
    pub(crate) fn set_autosave_interval_secs(&self, autosave_interval_secs: u32) {
        self.set_property("autosave-interval-secs", autosave_interval_secs.to_value());
    }

    #[allow(unused)]
    pub(crate) fn righthanded(&self) -> bool {
        self.property::<bool>("righthanded")
    }

    #[allow(unused)]
    pub(crate) fn set_righthanded(&self, righthanded: bool) {
        self.set_property("righthanded", righthanded.to_value());
    }

    #[allow(unused)]
    pub(crate) fn block_pinch_zoom(&self) -> bool {
        self.property::<bool>("block-pinch-zoom")
    }

    #[allow(unused)]
    pub(crate) fn set_block_pinch_zoom(&self, block_pinch_zoom: bool) {
        self.set_property("block-pinch-zoom", block_pinch_zoom.to_value());
    }

    #[allow(unused)]
    pub(crate) fn respect_borders(&self) -> bool {
        self.property::<bool>("respect-borders")
    }

    #[allow(unused)]
    pub(crate) fn set_respect_borders(&self, respect_borders: bool) {
        self.set_property("respect-borders", respect_borders.to_value());
    }

    #[allow(unused)]
    pub(crate) fn touch_drawing(&self) -> bool {
        self.property::<bool>("touch-drawing")
    }

    #[allow(unused)]
    pub(crate) fn set_touch_drawing(&self, touch_drawing: bool) {
        self.set_property("touch-drawing", touch_drawing.to_value());
    }

    pub(crate) fn allow_multitouch(&self) -> bool {
        self.property::<bool>("allow-multitouch")
    }

    pub(crate) fn advanced_toolbar(&self) -> bool {
        self.property::<bool>("advanced-toolbar")
    }

    pub(crate) fn set_advanced_toolbar(&self, advanced: bool) {
        self.set_property("advanced-toolbar", advanced);
    }

    pub(crate) fn select_simple_brush(&self, style: BrushStyle) {
        self.overlays().penssidebar().brush_page().set_brush_style(style);
        self.set_pen_style(PenStyle::Brush);
        self.refresh_ui();
    }

    #[allow(unused)]
    pub(crate) fn focus_mode(&self) -> bool {
        self.property::<bool>("focus-mode")
    }

    #[allow(unused)]
    pub(crate) fn set_focus_mode(&self, focus_mode: bool) {
        self.set_property("focus-mode", focus_mode.to_value());
    }

    #[allow(unused)]
    pub(crate) fn devel_mode(&self) -> bool {
        self.property::<bool>("devel-mode")
    }

    #[allow(unused)]
    pub(crate) fn set_devel_mode(&self, devel_mode: bool) {
        self.set_property("devel-mode", devel_mode.to_value());
    }

    #[allow(unused)]
    pub(crate) fn visual_debug(&self) -> bool {
        self.property::<bool>("visual-debug")
    }

    #[allow(unused)]
    pub(crate) fn set_visual_debug(&self, visual_debug: bool) {
        self.set_property("visual-debug", visual_debug.to_value());
    }

    #[allow(unused)]
    pub(crate) fn save_in_progress(&self) -> bool {
        self.property::<bool>("save-in-progress")
    }

    #[allow(unused)]
    pub(crate) fn set_save_in_progress(&self, save_in_progress: bool) {
        self.set_property("save-in-progress", save_in_progress.to_value());
    }

    pub(crate) fn app(&self) -> RnApp {
        self.application().unwrap().downcast::<RnApp>().unwrap()
    }

    pub(crate) fn overview(&self) -> adw::TabOverview {
        self.imp().overview.get()
    }

    pub(crate) fn main_header(&self) -> RnMainHeader {
        self.imp().main_header.get()
    }

    pub(crate) fn split_view(&self) -> adw::OverlaySplitView {
        self.imp().split_view.get()
    }

    pub(crate) fn sidebar(&self) -> RnSidebar {
        self.imp().sidebar.get()
    }

    pub(crate) fn overlays(&self) -> RnOverlays {
        self.imp().overlays.get()
    }

    /// Must be called after application is associated with the window else the init will panic
    pub(crate) fn init(&self) {
        let imp = self.imp();

        // The saved engine config can override the default highlighter color.
        self.engine_config()
            .write()
            .pens_config
            .brush_config
            .marker_options
            .stroke_color = Some(Color::new(1.0, 0.85, 0.15, 0.45));

        imp.overlays.get().init(self);
        imp.sidebar.get().init(self);
        imp.main_header.get().init(self);

        // actions and settings AFTER widget inits
        self.setup_icon_theme();
        self.setup_actions();
        self.setup_writing_desk();
        self.setup_action_accels();
        self.protect_controls_during_touch_writing();

        if !self.app().settings_schema_found() {
            // Display an error toast if settings schema could not be found
            self.overlays().dispatch_toast_error(&gettext(
                "Settings schema is not installed. App settings could not be loaded and won't be saved.",
            ));
        } else {
            if let Err(e) = self.setup_settings_binds() {
                error!("Failed to setup settings binds, Err: {e:?}");
            }
            if let Err(e) = self.setup_periodic_save() {
                error!("Failed to setup periodic save, Err: {e:?}");
            }
            if let Err(e) = self.load_settings() {
                error!("Failed to load initial settings, Err: {e:?}");
            }
        }

        // An initial tab (canvas).
        self.add_initial_tab();

        // Anything that needs to be done right before showing the appwindow

        self.refresh_ui();
    }

    pub(crate) fn navigating_by_touch(&self) -> bool {
        self.imp().navigation.borrow().is_some()
    }

    pub(crate) fn begin_touch_navigation(&self, first: usize, second: usize) {
        if !self.touch_drawing() {
            return;
        }
        self.imp()
            .navigation
            .replace(Some(TouchNavigation::new(first, second)));
        self.notify("touch-drawing");
    }

    // Watch at window capture phase. Native scrolling may claim subsequent
    // gestures before the canvas itself receives their end or cancel events.
    fn track_touch_navigation(&self, id: usize, phase: gdk::EventType) {
        use gdk::EventType::{TouchBegin, TouchCancel, TouchEnd};
        let mut state = self.imp().navigation.borrow_mut();
        let Some(nav) = state.as_mut() else { return };
        if phase == TouchBegin {
            nav.press(id);
        } else if matches!(phase, TouchEnd | TouchCancel)
            && nav.release(id, std::time::Instant::now())
        {
            // GLib's clock rounds to microseconds. Allow one tick before
            // comparing against the higher-resolution Instant.
            glib::timeout_add_local_once(
                NAVIGATION_IDLE + std::time::Duration::from_millis(1),
                glib::clone!(
                    #[weak(rename_to = window)]
                    self,
                    move || {
                        let mut state = window.imp().navigation.borrow_mut();
                        if state
                            .as_ref()
                            .is_some_and(|nav| nav.expired(std::time::Instant::now()))
                        {
                            state.take();
                            drop(state);
                            window.notify("touch-drawing");
                        }
                    }
                ),
            );
        }
    }

    /// Keep a new touch on a toolbar from activating it during a writing stroke.
    fn protect_controls_during_touch_writing(&self) {
        use gtk4::{EventControllerLegacy, PickFlags, PropagationPhase};
        use std::{cell::RefCell, collections::HashSet};

        let ignored = RefCell::new(HashSet::new());
        let controller = EventControllerLegacy::builder()
            .propagation_phase(PropagationPhase::Capture)
            .build();
        controller.connect_event(gtk4::glib::clone!(
            #[weak(rename_to = window)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, event| {
                use gdk::EventType::{TouchBegin, TouchCancel, TouchEnd, TouchUpdate};
                let phase = event.event_type();
                if !matches!(phase, TouchBegin | TouchUpdate | TouchEnd | TouchCancel) {
                    return glib::Propagation::Proceed;
                }
                let id = event.event_sequence().as_ptr() as usize;
                if phase != TouchBegin {
                    window.track_touch_navigation(id, phase);
                }
                let mut ignored = ignored.borrow_mut();
                if match phase {
                    TouchEnd | TouchCancel => ignored.remove(&id),
                    _ => ignored.contains(&id),
                } {
                    return glib::Propagation::Stop;
                }
                if phase == TouchBegin
                    && let Some(canvas) = window.active_tab_canvas()
                    && (canvas.single_touch_stroke_active() || window.navigating_by_touch())
                    && let Some(surface) = event.surface()
                    && window.surface().as_ref() == Some(&surface)
                    && let Some((x, y)) = event.position()
                {
                    let (ox, oy) = window.surface_transform();
                    let on_canvas = window.pick(x - ox, y - oy, PickFlags::DEFAULT)
                        .is_some_and(|widget| widget == *canvas.upcast_ref::<Widget>() || widget.is_ancestor(&canvas));
                    if on_canvas {
                        window.track_touch_navigation(id, phase);
                    } else if canvas.single_touch_stroke_active() {
                        ignored.insert(id);
                        return glib::Propagation::Stop;
                    }
                }
                glib::Propagation::Proceed
            }
        ));
        self.add_controller(controller);
    }

    fn setup_icon_theme(&self) {
        // add icon theme resource path because automatic lookup does not work in the devel build.
        let app_icon_theme =
            IconTheme::for_display(&<Self as gtk4::prelude::WidgetExt>::display(self));
        app_icon_theme.add_resource_path((String::from(config::APP_IDPATH) + "icons").as_str());
    }

    /// Called to close the window
    pub(crate) fn close_force(&self) {
        if self.app().settings_schema_found() {
            // Saving all state
            if let Err(e) = self.save_to_settings() {
                error!("Failed to save appwindow to settings, Err: {e:?}");
            }
        }

        // Closing the state tasks channel receiver for all tabs
        for tab in self
            .tabs_snapshot()
            .into_iter()
            .map(|p| p.child().downcast::<RnCanvasWrapper>().unwrap())
        {
            tab.canvas().forget_draft();
            let _ = tab.canvas().engine_mut().set_active(false);
            tab.canvas()
                .engine_ref()
                .engine_tasks_tx()
                .send(EngineTask::Quit);
        }

        self.destroy();
    }

    // Returns true if the flags indicate that any loop that handles the flags should be quit. (usually an async event loop)
    pub(crate) fn handle_widget_flags(&self, widget_flags: WidgetFlags, canvas: &RnCanvas) {
        //debug!("handling widget flags: '{widget_flags:?}'");

        if widget_flags.redraw {
            canvas.queue_draw();
        }
        if widget_flags.resize {
            canvas.queue_resize();
        }
        if widget_flags.refresh_ui {
            self.refresh_ui();
            // Reordering sheets can change titles and attachments without
            // changing the position list. Rebuild it on Undo and Redo too.
            if widget_flags.resize && self.active_tab_canvas().as_ref() == Some(canvas) {
                self.refresh_page_rail();
            }
        }
        if widget_flags.store_modified {
            canvas.set_unsaved_changes(true);
            canvas.set_empty(false);
        }
        if widget_flags.view_modified {
            canvas.queue_allocate();
        }
        if widget_flags.store_modified || widget_flags.view_modified || widget_flags.zoomed {
            self.queue_page_list_update(canvas, widget_flags.store_modified);
        }
        if widget_flags.zoomed_temporarily {
            let total_zoom = canvas.engine_ref().camera.total_zoom();

            self.main_header()
                .canvasmenu()
                .refresh_zoom_reset_label(total_zoom);
            canvas.queue_resize();
        }
        if widget_flags.zoomed {
            let total_zoom = canvas.engine_ref().camera.total_zoom();
            let viewport = canvas.engine_ref().camera.viewport();

            canvas.canvas_layout_manager().update_old_viewport(viewport);
            self.main_header()
                .canvasmenu()
                .refresh_zoom_reset_label(total_zoom);
            canvas.queue_resize();
        }
        if widget_flags.deselect_color_setters {
            self.overlays().colorpicker().deselect_setters();
        }
        if let Some(hide_undo) = widget_flags.hide_undo {
            self.overlays()
                .penpicker()
                .undo_button()
                .set_sensitive(!hide_undo);
        }
        if let Some(hide_redo) = widget_flags.hide_redo {
            self.overlays()
                .penpicker()
                .redo_button()
                .set_sensitive(!hide_redo);
        }
        if let Some(enable_text_preprocessing) = widget_flags.enable_text_preprocessing {
            canvas.set_text_preprocessing(enable_text_preprocessing);
        }
    }

    /// Get the active (selected) tab page.
    pub(crate) fn active_tab_page(&self) -> Option<adw::TabPage> {
        self.imp().overlays.tabview().selected_page()
    }

    pub(crate) fn n_tabs_open(&self) -> usize {
        self.imp().overlays.tabview().pages().n_items() as usize
    }

    /// Returns a vector of all tabs of the current windows
    pub(crate) fn get_all_tabs(&self) -> Vec<RnCanvasWrapper> {
        let n_tabs = self.n_tabs_open();
        let mut tabs = Vec::with_capacity(n_tabs);

        for i in 0..n_tabs {
            let wrapper = self
                .imp()
                .overlays
                .tabview()
                .pages()
                .item(i as u32)
                .unwrap()
                .downcast::<adw::TabPage>()
                .unwrap()
                .child()
                .downcast::<crate::RnCanvasWrapper>()
                .unwrap();
            tabs.push(wrapper);
        }
        tabs
    }

    /// Get the active (selected) tab page child.
    pub(crate) fn active_tab_wrapper(&self) -> Option<RnCanvasWrapper> {
        self.active_tab_page()
            .map(|c| c.child().downcast::<RnCanvasWrapper>().unwrap())
    }

    /// Get the active (selected) tab page canvas.
    pub(crate) fn active_tab_canvas(&self) -> Option<RnCanvas> {
        self.active_tab_wrapper().map(|w| w.canvas())
    }

    /// adds the initial tab to the tabview
    fn add_initial_tab(&self) -> adw::TabPage {
        let wrapper = self.new_canvas_wrapper();
        self.append_wrapper_new_tab(&wrapper)
    }

    /// Creates a new canvas wrapper without attaching it as a tab.
    pub(crate) fn new_canvas_wrapper(&self) -> RnCanvasWrapper {
        let wrapper = RnCanvasWrapper::new();
        let widget_flags = wrapper
            .canvas()
            .engine_mut()
            .install_config(self.engine_config(), crate::env::pkg_data_dir().ok());
        wrapper.canvas().engine_mut().document.config = self.document_config_preset_ref().clone();
        self.handle_widget_flags(widget_flags, &wrapper.canvas());
        wrapper
    }

    /// Append the wrapper as a new tab and set it selected.
    pub(crate) fn append_wrapper_new_tab(&self, wrapper: &RnCanvasWrapper) -> adw::TabPage {
        // The tab page connections are handled in page_attached,
        // which is emitted when the page is added to the tabview.
        let page = self.overlays().tabview().append(wrapper);
        self.overlays().tabview().set_selected_page(&page);
        page
    }

    pub(crate) fn tabs_snapshot(&self) -> Vec<adw::TabPage> {
        self.overlays()
            .tabview()
            .pages()
            .snapshot()
            .into_iter()
            .map(|o| o.downcast::<adw::TabPage>().unwrap())
            .collect()
    }

    pub(crate) fn tabs_any_unsaved_changes(&self) -> bool {
        self.overlays()
            .tabview()
            .pages()
            .snapshot()
            .iter()
            .map(|o| {
                o.downcast_ref::<adw::TabPage>()
                    .unwrap()
                    .child()
                    .downcast_ref::<RnCanvasWrapper>()
                    .unwrap()
                    .canvas()
            })
            .any(|c| c.unsaved_changes())
    }

    pub(crate) fn tabs_any_saves_in_progress(&self) -> bool {
        self.overlays()
            .tabview()
            .pages()
            .snapshot()
            .iter()
            .map(|o| {
                o.downcast_ref::<adw::TabPage>()
                    .unwrap()
                    .child()
                    .downcast_ref::<RnCanvasWrapper>()
                    .unwrap()
                    .canvas()
            })
            .any(|c| c.save_in_progress())
    }

    pub(crate) fn tabs_query_file_opened(
        &self,
        input_file_path: impl AsRef<Path>,
    ) -> Option<adw::TabPage> {
        self.overlays()
            .tabview()
            .pages()
            .snapshot()
            .into_iter()
            .filter_map(|o| {
                let tab_page = o.downcast::<adw::TabPage>().unwrap();
                Some((
                    tab_page.clone(),
                    tab_page
                        .child()
                        .downcast_ref::<RnCanvasWrapper>()
                        .unwrap()
                        .canvas()
                        .output_file()?
                        .path()?,
                ))
            })
            .find(|(_, output_file_path)| {
                crate::utils::paths_abs_eq(output_file_path, input_file_path.as_ref())
                    .unwrap_or(false)
            })
            .map(|(found, _)| found)
    }

    /// Set all unselected tabs inactive.
    ///
    /// This clears the rendering and deinits the current pen of the engine in the tabs.
    ///
    /// To set a tab active again and reinit all necessary state, use `canvas.engine_mut().set_active(true)`.
    pub(crate) fn tabs_set_unselected_inactive(&self) {
        for inactive_page in self
            .overlays()
            .tabview()
            .pages()
            .snapshot()
            .into_iter()
            .map(|o| o.downcast::<adw::TabPage>().unwrap())
            .filter(|p| !p.is_selected())
        {
            let canvas = inactive_page
                .child()
                .downcast::<RnCanvasWrapper>()
                .unwrap()
                .canvas();
            // no need to handle the widget flags, since the tabs become inactive
            let _ = canvas.engine_mut().set_active(false);
        }
    }

    /// Request to close the given tab.
    ///
    /// This must then be followed up by close_tab_finish() with confirm = true to close the tab,
    /// or confirm = false to revert.
    pub(crate) fn close_tab_request(&self, tab_page: &adw::TabPage) {
        self.overlays().tabview().close_page(tab_page);
    }

    /// Complete a close_tab_request.
    ///
    /// Closes the given tab when confirm is true, else reverts so that close_tab_request() can be called again.
    pub(crate) fn close_tab_finish(&self, tab_page: &adw::TabPage, confirm: bool) {
        if confirm && let Some(wrapper) = tab_page.child().downcast_ref::<RnCanvasWrapper>() {
            wrapper.canvas().forget_draft();
        }
        self.overlays()
            .tabview()
            .close_page_finish(tab_page, confirm);
    }

    pub(crate) fn refresh_titles(&self, canvas: &RnCanvas) {
        // Titles
        let title = canvas.doc_title_display();
        let subtitle = canvas.doc_folderpath_display();

        self.set_title(Some(
            &(title.clone() + " - " + config::APP_NAME_CAPITALIZED),
        ));

        self.main_header()
            .main_title_unsaved_indicator()
            .set_visible(canvas.unsaved_changes());
        if canvas.unsaved_changes() {
            self.main_header()
                .main_title()
                .add_css_class("unsaved_changes");
        } else {
            self.main_header()
                .main_title()
                .remove_css_class("unsaved_changes");
        }

        let window_title = self.main_header().main_title();
        window_title.set_title(&title);
        window_title.set_tooltip_text(Some(&subtitle));
    }

    pub(crate) fn record_recent_note(&self, file: &gio::File) {
        let Some(settings) = self.app().app_settings() else { return; };
        let uri = file.uri();
        let previous = settings.strv("recent-notes");
        let recent = recent_note_order(uri.as_str(), previous.iter().map(|item| item.as_str()));
        if let Err(error) = settings.set_strv("recent-notes", recent) {
            tracing::warn!(?error, "Could not record the recent note");
        }
    }

    /// Open the file, with import dialogs when appropriate.
    ///
    /// When the file is a rnote save file, `rnote_file_new_tab` determines if a new tab is opened,
    /// or if it loads and overwrites the content of the current active one.
    pub(crate) async fn open_file_w_dialogs(
        &self,
        input_file: gio::File,
        target_pos: Option<na::Vector2<f64>>,
        rnote_file_new_tab: bool,
    ) {
        self.overlays().progressbar_start_pulsing();
        match self
            .try_open_file(input_file, target_pos, rnote_file_new_tab)
            .await
        {
            Ok(true) => {
                if let Some(action) = self.lookup_action("show-editor") {
                    action.activate(None);
                }
                self.overlays().progressbar_finish();
            }
            Ok(false) => {
                self.overlays().progressbar_abort();
            }
            Err(e) => {
                error!("Opening file with dialogs failed, Err: {e:?}");

                self.overlays()
                    .dispatch_toast_error(&format!("{}: {e:#}", gettext("Opening file failed")));
                self.overlays().progressbar_abort();
            }
        }
    }

    pub(crate) async fn open_matching_pdf_page(&self, file: &gio::File, page: usize) {
        self.overlays().progressbar_start_pulsing();
        let result = async {
            let (bytes, _) = file.load_bytes_future().await?;
            let wrapper = self.new_canvas_wrapper();
            let canvas = wrapper.canvas();
            let prefs = self.engine_config().read().import_prefs.pdf_import_prefs;
            canvas
                .load_in_pdf_bytes(
                    prefs,
                    bytes.to_vec(),
                    Some(na::vector![0.0, 0.0]),
                    Some(page..page + 1),
                    None,
                )
                .await?;
            self.append_wrapper_new_tab(&wrapper);
            Ok::<_, anyhow::Error>(())
        }.await;
        if let Err(error) = result {
            self.overlays().progressbar_abort();
            self.overlays().dispatch_toast_error(&gettext("Could not open the matching PDF page."));
            tracing::warn!(?error, "Could not open PDF search result");
        } else {
            self.overlays().progressbar_finish();
        }
    }

    /// Internal method for opening/importing content from a file with a supported content type.
    ///
    /// Returns Ok(true) if file was imported, Ok(false) if not, Err(_) if the import failed.
    async fn try_open_file(
        &self,
        input_file: gio::File,
        target_pos: Option<na::Vector2<f64>>,
        rnote_file_new_tab: bool,
    ) -> anyhow::Result<bool> {
        let file_imported = match FileType::lookup_file_type(&input_file) {
            FileType::RnoteFile => {
                let input_file_path = input_file.path().ok_or_else(|| {
                    anyhow::anyhow!("Could not open file '{input_file:?}', file path is None.")
                })?;

                // we grab focus
                self.present();
                // If the file is already opened in a tab, simply switch to it
                if let Some(page) = self.tabs_query_file_opened(input_file_path) {
                    self.overlays().tabview().set_selected_page(&page);
                    self.record_recent_note(&input_file);
                    false
                } else {
                    let (rnote_file_new_tab, wrapper) =
                        match (rnote_file_new_tab, self.active_tab_wrapper()) {
                            (true, None) => (true, self.new_canvas_wrapper()),
                            // Create a new tab when the existing is already used
                            (true, Some(active_wrapper))
                                if !active_wrapper.canvas().empty()
                                    || active_wrapper.canvas().output_file().is_some() =>
                            {
                                (true, self.new_canvas_wrapper())
                            }
                            // Reuse the existing empty tab otherwise
                            (true, Some(active_wrapper)) => (false, active_wrapper),
                            (false, None) => (true, self.new_canvas_wrapper()),
                            (false, Some(active_wrapper)) => (false, active_wrapper),
                        };

                    let (bytes, _) = input_file.load_bytes_future().await?;
                    let widget_flags = wrapper
                        .canvas()
                        .load_in_rnote_bytes(bytes.to_vec(), input_file.path())
                        .await?;
                    if rnote_file_new_tab {
                        self.append_wrapper_new_tab(&wrapper);
                    }
                    self.handle_widget_flags(widget_flags, &wrapper.canvas());
                    self.record_recent_note(&input_file);
                    true
                }
            }
            FileType::VectorImageFile => {
                let canvas = self
                    .active_tab_wrapper()
                    .ok_or_else(|| anyhow::anyhow!("No active tab to import into"))?
                    .canvas();
                let (bytes, _) = input_file.load_bytes_future().await?;
                canvas
                    .load_in_vectorimage_bytes(bytes.to_vec(), target_pos, self.respect_borders())
                    .await?;
                true
            }
            FileType::BitmapImageFile => {
                let canvas = self
                    .active_tab_wrapper()
                    .ok_or_else(|| anyhow::anyhow!("No active tab to import into"))?
                    .canvas();
                let (bytes, _) = input_file.load_bytes_future().await?;
                canvas
                    .load_in_bitmapimage_bytes(bytes.to_vec(), target_pos, self.respect_borders())
                    .await?;
                true
            }
            FileType::XoppFile => {
                // a new tab for xopp file import
                let wrapper = self.new_canvas_wrapper();
                let canvas = wrapper.canvas();
                let file_imported =
                    dialogs::import::dialog_import_xopp_w_prefs(self, &canvas, input_file).await?;
                if file_imported {
                    self.append_wrapper_new_tab(&wrapper);
                }
                file_imported
            }
            FileType::PdfFile => {
                let canvas = self
                    .active_tab_wrapper()
                    .ok_or_else(|| anyhow::anyhow!("No active tab to import into"))?
                    .canvas();
                dialogs::import::dialog_import_pdf_w_prefs(self, &canvas, input_file, target_pos)
                    .await?
            }
            FileType::OneNoteFile => {
                self.import_onenote(&input_file).await?;
                true
            }
            FileType::DocumentTextFile => {
                self.import_document_text(&input_file).await?;
                true
            }
            FileType::PlaintextFile => {
                let canvas = self
                    .active_tab_wrapper()
                    .ok_or_else(|| anyhow::anyhow!("No active tab to import into"))?
                    .canvas();
                let (bytes, _) = input_file.load_bytes_future().await?;
                canvas.load_in_text(String::from_utf8(bytes.to_vec())?, target_pos)?;
                true
            }
            FileType::Folder => {
                if let Some(dir) = input_file.path() {
                    self.sidebar()
                        .workspacebrowser()
                        .workspacesbar()
                        .set_selected_workspace_dir(dir);
                }
                false
            }
            FileType::Unsupported => {
                return Err(anyhow::anyhow!("Tried to open unsupported file type"));
            }
        };

        if file_imported {
            self.refresh_page_rail();
        }
        Ok(file_imported)
    }

    /// Refresh the UI from the global state and from the current active tab page.
    pub(crate) fn refresh_ui(&self) {
        let canvas = self.active_tab_canvas();

        self.overlays().penssidebar().brush_page().refresh_ui(self);
        self.overlays().penssidebar().shaper_page().refresh_ui(self);
        self.overlays()
            .penssidebar()
            .typewriter_page()
            .refresh_ui(self);
        self.overlays().penssidebar().eraser_page().refresh_ui(self);
        self.overlays()
            .penssidebar()
            .selector_page()
            .refresh_ui(self);
        self.overlays().penssidebar().tools_page().refresh_ui(self);
        self.sidebar().settings_panel().refresh_ui(self);

        if let Some(canvas) = canvas {
            self.refresh_titles(&canvas);

            // Avoids already borrowed
            let pen_style = canvas.engine_ref().current_pen_style_w_override();
            let pen_sounds = canvas.engine_ref().pen_sounds();
            let snap_positions = self.engine_config().read().snap_positions;
            let total_zoom = canvas.engine_ref().camera.total_zoom();
            let can_undo = canvas.engine_ref().can_undo();
            let can_redo = canvas.engine_ref().can_redo();
            let visual_debug = self.engine_config().read().visual_debug;

            self.overlays()
                .penpicker()
                .undo_button()
                .set_sensitive(can_undo);
            self.overlays()
                .penpicker()
                .redo_button()
                .set_sensitive(can_redo);
            self.main_header()
                .canvasmenu()
                .refresh_zoom_reset_label(total_zoom);
            self.set_pen_style(pen_style);
            self.set_pen_sounds(pen_sounds);
            self.set_snap_positions(snap_positions);
            self.set_visual_debug(visual_debug);

            // Current pen
            match pen_style {
                PenStyle::Brush => {
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("brush_page");

                    let style = self.engine_config().read().pens_config.brush_config.style;
                    match style {
                        BrushStyle::Marker => {
                            let stroke_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .brush_config
                                .marker_options
                                .stroke_color
                                .unwrap_or(Color::TRANSPARENT);
                            let fill_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .brush_config
                                .marker_options
                                .fill_color
                                .unwrap_or(Color::TRANSPARENT);
                            self.overlays()
                                .colorpicker()
                                .set_stroke_color(gdk::RGBA::from_compose_color(stroke_color));
                            self.overlays()
                                .colorpicker()
                                .set_fill_color(gdk::RGBA::from_compose_color(fill_color));
                        }
                        BrushStyle::Solid => {
                            let stroke_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .brush_config
                                .solid_options
                                .stroke_color
                                .unwrap_or(Color::TRANSPARENT);
                            let fill_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .brush_config
                                .solid_options
                                .fill_color
                                .unwrap_or(Color::TRANSPARENT);
                            self.overlays()
                                .colorpicker()
                                .set_stroke_color(gdk::RGBA::from_compose_color(stroke_color));
                            self.overlays()
                                .colorpicker()
                                .set_fill_color(gdk::RGBA::from_compose_color(fill_color));
                        }
                        BrushStyle::Textured => {
                            let stroke_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .brush_config
                                .textured_options
                                .stroke_color
                                .unwrap_or(Color::TRANSPARENT);
                            self.overlays()
                                .colorpicker()
                                .set_stroke_color(gdk::RGBA::from_compose_color(stroke_color));
                        }
                    }
                }
                PenStyle::Shaper => {
                    self.overlays().penpicker().shaper_toggle().set_active(true);
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("shaper_page");

                    let style = self.engine_config().read().pens_config.shaper_config.style;
                    match style {
                        ShaperStyle::Smooth => {
                            let stroke_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .shaper_config
                                .smooth_options
                                .stroke_color
                                .unwrap_or(Color::TRANSPARENT);
                            let fill_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .shaper_config
                                .smooth_options
                                .fill_color
                                .unwrap_or(Color::TRANSPARENT);
                            self.overlays()
                                .colorpicker()
                                .set_stroke_color(gdk::RGBA::from_compose_color(stroke_color));
                            self.overlays()
                                .colorpicker()
                                .set_fill_color(gdk::RGBA::from_compose_color(fill_color));
                        }
                        ShaperStyle::Rough => {
                            let stroke_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .shaper_config
                                .rough_options
                                .stroke_color
                                .unwrap_or(Color::TRANSPARENT);
                            let fill_color = self
                                .engine_config()
                                .read()
                                .pens_config
                                .shaper_config
                                .rough_options
                                .fill_color
                                .unwrap_or(Color::TRANSPARENT);
                            self.overlays()
                                .colorpicker()
                                .set_stroke_color(gdk::RGBA::from_compose_color(stroke_color));
                            self.overlays()
                                .colorpicker()
                                .set_fill_color(gdk::RGBA::from_compose_color(fill_color));
                        }
                    }
                }
                PenStyle::Typewriter => {
                    self.overlays()
                        .penpicker()
                        .typewriter_toggle()
                        .set_active(true);
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("typewriter_page");

                    let text_color = self
                        .engine_config()
                        .read()
                        .pens_config
                        .typewriter_config
                        .text_style
                        .color;
                    self.overlays()
                        .colorpicker()
                        .set_stroke_color(gdk::RGBA::from_compose_color(text_color));
                }
                PenStyle::Eraser => {
                    self.overlays().penpicker().eraser_toggle().set_active(true);
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("eraser_page");
                }
                PenStyle::Selector => {
                    self.overlays()
                        .penpicker()
                        .selector_toggle()
                        .set_active(true);
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("selector_page");
                }
                PenStyle::Tools => {
                    self.overlays().penpicker().tools_toggle().set_active(true);
                    self.overlays()
                        .penssidebar()
                        .sidebar_stack()
                        .set_visible_child_name("tools_page");
                }
            }
        }

        self.refresh_toolbar();
    }

    pub(crate) fn refresh_toolbar(&self) {
        let advanced = self.advanced_toolbar();
        let focus_mode = self.focus_mode();
        let pen_style = self.pen_style();
        let overlays = self.overlays();
        let picker = overlays.penpicker();
        let sidebar = overlays.penssidebar();

        self.main_header().set_advanced_toolbar_label(advanced);
        picker.set_advanced_tools_visible(advanced);
        let size_rail = overlays.sidebar_scroller();
        size_rail.set_min_content_height(if advanced { 120 } else { -1 });
        size_rail.set_vexpand(advanced);
        if advanced {
            self.remove_css_class("compact-writing-tools");
        } else {
            self.add_css_class("compact-writing-tools");
        }
        picker.set_visible(!focus_mode && self.imp().pen_palette_visible.get());
        overlays.colorpicker().set_visible(advanced && picker.is_visible());
        overlays.sidebar_box().set_visible(
            picker.is_visible() && picker.size_controls_open()
                && (advanced || matches!(pen_style, PenStyle::Brush | PenStyle::Eraser)),
        );
        sidebar.brush_page().set_advanced_controls_visible(advanced);
        sidebar.eraser_page().set_advanced_controls_visible(advanced);

        if pen_style == PenStyle::Brush {
            let brush_style = self.engine_config().read().pens_config.brush_config.style;
            if !advanced && brush_style == BrushStyle::Marker {
                picker.highlighter_toggle().set_active(true);
            } else {
                picker.brush_toggle().set_active(true);
            }
        }
    }

    pub(crate) fn load_global_config_from_settings(
        &self,
        settings: &gio::Settings,
    ) -> anyhow::Result<()> {
        {
            // load engine config
            let engine_config_str = settings.string("engine-config");

            if engine_config_str.is_empty() {
                // On first app startup the engine config is empty, so we don't log an error
                debug!("Did not load `engine-config` from settings, was empty");
            } else {
                let engine_config = serde_json::from_str::<EngineConfig>(&engine_config_str)?;
                self.engine_config().load_values(engine_config);
            }
        }

        {
            // load document config preset
            let document_config_preset_str = settings.string("document-config-preset");

            if document_config_preset_str.is_empty() {
                // On first app startup the document config preset is empty, so we don't log an error
                debug!("Did not load `document-config-preset` from settings, was empty");
            } else {
                let document_config_preset =
                    serde_json::from_str::<DocumentConfig>(&document_config_preset_str)?;
                self.imp()
                    .document_config_preset
                    .replace(document_config_preset);
            }
        }

        if let Some(canvas) = self.active_tab_canvas() {
            let widget_flags = canvas
                .engine_mut()
                .install_config(self.engine_config(), env::pkg_data_dir().ok());
            self.handle_widget_flags(widget_flags, &canvas);
        }
        Ok(())
    }

    pub(crate) fn save_global_config_to_settings(
        &self,
        settings: &gio::Settings,
    ) -> anyhow::Result<()> {
        let engine_config_str = serde_json::to_string(self.engine_config())?;
        settings.set_string("engine-config", engine_config_str.as_str())?;
        let document_config_preset_str =
            serde_json::to_string(&*self.document_config_preset_ref())?;
        settings.set_string(
            "document-config-preset",
            document_config_preset_str.as_str(),
        )?;
        Ok(())
    }

    /// exports and writes the engine config as json into the file.
    /// Only for debugging!
    pub(crate) async fn export_engine_config(&self, file: &gio::File) -> anyhow::Result<()> {
        let config_serialized = serde_json::to_string_pretty(self.engine_config())?;

        crate::utils::create_replace_file_future(config_serialized.into_bytes(), file).await?;

        if let Some(canvas) = self.active_tab_canvas() {
            canvas.set_last_export_dir(file.parent());
        }

        Ok(())
    }
}


fn recent_note_order<'a>(opened: &'a str, previous: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    std::iter::once(opened).chain(previous.filter(|uri| *uri != opened)).take(12).collect()
}

#[test]
fn recent_note_order_moves_reopened_notes_to_the_top_and_caps_history() {
    assert_eq!(recent_note_order("b", ["a", "b", "c"].into_iter()), ["b", "a", "c"]);
    assert_eq!(recent_note_order("opened", std::iter::repeat("older")).len(), 12);
}

#[test]
#[ignore = "requires an isolated GTK display, session bus and memory settings backend"]
fn temporary_navigation_updates_header_and_keeps_write_preference() {
    use gdk::EventType::{TouchBegin, TouchCancel, TouchEnd};
    assert_eq!(std::env::var("GSETTINGS_BACKEND").as_deref(), Ok("memory"));
    crate::setup_gresources().unwrap();
    let app = RnApp::new();
    app.register(None::<&gio::Cancellable>).unwrap();
    let window = RnAppWindow::new(app.upcast_ref::<Application>());
    window.init();
    window.present();
    let toggle = window.main_header().imp().writing_mode_toggle.get();
    let canvas = window.active_tab_canvas().unwrap();
    let settings = app.app_settings().unwrap();
    let wait = |ms| {
        let context = glib::MainContext::default();
        context.block_on(glib::timeout_future(std::time::Duration::from_millis(ms)));
    };
    window.set_touch_drawing(true);
    wait(100);
    assert_eq!(toggle.label().as_deref(), Some("Write"));
    window.begin_touch_navigation(1, 2);
    assert_eq!(toggle.label().as_deref(), Some("Navigate"));
    assert!(!canvas.touch_drawing());
    assert!(settings.boolean("touch-drawing"));
    window.track_touch_navigation(1, TouchEnd);
    window.track_touch_navigation(2, TouchEnd);
    wait(650);
    window.track_touch_navigation(3, TouchBegin);
    wait(700);
    assert!(!canvas.touch_drawing());
    window.track_touch_navigation(3, TouchCancel);
    wait(1000);
    assert_eq!(toggle.label().as_deref(), Some("Navigate"));
    wait(300);
    assert_eq!(toggle.label().as_deref(), Some("Write"));
    assert!(canvas.touch_drawing());
    window.begin_touch_navigation(4, 5);
    window.track_touch_navigation(4, TouchEnd);
    window.track_touch_navigation(5, TouchEnd);
    toggle.emit_clicked();
    assert!(canvas.touch_drawing());
    toggle.emit_clicked();
    wait(1300);
    assert!(!canvas.touch_drawing());
    assert!(!settings.boolean("touch-drawing"));
    window.destroy();
}
