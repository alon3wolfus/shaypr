# Building Shaypr

For the Linux app and CLI, go to [Install Shaypr on Linux](#install-shaypr-on-linux). The Rnote checkout, nightly builds and Flatpak examples below are upstream development instructions.

# Prerequisites

First install git, clone the repository and init its submodules:

```bash
sudo dnf install git
git clone https://github.com/flxzt/rnote
cd rnote
git submodule update --init --recursive
```

# Nightlies

If you just want to test the latest build,
you can download the latest nightly flatpak (actually currently a weekly build) built from the `nightly` CI workflow.
Go to:

https://github.com/flxzt/rnote/actions/workflows/nightly.yml

Click on the most recent workflow run and navigate to the bottom.
There is a link to the nightly flatpak artifact which you can download.
Unzip, then install and run the nightly with:

```bash
flatpak install --user com.github.flxzt.rnote.Devel.flatpak
flatpak run com.github.flxzt.rnote.Devel
```

# Just Recipes

Most of the commands and steps mentioned here are available as just recipes.
First install the `just` command-runner.
To get a list of available recipes execute:

```bash
just --list
```

and invoke recipes with:

```bash
just <recipe-name>
```

# Building with Flatpak vs Meson

This project can be compiled in two different ways depending on your needs: flatpak or meson.

Flatpak is a sandboxed environment/distribution used for building and running applications in a way
that is more user friendly and cross platform.
When using flatpak to build an application, flatpak creates a sandboxed environment tailored to exactly what the
application needs.
This makes it much easier to compile and run an application without issues.

Meson is the build system that Rnote uses for building the application.
It is called when the flatpak is built.
It is also possible to use meson directly on the host.
Because it is building on the host machine, it may require more upfront work managing the host environment,
but then compiling changes to the codebase can be much faster since it does not require rebuilding a sandboxed
environment.

# Building with Flatpak

There is a flatpak manifest in `build-aux/com.github.flxzt.rnote.Devel.yaml`.

Make sure you have `flatpak` and `flatpak-builder` installed on your system.


For Fedora:
```bash
sudo dnf install flatpak flatpak-builder
```

Flathub needs to be added as remote repository:

```bash
flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
```

The flatpak Gnome runtime, SDK and some extensions are needed:

```bash
flatpak install org.gnome.Platform//50 org.gnome.Sdk//50 org.freedesktop.Sdk.Extension.rust-stable//25.08
```

Use Gnome Builder or VSCode with the
[flatpak extension](https://marketplace.visualstudio.com/items?itemName=bilelmoussaoui.flatpak-vscode)
to build and run the application for you.
**This is the easiest and recommended way.**

## Bugs and workarounds

- If you encounter
    `bwrap: Can't find source path /run/user/1000/doc/by-app/com.github.flxzt.rnote: No such file or directory` when
    trying to run the flatpak, `xdg-document-portal` did not start yet.
    Starting it manually with `systemctl start --user xdg-document-portal` should fix it.
- As long as the flatpak is not installed on the system, The DirectoryList in the workspace browser does not update when
    files are created, removed or changed.
    It will work in the released flatpak.
- Building the flatpak aborts randomly with `status 137 out of memory`:
    Reset the flatpak App-ID permissions by executing `flatpak permission-reset com.github.flxzt.rnote`,
    so the build is able to run in the background.
    see: [upstream issue](https://github.com/flatpak/xdg-desktop-portal/issues/478)

## Manual flatpak build

If you don't have an IDE or extension to handle building flatpaks, you can also do it manually.

### Build

Build and create a local flatpak app repo:

```bash
flatpak-builder --user --repo=_flatpak_repo _flatpak_app build-aux/com.github.flxzt.rnote.Devel.yaml
```

You might have to pass the `--force-clean` flag as well to clean previous builds.

### Install

Install to the system as user with:

```bash
flatpak-builder --user --install _flatpak_app build-aux/com.github.flxzt.rnote.Devel.yaml
```

### Run

Then it can be run. From the build directory:

```bash
flatpak-builder --run _flatpak_app build-aux/com.github.flxzt.rnote.Devel.yaml rnote
```

Or if it is installed:

```bash
flatpak run com.github.flxzt.rnote
```

### Bundle

Alternatively after building and creating the local repo you can also create a single-file `.flatpak` bundle:

```bash
flatpak build-bundle \
    _flatpak_repo \
    com.github.flxzt.rnote.Devel.flatpak \
    com.github.flxzt.rnote.Devel \
    --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo
```

And install with:

```bash
flatpak install com.github.flxzt.rnote.Devel.flatpak
```

# Build with Meson

The flatpak manifest calls the meson build system to build the application.
If a native build on the host is wanted, meson can be called directly.

## Prerequisites

Install all needed dependencies and build tools, e.g. for Fedora:

```bash
sudo dnf install \
    gcc gcc-c++ clang clang-devel python3 make cmake meson just git appstream gettext desktop-file-utils \
    shared-mime-info kernel-devel gtk4-devel libadwaita-devel alsa-lib-devel appstream-devel
```

For Debian based distros:

```bash
sudo apt install \
    build-essential clang libclang-dev python3 make cmake meson just git appstream gettext desktop-file-utils \
    shared-mime-info libgtk-4-dev libadwaita-1-dev libasound2-dev libappstream-dev
```

Also make sure `rustc` and `cargo` are installed (see [https://www.rust-lang.org/](https://www.rust-lang.org/)).
Then run:

```bash
meson setup --prefix=/usr _mesonbuild
```
Meson will ask for the user password when needed.

## Configure

To enable the development profile, set `-Dprofile=devel` as a parameter in the setup.
Else the `default` profile will be set.

To enable building the `rnote-cli` binary, set `-Dcli=true`.

## Reconfigure

Reconfiguring the meson build options can be done with:

```bash
meson configure -D<option>=<value> _mesonbuild
```

For example if the profile needs to be changed.
## Compile
Once the project is configured, it can be compiled with:

```bash
meson compile -C _mesonbuild
```

The compiled binary should now be here: `./_mesonbuild/target/release/rnote`.

Note that if an older version of rnote has previously been installed, the old `gschema` file,
which defines the applications settings will still be used.
This can cause problems, when the schema used by the development version are different from the ones installed locally:

```
Settings schema 'com.github.flxzt.rnote' does not contain a key named '...'
```

In this case you can install the new version of rnote to update the `gschema`.

## Install

Installing the binary to the system can be done with:

```bash
meson install -C _mesonbuild
```

This places the files in the specified prefix and their subpaths. The binary should now be in `/usr/bin`
and therefore in `PATH`.
If meson was configured with a different install prefix path than `/usr`,
then GIO needs to be told where the installed gschema is located.
This can be done through the `GSETTINGS_SCHEMA_DIR` env variable.

For example to run the application with a custom gschema path:  
`GSETTINGS_SCHEMA_DIR=<prefix_path>/share/glib-2.0/schemas rnote`

## Test

Meson has some tests to validate the desktop, gresources, ... files.

```bash
meson test -v -C _mesonbuild
```

## Uninstall

If you don't like rnote, or decided that it's not worth your precious disk space, you can always uninstall it with:

```bash
sudo -E ninja uninstall -C _mesonbuild
```

## Custom Targets

There are various custom targets available. Use them like this:

```bash
meson compile <custom target> -C _mesonbuild
```

| target | explanation |
|---|---|
| rnote-pot | Regenerate the po template file. Provided by `i18n` module. |
| rnote-update-po | Update the po files from the template. Provided by the `i18n` module. |
| rnote-gmo | Compile the po files. Provided by the `i18n` module. |
| cargo-fmt-check | Check the code formatting |
| cargo-test | Run all unit and integration tests |
| cargo-clean | Clean artifacts that cargo has generated |
| ui-cargo-check | Run cargo check for the ui package |
| ui-cargo-clippy | Run clippy for the ui package |
| ui-cargo-doc | Generate docs for the ui package (also checks documentation formatting) |
| ui-cargo-build | Build the ui |
| cli-cargo-check | Run cargo check for the cli package |
| cli-cargo-clippy | Run clippy for the cli package |
| cli-cargo-doc | Generate docs for the cli package (also checks documentation formatting) |
| cli-cargo-build | Build the cli |
| build-installer | Build the installer (only functional on windows-msys2 and when the ui option is enabled) |

# Debugging

For a native meson build:
Be sure to configure meson with option `-Dprofile=devel` to have a build that includes debugging symbols.
Then configure, compile and install the meson project as outlined above. 

## With VSCode

The `CodeLLDB` extension can be used to debug from within the editor.
A `.code-workspace` workspace file is provided in the repository root that contains various configurations, tasks, etc..
Open the repository as workspace and then select "debug ui" in the "Run and Debug" panel to debug with lldb.
Then it is possible to set breakpoints, inspect variables, and so on while the app is running.

## Document import

Shaypr reads OneNote sections, notebooks and packages directly. Install Python 3 on the target system to enable editable text import from DOCX, ODT and HTML. Markdown import uses the document source directly.

## Install Shaypr on Linux

Use the [Shaypr checkout](https://github.com/alon3wolfus/shaypr). The workspace requires Rust 1.89 or newer. Install Cargo, Python 3, Meson, Ninja, CMake, a C++ compiler, Clang, gettext, pkg-config, fontconfig, `flock` from util-linux and the development dependencies in [Build with Meson](#build-with-meson). Check GTK 4.18+, libadwaita 1.7+, GLib 2.76+ and Cairo 1.18+. On Arch, see the dependencies and build dependencies in [PKGBUILD](PKGBUILD).

Run `./install.sh` from the checkout as your desktop user. The script builds and installs `~/.local/bin/shaypr` and `~/.local/bin/shaypr-cli`, and registers Shaypr in the XDG applications directory. Start it from the app menu or `rofi -show drun`. For an isolated installation, run `./install.sh /absolute/prefix` and add the prefix’s `share` directory to `XDG_DATA_DIRS` for launcher discovery.

### Update an existing installation

Save and quit Shaypr, update your checkout and run the same installer command again. Leave your previous installation in place. The first line tells you whether the installer is preparing or reusing a build. The app and CLI share a single locked Cargo build.

- **Keep the cache.** Meson and Cargo outputs live under `${XDG_CACHE_HOME:-$HOME/.cache}/shaypr-install`. The installation prefix and data directory identify the build. Moving or recloning the source can reuse the same build. The installer also recognizes compatible older caches and keeps them at their original paths.
- **Keep the build settings stable.** A first build, an empty cache, a new compiler or changed compiler flags may require recompiling dependencies. The desktop installer uses release optimization, thin LTO and 16 codegen units. It respects `CARGO_HOME`, `CARGO_TARGET_DIR`, `CARGO_PROFILE_RELEASE_LTO` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS`. Existing private Cargo download caches stay in use. Fresh installs share Cargo’s normal registry and Git downloads.
- **For a clean rebuild**, use an empty directory as `XDG_CACHE_HOME` and leave `CARGO_TARGET_DIR` unset. Keep the original cache until you know the new installation works.
- **Check the installer logic** with `python3 -B -m unittest discover -s build-aux/tests`. See [the feature checklist](test.md#install-start-and-create) for the launcher and update checks.

For frequent local code changes, you can [enable Cargo’s incremental cache](https://doc.rust-lang.org/cargo/reference/profiles.html#incremental) with `CARGO_PROFILE_RELEASE_INCREMENTAL=true ./install.sh`. Use that setting consistently for subsequent runs. Switching profiles can rebuild the local crates. In the [installation checks](tests.md#installation-checks-on-12-december-2026) a small UI edit took 121 seconds with incremental compilation and 134 seconds with the default. The extra cache grew to 730 MiB. An unchanged update only needed the normal installer cache.

### Arch package

For a ready-to-install x86-64 build, follow the [Arch package instructions](guide.md#install-the-arch-package). The release includes a SHA-256 checksum for checking the download. It does not add a repository to `pacman.conf`.

To package your own changes, install `base-devel` and use `makepkg -si` as a regular user from the directory containing [PKGBUILD](PKGBUILD). A checkout or the extracted GitHub source archive works. The recipe stages the build inputs, compiles the locked release profile and checks the desktop entry, settings schema and AppStream metadata.

To build now and install later, run `makepkg`. Use `makepkg --packagelist` to see the output path. On x86-64 the installation command for this version is `sudo pacman -U ./shaypr-0.14.2-3-x86_64.pkg.tar.zst`. AArch64 needs its own native build. Audio recording needs FFmpeg and a PulseAudio server or PipeWire Pulse. Install `libpulse` for microphone selection.

The installed application uses the `io.github.alon3wolfus.Shaypr` settings profile. Existing development and upstream Rnote preferences remain under their respective application IDs.
