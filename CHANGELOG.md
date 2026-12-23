# Changelog

## 0.1.9 — 2026-12-23

### Fixes

- Portrait phone videos no longer import scrambled or squashed.
- Animated WebP files open, with every frame and its timing. WebP no longer
  needs ffmpeg.
- About links to the source code of FFmpeg and Gifsicle, and names Gifsicle's
  license correctly: GPL-2.0 only.

### Browser editor

- Videos the browser can decode, such as most MP4 and WebM files, import
  without downloading ffmpeg. Others still ask for the download first.
- Videos the browser decodes keep their recorded rotation, so portrait clips
  import upright, and transparent WebM keeps its transparency.
- Still AVIF images open without ffmpeg.
- About links to the source code and versions of FFmpeg, Gifsicle and
  Mediabunny.

## 0.1.8 — 2026-12-05

### Timeline

- The Range scope button lists the selected frames, e.g. `12–63` or
  `124–2421,2450–2642`. A long list ends in `…`, and the tooltip gives the
  frame count.
- Ctrl+Shift+click in the strip adds the run from the last clicked frame to
  the selection, so several runs can be selected at once.

## 0.1.7 — 2026-12-03

### Timeline

- The frame on screen shows beside the clock; click it, or press F, to
  scroll the strip to it.
- A plain wheel over the strip scrolls it sideways. The overlay band list
  keeps its own wheel while it has rows to scroll.
- The frame menu has a width slider for the thumbnails.
- The snap toggle shows a check in the corner of its icon while snapping is
  on.

### Fixes

- Deleting or cutting frames no longer stretches the frame before the
  deleted range: the frames take their time with them. Decimation and smart
  removal still preserve the total duration.

### Browser editor

- Gifkino runs in the browser at `/edit/` on the project website, hosted on
  the Internet Computer. It shares the desktop's document core, compiled to
  WebAssembly, so edits, undo labels and exports match the desktop.
- Video import downloads ffmpeg (~30 MB) on first use, after asking.
  Export runs gifsicle `-O3` in the browser.
- Keybindings and settings are kept in browser storage, in the desktop's
  file formats; import and export of `keybindings.conf` are upload and
  download.
- The website has an about, terms and privacy page at `/terms/`, linked
  from the landing page's footer, the editor's About dialog and, with a
  one-line summary, its welcome page.
- Page visits are counted with Cloudflare Web Analytics (no cookies).

### Fixes

- Moving a run of two or more frames later in the strip interleaved them
  with the frames they passed. They now move as a block.

### Translations

- Spanish (`es`) and Brazilian Portuguese (`pt_BR`). Both are AI
  translations marked for human review, as German and Japanese are.

## 0.1.6 — 2026-10-31

### Menus

- Every editing command now sits in one menu bar in the header: Frames,
  Insert, Effects, Image and Optimize. ☰ keeps Open, Export, Add frames,
  Keyboard shortcuts and About. The ⋯ button beside the scope buttons is
  gone; its commands are under Frames. In a window narrower than the bar
  needs, the bar folds into ☰ as submenus.
- "Crop frames…" is in the Image menu. The dialog existed, but no menu
  item opened it.

### Effects

- Mirror horizontally or vertically flips the frames in scope: the frame on
  screen, the selection, or all frames.
- Fade in and Fade out ramp the frames in scope from or to black, white or
  transparent. Select the run in the strip first.
- Cross-fade the loop dissolves the last frames into the first ones so the
  animation loops without a cut, then removes those first frames, since the
  dissolve already shows them.
- All five can be given a shortcut in the shortcuts window; none has one by
  default.

### Frames

- Deleting frames from the start or end of the animation no longer adds
  their time to the frame next to them. Trimming the opening second of a
  GIF left its first remaining frame holding that whole second. A frame
  deleted between two others still hands its delay to the one before it.
- Duplicating or pasting many frames at once does one pass over the frame
  list instead of one per frame. Dragging a large selection no longer copies
  each overlay for every comparison it makes while re-merging bands.
