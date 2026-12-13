# Shaypr hands-on tests

Use [the full feature checklist](test.md) for repeat testing and the dated software checks below for results.

Use a scratch notebook and a copy of any PDF you annotate. For an input failure, record your writing hand, input device, selected touch mode, and whether the palm or writing tip touched first.

- [x] **First launch.** Try Skip setup and Open Existing Notebook. In a separate fresh profile, set your name, accent, and save folder. Continue to calibration and try Back, then pick Simple or Advanced. Check that the calibration surface has room for your whole hand.
- [ ] **Palette and layout.** Try Auto with both handedness settings. Try Bottom Center and the upper positions. Check reachability and clearance, then try ruled paper, portrait and landscape, sequential pages, and book spreads.
- [ ] **Notebook library.** Open and save a note from a nested folder. Check the Up control, pin ordering, recents, the current-note marker, and the typed preview. Search for words in a typed note.
- [ ] **PDF.** Search for text on a later page of a selectable-text PDF. Check that the opened page matches. Annotate three pages and check that all three show ink in an external PDF viewer.
- [ ] **Visual review.** Check setup and the editor in light and dark mode at your normal display scale. Note any crowded controls or labels you cannot read comfortably.
- [ ] **Notebook tags.** Enter `School, project` on a notebook card and press Enter. Filter by `#school` or by title plus `#project`. Restart, verify the tags persist, then clear them and press Enter.
- [ ] **Handwriting thumbnails.** Save a note containing ink, return to the library, and check the card preview shows the handwriting. Open it and check that it opens the original note.
- [ ] **Quick Note.** From the library and from an existing note with ink, press Ctrl+Shift+N. Choose a layout and create a draft. Return to the existing note and check that its ink is intact.
- [ ] **Saved library searches.** Save a query that combines a title word with `#school`, then try `after:YYYY-MM-DD` or `before:YYYY-MM-DD` using a known modification date. Try `has:photo` with a note containing a PNG and `has:vector` with a note containing an SVG. Restart, choose the saved query, and remove it.
- [ ] **Compact writing controls.** Switch between Simple and Advanced in an open note. In Simple, check that Pen, Marker, Erase, and their sizes are reachable and that the smaller size rail leaves room to write. Check that the selected tool is visible in light and dark mode.
- [ ] **Linked notes.** From note A in the library, open Links & Files and add note B. Restart and follow the link from A to B. Return to A, remove the link, and check that B is still in the library.
- [ ] **Local attachments.** Use Links & Files to add a PNG and a PDF. The PNG should show a thumbnail, and the PDF should show its first page and open in the system viewer. Removing an entry should leave the original file intact.
- [ ] **Web links.** In Links & Files, paste `https://example.com/notes` and press Enter. Reopen the menu and check the displayed host and path. Click it to open your browser. Try a malformed address and check that it is rejected.
- [ ] **Attachments while writing.** Open two saved notes with different attachments. Switch tabs and open the paperclip menu on each. Check that only the current note’s attachments appear. On a fresh draft, check that the menu offers to save it first.
- [ ] **Headings and checklists.** In Advanced mode, choose the Typewriter, type a title, and use the Text menu’s Title and Body presets on different selections. Insert checklist boxes at the start of two lines, place the cursor on one item, and toggle it. Undo, save, and reopen to verify formatting and checklist state.
- [ ] **Document photo scan.** In an open note, choose Scan Document Photo. Open a tilted page image, mark the top-left, top-right, bottom-right, and bottom-left corners, then insert it. Check that the result is rectangular and that Undo removes it. Try crossing the corners and use Reset Corners to recover.
- [ ] **Tables.** In Advanced mode, open Typewriter → Text → Insert Table. Paste a two-column, two-row range from a spreadsheet and insert it. Edit one cell with Typewriter and check that the other cells stay in place. Save and reopen.
- [ ] **Collapsible heading.** Create one typed block with a heading on line one followed by body text. From the Text menu, fold the body, save and reopen, then unfold it. Check that the body and its formatting return and that hidden text still appears in Markdown export.
- [ ] **On-page previews.** Link a photo, a PDF, and a web address to a saved note. Use the plus button next to each attachment in the editor. Check that the image, first PDF page, and web label appear as movable page content. Save and reopen.
- [ ] **Preserve PDF text.** Import every page of a PDF with selectable text, write on several pages, then save and reopen the Shaypr note. Choose Export Annotations onto Original PDF, select the matching original, and save a new PDF. In an external viewer, verify that search and copy still find the original text and that the annotations line up. Try selecting a different source and confirm that export is refused.
- [ ] **Separate PDF pages.** Open a three-page note and choose Export Document Pages → PDF. Check that the selected folder contains three .pdf files and that each opens as a single page.
- [ ] **Rebuilt writing desk.** Check that the top bar holds notebook navigation, title, attachments, and Save. Switch Write/Navigate and Simple/Advanced. These appear in the top bar or on the line below it in a narrow editor. Check that the labelled Simple dock fits and its tools work in each palette position. Open and close the size rail with Size.
- [ ] **Unsaved work on close.** Create a scratch draft, request close twice, and confirm there is one visible prompt. Cancel and check the draft remains open. Request close again and choose Save. Verify the saved draft opens with its changes.
- [ ] **Paper theme.** On a fresh profile, check the Sky blue accent in setup, the library, and the writing desk. Toggle light and dark appearance, then try another accent and verify that existing paper settings still display as saved.
- [ ] **Library keyboard flow.** From the editor, press Ctrl+Shift+L. Press Ctrl+F, type a title, then Enter to open the first match. Try Escape while searching and confirm it clears the query.
- [x] **New Notebook and Add Page.** Open New Notebook from the library and try all four layouts. In A4 pages, append sheets from both the sidebar and bottom Pages menu. Toggle Ruled Paper, save, reopen, and confirm all sheets remain. Export to PDF and check the sheet count and A4 size. Repeat Add Page in Vertical scroll, Semi-infinite, and Infinite canvas. Confirm the new blank sheets appear after reopening, and the chosen layout is preserved.
- [x] **Installer update.** Run the updated installer twice with the same prefix. Confirm it reuses its build directory and the second launch opens the same settings and notebooks. To test without replacing your installed app, use an absolute scratch prefix both times.
- [ ] **Library folders and filters.** Choose a root from the folder menu, open a nested folder, switch to the editor, and return. Use Refresh, Go to Library Root, and Copy Folder Path. Check modification dates and try the Filters menu, `text:word`, and `on:YYYY-MM-DD`.


