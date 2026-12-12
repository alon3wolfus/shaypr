use crate::RnAppWindow;
use adw::prelude::*;
use futures::StreamExt;
use gettextrs::gettext;
use gtk4::{gio, glib, glib::clone};
use std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet}, path::PathBuf, rc::Rc};

pub(super) fn install(window: &RnAppWindow, open_editor: bool) {
    let Some(editor) = AdwApplicationWindowExt::content(window) else {
        return;
    };
    let stack = gtk4::Stack::builder()
        .transition_type(gtk4::StackTransitionType::Crossfade)
        .hhomogeneous(false)
        .vhomogeneous(false)
        .build();
    AdwApplicationWindowExt::set_content(window, None::<&gtk4::Widget>);
    stack.add_named(&editor, Some("editor"));

    let home = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    home.add_css_class("shaypr-library");
    let header = adw::HeaderBar::new();
    header.add_css_class("shaypr-header");
    header.set_title_widget(Some(&adw::WindowTitle::new("Shaypr", &gettext("Notebook Library"))));
    let editor_button = gtk4::Button::with_label(&gettext("Return to Editor"));
    editor_button.set_action_name(Some("win.show-editor"));
    header.pack_start(&editor_button);
    home.append(&header);

    let body = gtk4::Box::new(gtk4::Orientation::Vertical, 18);
    body.add_css_class("shaypr-library-body");
    body.set_vexpand(true);
    let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    let heading = gtk4::Label::new(Some(&gettext("Notebooks")));
    heading.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    heading.add_css_class("shaypr-library-heading");
    heading.set_xalign(0.0);
    heading.set_hexpand(true);
    controls.append(&heading);
    let open = gtk4::Button::with_label(&gettext("Open File…"));
    controls.append(&open);
    let new = gtk4::Button::with_label(&gettext("New Notebook"));
    new.set_action_name(Some("win.new-tab"));
    new.add_css_class("suggested-action");
    controls.append(&new);
    body.append(&controls);
    let search = gtk4::SearchEntry::builder()
        .placeholder_text(gettext("Filter notebooks"))
        .build();
    search.set_hexpand(true);
    let search_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    search_bar.append(&search);
    let filters = gio::Menu::new();
    for (label, term) in [
        (gettext("Pinned Notes"), "is:pinned"),
        (gettext("Recent Notes"), "is:recent"),
        (gettext("Linked PDFs"), "has:pdf"),
        (gettext("Linked Audio"), "has:audio"),
        (gettext("Web Links"), "has:web"),
    ] {
        let item = gio::MenuItem::new(Some(&label), None);
        item.set_action_and_target_value(Some("win.library-quick-filter"), Some(&term.to_variant()));
        filters.append_item(&item);
    }
    let filter_menu = gtk4::MenuButton::builder()
        .label(gettext("Filters"))
        .menu_model(&filters)
        .build();
    search_bar.append(&filter_menu);
    body.append(&search_bar);
    let quick_filter = gio::SimpleAction::new("library-quick-filter", Some(glib::VariantTy::STRING));
    quick_filter.connect_activate(clone!(#[weak] search, move |_, parameter| {
        if let Some(term) = parameter.and_then(|value| value.str()) {
            let current = search.text();
            let mut terms = current.split_whitespace().collect::<Vec<_>>();
            if terms.contains(&term) {
                terms.retain(|word| *word != term);
            } else {
                terms.push(term);
            }
            search.set_text(&terms.join(" "));
            search.grab_focus();
        }
    }));
    window.add_action(&quick_filter);
    search.set_tooltip_text(Some(&gettext(
        "Use #tag, text:word, is:pinned, is:recent, on:YYYY-MM-DD, after:YYYY-MM-DD, before:YYYY-MM-DD, has:photo, has:vector, has:pdf, has:audio, or has:web",
    )));
    if let Some(settings) = window.app().app_settings() {
        install_saved_searches(&body, &search, &settings, &window.split_view());
    }
    let folder_bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let up = gtk4::Button::with_label(&gettext("Up One Folder"));
    folder_bar.append(&up);
    let folder_name = gtk4::Label::new(None);
    folder_name.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
    folder_name.set_hexpand(true);
    folder_name.set_xalign(0.0);
    folder_bar.append(&folder_name);
    let folder_actions = gio::Menu::new();
    for (label, action) in [
        (gettext("Refresh Folder"), "win.library-refresh"),
        (gettext("Go to Library Root"), "win.library-root"),
        (gettext("Copy Folder Path"), "win.library-copy-path"),
        (gettext("Choose Library Folder…"), "win.library-choose-root"),
    ] {
        folder_actions.append(Some(&label), Some(action));
    }
    let folder_menu = gtk4::MenuButton::builder()
        .icon_name("view-more-symbolic")
        .tooltip_text(gettext("Library folder actions"))
        .menu_model(&folder_actions)
        .build();
    folder_bar.append(&folder_menu);
    body.append(&folder_bar);
    let status = gtk4::Label::new(None);
    status.set_wrap(true);
    status.set_xalign(0.0);
    status.add_css_class("dim-label");
    body.append(&status);

    let grid = gtk4::FlowBox::builder()
        .selection_mode(gtk4::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(1)
        .max_children_per_line(5)
        .row_spacing(14)
        .column_spacing(14)
        .valign(gtk4::Align::Start)
        .build();
    let scroller = gtk4::ScrolledWindow::builder()
        .child(&grid)
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .build();
    body.append(&scroller);
    let library_split = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
    let navigation = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    navigation.add_css_class("library-navigation");
    navigation.set_width_request(136);
    for (label, query) in [
        (gettext("All Notebooks"), ""),
        (gettext("Pinned"), "is:pinned"),
        (gettext("Recent"), "is:recent"),
    ] {
        let button = gtk4::Button::with_label(&label);
        button.add_css_class("flat");
        button.connect_clicked(clone!(#[weak] search, move |_| search.set_text(query)));
        navigation.append(&button);
    }
    let navigation_spacer = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    window
        .split_view()
        .bind_property("collapsed", &navigation_spacer, "hexpand")
        .sync_create()
        .build();
    window
        .split_view()
        .bind_property("collapsed", &navigation_spacer, "vexpand")
        .invert_boolean()
        .sync_create()
        .build();
    navigation.append(&navigation_spacer);
    let settings_button = gtk4::Button::with_label(&gettext("Settings"));
    settings_button.set_action_name(Some("win.open-settings"));
    settings_button.add_css_class("flat");
    navigation.append(&settings_button);
    library_split.append(&navigation);
    body.set_hexpand(true);
    library_split.append(&body);
    // Share the editor's narrow breakpoint. Keep the library actions available
    // above the cards without reserving a column in a small window.
    let split = window.split_view();
    split
        .bind_property("collapsed", &body, "spacing")
        .transform_to(|_, compact: bool| Some(if compact { 8_i32 } else { 18 }))
        .sync_create()
        .build();
    for (widget, compact, wide) in [
        (
            &library_split,
            gtk4::Orientation::Vertical,
            gtk4::Orientation::Horizontal,
        ),
        (
            &navigation,
            gtk4::Orientation::Horizontal,
            gtk4::Orientation::Vertical,
        ),
    ] {
        split
            .bind_property("collapsed", widget, "orientation")
            .transform_to(move |_, collapsed: bool| Some(if collapsed { compact } else { wide }))
            .sync_create()
            .build();
    }
    home.append(&library_split);
    stack.add_named(&home, Some("library"));
    AdwApplicationWindowExt::set_content(window, Some(&stack));

    let show_editor = gio::SimpleAction::new("show-editor", None);
    show_editor.connect_activate(clone!(#[weak] stack, move |_, _| {
        stack.set_visible_child_name("editor");
    }));
    window.add_action(&show_editor);

    let show_library = gio::SimpleAction::new("notebook-home", None);
    show_library.connect_activate(clone!(#[weak] stack, move |_, _| {
        stack.set_visible_child_name("library");
    }));
    window.add_action(&show_library);
    window.app().set_accels_for_action("win.notebook-home", &["<Ctrl><Shift>l"]);
    let search_library = gio::SimpleAction::new("search-library", None);
    search_library.connect_activate(clone!(#[weak] stack, #[weak] search, move |_, _| {
        if stack.root().is_some() {
            stack.set_visible_child_name("library");
            search.grab_focus();
        }
    }));
    window.add_action(&search_library);
    window.app().set_accels_for_action("win.search-library", &["<Ctrl>f"]);
    let library_keys = gtk4::EventControllerKey::new();
    library_keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
    library_keys.connect_key_pressed(clone!(
        #[weak] search_library, #[weak] show_library,
        #[upgrade_or] glib::Propagation::Proceed,
        move |_, key, _, modifiers| {
            use gtk4::gdk::{Key, ModifierType};
            if !modifiers.contains(ModifierType::CONTROL_MASK)
                || modifiers.intersects(ModifierType::ALT_MASK | ModifierType::SUPER_MASK)
            {
                return glib::Propagation::Proceed;
            }
            match key.to_lower() {
                Key::f if !modifiers.contains(ModifierType::SHIFT_MASK) => search_library.activate(None),
                Key::l if modifiers.contains(ModifierType::SHIFT_MASK) => show_library.activate(None),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }
    ));
    stack.add_controller(library_keys);
    if let Some(settings) = window.app().app_settings() {
        let attachments = notebook_links_button(window, &stack, &settings, None);
        attachments.set_label("");
        attachments.set_icon_name("mail-attachment-symbolic");
        attachments.set_tooltip_text(Some(&gettext("Links & Files")));
        window.main_header().headerbar().pack_start(&attachments);
    }

    let quick_note = gio::SimpleAction::new("quick-note", None);
    quick_note.connect_activate(clone!(#[weak] window, move |_, _| {
        window.choose_notebook_layout();
    }));

    window.add_action(&quick_note);
    window.app().set_accels_for_action("win.quick-note", &["<Ctrl><Shift>n"]);

    open.connect_clicked(clone!(#[weak] window, #[weak] stack, move |_| {
        glib::spawn_future_local(async move {
            let picker = gtk4::FileDialog::builder().title(gettext("Open File")).modal(true).build();
            if let Some(folder) = library_folder(&window) {
                picker.set_initial_folder(Some(&gio::File::for_path(folder)));
            }
            if let Ok(file) = picker.open_future(Some(&window)).await {
                stack.set_visible_child_name("editor");
                window.open_file_w_dialogs(file, None, true).await;
            }
        });
    }));

    grid.set_filter_func(clone!(
        #[weak] search,
        #[upgrade_or] true,
        move |row| {
            let query = search.text().to_lowercase();
            row.child().is_some_and(|card| matches_search(&card.widget_name().to_lowercase(), &query))
        }
    ));
    search.connect_map(|search| {
        glib::idle_add_local_once(clone!(#[weak] search, move || {
            if search.is_mapped() {
                search.grab_focus();
            }
        }));
    });
    search.connect_search_changed(clone!(#[weak] grid, move |_| grid.invalidate_filter()));
    search.connect_stop_search(|search| search.set_text(""));
    search.connect_activate(clone!(#[weak] grid, move |search| {
        if search.text().trim().is_empty() {
            return;
        }
        // Ensure the result corresponds to the current entry even before GTK's search debounce.
        grid.invalidate_filter();
        let mut index = 0;
        while let Some(row) = grid.child_at_index(index) {
            if row.is_child_visible() && let Some(card) = row.child() {
                let button = card.clone().downcast::<gtk4::Button>().ok().or_else(|| {
                    card.first_child()?.downcast::<gtk4::Button>().ok()
                });
                if let Some(button) = button {
                    button.emit_clicked();
                    break;
                }
            }
            index += 1;
        }
    }));

    let revision = Rc::new(Cell::new(0_u64));
    let directory = Rc::new(RefCell::new(None::<PathBuf>));
    let navigate = Rc::new(clone!(
        #[weak] window, #[weak] stack, #[weak] grid, #[weak] status,
        #[weak] up, #[weak] folder_name,
        #[strong] directory,
        move |target: Option<PathBuf>| {
            let root = library_folder(&window);
            let target = target.filter(|path| root.as_ref().is_some_and(|root| path.starts_with(root)));
            up.set_sensitive(target.as_ref().is_some_and(|path| Some(path) != root.as_ref()));
            let folder = target.or(root);
            folder_name.set_text(&folder.as_ref().map(|path| path.to_string_lossy()).unwrap_or_default());
            directory.replace(folder.clone());
            refresh_library(&window, &stack, &grid, &status, revision.clone(), folder);
        }
    ));
    let home_navigation = navigate.clone();
    stack.connect_visible_child_name_notify(clone!(#[strong] directory, move |stack| {
        if stack.visible_child_name().as_deref() == Some("library") {
            let current = directory.borrow().clone();
            home_navigation(current);
        }
    }));
    for (name, keep_folder) in [("library-refresh", true), ("library-root", false)] {
        let action = gio::SimpleAction::new(name, None);
        action.connect_activate(clone!(#[strong] directory, #[strong] navigate, move |_, _| {
            let target = if keep_folder { directory.borrow().clone() } else { None };
            navigate(target);
        }));
        window.add_action(&action);
    }
    let copy_path = gio::SimpleAction::new("library-copy-path", None);
    copy_path.connect_activate(clone!(#[weak] window, #[strong] directory, move |_, _| {
        if let Some(path) = directory.borrow().as_ref() {
            window.clipboard().set_text(&path.to_string_lossy());
        }
    }));
    window.add_action(&copy_path);
    let choose_root = gio::SimpleAction::new("library-choose-root", None);
    choose_root.connect_activate(clone!(#[weak] window, #[strong] directory, #[strong] navigate, move |_, _| {
        let Some(settings) = window.app().app_settings() else { return; };
        let current = directory.borrow().as_ref().map(gio::File::for_path);
        let navigate = navigate.clone();
        glib::spawn_future_local(async move {
            let chooser = gtk4::FileDialog::builder().title(gettext("Choose Library Folder")).modal(true).build();
            chooser.set_initial_folder(current.as_ref());
            if let Ok(file) = chooser.select_folder_future(Some(&window)).await
                && let Some(path) = file.path()
                && let Some(path) = path.to_str()
                && settings.set_string("library-root-folder", path).is_ok()
            {
                navigate(None);
            }
        });
    }));
    window.add_action(&choose_root);
    up.connect_clicked({
        let navigate = navigate.clone();
        move |_| {
            let parent = directory.borrow().as_ref().and_then(|path| path.parent()).map(PathBuf::from);
            navigate(parent);
        }
    });
    let open_folder = gio::SimpleAction::new("open-library-folder", Some(glib::VariantTy::STRING));
    open_folder.connect_activate(move |_, path| {
        if let Some(path) = path.and_then(|path| path.str()) {
            navigate(Some(PathBuf::from(path)));
        }
    });
    window.add_action(&open_folder);
    stack.set_visible_child_name(if open_editor { "editor" } else { "library" });
}