- The strip keeps thumbnail images between edits, so an edit no longer
  re-copies every thumbnail, or rescales every one when the strip is zoomed
  out. Playback and selection changes no longer scan the selection once per
  thumbnail.
- The canvas redraws only when the picture on it changes, rather than after
  every message, including each tick of a progress bar.
- Opening and exporting a GIF do less work per frame: the palette is built
  once per export instead of once per frame.

### Fixes

- Releasing a dragged overlay that the scope does not reach puts it back
  and now also refreshes the size estimate, which could keep the number
  measured mid-drag.
- Delete and Duplicate in the strip's right-click menu grey out while a job
  runs, as they already did in the Frames menu.
- The Undo and Redo tooltips are translated and show the bound keys as soon
  as the window opens, not only after the first action.
- Unbinding a shortcut in the shortcuts window now applies and saves it, as
  every other change there already did.
- The video import summary quotes the frame rate the thinned frames really
  play at: ten frames with one in three dropped showed 6.67 fps and played
  at 7.
- "Set delay…" in a frame's right-click menu opens with the frame's current
  delay, not the one it had when the strip was last rebuilt.
- Changing a shortcut no longer rebuilds every thumbnail in the strip.
- The GIF size estimate appears after opening a file or finishing a resize
  or effect; it used to say "sizing…" until the next click or key.
- A thumbnail's tooltip shows the frame's new delay right after it changes.
- The delay dialogs accept delays up to 65535 cs, as the sidebar does. A
  frame held longer than 60 s opened them clamped, and Apply saved the
  clamped delay.

## 0.1.5 — 2026-09-25

### Overlays

- Clicking an overlay's band in the strip picks every frame it covers, so the
  canvas and the sidebar edit it on all of them together instead of
  splitting off the frame on screen. The overlay editor now stays up while
  several frames are in scope, headed with how many frames the change will
  reach. Clicking a single thumbnail still narrows the edit to that frame.
- A stroke or outline colour picked while its width is 0 sticks. It used to
  snap back to the default, so a swatch clicked before raising the width
  never took effect.
- Dragging an overlay snaps its edges or centre onto the canvas edges and
  centre lines, with a dashed guide shown while it holds there — Impasto's
  canvas-guide snap. Corner resizes snap the dragged corner the same way.
  Toggle it from the grid button at the bottom of the tool rail, or with
  Ctrl+Alt+G. It is on by default and not saved between sessions.

### Canvas

- Picking an overlay turns the crop tool off and shows its outline and
  grips. With the tool armed, text clicked on the canvas or in the timeline
  was selected invisibly, so it looked like nothing happened.
  - Clicking an overlay's band in the timeline, or adding an overlay, leaves
    the crop tool even when a box is drawn.
  - On the canvas, a click on text picks it only before a box is drawn. With
    a box up, a press starts a new box, so a box can still start over text.
  - Clicking frame thumbnails keeps the box: zoom and crop-and-keep-size act
    on the selected frames, so picking frames is part of using the tool.

### Frames

- Dragging several frames together now moves the ones picked when a frame
  and its duplicate or pasted copy are both in the selection. Frames were
  found again by their pixel key, which a copy shares, so the second hop
  grabbed the copy just moved and left the picked frame behind.

### Import

- With an automatic frame rate and "drop 1 in N" on, the import dialog no
  longer refuses its own default plan. The rate was rounded up to one kept
  frame over the memory cap, which greyed out Import.

### Shortcuts

- Pressing Meta on its own while recording a shortcut waits for the real
  key, as Ctrl, Shift and Alt already did. It was saved as the shortcut.

## 0.1.4 — 2026-09-23

### Frames

- Smart remove thins a slow pan evenly instead of taking a run of frames in
  a row. It scored each frame once against its original neighbour, so a
  steady, small motion lost a contiguous stretch and the stretch's delay
  landed on one frame near the end — a 30cs hold and then a jump. Frames are
  now removed one at a time, each costed by how far it differs from the kept
  frame shown in its place and how long that frame is held. Identical frames
  still cost nothing, so a real pause still collapses to one frame.
