# config.rs
message('Configuring config.rs file')

global_conf = configuration_data()
global_conf.set_quoted('APP_NAME', app_name)
global_conf.set_quoted('APP_NAME_CAPITALIZED', app_name_capitalized)
global_conf.set_quoted('APP_ID', app_id)
global_conf.set_quoted('APP_IDPATH', app_idpath)
global_conf.set_quoted('APP_VERSION', version)
global_conf.set_quoted('APP_VERSION_SUFFIX', version_suffix)
global_conf.set_quoted('APP_AUTHOR_NAME', app_author_name)
global_conf.set_quoted('APP_AUTHORS', app_authors)
global_conf.set_quoted('APP_WEBSITE', app_website)
global_conf.set_quoted('APP_REPO_URL', app_repo_url)
global_conf.set_quoted('APP_ISSUES_URL', app_issues_url)
global_conf.set_quoted('APP_SUPPORT_URL', app_support_url)
global_conf.set_quoted('APP_DONATE_URL', app_donate_url)
global_conf.set_quoted('PROFILE', profile)
global_conf.set_quoted('GETTEXT_PACKAGE', gettext_package)
global_conf.set_quoted('DATADIR', datadir)
global_conf.set_quoted('LIBDIR', libdir)
global_conf.set_quoted('LOCALEDIR', localedir)

configure_file(
    input: 'config.rs.in',
    output: 'config.rs',
    configuration: global_conf,
)

# Keep Cargo's input timestamp on Meson reconfiguration if the app ID and
# installed paths have not changed. Touching this file relinks the whole UI.
fs = import('fs')
configured = meson.current_build_dir() / 'config.rs'
generated = meson.current_source_dir() / 'config.rs'
if not fs.is_file(generated) or fs.hash(configured, 'sha256') != fs.hash(generated, 'sha256')
    run_command('cp', configured, generated, check: true)
endif

rnote_ui_sources = files(
    'app/appactions.rs',
    'app/notebookhome.rs',
    'app/touchsetup.rs',
    'app/mod.rs',
    'appmenu.rs',
    'appwindow/actions.rs',
    'appwindow/docscan.rs',
    'appwindow/document_import.rs',
    'appwindow/new_notebook.rs',
    'appwindow/import_text.py',
    'appwindow/writing_desk.rs',
    'appwindow/table.rs',
    'appwindow/templates.rs',
    'appwindow/appsettings.rs',
    'appwindow/imp.rs',
    'appwindow/mod.rs',
    'boxed.rs',
    'canvas/canvaslayout.rs',
    'canvas/imexport.rs',
    'canvas/input.rs',
    'canvas/multibrush.rs',
    'canvas/mod.rs',
    'canvas/recovery.rs',
    'canvas/touch.rs',
    'canvasmenu.rs',
    'canvaswrapper.rs',
    'colorpicker/colorpad.rs',
    'colorpicker/colorsetter.rs',
    'colorpicker/mod.rs',
    'config.rs',
    'contextmenu.rs',
    'dialogs/export.rs',
    'dialogs/import.rs',
    'dialogs/mod.rs',
    'env.rs',
    'filetype.rs',
    'globals.rs',
    'groupediconpicker/group.rs',
    'groupediconpicker/mod.rs',
    'iconpicker.rs',
    'main.rs',
    'mainheader.rs',
    'overlays.rs',
    'penpicker.rs',
    'penssidebar/brushpage.rs',
    'penssidebar/eraserpage.rs',
    'penssidebar/mod.rs',
    'penssidebar/selectorpage.rs',
    'penssidebar/shaperpage.rs',
    'penssidebar/toolspage.rs',
    'penssidebar/typewriterpage.rs',
    'settingspanel/mod.rs',
    'settingspanel/penshortcutmodels.rs',
    'settingspanel/penshortcutrow.rs',
    'sidebar.rs',
    'strokecontentpaintable.rs',
    'strokecontentpreview.rs',
    'strokewidthpicker/mod.rs',
    'strokewidthpicker/previewstyle.rs',
    'strokewidthpicker/strokewidthpreview.rs',
    'strokewidthpicker/strokewidthsetter.rs',
    'unitentry.rs',
    'utils.rs',
    'workspacebrowser/filerow/actions/duplicate.rs',
    'workspacebrowser/filerow/actions/mod.rs',
    'workspacebrowser/filerow/actions/open.rs',
    'workspacebrowser/filerow/actions/rename.rs',
    'workspacebrowser/filerow/actions/trash.rs',
    'workspacebrowser/filerow/mod.rs',
    'workspacebrowser/mod.rs',
    'workspacebrowser/widgethelper.rs',
    'workspacebrowser/workspaceactions/createfolder.rs',
    'workspacebrowser/workspaceactions/mod.rs',
    'workspacebrowser/workspacesbar/mod.rs',
    'workspacebrowser/workspacesbar/workspacelist.rs',
    'workspacebrowser/workspacesbar/workspacelistentry.rs',
    'workspacebrowser/workspacesbar/workspacerow.rs',
)