fn library_folder(window: &RnAppWindow) -> Option<PathBuf> {
    window.app().app_settings()
        .and_then(|settings| {
            ["library-root-folder", "default-save-folder"].into_iter()
                .map(|key| PathBuf::from(settings.string(key).as_str()))
                .find(|path| path.is_dir())
        })
        .or_else(|| window.sidebar().workspacebrowser().dir_list_dir())
}

fn refresh_library(
    window: &RnAppWindow,
    stack: &gtk4::Stack,
    grid: &gtk4::FlowBox,
    status: &gtk4::Label,
    revision: Rc<Cell<u64>>,
    folder: Option<PathBuf>,
) {
    let generation = revision.get().wrapping_add(1);
    revision.set(generation);
    let settings = window.app().app_settings();
    let pinned = settings.as_ref().map(|settings| settings.strv("pinned-notes")).unwrap_or_default();
    let recent = settings.as_ref().map(|settings| settings.strv("recent-notes")).unwrap_or_default();
    let window = window.downgrade();
    let stack = stack.downgrade();
    let grid = grid.downgrade();
    let status = status.downgrade();
    glib::spawn_future_local(async move {
        let mut entries = Vec::new();
        let mut seen = HashSet::new();
        for (uris, label) in [(&pinned, gettext("Pinned")), (&recent, gettext("Recent"))] {
            for uri in uris.iter() {
                let file = gio::File::for_uri(uri.as_str());
                if let Some(path) = file.path()
                    && seen.insert(path.clone())
                    && async_fs::metadata(&path).await.is_ok_and(|info| info.is_file())
                {
                    entries.push((path, label.clone()));
                }
            }
        }
        let mut folders = Vec::new();
        if let Some(folder) = folder
            && let Ok(mut children) = async_fs::read_dir(folder).await
        {
            let mut paths = Vec::new();
            while let Some(Ok(child)) = children.next().await {
                let path = child.path();
                let kind = child.file_type().await;
                if kind.as_ref().is_ok_and(|kind| kind.is_dir()) {
                    if !child.file_name().to_string_lossy().starts_with('.') {
                        folders.push(path);
                    }
                    continue;
                }
                if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("rnote"))
                    && seen.insert(path.clone())
                    && kind.is_ok_and(|kind| kind.is_file())
                {
                    paths.push(path);
                }
            }
            paths.sort();
            entries.extend(paths.into_iter().map(|path| (path, gettext("Local notebook"))));
        }
        let (Some(window), Some(stack), Some(grid), Some(status)) =
            (window.upgrade(), stack.upgrade(), grid.upgrade(), status.upgrade()) else { return; };
        if generation != revision.get() {
            return;
        }
        while let Some(child) = grid.first_child() {
            grid.remove(&child);
        }
        folders.sort();
        for folder in &folders {
            let Some(name) = folder.file_name() else { continue; };
            let button = gtk4::Button::new();
            let face = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
            face.append(&gtk4::Image::from_icon_name("folder-symbolic"));
            let label = gtk4::Label::new(Some(&name.to_string_lossy()));
            label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            face.append(&label);
            button.set_child(Some(&face));
            button.set_widget_name(&name.to_string_lossy());
            button.add_css_class("shaypr-notebook-card");
            let folder = folder.clone();
            button.connect_clicked(clone!(#[weak] window, move |_| {
                if let Some(path) = folder.to_str()
                    && let Some(action) = window.lookup_action("open-library-folder")
                {
                    use glib::variant::ToVariant;
                    action.activate(Some(&path.to_variant()));
                }
            }));
            grid.append(&button);
        }
        if entries.is_empty() && folders.is_empty() {
            status.set_text(&gettext("Open a notebook or create your first one."));
        } else {
            status.set_text(&format!("{} · {}    {} · {}", gettext("Notebooks"), entries.len(), gettext("Folders"), folders.len()));
        }
        let current = window.active_tab_canvas().and_then(|canvas| canvas.output_file());
        let mut previews = Vec::new();
        let saved_tags = settings.as_ref().map(notebook_tags).unwrap_or_default();
        let attachments: HashMap<String, Vec<String>> = settings.as_ref()
            .and_then(|settings| settings.value(NOTEBOOK_LINKS_KEY).get()).unwrap_or_default();
        for (path, kind) in entries {
            let modified = async_fs::metadata(&path).await.ok()
                .and_then(|info| info.modified().ok())
                .and_then(|date| date.duration_since(std::time::UNIX_EPOCH).ok())
                .and_then(|date| glib::DateTime::from_unix_local(date.as_secs() as i64).ok())
                .and_then(|date| date.format("%F").ok());
            if generation != revision.get() {
                return;
            }
            let Some(name) = path.file_stem() else { continue; };
            let display = name.to_string_lossy().into_owned();
            let tile = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            tile.set_tooltip_text(path.to_str());
            let mut key = display.replace('\n', " ");
            if let Some(modified) = &modified {
                key.push_str("\ndate:");
                key.push_str(modified.as_str());
            }
            let file = gio::File::for_path(path);
            let uri = file.uri();
            for (filter, list) in [("is:pinned", &pinned), ("is:recent", &recent)] {
                if list.iter().any(|entry| entry.as_str() == uri.as_str()) {
                    key.push('\n');
                    key.push_str(filter);
                }
            }
            if let Some(links) = attachments.get(uri.as_str()) {
                for kind in links.iter().filter_map(|link| linked_file_kind(link)).collect::<HashSet<_>>() {
                    key.push('\n');
                    key.push_str(kind);
                }
            }
            tile.set_widget_name(&key);
            let card = gtk4::Button::new();
            card.add_css_class("shaypr-notebook-card");
            let cover = gtk4::Box::new(gtk4::Orientation::Vertical, 9);
            let glyph = gtk4::Image::from_icon_name("document-edit-symbolic");
            glyph.set_halign(gtk4::Align::Start);
            glyph.set_pixel_size(28);
            cover.append(&glyph);
            let thumbnail = gtk4::Picture::builder()
                .height_request(110)
                .width_request(96)
                .can_shrink(true)
                .content_fit(gtk4::ContentFit::Contain)
                .visible(false)
                .build();
            cover.append(&thumbnail);
            let title = gtk4::Label::new(Some(&display));
            title.add_css_class("shaypr-card-title");
            title.set_xalign(0.0);
            title.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            cover.append(&title);
            let kind = if current.as_ref().is_some_and(|current| current.equal(&file)) {
                gettext("Current notebook")
            } else {
                kind
            };
            let detail = gtk4::Label::new(Some(&kind));
            detail.set_xalign(0.0);
            detail.add_css_class("dim-label");
            cover.append(&detail);
            if let Some(modified) = modified {
                let stamp = gtk4::Label::new(Some(modified.as_str()));
                stamp.set_xalign(0.0);
                stamp.add_css_class("dim-label");
                stamp.set_tooltip_text(Some(&gettext("Last modified")));
                cover.append(&stamp);
            }
            card.set_child(Some(&cover));
            tile.append(&card);
            if let Some(settings) = &settings {
                let uri = file.uri().to_string();
                let tags = gtk4::Entry::builder()
                    .placeholder_text(gettext("Tags, separated by commas"))
                    .accessible_role(gtk4::AccessibleRole::TextBox)
                    .build();
                tags.update_property(&[gtk4::accessible::Property::Label(&gettext("Notebook tags"))]);
                let current = saved_tags.get(&uri).cloned().unwrap_or_default();
                tags.set_text(&current.join(", "));
                set_tag_filter_key(&tile, &current);
                tags.connect_activate(clone!(
                    #[weak] tile,
                    #[weak] grid,
                    #[strong] settings,
                    move |entry| {
                        let mut stored = notebook_tags(&settings);
                        let updated = parse_tags(entry.text().as_str());
                        if updated.is_empty() {
                            stored.remove(&uri);
                        } else {
                            stored.insert(uri.clone(), updated.clone());
                        }
                        if let Err(error) = settings.set_value("notebook-tags", &stored.to_variant()) {
                            tracing::warn!("Could not save notebook tags: {error}");
                            return;
                        }
                        entry.set_text(&updated.join(", "));
                        set_tag_filter_key(&tile, &updated);
                        grid.invalidate_filter();
                    }
                ));
                tags.set_tooltip_text(Some(&gettext("Press Enter to save tags")));
                tile.append(&tags);
                tile.append(&notebook_links_button(&window, &stack, settings, Some(file.clone())));
            }
            let preview = gtk4::Label::builder()
                .xalign(0.0)
                .wrap(true)
                .max_width_chars(28)
                .lines(2)
                .ellipsize(gtk4::pango::EllipsizeMode::End)
                .visible(false)
                .build();
            cover.append(&preview);
            previews.push((file.clone(), preview.downgrade(), thumbnail.downgrade(), glyph.downgrade(), tile.downgrade()));
            card.connect_clicked(clone!(#[weak] window, #[weak] stack, move |_| {
                let file = file.clone();
                stack.set_visible_child_name("editor");
                glib::spawn_future_local(async move {
                    window.open_file_w_dialogs(file, None, true).await;
                });
            }));
            grid.append(&tile);
        }
        let stack = stack.downgrade();
        for (file, preview, thumbnail, glyph, tile) in previews {
            if revision.get() != generation
                || stack.upgrade().is_none_or(|stack| stack.visible_child_name().as_deref() != Some("library"))
            {
                break;
            }
            let Ok((bytes, _)) = file.load_bytes_future().await else { continue; };
            let Ok(note) = rnote_engine::engine::EngineSnapshot::load_from_rnote_bytes(bytes.to_vec()).await else { continue; };
            let text = note.typed_text();
            if let Some(preview) = preview.upgrade()
                && revision.get() == generation
            {
                let snippet: String = text.split_whitespace().flat_map(|word| word.chars().chain([' '])).take(160).collect();
                if !snippet.is_empty() {
                    preview.set_text(snippet.trim_end());
                    preview.set_visible(true);
                }
            }
            if let Some(tile) = tile.upgrade()
                && revision.get() == generation
            {
                use rnote_engine::strokes::Stroke;
                let mut key = tile.widget_name().to_string();
                if !text.trim().is_empty() {
                    key.push_str("\ntext:");
                    key.push_str(&text.split_whitespace().collect::<Vec<_>>().join(" "));
                }
                for (name, present) in [
                    ("has:photo", note.stroke_components.values().any(|stroke| matches!(stroke.as_ref(), Stroke::BitmapImage(_)))),
                    ("has:vector", note.stroke_components.values().any(|stroke| matches!(stroke.as_ref(), Stroke::VectorImage(_)))),
                ] {
                    if present {
                        key.push('\n');
                        key.push_str(name);
                    }
                }
                tile.set_widget_name(&key);
                grid.invalidate_filter();
            }
            let render = rnote_engine::Engine::generate_snapshot_thumbnail(
                &note, 256, rnote_engine::engine::export::SelectionExportFormat::Png,
            );
            if let Ok(Ok(Some(bytes))) = render.await
                && revision.get() == generation
                && let (Some(thumbnail), Some(glyph)) = (thumbnail.upgrade(), glyph.upgrade())
                && let Ok(texture) = gtk4::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes))
            {
                thumbnail.set_paintable(Some(&texture));
                thumbnail.set_visible(true);
                glyph.set_visible(false);
            }
        }
    });
}

