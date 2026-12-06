# Shaypr redesign proposal

## Direction

Choose **Goodnotes’ notebook workflow** as the reference. The Sweet Setup shows how notebooks, paper choices, and handwriting fit together. Goodnotes also has a separate desktop/web guide with screenshots of the template library and toolbars, which gives us enough detail to judge which interactions translate to GTK. Hello Brio’s Notability walkthrough is a supporting reference for favorite pens and long-form annotation. Shaypr should have its own components, lettering, and visual identity.

- [The Sweet Setup comparison](https://thesweetsetup.com/apps/the-best-app-for-taking-handwritten-notes-with-an-ipad/)
- [Goodnotes desktop workflow](https://support.goodnotes.com/hc/en-us/articles/7378598719759-Get-Started-With-Goodnotes-for-Android-Windows-and-Web)
- [Hello Brio’s Notability workflow](https://www.hellobrio.com/blog/note-taking-on-ipad)

## Screen direction

1. **Notebook library.** Open to recent and pinned notebooks, with a clear New Notebook button and a persistent search field. Give cards a useful page preview, title, and last-edited date. Keep a compact list alternative for a large collection. Use the selected local folder and keep direct file opening available.
2. **Writing desk.** Give the page most of the space. Put the title, page view, and escape back to the library in a short header. Use one compact dock for pen, eraser, highlighter, undo, and the current Write/Navigate state. Show size and color on demand. Keep the dock away from the writing hand and retain a reliable way to move it.
3. **First launch.** Start with an obvious Open Notebook or Skip path. Offer optional name, folder, accent, and writing hand in a short setup step. Give calibration its own near-full-window writing surface with room for multiple palm placements, a live count, and a visible skip. Keep the calibration guide distinct from the desktop backdrop.
4. **Paper and PDF.** Make new paper choices visible before starting. On a PDF, keep vertical and facing-page views easy to find and retain a way back to the same page and zoom. Preserve native documents and annotate a copy on export.

Use a warm paper surface with a quiet neutral frame and one accent for selection, focus, and active tools. Use opaque, high-contrast surfaces by default. Keep editor and onboarding recognizable as the same product.

## Proposed future actions, ranked for review

These ratings cover the notes you supplied in `tasks.md`. They are proposals awaiting your selection. Claims marked for verification in your notes remain unverified.

| Rating | Area | Possible action |
|---|---|---|
| **VERY GOOD QoL** | A1, A5–A9 | Prioritize the page, reveal advanced controls on demand, keep pane positions predictable, reuse native controls, and use a single accent plus accessible focus states. Judge the result by writing area and common actions, not a fixed chrome percentage. |
| **VERY GOOD QoL** | A3–A4, A9; B8, B13–14, B19; C2–3, C7, C10–12; D9 | Restore the note, page, and scroll position. Save locally with recovery, discard untouched empty drafts, and support Recently Deleted. Derive titles for typed notes and preserve explicit titles for handwriting and PDFs. Keep a typeable paragraph around embeds. Confirm compatibility before any storage migration. |
| **VERY GOOD QoL** | B1, B4, B9–10, B12, B21–22; C9, C33 | Use collapsible navigation, nested folders, pins, date/title sorting, meaningful previews and visible search. Jump to highlighted matches with next and previous controls. Index filenames and typed text first, then search PDF text and OCR where available. |
| **VERY GOOD QoL** | C4–5, C16–20, C21, C24, C34, C59–61; E9–10 | Make checklist targets generous; keep familiar text gestures and list behavior; support paste-and-match-style, per-note paper, dark contrast, and scalable type. Use consistent margins and a readable canvas width. |
| **VERY GOOD QoL** | Input and PDF reports in `gripes.md` | Test finger/passive stylus and active pen independently. Prioritize lost strokes, ghost lines, stuck navigation, save/reopen integrity, and responsiveness on large PDFs. Measure ink latency, memory, export growth, and undo including render time. Keep originals and searchable PDF text wherever possible. |
| **Good QoL** | A2; C10–15, C22–26, C29–31, C36–44, C48 | Use a compact set of paragraph styles and inline emphasis; add folded headings, bulk checklist actions, links between notes, usable tables, and inline attachment previews. Keep typed content and freeform ink interoperable. |
| **Good QoL** | B5–7, B11, B15–18, B20; C6, C28, C45–46, C49–50; D1–3, D7–8 | Add tags and saved filters, counts and contextual actions, bulk operations, drag-and-drop, useful keyboard commands, quick capture, and optional scanning/audio. Keep search and Markdown/PDF export discoverable. Verify camera, clipboard, and attachment behavior locally. |
| **Good QoL** | A10; C51–54 | Evaluate local note locking and ensure locked contents never enter previews, search indexes, or exports without unlocking. Define recovery and migration before shipping. |
| **Situational** | A11; B3; C1, C8, C27, C32, C35; D4–6; E1–6, E8 | Consider Linux launcher/Quick Note integrations, a local all-notes view, system text conventions, offline math, and restrained feedback. Prefer useful accessibility and reduced-motion behavior over elaborate animations. OCR, recognition, transcription, and AI writing tools need separate cost and accuracy reviews. |
| **Low value** | A12; B11; C6, C8; E6–8 | Historical styling, exact list counts/metadata placement, matching gestures unique to iPad, haptics on a laptop, branded glass effects, and exact platform font or animation measurements. Revisit only if a real user problem calls for them. |
| **Useless for current scope** | B2–3 as cloud features; C47, C49 call-recording integration, C55–58; D4–6 as Apple integrations | Account buckets, iCloud, sharing permissions, live collaboration, Continuity Camera, Handoff, Siri, Spotlight, and OS call recording. The local counterparts are covered above where useful. |

## Technical and review notes

- **F.** Keep native document compatibility first. Prototype an incremental local index against existing files before a storage rewrite. Use stable document IDs for links and attachment references. Evaluate structured text and secure locking separately. Sync and merge infrastructure is out of scope.
- **G.** Verify the uncertain iPad-specific behaviors only where the result affects Shaypr. Test locally at narrow and wide window widths, with light and dark themes, keyboard-only navigation, and the Latitude touchscreen. Compare against screenshots for hierarchy and spacing, and inspect click targets and overflow.
- **Shape snapping.** Touch snapping fits straight lines, circles, ellipses, rectangles, triangles, and arrows. A line requires a sufficiently long, nearly straight path and a pause. An arrow uses a shaft and both arrowhead arms in one stroke. Consider arcs, rounded rectangles and additional polygons later. Use geometric fitting, corner/closure checks, live preview and a conservative confidence threshold. Keep an adjustable handle before release and retain freehand ink if uncertain.
- **Gripes triage.** Treat `gripes.md` as field reports rather than confirmed Shaypr bugs. Prioritize touch and native save recovery on the Latitude, then PDF performance and fidelity. Reproduce tool and platform-specific failures before assigning changes. Existing wins such as stacking, page-setting round trips, and a synthetic PDF undo profile stay checked off.

## Verification and future work

- [x] ~~Implement a notebook library, writing desk and optional two-step first-run flow.~~
- [ ] Prototype and visually review both wide and narrow layouts, including palette placement for either hand.
- [x] ~~Prioritize touch and PDF fidelity, then implement the selected local notebook and writing features.~~ See [tasks.md](tasks.md) for shipped items.
- [ ] Verify the supported hold-to-snap shapes on the Latitude.
- [ ] Record baseline startup, save/reopen, PDF fidelity and live ink measurements before changing the storage or rendering architecture.
