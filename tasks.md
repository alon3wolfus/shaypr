# Shaypr tasks

- [x] ~~Prevent palm contact from stretching an active stroke.~~
- [x] ~~Give the editor and first-run setup a distinctive visual style.~~
- [x] ~~Add optional display name, default save folder, and Skip setup.~~
- [x] ~~Test the polish and touch changes, push them, and reopen with a clean first-run profile.~~

## Still open from the earlier backlog

- [ ] Verify palm calibration and multitouch on the Latitude.
- [ ] Preserve original text/OCR and avoid unnecessary growth in annotated PDF exports.
- [x] ~~Profile undo on long PDF documents.~~ An 80-page synthetic PDF took about 2.1 ms in the engine undo call; asynchronous rendering is outside that measurement.
- [x] ~~Verify that page settings survive save and reopen.~~
- [x] ~~Add front/back stacking controls for selected objects.~~

## Notebook interface and shape tools

- [ ] Design a collapsible notebook browser with clear selected notes and useful previews.
- [ ] Keep the page prominent with a compact toolbar and consistent Shaypr accents.
- [x] ~~Prototype hold-to-shape with geometric line and circle fitting, a stationary-tip trigger, and adjustable snapping before release.~~

### Local notebook features inspired by iPad Notes

- [x] ~~Add persistent pins for notes in the current folder.~~
- [ ] Add local folders, recent notes, and sort controls. [Folders and pinning](https://support.apple.com/en-hk/guide/ipad/ipadc44c8c4a/ipados)
- [ ] Add tags, tag filtering, and saved searches using tags, dates, and attachment types. [Tags](https://support.apple.com/en-gb/guide/ipad/ipadf688557f/26/ipados/26) · [Smart Folders](https://support.apple.com/en-gb/guide/ipad/ipad0a267d6e/ipados)
- [x] ~~Add quick filename search in the notebook browser.~~
- [ ] Index note names and typed text locally. Evaluate offline OCR for scanned pages and handwriting search as separate work. [Handwriting](https://support.apple.com/guide/ipad/add-drawings-and-handwriting-ipada87a6078/ipados)
- [ ] Add rich text blocks, checklists, tables, and collapsible headings alongside handwriting. [Formatting](https://support.apple.com/en-in/guide/ipad/ipad99e3f0bb/ipados)
- [ ] Add links between notes and previews for pasted links, photos, PDFs, and files. [Attachments and Quick Note](https://support.apple.com/en-gb/guide/ipad/ipadfeea407c/26/ipados/26)
- [ ] Add quick note capture and an optional document scanning workflow with crop and perspective correction. [Capture](https://support.apple.com/en-gb/guide/ipad/ipadfeea407c/26/ipados/26)
- [ ] Add local audio recording and playback first. Evaluate optional offline transcription separately. [Audio recording](https://support.apple.com/guide/ipad/record-and-transcribe-audio-ipadd0bde806/ipados)
- [x] ~~Add Markdown export for typed notes.~~
- [ ] Verify that PDF export includes every annotated page. [Export](https://support.apple.com/en-gb/guide/ipad/ipad50c393a8/26/ipados/26)
- [ ] Evaluate local note locking and optional equation evaluation. [Notes features](https://support.apple.com/en-lamr/118442)

## Shaypr visual direction and shape feedback

- [x] ~~Replace the inherited first-run layout with a guided setup beside a large, paper-like calibration surface. Use the clear entry/skip hierarchy from~~ [GNOME Tour](https://apps.gnome.org/Tour/).
- [x] ~~Give the editor its own reading-focused layout with quieter tools, a local notebook sidebar, and Shaypr typography and colors. Use~~ [iPad Notes](https://support.apple.com/guide/ipad/add-drawings-and-handwriting-ipada87a6078/ipados) as a workflow reference.
- [x] ~~Enable hold-to-shape by default and make it easier to snap slightly uneven lines and circles. Verify the default, hold recognition, and live preview path.~~

## Design rethink and user-reported friction

- [x] ~~Find and record concrete note-app gripes before comparing visual directions.~~
- [ ] Verify that touch strokes cannot bridge a re-entry or contact discontinuity, and that rejected contacts ending near the toolbar do not trigger it. [Xournal++ edge and stroke report](https://github.com/xournalpp/xournalpp/issues/875)
- [ ] Put a clear Write/Navigate switch on the main tool surface and test the transition with a hand still on the screen. [Xournal++ touch-toggle request](https://github.com/xournalpp/xournalpp/issues/6479)
- [ ] Offer useful palette positions and test that the palette stays clear of the writing hand. [Rnote palette positioning report](https://github.com/flxzt/rnote/issues/1891)
- [ ] Confirm workspace removal and make it clear whether the action removes a shortcut or files. [Rnote confirmation request](https://github.com/flxzt/rnote/issues/1866)
- [ ] Include local PDF text in search results and open matches at the matching page. [Joplin PDF search request](https://github.com/laurent22/joplin/issues/485)
- [x] ~~Shortlist distinct themes from real note apps.~~
- [ ] Choose a direction and redesign both the editor and first-run flow around it.
- [ ] During testing, close the previous Shaypr window normally before opening a fresh one and respect any save prompt.

### Theme shortlist

- **Paper Desk — reMarkable-inspired.** Warm paper centered in a graphite surround, a tiny retractable pen dock, and page thumbnails on demand. Strongest fit for distraction-free handwriting. [reMarkable templates](https://support.remarkable.com/articles/Knowledge/Templates) · [Toolbar](https://support.remarkable.com/articles/Knowledge/Toolbar)
- **Notebook Shelf — Goodnotes-inspired.** A separate home with notebook covers and recent files. Opening a notebook switches to a page-first editor with a broad touch toolbar and thumbnails. [Goodnotes interface and toolbar](https://support.goodnotes.com/hc/en-us/articles/7378598719759-Get-Started-With-Goodnotes-for-Android-Windows-and-Web)
- **Editorial Library — Bear-inspired.** Restrained 3-pane library, decisive typography, strong active-note color, and a clean white or charcoal reading surface. [Bear app screenshots](https://bear.app/)
- **Document Studio — Craft-inspired.** Card-based library, per-notebook color, larger type, and templates visible before creating a note. [Craft styles](https://www.craft.do/customize)