- A delay typed into the sidebar stays on the frame it was typed for.
  Clicking another thumbnail without pressing Enter used to discard the
  typed value, or — when the next frame already held the old value — apply
  it to that frame the next time the field lost focus. The field is greyed
  out during playback, which rewrote it every frame.

## 0.1.3 — 2026-09-17

### About

- The menu's About item opens a dialog instead of being greyed out. Three
  sections, in reading order: **Details** (the crate's version and the
  repository), **Feedback**, and **Licenses** — Gifkino's own MIT, the
  GTK/libadwaita stack it links against, and the ffmpeg and gifsicle programs
  it drives, which are the copyleft ones the flatpak and the AppImage carry.
  Statically linked crates are not listed: a licence name in a dialog is not
  attribution, and their texts belong in the bundled notice file.
- Feedback offers the issue tracker first — it is the one that gets tracked
  and answered — and a one-minute form under it for anyone without a GitHub
  account. Each row says what it costs before the browser opens.

### Welcome screen

- The empty state's heading reads "Open Image" rather than "No document": it
  names what the page is for instead of the state the window is in. The
  description and the pill button keep their wording.

### Packaging

- Releases carry a third asset, `Gifkino-flatpark-x86_64.tar.xz`: the `/app`
  tree out of the same flatpak-builder run that produces `Gifkino.flatpak`,
  published for the FlatPark remote to stage as extra-data. FlatPark rebuilds
  nothing and rehosts nothing, so it previously had only the AppImage to
  repackage — a second, noble-built GTK stack inside a GNOME runtime, drifting
  from the bundle release by release. Both channels now ship one lineage: one
  binary, one ffmpeg, one gifsicle, one set of catalogs. `docs/release.md`
  records what the asset promises, and the release job fails if the tree is
  missing a helper or the catalogs.

## 0.1.2 — 2026-09-06
### Export

- Exporting shows the same frame-count progress bar as importing and
  resizing — "Exporting… {done} / {total} frames" — instead of silence
  until the done toast. The encoder reports each written frame; the total
  is known up front, so the bar fills rather than pulses. There is no
  cancel: stopping half-way would leave a truncated file on disk, and
  document edits stay allowed while it runs because the worker encodes a
  snapshot taken when the save dialog came back.

### Overlays

- Right-clicking an overlay's band under the strip offers to copy it onto
  other frames, above the delete that was already there. One item, aimed at
  what the strip already says: "Copy overlay to selected frames" while more
  than one frame is in scope, "Copy overlay to all frames" otherwise — so the
  frames are picked where frames are picked, and the menu never asks a
  question the timeline has answered. A gappy Ctrl+clicked selection gets a
  piece per run rather than one band swallowing the gaps, since an overlay
  carries a single contiguous range; a piece landing against the original
  folds into it, so copying onto the next frame along widens the band instead
  of stacking a duplicate on it. The copies go in beside the original in the
  z-order, not on top of the list, so a background shape copied forward stays
  behind the caption it was under. A copy with nowhere to land — the overlay
  already covers every frame asked for — says so instead of spending an undo
  step, and the original keeps its id, so the properties panel stays on the
  layer that was copied.

## 0.1.1 — 2026-09-05

### Scope

- Screen recording is out of scope rather than pending. The welcome screen's
  disabled Record button is gone, and with it `Caps::record_blocker`, the
  ffmpeg capture-source probe behind it, `Screen Recorder` and `Capture` in the
  desktop entry's keywords, and three translated strings. Every desktop already
  ships a recorder that writes an mp4, and this app imports mp4, webm and
  animated GIF — a large capture included, since import asks how it should fit
  and resizes it on the way in. A second recorder inside the editor would
  duplicate software the user has. The reasoning, and what a reversal would
  have to put back, is under "Recording, and why it is not here" in
  `docs/design.md`.

### Import