const NOTEBOOK_LINKS_KEY: &str = "notebook-links";

fn notebook_links_button(
    window: &RnAppWindow,
    stack: &gtk4::Stack,
    settings: &gio::Settings,
    source: Option<gio::File>,
) -> gtk4::MenuButton {
    let button = gtk4::MenuButton::builder().label(gettext("Links & Files")).build();
    let in_editor = source.is_none();
    let popover = gtk4::Popover::new();
    let rows = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
    popover.set_child(Some(&rows));
    button.set_popover(Some(&popover));
    popover.connect_show(clone!(
        #[weak] window, #[weak] stack, #[weak] rows,
        #[strong] settings, #[strong] source,
        move |popover| {
            while let Some(child) = rows.first_child() {
                rows.remove(&child);
            }
            let Some(source) = source.clone().or_else(|| {
                window.active_tab_canvas().and_then(|canvas| canvas.output_file())
            }) else {
                let save = gtk4::Button::with_label(&gettext("Save the Notebook to Add Links"));
                save.set_action_name(Some("win.save-doc"));
                save.connect_clicked(clone!(#[weak] popover, move |_| popover.popdown()));
                rows.append(&save);
                return;
            };
            let uri = source.uri().to_string();
            let all: HashMap<String, Vec<String>> = settings.value(NOTEBOOK_LINKS_KEY).get().unwrap_or_default();
            for link in all.get(&uri).into_iter().flatten() {
                let target = gio::File::for_uri(link);
                let path = target.path();
                let website = web_link_label(link);
                let name = if let Some(path) = &path {
                    let Some(name) = path.file_name() else { continue; };
                    name.to_string_lossy().into_owned()
                } else if let Some(website) = &website {
                    website.clone()
                } else {
                    continue;
                };
                let extension = path.as_ref()
                    .and_then(|path| path.extension())
                    .and_then(|ext| ext.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let native_note = extension == "rnote";
                let audio = matches!(extension.as_str(), "wav" | "ogg" | "opus" | "mp3" | "flac" | "m4a");
                let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
                let is_image = matches!(extension.as_str(), "png" | "jpeg" | "jpg" | "gif" | "webp");
                let icon = match extension.as_str() {
                    "rnote" => "document-edit-symbolic",
                    "pdf" => "application-pdf-symbolic",
                    _ if audio => "audio-x-generic-symbolic",
                    _ if is_image => "image-x-generic-symbolic",
                    _ if website.is_some() => "web-browser-symbolic",
                    _ => "text-x-generic-symbolic",
                };
                let preview = gtk4::Image::from_icon_name(icon);
                if is_image {
                    let target = target.clone();
                    let preview = preview.downgrade();
                    glib::spawn_future_local(async move {
                        if let Ok(stream) = target.read_future(glib::Priority::DEFAULT).await
                            && let Ok(image) = gtk4::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(&stream, 48, 48, true).await
                            && let Some(preview) = preview.upgrade()
                        {
                            preview.set_paintable(Some(&gtk4::gdk::Texture::for_pixbuf(&image)));
                        }
                    });
                }
                if extension == "pdf" {
                    let target = target.clone();
                    let preview = preview.downgrade();
                    glib::spawn_future_local(async move {
                        if let Some(bytes) = read_pdf_thumbnail(&target, 56.0).await
                            && let Some(preview) = preview.upgrade()
                            && let Ok(texture) = gtk4::gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes))
                        {
                            preview.set_paintable(Some(&texture));
                        }
                    });
                }
                row.append(&preview);
                let open = gtk4::Button::new();
                open.set_child(Some(&gtk4::Label::builder()
                    .label(&name)
                    .max_width_chars(36)
                    .ellipsize(gtk4::pango::EllipsizeMode::End)
                    .build()));
                open.set_hexpand(true);
                open.set_tooltip_text(Some(link));
                let player = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
                open.connect_clicked(clone!(
                    #[weak] window, #[weak] stack, #[weak] popover, #[strong] player,
                    move |_| {
                        let target = target.clone();
                        if audio {
                            play_recording(&window, &target, &player);
                            return;
                        }
                        popover.popdown();
                        if native_note {
                            stack.set_visible_child_name("editor");
                            glib::spawn_future_local(async move {
                                window.open_file_w_dialogs(target, None, true).await;
                            });

                        } else if website.is_some() {
                            glib::spawn_future_local(async move {
                                if let Err(error) = gtk4::UriLauncher::new(&target.uri()).launch_future(Some(&window)).await {
                                    tracing::warn!("Could not open notebook web link: {error}");
                                    window.overlays().dispatch_toast_error(&gettext("Could not open web link."));
                                }
                            });
                        } else {
                            glib::spawn_future_local(async move {
                                if let Err(error) = gtk4::FileLauncher::new(Some(&target)).launch_future(Some(&window)).await {
                                    tracing::warn!("Could not open linked file: {error}");
                                    window.overlays().dispatch_toast_error(&gettext("Could not open linked file."));
                                }
                            });
                        }
                    }
                ));
                row.append(&open);
                if in_editor && let Some(canvas) = window.active_tab_canvas() {
                    let insert = gtk4::Button::from_icon_name("list-add-symbolic");
                    insert.set_tooltip_text(Some(&gettext("Insert preview onto page")));
                    let target = gio::File::for_uri(link);
                    let is_pdf = extension == "pdf";
                    insert.connect_clicked(clone!(
                        #[weak] canvas, #[weak] popover, #[weak] window,
                        #[strong] target, #[strong] name,
                        move |_| {
                            popover.popdown();
                            let target = target.clone();
                            let name = name.clone();
                            glib::spawn_future_local(async move {
                                if is_image || is_pdf {
                                    let bytes = if is_pdf {
                                        read_pdf_thumbnail(&target, 720.0).await
                                    } else {
                                        read_image_preview(&target).await
                                    };
                                    if let Some(bytes) = bytes
                                        && canvas.load_in_bitmapimage_bytes(bytes, None, true).await.is_ok()
                                    {
                                        return;
                                    }
                                    window.overlays().dispatch_toast_error(&gettext("Could not insert the attachment preview."));
                                } else {
                                    let origin = canvas.determine_stroke_import_pos(None);
                                    let mut style = rnote_engine::strokes::textstroke::TextStyle::default();
                                    style.font_size = 18.0;
                                    style.set_max_width(Some(320.0));
                                    let label = format!("{}  {}", gettext("Attachment"), name);
                                    let preview = rnote_engine::strokes::textstroke::TextStroke::new(label, origin, style);
                                    let flags = canvas.engine_mut().import_generated_content(
                                        vec![(rnote_engine::strokes::Stroke::TextStroke(preview), None)], false,
                                    );
                                    canvas.emit_handle_widget_flags(flags);
                                }
                            });
                        }
                    ));
                    row.append(&insert);
                }
                let remove = gtk4::Button::from_icon_name("list-remove-symbolic");
                remove.set_tooltip_text(Some(&gettext("Remove link")));
                remove.connect_clicked(clone!(
                    #[weak] popover, #[strong] settings, #[strong] uri, #[strong] link,
                    move |_| {
                        let mut all: HashMap<String, Vec<String>> = settings.value(NOTEBOOK_LINKS_KEY).get().unwrap_or_default();
                        if let Some(links) = all.get_mut(&uri) {
                            links.retain(|item| item != &link);
                            if links.is_empty() {
                                all.remove(&uri);
                            }
                        }
                        if let Err(error) = settings.set_value(NOTEBOOK_LINKS_KEY, &all.to_variant()) {
                            tracing::warn!("Could not remove notebook link: {error}");
                        }
                        popover.popdown();
                    }
                ));
                row.append(&remove);
                rows.append(&row);
                if audio { rows.append(&player); }
            }
            let add = gtk4::Button::with_label(&gettext("Link a Local File…"));
            add.connect_clicked(clone!(
                #[weak] window, #[weak] popover, #[strong] source, #[strong] settings, #[strong] uri,
                move |_| {
                    popover.popdown();
                    let source = source.clone();
                    let settings = settings.clone();
                    let uri = uri.clone();
                    glib::spawn_future_local(async move {
                        let picker = gtk4::FileDialog::builder()
                            .title(gettext("Link a Local File"))
                            .modal(true)
                            .build();
                        picker.set_initial_folder(source.parent().as_ref());
                        let Ok(target) = picker.open_future(Some(&window)).await else { return; };
                        if target.equal(&source) || target.path().is_none() {
                            return;
                        }
                        let mut all: HashMap<String, Vec<String>> = settings.value(NOTEBOOK_LINKS_KEY).get().unwrap_or_default();
                        let links = all.entry(uri).or_default();
                        let target = target.uri().to_string();
                        if !links.contains(&target) {
                            links.push(target);
                            if let Err(error) = settings.set_value(NOTEBOOK_LINKS_KEY, &all.to_variant()) {
                                tracing::warn!("Could not save notebook link: {error}");
                            }
                        }
                    });
                }
            ));
            rows.append(&add);
            let record = gtk4::Button::with_label(&gettext("Record Audio…"));
            record.set_sensitive(glib::find_program_in_path("ffmpeg").is_some());
            record.set_tooltip_text(Some(&gettext("Choose a microphone and save a recording")));
            record.connect_clicked(clone!(
                #[weak] window, #[weak] popover, #[strong] settings, #[strong] source,
                move |_| {
                    popover.popdown();
                    glib::spawn_future_local(record_audio(window, settings.clone(), source.clone()));
                }
            ));
            rows.append(&record);
            let web = gtk4::Entry::builder()
                .placeholder_text(gettext("Paste a web link and press Enter"))
                .build();
            web.connect_activate(clone!(#[weak] popover, #[strong] settings, #[strong] uri, move |entry| {
                let input = entry.text();
                let link = input.trim();
                if web_link_label(link).is_none() {
                    entry.add_css_class("error");
                    return;
                }
                let mut all: HashMap<String, Vec<String>> = settings.value(NOTEBOOK_LINKS_KEY).get().unwrap_or_default();
                let links = all.entry(uri.clone()).or_default();
                if !links.iter().any(|item| item == link) {
                    links.push(link.to_owned());
                    if let Err(error) = settings.set_value(NOTEBOOK_LINKS_KEY, &all.to_variant()) {
                        tracing::warn!("Could not save notebook web link: {error}");
                        return;
                    }
                }
                popover.popdown();
            }));
            rows.append(&web);
        }
    ));
    button
}

