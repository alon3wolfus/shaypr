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
