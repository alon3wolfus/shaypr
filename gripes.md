
## Tier 1: really irritating (breaks the core job of writing)

**Rnote**

- **Palm rejection and input.** An Oct 2026 issue says palm rejection doesn't kick in while the stylus is in range, so the resting hand moves the cursor, jitters lines and triggers UI. The README says other input gets blocked in some screen regions while hovering, and Rnote can't disable it.
- **Pen doesn't write on some Wayland setups.** One report says hovering works but writing doesn't, and the GDK_BACKEND=x11 workaround messes with scaling.
- **Pressure ignored.** Users with Huion, VEIKK, XP-Pen and Lenovo pens reported pressure not working while it works in Krita.
- **Stylus buttons and eraser.** Rnote doesn't natively handle "Eraser Tool" events or let you remap that button. There's also a v0.14 report of unwanted side-button behavior. Surface users say flipping the pen to erase is annoying.
- **Lag and big PDFs.**
    - One user doing past papers hit multi-second delays before ink responded.
    - A 286-page textbook took 27s to open and 57s to save.
    - One 3-page PDF took minutes to import and ballooned past 10 GB of memory.
    - Undo is slow with imported PDFs.
    - On Windows, frame rate drops to about 30 FPS while toolbars are visible.
- **Export bloat.** A ~150 KB PDF becomes ~2.6 MB on export, and a 5-page one hit 60 MB. An older report had 12 MB versus 2 MB when exported via Xournal++.

**Xournal++**

- **Crashes.** Reports include a crash mid-PDF annotation in tablet mode, crashes from the PDF text-select tool and random pen crashes that stopped after disabling the touchscreen.
- **Stylus quirks.** On a Framework laptop, pressing the barrel button to erase made the screen stop responding until the pen left hover range.

**Saber**

- **Lag.** It goes laggy after a few pages, and one analysis found it uses software rendering.
- **Ghost lines.** On Linux, random straight lines appear between the resting hand and the pen tip.
- **File size.** One user saw ~300 MB over three weeks versus ~50 MB over two years in Quill.

**OneNote**

- **Ink lag.** Reports include inking delay across roughly 50 HP devices while other ink apps were fine, strokes taking several seconds to appear and a Surface Pro 8 where only a reboot fixed it.
- **Lost or unsynced notes.** One user permanently lost a notebook to sync problems. Another had a note vanish after unlinking and relinking OneDrive. A third said sync went from seconds to minutes.

**GoodNotes (Windows/Android/web)**

- It's called glitchy and sometimes unusable compared to iOS.
- People note it's a browser app with long load times and input lag, with nothing saved locally.
- 300+ page books lag badly.
- Users resent paying full subscription for the weakest version.

**Notability**

- Reports of crashes during note-taking causing lost data, and slow iCloud re-syncs.
- One paying user says notes spin and are often inaccessible.

## Tier 2: annoying but livable

**Rnote**

- Page layout isn't persisted (#1799).
- Flatpak-restricted directories show up obfuscated.
- Windows polish is weaker: UI not scaling on Win11, and shortcuts break with non-English input methods.
- On macOS, a user found the OS mouse pointer shows instead of tool cursors, and the Mac build is community-maintained.
- Small tool bugs:
    - The space tool can't insert vertical space.
    - The eraser hitbox ignores pen pressure.
    - Grid snapping ignores the line's center.
    - No send-to-back/front.
- Popover menus on X.org can lock input to other apps. The maintainer pins it on GTK4.

**Xournal++**

- Rendering and zoom lag, plus long-wanted infinite canvas and mobile support that stay out of reach.
- The UI is called cluttered and ugly by one Rnote user. A tablet-friendly toolbar mode is only now arriving.

**Saber**

- No note search.
- A Wacom pen ignored on macOS, and the app stopping responding when idle on Win11.
- Forced file management when someone just wants a standalone editor.

**OneNote**

- **Two versions.** The newer Windows app lacks features from the old desktop version, and migration is clunky. Mixing versions can cause sync problems or data loss.
- Palm rejection relies entirely on Windows pen settings.

**GoodNotes**

- Features like handwriting search and pressure-sensitive input are missing on non-Apple platforms.
- Sometimes an older feature set loads and needs reopening.
- G2 reviewers cite lag with large or image-heavy notebooks.

**Notability**

- The 2021 subscription switch caused a big backlash over features that were already paid for. Notability then promised lifetime access to existing features for earlier buyers.

## Tier 3: idrc, would be nice

**Rnote**

- No handwriting recognition.
- No in-document text search.
- Layers.
- Infinite-size pages inside a multi-page document.
- Autosave to several formats at once.
- More text-editing options, zoom buttons on the toolbar, a repositionable bottom bar, a confirmation dialog before deleting workspaces, and a published file format spec.

**Misc**

- OneNote's Ink to Text Pen reportedly requires English (US) input.
- Samsung Notes' sync to OneNote ends after July 2026.

## Patterns across apps

1. Palm rejection and stylus/eraser handling are mostly OS or driver level. Every app gets blamed, and the fix is often a system setting.
2. Anything with big PDFs or long notebooks gets slow.
3. The commercial apps' main problems are sync, data loss and subscription pricing. The open-source ones mostly fall short on stability and polish.