- The oversize import picker's custom size carries the resize dialog's "Keep
  aspect ratio" switch, linked the same way: typing in one field recomputes
  the other from the source's ratio as the keystrokes land, not only when the
  field commits, and the memory and GIF preview follow the same live number.
  The paired value is fitted to the field it lands in, so it stays even and
  inside the source size rather than showing a figure the decode would round
  away. The switch greys out with the fields while a preset resolution is
  picked, since a preset already carries its own pair.
- Memory is the only ceiling an import has. A second, hidden one capped every
  import at 2000 frames whatever it cost, so a long low-resolution clip was
  refused with a message blaming memory while the figure beside it read 6 MB —
  and "pick a smaller size", the advice it gave, could not help, since a
  smaller frame does not change a frame count. `ImportOptions::max_frames` is
  gone; `cap` is what the configured budget buys at the planned size, which is
  what the refusal has always claimed to be about.
- Every video import goes through the import dialog now, not only one that has
  to be shrunk: it is where the size, the rate and the new advanced options are
  chosen, and a clip that fits has the same questions to answer as one that
  does not.
- The dialog has an Advanced section, collapsed until asked for:
  - **Trim.** Import only part of the file, given either as timecodes or as
    frame numbers, both ends included. The section states what it is aiming
    at — "This video · 00:00:20.000 · 500 frames" — and the fields carry the
    clip's own start and end as their placeholders, so the range is on screen
    rather than found by overshooting. A time or frame past the end of the
    file is refused, not quietly pulled back to it. Times round to a whole
    centisecond, which is as fine as a GIF's frame delays can be. The decode
    seeks with `-ss` ahead of the input, so the part before the cut is never
    decoded. Each field has a `−`/`+` pair beside it that steps by the unit it
    is being read in — a second, or ten frames — from the end it stands for
    when it is empty, and clamped inside the file, so a trim can be nudged to
    where it belongs without typing a timecode or tripping the range check.
  - **Drop one frame in every N.** The Optimize menu's drop, done on the way
    in: the dropped frames never cost the memory the budget is counting, and
    the frames kept still cover the same stretch of time.
  - **Ignore the memory limit.** For this one import; the configured limit is
    left alone, and the raised ceiling also covers the splice the decoded
    frames land in.
  Each row explains itself through a question mark beside its label, on click
  or tap rather than as a hover tooltip, and the frame-drop field says what
  its number counts. The live preview sits above the form so it stays visible
  while the section is open, and it reports the span the trim leaves and the
  rate the frames will actually play at. A file that fits gets no advice line
  in the header: the fields are in front of the user and the preview prices
  them.

### Fixes

- The window stops at 480×400 instead of shrinking under its own chrome.
  Dragging it narrow took it below the width the content needs, and libadwaita
  answered with a warning per frame — "AdwToastOverlay exceeds
  AdwApplicationWindow width: requested 465 px, 360 px available" — while the
  toolbar painted clipped. Measured on the assembled tree, the editor's chrome
  needs 465×210 and the window with the import dialog over it 458×104. The
  floor goes out as a size request, which is what reaches the compositor, so a
  resize is clamped there rather than allowed past it.

### Translations

- The catalog coverage test reads the entries gettext wrapped across two lines.
  It took its msgids from lines starting `msgid `, so an entry whose first line
  is the empty `msgid ""` was discarded along with the header, and both
  multi-line strings in the template — the two canvas grip tooltips — were
  checked against no catalog at all. An added assertion fails if the template
  ever stops carrying a multi-line entry, which is what would quietly make that
  coverage meaningless again.
- A msgid that outlives the string it came from now fails a test. Coverage ran
  one way only, reporting entries a catalog was missing: delete a feature, skip
  `scripts/i18n.py`, and the template keeps an entry every catalog goes on
  translating for a string the app can no longer show. Dropping screen
  recording left three behind exactly that way. The new test reads
  `po/POTFILES.in` and requires every template msgid to still appear in a file
  that marks it.

## 0.1.0 — 2026-09-05

### Canvas

