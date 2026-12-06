# Scriptum TODO

Build around Rnote’s existing Rust and GTK4 editor. Start with a small patch against v0.14.2 and use the Latitude 5420 as the first test machine. Rnote is GPL-3.0-or-later. Private modifications can stay private. If Scriptum distributes a fork or an app incorporating Rnote code as a combined work, retain upstream notices, mark modifications, include the GPL, and make the corresponding source for that work available to recipients under the GPL. An independently written implementation can use the same general ideas and workflows. [Rnote license declaration](https://github.com/flxzt/rnote/blob/v0.14.2/Cargo.toml#L9-L16) · [GPL terms](https://github.com/flxzt/rnote/blob/v0.14.2/LICENSE) · [GNU GPL FAQ](https://www.gnu.org/licenses/gpl-faq.html#GPLRequireSourcePostedPublic)

The reference checkout is [`rnote-upstream/`](rnote-upstream/) at v0.14.2, commit `8cac558`. The GTK input routing lives in `rnote-ui`. The reusable document model, stroke store, and file formats live in `rnote-engine`, and lower-level stroke geometry lives in `rnote-compose`. The engine and compose crates both inherit the workspace GPL license. Bundled fonts and pen sounds have separate notices in the checkout.

## 1. Keep the canvas steady while writing

- [x] Inspect the Latitude’s Linux touchscreen capabilities and trace touch handling in Rnote v0.14.2.
- [ ] Capture live GTK touch sequences on the Latitude under Wayland. Record sequence ID, phase, position, timestamp, and pointer emulation while writing with a finger and a passive capacitive stylus. Try palm-first, tip-first, palm lift and replant, and two deliberate touches. Check whether GTK sees distinct overlapping contacts and usable contact dimensions.
- [x] Add a writing region. Accept a touch that starts inside the region and follow its ID through lift or cancellation, including when the tip crosses the boundary. Ignore other touches for their full lifetimes, even if the writing region moves over them.
- [ ] Filter rejected contacts before the wrapper’s gesture controllers. Prevent them from drawing, panning, zooming, or triggering a long press or toolbar action. Check that the accepted touch draws once even if it also emulates a pointer. Give touch navigation its own mode.
- [x] Add a visible **Allow multitouch** toggle and remember its setting across launches. With it off, writing mode uses palm filtering and tracks one accepted contact per stroke. With it on, let multiple intentional touches reach the active drawing tool or navigation mode. The engine tests independent brush strokes. Verify drawing with two fingers and using two-finger pan and pinch on the Latitude as part of the live test. Apply mode changes to new contacts after the current touches lift so switching modes does not leave a stroke or gesture active.
- [ ] Verify that lifting the palm leaves the current stroke intact, lifting the writing tip ends the stroke even while the palm stays down, and the next deliberate stroke starts normally. Check dots, short strokes, and cancellation. [Palm rejection report](https://github.com/flxzt/rnote/issues/1862) · [Touch-only laptop report](https://github.com/flxzt/rnote/issues/624)

### Findings so far

- **Latitude 5420 hardware check.** The Linux input device `04F3:41D6` advertises multitouch slots, tracking IDs, X/Y position, contact major and minor dimensions, and orientation. Its advertised axes omit multitouch pressure and tool type. The sandbox exposes these capabilities through sysfs but has no live `/dev/input` device. Actual palm and tip events, including which fields reach GTK, still need a live sample. [Linux multitouch protocol](https://docs.kernel.org/input/multi-touch-protocol.html)
- **Rnote source check.** In touch-drawing mode, `reject_pointer_input` rejects events when the device reports more than one touch. The canvas controller uses GTK’s bubble phase, while the wrapper has separate gesture controllers, including capture-phase gestures. The wrapper already disables pinch zoom and kinetic scrolling during touch drawing. Start the patch with a GTK event-sequence filter in capture phase above the wrapper, and let the existing canvas handler process accepted strokes. [Canvas input filter](https://github.com/flxzt/rnote/blob/v0.14.2/crates/rnote-ui/src/canvas/input.rs#L303-L320) · [Canvas controller](https://github.com/flxzt/rnote/blob/v0.14.2/crates/rnote-ui/src/canvas/mod.rs#L97-L101) · [Wrapper gestures](https://github.com/flxzt/rnote/blob/v0.14.2/crates/rnote-ui/src/canvaswrapper.rs#L298-L312) · [GDK touch event API](https://docs.gtk.org/gdk4/class.TouchEvent.html)

- [x] Add a persistent Simple/Advanced toolbar switch and show the choice on first launch. Simple presents pen, highlighter, eraser, and size.

## 2. Calibrate and show the active region

- [ ] On first launch, ask for a short writing sample in a marked area with the palm off the glass, then another with the palm resting naturally. Estimate the palm contact’s typical offset and spread from the writing tip. Support left- and right-handed profiles and quick recalibration when the grip or writing tool changes.
- [ ] Use that calibration to size a small region that follows the writing between strokes. Show its boundary faintly throughout writing mode. Offer width adjustment and a quick reset. Check how the region advances across a line and returns for the next one.
- [ ] Compare region-only filtering with position, timing, and motion for ambiguous contacts inside the region. Try provisional ink for ambiguous starts and use contact size only if live data is available and helps. Measure false marks, missed starts, clipped strokes, and ink delay. [Touch filtering research](https://robertxiao.ca/pubs/2014_CHI_Palm-Rejection.pdf)
- [ ] Compare startup time, idle memory, and input-to-ink latency with stock Rnote on the Latitude. Revisit toolkit or platform-specific input options if testing shows a limitation. See [the toolkit notes](readme.md#language-and-toolkit).

- [x] Release the writing region 250 ms after a stroke and accept plausible next-line starts sooner based on handedness. Allow the next stroke anywhere visible.
- [x] Add plain and ruled paged paper presets to the canvas menu.

## 3. Improve PDF annotation

- [x] Offer vertical PDF and facing-page Book layouts on import. Verify both with real PDFs in a live session.

- [ ] Keep the original PDF and its text or OCR layer. Store ink separately and combine it with the original on export. Verify that text stays selectable and searchable, and compare output size for lightly annotated documents. [Text retention report](https://github.com/flxzt/rnote/issues/668) · [Export size report](https://github.com/flxzt/rnote/issues/1868)
- [ ] Measure undo latency on long imported PDFs. Test whether updating the ink overlay can avoid rebuilding the page background. [Undo performance report](https://github.com/flxzt/rnote/issues/1805)

## 4. Fix other reported editor gaps

- [ ] Reproduce the page-format persistence report and ensure saved page settings survive closing and reopening. [Page layout report](https://github.com/flxzt/rnote/issues/1799)
- [ ] Add Bring to Front and Send to Back for selected objects. [Stacking feature request](https://github.com/flxzt/rnote/issues/1779)
