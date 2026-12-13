# Shaypr feature acceptance tests

Use a disposable library with two notebooks, a nested folder, a photo, a selectable-text PDF, and sample import files. Keep originals for comparison. Run the desktop checks from the app-menu installation, then record the revision, layout, display size, and failing step. An unchecked box means the workflow is available for a future full pass. The [hands-on test log](tests.md) has prior results, device procedures, and known sample limitations.

## Install, start, and create

- [ ] Install with `./install.sh`, launch from the app menu and rofi drun, save a note, and update in place. Verify the same note, settings and launcher survive, and the second build reuses dependencies.
- [ ] With a disposable prefix, time an initial build, a repeat install, and an install from a second copy of the same checkout. Expect no Rust recompilation for unchanged sources. Edit a UI label in the copy and confirm only the UI recompiles. Check both binaries, the desktop entry, fonts, sounds, settings, and a PDF export. Try a path with spaces and a separate XDG data directory.
- [ ] On Arch, build and install with `makepkg -si`, then install a built archive with `pacman -U`. Open a native note from the file manager. Check desktop icon and MIME integration.
- [ ] With fresh profiles try Skip, Open Existing Notebook, and full setup. Change name, accent, save folder and hand. Try Back in calibration and finish in both Simple and Advanced.
- [ ] From the library, main menu, Quick Note, and Tab Overview, create a notebook. Verify the illustrated chooser, cancel without creating a tab, then accept each layout. Use the arrow keys to change the selected card, press Enter, save and reopen. Confirm the layout matches the selected card. Open two notes and confirm Quick Note preserves both.
- [ ] Save a custom landscape grid from Settings → Document → Save as Template. Try an empty name, cancel and confirm a replacement, then restart. Pick it from My Templates among other presets. Compare size, DPI, orientation, layout and grid spacing. Expect a blank notebook. Cancel a deletion, delete the last template and verify existing notebooks are unchanged.
- [ ] In a disposable profile, write in two untitled tabs and wait for a checkpoint. Simulate an abrupt exit of only that test instance. Check the preview, choose Later for one and Restore for the other. Save the restored note with a new name and verify the saved original is unchanged. Restart and discard the remaining draft. Verify no prompt follows a normal save or intentional discard.

## Pages, paper, and view

- [ ] For A4 pages, Vertical scroll, Semi-infinite, and Infinite canvas, open the sidebar and press **Add Page** directly below Page 1 twice. Verify Page 2 and Page 3 appear immediately, the canvas jumps to each, and the layout stays selected. Write distinct marks on each page.
- [ ] Repeat with the bottom Pages popover, the toolbar icon, canvas menu and Ctrl+Shift+A. Test a narrow window and a long page list. Save, quit, reopen, jump to each page and check both blank sheets and marks.
- [ ] In a three-sheet fixed-size note with ink, an imported title and an embedded file, open **⋮** beside a sheet. Duplicate it, move up and down, move directly to page 3, delete a middle page and Undo/Redo. Check the bottom Pages menu, save and reopen. Confirm the final sheet cannot be removed and moving a copy leaves the original independent.
- [ ] In fixed size remove the last page and attempt removal at one page. Use Resize Document to Fit Content with trailing blank sheets after a title-only or attachment-only page. Confirm the populated sheets remain. Undo and redo the trim. Try Return to Origin, Fit Width, zoom in/out/reset, mouse panning, focus, and fullscreen. Verify page navigation after zooming and switching tabs.
- [ ] Change format, units, DPI, portrait/landscape, borders, paper color, ruling, pattern and spacing. Apply, save, reopen and compare the PDF. In growing layouts draw beyond the initial sheet in supported directions.
- [ ] Use **Save as Preset** in both Page Format and Document. Change the orientation, border and origin indicators, paper pattern and layout. Try **Revert** before applying. Use **Restore From Preset** and check the previous values. Switch layouts and confirm added blanks remain after reopen. Write on sheet 15 of an A4 note, rotate to landscape, save and reopen, then rotate back. Expect 15 portrait sheets with the last note intact. Repeat after adding a blank landscape sheet and check that the new sheet survives.
- [ ] Open two tabs, reorder, use Tab Overview to switch and close. Open a second window. For unsaved work exercise Cancel, Save, Discard, and repeated close requests using scratch notes.

## Ink, shapes, text, and selection