- The picture's edge is drawn on the canvas, and the margin around it is dimmed.
  The widget is wider or taller than the frame whenever the aspect ratios
  differ, and an overlay dragged into that margin is clipped out of every frame;
  it used to vanish with nothing to say why.
- Selection handles follow Impasto: a blue dot with a white ring at each corner,
  at a constant size whatever the zoom, and a resize cursor that turns with the
  content.
- Alt+drag rotates an overlay, Shift keeps the aspect ratio, and Ctrl resizes
  from the center. Hit tests, corner drags and the outline all read the box in
  its own frame, so a rotated overlay is grabbed where it looks. Hovering a grip
  shows the three modifiers as a tooltip, built from the keymap.
- The rotate cursor is Impasto's own `rotate-handle.svg`, embedded as a 32px
  PNG. GTK has no CSS cursor name for rotation, so it travels as a texture; a
  build that cannot decode it falls back to `grab`.

### Timeline

- Ctrl+wheel over the strip zooms the thumbnails; Ctrl+Up / Ctrl+Down and
  Ctrl+plus / Ctrl+minus do the same from the keyboard, and Ctrl+0 resets. The
  overlay bands scale with the thumbnails so their columns stay aligned. Zoom
  out to sweep a long document, in to pick a frame precisely.
- The strip's horizontal scrollbar sits in its own strip of space rather than
  floating over the bottom of the thumbnails and their frame numbers.
- Frames sit above the overlay bands rather than below them.
- The band area takes no space until there is an overlay, then grows a row at a
  time to five rows and scrolls behind the expander after that. The canvas keeps
  whatever is left instead of a fixed split.

### Scope

- Overlay edits now follow the scope control. Dragging, resizing or restyling a
  caption with `This frame` active touches only that frame: the overlay splits
  there, the edited frames becoming their own overlay with its own transform
  while the rest keeps what it had. An `All frames` drag still moves the whole
  thing, and the toast names which it was.
- Clicking a thumbnail seeks and drops the scope back to `This frame`. Sticky
  `All frames` past a click is how a one-frame drag turned into a hundred-frame
  edit; the chip and the strip tint make the revert visible.

### Fixes

- Adding a frame from an image works at all. The `image` dependency was built
  with no format features, so every PNG, JPEG and everything else answered
  "Could not read that image" — there was no decoder compiled in for any of
  the formats the file filter offered.
- Duplicating a frame no longer throws the timeline to another spot. The
  scroller's viewport follows the keyboard focus by default, and closing the
  frame menu — a popover parented to the strip, so a duplicate, delete or paste
  moves the focus out of it — had it scrolling off to wherever the focus landed,
  usually the first frame. Nothing in the strip takes the focus, so the viewport
  no longer chases it.
- Space toggles playback rather than adding an overlay. The window's key
  controller ran in the bubble phase, so whatever held the focus handled the key
  first — and GTK both activates a focused button on Space and parks the initial
  focus on the first focusable widget, which is the Text tool. The controller
  now runs in the capture phase, with text entries, text views and dialogs
  handed their keystrokes back. Toolbar buttons also no longer take focus on
  click, so Enter and the arrow keys keep meaning what the canvas means by them.
- Clicking a thumbnail showed the frame that was actually clicked, but
  highlighted the wrong one — the border always landed one frame behind. The
  frame's right-click popover has to be parented to the strip to show itself,
  and GTK counts a `set_parent()`'d popover as a real child right along with
  the thumbnails, so the playhead/scope/selection walk over the strip's
  children was off by one from the start. The walk now skips anything that
  is not an actual thumbnail cell.

### Toolbar

- Rectangle, ellipse and arrow share one split button in the left rail: the
  icon and a click both follow whichever shape was used last, and its dropdown
  opens a flyout to pick a different one. Text keeps its own button.

### Notifications

- A toast now only interrupts for an edit that reached every frame the
  document had — a resize, a document-wide crop, a zoom or shape edit scoped
  to "All frames". Anything narrower (a caption tweak, a single frame's delay,
  one frame deleted) already shows in the strip and the canvas, so the popup
  added nothing but noise.
