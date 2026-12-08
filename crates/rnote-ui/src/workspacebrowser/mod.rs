// Modules
mod filerow;
mod widgethelper;
mod workspaceactions;
pub(crate) mod workspacesbar;

// Re-exports
pub(crate) use filerow::RnFileRow;
pub(crate) use gtk4::{EveryFilter, FlattenListModel, ListHeader};
pub(crate) use workspacesbar::RnWorkspacesBar;

// Imports
use crate::appwindow::RnAppWindow;
use gtk4::{
    Button, CompositeTemplate, ConstantExpression, CustomFilter, CustomSorter, DirectoryList,
    FileFilter, FilterChange, FilterListModel, Grid, Label, ListItem, ListView, MultiSorter,
    PropertyExpression, ScrolledWindow, Separator, SignalListItemFactory, SingleSelection,
    SortListModel, SorterChange, Widget, gdk, gio, glib, glib::clone, glib::closure, prelude::*,
    subclass::prelude::*,
};
use std::path::PathBuf;
use tracing::warn;

mod imp {
    use super::*;

    #[derive(Debug, CompositeTemplate)]
    #[template(resource = "/com/github/flxzt/rnote/ui/workspacebrowser.ui")]
    pub(crate) struct RnWorkspaceBrowser {
        pub(crate) action_group: gio::SimpleActionGroup,
        pub(crate) dir_list: DirectoryList,
        pub(crate) list_selection_model: SingleSelection,

        #[template_child]
        pub(crate) grid: TemplateChild<Grid>,
        #[template_child]
        pub(crate) dir_box: TemplateChild<gtk4::Box>,
        #[template_child]
        pub(crate) corner_filler: TemplateChild<Separator>,
        #[template_child]
        pub(crate) files_scroller: TemplateChild<ScrolledWindow>,
        #[template_child]
        pub(crate) recent_notes: TemplateChild<gtk4::MenuButton>,
        #[template_child]
        pub(crate) note_sort: TemplateChild<gtk4::DropDown>,
        #[template_child]
        pub(crate) files_search: TemplateChild<gtk4::SearchEntry>,
        #[template_child]
        pub(crate) pin_note: TemplateChild<Button>,
        #[template_child]
        pub(crate) files_listview: TemplateChild<ListView>,
        #[template_child]
        pub(crate) active_workspace_name_label: TemplateChild<Label>,
        #[template_child]
        pub(crate) active_workspace_dir_label: TemplateChild<Label>,
        #[template_child]
        pub(crate) dir_controls_dir_up_button: TemplateChild<Button>,
        #[template_child]
        pub(crate) dir_controls_actions_box: TemplateChild<gtk4::Box>,
        #[template_child]
        pub(crate) workspacesbar: TemplateChild<RnWorkspacesBar>,
    }