- [ ] Switch Write/Navigate and Simple/Advanced. Use Pen, Marker, Erase, all size presets and six colors. Hide/show Palette and test each dock position with both hands. Check keyboard and pointer reachability in narrow and wide windows. Use both top dock positions in Advanced, open Options, and confirm the color strip leaves every tool accessible.
- [ ] Open **Brush → Options** and draw Marker, Solid and Textured strokes. Vary width, colors, path modeling, pressure response, density and dot distribution. Compare the actual strokes and Undo/Redo.
- [ ] Open **Shaper → Options** and draw lines, arrows, rectangles, grids, coordinate systems, ellipses with and without foci, Béziers, polylines and polygons. Check Smooth/Rough, highlight, opacity, caps, dashes, rough fill, hachure and aspect constraints, including Ctrl.
- [ ] With **Typewriter**, create and edit separate text blocks. Change font, size, color, alignment, emoji, bold, italic, underline and strikethrough. Reset attributes. Try Title, Heading and Body on selections and verify after reopen.
- [ ] Insert a checklist box before clicking on the canvas and type a task. Check it appears on the first sheet. Click a blank area and insert another item. Check the items do not overlap, no extra sheet appears and toggling affects only the current line. Fold/unfold multiline text and export folded text to Markdown. Insert a default 2 × 2 table and pasted tab-separated cells, edit one cell and undo. Reopen and compare text and formatting.
- [ ] With **Eraser**, trash whole strokes, split a stroke in the middle, change width, undo and redo. Verify nearby strokes remain.
- [ ] With **Selector**, use rectangle, polygon, single object and intersecting path. Move, resize, rotate and lock aspect. Select/deselect all, duplicate, invert brightness, delete and change stacking order. Verify overlaps and Undo.
- [ ] In **Tools**, insert vertical space with/without page constraints, Move View, Zoom and Laser. Verify content placement after reopening and that the laser is temporary.
- [ ] Copy, cut and paste text, strokes and images via shortcuts and context menu. Test Respect Borders When Pasting and Snap Positions. Clear a scratch document and try canceling the confirmation first.
- [ ] Run **Calibrate Touch Writing…** again from the canvas menu. Choose **Move Writing Area with Next Touch** and reposition the area. Test writing inside and outside the new boundary.
- [ ] In Write, pan and pinch with two close fingers. Check the header switches to Navigate. Lift one finger and keep panning without ink. Lift both, touch again within a second and keep moving for two seconds. Check Write returns 1.2 seconds after the final lift, then draw. Confirm that manually selected Navigate stays on. Try with pinch blocked and with the second finger arriving after a stroke begins.
- [ ] With Hold to Snap Shapes on, draw a square, triangle, circle and oval. Check every edge in the preview, after lifting, after reopening and in a PNG export. Draw a shaft and lift, then draw and hold a V near the end. Try both ends, Undo, a single stroke starting with the head, and a single stroke starting with the shaft. An isolated V should stay freehand. Drag the new selection, resize and rotate it, and tap away. Confirm the previous tool returns without leaving ink. Check that both parts of the arrow move together and that ordinary handwriting remains unselected.
- [ ] Check Hold to Snap Shapes, palm calibration, passive stylus, pressure, two-contact gestures and touch interaction on physical devices using the [device checks](tests.md#device-checks).

## Library, links, and media

- [ ] Choose a library root, navigate nested folders, go up, refresh, return to root, copy folder path, switch sort order, and open a card. Verify modified date, current-note marker, typed preview and saved handwriting preview.
- [ ] Select a notebook in the sidebar and toggle its pin. Check it appears in Pinned and survives closing and reopening the app. Unpin the same note.
- [ ] Open Recent, enter and remove tags, and restart. Search title, plain text, `text:`, `#tag`, `is:pinned`, `is:recent`, `on:`, `before:`, `after:`, and each `has:` filter (photo/vector/pdf/audio/web). Combine terms, use Filters, save/reuse/delete a search, and verify an empty result. Try Enter and Escape in search.
- [ ] Choose Add Workspace and cancel without creating a shortcut. Repeat, choose a scratch folder and apply. Rename, reorder and change its icon or color. Cancel removal, then confirm removal and check the original folder and files still exist.
- [ ] From the workspace browser search for text on a later PDF page and open that match. Use keyboard library navigation and return to the same editor tab.
- [ ] On a saved notebook link another note, local file, image, PDF and web URL. Inspect previews, open each target, reject malformed URLs, and insert eligible previews on the page. Move previews, reopen, remove links, and check originals. Switch tabs and verify attachment lists are separate. Try the paperclip on an unsaved draft.
- [ ] Record a WAV with the default microphone, stop and save, play back, and try closing the recorder during capture. Check the recorded duration and audible speech.
- [ ] Scan a tilted photo by marking four corners clockwise. Try invalid corners, reset, insert, inspect the corrected rectangle, and Undo.

- [ ] Choose an input, record speech and play it inline. Check pause, seek, volume and popover dismissal. Repeat with muted input and verify that a silent file produces a warning without creating a link.

## Open, save, import, export, and print

- [ ] Use Open, Import, file-manager open and drag/drop with applicable files. Save and Save As, reopen both copies, and check independent edits. Cancel each file chooser and verify the active notebook.
- [ ] Close several unsaved drafts with the same title and choose Save. Check that each gets a unique filename in the default folder and existing files remain unchanged. Make a new edit during a large save, confirm the dirty indicator persists, save again and reopen to see the latest edit.
- [ ] Open .one, .onetoc2 with sibling sections, and .onepkg. Compare page order, titles, ink editability, images and saved attachment bytes after native reopen. Exercise missing siblings and a partly unreadable package.
- [ ] Import DOCX, ODT, HTML/HTM, Markdown and plain text. Edit extracted text and reopen the native copy. Verify Markdown source characters and paragraph order.
- [ ] Import PNG, JPEG, SVG and Xournal++ with chosen DPI. Select and transform imported content, save and reopen. For Xournal++ keep the source PDF available when comparing backgrounds.
- [ ] Import a PDF in vector and bitmap modes. Test ranges, scale, page width, Adjust Document, vertical/sequential/facing pages, and password handling. On a fresh note, check **Adjust Document** defaults on. Test a PDF with pages of different sizes. Check one page per sheet in the vertical layout, annotate each one, save and reopen. Cancel an import and confirm the previous options remain.
- [ ] Export to a folder with spaces and a # in the name. Switch tabs and restart with another notebook. Verify document, pages, selection, Markdown and annotated PDF output use the same folder. Cancel an export and force a failed write. Neither changes the location. Move the folder, check fallback to the notebook folder, and verify native Save As remains independent.
- [ ] Export a whole document as PDF, SVG and Xopp. Check sheet count, order, blanks, A4 dimensions, background, pattern and print optimization. Reimport Xopp and inspect editable content.
- [ ] Export pages as PDF, SVG, PNG and JPEG. Verify filename stem, page count, scale, JPEG quality and one sheet per output. Export a selection as SVG/PNG/JPEG and verify only selected content, margins and transparency.
- [ ] Export typed Markdown including folded text. Export annotations onto the matching original PDF and check alignment, original text selection and search externally. Reject a mismatched original. Open Print, preview or print to a scratch file, and test Cancel.
- [ ] With the CLI installed, create and validate a notebook, import Xopp directly to a fresh .rnote path, render a thumbnail, and export document, pages and selection. Try all strokes and a rectangle. With one page already exported, use `--on-conflict skip` and verify the missing page appears and the first stays unchanged. Repeat with `suffix` and `overwrite` and compare the outputs.

## Preferences, accessibility, and diagnostics

- [ ] In light and dark modes at narrow and wide widths, select Black, Blue, then Blue again. Check the active ring and edge on every quick swatch. Start a stroke outside the dock and continue underneath it. Move the dock and verify the whole stroke, unchanged paper color and legible labels. Test high contrast and Optimize for E-Paper Displays separately. Both should give solid toolbars, including after restart.
- [ ] In **Settings → General**, change autosave and interval, scrollbars, e-paper, inertial scrolling, regular cursor and drawing cursor visibility/shape. Reopen preferences, then wait for an autosave and verify saved edits.
- [ ] Change sidebar side, system/light/dark scheme and accent. Test dock placement, contrast and legibility at normal and narrow window sizes. Toggle pen sounds, Draw With Touch, Allow Multitouch and Block Pinch to Zoom.
- [ ] In **Settings → Button Shortcuts**, assign tools and switching behaviors to mouse secondary, Ctrl+Space, both stylus buttons, two-finger long press and four drawing-pad buttons. Exercise physical controls on the matching hardware.
- [ ] Open Keyboard Shortcuts and exercise documented accelerators, including tool switching, menus, save/import/print, zoom, pages, fullscreen, new window and quit. Check About, Donate target, and developer visual debugging and engine state/config exports on synthetic data.