- A toast for something with nothing to undo — the count a frame copy
  reports — carries no Undo button, which would have landed on whatever edit
  came before it.

### Frame operations

- "Set delay for all frames…" joins the frame menu, for setting every frame's
  delay at once instead of finding there is no menu entry for it.
- Drag a thumbnail onto another to reorder the timeline. A frame's own context
  menu adds "Move earlier", "Move later" and "Move to position…" for the same
  thing without a pointer.
- A frame's context menu can also add a frame decoded from an image file,
  spliced in right after it and resized to the canvas if it does not already
  match.
- Ctrl+X, Ctrl+C and Ctrl+V cut, copy and paste frames, on the frame scope:
  one frame, a selection, or the whole document. A paste lands directly after
  the frame on screen and keeps the clipboard, so the same run can go in
  twice; the clipboard holds frames with their delays rather than going
  through the system one, which has no format that carries a GIF frame's
  timing. Both frame menus and a frame's context menu list all three.

### Overlays

- The sidebar's layer list reads topmost-first, the way the layers stack on
  the canvas. It used to be bottom-up, so the row at the bottom was the
  overlay painted on top.
- Each row carries its own up and down carets and an X: a step through the
  z-order past the layer shown next to it, and a delete that acts on that
  row rather than on the selection. The carets are insensitive at the ends of
  the list. The red trash button in the overlay editor still deletes the
  selected overlay.
- The layer list scrolls past six layers and never shrinks below three, and
  the properties panel around it scrolls once the window is too short for
  it. A frame with a dozen overlays used to push the overlay editor, the
  crop buttons and the document summary off the bottom with no way to reach
  them. Picking a layer on the canvas or in the strip scrolls its row into
  view, so the selection is never off-screen.

### Import

- "Add frames from file…" in the File menu, and "Insert frames from file…" in a
  frame's own context menu, splice another file's frames into the timeline —
  images, GIFs and videos alike, at the end or directly after the frame that
  was right-clicked. Two clips can be mixed into one.
- A file that is not the canvas size asks how the two should fit rather than
  silently stretching what comes in. Four answers: stretch what is coming in,
  scale it to fit with transparency around it, or grow the canvas to the file
  and fit or stretch every frame already in the document onto it. Overlays
  follow the frames they were drawn on through all four. The resampling runs
  off the main thread with the same progress bar a resize uses, so growing a
  300-frame document to a bigger canvas does not freeze the window.
- Still images decode through the same entry point as GIFs and videos, so they
  splice in on a build with no ffmpeg and get progress and the fit chooser
  like everything else.

### Crop and zoom

- The three canvas-tool buttons are disabled until a crop box has actually
  been drawn, rather than as soon as nothing else is busy. Each explains
  itself in its own tooltip instead of a paragraph shared under all three.
- Zoom always acts on the frame on screen, not the scope control, which is
  what its label says: "Zoom and resize this frame only". "Crop and keep
  size" follows the scope like the frame-operations menu does instead:
  whichever frames it names — the frame on screen, a selection, or every
  frame. (It used to hardcode the frame on screen regardless of scope,
  same as zoom; selecting "All frames" and drawing a crop box still only
  cropped one. Fixed, and a regression test locks the contract in.)
- The new crop mode keeps the cropped region at its own size and place instead
  of scaling it back up to fill the canvas, blanking the rest of the frame to
  transparent — a frame can look smaller than the others without the document
  model needing a per-frame canvas size.
- "Crop all frames" and the per-frame crop mode are threaded like resize and
  zoom: a large document no longer freezes the window while every frame is
  copied, and the progress bar shows how far it has gotten.

### Frame selection

- Ctrl+click adds or removes one frame anywhere in the strip, so a selection no
  longer has to be a run. Delete and duplicate act on the set; reverse acts on
  what it spans.
- Shift+click takes the run between the anchor and the clicked frame, in either
  direction. The anchor survives, so shift-clicking again re-measures from it.