    impl Default for RnWorkspaceBrowser {
        fn default() -> Self {
            let dir_list = DirectoryList::new(Some("standard::*,time::modified,time::modified-usec,time::created,time::created-usec"), None as Option<&gio::File>);
            dir_list.set_monitored(true);

            Self {
                action_group: gio::SimpleActionGroup::new(),
                dir_list,
                list_selection_model: SingleSelection::default(),

                grid: TemplateChild::<Grid>::default(),
                dir_box: TemplateChild::<gtk4::Box>::default(),
                corner_filler: TemplateChild::<Separator>::default(),
                files_scroller: TemplateChild::<ScrolledWindow>::default(),
                recent_notes: TemplateChild::default(),
                note_sort: TemplateChild::default(),
                files_search: TemplateChild::default(),
                pin_note: TemplateChild::default(),
                files_listview: TemplateChild::<ListView>::default(),
                active_workspace_name_label: TemplateChild::<Label>::default(),
                active_workspace_dir_label: TemplateChild::<Label>::default(),
                dir_controls_dir_up_button: TemplateChild::<Button>::default(),
                dir_controls_actions_box: TemplateChild::<gtk4::Box>::default(),
                workspacesbar: TemplateChild::<RnWorkspacesBar>::default(),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RnWorkspaceBrowser {
        const NAME: &'static str = "RnWorkspaceBrowser";
        type Type = super::RnWorkspaceBrowser;
        type ParentType = Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for RnWorkspaceBrowser {
        fn constructed(&self) {
            self.parent_constructed();

            self.obj()
                .insert_action_group("workspacebrowser", Some(&self.action_group));
        }

        fn dispose(&self) {
            self.dispose_template();
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for RnWorkspaceBrowser {}
}

glib::wrapper! {
    pub(crate) struct RnWorkspaceBrowser(ObjectSubclass<imp::RnWorkspaceBrowser>)
        @extends Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

impl Default for RnWorkspaceBrowser {
    fn default() -> Self {
        Self::new()
    }
}

impl RnWorkspaceBrowser {
    pub(crate) fn new() -> Self {
        glib::Object::new()
    }

    pub(crate) fn grid(&self) -> Grid {
        self.imp().grid.clone()
    }

    pub(crate) fn dir_box(&self) -> gtk4::Box {
        self.imp().dir_box.clone()
    }

    pub(crate) fn corner_filler(&self) -> Separator {
        self.imp().corner_filler.clone()
    }

    pub(crate) fn files_scroller(&self) -> ScrolledWindow {
        self.imp().files_scroller.clone()
    }

    pub(crate) fn workspacesbar(&self) -> RnWorkspacesBar {
        self.imp().workspacesbar.clone()
    }

    pub(crate) fn active_workspace_name_label(&self) -> Label {
        self.imp().active_workspace_name_label.clone()
    }

    pub(crate) fn active_workspace_dir_label(&self) -> Label {
        self.imp().active_workspace_dir_label.clone()
    }

    pub(crate) fn dir_controls_actions_box(&self) -> gtk4::Box {
        self.imp().dir_controls_actions_box.clone()
    }

    pub(crate) fn init(&self, appwindow: &RnAppWindow) {
        self.imp().workspacesbar.get().init(appwindow);

        self.setup_dir_controls(appwindow);
        self.setup_files_list(appwindow);
        self.setup_actions(appwindow);
    }

    pub(crate) fn dir_list_file(&self) -> Option<gio::File> {
        self.imp().dir_list.file()
    }

    pub(crate) fn set_dir_list_file(&self, file: Option<&gio::File>) {
        self.imp().dir_list.set_file(file);
    }

    pub(crate) fn dir_list_dir(&self) -> Option<PathBuf> {
        self.imp().dir_list.file().and_then(|f| f.path())
    }

    pub(crate) fn refresh_dir_list_selected_workspace(&self) {
        if let Some(current_workspace_dir) = self
            .workspacesbar()
            .selected_workspacelistentry()
            .map(|e| PathBuf::from(e.dir()))
        {
            self.imp()
                .dir_list
                .set_file(Some(&gio::File::for_path(current_workspace_dir)));
        }
    }

    fn setup_actions(&self, appwindow: &RnAppWindow) {
        self.imp()
            .action_group
            .add_action(&workspaceactions::create_folder(self, appwindow));
        self.imp()
            .action_group
            .add_action(&workspaceactions::open_folder(self, appwindow));
    }

    fn setup_dir_controls(&self, _appwindow: &RnAppWindow) {
        self.imp().dir_controls_dir_up_button.connect_clicked(clone!(#[weak(rename_to=workspacebrowser)] self , move |_| {
            if let Some(mut dir) = workspacebrowser.workspacesbar().selected_workspacelistentry().map(|e| PathBuf::from(e.dir())) {
                // don't canonicalize on windows, because that would convert the path to one with extended length syntax
                if !cfg!(target_os = "windows") {
                    dir = match dir.canonicalize() {
                        Ok(dir) => dir,
                        Err(e) => {
                            warn!("Could not canonicalize dir {dir:?} from workspacelistentry, Err: {e:?}");
                            return;
                        }
                    };
                }
                if let Some(parent) = dir.parent().map(|p| p.to_path_buf()) {
                    workspacebrowser.workspacesbar().set_selected_workspace_dir(parent);
                } else {
                    warn!("Can't move directory up from dir {dir:?} from workspacelistentry, has no parent.");
                }
            }
        }));
    }

    fn setup_recent_notes(&self, appwindow: &RnAppWindow) {
        let button = self.imp().recent_notes.get();
        let Some(settings) = appwindow.app().app_settings() else {
            button.set_visible(false);
            return;
        };
        let action = gio::SimpleAction::new("open-recent-note", Some(glib::VariantTy::STRING));
        action.connect_activate(clone!(
            #[weak]
            appwindow,
            move |_, parameter| {
                let Some(uri) = parameter.and_then(|value| value.str()) else { return; };
                let file = gio::File::for_uri(uri);
                if file.path().is_some() {
                    glib::spawn_future_local(async move {
                        appwindow.open_file_w_dialogs(file, None, true).await;
                    });
                }
            }
        ));
        self.imp().action_group.add_action(&action);

        let refresh = {
            let button = button.downgrade();
            move |settings: &gio::Settings| {
                let Some(button) = button.upgrade() else { return; };
                let menu = gio::Menu::new();
                for uri in settings.strv("recent-notes").iter() {
                    let file = gio::File::for_uri(uri.as_str());
                    let Some(name) = file.basename() else { continue; };
                    let item = gio::MenuItem::new(Some(&name.to_string_lossy()), None);
                    item.set_action_and_target_value(Some("workspacebrowser.open-recent-note"), Some(&uri.as_str().to_variant()));
                    menu.append_item(&item);
                }
                button.set_sensitive(menu.n_items() != 0);
                button.set_menu_model(Some(&menu));
            }
        };
        refresh(&settings);
        settings.connect_changed(Some("recent-notes"), move |settings, _| refresh(settings));
    }

    fn setup_notebook_search(&self) -> (FilterListModel, std::rc::Rc<std::cell::RefCell<NotebookSearch>>) {
        use std::{cell::RefCell, rc::Rc};

        let state = Rc::new(RefCell::new(NotebookSearch::default()));
        let filter = CustomFilter::new({
            let state = state.clone();
            move |item| {
                let Some(info) = item.downcast_ref::<gio::FileInfo>() else { return false; };
                let state = state.borrow();
                state.matches(&info.display_name(), searchable_file(item).map(|(uri, _)| uri).as_deref())
            }
        });
        let dir = self.imp().dir_list.clone();
        let rebuild = {
            let dir = dir.downgrade();
            let filter = filter.downgrade();
            let state = state.clone();
            move || {
                let (Some(dir), Some(filter)) = (dir.upgrade(), filter.upgrade()) else { return; };
                let generation = {
                    let mut search = state.borrow_mut();
                    if search.query.is_empty() || search.index_started {
                        return;
                    }
                    search.index_started = true;
                    search.generation
                };
                let files: Vec<_> = (0..dir.n_items()).filter_map(|index| dir.item(index))
                    .filter_map(|item| searchable_file(&item)).collect();
                let filter = filter.downgrade();
                let state = Rc::downgrade(&state);
                glib::spawn_future_local(async move {
                    for (uri, pdf) in files {
                        let Some(state) = state.upgrade() else { return; };
                        if state.borrow().generation != generation {
                            return;
                        }
                        let file = gio::File::for_uri(uri.as_str());
                        let text = if pdf {
                            read_pdf_search_text(&file).await.map(SearchText::Pdf)
                        } else if let Ok((bytes, _)) = file.load_bytes_future().await {
                            rnote_engine::engine::EngineSnapshot::load_from_rnote_bytes(bytes.to_vec()).await
                                .ok().map(|note| SearchText::Note(note.searchable_typed_text()))
                        } else {
                            None
                        };
                        let mut search = state.borrow_mut();
                        if search.generation != generation {
                            return;
                        }
                        if let Some(text) = text {
                            search.text.insert(uri.to_string(), text);
                        }
                    }
                    if let Some(filter) = filter.upgrade() {
                        filter.changed(FilterChange::Different);
                    }
                });
            }
        };
        let on_query = rebuild.clone();
        self.imp().files_search.connect_search_changed(clone!(
            #[weak]
            filter,
            #[strong]
            state,
            move |entry| {
                let query = entry.text().trim().to_lowercase();
                let empty = query.is_empty();
                {
                    let mut search = state.borrow_mut();
                    search.query = query;
                    if empty && search.index_started {
                        search.invalidate();
                    }
                }
                filter.changed(FilterChange::Different);
                on_query();
            }
        ));
        let refresh_pending = std::rc::Rc::new(std::cell::Cell::new(false));
        dir.connect_items_changed(clone!(
            #[weak]
            filter,
            #[strong]
            state,
            move |_, _, _, _| {
                state.borrow_mut().invalidate();
                if refresh_pending.replace(true) {
                    return;
                }
                let refresh_pending = refresh_pending.clone();
                let rebuild = rebuild.clone();
                glib::idle_add_local_once(clone!(
                    #[weak]
                    filter,
                    move || {
                        refresh_pending.set(false);
                        filter.changed(FilterChange::Different);
                        rebuild();
                    }
                ));
            }
        ));
        (FilterListModel::new(Some(dir), Some(filter)), state)
    }

    fn setup_files_list(&self, appwindow: &RnAppWindow) {
        let imp = self.imp();
        self.setup_recent_notes(appwindow);

        let folders_filter = create_folders_filter();
        let notes_filter = create_notes_filter();
        let files_filter = create_files_filter();
        let folders_sorter = create_folders_sorter();
        let note_pins = std::rc::Rc::new(std::cell::RefCell::new(
            appwindow.app().app_settings().map(|settings| {
                settings.strv("pinned-notes").iter().map(ToString::to_string).collect::<Vec<_>>()
            }).unwrap_or_default(),
        ));
        let pin_sorter = CustomSorter::new({
            let note_pins = note_pins.clone();
            move |a, b| {
                let pins = note_pins.borrow();
                let pinned = |item: &glib::Object| note_uri(item)
                    .is_some_and(|uri| pins.iter().any(|saved| saved == uri.as_str()));
                pinned(b).cmp(&pinned(a)).into()
            }
        });
        let notes_sorter = MultiSorter::new();
        notes_sorter.append(pin_sorter.clone());
        let picker = imp.note_sort.get();
        if let Some(settings) = appwindow.app().app_settings() {
            settings.bind("notebook-sort", &picker, "selected").build();
        }
        let date_sorter = CustomSorter::new(clone!(
            #[weak]
            picker,
            #[upgrade_or]
            gtk4::Ordering::Equal,
            move |a, b| {
                let Some(a) = a.downcast_ref::<gio::FileInfo>() else { return gtk4::Ordering::Equal; };
                let Some(b) = b.downcast_ref::<gio::FileInfo>() else { return gtk4::Ordering::Equal; };
                order_note_dates(a, b, picker.selected()).into()
            }
        ));
        picker.connect_selected_notify(clone!(
            #[weak]
            date_sorter,
            move |_| date_sorter.changed(SorterChange::Different)
        ));
        notes_sorter.append(date_sorter);
        notes_sorter.append(create_human_numeric_sorter());
        let files_sorter = create_files_sorter();

        let (searched_files, search) = self.setup_notebook_search();

        let folders_list_model = SortListModel::new(
            Some(FilterListModel::new(
                Some(searched_files.clone()),
                Some(folders_filter.clone()),
            )),
            Some(folders_sorter.clone()),
        );
        let notes_list_model = SortListModel::new(
            Some(FilterListModel::new(
                Some(searched_files.clone()),
                Some(notes_filter.clone()),
            )),
            Some(notes_sorter.clone()),
        );
        let files_list_model = SortListModel::new(
            Some(FilterListModel::new(
                Some(searched_files.clone()),
                Some(files_filter.clone()),
            )),
            Some(files_sorter.clone()),
        );
        let combined_list = gio::ListStore::new::<SortListModel>();
        combined_list.append(&folders_list_model);
        combined_list.append(&notes_list_model);
        combined_list.append(&files_list_model);

        imp.list_selection_model
            .set_model(Some(&SingleSelection::new(Some(FlattenListModel::new(
                Some(combined_list),
            )))));

        let update_pin_button = {
            let button = imp.pin_note.get().downgrade();
            let note_pins = note_pins.clone();
            move |selection: &SingleSelection| {
                let Some(button) = button.upgrade() else { return; };
                let uri = selection.selected_item().as_ref().and_then(note_uri);
                button.set_sensitive(uri.is_some());
                let pinned = uri.is_some_and(|uri| note_pins.borrow().iter().any(|saved| saved == uri.as_str()));
                button.set_icon_name(if pinned { "starred-symbolic" } else { "non-starred-symbolic" });
            }
        };
        imp.list_selection_model.connect_selected_item_notify(update_pin_button.clone());
        update_pin_button(&imp.list_selection_model);
        imp.pin_note.connect_clicked(clone!(
            #[weak(rename_to = selection)] imp.list_selection_model,
            #[weak] appwindow,
            move |_| {
                let Some(uri) = selection.selected_item().as_ref().and_then(note_uri) else { return; };
                {
                    let mut pins = note_pins.borrow_mut();
                    if let Some(index) = pins.iter().position(|saved| saved == uri.as_str()) {
                        pins.remove(index);
                    } else {
                        pins.push(uri.to_string());
                    }
                    if let Some(settings) = appwindow.app().app_settings() {
                        let values: Vec<_> = pins.iter().map(String::as_str).collect();
                        if let Err(error) = settings.set_strv("pinned-notes", values) {
                            warn!(?error, "Failed to save pinned notes");
                        }
                    }
                }
                pin_sorter.changed(SorterChange::Different);
                update_pin_button(&selection);
            }
        ));

        imp.files_listview
            .get()
            .set_model(Some(&imp.list_selection_model));
        imp.files_listview
            .get()
            .set_factory(Some(&create_files_list_row_factory(appwindow)));
        imp.files_listview
            .get()
            .set_header_factory(Some(&create_files_list_header_factory(appwindow)));

        self.imp().dir_list.connect_items_changed(clone!(
            #[weak]
            folders_filter,
            #[weak]
            folders_sorter,
            #[weak]
            notes_filter,
            #[weak]
            notes_sorter,
            #[weak]
            files_filter,
            #[weak]
            files_sorter,
            move |_, _, _, _| {
                folders_filter.changed(FilterChange::Different);
                folders_sorter.changed(SorterChange::Different);
                notes_filter.changed(FilterChange::Different);
                notes_sorter.changed(SorterChange::Different);
                files_filter.changed(FilterChange::Different);
                files_sorter.changed(SorterChange::Different);
            }
        ));

        imp.files_listview.get().connect_activate(clone!(
            #[weak]
            appwindow,
            #[weak]
            folders_filter,
            #[weak]
            folders_sorter,
            #[weak]
            notes_filter,
            #[weak]
            notes_sorter,
            #[weak]
            files_filter,
            #[weak]
            files_sorter,
            move |listview, position| {
                let file_info = listview
                    .model()
                    .unwrap()
                    .item(position)
                    .unwrap()
                    .downcast::<gio::FileInfo>()
                    .unwrap();
                if let Some(input_file) = file_info.attribute_object("standard::file")
                    .and_then(|object| object.downcast::<gio::File>().ok())
                {
                    let page = search.borrow().first_pdf_match(&input_file.uri());
                    glib::spawn_future_local(clone!(
                        #[weak]
                        appwindow,
                        async move {
                            if let Some(page) = page {
                                appwindow.open_matching_pdf_page(&input_file, page).await;
                            } else {
                                appwindow.open_file_w_dialogs(input_file, None, true).await;
                            }
                        }
                    ));
                }
                folders_filter.changed(FilterChange::Different);
                folders_sorter.changed(SorterChange::Different);
                notes_filter.changed(FilterChange::Different);
                notes_sorter.changed(SorterChange::Different);
                files_filter.changed(FilterChange::Different);
                files_sorter.changed(SorterChange::Different);
            }
        ));

        self.imp().dir_list.connect_file_notify(clone!(
            #[weak(rename_to=workspacebrowser)]
            self,
            move |dir_list| {
                // Disable the dir up row when no file is set or has no parent.
                workspacebrowser
                    .imp()
                    .dir_controls_dir_up_button
                    .set_sensitive(dir_list.file().and_then(|f| f.parent()).is_some());
            }
        ));
    }

    /// Set the selected file in the files list with its position.
    pub(crate) fn files_list_set_selected(&self, position: Option<u32>) {
        self.imp()
            .list_selection_model
            .set_selected(position.unwrap_or(gtk4::INVALID_LIST_POSITION));
    }
}

fn create_files_list_row_factory(appwindow: &RnAppWindow) -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    factory.connect_setup(clone!(
        #[weak]
        appwindow,
        move |_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();

            let filerow = RnFileRow::new();
            filerow.init(&appwindow);
            list_item.set_child(Some(&filerow));

            let list_item_expr = ConstantExpression::new(list_item);
            let fileinfo_expr =
                PropertyExpression::new(ListItem::static_type(), Some(&list_item_expr), "item");
            let position_expr =
                PropertyExpression::new(ListItem::static_type(), Some(&list_item_expr), "position");

            let file_expr = fileinfo_expr.chain_closure::<Option<gio::File>>(closure!(
                |_: Option<glib::Object>, fileinfo_obj: Option<glib::Object>| {
                    fileinfo_obj
                        .map(|fileinfo_obj| {
                            fileinfo_obj
                                .downcast::<gio::FileInfo>()
                                .unwrap()
                                .attribute_object("standard::file")
                                .unwrap()
                                .downcast::<gio::File>()
                                .unwrap()
                        })
                        .to_value()
                }
            ));

            let content_provider_expr =
                fileinfo_expr.chain_closure::<gdk::ContentProvider>(closure!(
                    |_: Option<glib::Object>, fileinfo_obj: Option<glib::Object>| {
                        if let Some(fileinfo_obj) = fileinfo_obj
                            && let Some(file) = fileinfo_obj
                                .downcast::<gio::FileInfo>()
                                .unwrap()
                                .attribute_object("standard::file")
                        {
                            let file = file.downcast::<gio::File>().unwrap();
                            return gdk::ContentProvider::for_value(&file.to_value());
                        }

                        gdk::ContentProvider::for_value(&None::<gio::File>.to_value())
                    }
                ));

            let icon_name_expr =
                fileinfo_expr.chain_closure::<gio::ThemedIcon>(closure!(|_: Option<
                    glib::Object,
                >,
                                                                         fileinfo_obj: Option<
                    glib::Object,
                >| {
                    if let Some(fileinfo_obj) = fileinfo_obj
                        && let Some(themed_icon) = fileinfo_obj
                            .downcast::<gio::FileInfo>()
                            .unwrap()
                            .attribute_object("standard::icon")
                    {
                        return themed_icon.downcast::<gio::ThemedIcon>().unwrap();
                    }

                    gio::ThemedIcon::from_names(&[
                        "workspace-folder-symbolic",
                        "folder-documents-symbolic",
                    ])
                }));

            let basename_expr =
                fileinfo_expr.chain_closure::<String>(closure!(|_: Option<glib::Object>,
                                                                fileinfo_obj: Option<
                    glib::Object,
                >| {
                    if let Some(fileinfo_obj) = fileinfo_obj
                        && let Some(file) = fileinfo_obj
                            .downcast::<gio::FileInfo>()
                            .unwrap()
                            .attribute_object("standard::file")
                    {
                        let file = file.downcast::<gio::File>().unwrap();
                        return String::from(
                            file.basename()
                                .expect("failed to get file.basename()")
                                .to_string_lossy(),
                        );
                    }

                    String::from("")
                }));

            file_expr.bind(&filerow, "current-file", Widget::NONE);
            position_expr.bind(&filerow, "position", Widget::NONE);
            basename_expr.bind(&filerow.file_label(), "label", Widget::NONE);
            icon_name_expr.bind(&filerow.file_image(), "gicon", Widget::NONE);
            content_provider_expr.bind(&filerow.drag_source(), "content", Widget::NONE);
        }
    ));

    factory
}

fn create_files_list_header_factory(_appwindow: &RnAppWindow) -> SignalListItemFactory {
    let factory = SignalListItemFactory::new();

    factory.connect_setup(clone!(move |_, list_header| {
        let list_header = list_header.downcast_ref::<ListHeader>().unwrap();
        let separator = Separator::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .margin_start(12)
            .margin_end(12)
            .build();
        list_header.set_child(Some(&separator));
    }));
    factory
}

fn create_folders_filter() -> EveryFilter {
    let file_filter = FileFilter::new();
    file_filter.add_mime_type("inode/directory");
    let hidden_filter = create_hidden_filter();

    let every_filter = EveryFilter::new();
    every_filter.append(file_filter);
    every_filter.append(hidden_filter);
    every_filter
}

fn create_folders_sorter() -> MultiSorter {
    let sorter = MultiSorter::default();
    sorter.append(create_human_numeric_sorter());
    sorter
}

fn create_notes_filter() -> EveryFilter {
    let file_filter = FileFilter::new();
    file_filter.add_mime_type("application/rnote");
    file_filter.add_suffix("rnote");
    let hidden_filter = create_hidden_filter();

    let every_filter = EveryFilter::new();
    every_filter.append(file_filter);
    every_filter.append(hidden_filter);
    every_filter
}

enum SearchText {
    Note(String),
    Pdf(Vec<String>),
}

fn searchable_file(item: &glib::Object) -> Option<(glib::GString, bool)> {
    if let Some(uri) = note_uri(item) {
        return Some((uri, false));
    }
    let info = item.downcast_ref::<gio::FileInfo>()?;
    let file = info.attribute_object("standard::file")?.downcast::<gio::File>().ok()?;
    let path = file.path()?;
    (info.file_type() == gio::FileType::Regular
        && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("pdf")))
        .then(|| (file.uri(), true))
}

async fn read_pdf_search_text(file: &gio::File) -> Option<Vec<String>> {
    use std::ffi::OsStr;

    let program = glib::find_program_in_path("pdftotext")?;
    let path = file.path()?;
    let process = gio::Subprocess::newv(
        &[program.as_os_str(), OsStr::new("-q"), path.as_os_str(), OsStr::new("-")],
        gio::SubprocessFlags::STDOUT_PIPE | gio::SubprocessFlags::STDERR_SILENCE,
    ).ok()?;
    let (out, _) = process.communicate_utf8_future(None).await.ok()?;
    process.is_successful().then_some(())?;
    let out = out?;
    Some(split_pdf_text(&out))
}

fn split_pdf_text(text: &str) -> Vec<String> {
    text.split_terminator('\u{000c}').map(str::to_lowercase).collect()
}

#[derive(Default)]
struct NotebookSearch {
    query: String,
    text: std::collections::HashMap<String, SearchText>,
    generation: u64,
    index_started: bool,
}

impl NotebookSearch {
    fn matches(&self, title: &str, uri: Option<&str>) -> bool {
        self.query.is_empty() || title.to_lowercase().contains(&self.query)
            || uri.and_then(|uri| self.text.get(uri)).is_some_and(|text| match text {
                SearchText::Note(text) => text.contains(&self.query),
                SearchText::Pdf(pages) => pages.iter().any(|page| page.contains(&self.query)),
            })
    }

    fn first_pdf_match(&self, uri: &str) -> Option<usize> {
        let SearchText::Pdf(pages) = self.text.get(uri)? else { return None; };
        if self.query.is_empty() { return None; }
        pages.iter().position(|page| page.contains(&self.query))
    }

    fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.index_started = false;
        self.text.clear();
    }
}

fn order_note_dates(a: &gio::FileInfo, b: &gio::FileInfo, mode: u32) -> std::cmp::Ordering {
    let (seconds, micros) = match mode {
        1 => ("time::modified", "time::modified-usec"),
        2 => ("time::created", "time::created-usec"),
        _ => return std::cmp::Ordering::Equal,
    };
    let timestamp = |info: &gio::FileInfo| {
        info.has_attribute(seconds).then(|| (
            info.attribute_uint64(seconds),
            info.attribute_uint32(micros),
        ))
    };
    timestamp(b).cmp(&timestamp(a))
}

fn note_uri(item: &glib::Object) -> Option<glib::GString> {
    let info = item.downcast_ref::<gio::FileInfo>()?;
    let file = info.attribute_object("standard::file")?.downcast::<gio::File>().ok()?;
    let basename = file.basename()?;
    (info.file_type() != gio::FileType::Directory
        && basename.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("rnote")))
        .then(|| file.uri())
}

fn create_files_filter() -> EveryFilter {
    let file_filter = FileFilter::new();
    file_filter.add_mime_type("application/pdf");
    file_filter.add_mime_type("application/x-xopp");
    file_filter.add_mime_type("image/svg+xml");
    file_filter.add_mime_type("image/png");
    file_filter.add_mime_type("image/jpeg");
    file_filter.add_mime_type("text/plain");
    file_filter.add_suffix("pdf");
    file_filter.add_suffix("xopp");
    file_filter.add_suffix("svg");
    file_filter.add_suffix("png");
    file_filter.add_suffix("jpg");
    file_filter.add_suffix("jpeg");
    file_filter.add_suffix("txt");
    for suffix in crate::filetype::DOCUMENT_IMPORT_SUFFIXES {
        file_filter.add_suffix(suffix);
    }
    let hidden_filter = create_hidden_filter();

    let every_filter = EveryFilter::new();
    every_filter.append(file_filter);
    every_filter.append(hidden_filter);
    every_filter
}

fn create_files_sorter() -> MultiSorter {
    let sorter = MultiSorter::default();
    sorter.append(create_human_numeric_sorter());
    sorter
}

fn create_hidden_filter() -> CustomFilter {
    CustomFilter::new(|file| {
        let fileinfo = file.downcast_ref::<gio::FileInfo>().unwrap();
        let name = fileinfo.name();

        !name
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.starts_with('.'))
            .unwrap_or(false)
    })
}

