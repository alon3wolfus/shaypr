# Shaypr user guide

[Back to the quick start](readme.md)

Use this guide when you want the details of a tool, setting or file format. The screenshots show Shaypr running with sample notebooks.

| I want to… | Go to |
| --- | --- |
| Get started | [Install and update](#install-and-launch) · [Set up handwriting](#set-up-your-writing-hand) · [Choose a layout](#create-a-notebook-and-choose-a-layout) · [Save a template](#reuse-your-own-paper) |
| Write or sketch | [Pen and touch controls](#write-and-draw) · [Advanced tools](#use-the-six-advanced-tools) · [Shapes and arrows](#snap-shapes-and-draw-arrows) · [Text, checklists and tables](#format-text-add-checklists-and-lay-out-tables) |
| Find a notebook | [Library and folders](#find-notebooks-and-move-between-pages) · [Tags, filters and saved searches](#search-by-tag-date-or-attachment) |
| Organize a notebook | [Tabs and sidebar](#tabs-sidebar-and-pages) · [Add, move or copy pages](#add-and-organize-pages) · [Paper settings](#choose-paper-and-layout) |
| Add material | [Links and attachments](#link-files-record-audio-and-scan-photos) · [Audio](#record-and-play-audio) · [Document scans](#scan-a-document-photo) |
| Work with files | [Open, import and save](#open-import-save-and-export) · [Recover a draft](#recover-an-unsaved-notebook) · [PDF import](#import-documents-and-pdfs) · [Export and print](#export-and-print) |
| Customize or automate | [Settings and keyboard shortcuts](#settings-and-shortcuts) · [Command line](#use-the-command-line) |

## Install and launch

### Install the Arch package

For an up-to-date **x86-64 Arch Linux** system, download the [prebuilt package](https://github.com/alon3wolfus/shaypr/releases/download/v0.14.2-3/shaypr-0.14.2-3-x86_64.pkg.tar.zst) and [checksum](https://github.com/alon3wolfus/shaypr/releases/download/v0.14.2-3/shaypr-0.14.2-3-x86_64.pkg.tar.zst.sha256) to the same directory. Open a terminal there and run the following commands. The second command runs only if the checksum matches.

```bash
sha256sum -c shaypr-0.14.2-3-x86_64.pkg.tar.zst.sha256 &&
sudo pacman -U ./shaypr-0.14.2-3-x86_64.pkg.tar.zst
```

Open **Shaypr** from the app menu, search in `rofi -show drun`, or run `/usr/bin/shaypr`. The package includes `/usr/bin/shaypr-cli`. To update, save your work, quit the app and repeat the steps with the new filenames from [Releases](https://github.com/alon3wolfus/shaypr/releases). These are individual package downloads. There is no signed pacman repository configured by this install.

**Switching from the script?** You can keep using `./install.sh` for updates. If you switch, run `/usr/bin/shaypr` once to verify the package. A launcher in `~/.local/share/applications` can still open your local copy. Move `io.github.alon3wolfus.Shaypr.desktop` out of that folder if you want the app menu to use the system copy. Use your custom XDG data directory if you set one. Both installations use the same Shaypr settings. Keep your notebooks where they are.

### Build from source

Install the [native build prerequisites](BUILDING.md#install-shaypr-on-linux), including Rust, Meson, GTK 4, libadwaita, Python 3, and the distribution-specific development packages. Audio recording uses FFmpeg with PulseAudio or a compatible PipeWire Pulse server.

```bash
git clone https://github.com/alon3wolfus/shaypr.git
cd shaypr
./install.sh
```

Run the installer as your desktop user. It places `shaypr` and `shaypr-cli` in `~/.local/bin` and installs the icon, settings schema, and desktop entry under the XDG data directory. Look for **Shaypr** in your Linux app menu or run `rofi -show drun` and type **Shaypr**.

![Shaypr selected in rofi’s application results](docs/screenshots/rofi.png)

*Press Enter on the highlighted result. A new profile opens setup. After setup, you can create or open a notebook in the library.*

From a terminal use `~/.local/bin/shaypr`, optionally followed by a file path. The desktop entry also advertises supported file types for the file manager’s **Open With** menu and offers **New Window** where the launcher exposes desktop actions. With `./install.sh /absolute/prefix`, add that prefix’s `share` directory to `XDG_DATA_DIRS` for launcher discovery.

**Update in place.** Save your work, quit Shaypr, and rerun `./install.sh` from the updated checkout with the same prefix. Keep the [build cache](BUILDING.md#install-shaypr-on-linux) so the installer can reuse compiled dependencies even if you move or clone the checkout again. Your notebooks and settings stay in place. A first build, a cleared cache or a changed Rust toolchain can take longer.

For a locally built Arch package, run `makepkg -si` in the checkout or extracted source archive with the included [PKGBUILD](PKGBUILD). You can also run `makepkg` and install the resulting archive later with `sudo pacman -U` and the path to your package. See [Arch package builds](BUILDING.md#arch-package).

## Set up your writing hand

1. On first launch, enter an optional name, choose a save folder and accent, and select **Left-handed** or **Right-handed**. The folder becomes the default destination for new notebooks. **Open Existing Notebook…** lets you start from a saved file. **Skip setup** takes you to the notebook library.
2. Choose **Continue to Calibration**. Write in the faint area with your finger or passive stylus, then separately rest, move, and lift your palm as you would while writing. Watch the palm-placement count. **Back** returns to the setup choices.
3. Choose **Start simple** or **Start advanced**. Switch between **Simple** and **Advanced** later from the writing desk. To redo calibration, open the canvas menu with **F9** and choose **Calibrate Touch Writing…**. **Move Writing Area with Next Touch** lets you move the target area.

![Setup in Shaypr](docs/screenshots/setup.png)

*On first launch, set the optional preferences, then continue to calibration or open an existing notebook.*

![Calibration in Shaypr](docs/screenshots/calibration.png)

*Write in the shaded area and move your resting palm. The placement count updates when the app detects a separate contact.*

## Create a notebook and choose a layout

In the library, choose **New Notebook**. From the editor, choose **New Notebook…** in the main menu or press **Ctrl+T**. **Quick Note** (**Ctrl+Shift+N**) and **New Tab** in Tab Overview also open the chooser.

Choose a layout and select **Create Notebook**. With a layout focused, use the arrow keys to select a card and press **Enter** to create the notebook. Use **Save** to name the new draft. For another sheet in this notebook, choose **Add Page** below the page list. It takes you straight to the blank sheet.

| Layout | How it behaves |
| --- | --- |
| **A4 pages** | Starts with a plain A4 portrait sheet. Add separate sheets for handwriting, printing, and PDF export. |
| **Vertical scroll** | Gives you one fixed-width surface that grows down as you write. |
| **Semi-infinite** | Starts at the top left and expands right and down. |
| **Infinite canvas** | Expands in every direction for freeform notes, sketches, and maps. |

![New notebook layout in Shaypr](docs/screenshots/new-notebook-layout.png)

*The blue outline and filled circle show the chosen layout. Here, Vertical scroll will give you a sheet that grows downward.*

### Reuse your own paper

Set the size and orientation in **Settings → Page Format** and choose **Apply**. In **Settings → Document**, choose the layout, background, ruling and spacing. Select **Save as Template…**, give the paper a name and select **Save Template**. Reusing a name asks before replacing the saved settings.

![Save as Template with the name Survey grid and a summary of the custom paper](docs/screenshots/save-template.png)

*Check the layout, ruling, orientation and paper dimensions above the name before saving.*

Open **New Notebook → My Templates**, choose a row and select **Create Notebook**. You get a blank notebook with that paper and layout. The source ink, text, pages and attachments stay in the original. Use **Layouts** for a built-in choice. To remove a template, choose its trash icon and confirm **Delete Template**. Existing notebooks stay unchanged.

![New Notebook with Survey grid selected in My Templates](docs/screenshots/notebook-templates.png)

*My Templates appears once you save your first template. Each row shows the layout, ruling, orientation and paper dimensions.*

## Write and draw

Use the top bar to return to the library, toggle the sidebar, open attachments, or save. When the editor is narrow, the palette, writing mode, tool mode and Settings move to the line below the title. Use **Write** to ink and **Navigate** to move around with touch. The canvas menu (**F9**) has independent controls for **Draw With Touch Input**, **Allow Multitouch**, **Block Pinch to Zoom**, and **Pen Sounds**. Try panning and pinching in Navigate with the relevant gesture settings enabled.

**Navigate while writing.** In Write mode, place two fingers close together on the canvas before either starts drawing. The top bar switches to **Navigate**. Drag to pan, pinch to zoom, or lift one finger and keep dragging with the other. After you lift the last finger, you have **1.2 seconds** to start another pan or pinch. Each new gesture restarts the wait when you lift off. Wait for **Write** before drawing, or tap **Navigate** to return immediately. If you choose Navigate manually, it stays on until you switch back. **Block Pinch to Zoom** still allows panning. The two touches must start within 180 ms and within 60% of the calibrated tip-to-palm distance (75 screen pixels before calibration). Wider contacts keep the usual palm rejection or multitouch drawing behavior.

In **Simple**, choose **Pen**, **Marker** (highlighter), or **Erase**. Use the six quick color swatches for ink. Open **Size** and pick a preset for the active tool. In the canvas menu, choose **Pen Dock Position** to use **Opposite Writing Hand** (automatic placement), **Bottom Center**, **Top Left**, or **Top Right**. **Palette** shows or hides the dock. Use **Undo** and **Redo**, or **Ctrl+Z** and **Ctrl+Shift+Z**, to step through edits.

![Simple desk in Shaypr](docs/screenshots/simple-desk.png)

*In Simple mode, open Size to show presets for the selected tool.*

![Canvas menu in Shaypr](docs/screenshots/canvas-menu.png)

*Open Page and view or press F9 for touch options, pen dock placement, and paper shortcuts.*

Choose a quick color on the right of the dock. A ring marks the matching swatch. The floating controls let a little of the page show through while keeping tools and text solid. For opaque controls, turn on system high contrast or **Settings → General → Optimize for E-Paper Displays**. The latter also adjusts drawing behavior for e-paper screens.

![Dark writing desk with an outlined blue quick color and a shoreline sketch on white paper](docs/screenshots/dark-dock.png)

*Choose the dark Color Scheme in the main menu, then select the blue dot beside Redo. The next stroke uses blue. The notebook keeps its paper color.*

### Use the six Advanced tools

In **Advanced**, choose a tool and explicitly open **Options**. Use the stroke and fill color controls where available, and the width control for the active drawing style. With a top dock, the color strip moves to the bottom so you can reach both.

![Advanced Brush Options with a top-left dock and bottom color strip](docs/screenshots/top-dock.png)

*Choose Top Left in Pen Dock Position, switch to Advanced, then choose Brush and Options. The width presets appear beside the paper.*

| Tool | How to use its options |
| --- | --- |
| **Brush** | Draw freehand. Open **Brush Style** for Marker, Solid, or Textured. Marker marks underneath existing strokes. In **Brush Configuration**, set Simple, Curved, or Modeled path modeling, Solid pressure response, or Textured density and dot distribution. Try each on a scratch stroke with a pressure-capable pen. |
| **Shaper** | Pick a builder from **Shape Builders**, then drag or place its points on the page. Builders include lines, arrows, rectangles, grids, 2D, 3D and single-quadrant coordinate systems, ellipses, ellipses with foci, quadratic and cubic Bézier curves, polylines, and polygons. **Shape Configuration** controls Smooth or Rough style, highlighting and opacity, line caps and dashes, rough fill and hachure angle, and aspect constraints. Hold Ctrl to temporarily toggle constraints. |
| **Typewriter** | Click to start a text block or click existing text to edit it. Use Options for font, size, color, emoji, reset attributes, emphasis, and alignment. Move the block with the selector. |
| **Eraser** | Choose a width and drag over ink. **Trash Strokes** removes touched strokes. **Split Strokes** cuts through the portions it intersects. |
| **Selector** | Enclose objects with a rectangle or polygon, click them one at a time, or draw a path that intersects them. Drag the selection to move it and use its handles to resize or rotate. Toggle aspect-ratio lock as needed. Options include Select All, Deselect All, Invert Color Brightness, Duplicate, and Delete. Use the canvas menu’s **Bring Selection to Front** or **Send Selection to Back** to reorder overlaps. |
| **Tools** | Pick **Insert Vertical Space** and drag to shift content, **Move View** to pan, **Zoom In/Out** to adjust magnification, or **Laser** to point temporarily. Open the vertical-space configuration to control how the tool handles content. |

![Brush options in Shaypr](docs/screenshots/brush-options.png)

*Select Brush and open Options for colors and stroke width.*

![Brush styles in Shaypr](docs/screenshots/brush-styles.png)

*Open Brush Style to pick Marker, Solid, or Textured.*

![Brush configuration in Shaypr](docs/screenshots/brush-configuration.png)

*Open Brush Configuration to change modeling, pressure response, or texture.*

![Shaper options in Shaypr](docs/screenshots/shaper-options.png)

*Select Shaper and open Options for shape controls and stroke width.*

![Shape builders in Shaypr](docs/screenshots/shape-builders.png)

*Open Shape Builders to pick a geometry before drawing it.*

![Shape configuration in Shaypr](docs/screenshots/shape-configuration.png)

*Open Shape Configuration to set rendering style, highlights, and constraints.*

![Typewriter options in Shaypr](docs/screenshots/typewriter-options.png)

*Select Typewriter and open Options for text formatting and alignment.*

![Eraser options in Shaypr](docs/screenshots/eraser-options.png)

*Select Eraser and open Options to set its width or choose how it handles intersecting strokes.*

![Selector options in Shaypr](docs/screenshots/selector-options.png)

*Select Selector and open Options to pick an outline or apply an operation to the selection.*

![Tools options in Shaypr](docs/screenshots/tools-options.png)

*Select Tools and open Options to choose vertical space, panning, zoom, or laser.*

![Vertical space in Shaypr](docs/screenshots/vertical-space.png)

*Open Vertical-Space Tool Configuration to limit movement by page borders.*

### Snap shapes and draw arrows

Turn on **Hold to Snap Shapes** in the canvas menu. Draw a line, circle, oval, rectangle or triangle and pause for about 0.4 seconds with the tip still down. Finish closed shapes near the starting point. Shaypr recognizes the shape automatically. Adjust the preview before lifting, or use Undo to try again.

**Draw an arrow** in any direction.

- **Two strokes.** Draw a straight shaft and lift. If the line snapped, tap outside its selection first. Draw a V with its point near either end of the shaft, like the `>` in `→`. Hold at the end of the second wing. The head snaps onto the shaft. Move before lifting to resize it. Undo removes the head and leaves the original line. Tap outside, then repeat at the other end for a double-headed arrow.
- **One stroke.** Draw the shaft to the tip, draw one wing, retrace to the tip and draw the second wing. Hold to snap. You can also start with the wings, return to the tip and draw the shaft out to the tail. For a precise arrow without a hold, choose the arrow in **Shaper → Options**.

**Adjust a new shape.** Lift after snapping a stroke, or finish a shape with **Shaper**. Shaypr selects it automatically. Drag inside the box to move it, drag a square corner to resize it, or drag the round handle to rotate it. A separately snapped arrowhead and its shaft move together. Tap outside the box to return to your previous tool. Ordinary handwriting stays unselected.

![A new line selected with four square resize handles and a round rotation handle](docs/screenshots/shape-selection.png)

*In Advanced mode, choose Shaper and draw a line. When you release it, the handles appear immediately.*

### Format text, add checklists, and lay out tables

With **Typewriter** active, click where the first line should start and type. Click elsewhere to start another block, or press Escape to finish editing. To format the block, select text and choose **Text → Title**, **Heading**, or **Body**. Use the formatting buttons for bold, italic, underline, strikethrough, and left, center, right, or fill alignment. Ctrl+B, Ctrl+I, and Ctrl+U apply the corresponding emphasis.

- At the beginning of a line, choose **Text → Insert Checklist Box** and type the task. Press Enter and insert another box for the next item. Put the cursor on that line and choose **Toggle Current Checklist Item** to change its state.
- To fold a section, keep its heading on the first line of one text block and its body on subsequent lines. Choose **Fold or Unfold Text Below First Line**. Repeat to restore the stored body. Markdown export includes the folded text.
- Choose **Text → Insert Table…**. Type one row per line and separate cells with tabs, or paste a spreadsheet range. Leave the field blank for a 2 × 2 grid. The dialog accepts up to 12 rows, 12 columns, and 120 characters per cell. Choose **Insert Table**. Click a cell with Typewriter to edit its text. Save the notebook to retain the table and formatting.

![Text menu in Shaypr](docs/screenshots/text-menu.png)

*In Typewriter Options, open Text for presets, checklists, folding, and tables.*

![Insert table in Shaypr](docs/screenshots/insert-table.png)

*In Insert Table, enter one line per row and separate cells with tabs.*

## Find notebooks and move between pages

Open **Notebook Library** from the editor or press **Ctrl+Shift+L**. **Return to Editor** resumes the desk. **New Notebook** opens the layout chooser. **Open File…** opens an existing document from the library.

Use **Choose Library Folder…** from the folder menu to set the starting directory. Click a folder card to descend and **Up One Folder** to ascend. The folder menu also has **Refresh Folder**, **Go to Library Root**, and **Copy Folder Path**. Cards show titles, modification dates, and previews of saved ink or typed text. The current notebook is marked. To pin a note, select it in the editor’s workspace browser and use **Pin or unpin selected note**. Back in the library, use **Pinned** and **Recent** to narrow the view. These controls move above the cards in a narrow window. Open a card to work on the original notebook.

![Library in Shaypr](docs/screenshots/library.png)

*Open the library for sample notebook cards with previews, tags, and a New Notebook button.*

![Library ink in Shaypr](docs/screenshots/library-ink.png)

*Click a notebook card to reopen the original file with its editable ink.*

![Library folders in Shaypr](docs/screenshots/library-folders.png)

*Open the folder menu beside the current path for library root and refresh commands.*

### Search by tag, date or attachment

Enter comma-separated tags in a notebook card’s tag field and press Enter to save. Clear the field and press Enter to remove them. Press **Ctrl+F** to focus **Filter notebooks**, Enter to open the first match, and Escape to clear. Search is case-insensitive. Space-separated terms combine and all must match.

| Search | Matches |
| --- | --- |
| `field` | A notebook title or typed text match in the library view |
| `field #school text:coast` | A general match for “field,” the school tag, and “coast” in the notebook’s typed text |
| `is:pinned`, `is:recent` | Pinned and recently opened notes |
| `on:2026-12-08`, `after:2026-12-01`, `before:2026-12-09` | File modification dates, with exclusive before and after bounds |
| `has:photo`, `has:vector` | Notes containing bitmap or vector image content |
| `has:pdf`, `has:audio`, `has:web` | Notes with the corresponding links |

Use **Filters** to add or remove common terms. Enter a query and choose **Save Search**, select it again from the saved-search list, or choose **Remove Saved Search**. In a narrow window, use **+** and **−** beside the saved-search list. In the editor workspace browser, search a term in **Search notes and PDFs** and open the PDF result to jump to the matching page of a selectable-text PDF.

![Library filters in Shaypr](docs/screenshots/library-filters.png)

*Use Filters to add or remove a common search term.*

![Library search in Shaypr](docs/screenshots/library-search.png)

*Choose Save Search to keep a combined query, then select it again from Saved Searches.*

### Tabs, sidebar, and pages

Use **Ctrl+T** to create a notebook in a new tab and **Ctrl+W** to close the active one. Open **Tab Overview** with **Ctrl+Shift+O** to find and switch between open notebooks. Rearrange tabs by dragging them or by using their context menu. When closing a draft, check the suggested filename and folder. **Save** uses your setup folder if it is available, then the workspace folder as a fallback. Shaypr numbers untitled drafts to avoid replacing a file with the same name. Choose **Cancel** to keep editing. **Discard** drops unsaved changes. When quitting with multiple drafts, check the ones to keep before choosing **Save**.

To keep a folder close at hand, open the editor sidebar and choose **Add Workspace** at the lower left. Use **Directory** to choose the folder, then set its name, icon and color. Choose **Apply** to add the shortcut or **Cancel** to leave the list unchanged.

![Add Workspace with the Wetlands folder selected](docs/screenshots/add-workspace.png)

*Use the pencil to edit the selected workspace or the arrows to move it up or down. The trash button asks for confirmation and removes only the shortcut. The folder and files stay on disk.*

Use the workspace and file menus to open a folder in the file manager, create a folder, open files with the system default app, rename, duplicate, or move files to Trash. Choose **Title**, **Recently edited**, or **Recently created** in **Sort notes**. Use **Recent Notes** to reopen a recently used file and **Search notes and PDFs** for workspace search.

### Add and organize pages

**Add a sheet.** Open the sidebar and choose **Add Page** directly under the list. The new sheet is selected and the list scrolls to it. In a narrow window, open **Pages** at the bottom and choose **Add Page**. The adjacent page-plus icon, the canvas menu (**F9**), and **Ctrl+Shift+A** do the same thing. Blank sheets survive saving, reopening, and PDF export.

**Find a page.** Select a row in the sidebar or the bottom **Pages** menu. Imported OneNote page titles appear here, with a save button for each embedded file. Growing layouts show occupied sheets and explicitly added sheets. Adding one starts a blank sheet below the lowest occupied row and keeps your current layout.

**Organize fixed-size pages.** Open **⋮** beside a page in the sidebar or bottom **Pages** menu. Choose **Move Up** or **Move Down**. With three or more sheets, enter a destination number and choose **Move to Page**. **Duplicate Page** inserts a copy immediately after the original. **Delete Page** removes that sheet and its contents, keeping at least one sheet. Use **Ctrl+Z** to undo a page edit and **Ctrl+Shift+Z** to redo it.

![Page menu with move controls, Duplicate Page and Delete Page](docs/screenshots/page-options.png)

*In a fixed-size notebook, open the menu on the sheet you want to change. Ink, text, images, imported titles and embedded files travel with it. A stroke crossing a page break follows the sheet containing its center.*

For a reordered or shortened PDF, export the notebook as a new PDF to keep your new order. **Export Annotations onto Original PDF** uses the original PDF’s page order and requires every source page exactly once.

**Trim fixed-size paper.** **Remove Last Page** (**Ctrl+Shift+R**) removes the last sheet and its contents. The command is disabled on the only remaining sheet. **Resize Document to Fit Content** trims unused trailing sheets. It keeps pages with imported titles or embedded files, even if there’s no ink. Use **Undo** to restore trimmed sheets. Changing paper size or orientation leaves ink in place. Shorter paper can add sheets to fit the ink. Restoring the previous size drops the extra sheets once they are empty. Sheets you add with **Add Page** stay in the notebook.

**Move around.** Use **Return to Origin Page** in the canvas menu to return to the start. The bottom bar offers **Zoom Out**, **Zoom In**, **Fit Width**, and **Toggle Focus Mode**. Reset zoom in the canvas menu or with **Ctrl+0**. With a mouse, hold Alt and drag to pan, use Ctrl+scroll to zoom, or hold Alt+Shift and drag to zoom.

![Tab overview in Shaypr](docs/screenshots/tab-overview.png)

*With two notebooks open, press Ctrl+Shift+O to choose a tab by its preview.*

![Overview layout picker in Shaypr](docs/screenshots/overview-layout-picker.png)

*Choose New Tab from Tab Overview to open the same layout chooser.*

![Sidebar pages in Shaypr](docs/screenshots/sidebar-pages.png)

*Open the sidebar and select a page. Here the list has scrolled to Page 15 and Add Page stays in reach below it.*

![Pages in Shaypr](docs/screenshots/pages.png)

*Open Pages from the bottom bar to jump to an existing page or append a sheet.*

![Page 2 selected above the Add Page button on Infinite canvas](docs/screenshots/growing-layout-pages.png)

*Open the sidebar and click Add Page beneath the last row. Page 2 is selected here, with a checklist added using Typewriter.*

### Choose paper and layout

Use **Plain Paper**, **Ruled Paper**, or **Switch Portrait / Landscape** in the canvas menu for quick changes. Plain and ruled paper preserve the current document layout. In **Settings → Page Format**, pick A6–A2, US letter, US legal, or Custom. Set orientation, dimensions, units, and DPI, then select **Apply** or **Revert**. Choose **Save as Preset** to store the format or **Restore From Preset** to reuse it.

In **Settings → Document**, choose **Fixed Size** for discrete pages, **Continuous Vertical** for a growing vertical strip, **Semi Infinite** for expansion to the right and down, or **Infinite** for expansion in every direction. Set paper color, border visibility and color, pattern color and spacing, and an origin indicator. Patterns include None, Lines, Grid, Dots, Isometric Grid, and Isometric Dots. Invert paper and pattern brightness, or use **Save as Preset** and **Restore From Preset** for the document settings. For facing-page PDF spreads, choose **Book — Facing Pages** during PDF import.

![Settings page format in Shaypr](docs/screenshots/settings-page-format.png)

*Choose paper dimensions and orientation under Settings → Page Format.*

![Settings document in Shaypr](docs/screenshots/settings-document.png)

*Set layout, borders, and patterns under Settings → Document.*

![Pdf layout in Shaypr](docs/screenshots/pdf-layout.png)

*When importing a PDF, choose vertical, sequential, or facing pages.*

## Link files, record audio, and scan photos

Save the note first. On its library card choose **Links & Files**, or open the paperclip in the writing desk. The paperclip shows links for the active notebook.

- Choose **Link a Local File…** and select another saved `.rnote` notebook to link it. Select the resulting entry to open it.
- Choose **Link a Local File…** and pick a file. Photos and PDF first pages can appear as thumbnails. Open a linked file in its system viewer.
- Enter a web address such as `https://example.com/notes` and press Enter. The resulting host and path open in your browser.
- Use the **+** beside an eligible image, PDF, or web link in the editor paperclip to insert a movable image, first-page preview, or web label into the notebook. Use the Selector to arrange it.
- Use the minus button to remove a link. Notebook links and file paths live in the local settings profile. Keep referenced files available if you want to open them later.

![Attachments in Shaypr](docs/screenshots/attachments.png)

*Open the editor paperclip to see notebook, web, photo, and PDF links.*

![Attachment preview in Shaypr](docs/screenshots/attachment-preview.png)

*Use the plus beside a linked image, then move or resize its inserted preview with Selector.*

### Record and play audio

Choose **Record Audio…**. If the microphone chooser appears, pick the input you want and select **Continue**. Choose an unused WAV filename, speak, then choose **Stop and Save**. In **Links & Files**, click the recording name to play or pause inline. Closing the popover pauses playback.

Recording needs FFmpeg and PulseAudio or PipeWire Pulse. Install `pactl` for the microphone list. If Shaypr detects silence, it warns you and leaves the WAV on disk without linking it. Check the input meter and mute switch in your system sound settings, then retry with a different filename.

![Choose a microphone in Shaypr](docs/screenshots/microphone.png)

*Select the microphone that responds to your voice. A single detected microphone is preselected.*

![Audio save in Shaypr](docs/screenshots/audio-save.png)

*Choose Record Audio and name the WAV file before capture starts.*

![Playback inside Links and Files](docs/screenshots/audio-inline.png)

*Click the WAV name. While the audio plays, use Pause, drag the position slider or adjust the volume below the filename.*

### Scan a document photo

From the editor’s main menu, choose **Scan Document Photo…** and open a photo of a document. Mark top-left, top-right, bottom-right, and bottom-left, in order. Use **Reset Corners** to recover from crossed or misplaced corners. Choose **Insert Scan** to put a perspective-corrected rectangular image into the notebook. Undo removes the insertion.

![Scan corners in Shaypr](docs/screenshots/scan-corners.png)

*Select all four corners clockwise from the top left, then choose Insert Scan.*

## Open, import, save, and export

Use **Open** (**Ctrl+O**) for native notebooks and supported files. **Import File** (**Ctrl+Shift+I**) offers the supported interchange formats. The GTK chooser accepts a typed path via **Ctrl+L**. You can also open files via the desktop file manager or drop supported files onto the canvas.

| Input | What to do and what to expect |
| --- | --- |
| **Shaypr** `.rnote` | Open to resume native editing. Use **Save** (**Ctrl+S**) to write changes and **Save As** (**Ctrl+Shift+S**) to create a separate file. Save a new draft once to give it a destination for future saves and autosave. |
| **OneNote** `.one` | Select a section file. Imported pages can contain editable ink, images, text, and embedded files. Save a native copy to retain the imported content. |
| **OneNote** `.onetoc2` | Open the notebook index with its sibling section files in place. Use **Pages** to navigate the imported page order and save embedded attachments. |
| **OneNote** `.onepkg` | Open the packaged notebook directly. Check the imported pages before saving. One older test package loaded its readable pages but reported unexpected end of file for “Aviation Pilot Training.” |
| **DOCX, ODT, HTML/HTM** | Choose the source through Open or Import File. Install Python 3 first. The importer extracts editable text. Save to `.rnote` to continue editing in Shaypr. |
| **Markdown and plain text** | Open or import `.md`, `.markdown`, or `.txt`. Markdown syntax appears as editable source text. Use Typewriter to edit the imported text and save a native copy. |
| **Images** | Open or import SVG, PNG, or JPEG. Use Selector to resize and position the image on the canvas. Use regular image import for an existing image and Scan Document Photo when perspective needs correction. |
| **Xournal++** `.xopp` | Choose the file and set import DPI. Use native Save As after checking the pages. For Xournal++ files with referenced PDF backgrounds, keep the original PDF with the files you share. |
| **PDF** | Unlock the file if prompted. Choose the page range, layout, and **Vector** or **Bitmap**. Bitmap scale controls resolution. On an untouched canvas, **Adjust Document** starts enabled. Leave it on for one sheet per PDF page in a vertical layout. Turn it off to set the width as a percentage of your current paper and insert movable pages. **Book — Facing Pages** places pairs on an infinite canvas. Select **Import**, annotate, then save a native copy. |

![Main menu in Shaypr](docs/screenshots/main-menu.png)

*Use the main menu to open, import, or save a notebook.*

### Recover an unsaved notebook

While an untitled tab has changes, Shaypr writes a private local recovery copy about every five seconds. It skips unchanged drafts. If the app stops unexpectedly, reopen Shaypr to see a timestamp and preview for each draft, newest first.

![Shaypr offering a local draft with Restore, Discard and Later](docs/screenshots/recover-draft.png)

- **Restore** opens the draft in an unsaved tab. Use **Save As** to choose a name and folder.
- **Later** keeps the copy and asks again on the next launch.
- **Discard** permanently deletes that draft’s recovery copy.

A successful save or a deliberate discard removes the copy. Very recent edits can be lost before the next checkpoint. Keep saving your work normally. Linux stores these files under `$XDG_STATE_HOME/io.github.alon3wolfus.Shaypr/drafts` (usually `~/.local/state/io.github.alon3wolfus.Shaypr/drafts`). Files are private to your account and unencrypted.

### Import documents and PDFs

![Document import in Shaypr](docs/screenshots/document-import.png)

*After opening a DOCX file, edit the imported text with Typewriter and save a native copy.*

![Pdf import in Shaypr](docs/screenshots/pdf-import.png)

*Choose the page range, layout, width, and rendering type before importing a PDF.*

![Pdf export result in Shaypr](docs/screenshots/pdf-export-result.png)

*The imported facing pages show annotations on both pages.*

### Export and print

Open **Main Menu → Export…**. Choose where to save and inspect the preview and options before confirming.

Each export starts in the last local folder where you successfully exported a file, even after changing notebooks or restarting Shaypr. Use the folder button to change it. If the folder has moved or is no longer writable, Shaypr tries the notebook’s folder, then the workspace. Cancelling or failing an export keeps the previous choice. **Save As** for native notebooks keeps its own location.

![Markdown export starting in Field handouts #2 after reopening Shaypr](docs/screenshots/export-folder.png)

*The previous export, Alder Pond.md, is already in this folder. Confirm the new filename and choose Save to export the typed text from Pond observations.*

| Command | Result |
| --- | --- |
| **Export Document** | One SVG, PDF, or Xournal++ (`.xopp`) file. Fixed-size PDF pages use the configured physical paper size and include blank sheets. Choose page order when relevant. For editable handwriting interchange choose Xopp. Keep any referenced PDF background available when sharing. |
| **Export Document Pages** | A folder of individually named SVG, PNG, JPEG, or single-page PDF files. Set the folder and filename stem, then choose page order, bitmap scale, or JPEG quality where applicable. |
| **Export Selection** | An SVG, PNG, or JPEG containing the selected objects. Select content first, then set background, pattern, printing optimization, and the applicable bitmap/JPEG options. |
| **Export Typed Text as Markdown…** | A Markdown file of the typed text, including folded bodies. Use the graphical export options for ink and images. |
| **Export Annotations onto Original PDF…** | A new PDF with ink layered over the matching source pages. First import all pages of an unrotated, unencrypted PDF with this build. Annotate, save the notebook, choose the command, select the same source PDF, and name the output. Use a PDF viewer to verify both annotations and original selectable text or OCR. |

Document, page, and selection export offer **With Background**, **With Pattern**, and **Optimize for Printing**. **Print** (**Ctrl+P**) opens the system print dialog. See the Xournal++ references for format and PDF-background details. [Xournal++ file format](https://github.com/xournalpp/xournalpp#file-format) · [Xournal++ PDF workflow](https://xournalpp.github.io/guide/pdfs/)

![Export document in Shaypr](docs/screenshots/export-document.png)

*Choose a document format, review the pages, then set the output file and export.*

![Export pages in Shaypr](docs/screenshots/export-pages.png)

*Choose the per-page format, output folder, and filename stem.*

![Export selection in Shaypr](docs/screenshots/export-selection.png)

*Select the content first, then preview the exported image and set its format and margin.*

![Markdown export in Shaypr](docs/screenshots/markdown-export.png)

*Choose a destination for the typed-text Markdown export.*

![Pdf original export in Shaypr](docs/screenshots/pdf-original-export.png)

*Choose the same original PDF used for import to preserve its text and apply the ink.*

## Use the command line

Use `shaypr-cli` from your installation’s `bin` directory. If that directory is outside your `PATH`, use `~/.local/bin/shaypr-cli` with the default install. For a Cargo workspace build, use `target/debug/rnote-cli`. Run `--help` after any command to see its options. Use new filenames for creation and import.

```bash
shaypr-cli create blank.rnote
shaypr-cli import --input-file lecture.xopp lecture.rnote
shaypr-cli test blank.rnote lecture.rnote journal.rnote
shaypr-cli thumbnail --size 180 journal.rnote cover.png
```

The first two commands create native notes. The CLI importer accepts Xournal++ files and supports `--xopp-dpi`. Use the desktop app for the other import formats. The last two commands check native files and render a PNG preview of a saved notebook.

For a notebook called `journal.rnote` with ink in its upper-left corner, try the following exports.

```bash
mkdir -p pages
shaypr-cli export doc -o journal.pdf journal.rnote
shaypr-cli export doc-pages --output-dir pages --export-format png journal.rnote
shaypr-cli export selection -o all.svg journal.rnote all
shaypr-cli export selection -o area.png journal.rnote rect 0 0 500 500
```

These produce a whole PDF, one PNG per page, an SVG of all strokes, and an image of selected strokes in a rectangle. The four numbers give the left edge, top edge, width, and height in document coordinates. Use `--output-format` for batch document or selection exports and `--on-conflict skip`, `suffix`, or `overwrite` to control existing outputs. Use `--no-background`, `--no-pattern`, or `--optimize-printing` as needed.

## Settings and shortcuts

Open **Settings** from the main menu or the library. **General** controls autosave and its interval, scrollbars, e-paper mode, inertial touch scrolling, regular cursor, drawing cursor visibility, and drawing cursor shape. **Page Format** and **Document** configure the paper. **Button Shortcuts** assigns tool actions to the two stylus buttons, mouse secondary button, touch two-finger long press, Ctrl+Space, and four drawing-pad buttons. Choose a tool and the available switching behavior for the input you want to map.

Use the main menu’s sidebar controls to put the notebook browser on the left or right. The side selection also changes handedness for automatic dock placement. Use **Color Scheme** in the main menu to follow system colors or choose light or dark. Open the canvas menu for grid position snapping, **Respect Borders When Pasting**, input toggles, page controls, and **Clear Document**. Use clipboard **Copy**, **Cut**, and **Paste** from the main menu, the context menu, or the usual shortcuts. The main menu also offers **New Window**, **New Notebook…**, **About Shaypr**, **Donate to Rnote**, and the developer menu, whose visual debugging and engine state/config exports support troubleshooting.

![Settings general in Shaypr](docs/screenshots/settings-general.png)

*Open General for autosave, scrolling, e-paper, and cursor controls.*

![Settings button shortcuts in Shaypr](docs/screenshots/settings-button-shortcuts.png)

*Open Button Shortcuts to assign a tool and switching behavior to an input.*

Open **Keyboard Shortcuts** in the main menu or press **Ctrl+?** for the full list in the running app.

| Task | Shortcut |
| --- | --- |
| Library / Quick Note / focus library search | Ctrl+Shift+L / Ctrl+Shift+N / Ctrl+F |
| Open / Import / Save / Save As / Print | Ctrl+O / Ctrl+Shift+I / Ctrl+S / Ctrl+Shift+S / Ctrl+P |
| New notebook / Close tab / Tab Overview | Ctrl+T / Ctrl+W / Ctrl+Shift+O |
| Undo / Redo | Ctrl+Z / Ctrl+Shift+Z |
| Copy / Cut / Paste | Ctrl+C / Ctrl+X / Ctrl+V |
| Bold / Italic / Underline | Ctrl+B / Ctrl+I / Ctrl+U |
| Clear Document with confirmation | Ctrl+L |
| Brush / Shaper / Typewriter / Eraser / Selector / Tools | Ctrl+1 through Ctrl+6 |
| Add page / Remove last page / Snap Positions | Ctrl+Shift+A / Ctrl+Shift+R / Ctrl+Shift+P |
| Zoom in / out / reset | Ctrl++ / Ctrl+− / Ctrl+0 |
| Canvas menu / main menu / fullscreen | F9 / F10 / F11 |
| New window / Quit | Ctrl+N / Ctrl+Q |

![Shortcuts in Shaypr](docs/screenshots/shortcuts.png)

*Open Keyboard Shortcuts and scroll or search for a command.*

## Verification and credits

Use the [feature acceptance checklist](test.md) for a full test pass.

[Software checks on 8 December 2026](tests.md#software-checks-on-8-december-2026) record the workspace tests, 180-pixel thumbnail timings, native save/reopen, real OneNote cases, and document import checks. The screenshots use synthetic local notes. Refer to the recorded checks for OneNote import results. The [12 December software checks](tests.md#software-checks-on-12-december-2026) cover page creation, desktop workflows, and exports. The [13 December checks](tests.md#software-checks-on-13-december-2026) cover close-touch navigation, shape fitting and virtual audio. See the [device checklist](tests.md#device-checks) for Latitude results and the new gesture, shape and microphone checks.

Shaypr builds on [Rnote](https://github.com/flxzt/rnote) by Felix Zwettler and its contributors. See [upstream credits](UPSTREAM.md), [authors](AUTHORS), [license](LICENSE), and the [Shaypr icon rationale](design/icons/README.md).