## Device checks

Run these on the Latitude or on a machine with a configured microphone. Report the app build, display session (Wayland or X11), and device for each failure. For touch failures, report the selected hand, whether the palm or tip landed first, and whether the stroke or canvas moved.

- [x] **Latitude hardware · Palm calibration.** Write with your finger or passive stylus while moving and lifting your palm at least twice. Confirm setup reports a separate contact. Try both handedness settings and check that the faint writing region leaves room for your natural grip.
- [x] **Latitude hardware · Palm during writing.** Write a line, rest and shift your palm, lift your finger, then start a new line promptly. Look for a long straight connector, stray ink, delayed new strokes, or canvas movement.
- [x] **Latitude hardware · Multitouch and edge handling.** Switch between Write and Navigate, try panning and zooming, and verify the multitouch preference. While writing, touch the toolbar with another contact. Cross the page boundary and return. Check for an unintended button press or line connecting across the boundary.
- [ ] **Latitude hardware · Close two-finger navigation in Write.** Place two fingers together within 60% of the calibrated palm gap, drag and pinch. Confirm the header shows Navigate. Lift one finger and keep panning with the other. Lift both and begin a new drag within a second. Keep moving for two seconds, then lift. Check that Write returns 1.2 seconds after the last lift and draw again. Check for stray dots or connectors. Tap Navigate during the delay to return early. Manually select Navigate and verify it stays on. Repeat with pinch blocked, then with a distant palm, with a second contact mid-stroke and with Allow Multitouch enabled.
- [ ] **Latitude hardware · Hold-to-shape.** Draw and hold a slightly uneven line, circle, oval, rectangle, triangle, and arrow. Check that each shape previews before release, responds to adjustment, and can be undone. When you lift, move the selected shape, resize it by a corner, then rotate it with the round handle. Tap outside and check that the pen returns without leaving a dot. Repeat with Shaper and make sure it returns to Shaper. Write a few words to check for accidental snapping.
  - Latitude report before the fix. Circles and ovals sometimes snapped, rectangles lost their bottom edge, and arrows failed to snap. Retest automatic recognition with these strokes.

