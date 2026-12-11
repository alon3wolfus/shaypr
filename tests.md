# Shaypr hands-on tests

Use a scratch notebook and a copy of any PDF you annotate. For an input failure, record your writing hand, input device, selected touch mode, and whether the palm or writing tip touched first.

- [ ] **First launch.** Try Skip setup and Open Existing Notebook. In a separate fresh profile, set your name, accent, and save folder. Continue to calibration and try Back, then pick Simple or Advanced. Check that the calibration surface has room for your whole hand.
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
- [ ] **Rebuilt writing desk.** Check that the top bar holds notebook navigation, title, attachments, and Save. Use the second row to switch Write/Navigate and Simple/Advanced. Check that the labelled Simple dock fits and its tools work in each palette position. Open and close the size rail with Size.
- [ ] **Unsaved work on close.** Create a scratch draft, request close twice, and confirm there is one visible prompt. Cancel and check the draft remains open. Request close again and choose Save. Verify the saved draft opens with its changes.
- [ ] **Paper theme.** On a fresh profile, check the Sky blue accent in setup, the library, and the writing desk. Toggle light and dark appearance, then try another accent and verify that existing paper settings still display as saved.
- [ ] **Library keyboard flow.** From the editor, press Ctrl+Shift+L. Press Ctrl+F, type a title, then Enter to open the first match. Try Escape while searching and confirm it clears the query.
- [ ] **New Notebook and Add Page.** Open New Notebook from the library and try all four layouts. In A4 pages, append sheets from both the sidebar and bottom Pages menu. Toggle Ruled Paper, save, reopen, and confirm all sheets remain. Export to PDF and check the sheet count and A4 size. In Infinite canvas, confirm Add Page directs you to the layout setting.
- [ ] **Installer update.** Run the updated installer twice with the same prefix. Confirm it reuses its build directory and the second launch opens the same settings and notebooks. To test without replacing your installed app, use an absolute scratch prefix both times.
- [ ] **Library folders and filters.** Choose a root from the folder menu, open a nested folder, switch to the editor, and return. Use Refresh, Go to Library Root, and Copy Folder Path. Check modification dates and try the Filters menu, `text:word`, and `on:YYYY-MM-DD`.


## Device checks

Run these on the Latitude or on a machine with a configured microphone. Report the app build, display session (Wayland or X11), and device for each failure. For touch failures, report the selected hand, whether the palm or tip landed first, and whether the stroke or canvas moved.

- [ ] **Latitude hardware · Palm calibration.** Write with your finger or passive stylus while moving and lifting your palm at least twice. Confirm setup reports a separate contact. Try both handedness settings and check that the faint writing region leaves room for your natural grip.
- [ ] **Latitude hardware · Palm during writing.** Write a line, rest and shift your palm, lift your finger, then start a new line promptly. Look for a long straight connector, stray ink, delayed new strokes, or canvas movement.
- [ ] **Latitude hardware · Multitouch and edge handling.** Switch between Write and Navigate, try panning and zooming, and verify the multitouch preference. While writing, touch the toolbar with another contact. Cross the page boundary and return. Check for an unintended button press or line connecting across the boundary.
- [ ] **Latitude hardware · Hold-to-shape.** Draw and hold a slightly uneven line, circle, oval, rectangle, triangle, and arrow. Check that each shape previews before release, responds to adjustment, and can be undone. Write a few words to check for accidental snapping.
- [ ] **Local audio.** Save a scratch note, open Links & Files, and choose Record Audio. Save a new WAV, speak for a few seconds, and choose Stop and Save. Reopen Links & Files, play the recording, and verify its sound and duration. Try closing the recording window while capturing and check that it stops and saves.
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