### Keybindings

- `canvas-rotate`, `canvas-keep-aspect` and `canvas-from-center` join
  `keybindings.conf` and the shortcuts window, under a Canvas group that
  captures a held modifier rather than a chord.
- A frame's right-click menu shows the shortcut beside each item it shares with
  the keymap — delete, duplicate, cut, copy, paste — and a rebind moves what it
  shows, the same as the tooltips. An unbound action shows nothing rather than
  an empty column.

### Translations

- German and Japanese drafts for the new strings, flagged `#, fuzzy` for review.
- `scripts/i18n.py` joins a marker call that rustfmt split from its literal.
  Seven msgids had dropped out of the template that way.
- German and Japanese drafts for the frame-operations, import, and crop/zoom
  strings above, flagged `#, fuzzy` for review.

### Optimize

- "Crop all frames…" joins the other optimize dialogs: a box with X, Y, width
  and height fields for the same document-wide crop the canvas tool applies.
  German and Japanese drafts for the new strings are flagged `#, fuzzy`.

### Long jobs

- Resizing no longer freezes the app. The per-frame resample runs on a worker
  thread, the progress bar (now in the toolbar, visible with a document open)
  counts frames, and the result lands as one undoable step when it finishes.
- Zooming a scope is threaded the same way. While either runs, the app stays
  interactive: overlays keep drawing and can still be edited (deleting a
  selected overlay included); frame-moving edits and the actions that open
  dialogs on top of them grey out until the work lands.
- Frame work guards against the edge cases: a resize is refused when its RGBA
  output would exceed the configured memory limit, a worker failure reports a
  toast instead of leaving the progress bar up, crop and zoom pad frames that
  are smaller than the canvas instead of panicking, and a crop box that starts
  in the canvas margin now selects only the pixels inside the image.
- Applying the crop-all dialog unchanged (full canvas) is a no-op rather than
  an empty "Cropped" undo step, and its width/height fields stay consistent
  with X/Y as the box is edited. Dialog response buttons are translated.
- GIF imports now count frames in the progress bar as they decode; the GIF
  header carries no frame total, so the bar pulses rather than filling.
- A running import can be cancelled from an X beside the bar. The stop flag
  ends the decode between frames for both pipelines — the ffmpeg child is
  killed, the GIF decoder stops reading — and nothing is loaded; a cancelled
  import is not a failure, so it says nothing.

### Name

- The application is called **Gifkino**, and the crate, the binary, the
  application ID, the config directory and the catalog directory all spell it
  the same way. `Gifkino` is a closed compound built the way `Daumenkino` is,
  so it reads as a name rather than as the phrase "a GIF editor"; the German
  form would hyphenate after the initialism (`GIF-Kino`), which a binary name
  cannot use.
- The window title is now the literal `Gifkino` rather than a translated
  string. A proper noun has no translation, and the old msgid let a locale
  rename the application — `de` shipped "GIF-Editor", `ja` "GIF エディター".
  "GIF" and "editor" stay searchable through the desktop entry's
  `GenericName`, `Keywords` and the metainfo summary, which do get translated.
- Old state does not carry over: settings move from
  `~/.config/gif-editor/settings.conf` to `~/.config/gifkino/`, and the same
  for `keybindings.conf`. Nothing has shipped, so there is no migration path
  and none is written.

### Packaging

- The app ships as a flatpak and as an AppImage, built by
  `.github/workflows/release.yml` and attached to a `v*` tag. Both carry
  ffmpeg, ffprobe and gifsicle, so import and the optimized export work on a
  machine that has none of them installed.
- The application ID is `io.github.zbcoding.Gifkino`, and the icon resource
  prefix moved with it. The first ID, `io.github.gif_editor`, named a GitHub
  account that does not exist, which Flathub review rejects.
- The flatpak builds on the GNOME 50 runtime. Only GTK 4.14 and libadwaita 1.5
  APIs are called, gated by the feature flags in `Cargo.toml`, so the runtime
  can move forward without the code following.
