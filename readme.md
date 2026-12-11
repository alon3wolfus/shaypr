# Shaypr

Shaypr is a Linux notebook for handwriting, sketching, typing, and annotating documents. Keep editable notebooks as `.rnote` files and browse them in the local Notebook Library.

- [Install and launch](#install-and-launch)
- [Set up your writing hand](#set-up-your-writing-hand)
- [Create a notebook and choose a layout](#create-a-notebook-and-choose-a-layout)
- [Write and draw](#write-and-draw)
- [Find notebooks and move between pages](#find-notebooks-and-move-between-pages)
- [Link files, record audio, and scan photos](#link-files-record-audio-and-scan-photos)
- [Open, import, save, and export](#open-import-save-and-export)
- [Settings and shortcuts](#settings-and-shortcuts)

## Install and launch

Install the native build prerequisites in [BUILDING.md](BUILDING.md), including Rust, Meson, GTK 4, libadwaita, and the distribution-specific development packages. Install Python 3 for editable DOCX, ODT, and HTML import. Audio recording uses FFmpeg with PulseAudio or a compatible PipeWire Pulse server.

```bash
git clone https://github.com/alon3wolfus/shaypr.git
cd shaypr
./install.sh
```

Run the installer as your desktop user. It places `shaypr` in `~/.local/bin` and installs the icon, settings schema, and desktop entry under the XDG data directory. Look for **Shaypr** in your Linux app menu or run `rofi -show drun` and type **Shaypr**. From a terminal use `~/.local/bin/shaypr`, optionally followed by a file path. The desktop entry also advertises supported file types for the file manager’s **Open With** menu and offers **New Window** where the launcher exposes desktop actions. With `./install.sh /absolute/prefix`, add that prefix’s `share` directory to `XDG_DATA_DIRS` for launcher discovery.

To update, quit Shaypr and rerun `./install.sh` from the updated checkout with the same prefix. The first run with the caching installer populates the build cache. Later runs reuse compiled dependencies. See [BUILDING.md](BUILDING.md#install-shaypr-on-linux) for the cache location and clean-build instructions.

On Arch, run `makepkg -si` from the checkout root using the included [PKGBUILD](PKGBUILD). To build first and install later, run `makepkg`, then install the resulting archive. Use the exact filename reported by the build.

```bash
sudo pacman -U ./shaypr-0.14.2-2-x86_64.pkg.tar.zst
```

The checkout recipe builds your current sources. The public release page showed no releases and the AUR returned no `shaypr` entry when checked on 9 December 2026. A hosted signed pacman repository could not be verified. [GitHub releases](https://github.com/alon3wolfus/shaypr/releases) · [AUR package lookup](https://aur.archlinux.org/rpc/v5/info/shaypr)

## Set up your writing hand

1. On first launch, enter an optional name, choose a save folder and accent, and select **Left-handed** or **Right-handed**. The folder becomes the default destination for new notebooks. **Open Existing Notebook…** lets you start from a saved file. **Skip setup** takes you to the notebook library.
2. Choose **Continue to Calibration**. Write in the faint area with your finger or passive stylus, then separately rest, move, and lift your palm as you would while writing. Watch the palm-placement count. **Back** returns to the setup choices.
3. Choose **Start simple** or **Start advanced**. Switch between **Simple** and **Advanced** later from the writing desk. To redo calibration, open the canvas menu with **F9** and choose **Calibrate Touch Writing…**. **Move Writing Area with Next Touch** lets you move the target area.

![Setup in Shaypr](docs/screenshots/setup.png)

*On first launch, set the optional preferences, then continue to calibration or open an existing notebook.*

![Calibration in Shaypr](docs/screenshots/calibration.png)

*Write in the shaded area and move your resting palm. The placement count updates when the app detects a separate contact.*

## Create a notebook and choose a layout

In the library, choose **New Notebook**. From the editor, choose **New Notebook…** in the main menu or press **Ctrl+T**. **Quick Note** (**Ctrl+Shift+N**) and **New Tab** in Tab Overview also open the chooser. Choose a layout and select **Create Notebook**. Use **Save** to name the new draft.

| Layout | How it behaves |
| --- | --- |
| **A4 pages** | Starts with a plain A4 portrait sheet. Add separate sheets for handwriting, printing, and PDF export. |
| **Vertical scroll** | Gives you one fixed-width surface that grows down as you write. |
| **Semi-infinite** | Starts at the top left and expands right and down. |
| **Infinite canvas** | Expands in every direction for freeform notes, sketches, and maps. |

![New notebook layout in Shaypr](docs/screenshots/new-notebook-layout.png)

*Open New Notebook from the library and compare the four illustrated layouts.*

## Write and draw

The top bar returns to the library, toggles the sidebar, exposes attachments for the current notebook, and saves it. Use **Write** to ink and **Navigate** to move around with touch. The canvas menu (**F9**) has independent controls for **Draw With Touch Input**, **Allow Multitouch**, **Block Pinch to Zoom**, and **Pen Sounds**. Try panning and pinching in Navigate with the relevant gesture settings enabled.

In **Simple**, choose **Pen**, **Marker** (highlighter), or **Erase**. Use the six quick color swatches for ink. Open **Size** and pick a preset for the active tool. In the canvas menu, choose **Pen Dock Position** to use **Opposite Writing Hand** (automatic placement), **Bottom Center**, **Top Left**, or **Top Right**. **Palette** shows or hides the dock. Use **Undo** and **Redo**, or **Ctrl+Z** and **Ctrl+Shift+Z**, to step through edits.

![Simple desk in Shaypr](docs/screenshots/simple-desk.png)

*In Simple mode, open Size to show presets for the selected tool.*

![Canvas menu in Shaypr](docs/screenshots/canvas-menu.png)

*Open Page and view or press F9 for touch options, pen dock placement, and paper shortcuts.*

In **Advanced**, choose a tool and explicitly open **Options**. Use the stroke and fill color controls where available, and the width control for the active drawing style.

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

For freehand shape snapping, turn on **Hold to Snap Shapes** in the canvas menu. Draw a line, circle, oval, rectangle, triangle, or arrow with the pen, then pause with the tip still down. Adjust the preview before lifting to commit it. Close rectangles and triangles near the start. For an arrow, trace the shaft and both sides of the head in one stroke. Use Undo if the result needs replacing.

### Format text, add checklists, and lay out tables

With **Typewriter** active, select text and choose **Text → Title**, **Heading**, or **Body**. Use the formatting buttons for bold, italic, underline, strikethrough, and left, center, right, or fill alignment. Ctrl+B, Ctrl+I, and Ctrl+U apply the corresponding emphasis.

- At the beginning of a line, choose **Text → Insert Checklist Box**. Put the cursor on that line and choose **Toggle Current Checklist Item** to change its state.
- To fold a section, keep its heading on the first line of one text block and its body on subsequent lines. Choose **Fold or Unfold Text Below First Line**. Repeat to restore the stored body. Markdown export includes the folded text.
- Choose **Text → Insert Table…**. Type one row per line and separate cells with tabs, or paste a spreadsheet range. Leave the field blank for a 2 × 2 grid. The dialog accepts up to 12 rows, 12 columns, and 120 characters per cell. Choose **Insert Table**. Click a cell with Typewriter to edit its text. Save the notebook to retain the table and formatting.

![Text menu in Shaypr](docs/screenshots/text-menu.png)

*In Typewriter Options, open Text for presets, checklists, folding, and tables.*

![Insert table in Shaypr](docs/screenshots/insert-table.png)

*In Insert Table, enter one line per row and separate cells with tabs.*

## Find notebooks and move between pages

Open **Notebook Library** from the editor or press **Ctrl+Shift+L**. **Return to Editor** resumes the desk. **New Notebook** opens the layout chooser. **Open File…** opens an existing document from the library.

Use **Choose Library Folder…** from the folder menu to set the starting directory. Click a folder card to descend and **Up One Folder** to ascend. The folder menu also has **Refresh Folder**, **Go to Library Root**, and **Copy Folder Path**. Cards show titles, modification dates, and previews of saved ink or typed text. The current notebook is marked. To pin a note, select it in the editor’s workspace browser and use **Pin or unpin selected note**. Back in the library, use **Pinned** and **Recent** in the left rail to narrow the view. Open a card to work on the original notebook.

![Library in Shaypr](docs/screenshots/library.png)

*Open the library for sample notebook cards with previews, tags, and a New Notebook button.*

![Library ink in Shaypr](docs/screenshots/library-ink.png)

*Click a notebook card to reopen the original file with its editable ink.*

![Library folders in Shaypr](docs/screenshots/library-folders.png)

*Open the folder menu beside the current path for library root and refresh commands.*

Enter comma-separated tags in a notebook card’s tag field and press Enter to save. Clear the field and press Enter to remove them. Press **Ctrl+F** to focus **Filter notebooks**, Enter to open the first match, and Escape to clear. Search is case-insensitive. Space-separated terms combine and all must match.

| Search | Matches |
| --- | --- |
| `field` | A notebook title or typed text match in the library view |
| `field #school text:coast` | A general match for “field,” the school tag, and “coast” in the notebook’s typed text |
| `is:pinned`, `is:recent` | Pinned and recently opened notes |
| `on:2026-12-08`, `after:2026-12-01`, `before:2026-12-09` | File modification dates, with exclusive before and after bounds |
| `has:photo`, `has:vector` | Notes containing bitmap or vector image content |
| `has:pdf`, `has:audio`, `has:web` | Notes with the corresponding links |

Use **Filters** to add or remove common terms. Enter a query and choose **Save Search**, select it again from the saved-search list, or choose **Remove Saved Search**. In the editor workspace browser, search a term in **Search notes and PDFs** and open the PDF result to jump to the matching page of a selectable-text PDF.

![Library filters in Shaypr](docs/screenshots/library-filters.png)

*Use Filters to add or remove a common search term.*

![Library search in Shaypr](docs/screenshots/library-search.png)

*Choose Save Search to keep a combined query, then select it again from Saved Searches.*

### Tabs, sidebar, and pages

Use **Ctrl+T** to create a notebook in a new tab and **Ctrl+W** to close the active one. Open **Tab Overview** with **Ctrl+Shift+O** to find and switch between open notebooks. Rearrange tabs by dragging them or by using their context menu. Save or discard changes when prompted on close, or cancel to keep editing.

The editor’s collapsible sidebar includes the workspace file browser. Add a workspace for a folder, set its name, icon, and color, and reorder or switch workspace shortcuts, and use the workspace and file menus to open a folder in the file manager, create a folder, open files with the system default app, rename, duplicate, or move files to Trash. Removing a workspace shortcut leaves its files on disk. Choose **Title**, **Recently edited**, or **Recently created** in **Sort notes**. Use **Recent Notes** to reopen a recently used file and **Search notes and PDFs** for workspace search.

Use **Pages** in the bottom bar or the page rail beside the canvas to jump to a page. Imported page titles appear here, with a save button for embedded OneNote files below their page. In **Fixed Size**, use **Add Page** under the page list or press **Ctrl+Shift+A** to append a sheet and jump to it. **Add Page** in a growing layout explains how to switch to separate pages. Use **Remove Page** in the canvas menu to remove the last fixed-size page. Use **Resize Document to Fit Content** where available. **Return to Origin Page** returns to the start of the canvas. The bottom bar has **Zoom Out**, **Zoom In**, **Fit Width**, and **Toggle Focus Mode**. Reset zoom in the canvas menu or with **Ctrl+0**. With a mouse, hold Alt and drag to pan, use Ctrl+scroll to zoom, or hold Alt+Shift and drag to zoom.

![Tab overview in Shaypr](docs/screenshots/tab-overview.png)

*With two notebooks open, press Ctrl+Shift+O to choose a tab by its preview.*

![Overview layout picker in Shaypr](docs/screenshots/overview-layout-picker.png)

*Choose New Tab from Tab Overview to open the same layout chooser.*

![Sidebar pages in Shaypr](docs/screenshots/sidebar-pages.png)

*Open the sidebar for the workspace browser, the page list, and Add Page.*

![Pages in Shaypr](docs/screenshots/pages.png)

*Open Pages from the bottom bar to jump to an existing page or append a sheet.*

![Growing layout pages in Shaypr](docs/screenshots/growing-layout-pages.png)

*In a growing layout, Add Page shows where to set Fixed Size.*

### Choose paper and layout

Use **Plain Paper**, **Ruled Paper**, or **Switch Portrait / Landscape** in the canvas menu for quick changes. Plain and ruled paper preserve the current document layout. In **Settings → Page Format**, pick A6–A2, US letter, US legal, or Custom. Set orientation, dimensions, units, and DPI, then select **Apply** or **Revert**. Use the preset buttons to store or restore your preferred page format.

In **Settings → Document**, choose **Fixed Size** for discrete pages, **Continuous Vertical** for a growing vertical strip, **Semi Infinite** for expansion to the right and down, or **Infinite** for expansion in every direction. Set paper color, border visibility and color, pattern color and spacing, and an origin indicator. Patterns include None, Lines, Grid, Dots, Isometric Grid, and Isometric Dots. Invert paper and pattern brightness or save and restore a document preset. For facing-page PDF spreads, choose **Book — Facing Pages** during PDF import.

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

Choose **Record Audio…**, name the new WAV file, and record from the system’s default input. Choose **Stop and Save** or close the recorder window to finish. Open the recording from **Links & Files** to play it. Check that FFmpeg and a working default audio input are available if recording fails.

From the editor’s main menu, choose **Scan Document Photo…** and open a photo of a document. Mark top-left, top-right, bottom-right, and bottom-left, in order. Use **Reset Corners** to recover from crossed or misplaced corners. Choose **Insert Scan** to put a perspective-corrected rectangular image into the notebook. Undo removes the insertion.

![Audio save in Shaypr](docs/screenshots/audio-save.png)

*Choose Record Audio and name the WAV file before capture starts.*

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
| **PDF** | Choose the page range, layout, page width, and Vector or Bitmap in the import dialog. Use bitmap scale factor to control resolution. Enable Adjust Document to adapt the layout to the PDF. Enter the password if prompted. Annotate the imported pages with the writing tools and save a native copy. |

![Main menu in Shaypr](docs/screenshots/main-menu.png)

*Use the main menu to open, import, or save a notebook.*

![Document import in Shaypr](docs/screenshots/document-import.png)

*After opening a DOCX file, edit the imported text with Typewriter and save a native copy.*

![Pdf import in Shaypr](docs/screenshots/pdf-import.png)

*Choose the page range, layout, width, and rendering type before importing a PDF.*

![Pdf export result in Shaypr](docs/screenshots/pdf-export-result.png)

*The imported facing pages show annotations on both pages.*

Open **Main Menu → Export…**. Choose where to save and inspect the preview and options before confirming.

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

## Settings and shortcuts

Open **Settings** from the main menu or the library. **General** controls autosave and its interval, scrollbars, e-paper mode, inertial touch scrolling, regular cursor, drawing cursor visibility, and drawing cursor shape. **Page Format** and **Document** configure the paper. **Button Shortcuts** assigns tool actions to the two stylus buttons, mouse secondary button, touch two-finger long press, Ctrl+Space, and four drawing-pad buttons. Choose a tool and the available switching behavior for the input you want to map.

Use the main menu’s sidebar controls to put the notebook browser on the left or right. The side selection also changes handedness for automatic dock placement. Use **Color Scheme** in the main menu to follow system colors or choose light or dark. Open the canvas menu for grid position snapping, **Respect Borders When Pasting**, input toggles, page controls, and **Clear Document**. Use clipboard **Copy**, **Cut**, and **Paste** from the main menu, the context menu, or the usual shortcuts. The main menu also offers **New Window**, **New Notebook…**, **About Rnote**, **Donate**, and the developer menu, whose visual debugging and engine state/config exports support troubleshooting.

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
| Brush / Shaper / Typewriter / Eraser / Selector / Tools | Ctrl+1 through Ctrl+6 |
| Add page / Remove page / Snap Positions | Ctrl+Shift+A / Ctrl+Shift+R / Ctrl+Shift+P |
| Zoom in / out / reset | Ctrl++ / Ctrl+− / Ctrl+0 |
| Canvas menu / main menu / fullscreen | F9 / F10 / F11 |
| New window / Quit | Ctrl+N / Ctrl+Q |

![Shortcuts in Shaypr](docs/screenshots/shortcuts.png)

*Open Keyboard Shortcuts and scroll or search for a command.*

## Verification and credits

[Software checks on 8 December 2026](tests.md#software-checks-on-8-december-2026) record the workspace tests, 180-pixel thumbnail timings, native save/reopen, real OneNote cases, and document import checks. The screenshots use synthetic local notes. Refer to the recorded checks for OneNote import results. The [11 December software checks](tests.md#software-checks-on-11-december-2026) cover the current workspace and installer configuration. Physical palm calibration and rejection, multitouch and edge handling, hold-to-snap, and live microphone capture remain in the [device checklist](tests.md#device-checks).

Shaypr builds on [Rnote](https://github.com/flxzt/rnote) by Felix Zwettler and its contributors. See [upstream credits](UPSTREAM.md), [authors](AUTHORS), [license](LICENSE), and the [Shaypr icon rationale](design/icons/README.md).