- [ ] **Local audio.** Save a scratch note, open Links & Files, and choose Record Audio. Save a new WAV, speak for a few seconds, and choose Stop and Save. Reopen Links & Files, play the recording, and verify its sound and duration. Check that playback controls appear in Links & Files. Try a muted microphone, then choose an active input and a new filename. Expect a warning on silence and a playable link for speech.
  - Latitude report before the fix. The saved file was silent and playback opened a separate window. Retest microphone selection, the silence warning and inline playback.
- [ ] **Latitude hardware · Rectangle, triangle, and arrow.** Draw a slightly uneven rectangle and triangle in one stroke each, returning near the start. For an arrow, draw the shaft toward the tip, then the two sides of the head without lifting. Pause at the end of each outline and check that it snaps before lift.

## Software checks on 8 December 2026

- The workspace build and tests passed. The suite exercises ink-preserving thumbnails, touch routing, shape fitting, PDF text and annotated pages, and legacy native-file loading was checked with the CLI.
- Two blank test notebooks rendered 180-pixel previews in about 0.04 seconds each.
- Real OneNote sections retained editable ink, images, attachments, and page titles after native save and reopen. A notebook index and its packaged copy loaded the same ordered pages. An older exported package retained its readable page, images, and attachment. Its Aviation Pilot Training section reported an unexpected end of file.
- DOCX and HTML passed through Open. ODT and Markdown passed through Import. Each saved a new native notebook and reopened with the expected text.
- The five reference layouts were compared with the running GTK app. The live Latitude checks above remain open.

## Software checks on 11 December 2026

- `cargo build --locked --workspace` and `cargo test --locked --workspace` passed. The suite reported 40 passing tests and two intentionally ignored cases. The fixed-size regression test reloads a notebook with blank sheets and checks that separate page PDFs retain the sheet count and A4 dimensions.
- Configured Meson for a Shaypr install at an isolated prefix and checked the Ninja build plan. Synchronizing the unchanged checkout again preserved the generated application configuration. This check stopped before compiling or installing the release build.
- Reviewed the guide against the menu and action names in the checkout. All 47 screenshot files decoded, every screenshot is referenced, and the local links and contents anchors resolve.

## Software checks on 12 December 2026

These checks used temporary profiles, synthetic notebooks and the GTK app in a private desktop session. The [feature checklist](test.md) includes more cases for repeat testing.