- The AppImage is built on Ubuntu 24.04, whose GTK is exactly the 4.14 baseline
  the bindings target. That puts its glibc floor at 2.39 and its ceiling
  nowhere: it runs on 24.04 and everything newer.
- Added a desktop entry, AppStream metainfo, an application icon and an MIT
  `LICENSE`.
- The application icon is three stacked image cards under a K for kino, drawn
  as `xdg/io.github.zbcoding.Gifkino.svg`: the flatpak installs it to
  `hicolor/scalable/apps` and the AppImage build rasterizes it at 512, 256,
  128, 64 and 48. The K is stroked geometry rather than `<text>`, because
  nothing rasterizing the icon is guaranteed the font.
- `scripts/install-user.sh` installs the desktop entry, metainfo and icon into
  `~/.local/share` and symlinks `~/.local/bin/gifkino` at the release build,
  with `--uninstall` to undo it. A development build run straight out of
  `target/` gets a placeholder icon in the taskbar: the desktop matches a
  window by its app_id to an installed desktop file, and from there to an
  installed icon, so with nothing installed there is nothing to match.
- An AppImage run installs its own desktop entry and icons into
  `~/.local/share` on first launch, so the window carries this application's
  name and icon instead of a placeholder. `--uninstall-desktop` removes them,
  `--install-desktop` does it on demand, and `GIFKINO_NO_DESKTOP_INTEGRATION`
  turns the first-run step off. Moving or renaming the AppImage rewrites the
  entry on the next run rather than leaving one that launches nothing.
  Installing it from the application is a deviation from the AppImage
  convention, where the image only carries these files and an integrator
  (AppImageLauncher, appimaged, a software centre) copies them onto the host.
  Following the convention alone is what leaves a double-clicked AppImage with
  a placeholder, so the first run covers for a missing integrator and defers to
  a present one: an `appimagekit_*` entry for this application means the
  integrator owns it and the app adds nothing, rather than putting Gifkino in
  the menu twice.

  A Wayland client can hand its icon straight to the compositor, but GTK only
  implements xdg-toplevel-icon from 4.20 and the AppImage bundles Ubuntu
  24.04's GTK 4.14, so that route is closed to it - and the compositor cannot
  read the icon inside the AppDir, being a different process. X11 sessions
  never had the problem: GTK 4.14 sets `_NET_WM_ICON` from the icon theme,
  which resolves in-process because AppRun puts the AppDir's share tree on
  `XDG_DATA_DIRS`. The flatpak never had it either, since flatpak exports the
  entry and the icon to the host itself.
- The AppImage's `.DirIcon` is a real 256px PNG rather than a symlink to the
  scalable icon, which is what linuxdeploy leaves behind whatever
  `--icon-file` says. It is the icon a file manager draws for the `.AppImage`
  file itself, and the AppDir specification asks for a PNG in a standard size
  because nothing reading it is obliged to rasterize an SVG. The build fails if
  it is ever not a plain PNG again, since the cost is only a wrong icon on one
  file and no build would otherwise notice.
- The desktop entry's `Exec` carries a plain `%f`. flatpak's exporter is what
  writes the `@@ %f @@` file-forwarding markers: it rewrites the line, adds
  `--file-forwarding` to the command it generates, and refuses to install an
  app that ships the markers itself ("Invalid Exec argument @@"). Carrying them
  also handed a literal `@@` to the binary as the file to open for anyone whose
  entry came from `scripts/install-user.sh`, which copies it to the user prefix
  verbatim.
- The icon's own notes sit inside its `<svg>` element rather than above it.
  gdk-pixbuf identifies an image by sniffing the head of the file for the
  opening tag — 256 bytes on Ubuntu 24.04 — so a comment block in front of it
  made `appstreamcli compose` read a valid icon as an unrecognized format and
  fail the flatpak build ten minutes in. Every direct librsvg consumer,
  `rsvg-convert` in the AppImage build included, had taken the same file
  happily, which is why only one of the two packages ever complained.