fn input_sources(list: &str) -> Vec<&str> {
    list.lines().filter_map(|line| line.split_whitespace().nth(1))
        .filter(|name| !name.ends_with(".monitor")).collect()
}

async fn choose_input(window: &RnAppWindow) -> Option<String> {
    let mut inputs = vec!["default".to_string()];
    if let Some(program) = glib::find_program_in_path("pactl")
        && let Ok(process) = gio::Subprocess::newv(
            &[program.as_os_str(), "list".as_ref(), "short".as_ref(), "sources".as_ref()],
            gio::SubprocessFlags::STDOUT_PIPE | gio::SubprocessFlags::STDERR_SILENCE,
        )
        && let Ok((Some(out), _)) = process.communicate_utf8_future(None).await
    {
        inputs.extend(input_sources(&out).into_iter().map(str::to_owned));
    }
    if inputs.len() == 1 { return inputs.pop(); }
    let mut labels = vec![gettext("System default")];
    labels.extend(inputs[1..].iter().map(|name| name.replace(['_', '.'], " ")));
    let picker = gtk4::DropDown::from_strings(&labels.iter().map(String::as_str).collect::<Vec<_>>());
    picker.set_size_request(260, -1);
    if inputs.len() == 2 { picker.set_selected(1); }
    let dialog = adw::AlertDialog::builder()
        .heading(gettext("Choose a microphone"))
        .body(gettext("Check the input volume and mute switch before recording."))
        .extra_child(&picker).build();
    dialog.add_response("cancel", &gettext("Cancel"));
    dialog.add_response("next", &gettext("Continue"));
    dialog.set_response_appearance("next", adw::ResponseAppearance::Suggested);
    if dialog.choose_future(Some(window)).await != "next" { return None; }
    inputs.get(picker.selected() as usize).cloned()
}