/// Sorts by if file is a folder
#[allow(unused)]
fn create_sorter_order_folder() -> CustomSorter {
    CustomSorter::new(move |obj1, obj2| {
        let first_fileinfo = obj1.clone().downcast::<gio::FileInfo>().unwrap();
        let first_filetype = first_fileinfo.file_type();
        let second_fileinfo = obj2.clone().downcast::<gio::FileInfo>().unwrap();
        let second_filetype = second_fileinfo.file_type();

        if first_filetype == gio::FileType::Directory && second_filetype != gio::FileType::Directory
        {
            gtk4::Ordering::Smaller
        } else if first_filetype != gio::FileType::Directory
            && second_filetype == gio::FileType::Directory
        {
            gtk4::Ordering::Larger
        } else {
            gtk4::Ordering::Equal
        }
    })
}

fn create_human_numeric_sorter() -> CustomSorter {
    CustomSorter::new(move |obj1, obj2| {
        let first_fileinfo = obj1.clone().downcast::<gio::FileInfo>().unwrap();
        let first_file = first_fileinfo.attribute_object("standard::file").unwrap();
        let first_file = first_file.downcast::<gio::File>().unwrap();
        let first_display_name = first_file.basename().unwrap();
        let first_display_name = first_display_name.to_str().unwrap_or_default();

        let second_fileinfo = obj2.clone().downcast::<gio::FileInfo>().unwrap();
        let second_file = second_fileinfo.attribute_object("standard::file").unwrap();
        let second_file = second_file.downcast::<gio::File>().unwrap();
        let second_display_name = second_file.basename().unwrap();
        let second_display_name = second_display_name.to_str().unwrap_or_default();

        numeric_sort::cmp(first_display_name, second_display_name).into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_search_matches_indexed_text_and_filename_and_clears_stale_results() {
        let mut search = NotebookSearch { query: "gravity".into(), ..Default::default() };
        search.text.insert("file:///a".into(), SearchText::Note("effects of gravity".into()));
        assert!(search.matches("Physics", Some("file:///a")));
        assert!(search.matches("Gravity diagrams", None));
        assert!(!search.matches("Chemistry", Some("file:///b")));
        search.invalidate();
        assert!(!search.matches("Physics", Some("file:///a")));
    }

    #[test]
    fn pdf_search_keeps_blank_pages_and_locates_the_first_match() {
        let mut search = NotebookSearch { query: "gravity".into(), ..Default::default() };
        let pages = split_pdf_text("Intro\u{000c}\u{000c}Gravity and motion\u{000c}Gravity notes\u{000c}");
        assert_eq!(pages.len(), 4);
        search.text.insert("file:///physics.pdf".into(), SearchText::Pdf(pages));
        assert_eq!(search.first_pdf_match("file:///physics.pdf"), Some(2));
        assert!(search.matches("Physics", Some("file:///physics.pdf")));
    }

    #[test]
    fn date_sort_uses_the_requested_timestamp_and_places_missing_dates_last() {
        use std::cmp::Ordering::{Equal, Greater, Less};
        let first = gio::FileInfo::new();
        first.set_attribute_uint64("time::modified", 150);
        first.set_attribute_uint64("time::created", 70);
        let second = gio::FileInfo::new();
        second.set_attribute_uint64("time::modified", 100);
        assert_eq!(order_note_dates(&first, &second, 0), Equal);
        assert_eq!(order_note_dates(&first, &second, 1), Less);
        assert_eq!(order_note_dates(&second, &first, 2), Greater);
    }

    #[test]
    fn pinning_only_accepts_native_note_files() {
        let info = gio::FileInfo::new();
        info.set_file_type(gio::FileType::Regular);
        let note = gio::File::for_uri("file:///tmp/lecture.RNOTE");
        info.set_attribute_object("standard::file", &note);
        assert_eq!(note_uri(info.upcast_ref()), Some(note.uri()));

        info.set_file_type(gio::FileType::Directory);
        assert_eq!(note_uri(info.upcast_ref()), None);

        info.set_file_type(gio::FileType::Regular);
        info.set_attribute_object("standard::file", &gio::File::for_uri("file:///tmp/lecture.pdf"));
        assert_eq!(note_uri(info.upcast_ref()), None);
    }
}