- **Automated checks.** The locked workspace build and tests passed with 50 tests passing and two intentionally ignored. New regression cases cover page counts and export after native reopen, changing paper, mixed-size PDFs, text placement and CLI argument handling.
- **Setup and navigation.** Tried Skip, opening an existing notebook, going Back during setup, and starting in Advanced. Opened the layout chooser from the library, a new tab and Quick Note. Cancel returned to the previous view. Using Right Arrow and Enter selected Vertical scroll, which persisted on reopen. Tested two tabs, Tab Overview, Simple and Advanced tools, the four palette positions, focus mode, zoom and Keyboard Shortcuts.
- **Pages.** Used Add Page below the list, the Pages popover, the page-plus icon, F9 and Ctrl+Shift+A. The four layouts kept their mode and added blank sheets after native save and reopen. A 15-page A4 note scrolled to the new entry. Rotating to landscape produced 21 shorter sheets. Returning to portrait restored all 15 sheets with the last entry intact. The regression test also saves and reopens the shorter paper before rotating back. Resize Document to Fit Content trimmed an empty note to one sheet. Checked page jumps and ink placement after zooming.
- **Small windows.** Checked the sidebar at 908 pixels wide and added a sheet from Pages at 640 pixels. At 530 × 460 the page controls, title bar and both Advanced palettes fit. With the tool dock at the top, the color strip stayed at the bottom.
- **Writing and paper.** Drew and erased ink, made a line, typed and formatted a heading, toggled a checklist, folded and expanded text, and inserted a two-by-two table from tab-separated cells. Duplicating selected strokes, undoing and redoing changed the saved objects as expected. Markdown included folded text and the checked item. The first checklist box accepted typing immediately. Two subsequent clicks placed separate blocks on the same sheet. Tried ruled and plain paper and restored a document preset with borders off.
- **Library.** Navigated a subfolder, saved tags and a search, opened a result with Enter and cleared a query with Escape. Pinned and unpinned a notebook in the workspace browser. Canceling Add Workspace left the list unchanged. Applied, edited, reordered and removed a shortcut and verified that the notebook file did not change. A PDF text search opened the match on page 3.
- **Attachments and scanning.** Linked a notebook, photo, PDF and web address, rejected an invalid URL and inserted page previews. Removing a link kept its inserted preview. Crossing two photo corners produced an error. Reset Corners cleared it, a second attempt inserted the corrected image, and Undo removed it. A temporary audio source recorded a three-second, 48 kHz WAV and playback started. This used a generated tone. Live microphone testing is still pending.
- **Saving.** Autosave kept both ink and a blank sheet. Tried Cancel, Save and Discard on closing drafts. Closing two unnamed notes together wrote distinct files to the configured folder without overwriting an existing note. An edit made during a large save kept the notebook marked as changed and persisted on the next save.
- **Import and PDF.** Saved native copies of DOCX, ODT, HTML, HTM, MD, MARKDOWN and TXT examples and validated them with the CLI. Inserted PNG, JPEG and SVG images. Opened a password-protected PDF and imported pages 2–3 as bitmaps. Adjust Document gave a mixed-size PDF one sheet per page. Checked the annotated export visually, extracted the three original titles, and rejected a different source PDF. For real OneNote files, see the [8 December checks](#software-checks-on-8-december-2026).
- **Command line.** Created and checked native notes, imported Xopp to a new path, rendered a 180-pixel preview, exported a document and exported all strokes and a rectangular selection. A two-page sample produced two files each in PDF, SVG, PNG and JPEG. Skip left the existing page intact and wrote the missing one. Suffix and Overwrite produced the expected files.

See [Device checks](#device-checks) for the latest Latitude results.

## Installation checks on 12 December 2026

Used an isolated prefix containing spaces. Measurements include source staging, Meson, Cargo and installation. The first build started with an empty release target and downloaded crate sources already available offline. All builds used the same release optimization, thin LTO and 16 codegen units.

| Install or update | Wall time | Cargo work |
| --- | ---: | --- |
| First build using the previous installer | 386.21 s | 479 compilation messages across 622 build units |
| Previous installer, unchanged checkout | 3.77 s | No crates recompiled |
| Updated installer, different checkout, same destination | 1.99 s | Reused the previous build in place |
| Updated installer, unchanged checkout | 1.40 s | No crates recompiled |
| Changed one UI label in a disposable checkout | 134.48 s | Recompiled only the desktop app |
| Same edit with an already populated incremental cache | 121.38 s | Recompiled only the desktop app |
| Restored the label with the incremental cache | 121.12 s | Recompiled only the desktop app |

- Both installed binaries were byte-identical before and after switching checkouts. The generated Rust configuration kept its timestamp through Meson reconfiguration. The UI edit changed only the app binary.
- The optional incremental cache grew from 635 to 730 MiB. Compared the two release configurations on three notebooks. The 24 exported PNG pages and three 180-pixel thumbnails matched pixel for pixel.
- Four Python tests exercised separate destinations, compatible and broken legacy caches, and moving the checkout while retaining generated configuration. Meson produced build plans for the app and CLI together and for each separately.
- With the XDG data directory outside the prefix, the Meson install plan sent the settings schema and desktop entry to that directory and both executables to the prefix. In a disposable installation, removing the CLI and one font and rerunning the installer restored both byte for byte with zero crates recompiled. Fontconfig recognized the restored font.
- Validated the desktop entry and opened it through the desktop applications database. Created an A4 notebook, added a second blank page, saved and quit. Reopened through the entry with a file argument, added a third page and confirmed a three-page A4 PDF. A private labwc session also started Shaypr through rofi’s drun result and reached **New Notebook**.
- The in-place update reused the original build cache. Only the engine, desktop app and CLI needed compilation. The next run took 1.34 seconds and compiled zero crates. The local Arch recipe produced a package containing both binaries and the desktop entry.

## Software checks on 13 December 2026

The locked workspace build succeeded. All 54 active Rust tests and four installer tests passed. Of three skipped Rust cases, the GTK navigation test passed separately in a private Wayland session. The other two remain ignored. All 52 screenshots decoded and their guide links resolved.

- **Write navigation.** Tested the 60% distance boundary, the uncalibrated fallback, late contact rejection, midpoint tracking and blocked pinch math. A close pair must land within 180 ms before the first finger travels 5 screen pixels. Real contact timing still needs the Latitude test above.
- **Temporary Navigate.** An isolated GTK test triggered the mode switch in a real window and simulated contact changes. The header and canvas switched together and the saved Write preference stayed intact. A new contact prevented the old timeout from restoring Write. After cancellation, Navigate was still active at 1 second and Write was back by 1.3 seconds. A manual mode choice survived the pending timeout.
- **Shapes.** Regression tests cover a rectangle that stops short of closing, preserving its bottom extent, and an arrow with a small retraced head that overshoots the tip. Check both with your normal grip.
- **Automatic shape selection.** All 58 active workspace tests passed, with three skipped. Engine checks covered moving a snapped rectangle, selecting both arrow strokes, selecting all parts of a coordinate system, canceling, undoing and leaving ordinary ink alone. In an isolated session the installed GTK app selected a new Shaper line immediately. Dragging, resizing and rotating changed its saved endpoints while keeping one object. A small drag outside dismissed the handles without adding ink. Drawing a second line and undoing left only the first. The guide has 53 verified screenshot links.
- **Closing edges and arrows.** All 56 active workspace tests passed, with three skipped. A Cairo test checked ink at the midpoint of every snapped square, triangle, circle and oval segment. Exporting the same native file with the old and new renderers reproduced the four gaps and confirmed the fix without redrawing. Tested a separate angled head across five orientations, including a gap between shaft and tip, Undo, and rejection away from a shaft. Single-stroke arrows work from either end. Repeat the physical hold checks above on the Latitude.
- **Audio.** A private PipeWire session used a virtual microphone. Digital silence triggered a warning and left the file unlinked. A 440 Hz tone produced a 48 kHz WAV with a nonzero peak, linked to its notebook, and played through a separate audio stream with controls in the same popover. Still pending on the laptop microphone.
- **Editor.** Checked all six Advanced tool shortcuts and their Options panels. Two strokes survived Undo and Redo. Copy, paste, cut and paste produced the expected stroke counts. Canceling Clear Document and Print kept all four strokes. Checked Snap Positions, Keyboard Shortcuts, fullscreen and a second window. The 15-sheet rotation test again returned to 15 sheets.


### Page management, recovery and desktop checks on 13 December 2026

The locked workspace suite passed all 64 active tests. The GTK navigation test passed separately in a private Wayland session. The optional 80-page PDF profiling test initially completed Undo but sometimes crashed during process shutdown. After waiting for background rendering to finish, 50 consecutive runs passed and exited cleanly. The remaining ignored item is a documentation example. Four installer tests passed.

- **Pages.** In isolated GTK profiles, added four sheets in each of the four layouts, saved and reopened the last notebook. Duplicated, moved and deleted fixed-size sheets from the sidebar, used Undo and Redo, and moved a sheet to a numbered destination from the bottom Pages menu. Checked saved titles and attachment indices. Trim kept an attachment-only sheet and a title-only sheet. Undo restored the trailing blank.
- **Drafts.** Abruptly stopped only the test instance after checkpoints appeared. Restored separate unsaved tabs, chose Later, reopened and saved a recovered copy, and verified the original bytes. Confirmed discard removed the checkpoint and no late write brought it back.
- **Templates.** Saved a landscape grid, cancelled and confirmed replacement, restarted, chose among three templates and created a blank note. The 1200 × 800 format, 144 DPI, orientation, 18 × 24 grid and layout survived without any source strokes. Deletion left existing notebooks intact.
- **Export folder.** Used a path containing spaces and a #. A different notebook reused it after restart. Renaming the folder restored the notebook directory as the default. Cancelling did not change the last success. Native Save As stayed independent. Exported a PDF and individual page and selection SVG files.
- **Floating tools.** Checked light and dark writing desks at 632 and 1280 pixels wide. Drew under the dock, changed quick colors, opened Options and moved the dock. Checked opaque controls in high contrast and after restarting with e-paper mode enabled.

For repeatable checks see [test.md](test.md). Physical close-finger navigation, palm behavior during the temporary Navigate interval, hold-to-snap and local microphone playback still need device confirmation. Earlier hardware results above are unchanged.
