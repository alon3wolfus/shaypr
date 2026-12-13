# Shaypr

Shaypr is a handwriting and note-taking app for Linux. Sketch a diagram, type a checklist or mark up a PDF on the same page. Your notebooks live on your computer as editable `.rnote` files.

[Full illustrated guide](guide.md) · [Keyboard shortcuts](guide.md#settings-and-shortcuts) · [Build instructions](BUILDING.md#install-shaypr-on-linux)

![A handwritten shoreline sketch and a checklist in Shaypr’s writing desk](docs/screenshots/dark-dock.png)

## Install on Linux

Install the [build dependencies for your distribution](BUILDING.md#install-shaypr-on-linux), then run these commands as your regular user.

```bash
git clone https://github.com/alon3wolfus/shaypr.git
cd shaypr
./install.sh
```

Open **Shaypr** from your app menu or search for it in `rofi -show drun`. You can also run `~/.local/bin/shaypr`.

On **Arch Linux**, you can use `makepkg -si` from the checkout instead. See the [Arch installation instructions](guide.md#install-and-launch) if you already have a built package.

## Start your first notebook

1. Choose your writing hand and follow the calibration prompts, or select **Skip setup**. If you already have a notebook, choose **Open Existing Notebook…**.
2. Select **New Notebook**. Try **A4 pages** for printing or **Infinite canvas** for sketching. You can also [compare all four layouts](guide.md#create-a-notebook-and-choose-a-layout).
3. Start in **Simple** for Pen, Marker and Erase. Switch to **Advanced** for shapes, typed text and selection. Select a tool and open **Options** to adjust it.
4. Choose **Add Page** below the page list. If the sidebar is hidden, open **Pages** at the bottom.
5. Press **Ctrl+S** to save. To share a PDF, open **Export… → Export Document** and choose PDF.

## Update an existing installation

If you installed with `./install.sh`, save your notes, quit Shaypr and run these commands inside your checkout.

```bash
git pull --ff-only
./install.sh
```

Use the same install prefix as before. Your notebooks and settings stay in place. Keep the build cache so Cargo can reuse compiled dependencies.

## Learn more

[Switch between writing and touch navigation](guide.md#write-and-draw) · [Import OneNote and PDF files](guide.md#open-import-save-and-export) · [Recover a draft](guide.md#recover-an-unsaved-notebook) · [Browse all features](guide.md)

Shaypr builds on [Rnote](https://github.com/flxzt/rnote) by Felix Zwettler and its contributors. [Upstream credits](UPSTREAM.md) · [Authors](AUTHORS) · [License](LICENSE)