fn quiet_audio(report: &str) -> bool {
    // FFmpeg may emit a preliminary zero count before the real filter runs.
    let empty = report.lines().rev().find_map(|line| line.split_once("n_samples: "))
        .is_some_and(|(_, count)| count.trim() == "0");
    empty || report.lines().rev().find_map(|line| line.split_once("max_volume: "))
        .and_then(|(_, value)| value.split_whitespace().next()?.parse::<f32>().ok())
        .is_some_and(|peak| peak <= -60.)
}

#[test]
fn audio_filters_monitors_and_detects_silent_recordings() {
    assert_eq!(input_sources("1 speakers.monitor RUNNING\n2 headset IDLE"), ["headset"]);
    assert!(quiet_audio("[volumedetect] max_volume: -91.0 dB"));
    assert!(quiet_audio("n_samples: 0"));
    assert!(!quiet_audio("n_samples: 0\nn_samples: 64000\nmax_volume: -13.5 dB"));
}

async fn record_audio(window: RnAppWindow, settings: gio::Settings, source: gio::File) {
    let Some(ffmpeg) = glib::find_program_in_path("ffmpeg") else { return; };
    let Some(input) = choose_input(&window).await else { return; };
    let picker = gtk4::FileDialog::builder()
        .title(gettext("Save Audio Recording"))
        .initial_name("Recording.wav")
        .modal(true)
        .build();
    picker.set_initial_folder(source.parent().as_ref());
    let Ok(file) = picker.save_future(Some(&window)).await else { return; };
    let Some(path) = file.path() else { return; };
    if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("wav")) {
        window.overlays().dispatch_toast_error(&gettext("Choose a local filename ending in .wav."));
        return;
    }

    use std::ffi::OsStr;
    let args = [
        ffmpeg.as_os_str(),
        OsStr::new("-hide_banner"),
        OsStr::new("-loglevel"),
        OsStr::new("error"),
        OsStr::new("-n"),
        OsStr::new("-f"),
        OsStr::new("pulse"),
        OsStr::new("-i"),
        OsStr::new(&input),
        OsStr::new("-c:a"),
        OsStr::new("pcm_s16le"),
        OsStr::new("-f"),
        OsStr::new("wav"),
        path.as_os_str(),
    ];
    let process = match gio::Subprocess::newv(
        &args,
        gio::SubprocessFlags::STDIN_PIPE | gio::SubprocessFlags::STDOUT_SILENCE,
    ) {
        Ok(process) => process,
        Err(error) => {
            tracing::warn!("Could not start audio recording: {error}");
            window.overlays().dispatch_toast_error(&gettext("Could not start audio recording."));
            return;
        }
    };

    let stop = gtk4::Button::with_label(&gettext("Stop and Save"));
    stop.add_css_class("suggested-action");
    let controls = gtk4::Box::new(gtk4::Orientation::Vertical, 16);
    controls.set_margin_top(24);
    controls.set_margin_bottom(24);
    controls.set_margin_start(24);
    controls.set_margin_end(24);
    let label = gtk4::Label::new(Some(&gettext("Recording audio…")));
    label.set_tooltip_text(Some(&input));
    controls.append(&label);
    controls.append(&stop);
    let dialog = adw::Dialog::builder()
        .title(gettext("Audio Recording"))
        .child(&controls)
        .can_close(false)
        .build();
    dialog.connect_close_attempt(clone!(#[weak] stop, move |_| {
        if stop.is_sensitive() { stop.emit_clicked(); }
    }));
    stop.connect_clicked(clone!(#[strong] process, move |stop| {
        stop.set_sensitive(false);
        if let Some(input) = process.stdin_pipe() {
            glib::spawn_future_local(async move {
                if let Err((_, error)) = input.write_all_future(b"q\n", glib::Priority::DEFAULT).await {
                    tracing::warn!("Could not signal the audio recorder: {error}");
                }
            });
        }
    }));
    dialog.present(Some(&window));
    let result = process.wait_check_future().await;
    dialog.force_close();
    if let Err(error) = result {
        tracing::warn!("Audio recording failed: {error}");
        window.overlays().dispatch_toast_error(&gettext("Could not save the recording. Check the microphone and choose a new filename."));
        return;
    }

    // Check the finalized WAV without putting the recording in memory.
    let check = gio::Subprocess::newv(&[
        ffmpeg.as_os_str(), "-nostdin".as_ref(), "-hide_banner".as_ref(),
        "-i".as_ref(), path.as_os_str(), "-af".as_ref(), "volumedetect".as_ref(),
        "-f".as_ref(), "null".as_ref(), "-".as_ref(),
    ], gio::SubprocessFlags::STDERR_PIPE);
    if let Ok(check) = check
        && let Ok((_, Some(report))) = check.communicate_utf8_future(None).await
        && (!check.is_successful() || quiet_audio(&report))
    {
        window.overlays().dispatch_toast_error(&gettext(
            "No audible input detected. Check your microphone, unmute it and retry with a new filename.",
        ));
        return;
    }

    let mut links: HashMap<String, Vec<String>> =
        settings.value(NOTEBOOK_LINKS_KEY).get().unwrap_or_default();
    let files = links.entry(source.uri().to_string()).or_default();
    let uri = file.uri().to_string();
    if !files.contains(&uri) {
        files.push(uri);
        if let Err(error) = settings.set_value(NOTEBOOK_LINKS_KEY, &links.to_variant()) {
            tracing::warn!("Could not link audio recording: {error}");
            window.overlays().dispatch_toast_error(&gettext("The recording was saved but could not be linked."));
        }
    }
}

