# Shaypr

See [tasks.md](tasks.md) for the implementation checklist and [tests.md](tests.md) for hands-on verification.

## Shaypr file formats

| Use | Extension |
| --- | --- |
| Editable Shaypr notes and autosave | `.rnote` |
| Editable handwriting interchange with Xournal++ | `.xopp` |
| Page documents, individual page export, and annotated PDFs | `.pdf` |
| Typed text interchange | `.md` |

Use `.rnote` when you need to reopen a Shaypr note with all native editing features. Use Export Document and choose Xournal++ for an editable copy for another handwriting app. A two-page handwriting fixture exported with 601 strokes and reopened successfully through Shaypr's XOPP importer. Folded text bodies are stored in the native note. Notebook links are stored in the local profile. Xournal++ stores PDF backgrounds as references, so include the original PDF when sharing a referenced background. [Xournal++ file format](https://github.com/xournalpp/xournalpp#file-format) · [Xournal++ PDF workflow](https://xournalpp.github.io/guide/pdfs/)

To preserve a PDF’s selectable text or existing OCR, import all its pages, annotate them, and choose **Export Annotations onto Original PDF**. Select the matching original and save a new `.pdf`. This workflow supports unrotated, unencrypted source pages imported by the current build.

## Rnote

Rnote is an open-source, vector-based desktop app for handwritten notes, sketching, and annotating PDFs and images. It is built with Rust and GTK4 and has an adaptive interface focused on stylus input. [Project overview](https://github.com/flxzt/rnote)

### Features

| Area | What Rnote supports |
| --- | --- |
| Inking | Pressure-sensitive strokes, configurable brushes, stylus button shortcuts, and shape tools |
| Editing | Selecting, moving, rotating, resizing, and modifying existing content |
| Canvas | Fixed pages, continuous vertical scrolling, and an infinite canvas, with customizable backgrounds and page formats |
| Documents | Multiple tabs, autosave, printing, and an integrated file browser |
| Import | PDF, bitmap images, and SVG |
| Export | Full documents as PDF, SVG, or Xournal++ (`.xopp`). Pages or selections as SVG, PNG, or JPEG |

Source [Rnote feature list](https://github.com/flxzt/rnote#features).

### Platforms and file format

Linux has an official Flatpak, Windows installers are available through GitHub Releases, and macOS builds are distributed through a separate packaging project. Rnote saves editable documents as `.rnote` files. Upstream describes this format as unstable and warns that updates may break compatibility between versions. [Installation and format notes](https://github.com/flxzt/rnote#installation)

### Architecture

The upstream project separates the GTK4/libadwaita frontend (`rnote-ui`), the document and editing engine (`rnote-engine`), and drawing primitives (`rnote-compose`) into Rust crates. It also provides a command-line interface for automation. [Upstream contributor guide](https://github.com/flxzt/rnote/blob/main/CONTRIBUTING.md)

### Questions for Scriptum

- Which workflow comes first: handwriting, sketching, or PDF annotation?
- Which canvas mode fits that workflow: fixed pages, vertical scrolling, or free panning in every direction?
- Which import and export formats are essential? Does Scriptum need editable interchange with Rnote?

## Language and toolkit

**First choice: Rust with Rnote's GTK4/libadwaita stack.** It preserves the most existing functionality and GTK exposes individual touch sequences for filtering before gestures act on them. Test the actual event data on the Latitude before committing to toolkit changes. Measure startup time, idle memory, and input-to-ink latency on the target laptop. [Rnote architecture](https://github.com/flxzt/rnote/blob/main/CONTRIBUTING.md) · [GTK input handling](https://docs.gtk.org/gtk4/input-handling.html)

- **Rust with Windows input bindings** is a targeted addition if Windows is the target and GTK leaves out useful contact data. Windows can expose a contact rectangle and pressure when the device reports them. Keep the filter in Rust and add a platform-specific input path only if the hardware test shows a benefit. [Rust Windows touch bindings](https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Input/Pointer/struct.POINTER_TOUCH_INFO.html)
- **Rust with winit and a custom canvas** is an option for a standalone prototype. Winit exposes contact IDs, positions, and phases. Its generic touch event has no contact-area field, and a new app would need its own editor UI and document workflows. [Winit touch events](https://docs.rs/winit/latest/winit/event/struct.Touch.html)
- **C++ with Qt 6** is an alternative for a separate native app. Qt exposes touch IDs and contact ellipse dimensions where available. Choosing it would add integration work with Rnote's Rust engine or require replacing that engine. [Qt touch event points](https://doc.qt.io/qt-6/qeventpoint.html)
