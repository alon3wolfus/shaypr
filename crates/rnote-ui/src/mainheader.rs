// Imports
use crate::{appmenu::RnAppMenu, appwindow::RnAppWindow, canvasmenu::RnCanvasMenu};
use gettextrs::gettext;
use gtk4::{
    CompositeTemplate, EventControllerLegacy, Label, ToggleButton, Widget, glib, prelude::*,
    subclass::prelude::*,
};

mod imp {
    use super::*;

    #[derive(Debug, Default, CompositeTemplate)]
    #[template(resource = "/com/github/flxzt/rnote/ui/mainheader.ui")]
    pub(crate) struct RnMainHeader {
        #[template_child]
        pub(crate) headerbar: TemplateChild<adw::HeaderBar>,
        #[template_child]
        pub(crate) main_title: TemplateChild<adw::WindowTitle>,
        #[template_child]
        pub(crate) settings_button: TemplateChild<gtk4::Button>,
        #[template_child]
        pub(crate) main_title_unsaved_indicator: TemplateChild<Label>,
        #[template_child]
        pub(crate) left_sidebar_reveal_toggle: TemplateChild<ToggleButton>,
        #[template_child]
        pub(crate) right_sidebar_reveal_toggle: TemplateChild<ToggleButton>,
        #[template_child]
        pub(crate) writing_mode_toggle: TemplateChild<ToggleButton>,
        #[template_child]
        pub(crate) advanced_toolbar_toggle: TemplateChild<ToggleButton>,
        #[template_child]
        pub(crate) canvasmenu: TemplateChild<RnCanvasMenu>,
        #[template_child]
        pub(crate) appmenu: TemplateChild<RnAppMenu>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RnMainHeader {
        const NAME: &'static str = "RnMainHeader";
        type Type = super::RnMainHeader;
        type ParentType = Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for RnMainHeader {
        fn constructed(&self) {
            self.parent_constructed();
        }

        fn dispose(&self) {
            self.dispose_template();
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }
    impl WidgetImpl for RnMainHeader {}
}

glib::wrapper! {
    pub(crate) struct RnMainHeader(ObjectSubclass<imp::RnMainHeader>)
        @extends Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl Default for RnMainHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl RnMainHeader {
    pub(crate) fn new() -> Self {
        glib::Object::new()
    }

    pub(crate) fn headerbar(&self) -> adw::HeaderBar {
        self.imp().headerbar.get()
    }

    pub(crate) fn main_title(&self) -> adw::WindowTitle {
        self.imp().main_title.get()
    }

    pub(crate) fn main_title_unsaved_indicator(&self) -> Label {
        self.imp().main_title_unsaved_indicator.get()
    }

    pub(crate) fn left_sidebar_reveal_toggle(&self) -> ToggleButton {
        self.imp().left_sidebar_reveal_toggle.get()
    }

    pub(crate) fn right_sidebar_reveal_toggle(&self) -> ToggleButton {
        self.imp().right_sidebar_reveal_toggle.get()
    }

    pub(crate) fn set_advanced_toolbar_label(&self, advanced: bool) {
        let label = if advanced {
            gettext("Advanced")
        } else {
            gettext("Simple")
        };
        self.imp().advanced_toolbar_toggle.set_label(&label);
    }

    pub(crate) fn canvasmenu(&self) -> RnCanvasMenu {
        self.imp().canvasmenu.get()
    }

    pub(crate) fn appmenu(&self) -> RnAppMenu {
        self.imp().appmenu.get()
    }

    pub(crate) fn init(&self, appwindow: &RnAppWindow) {
        let imp = self.imp();

        self.setup_narrow_header(appwindow);
        imp.canvasmenu.get().init(appwindow);
        imp.appmenu.get().init(appwindow);
        imp.writing_mode_toggle
            .bind_property("active", &imp.writing_mode_toggle.get(), "label")
            .transform_to(|_, active: bool| Some(if active {
                gettext("Write")
            } else {
                gettext("Navigate")
            }))
            .sync_create()
            .build();

        let boundary = EventControllerLegacy::builder()
            .name("writing_desk_event_boundary")
            .propagation_phase(gtk4::PropagationPhase::Bubble)
            .build();
        boundary.connect_event(|_, _| glib::Propagation::Stop);
        self.add_controller(boundary);
    }

    // Keep the same toggles and action state when the title bar cannot fit
    // them alongside the notebook title and window controls.
    fn setup_narrow_header(&self, window: &RnAppWindow) {
        let header = self.headerbar();
        let Some(modes) = header.title_widget() else {
            return;
        };
        let settings = self.imp().settings_button.get();
        let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
        row.set_halign(gtk4::Align::Center);
        row.add_css_class("toolbar");
        row.set_visible(false);
        row.set_parent(self);
        header
            .bind_property("sensitive", &row, "sensitive")
            .sync_create()
            .build();
        let compact = &window.imp().compact_header;
        compact.add_setter(&row, "visible", Some(&true.to_value()));
        compact.connect_apply(glib::clone!(
            #[weak]
            header,
            #[weak]
            modes,
            #[weak]
            row,
            #[weak]
            settings,
            move |_| {
                header.set_title_widget(Some(&gtk4::Box::default()));
                header.remove(&settings);
                row.append(&modes);
                row.append(&settings);
            }
        ));
        compact.connect_unapply(glib::clone!(
            #[weak]
            header,
            #[weak]
            modes,
            #[weak]
            row,
            #[weak]
            settings,
            move |_| {
                row.remove(&modes);
                row.remove(&settings);
                header.set_title_widget(Some(&modes));
                header.pack_end(&settings);
            }
        ));
    }
}