fn play_recording(window: &RnAppWindow, file: &gio::File, player: &gtk4::Box) {
    if let Some(controls) = player.first_child().and_downcast::<gtk4::MediaControls>()
        && let Some(media) = controls.media_stream()
    {
        if media.is_playing() { media.pause(); } else { media.play(); }
        return;
    }
    let media = gtk4::MediaFile::for_file(file);
    let controls = gtk4::MediaControls::new(Some(&media));
    media.connect_error_notify(clone!(#[weak] window, move |media| {
        if let Some(error) = media.error() {
            tracing::warn!("Could not play recording: {error}");
            window.overlays().dispatch_toast_error(&gettext("Could not play the audio file."));
        }
    }));
    player.connect_unmap(clone!(#[weak] media, move |_| media.pause()));
    player.append(&controls);
    media.play();
}

fn web_link_label(input: &str) -> Option<String> {
    let url = glib::Uri::parse(input, glib::UriFlags::NONE).ok()?;
    let host = url.host().filter(|host| !host.is_empty())?;
    if !matches!(url.scheme().as_str(), "https" | "http") || url.userinfo().is_some() {
        return None;
    }
    let path = url.path();
    Some(format!("{host}{}", path.trim_end_matches('/')))
}

async fn read_image_preview(file: &gio::File) -> Option<Vec<u8>> {
    let stream = file.read_future(glib::Priority::DEFAULT).await.ok()?;
    let photo = gtk4::gdk_pixbuf::Pixbuf::from_stream_at_scale_future(&stream, 960, 960, true).await.ok()?;
    photo.apply_embedded_orientation().unwrap_or(photo).save_to_bufferv("png", &[]).ok()
}

async fn read_pdf_thumbnail(file: &gio::File, size: f32) -> Option<Vec<u8>> {
    use futures::AsyncReadExt;
    const MAX_PREVIEW_BYTES: u64 = 32 * 1024 * 1024;
    let mut bytes = Vec::new();
    async_fs::File::open(file.path()?).await.ok()?
        .take(MAX_PREVIEW_BYTES + 1)
        .read_to_end(&mut bytes)
        .await.ok()?;
    if bytes.len() as u64 > MAX_PREVIEW_BYTES {
        return None;
    }
    let (send, receive) = futures::channel::oneshot::channel();
    rayon::spawn(move || {
        let _ = send.send(render_pdf_thumbnail(bytes, size));
    });
    receive.await.ok().flatten()
}

fn render_pdf_thumbnail(bytes: Vec<u8>, size: f32) -> Option<Vec<u8>> {
    let pdf = hayro::hayro_syntax::Pdf::new(std::sync::Arc::new(bytes)).ok()?;
    let page = pdf.pages().first()?;
    let (width, height) = page.render_dimensions();
    let longest = width.max(height);
    if !longest.is_finite() || longest <= 0.0 {
        return None;
    }
    let scale = size / longest;
    let settings = hayro::RenderSettings {
        x_scale: scale,
        y_scale: scale,
        width: Some((width * scale).ceil().max(1.0) as u16),
        height: Some((height * scale).ceil().max(1.0) as u16),
        ..Default::default()
    };
    hayro::render(page, &Default::default(), &settings).into_png().ok()
}

fn notebook_tags(settings: &gio::Settings) -> HashMap<String, Vec<String>> {
    settings.value("notebook-tags").get().unwrap_or_default()
}

fn parse_tags(input: &str) -> Vec<String> {
    let mut tags: Vec<_> = input
        .split(',')
        .map(|tag| tag.trim().trim_start_matches('#').trim().to_lowercase())
        .filter(|tag| !tag.is_empty() && !tag.chars().any(char::is_whitespace))
        .collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

fn set_tag_filter_key(card: &gtk4::Box, tags: &[String]) {
    let previous = card.widget_name();
    let mut key = previous.lines()
        .enumerate()
        .filter(|(index, line)| *index == 0 || !line.starts_with('#'))
        .map(|(_, line)| line)
        .collect::<Vec<_>>()
        .join("\n");
    for tag in tags {
        key.push_str("\n#");
        key.push_str(tag);
    }
    card.set_widget_name(&key);
}

fn linked_file_kind(uri: &str) -> Option<&'static str> {
    if web_link_label(uri).is_some() {
        return Some("has:web");
    }
    let path = gio::File::for_uri(uri).path()?;
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "pdf" => Some("has:pdf"),
        "wav" | "ogg" | "opus" | "mp3" | "flac" | "m4a" => Some("has:audio"),
        _ => None,
    }
}

