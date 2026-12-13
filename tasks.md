# Shaypr tasks

- [x] ~~Prevent palm contact from stretching an active stroke.~~
- [x] ~~Give the editor and first-run setup a distinctive visual style.~~
- [x] ~~Add optional display name, default save folder, and Skip setup.~~
- [x] ~~Test the polish and touch changes, push them, and reopen with a clean first-run profile.~~

## Input and PDF follow-up

Physical Latitude verification is tracked in [tests.md](tests.md#device-checks).
- [x] Preserve original text/OCR and keep annotation-only PDF export compact. Use **Export Annotations onto Original PDF**.
- [x] ~~Profile undo on long PDF documents.~~ An 80-page synthetic PDF took about 2.1 ms in the engine undo call; asynchronous rendering is outside that measurement.
- [x] ~~Verify that page settings survive save and reopen.~~
- [x] ~~Add front/back stacking controls for selected objects.~~

## Notebook interface and shape tools

- [x] Provide a collapsible notebook browser, a page list, and notebook previews.
- [x] Give the page the most space with a single toolbar row and a floating pen palette.
- [x] ~~Prototype hold-to-shape with geometric line and circle fitting, a stationary-tip trigger, and adjustable snapping before release.~~

### Local notebook features inspired by iPad Notes

- [x] ~~Add persistent pins for notes in the current folder.~~
- [x] Add local folders, recent notes, and sort controls. [Folders and pinning](https://support.apple.com/en-hk/guide/ipad/ipadc44c8c4a/ipados)
- [x] Add tags, tag filtering, and saved searches using tags, dates, and attachment types. [Tags](https://support.apple.com/en-gb/guide/ipad/ipadf688557f/26/ipados/26) · [Smart Folders](https://support.apple.com/en-gb/guide/ipad/ipad0a267d6e/ipados)
- [x] ~~Add quick filename search in the notebook browser.~~
- [x] Index note names and typed text locally. Offline OCR was evaluated separately in the OCR prototype. [Handwriting](https://support.apple.com/guide/ipad/add-drawings-and-handwriting-ipada87a6078/ipados)
- [x] Add text presets, checklists, tables, and collapsible headings alongside handwriting. [Formatting](https://support.apple.com/en-in/guide/ipad/ipad99e3f0bb/ipados)
- [x] Add links between notes and previews for pasted links, photos, PDFs, and files. [Attachments and Quick Note](https://support.apple.com/en-gb/guide/ipad/ipadfeea407c/26/ipados/26)
- [x] Add quick note capture and crop/perspective correction for document photos. [Capture](https://support.apple.com/en-gb/guide/ipad/ipadfeea407c/26/ipados/26)
- [x] Add local audio recording and playback. Offline transcription was evaluated separately. [Audio recording](https://support.apple.com/guide/ipad/record-and-transcribe-audio-ipadd0bde806/ipados)
- [x] ~~Add Markdown export for typed notes.~~
- [x] Verify that PDF export includes every annotated page. [Export](https://support.apple.com/en-gb/guide/ipad/ipad50c393a8/26/ipados/26)
- [x] Evaluate local note locking and optional equation evaluation. [Notes features](https://support.apple.com/en-lamr/118442)

## Shaypr visual direction and shape feedback

- [x] ~~Replace the inherited first-run layout with a guided setup beside a large, paper-like calibration surface. Use the clear entry/skip hierarchy from~~ [GNOME Tour](https://apps.gnome.org/Tour/).
- [x] ~~Give the editor its own reading-focused layout with quieter tools, a local notebook sidebar, and Shaypr typography and colors. Use~~ [iPad Notes](https://support.apple.com/guide/ipad/add-drawings-and-handwriting-ipada87a6078/ipados) as a workflow reference.
- [x] ~~Enable hold-to-shape by default and make it easier to snap slightly uneven lines and circles. Verify the default, hold recognition, and live preview path.~~

## Design rethink and user-reported friction

- [x] ~~Find and record concrete note-app gripes before comparing visual directions.~~
- [x] Stop strokes across a boundary re-entry and guard toolbar input. See the live Latitude check in tests.md. [Xournal++ edge and stroke report](https://github.com/xournalpp/xournalpp/issues/875)
- [x] Place Write/Navigate on the main tool surface and defer mode changes until current contacts lift. [Xournal++ touch-toggle request](https://github.com/xournalpp/xournalpp/issues/6479)
- [x] Offer Auto, Bottom Center, Top Left and Top Right palette positions. [Rnote palette positioning report](https://github.com/flxzt/rnote/issues/1891)
- [x] Confirm workspace removal and explain that the action removes only a shortcut. [Rnote confirmation request](https://github.com/flxzt/rnote/issues/1866)
- [x] Include local PDF text in search results and open matches at the matching page. [Joplin PDF search request](https://github.com/laurent22/joplin/issues/485)
- [x] ~~Shortlist distinct themes from real note apps.~~
- [x] Use the five local references for the writing desk, palette, notebook and page navigation, sidebar, and Settings. Keep the existing guided first-run flow.
- [x] Use the normal Quit action between graphical test sessions.

## User guide, notebook creation, and Linux updates

- [x] Document the shipped workflows in [readme.md](readme.md) with screenshots from Shaypr.
- [x] Add **New Notebook** to the library, illustrate the four layouts, and show **Add Page** below the page list. Preserve blank sheets through save, reopen and PDF export in all four layouts.
- [x] Reuse the installer build cache on repeat installs. Document the first build and update flow in [BUILDING.md](BUILDING.md#install-shaypr-on-linux).
- [x] Triage the Apple Notes research in [redesign.md](redesign.md#proposed-future-actions-ranked-for-review).

## Verification and installation

- [x] Finish the current software checks, fix reproducible failures, and record [the results](tests.md#software-checks-on-12-december-2026). Keep [test.md](test.md) as the full checklist for repeat testing. Leave physical device checks for the user.
- [x] **Reduce install and update time without dropping app quality.** Reuse compatible builds across checkouts, skip redundant linking and refresh only changed fonts. Keep release settings and both installed binaries. See [measurements and launcher checks](tests.md#installation-checks-on-12-december-2026).
- [x] Add close two-finger navigation in Write, improve automatic arrow and rectangle recognition, and keep audio playback in Links & Files. Track physical retests in [Device checks](tests.md#device-checks).
- [x] Select newly snapped shapes and finished Shaper objects for immediate movement, resizing and rotation. Return to the previous tool when dismissed.

## Deferred user-requested improvements

Start with in-notebook search and quick page navigation. These address long notebooks using the typed text and page list Shaypr already stores.

1. [ ] **Find inside the open notebook.** Search typed text with Ctrl+F, show match context, and move between results without changing ink or text. Add search within PDF backgrounds in a follow-up. [Rnote text search request](https://github.com/flxzt/rnote/issues/224) · [Xournal++ PDF search](https://xournalpp.github.io/guide/pdfs/)
2. [ ] **Jump directly to a page.** Accept a page number from the Pages menu and a keyboard shortcut so a long document can be navigated without scrolling the list. [Xournal++ page navigation](https://xournalpp.github.io/guide/pdfs/)
3. [ ] **Page thumbnails on demand.** Show ink and PDF backgrounds in the page rail with legible numbering. Render only the visible previews and offer a compact list for smaller screens. [Xournal++ sidebar preview feedback](https://github.com/xournalpp/xournalpp/issues/7246)
4. [x] **Reorder, duplicate, and remove individual pages.** Open the menu on a fixed-size sheet. Ink, titles and embedded files move together. Undo and Redo include blank sheets. [Page rearrangement request](https://github.com/xournalpp/xournalpp/issues/4905) · [Xournal++ duplicate-page workflow](https://github.com/xournalpp/xournalpp/blob/master/CHANGELOG.md)
5. [x] **Recover unsaved drafts after a crash.** Untitled tabs have private checkpoints. Restore, defer, or discard a draft without overwriting a saved notebook. [Xournal++ auto-save and backup](https://github.com/xournalpp/xournalpp)
6. [ ] **Remember pen and marker settings independently.** Preserve each tool's color, width, and opacity when switching. Let users save a few named combinations. [Rnote per-brush color request](https://github.com/flxzt/rnote/issues/1397)
7. [ ] **Page bookmarks and PDF outlines.** Jump back to flagged pages, label bookmarks, and use the original PDF's chapter outline when available. [Xournal++ bookmark plugin](https://github.com/daisydaisyyy/xournalpp-bookmarks-plugin)
8. [ ] **Select and highlight actual PDF text.** Let users copy selectable source text and apply highlights that align with the text and survive export. [PDF text selection request](https://github.com/xournalpp/xournalpp/issues/1745) · [PDF highlight export report](https://github.com/xournalpp/xournalpp/issues/6829)
9. [x] **Named notebook templates.** Use Settings → Document → Save as Template to reuse page size, orientation, ruling and layout from New Notebook → My Templates. Replacing or deleting a template leaves existing notes intact. [Rnote canvas presets request](https://github.com/flxzt/rnote/issues/996)
10. [x] **Remember the last export folder.** Share the last successful local destination across tabs and restarts. Fall back to the notebook folder if it becomes unavailable. Keep native Save As separate. [Xournal++ export-location request](https://github.com/xournalpp/xournalpp/issues/7937)

- [ ] **Subtle desktop polish.** Try a small amount of translucency on the floating pen dock and other controls that overlap the canvas. Keep paper and document text opaque. Use native GTK spacing, quiet borders, and one accent. Check light and dark contrast and both window widths while writing under the dock.

## Reference research

The notes below are reference material. The ranked proposals are in [redesign.md](redesign.md#proposed-future-actions-ranked-for-review).

### Theme shortlist

- **Paper Desk — reMarkable-inspired.** Warm paper centered in a graphite surround, a tiny retractable pen dock, and page thumbnails on demand. Strongest fit for distraction-free handwriting. [reMarkable templates](https://support.remarkable.com/articles/Knowledge/Templates) · [Toolbar](https://support.remarkable.com/articles/Knowledge/Toolbar)
- **Notebook Shelf — Goodnotes-inspired.** A separate home with notebook covers and recent files. Opening a notebook switches to a page-first editor with a broad touch toolbar and thumbnails. [Goodnotes interface and toolbar](https://support.goodnotes.com/hc/en-us/articles/7378598719759-Get-Started-With-Goodnotes-for-Android-Windows-and-Web)
- **Editorial Library — Bear-inspired.** Restrained 3-pane library, decisive typography, strong active-note color, and a clean white or charcoal reading surface. [Bear app screenshots](https://bear.app/)
- **Document Studio — Craft-inspired.** Card-based library, per-notebook color, larger type, and templates visible before creating a note. [Craft styles](https://www.craft.do/customize)


ignore the above themes, here's some good ones
https://www.hellobrio.com/blog/note-taking-on-ipad
https://thesweetsetup.com/apps/the-best-app-for-taking-handwritten-notes-with-an-ipad/
choose whichever one u can get up and running better (whichever has better doc hence easier to be closer to)

also as for other things,
take note of these, classify these into possible future actions but do not act on them, classify them as VERYGOOD QoL till useless and ill lyk which ones to do and which to ignore


## PART A: Design philosophy

### A1. Content over chrome

The note is the whole screen. The toolbar shrinks to a few icons, with no ribbon, no persistent formatting bar and no document "frame". The formatting controls appear only above the keyboard or in a popover. In iPadOS 26, Liquid Glass pushes this further by making the controls translucent so the content shows through. **For your clone:** keep chrome under about 10% of the visible area and let it fade or collapse when typing.

### A2. Constraint is the feature

This is the most important and least copied idea. Notes has only five paragraph styles (Title, Heading, Subheading, Body, Monospaced). There are no font families, no font sizes and no text colours. Inline emphasis is limited to bold, italic, underline, strikethrough and a small fixed set of highlight colours. Because of this:

- pasted content is normalised into those styles, so notes never end up looking like a ransom letter
- sync merges stay simple
- every note looks coherent
- the user never makes a styling decision

**For your clone:** build a schema with a closed set of styles and strip everything else on paste. Resist adding a font picker.

### A3. No modes, no ceremony

There's no "edit mode" versus "view mode", no save button, no file naming and no format choice. A tap puts the cursor in the text. The title is just the first line, styled larger automatically. Everything persists continuously.

### A4. Forgiveness over confirmation

Instead of "Are you sure?" dialogs, Notes lets you act and then recover. Deleted notes go to Recently Deleted for 30 days, undo is deep, and shared notes have a change history. Reserve confirmations for irreversible things only (for example, emptying the trash).

### A5. Progressive disclosure

Basic writing needs zero learning. Checklists, tables, scanning, tags, Smart Folders and locking exist, but sit behind the Aa menu, the "…" menu and context menus. Beginners never see the complexity, and power users find it.

### A6. Stable spatial layout

The three-column structure (folders, list, editor) stays put. Things don't move around under your finger, and the sidebar is always where you left it. Predictability builds the muscle memory that makes an app feel fast.

### A7. Native grammar

Notes uses system components almost everywhere: swipe actions, context menus with previews, share sheets, drag and drop, Dynamic Type, system keyboards, standard text selection. The result is that it behaves exactly as users expect the whole platform to behave. **For your clone:** every non-standard behaviour you invent is a cost, so spend that budget only where it matters.

### A8. Quiet identity

The single brand element is a warm yellow tint (links, checklist circles, tags, cursor and selection). Everything else is neutral. Colour is used as signal, not decoration.

### A9. Reliability as UX

Users trust Notes because it opens instantly to where they were, works offline, and never loses text. Speed and trustworthiness are treated as design properties, not engineering extras.

### A10. Privacy by default

Locked notes are end-to-end encrypted, search and on-device recognition run locally, and the lock icon is quiet rather than alarming.

### A11. Platform integration as a feature

Notes is reachable from everywhere: the Share sheet ("Add to Notes"), Siri, Spotlight, widgets, Control Center, Lock Screen, Shortcuts, Quick Note and Handoff. The idea is that capture should cost one gesture from anywhere.

### A12. History worth knowing

Notes started as a skeuomorphic yellow legal pad with a handwriting-style font. It was modernised around iOS 9 into the clean, attachment-friendly editor you see today. The legal-pad ancestry survives in the yellow tint and the paper-like "Lines & Grids" backgrounds.

---

## PART B: Structure and navigation quirks

1. **Three-column split view.** Folders, note list and editor. The sidebar hides by swipe or button, and in portrait the editor takes the full width with the sidebar overlaying on demand.
2. **Accounts as sections.** iCloud, "On My iPad" and any other accounts (Gmail, Exchange, IMAP) show as separate sections. Non-iCloud accounts support fewer features (no locking, limited attachments, simpler formatting) **(verify exact limits)**. On-device notes don't sync at all.
3. **"All iCloud" smart bucket** collects notes across folders.
4. **Folders nest** (subfolders), expand and collapse with a chevron, and show a trailing note count.
5. **Smart Folders** are saved filters: tags, date created or edited, shared, mentions, with attachments, with checklists, locked, pinned, Quick Notes, folder. They combine with "match all" or "match any".
6. **Tags** are typed inline as `#word`. An autocomplete suggestion bar appears above the keyboard. They render in the tint colour as tokens, a tag browser lives at the bottom of the sidebar, and tapping tags filters the list. Tags can't contain spaces. Multiple tags can be tapped to combine filters.
7. **Quick Notes** has its own folder and a Quick Note Smart Folder.
8. **Recently Deleted** holds notes for 30 days, and notes inside can be viewed but not edited until recovered.
9. **Pinned notes** sit in a dedicated section at the top of the list.
10. **Date grouping** in the list, when enabled: Pinned, Today, Yesterday, Previous 7 Days, Previous 30 Days, then by month, then by year. Sorting options are Date Edited, Date Created and Title. Grouping can be switched off.
11. **Note count** appears as small centered grey text at the very bottom of the list ("48 Notes").
12. **List row anatomy:** bold title, then a secondary line with date (or time for today) and a one-line preview, with a small thumbnail on the trailing edge if the note has an image or scan. Dividers are inset to align with the text, not the screen edge.
13. **Empty and placeholder states:** a note with no text shows "New Note" as its title. A note with only a title shows "No Additional Text" as preview.
14. **A brand-new note you leave without typing is silently discarded.** It never appears in the list. This is a classic "invisible persistence" detail.
15. **Row swipe actions:** swipe one way to pin, the other to delete (with more options available in the context menu) **(verify the exact direction)**.
16. **Context menu on a note row** (long-press, with a live preview): Pin, Lock, Move, Share, Open in New Window, Delete and Duplicate **(verify Duplicate)**.
17. **Multi-select** via two-finger drag down the list, or the Select command. Bulk Move, Delete and Pin follow.
18. **Drag and drop:** drag notes onto sidebar folders, drag text or images between Notes and other apps, drag to a second window.
19. **Multiple windows (iPadOS 26 windowing, Split View, Slide Over, Stage Manager):** each window restores its own note and scroll position.
20. **Menu bar (iPadOS 26):** File, Edit, Format, View and so on, mirroring Mac Notes, including Import to Notes, Export as Markdown and Print. Many commands are discoverable only here.
21. **Fixed search bar (iOS 26):** per the coverage, the Folders view now has an always-visible search bar at the bottom rather than a hidden bar that's accessible with a swipe from the top of the app. [MacRumors](https://www.macrumors.com/guide/ios-26-notes-app-reminders-app/)
22. **Search behaviour:** it covers titles, body text, text recognised inside images and scans, and attachment names. It offers suggested searches ("Notes with Checklists", "Notes with Photos" and similar). Tapping a result opens the note with matches highlighted. Locked notes are findable by title but not by content.

---

## PART C: Editor quirks (text and structure)

### Cursor, taps and selection

1. **The cursor and selection handles use the yellow tint**, not the system blue.
2. **Tapping the empty space below the last line puts the cursor at the end of the note.** The entire scroll area is a tap target.
3. **There is always a typeable paragraph after an attachment, table or scan.** If the note ends in one, Notes keeps or inserts a trailing blank line so you can never get "trapped" with nowhere to type. Same for the line before a leading attachment.
4. **Tapping a checklist circle toggles it without moving the cursor.** The hit target is generous, around 44pt, bigger than the visible circle.
5. **Standard iOS text gestures all work** because it's built on the system text engine: double-tap selects a word, triple-tap a paragraph, touch-and-hold the spacebar turns the keyboard into a trackpad, three-finger swipe undoes and redoes, three-finger pinch copies and pastes.
6. **The date and time of the note appears centered at the top of the editor** in small grey text, and scrolls away with the content.
7. **Scroll position and cursor are restored per note**, including after relaunch.
8. **Tapping the status bar area scrolls to top** (system behaviour).
9. **Opening a note from search highlights matches and offers next/previous navigation**, effectively a pre-filled Find bar.

### Paragraph styles and first-line logic

10. **The first line is the title.** A new note starts with the first line in Title style and the second line as Body. In Settings you can change what **New Notes Start With** (Title, Heading, Subheading or Body).
11. **Pressing Return after a Title or Heading drops to Body** automatically, since you'd rarely want two headings in a row.
12. **Changing the first line's style doesn't change which text is used as the note title.** The title in the list is always the first line, whatever its style.
13. **Monospaced style** uses a code font with a subtle block-like look, intended for snippets.
14. **Block quote** draws a thin vertical bar on the leading edge with indented text.
15. **Collapsible sections:** headings and subheadings show a small chevron and can fold their contents, and the folded state syncs.

### Lists

16. **Typing `-` , `*` or `1.` at the start of a line starts a list automatically** (autoformatting). Dashed, bulleted and numbered are three distinct list types.
17. **Return on an empty list item exits the list.** Return mid-item splits it.
18. **Nested levels change the glyph** (for example, bullet then a different mark per level) **(verify exact glyphs)**, and numbered lists restart numbering per level.
19. **Indent and outdent:** Tab and Shift-Tab with a hardware keyboard, the toolbar buttons, and a swipe or drag gesture on list items **(verify gesture)**. Cmd+] and Cmd+[ also work.
20. **Numbered lists renumber automatically** when you insert or delete items.

### Checklists

21. **Checking an item adds a strikethrough and dims the text**, with a soft animation, and moves it to the bottom of the list if "Sort Checked Items: Automatically" is on in Settings. The alternative is Manually.
22. **Long-press on a checklist item** offers bulk actions such as Uncheck All, Check All and Delete Checked Items **(verify exact labels)**.
23. **Checklist items can be reordered by drag** with the standard lift-and-shadow effect.
24. **Return on an empty checklist item exits the checklist**, same as other lists.
25. **Checklists nest** under parent items.

### Inline attributes

26. **Highlights come in a small palette** (five or so colours), applied from the Aa menu. They're designed to read in both light and dark mode.
27. **Smart punctuation** (curly quotes, en/em dashes) comes from the system keyboard. Notes doesn't implement it itself.
28. **Data detectors** make phone numbers, addresses, dates, flight and tracking numbers tappable, and tapping offers system actions (call, map, add to Calendar).
29. **Links** render in the tint colour, and long-press shows a preview. Pasted URLs can show as rich cards in some contexts.
30. **`>>` opens a note-link picker.** Typing two right angle brackets lets you search and insert a link to another note. This is a nice hidden gem.
31. **Add Link** (the link button or Cmd+K) lets you attach a URL or a note link to selected text.
32. **Math results:** typing an expression ending in `=` can show the answer inline in grey with a tap to insert. You can define variables (`x = 5`). Controlled in Settings under Math Results.
33. **Find in Note** (Cmd+F) with match count, next and previous, and a Replace option behind the options control.
34. **Paste behaviour:** rich text is normalised into the constrained style set, images paste as attachments, and Paste and Match Style is available.
35. **Writing Tools** (proofread, rewrite, summarise, where Apple Intelligence is available) is system-provided and appears in the selection menu.

### Tables

36. **A new table starts small (around 2×2) and grows via edge handles.** Dragging a handle adds rows or columns, and a menu offers delete, add above/below and so on.
37. **Tab moves between cells**, and Tab in the last cell adds a row **(verify)**.
38. **Wide tables scroll horizontally** inside the note instead of reflowing.
39. **Cell text takes bold, italic and so on**, but not custom styles.
40. **Tables convert to plain text** and back.
41. **Tables export to Markdown** (iPadOS 26) as pipe tables.

### Attachments

42. **An attachment occupies one character position** in the text. You can cursor past it, select it with surrounding text, and delete it with Backspace. The data model keeps a placeholder in the text stream pointing to the attachment record.
43. **View as small or large images** is a per-note setting, which makes a long photo-heavy note scannable.
44. **The attachment browser** shows a grid of all attachments, grouped by type (photos and videos, scans, maps, audio, links, documents), for a note or across notes.
45. **Scan Documents:** auto edge detection, auto-capture when stable, perspective correction, filters (colour, greyscale, black and white, photo), re-crop, and multi-page documents appended as one attachment.
46. **Scan Text** (Live Text from the camera into the cursor position) types recognised text directly into the note.
47. **Insert from iPhone or iPad** uses Continuity Camera to bring a photo or scan from a nearby device.
48. **Files and PDFs attach with inline previews**, and tapping opens Quick Look.
49. **Audio recording inside a note** (with live transcript on supported OS versions) shows a waveform attachment. Tapping a word in the transcript seeks to that moment. Call recordings appear in a dedicated folder: the coverage notes recordings and transcripts are stored automatically in a folder named "Call Recordings". [ifeng](https://tech.ifeng.com/c/8k7MoyUiEJS)
50. **Image Lens attachments** (long-press an image) support Live Text selection and Look Up.

### Locking and privacy

51. **Locked notes show their title but hide the preview.** The body is encrypted, searchable by title only, and locks again on a timeout or when you tap Lock Now.
52. **One password for all notes**, with Face ID or Touch ID as the fast path, and a hint field.
53. **Locking and sharing are mutually exclusive** (you can't lock a shared note) **(verify)**.
54. **Locked content is excluded from Spotlight, widgets and the Lock Screen.**

### Collaboration

55. **Shared notes show collaborator avatars.** Edits are attributed per person with coloured highlighting you can toggle (Highlight All Changes, Show Highlights).
56. **@mentions** notify the person. An Activity view lists changes.
57. **Permissions:** make changes or view only, and "only invited people" versus "anyone with the link".
58. **Edits merge at character level** with no "conflicted copy" files.

### Paper and appearance

59. **Lines & Grids** gives notes a paper background (blank, ruled, or several grid sizes). It's per note, with settings carried by the note, and has a dark-mode variant.
60. **Dark mode** uses the system dynamic colours, and highlights and tint are tuned to stay legible.
61. **Dynamic Type** scales every style proportionally, and the layout reflows without clipping.

---

## PART D: Capture, system integration and settings quirks

1. **Settings live in the Settings app, not in Notes.** This is Apple's convention: Default Account, Sort Notes By, New Notes Start With, Sort Checked Items, Lines & Grids, Password, Math Results, Show Date Headers. A clone can place them in-app, but keep the list that short.
2. **Share sheet "Add to Notes"** from any app shows a compact composer with a preview, an editable title, and a folder picker.
3. **Quick Note:** a gesture or Control Center control opens a floating note over any app. It's linked to the page you were viewing (a Safari link, for example).
4. **Widgets and Control Center controls** create or open notes in one tap.
5. **Siri and Shortcuts** can create, append, find and open notes. This is why automation users depend on it.
6. **Spotlight indexes unlocked notes**, and Handoff continues a note between devices.
7. **Import and export:** per the coverage, Markdown is import and export only, with no styling shown for the syntax inside the app. iPadOS 26 also has an "Import to Notes…" option in the new menu bar File menu. PDF export goes through the print/share path. [9to5Mac](https://9to5mac.com/2025/07/17/heres-everything-new-for-apple-notes-in-ios-26/)[9to5Mac](https://9to5mac.com/2025/08/28/apple-notes-in-ios-26-works-better-than-ever-with-my-favorite-writing-tool/)
8. **Printing and PDF:** Cmd+P, pinch the preview to produce a PDF.
9. **Data-format stability:** older Notes versions can't read newer features, so Apple "upgrades" notes when you move to the newer format, and upgraded notes can become unreadable on old devices. It's a deliberate tradeoff.

---

## PART E: Motion, feedback and visual details

1. **Animations are spring-based and interruptible.** You can grab a sidebar mid-slide and reverse it.
2. **Toolbars morph rather than pop.** The Aa panel expands out of its button.
3. **Lift-and-shadow on drag** for list rows, checklist items and attachments.
4. **Checklist completion animates** (circle fills, text strikes and dims, item slides down if sorting is on).
5. **The list reorders with a subtle delay** after edits, so rows don't jump while you're looking at them.
6. **Haptics are light and reserved** for toggles and drags where hardware supports them.
7. **iPadOS 26 Liquid Glass:** the toolbar is rounded and compact with a frosted glass look, and buttons are circles or pills. Selected items in the sidebar use grey rounded rectangles, and the formatting icons float as a pill-shaped bar. [MacRumors](https://www.macrumors.com/guide/ios-26-notes-app-reminders-app/)[ifeng](https://tech.ifeng.com/c/8k7MoyUiEJS)
8. **Typography:** SF Pro, Title around the high 20s to low 30s in points and bold, Heading a step down, Body at the system default (17pt at default Dynamic Type), generous but not loose line spacing. Don't take these as exact, measure them.
9. **Spacing:** consistent leading margin shared by list text, dividers and editor, plus a readable-width constraint on very wide screens.
10. **Colour roles:** tint yellow for interactive accents, grey tiers for secondary text, no other brand colours in the chrome.

---

## PART F: How to build each part in an open-source clone

|Area|Suggested approach|
|---|---|
|Text model|Closed schema: 5 paragraph styles plus lists, checklists, quote, tables and attachment embeds. ProseMirror/Tiptap, Lexical, or native TextKit 2|
|Sync and merge|Yjs or Automerge, so merges are character level with no conflict files|
|Storage|SQLite with FTS5 for search, attachments in a blob store with cached thumbnails|
|Paste handling|Parse to the schema and drop unknown styles|
|Tags and Smart Folders|Index tags on save, and store Smart Folders as saved query objects|
|Attachments|Placeholder-character model, always keeping a typeable paragraph around them|
|Locking|Per-note key derived from a password (Argon2 or PBKDF2), AES-GCM, with biometric unlock via the OS|
|State restoration|Persist per-window selected note, scroll offset and cursor range|
|Motion|Spring animations (stiffness and damping, not durations), interruptible|
|Settings|Very few: sort, default style, checked-item sorting, paper style|

**Build priority for "feels like Notes":** instant open with state restoration, first-line title, auto-save with silent discard of empty notes, the always-typeable trailing paragraph, constrained styles, the list/checklist exit-on-empty behaviour, then search, tags, attachments, locking and collaboration.

---

## PART G: Measuring what I can't state exactly

For anything marked verify, or for precise numbers:

1. Screen-record at the highest frame rate and step frame by frame to time animations and see easing.
2. Screenshot and measure margins, font sizes and tint values in a design tool.
3. Use Accessibility Inspector on a connected device or simulator to read frames.
4. Hold Cmd on the iPad keyboard for the true shortcut list.
5. Compare to Apple's Human Interface Guidelines, which define the standard sizes Notes builds on.

TAKE NOTES ON THE ABOVE and first of all plan out ur ideas in redesign.md, go thru the same md 2-3 times and think of what might help / make exp better , put the future tasks in redeisgn.md asw.

as for the grips regarding things , ive put it in gripes.md

also reduce the time to disappear the region to even lower its happening very often that my touches are ignored cause the square is taking too long to disappear, even tho its all the way on the left side of the written stuff