fn matches_search(key: &str, query: &str) -> bool {
    let mut lines = key.lines();
    let title = lines.next().unwrap_or_default();
    let date = lines.clone().find_map(|line| line.strip_prefix("date:"));
    query.split_whitespace().all(|term| {
        if let Some(bound) = term.strip_prefix("after:") {
            date.is_some_and(|date| date >= bound)
        } else if let Some(bound) = term.strip_prefix("before:") {
            date.is_some_and(|date| date <= bound)
        } else if let Some(day) = term.strip_prefix("on:") {
            date == Some(day)
        } else if let Some(word) = term.strip_prefix("text:") {
            !word.is_empty() && lines.clone().filter_map(|line| line.strip_prefix("text:")).any(|text| text.contains(word))
        } else if term.starts_with('#') || term.starts_with("has:") || term.starts_with("is:") {
            lines.clone().any(|value| value == term)
        } else {
            title.contains(term)
        }
    })
}

fn install_saved_searches(
    body: &gtk4::Box,
    search: &gtk4::SearchEntry,
    settings: &gio::Settings,
    split: &adw::OverlaySplitView,
) {
    const KEY: &str = "saved-library-searches";
    let bar = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let queries = gtk4::StringList::new(&[]);
    let saved = gtk4::DropDown::builder()
        .model(&queries)
        .hexpand(true)
        .build();
    saved.update_property(&[gtk4::accessible::Property::Label(&gettext("Saved Searches"))]);
    let add = gtk4::Button::with_label(&gettext("Save Search"));
    let remove = gtk4::Button::with_label(&gettext("Remove Saved Search"));
    for (button, icon) in [
        (&add, "list-add-symbolic"),
        (&remove, "list-remove-symbolic"),
    ] {
        let label = button.label().unwrap_or_default();
        button.set_tooltip_text(Some(&label));
        button.update_property(&[gtk4::accessible::Property::Label(&label)]);
        let update = clone!(
            #[weak]
            button,
            move |split: &adw::OverlaySplitView| {
                if split.is_collapsed() {
                    button.set_icon_name(icon);
                } else {
                    button.set_label(&label);
                }
            }
        );
        update(split);
        split.connect_collapsed_notify(update);
    }
    bar.append(&saved);
    bar.append(&add);
    bar.append(&remove);
    body.append(&bar);
    let refreshing = Rc::new(Cell::new(false));
    let update = clone!(
        #[weak] saved, #[weak] queries, #[weak] remove, #[strong] refreshing,
        move |settings: &gio::Settings| {
            refreshing.set(true);
            let items = settings.strv(KEY);
            let labels = std::iter::once(gettext("Saved Searches"))
                .chain(items.iter().map(|item| item.to_string()))
                .collect::<Vec<_>>();
            let labels = labels.iter().map(String::as_str).collect::<Vec<_>>();
            queries.splice(0, queries.n_items(), &labels);
            saved.set_selected(0);
            remove.set_sensitive(false);
            refreshing.set(false);
        }
    );
    update(settings);
    settings.connect_changed(Some(KEY), move |settings, _| update(settings));
    saved.connect_selected_notify(clone!(
        #[weak] search, #[weak] remove, #[strong] refreshing,
        move |saved| {
            if refreshing.get() {
                return;
            }
            remove.set_sensitive(saved.selected() > 0 && saved.selected() != gtk4::INVALID_LIST_POSITION);
            if remove.is_sensitive()
                && let Some(item) = saved.selected_item().and_downcast::<gtk4::StringObject>()
            {
                search.set_text(item.string().as_str());
            }
        }
    ));
    add.connect_clicked(clone!(#[weak] search, #[strong] settings, move |_| {
        let query = search.text().trim().to_owned();
        let mut saved = settings.strv(KEY).iter().map(ToString::to_string).collect::<Vec<_>>();
        if !query.is_empty() && !saved.contains(&query) {
            saved.push(query);
            saved.sort();
            if let Err(error) = settings.set_strv(KEY, saved) {
                tracing::warn!("Could not save library search: {error}");
            }
        }
    }));
    remove.connect_clicked(clone!(#[weak] saved, #[strong] settings, move |_| {
        if let Some(item) = saved.selected_item().and_downcast::<gtk4::StringObject>() {
            let remaining = settings.strv(KEY).iter()
                .filter(|query| query.as_str() != item.string().as_str())
                .map(ToString::to_string)
                .collect::<Vec<_>>();
            if let Err(error) = settings.set_strv(KEY, remaining) {
                tracing::warn!("Could not remove library search: {error}");
            }
        }
    }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn combines_new_library_search_facets() {
        let key = "lecture\ndate:2026-12-06\nis:pinned\nis:recent\nhas:pdf\nhas:audio\nhas:web\ntext:pressure and friction";
        assert!(super::matches_search(key, "lecture is:pinned is:recent has:pdf has:audio has:web text:friction on:2026-12-06"));
        assert!(!super::matches_search(key, "text:friction on:2026-12-07"));
        assert!(!super::matches_search(key, "text:"));
        assert_eq!(super::linked_file_kind("file:///tmp/Slides.PDF"), Some("has:pdf"));
        assert_eq!(super::linked_file_kind("file:///tmp/Recording.ogg"), Some("has:audio"));
        assert_eq!(super::linked_file_kind("https://example.org/"), Some("has:web"));
    }

    #[test]
    fn only_accepts_public_web_link_schemes_without_credentials() {
        assert_eq!(super::web_link_label("https://example.com/notes?q=text").as_deref(), Some("example.com/notes"));
        assert!(super::web_link_label("https://user@example.com/notes").is_none());
        assert!(super::web_link_label("file:///tmp/example.rnote").is_none());
        assert!(super::web_link_label("javascript:alert(1)").is_none());
    }

    #[test]
    fn renders_a_bundled_pdf_to_a_bounded_thumbnail() {
        let pdf = include_bytes!("../../../../misc/screenshots-pages/example-lorem-ispum.pdf");
        let png = super::render_pdf_thumbnail(pdf.to_vec(), 56.0).expect("fixture has a first page");
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        assert!((1..=57).contains(&width));
        assert!((1..=57).contains(&height));
        assert!(super::render_pdf_thumbnail(Vec::new(), 56.0).is_none());
    }

    #[test]
    fn combines_saved_search_terms() {
        let note = "biology study\ndate:2026-12-06\n#school\nhas:photo";
        assert!(super::matches_search(note, "biology #school has:photo after:2026-12-01 before:2026-12-06"));
        assert!(!super::matches_search(note, "has:vector"));
        assert!(!super::matches_search(note, "after:2026-12-07"));
        assert!(!super::matches_search(note, "#sch"));
    }

    #[test]
    fn normalizes_local_tags() {
        assert_eq!(super::parse_tags(" #School, work, SCHOOL, , two words "), ["school", "work"]);
    }
}
