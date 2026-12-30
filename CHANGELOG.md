# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.16.0] - 2026-12-31

### Added

- `TabStyle` (`widgets::{Tabs, TabStyle}`): the tab bar's active-tab
  marker is now configurable — `Underline` (the existing default, a
  `border_focus` cell strip on a two-row bar), `Pill` (the selection
  pair filled across the active pad, one-row bar) or `Minimal` (bold
  ink alone, one-row bar). Pick with `Tabs::style(..)`; every preset
  draws from theme tokens, so themes restyle all of them.

### Changed

- PNG captures are antialiased by default: `PngOpts::default()` scale
  moved from 1 to 2, and scale ≥ 2 now draws text from a new embedded
  16x32 DejaVu Sans Mono table carrying the rasterizer's own coverage
  as 4-bit alpha, blended per pixel — captures read like a terminal
  instead of a one-bit bitmap. Pass `scale: 1` for the old compact
  one-bit artifact; both stay byte-deterministic. The tiling ranges
  (box drawing, blocks, braille, sextants) are geometric as before.
- The capture glyph set grew the agent-console vocabulary: `✳ ✶ ❮ ❯`
  joined both font tables, and `⎾ ⎿` (dentistry corners) and `⏺`
  (record disc) draw geometrically — previously all seven fell to the
  placeholder box.

## [0.15.0] - 2026-12-30

Pointer feedback — the terminal cursor adapts to what is under it —
and a new extension crate: `abstracttui-iso`, isometric tile scenes
(the 2D game lane). The existing extension crates move to 0.14.0 for
the new engine floor, with no API change.

### Added

- **Pointer feedback** — the mouse pointer now adapts to what is under
  it: the hand over anything clickable (buttons, links, action spans,
  list rows, tabs, menu items, fold headers), the I-beam over editable
  text, the open hand over a window header (closing while dragging),
  and the matching resize arrows over window frame grips and
  `SplitPane` dividers. Two delivery lanes: on terminals that speak
  the kitty-defined OSC 22 protocol (kitty, WezTerm, Ghostty, foot —
  `Capabilities::pointer_shapes`) the REAL pointer image changes, on
  by default; terminals without the protocol (Apple Terminal, iTerm2,
  VS Code, Windows Terminal, xterm…) cannot change the pointer image
  at all, so apps may OPT IN to a software pointer with
  `app::set_software_pointer(true)` (default OFF) — the engine then
  draws the feedback into the cells: the resize arrow (`↔ ↕ ↘ ↙`) on
  grips, a move cross (`+`) on drag surfaces, reverse video on
  clickable/editable spots, nothing over plain content. Resolution is
  semantic-first —
  access roles, drawn action spans and link cells the engine already
  records answer for built-in widgets and for apps using
  `mark_action`/`print_action` with **zero annotation**. For custom
  chrome with no semantic to read, `Element::pointer(shape)` declares a
  fixed `ui::PointerShape` and `Element::pointer_region(f)` a
  position-dependent one. The shape resolved at a press stays locked
  until release, so a resize arrow never flickers while the drag
  outruns the frame; suspend and teardown put the platform arrow back.
  `cargo run --example windows -- --software-pointer` shows the
  software lane.
- **`abstracttui-iso` 0.1.0** — a new extension crate (ADR-0004 sibling,
  public core API only): isometric tile scenes — the 2D game lane.
  Diamond-grid maps with per-tile elevation (`IsoMap`), an anchored
  sprite atlas with clipped alpha-over blitting (`TileSet`,
  `blit_over`), the 2:1 projection with ground-level unprojection
  and picking (`IsoCamera`), deterministic
  painter's-order rendering with honesty counters (`render`,
  `RenderStats.missing` names every in-view kind the atlas lacks), a
  fixed-timestep `Ticker` with a catch-up cap, and `IsoView` — the
  scene as a pure-over-props widget in the `Viewport3D` mold (mosaic
  presentation with optional supersampling — rendered at n x the cell
  grid and box-averaged down, antialiasing the scene in ANY terminal —
  `on_tile` press/drag/release with pointer capture, deduped
  `on_hover`, `on_wheel`, `stats_into`). The new `iso`
  example is a Populous-style island sandbox: procedural terrain with
  cliff-skirt art painted in code, mouse sculpting (raise/lower,
  drag paints), wandering walkers, hover highlight.
  `cargo run --example iso` (add `--software-pointer` for hover
  highlights in conventional terminals).

## [0.14.0] - 2026-12-30

Windows: movable, resizable, minimizable panels inside the terminal —
a window manager over the overlay compositor — plus an animated fold
for `Disclosure` and two disposal-safety conveniences the downstream
consoles asked for. The extension crates move to 0.13.0 for the new
engine floor, with no API change.

### Added

- **`app::Windows`** — draggable windows over the page. `Windows::new(cx,
  &overlays)` opens a manager; `Window::new("title").at(rect).content(|cx| …)
  .open(&windows, cx)` puts a framed, header-barred window on screen that
  can hold any view. The header carries minimize `─`, maximize `□` (restore
  `❐`) and close `✕` buttons and drags the window anywhere (pointer capture
  holds the drag outside the frame; dragging a maximized window restores it
  under the cursor). Frames resize from the side strokes (one axis), the
  bottom row (height) and the corners (both axes), pinning at a 12×2
  minimum with the usual moving-edge strategy. Double-clicking the title
  toggles maximize/restore, and springs a minimized bar back to where it
  came from. Clicking anywhere raises;
  keys follow the raise; a minimized window collapses to its header bar
  and holds no focus. `WindowHandle` drives everything programmatically
  (`raise`/`minimize`/`maximize`/`restore`/`close`/`set_bounds`/`bounds`/
  `mode`), `on_close` fires exactly once however the window dies, and
  windows live in their own z-band (100–899) below modals and toasts.
  `cargo run --example windows`.
- **`Disclosure::motion(Duration)`** — the animated fold. The body eases
  open and shut (EaseOut) instead of snapping; intent stays instant
  (glyph, a11y row and `on_toggle` fire at the click) while the rows fly;
  a folding body stays mounted until the flight lands, then unmounts;
  `motion(Duration::ZERO)` is the instant path, byte for byte. The demo
  window "health" folds its details this way.
- **`Scope::after(delay, f)`** — a one-shot timer owned by its scope: the
  callback runs only if the scope is still alive at the deadline, so a
  toast outliving its tab or a debounce whose pane closed silently does
  not fire instead of touching disposed nodes.
- **`Toast::WRAP_CAP`** — the toned-chip wrap cap (44 columns) is now a
  published constant, so message composers can predict the fold.
- **`LayerHandle::set_bounds` / `set_z` / `z`** — overlay layers can now
  be moved, resized and restacked live; `Overlays` routes mouse drag and
  release to the layer tree holding pointer capture even outside its
  bounds, which is what makes window dragging and resizing feel right.

### Fixed

- A window body whose content wants more rows than the window has now
  clips at the frame instead of letting flex crush the first one-row
  children (labels) to nothing: window content keeps its natural height
  and the frame is the viewport onto it.
- `List` rich rows (`rich_items`) now truncate like their plain twins
  instead of word-wrapping and showing the first wrapped segment: a
  leading whitespace span survives (a `"  "` marker gutter stays
  aligned across plain and rich rows) and overflow cuts at the column
  with an ellipsis, never at a word boundary short of it. The new
  single-line shaping is public as `RichLine::truncate_ellipsis`
  (span styles preserved; the ellipsis wears the cut span's style).

## [0.13.0] - 2026-12-30

The professional-app layer: a command palette over the actions registry,
menu chrome that is visible in every theme, pointer-following popups on
real terminals, gradient text ink, and panel chrome you can click
(stroke actions riding `Block` borders). The extension crates move to
0.12.0 for the new engine floor, with no API change.

### Added

- **`app::CommandPalette`** — the searchable list the `Actions` registry
  was built for: a modal, keyboard-first palette over every registered
  action, chords right-aligned. Typing filters by fuzzy subsequence, best
  match first, with the matched letters inked; Up/Down/Home/End/Page
  keys, the wheel and the pointer move the bar; Enter or a click closes
  the palette, then runs the action; Escape or an outside press runs
  nothing. `cargo run --example palette`.
- **Gradient text ink.** `render::paint::ink_gradient` ramps a
  `GradientSpec` through the foreground of text already painted;
  `InkRamp` with `StyledCanvas::print_ink` does it from a draw closure;
  `BigTextStyle::ink_gradient` does it for big text. Ends are inclusive
  (first cell = first stop, last cell = last stop), grounds and glyphs
  are untouched, and nothing repaints per frame. The `effects` example
  has a gradient headline.
- **`border_raised` token** (`TokenSet::border_raised`,
  `TokenId::BorderRaised`, 37 tokens now) — the stroke for boxes on
  `surface_raised`, derived per theme and audited at 3:1 there.
- **Five professional themes** — `abstract-graphite` (neutral
  monochrome dark, steel-blue accent), `abstract-oxford` (navy + brass),
  `abstract-pine` (racing-green console), `abstract-porcelain` (neutral
  office light) and `abstract-sage` (gray-green reading light): 31
  built-in themes now. Authored seeds ride the same derivation and
  audit pipeline as every port — contrast floors, decisive grounds,
  raised-border visibility, chart separation and syntax floors all
  hold with zero new audit exceptions, and none of the five collapses
  a ground pair at 256 colors.
- **Block stroke actions** — interactive ` label ` runs riding a
  panel's border strokes: `Block::title_action(label, id)` (top stroke,
  left of the ✕ when closable) and `Block::footer_action(label, id)`
  (bottom stroke's right end), activations delivered to
  `Block::on_action` by id; `Block::focusable()` adds keyboard reach
  (Tab, then ←/→ + Enter, the engine's action cursor). Narrow strokes
  drop whole runs, later-declared first, and the title/footer text
  yields to the runs that stay. The `panels` example wires the outer
  frame's runs to a live footer readout.

### Changed

- **`BigTextStyle` stays `Copy` with a gradient set**:
  `ink_gradient(&GradientSpec)` holds the stops inline
  (`gfx::bigtext::InlineGradient`, up to 8 stops; longer specs are
  resampled to 8 evenly spaced stops). Code that builds a `BigTextStyle`
  or `TokenSet` with every field spelled out needs the new field, and a
  strict `theme::register` of a hand-assembled `TokenSet` also audits
  `border_raised`. Themes made with `Palette::derive` get it for free.
- Option labels too long for their popup end in an ellipsis inside the
  row instead of running over its edge — and a chord hint keeps its
  right-aligned seat: the label yields, never the shortcut.

### Fixed
- **A toast outliving its scope no longer panics the turn.** The expiry
  timer (`after(duration, …)`) wrote `closing`/`progress` unconditionally;
  when the owning scope died first (early dismissal, a closing modal,
  teardown) the write hit a disposed signal and `run_due_timers` panicked
  mid-`Driver::turn`. Present since at least 0.8; found by a downstream
  adoption probe, reproduced deterministically, and pinned. The closure
  now checks `closing.is_alive()` first.

- **The menu border is visible in every theme.** `ContextMenu` drew its
  box in `border`, which is tuned to `bg` and nearly matched
  `surface_raised` in several themes, the default included.
- **Popup rows follow the pointer in real terminals.** The highlight
  needs motion reports without a held button (mode 1003), and a default
  session runs in 1002. The driver now switches to 1003 while an owned
  popup is open and puts the previous mode back when the last one closes.
  `RunConfig::hover_ink` is not needed for it, and a session that turned
  the mouse off is left alone.
- Quitting while a menu or other owned popup is open no longer panics
  when its `on_dismiss` writes to app state: popups end before the app's
  signals are freed.
- Hovering a row in a scrolled popup list no longer scrolls the list
  under the pointer.
- An action that unregisters itself (or others) while running no longer
  puts its callback back into a neighbour's slot: `Actions::run` restores
  the callback by name, or not at all.
- Resuming from a job-control suspend (the app's Ctrl+Z) re-arms
  pointer-motion reporting for a popup that is still open, even when the
  app had handed the pointer to the terminal before the stop.

## [0.12.0] - 2026-12-29

Workspace chrome and clickable text: resizable split panes, a
virtualized tree view, and hyperlinks that work — markdown and rich-text
links now reach the terminal as real OSC-8 hyperlinks where the terminal
supports them, and reach YOUR APP everywhere via click hit-testing.
Fully additive: no existing API changed shape. The extension crates move
to 0.11.0 for the new engine floor, with no API change.

### Added

- **`SplitPane`** — resizable docked splits: two children, vertical or
  horizontal, with a 1-cell divider you drag (pointer capture holds the
  drag outside the strip) or focus and nudge with arrows (Shift ×5);
  Enter collapses the second pane and restores it. The split position is
  app-owned state — `.position(Signal<Option<i32>>)`, `None` solves to
  half and backfills — so it persists and restores in one line. Min-size
  floors per side re-clamp on every drag, nudge and viewport resize;
  children stay mounted across resizes; splits nest.
  `cargo run --example splits`.
- **`Tree`** — virtualized hierarchy with keyed nodes and lazy children:
  the classic file-explorer vocabulary (Up/Down browse, Right expands or
  enters, Left collapses or jumps to the parent; Enter/Space toggle a
  branch, Enter activates a leaf; click toggles, double-click
  activates), `▸/▾` fold glyphs, and flatten-to-list virtualization that
  stays flat at ten thousand nodes. Fold and selection state live in
  `TreeState`, keyed by stable node keys, so a data rebuild keeps your
  place; `expanded_keys()`/`set_expanded` make fold state a two-line
  save/restore. Branch children can load lazily on first expand; a
  loader may even write fold state — the write lands next frame.
  `cargo run --example tree`.
- **Clickable hyperlinks.** Links authored with `Span::with_link` (and
  every markdown link) now flow through the widget draw path: cells
  carry the link id, the presenter emits OSC-8 wherever the terminal
  proves support, and nothing is emitted where it doesn't. Activation is
  app-side and works on EVERY terminal: `RichTextView::on_link`,
  `MarkdownView::on_link` and `Feed::on_link` fire with the URI on
  click; `Element::on_link`/`on_link_hover` and `EventCtx::link()` are
  the engine-level seam; `UiTree::link_rect`/`link_targets` serve tests
  and automation. Hit rects respect clipping and scroll, and hover
  stays truthful across wheel scrolls. `cargo run --example links`.
- **`EventCtx::request_repaint_rect(rect)`** — targeted damage from an
  event handler (the rect-sized sibling of `request_repaint`): hover
  chrome can repaint one strip instead of the whole screen.
- **Four new examples** — `splits`, `tree`, `links` (all three compose
  with the pane rings and click-to-focus from 0.11.0), and `menu`:
  right-click context menus on list rows, pairing
  `List::on_context_menu` with `ContextMenu` — the owned action menu
  opens at the pointer (Shift+F10 for the selected row), carries stable
  action keys and disabled items, and dismisses on Escape or an outside
  press without acting below.

### Changed

- **`ContextMenu` wears a border box and the highlight follows the
  pointer.** The menu panel draws a rounded border in `border` ink
  over `surface_raised`, and the full-width selection bar now
  tracks mouse hover as well as the arrow keys — in every popup face
  that shares the option rows (`Select`, `Combobox`, `MultiSelect`),
  moving the pointer over an enabled row moves the highlight, the way
  desktop menus behave.
- **`Block::shadow` paints a half-cell strip** — `▌`/`▀`/`▛` ink over a
  transparent background, hugging the panel's right and bottom edges —
  instead of a full-cell opaque band. The shadow reads as depth rather
  than a second border, and the uncovered half of each cell keeps what
  is beneath. Same `shadow_ground` token, same one-cell chrome
  reservation; no caller changes.
- **Examples take `--theme <id>` as a command-line flag** (e.g.
  `cargo run --example hello -- --theme rose-pine`) instead of the
  `ABSTRACTTUI_THEME` environment variable, and the dashboard takes
  `--fixed-clock <secs>` instead of `ABSTRACTTUI_FIXED_CLOCK` /
  `ABSTRACTTUI_START_THEME`; `splash` picks its source with the
  existing `--3d`/`--2d` flags only. Configuration travels as
  parameters; `ABSTRACTTUI_NO_SPLASH` remains, as the suppression
  gate in the `NO_COLOR`/`TERM=dumb` family. Apps wire the same thing
  with `set_theme_by_id` from their own flag or settings page.

### Fixed

- `EventCtx::request_repaint` called from a MouseEnter/MouseLeave/
  FocusIn/FocusOut handler now takes effect — these target-only
  deliveries previously discarded the damage request.

## [0.11.0] - 2026-12-29

Toasts with types, panels with footers, and a selected-pane ring the
engine maintains: notification chips now speak the semantic vocabulary
(info/ok/warn/error), stack instead of overprinting, and wrap long
messages; `Block` gains a bottom-stroke footer, a dashed border family
and a LIVE focus ring (`focus_within_signal` + `focused_border` — one
signal, no dyn_view, no remount) with window-manager click-to-focus
(`click_to_focus`: press anywhere in a pane to select it); the flex
solver completes the CSS justify vocabulary. Additive in behavior — existing code renders
byte-identically — but new variants on two exhaustive public enums
make this a minor release. The extension crates move to 0.10.0 for the
new engine floor, with no API change.

### Breaking / upgrade

- **`BorderKind` and `Justify` gained variants** (`Dashed`;
  `SpaceAround`/`SpaceEvenly`). Exhaustive `match`es over either enum
  need new arms; nothing else changes.

### Added

- **Typed toasts.** `Toast::info` / `ok` / `warn` / `error` (and the
  explicit `Toast::show_tone` / `show_tone_with_motion`) — notification
  chips wearing a `▌` tone bar and a glyph (`ℹ ✓ ▲ ✕`) in the semantic
  ink (the `Tone` vocabulary `Badge` already speaks), the message in
  `text` on `surface_raised`, per-tone default durations (4/3/6/8 s —
  calm news leaves sooner, failures stay readable), and word-wrap onto
  continuation rows for long messages. `Toast::show` remains the
  neutral one-row accent chip, unchanged.
- **Toasts stack.** Simultaneous toasts rest one under another in the
  top-right (one blank row between chips) instead of overprinting, and
  close rank when one departs. Every toast face participates; parked
  chips still cost zero.
- **`Block::footer(text)` + `Block::footer_align`** — footer text
  riding the BOTTOM stroke (the conventional home for key hints), same
  ink and truncation rules as the title, right-aligned by default.
- **`BorderKind::Dashed`** — light triple-dash strokes with plain
  corners: the quiet frame for secondary panels (drafts, previews,
  drop zones).
- **`Justify::SpaceAround` / `Justify::SpaceEvenly`** complete the CSS
  justify vocabulary on the flex solver (largest-remainder integer
  split, so rows still tile exactly; a single child centers).
- **`Element::focus_within_signal`** — the tree's `:focus-within`: the
  engine keeps a bound signal true while focus is anywhere in that
  subtree (maintained by the focus transition's path diff across Tab,
  clicks, spatial navigation and `set_focus`; a `Dyn` rebuild that
  drops focus clears it), and damages the element's rect on every flip
  so chrome can restyle by peeking the signal in its draw closure —
  no remount, the focused widget undisturbed.
- **The live selected-pane ring** — `Block::focus_within_signal(sig)`
  wears the focus ring whenever focus is anywhere inside the block
  (one signal, zero app bookkeeping), and `Block::focused_border(kind)`
  adds a WEIGHT change on selection (Rounded at rest → Heavy selected).
  The content inset is reserved once for whichever ring state draws
  strokes, so children never shift when focus arrives.
- **Click-to-focus panes** — `Element::click_to_focus()` (surfaced as
  `Block::click_to_focus()`): a press anywhere in the subtree that
  lands on non-focusable space — padding, gaps, the border, the
  title — moves focus INTO the pane, window-manager style, instead of
  changing nothing. With `Element::focus_memory()` the press restores
  the pane's last-focused widget; without it, the first focusable. A
  press directly on a focusable widget still focuses that widget, and
  a press in an already-selected pane changes nothing. Selecting a
  pane no longer requires aiming at a control.
- **Three new examples** — `toasts` (the typed faces, the stack, the
  wrap), `panels` (the five border families, stroke titles and footers
  at every alignment, focus ring, shadow lift, the justify vocabulary)
  and `pane_focus` (four panes, the engine-maintained ring,
  click-anywhere pane selection, Alt+arrow spatial pane jumps; its
  settings pane holds three focusables under one steady ring). The prelude now also exports `Tone` and
  `TitleAlign`.

## [0.10.0] - 2026-11-17

A prompt-shaped composer by default: a `TextArea` paints no side strokes,
so its caret sits right after a host-drawn leader such as `❯ `. This
changes how every `TextArea` looks, so it ships as a minor release: read
"Breaking / upgrade" first. The extension crates move to 0.9.0 for the
new engine floor, with no API change.

### Breaking / upgrade

- **A `TextArea` draws no side strokes by default.** The text, caret and
  placeholder start in the first column (after any `inset`), and the wrap
  width gains the two stroke columns, so a prompt's caret sits right after
  a host-drawn leader such as `❯ `. `ChatPanel`'s composer follows. Call
  `.strokes(true)` to keep the `▐ … ▌` frame. `TextInput` is unchanged.

### Added

- **`TextArea::strokes(bool)`** turns the side strokes on or off (default
  off). The new `prompt_line` example shows both shapes.

## [0.9.0] - 2026-11-17

Modals you can see, and an avatar that no longer erases the text around
it. The modal backdrop changes how every `Modal` looks, a documented
behavior, so this ships as a minor release (0.9.0): read "Breaking /
upgrade" first. The extension crates move to 0.8.0 for the new engine
floor, with no API change.

### Breaking / upgrade

- **A `Modal` now has a solid panel and dims the page behind it.** The
  panel ground is `surface_raised` (the popover ground) instead of the
  translucent `overlay` scrim, which let the page show through the panel.
  A full-screen backdrop under the panel dims everything outside it with
  the `overlay` scrim; the page's text stays in place, veiled. An opaque
  plate under the panel means the page never shows through, even where
  the panel's content paints a translucent color. `ChoicePrompt` and the
  keymap help ride the same backdrop. To keep the page at full brightness,
  call `modal.set_scrim(false)` (the panel stays solid). Content that
  painted its rows with the `overlay` token should paint them with
  `surface_raised`, or leave them unpainted: `overlay` now composites over
  the plate and reads darker than the panel.

### Added

- **`Modal::set_scrim(bool)`** turns the backdrop's dimming on (default) or
  off. The backdrop goes with the panel on every close path: `close`, the
  outside press, or removing `modal.layer()` directly.
- **`StyledCanvas::tint(point, color)`** and **`Surface::tint`** composite a
  translucent color over a cell and keep its character, the tool for soft
  overlay art (a glow, a shadow) that must not erase what it covers. On an
  overlay layer's empty cell the tint stays glyph-less, so the compositor
  veils the layers below. A custom `StyledCanvas` that does not override it
  falls back to a plain cell write.
- **`Avatar::tint_below(coverage)`** and **`AVATAR_TINT_BELOW`** (0.5): see
  the avatar change below.
- **Two interactive examples.** `modal_backdrop` opens a modal, a stacked
  modal and a `ChoicePrompt` over a busy page, with the scrim toggle.
  `avatar_overlay` floats the avatar over a busy transcript with live
  controls for the tint threshold and the glyph mode, and `0` for the old
  behavior side by side.

### Changed

- **A transparent `Avatar` keeps the text around its artwork readable.**
  With `transparent_background(true)`, faint cells (the glow, antialiased
  edges: strongest coverage below `tint_below`, default 0.5) now tint the
  text beneath instead of replacing it with a mosaic character. Only cells
  with real ink replace the character there. `tint_below(0.0)` restores
  the previous behavior.

## [0.8.1] - 2026-11-16

A patch: a mouse click now skips the boot splash, and a new terminal verb,
`Terminal::set_mouse_mode`, makes that possible in any session. Nothing to
change in your code; the extension crates stay at 0.7.0.

### Fixed

- **A mouse click now skips the boot splash, like a key.** The splash
  player always counted a press or wheel as a skip, but a terminal reports
  no click unless mouse tracking is armed, and an app that entered its boot
  session with `MouseMode::Off` got a splash only a key could end.
  `boot::TerminalIo` now arms press reporting for the splash's lifetime and
  puts the session's own mode back when it is finished or dropped. The
  click's release (and any drag) is consumed with it, so the app never
  receives a release without its press.

### Added

- **`Terminal::set_mouse_mode(MouseMode) -> Result<MouseMode>`** changes a
  live session's mouse tracking mode and returns the mode it replaced.
  Like `set_kitty_keyboard`, it updates the session's accounting: `leave`
  disarms whatever is armed, suspend re-arms the current mode, and the
  panic-hook restore disarms a mode armed after enter. Implemented by
  `UnixTerminal`, `WindowsTerminal` and `testing::CaptureTerm`; the trait
  default refuses with `Error::Unsupported`, so custom `Terminal`
  implementations compile unchanged.

## [0.8.0] - 2026-11-10

A minor bump: `@` mention chips and a structured send in the chat composer,
named authors on chat rows, the ready avatar designs, and new pointer defaults
for modals and text inputs. Two changes break code or behaviour that 0.7.1
documented (ADR-0001 counts a documented-behaviour change as a break), so
upgrade deliberately: see "Breaking / upgrade" first. The extension crates move
their dependency floor to `0.8`, releasing as `abstracttui-graph` 0.7.0 and
`abstracttui-mermaid` 0.7.0 in the same tag.

### Breaking / upgrade

- **A press outside a `Modal` closes it.** Only the top modal closes, and the
  press is swallowed: it never also reaches the widget under the pointer. In
  0.7.1 the press was only swallowed and the modal stayed open. A modal that
  must be answered through its own controls (a blocking prompt or a decision
  gate) calls `modal.set_close_on_outside(false)`; `ChoicePrompt` already does.
  A modal that guards unsaved changes on Esc must guard the outside press too:
  either opt out as above, or route the press through the same guard with
  `overlays.on_outside_press(modal.layer(), ...)`, which replaces the default
  rule. An app that tracks "a modal is open" in its own state should read
  `modal.layer().is_alive()`, or install its own outside-press hook, because an
  outside press now closes the modal without going through the app's closer.
- **`ChatMessage` has a new public field, `authored_by: Option<ChatAuthor>`**
  (default `None`). Code that builds messages with `ChatMessage::user(...)`,
  `ChatMessage::assistant(...)` and the builder methods compiles unchanged; a
  struct literal must add `authored_by: None`. A row without an author renders
  exactly as before.
- **Upgrade all three crates together.** Requirements on `"0.7"` /
  `"0.7.1"` do not pick up 0.8.0. Use `abstracttui = "0.8"`,
  `abstracttui-graph = "0.7"` and `abstracttui-mermaid = "0.7"`. Neither
  extension crate's own API changed.
- The other documented-behaviour changes below need no code change, but you
  will see them: the wheel scrolls a modal's content wherever the pointer is,
  a click in a `TextInput` moves the cursor, and `Avatar` draws `watch-halo`
  when no style is set.

### Added

- `@` mentions as inline chips. `Completion::mentions('@', candidates)` opens a
  popup over the host's `MentionCandidate { id, name, kind, hint }` list
  (`MentionKind::Entity` or `Agent`, filtered by name or id). Accepting a row
  inserts one chip through `TextAreaState::insert_mention`. The chip shows
  `@name` in its own style, Backspace or Delete removes it whole, and the caret
  cannot enter it. `TextAreaState::submission()` returns
  `ComposerSubmission { text, mentions }`: chips spelled `@name` in `text`, and
  `Mention { id, name, kind, index }` in text order. A typed `@word` that was
  never picked stays text.
- `ChatPanel::mentions(candidates)`, `ChatPanel::on_send(|&ComposerSubmission|)`
  and `ChatPanel::mention_notices(signal)`: the same chips in the chat
  composer, a structured send, and a one-time notice per session and name in
  the send row, "Castor will read this conversation's history."
  `history_notice(names)` returns that sentence for hosts with their own
  composer.
- `ChatMessage::authored_by(ChatAuthor)`, with `ChatAuthor { kind, name,
  entity_id, identity_ref, avatar: Option<AuthorAvatar { style, color }> }`, the
  gateway turn's `author` object. The heading reads `● Castor · entity`: an
  entity's mark in its avatar colour, `✦` for an agent, no mark for a person,
  and a muted kind tag. `theme::derive::identity_ink` turns an `#rrggbb`
  identity colour into a mark ink that stays readable on its ground.
- `avatar_ready_styles()` (the `avatar` feature): the avatar designs a user may
  choose from, the seven ready ones (`watch-halo`, `watch-rings`, `watch-wave`,
  `watch-well`, `watch-murmuration`, `watch-hover`, `iphone-weave`), in catalog
  order. Pickers, cycling shortcuts and defaults offer only these; every other
  design is experimental and still renders when the host sets it explicitly.
  `AVATAR_DEFAULT_STYLE` is `watch-halo`.
- `Modal::set_close_on_outside(bool)`: whether a press outside the panel
  closes the modal. Default `true`. A modal that must be answered through
  its own controls passes `false`. `ChoicePrompt` does, so a decision gate
  still has explicit endings only.

### Changed

- The mouse wheel scrolls a modal's content wherever the pointer is. Over a
  scroll region it scrolls that region, as before. Over the title, the
  padding or outside the panel, where it used to do nothing, it now scrolls
  the modal's largest visible scroll region (`Scroll`, `List`, `Table` or
  `TextArea`). This holds for every modal overlay tree, `Modal`, `Popup` and
  modal `Drawer` included. The page under a modal never scrolls.
- A left press inside a `TextInput` puts the cursor on the character under
  the pointer (either cell of a wide character lands before it; past the end
  of the text, at the end). The press drops any selection and never starts
  one. Before, a click focused the field but left the cursor where it was.
- `Avatar` draws `watch-halo` when no style is set (was the shaded `halo`,
  now an experimental design). The `avatar` example's `s` key cycles through
  the ready designs only, and the `avatar_catalog` fixture shows only them.

### Fixed

- A press that opens a modal or popup no longer leaves the opener holding
  the pointer. The release goes to the new layer; every other tree now drops
  its press at that release. 0.7.1 recovered only at the next press in that
  tree, so until then the wheel, motion and drags there still went to the
  opener.
- Two overlays at the same z (two `Modal`s, both at `MODAL_Z`) route input
  to the one drawn on top, the later one. Before, the lower one received it.

## [0.7.1] - 2026-11-02

An additive release: host-owned chat components, live RGBA frame playback,
optional procedural activity avatars, a compact session card, and logical
source selection in `Feed`. Nothing that compiled against 0.7.0 needs
changing. The extension crates are unchanged in this release and stay at
`abstracttui-graph` 0.6.0 and `abstracttui-mermaid` 0.6.0.

### Added — chat components

- `ChatPanel`, `ChatTranscript`, `ChatMessage` and `ChatRole` (all in the
  prelude): measured, width-aware message bubbles, assistant Markdown through
  the existing document renderer, scrolling, and a multiline composer. The
  host owns requests, history, busy state and permissions; the widget keeps
  the draft until the host clears it. Enter submits, Ctrl+J inserts a newline.
- `ChatPanel::send_label` sets a compact send glyph and `ChatPanel::actions`
  places host controls on the same action row; Send keeps an accessible name
  and tooltip.
- `cargo run --example chat` runs a local echo conversation with no network.
- `TextInput::inset(left, right)` and `TextArea::inset(left, right)` add inner
  content insets inside the side strokes. The default stays `(0, 0)`.

### Added — live frames and optional activity avatars

- `FramePlayer` (in the prelude) presents a `Signal<Arc<Bitmap>>` of
  straight-alpha RGBA frames through the existing image fit and mosaic
  renderer. It creates no timer, executes nothing, and needs no optional
  feature.
- A default-off `avatar` Cargo feature adds `Avatar`, `AvatarStyle`,
  `AvatarPose`, `AvatarGaze` and `AvatarPointer`, backed by the
  [AbstractAvatar](https://github.com/lpalbou/AbstractAvatar) 0.1 crate. The
  procedural catalog (44 designs, `AvatarStyle::ALL`) is the same one web and
  native hosts render, so a terminal, a browser and a desktop app show the
  same avatar. `AvatarPose`, `AvatarStyle` and `AvatarGaze` are re-exported
  from `abstractavatar`.
- Avatar motion is opt-in and pose-paced: Ready breathes at 2 fps, Waiting
  pulses at about 6 fps, active poses update at up to 12 fps, Error is static.
  Listening and Speaking sample audio levels at the frame cadence, so faster
  level updates never reset or accelerate the clock. Hidden, reduced-motion
  and disposed views cancel their timers.
- Avatar artwork uses shaded multi-material RGBA compositing with
  resolution-aware antialiasing, capped at a 64×32-cell raster with cached
  frames. The default glyph family follows terminal capabilities;
  `Avatar::mode(...)` selects another.
- `Avatar::transparent_background(true)` draws a shape-only overlay: empty
  artwork cells keep the underlying text, colors and attributes.
  `Button::transparent_background(true)` pairs with it, keeping the
  focus/press selection cue.
- `AvatarPointer::moved` / `pressed` / `clear` let Ready follow host pointer
  activity without consuming the event.
- `theme::MaterialRamp`, `theme::material_ramp` and `theme::material_palette`
  derive shaded material ramps from theme colors for procedural RGBA sources.
- Examples: `cargo run --features avatar --example avatar` (interactive
  preview) and `cargo run --features avatar --example avatar_catalog -- <out.png> [pose]`
  (headless PNG catalog).

### Added — session cards

- `SessionCard` (in the prelude): a controlled compact presenter for a session
  list row with `title`, `turns`, `tools`, `time_label`, `counts_partial`,
  `selected`, `unread`, `needs_attention` and `working`. Attention takes
  priority over unread; selection is independent. Titles wrap to two lines and
  the card fits narrow widths. The host owns read state, routing and actions.

### Added — logical content selection

- `ContentSelection` (with `ContentHit`, `ContentKind`, `ContentContext` and
  `SelectedContent`) adds opt-in logical `Feed` selection with source ranges,
  Unicode word, sentence and paragraph units, table header/row/column identity,
  code language and line ranges, retained highlights and scoped follow-tail
  holds. Custom and unmapped rows keep the screen-copy fallback. Applications
  own the context actions; selection never sends or runs anything.
- `Element::drag_hit_test` makes drag starts point-sensitive.

### Changed

- Keyboard Tab skips views with zero area.
- A horizontal arrow key that cannot move a `Scroll` horizontally now reaches
  ancestor handlers (for example global tab navigation). Vertical keys and
  horizontal keys that do scroll are still consumed.

### Fixed

- A pointer press whose release was intercepted by an overlay is recovered, so
  a later click reaches the control under the pointer without activating the
  abandoned control.

### Migration notes

- To use `Avatar` and its types, enable the feature:
  `abstracttui = { version = "0.7.1", features = ["avatar"] }`. Applications
  that do not enable it carry no avatar dependency.
- If an ancestor of a `Scroll` binds Left/Right, it now receives those keys
  whenever the scroll region cannot move sideways.

## [0.7.0] - 2026-10-28

A minor bump for two additive app-chrome surfaces: semantic hit targets
for drawn spans (backlog app-widgets 0187) and a status/header bar with
named slots (backlog app-kits 1260). Nothing that compiled against 0.6
needs changing. The extension crates move their dependency floor to
`0.7`, releasing as `abstracttui-graph` 0.6.0 and `abstracttui-mermaid`
0.6.0 in the same tag.

### Added — semantic hit targets (`ui::ActionId`)

- **A draw closure can tag a span it paints with an action id**:
  `StyledCanvas::print_action(p, text, style, &id)` prints and tags;
  `StyledCanvas::mark_action(rect, &id)` tags an already-painted rect.
  Both are provided trait methods, so no canvas implementor changes.
- **`Element::on_action(f)`** makes an element an action host: the
  engine records every tagged span per drawing element (relative to its
  rect, so spans follow layout moves; dropped on unmount), hit-tests a
  Left press + release on the same span, and calls `f` with the id.
  With `.focusable()`, Left/Right move a cursor across the host's spans
  in reading order and Enter/Space activate it; the cursor span prints
  reversed while the host is focused. Apps never compute a cell
  coordinate.
- `UiTree::action_rect(id)` / `UiTree::action_targets()` report where
  each live target is, for tests and automation.

### Added — `widgets::StatusBar` with named slots

- `StatusBar` (`left` / `center` / `right` slots of ordered `BarItem`s:
  styled runs, `priority`, `BarFit::{Whole, TruncateEnd, TruncateStart}`,
  optional `action`). Items yield in ascending priority: truncate with
  `…` to their minimum, then drop whole; whole items never fragment.
  Center items stay centered and slide clear of the side slots.
- `StatusBar::live(build, on_action)`: a stable, focusable action host
  around a reactive region, so keyboard focus survives content changes;
  `StatusBar::element(&tokens)` is the static form. The pure layout
  helper `plan_slots` is public (the header in backlog 0560 will reuse it).
- `examples/status_bar.rs`; `docs/api.md` sections for both surfaces.

### Changed

- `examples/viewer3d.rs` looks for its default assets relative to the
  workspace checkout instead of an absolute developer path.

## [0.6.0] - 2026-08-25

A minor bump for a new public module, the theme-declared ground intent
surface, and the rendering fixes that landed with them. The surface is
additive — nothing that compiled against 0.5.0 needs changing — and the
extension crates move their dependency floor to `0.6`, releasing as
`abstracttui-graph` 0.5.0 and `abstracttui-mermaid` 0.5.0 in the same
tag.

### Added — `render::color::GroundIntent` / `PairIntent`

- **A theme can declare, per ground pair, which of its grounds read as
  one surface at 256 colours**, instead of the library guessing from the
  colour values. `quantize_set_256_into_with(colors, intent, out)` takes
  `GroundIntent::UNDECLARED` or
  `GroundIntent::new(&[(i, j, PairIntent::Same), ..])`.

  Three states per pair: `Same` (may share an entry when they collide),
  `Distinct` (never), and undeclared — which is the *absence* of an entry
  rather than a variant, so it cannot be written down wrong.

  **The declaration is additive, and opting in cannot flip the default.**
  A pair nobody named falls to the undeclared behaviour exactly as if the
  theme carried no declaration at all. An empty declaration, and one
  naming nothing but `Distinct`, are both byte-for-byte identical to no
  declaration — pinned across all 26 built-in themes. There is
  deliberately no way to spell "merge everything I did not mention": a
  theme must not be able to reach that by omission.

  `UNDECLARED` is byte-for-byte the behaviour that shipped before this
  existed, also pinned across all 26 themes. The three existing entry
  points (`quantize_set_256`, `quantize_set_256_into`, and the driver's
  own assignment) are that default, so this adds surface and changes no
  output.

  Why declared rather than measured: the set assignment gives every
  ground its own entry, which for grounds an author drew alike invents an
  edge — seven built-in pairs render *more* separated at 256 than at
  truecolor. A distance floor cannot fix it, because the same pair can be
  simultaneously one an author left indistinct and one whose elevation
  plain nearest collapses. Intent is not a function of the two colours.

  **Intent releases a merge; it never creates one.** `Same` permits two
  grounds to share an entry *when they collide*; it never moves a ground
  that had an entry of its own. Forcing a collapse the palette did not
  ask for would invent the mirror of the defect this exists to end.

  Two further guarantees survive any declaration: byte-identical colours
  share an entry even when declared `Distinct` (at truecolor they *are*
  one surface), and a merge never crosses a non-`Same` pair by way of a
  third ground. Three caller bugs panic rather than being skipped — an
  out-of-range index, a ground paired with itself, and the same pair
  named twice (the shape a `Same`/`Distinct` contradiction arrives in).

  Measured effect of the maximal opt-in — all ten pairs declared `Same` —
  over the registry: closes 3 of the 7 invented edges, re-collapses 15
  ground pairs the assignment keeps apart (one of them,
  `catppuccin-frappe bg/surface`, above the 1.10 report floor). Under the
  additive rule that cost takes ten deliberate statements; no theme pays
  any of it by opting in. The other 4 invented edges are **not** the
  assignment's — those grounds have different nearest entries already, so
  no declaration can reach them and they survive with the set policy
  deleted. They remain an open defect of the xterm-256 lookup.

### Added — a theme declares its ground intent; the driver applies it

- **`Theme::ground_intent` and `ThemeCandidate::ground_intent`.** An
  author states which of their grounds read as one surface, once, in
  TOKENS — `vec![(TokenId::SurfaceRaised, TokenId::SelectionBg,
  PairIntent::Same)]` — and `Driver::sync_palette_assignment` resolves it
  against `TokenSet::grounds` and installs the assignment. No per-frame
  call and no assignment to build by hand.

  Tokens rather than indices deliberately: an index pair is meaningless
  in a theme literal and would silently mean a different pair the day the
  ground list reorders.

  **Every built-in declares nothing**, so no shipped theme moves a byte;
  the 26-theme literal baseline passes unchanged and is now guarded by
  `every_built_in_theme_is_silent_about_ground_intent`.

- **`TokenSet::ground_index` / `TokenSet::resolve_ground_intent`** map a
  token declaration onto the positions `render::color` speaks.
  `resolve_ground_intent` REFUSES a token that is not an opaque ground
  rather than skipping the pair — a dropped pair leaves the author
  believing two grounds are declared while nothing carries it.

- **`RegisterError::NotAGround`** — `register` refuses such a declaration
  in BOTH modes. `Labeled` exists so a theme with a contrast miss still
  renders; that reasoning does not transfer to a declaration that
  protects nothing.

- `examples/grounds.rs` gains an `i` key: it registers a variant of the
  live theme declaring its colliding pair and switches to it, so the
  demo exercises the shipped route rather than computing a merge itself.
  It also now calls `set_theme` as you walk the registry, which it never
  did — the page described theme N while the driver held theme 0's
  assignment.

- **`theme::contrast::declaration_contradictions`** — where a theme's
  declaration contradicts the colours it is about. One case exists: a
  pair declared `Distinct` whose grounds are byte-identical. The author
  has said "these must read as different surfaces" about one surface;
  the bytes win and the two share an entry, which until now happened in
  silence. `register` surfaces it as a hygiene finding (refusing in
  `Strict`, labelling in `Labeled`) — a lighter severity than
  `NotAGround`, because the theme still renders sensibly and the
  resolution is determinate.

  This is what the byte-inert `Distinct` state buys: a declaration that
  can be checked against the artifact. `Same` over two far-apart colours
  is deliberately NOT reported — it is inert, not wrong.

- **BREAKING** (pre-1.0): `ThemeCandidate` has a new required field.
  Add `ground_intent: vec![]` to literal constructions; that is silence
  and changes nothing. `Palette::derive` fills it in for you.

### Changed — BREAKING (`gfx::bigtext`, added in 0.6.0)

- **`GlyphScale::has_margin()` is removed.** It answered "is this scale
  legible" by comparing `cols` and `rows` against one constant, and that
  shape was wrong three ways: the content classes disagree with each
  other, the mosaic mode was never consulted, and a rectangle test
  refuses scales that measure BETTER. Concretely it refused 4x2 while
  offering 3x3 — 3x3 has the same uppercase margin, costs a row more,
  and renders two lowercase characters **identically**. The crate was
  recommending the strictly worse of the two.

  Replaced by measurement, exposed at three depths:

  ```rust
  use abstracttui::gfx::bigtext::{self, BigTextStyle, Content, Legibility};
  use abstracttui::gfx::mosaic::MosaicMode;

  // "what size should I use" — searched, per class and per mode
  let scale = bigtext::smallest_clear(MosaicMode::Sextant, Content::Text);

  // "is THIS size ok" — graded
  let style = BigTextStyle::new(scale.unwrap(), MosaicMode::Sextant);
  assert_eq!(bigtext::legibility(&style, Content::Text), Legibility::Clear);

  // "how close, exactly" — the raw number, so you can set your own bar
  let (a, b, subpixels) = bigtext::closest_pair(&style, Content::Text).unwrap();
  ```

  New: `Content` (`Uppercase` / `Text` / `Icons`, with `alphabet()`),
  `Legibility` (`Collides` / `Distorted` / `Marginal` / `Clear`),
  `MARGINAL_MAX`, `closest_pair`, `closest_pair_in`, `legibility`,
  `smallest_clear`, `GlyphScale::COMPACT` (4x2) and
  `GlyphScale::COMPACT_WIDE` (6x2).

- bigtext: **`legibility` measures the SHAPE as well as the distance, so
  a scale you name yourself is graded honestly.** New: `fidelity_loss`,
  `least_faithful`, `FIDELITY_MAX` and `Legibility::Distorted`.

  Pairwise distance answers *are these two characters different*. It
  cannot answer *is either one still itself*, and at small sizes those
  come apart: `●` and `◆` at 6x2 braille measure 16 subpixels apart and
  render as the same white bar. The aspect band (below) fixed what
  `smallest_clear` OFFERS; it did nothing about what `legibility` SAID,
  so asking about 6x2 directly still returned `Clear` — and this crate's
  own example printed that verdict above the bars.

  `fidelity_loss(c, &style)` compares what the renderer draws against
  the same glyph drawn at its NATURAL proportions in the same footprint
  (0.0 = perfect). `least_faithful(&style, content)` reports the worst
  character of a class, measured **inside the class's own run** — the
  crop is run-wide, so `z` alone measures 0.39 at 4x3 braille and the
  same `z` in mixed text measures 0.19. Over `FIDELITY_MAX` (0.35) the
  verdict is `Distorted`, which orders BELOW `Marginal`: a tight pair is
  one a careful reader resolves, a stretched glyph is not.

  **The published picks did not move.** The two terms are independent
  and each catches what the other misses — the band refuses 6x2 icons
  (fidelity 0.34, inside the bar) and fidelity refuses 2x3 braille icons
  (dead centre of the band, a 2.5x vertical stretch). One guard per
  direction; both measured red by deleting the term they name.

  One doc claim died with it: **`square(2)` is the size a LONE icon
  wants, not a ROW of them.** A row crops as one run, so the box is the
  union of `⚠ ☑ → ●` and taller than any single icon — braille clears at
  4x2, sextant loses 0.36 and its answer is 3x2. `square`'s doc,
  `docs/api.md` and this file all said it flatly.

- bigtext: **`smallest_clear` is bounded by an aspect band, and the
  scales it returns have changed.** New: `MAX_STRETCH` and
  `GlyphScale::within_aspect_band()`.

  The font's glyphs are 8x16 and a cell is about 1:2, so a `cols x rows`
  scale is undistorted at `cols == rows` and a square *footprint*
  (`cols == 2 * rows`) is already a 2x horizontal stretch. The search now
  considers only scales within `MAX_STRETCH` of natural in either
  direction.

  This is a correction, not a tightening for its own sake. `legibility`
  counts how many subpixels two rasterizations DIFFER in, and more
  columns almost always buys more difference — so an unbounded
  cheapest-clear search walks toward whatever is widest. It returned
  `COMPACT_WIDE` (6x2) for braille text, where a filled `●` reduces to
  `⣾⠀⠀⠀⣷⣦` / `⠻⠿⠀⠀⠿⠏` and reads on screen as a white bar. The measure is
  right that one bar differs from the next by 16 subpixels; it cannot see
  that neither is its glyph any more. **Reported by an operator against a
  real screenshot, which is the only reason this module knows.**

  What moved, in `Content::Text`: sextant `6x2 -> 4x4`, braille
  `6x2 -> 4x3`. Braille `Icons` `3x1 -> 2x2` (also better measured: 5
  subpixels against 4). `COMPACT_WIDE` is now documented as out of band
  and kept as the worked example; it is still constructible and still
  fine for uppercase.

- bigtext: **`MosaicMode::HalfBlock` clears, and the docs said it never
  could.** The band let the search reach past six columns, and halfblock
  mixed text clears at 7x5. `smallest_clear`'s doc had called `None` "the
  honest answer for HalfBlock, whose one-subpixel-wide cells cannot
  separate the lowercase set at any size this module offers" — a fact
  about a search space, stated as a fact about the terminal. Worse, it
  was already false for two of the three classes: halfblock uppercase
  (6x5) and icons (5x3) were both inside the OLD ceiling and had been
  returned all along. Found by a guard written to assert the flattering
  version — that all three needed the widening — which went red on the
  first class it checked.

- bigtext: **`GlyphScale::FLOOR` is not the safe default its name
  implies, and its doc now says so.** Measured: 4x3 is `Clear` for every
  content class in braille and only `Marginal` for mixed text in
  *sextant* — the mode this module tells callers to prefer for type
  (`o`/`0` at 3 subpixels). `smallest_clear` sends sextant text to 4x4.
  This was found by a guard written to assert the opposite.

- bigtext: `GlyphScale::square(1)`'s doc claimed it was a size for an
  icon "that still fits inside a one-row bar". Measured across the icon
  set, 2x1 gives 1 subpixel in braille, 2 in sextant and **0** in
  quadrant, where `★` and `✗` are the same picture. The doc now says
  what it is good for (a lone glyph) and what it is not (a row of
  glyphs you must tell apart).

### Fixed

- widgets: **dragging the scrollbar selected text instead of scrolling.**
  `scrollbar_auto_hide` defaults to `false`, so a `Scroll` whose content
  fits its viewport still paints a rail. The strip claimed the drag only
  when the content overflowed, so on that visible-but-not-overflowing bar
  it declared no drag zone, screen-select mode did not stand down, and a
  press on the rail began a text selection. The drag zone now tracks
  whether the bar is **drawn**, not whether dragging it would move
  anything: a painted bar owns presses on it, and a drag on a
  full-height thumb is a no-op rather than a selection. Affects any
  `Scroll` built without `scrollbar_auto_hide(true)` whose content fits;
  overflowing and auto-hidden scrolls are unchanged.

- app: **a `Tooltip` opened on CLICK and never on hover.** Hover is
  recomputed only from mouse reports, and the default session posture
  (`MouseMode::ButtonDrag`) has the terminal report motion only while a
  button is held — so an app that mounted a tooltip and called
  `App::run()` got a tip that appeared on mouse-down and stayed shut when
  the pointer crossed the anchor. Mounting one now declares the need
  (new: `Overlays::require_pointer_motion` / `pointer_motion_required`)
  and the driver arms mode 1003 for it. `RunConfig::hover_ink` is
  unchanged and is still what an app sets to opt into hover INK it merely
  wants; an app with no motion-dependent widget still enters in
  `ButtonDrag` and pays nothing.

  Nothing caught this because every tooltip test rig set `hover_ink: true`
  by hand, which made the app-facing hole invisible from inside the
  suite. All four rigs now leave it off, and two named guards pin both
  halves: the byte stream carries `[?1003h` with the app asking for
  nothing, and an app without a tip still does not.

- examples: `hovercard` laid its header, feed and footer out SIDE BY SIDE
  and came up nearly blank. `LayoutStyle::fill()` sizes both axes and
  leaves the direction at its default ROW; the example wanted a column.
  `Style::fill`'s doc now says so.

### Changed

- examples: `bigtext` rebuilt as panels rather than one draw closure
  walking a `y` cursor — a specimen, the hardest pair in each content
  class drawn at the current settings, the aspect trap with both shapes
  labelled, a live readout of the closest-pair distance per content
  class, and the size sweep as a navigable list. The readout is the
  point: `GlyphScale::has_margin` is one boolean over one global floor,
  and the three measured numbers over it disagree with each other — a
  size can be dead for lowercase and perfectly serviceable for icons.

### Added — `gfx::bigtext` draws text and icons several cells tall

- gfx: **`gfx::bigtext` draws text and icons several cells tall.** A
  terminal has one font size, so a larger glyph means spending more cells
  and subdividing them with mosaic characters. `bigtext` rasterizes a
  string through the engine's embedded 8x16 font and hands it to
  `gfx::mosaic`, so all four vocabularies (half-block, quadrant, sextant,
  braille) and the existing capability ladder apply unchanged:

  ```rust
  use abstracttui::gfx::bigtext::{self, GlyphScale};
  use abstracttui::gfx::mosaic::MosaicMode;

  let size = bigtext::measure("AGORA", GlyphScale::FLOOR).unwrap();
  let grid = bigtext::render("AGORA", GlyphScale::FLOOR, MosaicMode::Sextant, ink, ground)?;
  ```

  `GlyphScale::FLOOR` (4 cells across, 3 down) is the legibility floor:
  across the 26 uppercase letters the closest pair differs by 10 subpixels
  there, against 4 at `GlyphScale::TIGHT` (3x3) and 2 at 2x2.
  `GlyphScale::square(rows)` gives a footprint that is square on screen —
  cells are about 1:2, so a square icon needs twice as many columns as
  rows. `measure` reports the cost before you commit layout. A character
  the font has no glyph for is refused by name rather than dropped; the
  embedded table carries no accented letters.

  `BigTextStyle` carries two further axes for callers that want them,
  through `render_with`/`rasterize_with`: `Sampling::AreaAverage` (the
  default) keeps thin strokes and leaves letters further apart, while
  `Sampling::Nearest` gives harder edges and halves that margin; and
  `GlyphWeight::Bold` is a synthetic weight for tight scales — the CSS
  `font-weight` axis, since the crate carries exactly one font. Quadrant and
  sextant fit two colours per cell, so they need an opaque ground and
  return `BigTextError::TransparentGround` rather than a correctly-sized
  blank grid. See
  [docs/api.md](docs/api.md#gfxbigtext--text-and-icons-several-cells-tall)
  and `cargo run --example bigtext`, which sweeps sixteen sizes and cycles
  symbols (`s`), weight (`w`) and sampling (`a`) from the keyboard.

- app: **hover tips are reachable from the keyboard.** A `Tooltip` opens on
  its ANCHOR taking focus as well as on hover — one arming path, the same
  delay — closes on `FocusOut`, and `Escape` dismisses an open one. Escape
  is consumed only when a tip is actually up, so an anchor never becomes a
  place where Escape stops working for the dialog behind it. A hover-only
  affordance is invisible to a keyboard user and to a terminal with no
  mouse reporting at all, which is what this was.

  The trigger sits on the ROOT of the view you pass and nowhere deeper.
  Focus transitions are delivered target-only while hover is delivered
  per-node along the hovered path, so the wrapper `attach_content` builds
  could hear the mouse and could never hear focus — a listener there was
  unreachable by construction, not merely missing. Attach to the focusable
  node itself: `Tooltip::attach(cx, ov, "…", d, Button::new(…))` gets Tab;
  an anchor that merely *contains* the focusable does not. The engine does
  not make your anchor focusable for you, because that would insert a tab
  stop into your app's traversal order. `cargo run --example hovercard`
  demonstrates both halves, including the wrapper case that deliberately
  stays mouse-only.

- widgets, app: `List::on_context_menu` reports a secondary-button row
  request in screen coordinates, with Shift+F10 as the keyboard equivalent.
  The reusable `ContextMenu` popup supplies disabled actions, keyboard
  navigation, viewport-aware placement, semantic Menu/MenuItem roles, and
  close-before-action callbacks. Right-clicking a row does not implicitly
  select or activate it.

- widgets: `DrawerDock` rail tabs expose their full titles through semantic
  Tabs/Tab nodes and support Enter/Space activation from keyboard focus.

### Fixed — mosaic and capability ladder

- app: **a hover card larger than the space available now says so.** A
  `Tooltip` card taller than the rows the viewport can lend showed its first
  few rows with no indication that more existed, and a label wider than the
  viewport was cut mid-word. A truncated card carries a `… N more` row, and
  an over-wide label ends in an ellipsis. A terminal has no scrollbar to
  signal hidden content, so the marker is the only affordance available.

- app: **a hover tip whose anchor moves under it now closes instead of
  floating at stale coordinates.** The anchor rect is captured once, at
  hover time, and hover is recomputed only from mouse reports — so content
  scrolling under a stationary pointer moved the anchor with nothing to
  synthesise a `MouseLeave` from, and the card was left describing a row
  that had moved away. The anchor's own draw is now the signal: it runs
  exactly when the anchor repaints, so an unmoved anchor costs nothing and
  a moved one dismisses the tip on the next timer phase. Reported for the
  browser by `agora-wui`; a terminal has it in a sharper form, because a
  keystroke moves a whole row at once.

### Documentation — the gfx guide

- State the terminal rendering boundary for drawer labels: portable text can
  stack grapheme clusters vertically, but terminal cells cannot rotate glyphs
  by 90 degrees. A rotated bitmap is artwork rather than semantic terminal
  text.

## [0.5.0] - 2026-08-23

A minor bump because one addition is technically breaking (below); the
public surface is otherwise additive, and the migration is one line in the
rare code that needs it.

### Breaking

- app: **`RunConfig` gained a public field, `extra_grounds`.** Under
  ADR-0003 a config struct stays exhaustively constructible and grows
  behind the functional-update idiom, so the documented form keeps
  compiling untouched:

  ```rust
  let cfg = RunConfig { hover_ink: true, ..RunConfig::default() };
  ```

  What breaks is an **exhaustive** literal — one that names every field and
  has no `..` tail. Migration: add `..RunConfig::default()` to it. Nothing
  else in the public API changed incompatibly; the semver gate reports this
  single finding against 0.4.1.

- extensions: `abstracttui-graph` and `abstracttui-mermaid` are **0.4.0**
  and require `abstracttui` 0.5. Neither crate's own API changed. Update
  all three versions together:

  ```toml
  abstracttui = "0.5"
  abstracttui-graph = "0.4"
  abstracttui-mermaid = "0.4"
  ```

  If you consume the engine through `[patch.crates-io]` and a `path`
  rather than from the registry, pin the **exact** version instead
  (`abstracttui = "0.5.0"`). A patch outside your requirement is not an
  error — cargo ignores it and resolves the published crate instead, so a
  stale `"0.4"` requirement builds against 0.4.1 with a warning and exit
  0. See [docs/troubleshooting.md](docs/troubleshooting.md#a-local-checkout-stops-being-the-engine-i-build-against).

### Added

- theme: **`theme::Palette` — your house colors through the engine's own
  derivation.** `theme::register` has always been public, but the transform
  that turns a handful of authored colors into a full `TokenSet` was not, so
  an application with a brand palette had to reimplement it — and its tokens
  would then drift from the engine's at the next contrast-floor change, with
  nothing to notice. `Palette` carries the same twelve colors the built-in
  seed table does, as owned `String`s (a palette read from a config file is
  not `&'static`), and `Palette::derive()` returns a `ThemeCandidate`:

  ```rust
  use abstracttui::theme::{register, Palette, RegisterMode};

  let mut palette = Palette::new("acme", "Acme", true);
  palette.bg = "#101014".into();
  palette.accent = "#ff6188".into();
  // ... the other ten authored colors ...
  let reg = register(palette.derive()?, RegisterMode::Strict)?;
  ```

  `derive` runs the transform and nothing else — `register` stays the single
  place a theme is audited, so there is no second audit to keep in step. Bad
  hex comes back as a `PaletteError` naming **every** malformed field rather
  than the first, so a config with three typos costs one round trip. All
  twelve colors are required: the tokens a consumer is most likely to lack
  are semantic inks (`accent_alt`, `ok`, `warn`, `error`, `info`), and which
  green means "resolved" in a product is a decision, not a shade.

- theme: **`theme::contrast::ink_on(&tokens, ground)` — readable text on a
  ground the theme never saw.** The audit guarantees `text` reads on the
  theme's own grounds, and it holds; it says nothing about a panel color your
  application mints. Measured across the 26 built-ins, a mid-dark app panel
  leaves `text` below the 4.5:1 floor in 8 themes and a bright one in 19
  (`solarized-light` reaches 1.01 — text the same color as the panel under
  it). `ink_on` returns the theme's most readable **authored** ink for an
  arbitrary ground as `Ink { color, token, contrast }`, clearing 4.5:1 on 51
  of the 52 theme/panel combinations measured. The achieved ratio is returned
  rather than swallowed because of the 52nd: on a bright yellow panel
  `everforest-light` tops out at 3.49:1, and a bare color would hand you
  unreadable text that looks like a considered choice. Check `contrast`
  against the floor you need.

  This is a door, not a default: widgets still ink themselves from the
  theme's tokens, and nothing in the paint path changes.

- render, app: **grounds stay distinct when color downlevels to 256.** The
  contrast audit runs at truecolor; quantization to the xterm-256 cube
  happens downstream at emit, so the audit's guarantees were not carried
  across the downgrade. Measured across the registry, 15 of 260 ground pairs
  — in 15 of the 26 themes — collapse onto a single palette entry at 256
  colors, the house themes among them, which lost panel elevation entirely.

  `render::color::quantize_set_256` (with `quantize_set_256_into` for a
  runtime-sized set) is the set analogue of `quantize_pair_256`: hand it N
  colors, get back N distinct indices, moving as few as possible, keeping a
  displaced ground on the authored side of the ground that displaced it, and
  never displacing a color the palette represents exactly.
  `Presenter::set_palette_assignment` installs the result, and the pen
  resolver consults it for cell foregrounds, backgrounds and underline colors
  alike. `Driver` keeps the assignment in lockstep with the live theme and
  the color depth — cached on its inputs, re-derived only when they change —
  so the theme's own grounds need nothing from you.

  Grounds **your app** mints are declared: `RunConfig::extra_grounds` on the
  `App::run` path, `Driver::set_extra_grounds` on a hand-driven loop. The
  separator can only keep apart what it is given.

  Three limits, all stated on the calls that carry them. **256 only** — at
  truecolor there is nothing to separate, and at `Ansi16` the collapse still
  happens (98 of 260 pairs), because the 16 system registers are user-themable
  and no build-time decision can know what index 4 renders as. **Foreground
  separation still wins** — where an assignment would push a ground onto the
  entry a foreground drawn over it wants, the foreground moves: two surfaces
  reading as one is a defect, text reading as its own background is erased.
  And in 7 of the 260 pairs the assignment renders two grounds the theme
  authored as *indistinguishable* (below 1.05) slightly further apart than
  truecolor does — an edge the author did not draw. That set is pinned and
  measured; a single distance threshold provably cannot separate those pairs
  from the ones that need separating.

  Truecolor output is byte-for-byte unchanged, as is any 256-color app whose
  grounds do not collide: the empty assignment is literally the previous path.

- theme: **`theme::contrast::ground_overlaps(theme_id, &tokens, floor)`** asks
  the ground-against-ground question the pairwise audit does not. It returns a
  `GroundOverlap` for every pair of the theme's opaque grounds measuring below
  `floor`, so a theme author can see where elevation reads as flat.
  `floors::GROUND_SEPARATION_REPORT` (1.10) is the reporting threshold the
  engine's own measurements use — reported, never enforced: drawing two
  grounds alike can be deliberate. `TokenSet::grounds()` is the list it walks,
  public so your own tooling measures the same set.

- widgets: **markdown horizontal rules are stylable, on all three axes at
  once.** `MdRuleStyle` opens the ink (`MdRuleInk::Token`, resolved at typeset
  so a rule follows a theme switch, or `MdRuleInk::Fixed`), the width
  (`MdRuleWidth::{FullBleed, Measure, Inset}`) and the vertical space
  (`space(before, after)`), on both renderers — `MarkdownView::rule_style` and
  `Feed::rule_style`:

  ```rust
  let quiet = MdRuleStyle::default()
      .ink(MdRuleInk::Token(TokenId::TextFaint))
      .width(MdRuleWidth::Inset(2))
      .space(0, 0);
  MarkdownView::new(src).rule_style(quiet)
  ```

  All three at once, because a policy that opens one axis lets a consumer
  build half a document convention and believe it is finished. The default is
  byte-identical to previous releases: `border` ink, full bleed, one blank row
  each side. Callers that measure or anchor into a document rendered with a
  non-default rule use the rule-aware forms — `rows_ruled`, `find_ruled`,
  `outline_rows_ruled`, `resolve_anchor_ruled`.

- term: **`Capabilities::headless()`** — the fixed capability set for a byte
  sink: full color and UTF-8, every terminal-bound feature (kitty
  keyboard/graphics, sixel, OSC 52, mouse, paste, focus, synchronized output)
  off, and no environment read at all. `Terminal::set_tty` lets a custom
  terminal declare whether it is attached to one.

- examples: **`grounds`** (`cargo run --example grounds`) walks the
  256-color ground work on a real screen — theme by theme, with and without a
  declared application panel, showing the entry each ground quantizes to and
  the contrast the chosen ink achieves.

- tests: the random-tree layout properties now cover **content-sized**
  children and gain **wrap** and **grid** populations, completing the set
  (column, row, wrap, grid); `theme_quantisation_grounds` measures ground
  separation across all 26 themes at both depths and pins what it found; and
  the pty smoke suite gained a `grounds` case. Each fix below shipped with a
  probe that turns red when the fix is reverted.

### Changed

- widgets: **`ThemeSwitcher` is a padded chip instead of a bare glyph, and it
  is now 5 columns wide instead of 1.** It was a 1x1 cell drawing `☾`/`☼` on a
  transparent ground with no margin: the smallest possible click target, the
  smallest possible visual object, and — mounted last in a right-aligned
  chrome row, which is where applications put it — flush against the terminal
  edge. Three separate causes, all three addressed:

  - the ground is `surface_raised` in **every** state including idle, so the
    control reads as pressable rather than as decoration; hover and focus
    change the ink, not whether there is a ground;
  - one cell of padding each side, **inside** the button, so the hit area
    grows with the chip (3x1, the shape `Badge` uses);
  - one cell of margin each side, which is what actually keeps it off the
    screen edge — padding alone moves the chip's own ground into the corner.

  **If your chrome row pins the switcher into a fixed-width slot, widen that
  slot to 5 columns**, or the chip is clipped back to what it was. Rows that
  lay out from the widget's own size need no change. `ThemeSwitcher::layout`
  still replaces the default wholesale if you want different geometry — and an
  override wider than one cell now works: the face was a hardcoded 1x1 child,
  so a wider box drew the glyph in its corner and left the rest blank. The
  face fills its button and centres the glyph.

- app: **capabilities are no longer detected from the environment when the
  terminal is not a tty.** `Driver::new` resolved an undeclared `RunConfig::caps`
  with `Capabilities::detect_env()`, which is right over a real terminal and
  wrong over a capture terminal: a byte sink has nothing to detect, so it
  inherited the shell of whoever ran the suite, and a host without `COLORTERM`
  quantized every asserted color through the 256 cube. Nothing went red —
  token-against-token comparisons pass at either depth — so the suite's verdict
  was a property of the machine.

  The branch is now three cases: declared caps win; undeclared over a tty is
  the environment pass, unchanged; undeclared over a non-tty is
  `Capabilities::headless()`. The substitution is never silent — it pushes a
  startup notice naming both ways to take control (declare `RunConfig::caps`,
  or override `Terminal::is_tty`). **A custom `Terminal` implementation that is
  attached to a real terminal but does not override `is_tty` now gets headless
  defaults**: override it, or call `set_tty(true)`.

- tests: the performance and allocation budgets state budgets that can fail.
  `perf_budgets` printed its measurements and **passed** in a debug build,
  where a timing budget cannot be judged — a green meaning the opposite of what
  it looked like; it now fails and names the release command to run, still
  printing the measurement, and the two timing-independent tests in the file
  still pass in debug. The allocation ratchets were restated against measured
  values (each shown to fail one notch below), and a diff/present ratchet
  sitting 8,000x above the acceptance test beside it was deleted. Contributor-
  facing only: `ci.yml` never invoked these, and both documented callers pass
  `--release`.

### Fixed

- layout: **a wrapped line is now tall enough for the children that stretch
  into it.** `wrap` sized each line from the maximum of its members' cross
  sizes, but gave an `Align::Stretch` member no cross size at all — its size
  comes from the line, so it contributed nothing to the line it was about to be
  measured against. Since `Stretch` is the default `align_items`, an ordinary
  wrapped row of text beside a one-row chip was clipped to one row: a paragraph
  needing five rows was solved to `h: 1`. Lines are now sized from every
  member's hypothetical cross size — what it would be if it did not stretch —
  which is how CSS breaks the same cycle. Both axes: a column-direction wrap
  had the identical defect in its widths. The change also removes an
  all-stretch fallback that measured children at the container's main extent
  rather than the one they were solved to.

- layout: **the 0.4.1 margin deduction now reaches wrapped containers.**
  `intrinsic_size` is called from the single-line flex path, the wrap path and
  the grid path; 0.4.1 deducted a child's own margins on the flex path only, so
  the same defect survived verbatim behind `Style::wrap()`. The line-breaking
  basis measured a content-sized child at the full content extent, and because
  that basis becomes the child's main size and is never re-derived, a wrapping
  leaf with side margins in a wrapped column was solved a row short of its own
  text — 120 columns with `margin: 3` in a 40-wide wrapped column is solved to
  width 34, which needs 4 rows, and was given 3. Wrapped rows were never
  affected: there the main size is corrected before the cross measure reads it.

- layout: **`Style::margin()` on a grid child is no longer a silent no-op.**
  The call compiled, nothing threw, and the value was discarded: grid assigned
  the child its raw cell with no margin term anywhere in track sizing or
  placement, and the whole suite was byte-identical with and without a margin
  on a grid child. A grid child's margins now come out of its cell on every
  edge, and it sizes and aligns within the resulting margin box; an `Auto`
  track fits the child's margin box, so the track grows to make room instead of
  the child being squeezed. Over-large margins clamp to a zero extent rather
  than inverting the rect. Flex has always honored margins and CSS Grid honors
  them on grid items — a margin that silently vanished was the worst of the
  three behaviors available.

- layout: **`Style::align_items()` on a grid container is no longer a silent
  no-op either.** Grid hardcoded the alignment fallback to `Stretch`, while the
  crate's three other alignment sites resolve a child's alignment as its own
  `align_self` falling back to the container's `align_items`; a grid child was
  therefore always stretched no matter what its container asked for. Grid now
  resolves it the same way. A grid that never mentions alignment is unchanged,
  since the default `align_items` is already `Stretch`; only grids that set it
  explicitly change, and those were precisely the ones being ignored.

## [0.4.1] - 2026-08-22

### Fixed

- layout: **a child with MARGINS was measured at a width it is never
  drawn at.** The placement pass takes a child's own margins out of its
  cross extent (`cross_avail = content_cross_extent - m_cross_total`);
  the intrinsic pass did not, so a content-sized leaf was asked for its
  size at the full content width and then solved narrower. A wrapping
  leaf therefore answered the row count for the wrong line length —
  measured: 70 columns of text with `margin: 3` in a 40-wide column is
  solved to width 34 but reported 2 rows instead of 3, and was drawn a
  row short. Both intrinsic call sites (children aggregation and the
  flex basis) now deduct the child's margins first. What this does NOT
  fix, and cannot: a child sharing a ROW with a fixed sibling is still
  measured at the full content width, because its flex share is not
  known until the basis being asked for has been distributed.
- widgets: **a content-sized `Feed` reports its true height on the
  first frame.** `Feed` now answers an intrinsic measure during the
  layout solve, typesetting at the width the solver offers — the same
  door `MarkdownView` and `CodeView` use. Previously it could only
  learn its width in paint, so its first solve reported a single-row
  placeholder and the real height arrived a frame later. Anything
  sizing itself from that feed saw the placeholder for one frame:
  `Scroll::new(Feed::new(&state).view(cx))` squashed to a row per item
  before expanding, a bound `offset_y` clamped against one-row content,
  and a `follow_tail` pin jumped to the top and back. Apps that worked
  around the settle — deferring chrome, debouncing the extent, or
  re-pinning after a rebuild — can drop those workarounds.
  `FeedState::total_rows` is still published one turn after the solve,
  so chrome reading it is unchanged.
- app: **select mode keeps a scrollbar drag when the press follows a
  pointer move in the same input burst.** With `app::selection`
  enabled, moving onto a scrollbar strip and pressing without an
  intervening frame handed the gesture to the text-selection layer
  instead of the thumb. Affects every drag surface that declares a
  drag zone inside a reactive region.
- app: **a mouse release the app never receives no longer strands a
  selection anchor onto the next drag.** When a release is lost — the
  pointer released outside the terminal, or `mouse_capture().suspend()`
  spanning it — the next press now starts a clean gesture instead of
  the stale one claiming a widget's drag.
- widgets: **a scrollbar strip with no travel stays selectable.**
  `List`, `Table` and `FilePicker` claimed the strip as a drag zone
  whenever a bar was drawn, including viewports too short for the thumb
  to move. Such a cell could be neither dragged nor selected. All three
  now claim the strip only when the content actually overflows, as
  `Scroll` already did.
- widgets: **`Scroll::follow_tail` keeps a following reader at the tail
  across a remount.** Content that publishes its height after the solve
  could drive the pin to the top for a frame before it snapped back.
  The pin now ignores a single short first arrival when a warm extent
  was carried in through `extent_signal`.
- render: **the terminal-scroll optimization requires synchronized
  output.** `DECSTBM`+`SU` erases rows to the terminal's default
  background before the repaint lands, which a terminal without DEC 2026
  can present as a visible flash in the band that changed. The engine
  now uses the optimization only where a sync bracket can hide it, and
  emits an ordinary diff elsewhere. The cost is bytes alone — both paths
  paint the same cells — and the capability probe enables it mid-session
  on terminals that prove support.

- widgets: **a `TextArea` focused by the turn that mounts it anchored
  its completion dropdown at the screen origin.** `caret_cell` — the
  anchor an owner's completion panel places against — was published
  only from inside event handlers, whose one geometry source is
  `EventCtx::current_rect`. At mount-time focus (`.autofocus()`, or a
  composer that mounts already focused) the solver has not run when
  `FocusIn` arrives, so that rect is `Rect::ZERO`, the anchor read
  (1, 0), and `AbovePreferred` did exactly the right thing with a false
  input: the panel opened at the top-left corner of the screen, up to a
  full viewport away from the composer. Nothing corrected it, because
  the character that opened the panel is typically consumed by a global
  action ABOVE the widget, so no consumed key ever republished — and a
  resize dismisses the panel rather than moving it. The widget now also
  publishes from its own solved rect (`Element::rect_signal`, 0.4.1), so
  the first layout pass after mount republishes the anchor and the panel
  takes `AnchoredPanel`'s pure-move path. Reported from the field
  against 0.4.0 with a deterministic repro (agora-tui's composer).
  Resizes are corrected by the same path.
- app: **a composer inside a `Modal` or `Drawer` anchored its
  completion dropdown as though its layer sat at (0, 0).** The other
  half of the entry above, and the half a green suite hid: `caret_cell`
  is LAYER-LOCAL by contract, so `app::anchored`'s completion controller
  translates it by the composer's screen origin — which it learned from
  its capture-phase event handler and from nowhere else. A composer that
  mounts FOCUSED on a draft already holding a trigger token opens its
  panel without any event ever reaching the wrapper, so the translation
  used `Point::ZERO` and the dropdown landed at the layer's offset from
  the screen, staying there until the user typed. The source claimed a
  draw-time probe covered this; there was none, and the claim is what
  made the hole read as a documented edge. There is one now — the same
  ambient-`layer_origin()` probe `Select`, `Combobox` and `MultiSelect`
  have always carried, deferred by a tick so the write never lands
  inside the draw pass, and gated so an unchanged origin costs nothing.
  Measured through the real frame loop: the panel lands on the row under
  the composer at its layer's column, and moves to (row 7, column 5)
  with the probe deleted.

- widgets: **a disposed element could still publish its solved size.**
  `scroll::size_probe` — the deferred measurement readback behind
  `Scroll::extent_signal`, `Scroll::viewport_size_signal` and `List`'s
  viewport probe — guarded its write by asking whether the SIGNAL was
  still alive. That is the wrong question whenever the signal OUTLIVES
  the element, which is the normal shape for a caller-supplied signal
  re-bound across a rebuild: a pane owns the signal, a child records its
  size and is disposed before the deferred publish fires, and the dead
  child's measurement lands on top of the live one's. The reader sees an
  off-by-one; the cause is a lifetime. The probe now takes the mounting
  `Scope` and goes inert on its cleanup, so the ELEMENT's liveness
  decides whether a pending publish happens at all.

- widgets: **remounting a `Scroll` no longer destroys a bound
  `offset_y`.** A `Scroll` bound to an offset signal over content that
  measures in two frames (`Feed`, and anything whose height needs a
  width only `draw` discovers) rewound to the top on remount *and*
  overwrote the caller's own signal with 0 — reported as a drawer bug,
  and neither a `Drawer` nor a `PageHost` defect. The first solve
  publishes a `(w, 1)` placeholder with the cross axis already correct,
  which is exactly what made it dangerous: the offset repair treated
  anything that was not the `(0, 0)` sentinel as a real measurement and
  clamped against a height of 1. The repair now treats the first
  measurement after the sentinel as provisional and never clamps against
  it, and the wrapper inset is clamped at RENDER time against the
  current extent — which is what makes skipping the clamp safe, because
  a culled child never draws, never discovers its width, and so can
  never correct the extent it was culled for. A genuine shrink still
  reclamps and still writes the bound signal.
- widgets: **`Scroll::extent_signal`'s warm start now actually protects
  a bound offset.** Its rustdoc promised that a supplied signal's
  current value is kept until the first solve, so a remounting caller
  warm-starts from its last measurement; with a caller-bound extent
  signal it delivered the opposite. There is no `(0, 0)` sentinel in
  that case, so the warm value itself spent the "first measurement is
  provisional" exemption and the placeholder solve arrived TRUSTED,
  clamping the bound offset to 0. A warm value is a remembered
  measurement, not one this mount took: the repair now captures what the
  signal held at build time and treats any observation still equal to it
  as "nothing has arrived yet". Fresh mounts and hint mode are
  unchanged.
- app: **select mode no longer steals a widget's drag.** With
  `app::selection` enabled, pressing a scrollbar thumb and dragging
  painted a text selection instead of scrolling: the layer claimed the
  gesture at the first cross-cell drag, and the claim cancels the
  pressed widget's pointer capture — so the thumb it had just grabbed
  went dead. Every drag surface in the engine had it: both `Scroll`
  bars, the `List` / `Table` / `FilePicker` internal bars, and
  `Viewport3D`'s orbit (a whole interaction mode lost while select mode
  was on). A press that lands on a drag-owning surface now arms no
  selection anchor at all, so the Down, the Drag and the Up reach the
  widget together. The ANCHOR decides: a drag that starts in content and
  crosses a strip still selects, and a bar that is hidden or has nothing
  to scroll owns nothing.

### Changed

- widgets: **an empty content-sized `Feed` no longer reserves a row.**
  It reported a height of one row even with no items, which was the
  floor that kept an unmeasured feed from collapsing to zero. With the
  measure answering truthfully that floor is gone, so an empty feed
  occupies no rows and a sibling beneath it moves up one. If you relied
  on the reserved row as spacing, add it explicitly.

### Added

- ui: **`Element::drag_zone`** — declare the sub-rect of an element that
  owns pointer drags, and the screen-text selection layer stands down
  over it. A sub-rect rather than a flag because `List`/`Table`/
  `FilePicker` handle their bar on the same element as their rows: only
  the strip stands down, every row stays selectable. Return `None` when
  nothing is grabbable right now — an invisible target must not swallow
  a selection either. This is what a third-party slider, splitter, or
  canvas drag needs to survive select mode.
- ui: **`UiTree::press_probe_at`** → `PressProbe` — the pane that would
  clamp a selection from a point plus whether a drag zone owns it,
  resolved in one descent. `pane_rect_at` is now a thin wrapper over it.
- ui: **`Element::rect_signal`** — an element publishes its own SOLVED
  rect into a caller-supplied `Signal<Option<Rect>>`, so an app can
  scroll one of its own children into view without re-deriving the
  engine's layout arithmetic. The clamp stays in the app (five lines
  over the rect and the viewport); what was missing was a way to learn
  where a child landed. Published from the LAYOUT pass, not from paint,
  and that is the whole point: the child an ensure-visible clamp must
  locate is by definition the one outside the viewport, which is exactly
  the one the paint cull skips. `None` means the element solved to ZERO
  AREA — clean absence rather than a position at the origin, which a
  clamp would read as "jump to the top". An unmounting element never
  publishes, so a signal re-bound from one child to another across a
  rebuild cannot receive the disposed child's rect afterwards.

## [0.4.0] - 2026-08-21

This release was prepared as `0.3.8` and is published as **0.4.0**: the
semver gate found two genuine source-breaking changes, and ADR-0001's
rule is that the gate's red is the cue to bump the version, never to
soften the gate. Both breaks are listed below with their migration; the
rest of the release is additive.

### Breaking

- gfx: **`ImageFormat` gained a `Gif` variant** and is now
  `#[non_exhaustive]`. An exhaustive `match` over the old two variants
  no longer compiles — add a `_` arm. The marker is the actual fix:
  this set grows every time a decoder lands, and the next one must not
  break downstream code again. `AnimationFormat` is `#[non_exhaustive]`
  from birth for the same reason.
- widgets: **`MarkdownView` is no longer `Send`/`Sync`/`UnwindSafe`/
  `RefUnwindSafe`.** The `fence_block` hook holds an
  `Rc<dyn FenceBlock>`, and a claimant is chosen per document by the
  app that owns it. These auto-traits were never designed in — they
  were an accident of the struct's previous fields — and nothing in
  this engine can use them: the whole reactive layer is `Rc`-based and
  single-threaded by construction. Code that sent a `MarkdownView`
  across a thread boundary must send the *source* instead and build the
  view on the UI thread, which is where it has to be built anyway.

### Added

- ui: **`StyledCanvas::register_link`** — a draw closure can mint a
  hyperlink id for `Style::link`, which previously only the render
  layer could do. Defaulted to `0` (no link), so every existing canvas
  compiles unchanged and text printed with a `0` link is ordinary text.
- widgets: **`FenceBlock`** — a seam that lets a fenced code block
  render as something other than code, INSIDE the document.
  `MarkdownView::fence_block(...)` installs a claimant; it measures the
  fences it recognizes and paints their rows, so a diagram lives in the
  document's own scroll surface, outline, and search index instead of
  forcing the app to split the document into interleaved widgets.
  Fences the claimant declines render as code, unchanged. The engine
  ships no diagram languages — this is how a sibling crate brings one.
- mermaid: **`MermaidFence`** — the claimant for ```mermaid fences.
  `MarkdownView::new(doc).fence_block(Rc::new(MermaidFence::new()))` is
  the whole integration. Renders once per (source, width, theme) and
  serves rows from that, so scrolling a long document does not
  re-render its diagrams.
- mermaid: the flowchart subset widened to what people actually write —
  **edge chaining** (`A --> B --> C`), **infix labels**
  (`-- text -->`, `-. text .->`, `== text ==>`), **`&` groups**
  (`A & B --> C & D`, a cross product), the **full arrow vocabulary**
  (any body length, `x`/`o` heads, `<-->`), five more **node shapes**
  (`((circle))`, `[[subroutine]]`, `[(cylinder)]`, `{{hexagon}}`,
  `>flag]`), and `click`/`linkStyle`/`class`/`direction` joining the
  recognized-and-dropped row instead of aborting a whole diagram.
- mermaid: **sequence control-flow blocks and activations**. `alt` +
  `else`, `opt`, `loop`, and `par` + `and` render as labeled frames
  with dashed branch dividers, nested to any depth; `activate` /
  `deactivate` and the `->>+` / `-->>-` message suffixes draw a bar on
  the lifeline, stepping right when one participant is active twice.
  Diagrams using these — the shape most real protocol and auth
  sequences take — used to fall back whole.
  In the IR a block is a TREE (`Block` holding `Branch`es), not a
  start/else/end token stream: the parser balances it once and names
  any mismatch (`alt` never closed, a stray `end`, `else` inside a
  `par`), so every consumer recurses over something that cannot be
  malformed. The `+`/`-` suffixes expand to the same
  `SeqItem::Activate`/`Deactivate` the keywords produce, so one
  concept reaches layout rather than two spellings of it.
  Nesting is capped at 64 and deeper input falls back BY NAME: layout,
  rendering and `Drop` all recurse over the tree, and a stack overflow
  aborts the host process — which a crate that renders mermaid out of
  someone else's markdown must never do.
- mermaid: **`subgraph` blocks flatten** instead of falling back —
  members render, the group box does not, and the loss is a notice.
  Nesting, `subgraph id [Title]`, and an edge naming a group are all
  handled. Group boxes need cluster support in the layout engine, which
  is a separate piece of work.
- render: **PNG screenshots** — `Screenshot::to_png()`, `to_png_with(PngOpts)`,
  `to_bitmap()`, and `write_png()`. Unlike the SVG exporter, which names a
  font family and hopes the viewer resolves one whose advance matches the
  grid, every pixel here is decided by the engine: text comes from an
  embedded 8x16 bitmap, and the ranges that must TILE — box drawing, block
  elements, braille, sextants — are drawn GEOMETRICALLY, so strokes meet
  exactly at every cell boundary on every machine. Output is deterministic
  (integer math, no floats, no map iteration) and round-trips through the
  engine's own PNG decoder. Bold, dim, reverse, underline, strike, wide
  glyphs, and veiled pixel-protocol regions are all carried; a character
  outside the table and the geometric ranges draws a hollow placeholder,
  never a wrong glyph. The capture tool now writes a `.png` beside each
  `.txt`/`.styled.txt`/`.svg`. The font generator REFUSES a `.notdef`
  substitution rather than embedding it: a hollow box that claims to be
  a glyph is indistinguishable from the honest placeholder, and hides
  the fact that the terminal will show tofu too.
- gfx: **animated GIF and APNG decoding**, plus a playback lane.
  `gfx::decode_animation(bytes)` decodes either into an `Animation` —
  frames, per-frame delays, loop count — and a still decodes as a
  one-frame animation, so one code path shows any picture.
  `widgets::AnimatedImage` plays one in the cell grid, with
  `.playing(signal)` to pause and `.repeat(bool)` to override the
  file's own loop declaration. Each frame arms exactly one timer for
  its own delay: nothing wakes between frames, and a paused, finished,
  or single-frame source arms nothing at all.
- gfx: **GIF stills**. `decode_image` and `probe_dimensions` accept GIF
  (first frame / logical screen descriptor), so markdown image blocks
  and `Image::from_path` take a `.gif` without knowing about animation.
- gfx: **video files are recognized and refused by name.** `.mp4`,
  `.mov`, `.avi`, `.webm`, and `.mpg` no longer report a hex dump of
  their magic bytes; they name the container and carry the command that
  converts them into an animation the engine can play
  (`ffmpeg -i IN -vf 'fps=12,scale=480:-1' OUT.gif`).
- examples: the family's four examples (`mermaid`, `mermaid_doc`,
  `workflow`, `network`) moved into the root crate, so
  `cargo run --example <name>` finds them and `cargo run --example`
  lists them. They compose the sibling crates through the root's
  existing dev-dependencies; nothing about the published extension
  crates changes.
- examples: `mermaid_doc` — a markdown page
  whose ```mermaid fences render as diagrams in place, with a `rust`
  fence left as code and an out-of-subset diagram falling back where it
  stands, so the whole contract is visible on one screen. The `mermaid`
  example's samples now cover chaining, infix labels, `&` groups, the
  shape vocabulary, and a flattened `subgraph` with its notice.
- mermaid: a diagram carries ONE flattening notice listing its groups,
  not one line per group, and a group-local `direction` no longer adds
  a second line — a reader cannot act on it, and the flattening notice
  already says the box is gone.
- examples: `animation.rs` — play a clip, pause it, cycle the mosaic
  family under it, and see a refused video file as a first-class state.
- tools: `make_anim_fixtures.py` regenerates the embedded animation
  fixtures byte-for-byte.

- examples: `scrollbar.rs` — four panes over the same rows (`Scroll` at
  two gutter widths, `List`, `Table`) to grab, drag, and compare the one
  strip they share, with live offsets underneath.
- widgets: **`Scroll::scrollbar_width(cells)`** — the scrollbar's
  reserved gutter is now a parameter (default 1, max 4) for apps with
  room for a comfortable mouse target. The cells come out of the
  content, as the 1-cell gutter always has.

### Changed

- widgets: **the scrollbar reads as a scrollbar.** The thumb is drawn
  with a full block (`█`) and the track with a thin rail (`▏`), instead
  of the box-drawing hairlines (`┃`/`│`) that made a 1-cell bar almost
  invisible on a dense screen. Block elements are also the safest glyph
  family on degraded terminals. Tests or snapshots matching the old
  glyphs should update. The `sweep_unicode_table_23` golden is re-minted
  for the new bar; `docs/captures` stills carry it too.
- widgets: **the scrollbar drags the way a scrollbar drags.** A press on
  the thumb takes hold and moves nothing; the drag that follows tracks
  the pointer row for row and keeps steering after the pointer leaves
  the strip; a press on bare track teleports the thumb under the
  pointer. The thumb also takes accent ink while the pointer is over the
  strip or a drag is live — the affordance that says it is grabbable.
  `Scroll`, `List`, `Table` and `FilePicker` all answer the pointer the
  same way; `Table` and `FilePicker` had no hover state at all before.
- widgets: **`Table` and `FilePicker` rows take hover ink**, the rule
  `List` rows have always followed (theme §3.2: a row is a borderless
  actionable, so the hovered one shifts its ink to `accent` with the
  background untouched). Selection outranks hover — the audited
  selection pair stays and BOLD marks the hot row, because the hover
  inks are not contrast-audited against `selection_bg`. A `FilePicker`
  directory row already wears `accent`, so hover carries BOLD there too.
  Hover motion still reports only where the app opts in
  (`RunConfig::hover_ink`).
- widgets: `List`'s scrollbar column is no longer inert. It grabs and
  drags like every other bar; presses there still never touch selection.
- gfx: the unrecognized-format message now reads `PNG, JPEG, and GIF
  decode, WebP/AVIF/TIFF do not`. Callers that display it verbatim need
  no change; callers matching its exact text should update.

### Fixed

- widgets: **grabbing the scrollbar thumb no longer jumps the content.**
  `Scroll` mapped a press onto an offset over a travel range that did
  not match the one the thumb was drawn on, so the press that grabbed
  the thumb displaced the view first — by up to 307 rows on a 3000-row
  transcript — and slid the thumb out from under the cursor. Placement
  and its inverse are now one seam with a property test over every
  reachable offset.
- widgets: `Table` and `FilePicker` resolved a row from the press row
  alone, so a press on the scrollbar column selected the row beside it —
  and, under the click-on-selected-activates rule, a second press could
  open a directory or commit a pick. The bar claims its own column now.
- widgets: a `Drag` arriving with no press of the bar's own (the driver
  drops a tree's capture when a press becomes a screen-text selection,
  and terminals emit motion-with-button after a lost release) no longer
  teleports the offset.
- widgets: **`TextArea` answers the wheel.** A long transcript in a
  read-only `TextArea` could only be scrolled from the keyboard, which
  is not how anyone reads a wall of text. The wheel now moves the
  window without moving the caret (the caret goes back to being
  followed the moment a key edits or navigates), and an event with
  nowhere left to go is left unconsumed so an outer `Scroll` still
  gets it. `MarkdownView`, `CodeView` and `RichTextView` are unchanged
  by design — they draw all their rows and are meant to be wrapped in
  a `Scroll`, which is what gives a document its wheel; the docs now
  say so on all three instead of leaving it to be discovered.
- mermaid: **the fallback's live link is reachable again.** The
  mermaid.live URL carries the whole diagram in its fragment, so on one
  row it truncated into dead text — too long to read, impossible to
  copy whole, clickable nowhere. It is now an OSC-8 hyperlink where the
  terminal has one, and WRAPS across rows where it does not, so a mouse
  selection can always take all of it.
- mermaid: five diagrams that rendered but rendered WRONG — the class
  that is worse than an honest fallback, because nothing tells the
  reader. Edge labels vanished in horizontal flowcharts (`LR`/`RL`
  dropped them while `TD` kept them); `"quoted labels"` kept their
  quote marks; `<br/>` reached the screen literally instead of
  breaking the line; a node declared twice took its FIRST label where
  mermaid takes the last; and an empty diagram drew a blank rectangle
  rather than saying it was empty.
- mermaid: sequence layout defects found by an adversarial pass, each
  now pinned by a test: an activation bar opened three rows below the
  arrow that started it; nested frames shared or escaped their
  parent's border; a long note or self-message label burst the frame
  it sat in; `activate` on an unknown participant invented one and
  reordered the columns; a divider label was truncated to nothing at
  narrow widths; `end note` was silently accepted as a block close;
  and layout was quadratic in block count (51 ms at 1600 blocks), now
  linear via bottom-up extents.

### Documentation

- api: new "Focus — who receives keys" section in the `ui` chapter — key
  and paste routing (focused node, root fallback), the four ways a node
  takes focus, the `.element(cx, &t).autofocus()` recipe for a field that
  should own the caret at startup, the initial focus modal overlays
  establish for themselves, and the per-key resolution order (handlers →
  element shortcuts → Tab traversal → global `Actions`), including why a
  bare-letter global shortcut is a trap in an app with a text field.
  Cross-linked from `TextArea`, README, getting-started, FAQ, and a new
  troubleshooting entry ("Typing does nothing until I click or Tab into
  the input").
- getting-started: the interactivity walkthrough now shows how to start
  with the caret in the field.
- llms: `llms.txt` and `llms-full.txt` regenerated for the focus material
  and this release's version facts.
- extensions: `abstracttui-graph` and `abstracttui-mermaid` release
  **0.3.0** with this engine — the mermaid subset, sequence blocks and
  the fence claimant land there, and mermaid's dependency on graph moves
  to `0.3`. Both crates carry their own CHANGELOG entries; version pins
  in `docs/graphs-and-diagrams.md` and the llms files follow.
- api: the "Diagrams" material gained the `FenceBlock` seam, the
  `MermaidFence` one-liner, the `TextArea` wheel line, the
  wrap-in-`Scroll` rule for the three document views, and the PNG
  exporter beside the SVG one — with the reason the PNG is the faithful
  artifact and the SVG the embeddable one.
- examples: the list is 31, with `mermaid`, `mermaid_doc`, `workflow`,
  `network`, `animation` and `scrollbar` joining it; counts refreshed
  across `docs/README.md`, getting-started and the llms files.
- contributing: a **release preflight** — `tools/preflight.sh` runs every
  CI gate in one pass (fmt, clippy and rustdoc at `-D warnings`, the
  workspace suite, MSRV, `cargo package`, and the semver gate), and
  starts by updating the local stable toolchain. Both of this release's
  CI failures were invisible to `cargo test`: a clippy lint that exists
  only on a newer stable than the laptop had, and a semver break that no
  test can see. CONTRIBUTING now says so, and says that a red semver
  gate means bump the version rather than soften the gate.
- ci: the semver gate covers **the whole published family** — the
  sibling crates have had registry baselines since 0.2.0, and ADR-0004
  always said they join the gate once published. One step per crate, so
  a red step names the crate that broke.

### Scope note — no video decoding

The engine decodes **no video codecs** and does not plan to. H.264,
H.265, VP9, AV1, and MPEG-1/2/4 are patent-pooled, and a correct
real-time decoder for any one of them is larger than this entire crate;
linking `libavcodec` (LGPL, and GPL as commonly built) would also put an
obligation question on every downstream user of an MIT engine. A video
file is therefore named and refused, never half-decoded. To play video,
decode it outside the engine — `ffmpeg -i clip.mp4 -f rawvideo -pix_fmt
rgba -` into a `reactive::bounded_source`, one `Bitmap` per frame — a
pattern documented in `docs/graphics-and-3d.md`. That dependency is the
caller's; this crate's own dependency list is unchanged.

## [0.3.7] - 2026-08-20

### Added

- layout: a debug notice for main-axis overflow — the other end of the
  zero-collapse class. When a column's flow children need more rows than
  its content box has and at least one of them cannot shrink, the solver
  names it in the same notices lane (`use_startup_notices`) that reports
  a child crushed to zero. Layout keeps solved rects truthful, so the
  surplus rows are painted outside the container, where a later sibling's
  paint can land on top of them; the notice reports how many rows were
  needed, how many were available, and the remedies. Debug builds only,
  once per situation, and deliberately scoped to columns whose parent
  does not already clip — a label wider than its cell is ordinary in a
  terminal UI and is not reported.

### Changed

- docs: `docs/getting-started.md` now states how `grow` interacts with
  content-derived starting sizes. `grow` shares the leftover, and a pane
  whose content can exceed the viewport asks for all of it first — so
  fixed siblings pay for the surplus, and grow ratios between two such
  panes apply to nothing. Pair `grow` with `basis(Cells(0))` on those
  panes. `basis` describes one element: a wrapper around a `Scroll`
  re-derives a content-sized starting size unless the wrapper carries
  `basis(Cells(0))` too.
- docs: `docs/api.md` scopes `shrink(0.0)` explicitly — it protects one
  element's box among its own siblings and cannot reserve room in an
  ancestor — and names `LayoutStyle::clip()` and `LayoutStyle::scroll()`
  in the layout vocabulary alongside the `Overflow` enum.
- docs: `docs/troubleshooting.md` gains a symptom-first entry for an
  input panel that is a row short and stops following the caret; both
  halves are one failure.

## [0.3.6] - 2026-08-20

### Fixed

- widgets: `TextArea` scrolls with the WHEEL. It owns its own window
  (it grows to `max_rows`, then scrolls internally) but answered only
  the keyboard, which made it the odd one out among the engine's
  scrolling surfaces. The wheel moves the window without moving the
  caret; any keystroke or edit re-attaches the view to the caret, and a
  wheel event with nowhere left to go is NOT consumed, so an outer
  `Scroll` still gets it.
- mermaid: the fallback's mermaid.live link is usable. The URL carries
  the whole diagram in its fragment, so on one row it was truncated to
  dead text — too long to read, impossible to copy, clickable nowhere.
  Where the terminal supports OSC 8 it is now one short hyperlinked
  row; where it does not, the URL wraps across rows so a mouse
  selection can take all of it.
- mermaid: the cylinder and hexagon badge sigils moved to `⌸` and `◈`.
  The obvious picks (`⛁`, `⬡`) are absent from DejaVu Sans Mono, and a
  glyph a complete monospace font lacks is a glyph the terminal will
  draw as tofu.
- mermaid: five defects where a diagram RENDERED but rendered wrong —
  worse than falling back, because nothing said so:
  - horizontal (`LR`/`RL`) flowcharts silently dropped edge labels: the
    label run was left-anchored from the midpoint, so it collided with
    the downstream card and was suppressed. Measured on the crate's own
    example, one of three labels survived. Labels are centred in the
    rank corridor now, nudged along the edge before giving up, and the
    corridor is sized from the widest label the diagram carries.
  - quoted labels kept their quotes: `-->|"yes, always"|` rendered with
    the quote characters, in edge labels, state transitions, participant
    aliases, and message text. People quote precisely when a label has
    a comma.
  - `<br/>` reached the screen as literal text inside a one-line card;
    it flattens to a word break, with a notice.
  - a node declared twice used the FIRST declaration; mermaid uses the
    last, so the engine drew a different diagram than the source
    described.
  - a header with no statements drew an empty rectangle,
    indistinguishable from a broken renderer; it says what it is.
- widgets: images draw at the terminal's own mosaic density.
  `widgets::Image` and markdown image blocks pinned half blocks (1x2
  subpixels per cell) regardless of what the terminal proved — the
  documented behavior was already capability-driven selection. Both now
  follow `MosaicMode::auto`: quadrants (2x2 per cell) wherever UTF-8 and
  color are proved, braille on monochrome-class terminals, half blocks
  on a legacy codepage. Measured on a photograph in a 24x32 cell pane,
  20.5 dB → 23.5 dB PSNR. The family resolves per draw, so a capability
  upgrade sharpens the next repaint. `Image::mode(...)` still pins a
  family — `MosaicMode::Sextant` (2x3) is the denser opt-in where the
  font carries the Unicode 13 block sextants — and the conservative
  default capabilities still answer half blocks, so headless output is
  unchanged.

## [0.3.5] - 2026-08-20

### Added

- gfx: **progressive JPEG decoding**. `gfx::decode_image` and
  `gfx::jpeg::decode` now read SOF2 (progressive) frames beside the
  baseline and extended-sequential ones, with spectral selection,
  successive approximation, EOB runs, and restart markers. Progressive
  is what most editors emit by default, so image previews, markdown
  image blocks, `Image::from_path`, and GLB base-color textures accept
  the files users actually hand them instead of reporting
  `jpeg: progressive JPEG not supported`. Sequential decoding is
  unchanged in behavior and output.
- gfx: single-component (non-interleaved) JPEG scans decode, so
  multi-scan **sequential** files — previously rejected by name — now
  decode as well.

### Changed

- gfx: unsupported-format messages no longer say "baseline JPEG". The
  rejection text is now `image: unrecognized format (magic ...); PNG and
  JPEG decode, GIF/WebP/AVIF/TIFF do not`. Callers that display the
  message verbatim need no change; callers matching on its exact text
  should update.
- gfx: JPEG scan-header validation reports finer reasons —
  successive approximation with `Ah != Al + 1`, a progressive AC scan
  carrying more than one component, a progressive DC scan with
  `Se != 0`, and any frame component the scans never mention each
  reject by their own name. Arithmetic-coded, lossless, hierarchical,
  12-bit, and CMYK JPEGs reject by name as before.

### Fixed

- ci/tests: the RT5 controlling-terminal probes fork the test binary to
  give their pty child a real ctty, and fork from the THREADED default
  suite deadlocks in the parent's atfork handlers on GitHub's macos
  runners — the macOS test job hung to its 30-minute timeout. The two
  probes are now ignore-gated into the serial live tier, where the CI
  live-pty jobs (ubuntu, and a new macos leg for the Darwin verdict
  halves) run them with `--test-threads=1`. Local invocation:
  `cargo test --lib -- --ignored --test-threads=1 term::rt5_live_tests`.

## [0.3.4] - 2026-08-19

### Fixed

- render: `Screenshot::to_svg` produced files that DISTORT in
  Chromium-based viewers: merged text runs contributed no characters
  for never-painted cells while `textLength` still spanned them (every
  glyph in the run stretched), and run padding used real spaces under
  `xml:space="preserve"`, which Chromium ignores — leading/trailing
  spaces collapsed and stretched the survivors. Blank cells now emit
  U+00A0, so a run's character count always equals the cells it spans
  and nothing is collapsible. Affects every SVG export.

### Added

- widgets: **`DrawerDock`** (app-kits 1255) — a right-edge rail of
  always-visible vertical tabs, each fronting a docked side panel: at
  most one open, and the panel column vanishes entirely while none is.
  The panel DOCKS in layout (content reflows around it) — the
  transient, sliding, scrimmed cousin remains `app::drawer`. Open state
  is a bindable `Signal<Option<String>>` (`None` = collapsed): the dock
  renders and mutates it, apps drive it from keys or restore it across
  sessions. Closed drawers are disposed (the PageHost generation-scope
  recipe; durable state lives in app signals outside the builders).
  Tabs carry reactive badge dots (`drawer_badge`); titles truncate
  clear of the ✕ close corner and rail labels render one grapheme
  cluster per row. Collapse via the active tab, the panel's ✕ corner
  region, or Esc while focus is inside the panel. Drawer builders must
  not write `open` synchronously (redirect from `on_change` or an
  effect; debug builds assert). `cargo run --example drawer_dock`
  demonstrates it;
  `tests/shot_drawer_dock.rs` drives every state through wire-level
  clicks and doubles as the screenshot harness
  (`DRAWER_DOCK_SHOTS=<dir>` writes SVG captures).

## [0.3.3] - 2026-08-19

`0.3.2` was tagged but never reached crates.io: the release pipeline's
publish guard reported the version as already present and skipped it.
`0.3.3` supersedes it and contains everything 0.3.2 listed. A dependency
on `0.3.2` cannot resolve from the registry — require `0.3.3`.

### Fixed

- widgets: the scrollbar thumb keeps a usable minimum length. The
  proportional height of a long buffer rounds to zero (2000 rows in a
  20-row pane), which drew a single-cell thumb that is hard to see and
  impossible to follow while scrolling. The thumb now has a floor of
  three cells, yielding on very short bars so it always keeps room to
  travel, and still filling the track when the content fits. Affects
  every scrollbar in the engine: `Scroll`, `List`, `Table`,
  `FilePicker`.
- app: a successful clipboard copy now reports its size — `copied 240
  characters (3 lines) to the clipboard` — instead of announcing which
  route it took. A copy leaves the app, so its size is the only evidence
  the user has that it landed and landed whole. A warning is reserved
  for the case that needs action: no working clipboard route at all.
- ci: the core publish step always attempts `cargo publish` and checks
  the sparse index only to excuse a failure, so a release can no longer
  report success without publishing.

## [0.3.2] - 2026-08-17

### Added

- widgets: **Codex-compatible navigation chords in `TextInput` and
  `TextArea`** (first-app/1310) — Codex's default editor keymap adopted
  verbatim: `move_word_left`/`move_word_right` (Alt+b/Alt+f, Alt+←/→,
  Ctrl+←/→), `move_line_start`/`move_line_end` (Home/Ctrl+A,
  End/Ctrl+E), `delete_backward_word` (Alt+Backspace, Ctrl+Backspace,
  Ctrl+W) and `delete_forward_word` (Alt+Delete, Ctrl+Delete, Alt+D).
  Shift extends the selection by word on every form. The letters claim
  exactly one modifier, so AltGr (Ctrl+Alt) never reads as a word chord.
  Codex's character-motion, kill and yank chords (`Ctrl+B`/`F`/`D`/`U`/
  `K`/`Y`) are deliberately NOT claimed — they collide with app
  bindings too often. Note that a focused editor now consumes the
  chords above, which previously fell through to global actions.

- widgets: `scroll::freeze_follow_tail` / `scroll::follow_tail_frozen` —
  hold every follow-tail `Scroll` on the thread still without
  disengaging it. Frozen, a pinned scroller keeps the rows it is showing
  and appends grow below the viewport; thawing re-pins to the tail as it
  stands then (`follow` never flips, so "following" chrome does not
  flicker).

### Fixed

- widgets: an anchor parked ON the caret (Shift+Left then Shift+Right)
  survived the next delete, which moved the caret out from under it and
  turned it into a phantom one-character selection that the following
  keystroke silently replaced. `delete_selection` drops an empty anchor
  in both text widgets now.
- widgets: a word delete at the buffer edge reported an edit that never
  happened — holding `Alt+Backspace` at position 0 fired `on_change`
  (and pushed history) per key repeat.
- app: a live screen selection now FREEZES follow-tail scrollers
  (first-app/1300 — `app::selection` drives the freeze above). Selection is
  screen-space, so a streaming transcript that kept scrolling under a
  drag copied whatever landed on those cells by release: the highlight
  said one thing and the clipboard got another. Now the transcript holds
  still for the length of the drag and returns to the live tail when the
  region clears. Field report: abstractcode-tui, 2026-08-16 ("I cannot
  copy text while it works"). No app wiring — streaming apps inherit it.

## [0.3.1] - 2026-08-01

### Fixed

- app: the drawer header's ✕ close affordance now activates for a left
  press anywhere in the header row's trailing corner REGION (the glyph,
  the padding margin beside it, and two cells of jitter room before
  it), not just the exact glyph cell. The ✕ is a one-cell target at the
  panel's outermost column — precisely where a real terminal whose
  window width is not an exact multiple of the cell width quantizes an
  edge click into the neighbouring column. A cell-perfect synthetic
  test suite cannot observe that class of miss; the field report
  (agora-tui, 2026-08-01: "cannot close the preview with the button")
  is the evidence. Content clicks are unaffected: the region is header
  chrome only, and the title area stays inert.

## [0.3.0] - 2026-07-30

`0.2.27` was published with the `RunConfig` change below and yanked: the
new fields break exhaustive struct literals, which a patch release must
not do. Use `0.3.0`.

### Added

- widgets: `List::on_remove` — removable rows in one call. Draws the
  trailing `✕`, routes the click, and re-settles selection on the
  rebuild so it can never name a row that no longer exists. Replaces
  `row_accessory` + `accessory_width` + `on_accessory_click` + a
  hand-rolled glyph for the dismiss case.
- widgets: `List` hover ink — the row under the pointer takes accent ink
  and the hot zone takes bold, so pointing at a row's accessory keeps the
  row lit. A hot `on_remove` dismiss draws in `error`, matching the Block
  close affordance; a plain `row_accessory` badge draws in `accent`,
  because red would misreport an unread count. Selected rows keep their
  audited selection pair. Hover and clicks resolve through one hit test,
  so what lights up under the pointer is exactly what a press acts on.
- widgets: `List::offset_y` — bind the first visible content row, the
  `Scroll::offset_y` convention. Without it a rebuild starts back at the
  top, so dismissing a row scrolled the reader to the head of the list.
  A bound offset is clamped into range on every build.
- app: `RunConfig::hover_ink` — opt in to `MouseMode::AnyMotion` (mode
  1003) so hover-reactive visuals receive motion with no button held.
  Off by default: 1003 reports every pointer cell, and an app with no
  hover visuals should not wake its event loop for it. Setting the flag
  keeps kitty-keyboard auto-detection, which hand-building `EnterOptions`
  would forfeit.
- app: `RunConfig::platform_clipboard` — refuse the host clipboard
  fallback (`pbcopy` / `wl-copy` / `xclip`). It spawns a child process
  synchronously from the UI thread, so embedders and test harnesses can
  now decline it.
- app: `App::run_with(cfg)` — `App::run` against the platform terminal
  with an explicit `RunConfig`, so opting into the above needs no
  hand-built `Terminal`.
- examples: `interaction_affordances.rs` — hover ink, removable rows,
  live filtering, and nested scroll wheel bubbling. The filter shows the
  index-mapping rule: a filtered list reports positions in the subset it
  was given, so the example maps back before touching its own data.

### Fixed

- widgets: removing the selected row left `selection` naming a row that
  no longer existed — no row highlighted, `access_value` announced a
  phantom row to screen readers, and the first arrow key moved the wrong
  way. Selection is now re-derived on every build: by
  [`List::selection_key`] when the key survives, otherwise the same slot
  clamped into the shorter list.
- widgets: `List::scroll_to` uses ensure-visible row math (not a raw row
  top clamp), shares that math with keyboard selection, and resolves
  against the measured viewport height; empty lists no longer panic.
- widgets: `List` / `Scroll` wheel events bubble to a parent scroller
  when the offset is already at the top or bottom, so a nested list has
  no dead zone at its edges. An unmeasured `Scroll` still consumes the
  gesture rather than handing it to an ancestor.
- widgets: `Scroll` no longer skips the offset repair when content is
  exactly viewport-height. The guard meant a measured pane that shrank to
  its viewport kept a stale offset and rendered blank until a gesture
  rescued it — the 0281 field bug the repair exists to prevent.
- widgets: wheel-scrolling a follow-tail `Scroll` computes from the
  pinned position in one write instead of two, so a wheel-up no longer
  jumps to the head and each tick notifies the graph once.
- widgets: hovering a `List` and then wheeling re-resolves the hot row —
  the ink no longer lights a row the pointer has left.
- widgets: `List` rows built with `rich_items` take hover ink too. It is
  the row's base ink, so spans that set their own color keep it.
- widgets: an empty `List` no longer announces a selected row through
  `access_value`; it reports `0 items`.
- examples/presence_board: the accessory glyph is `✕` U+2715. The
  previous `×` U+00D7 is East-Asian-ambiguous and could take two cells,
  overflowing the accessory column on terminals set to ambiguous-wide.
- app: a copy that reached the host clipboard no longer also emits OSC
  52. Terminals and tmux cap that payload, so the second write could
  truncate a long selection the host had stored whole. When there is no
  host clipboard (or it fails), OSC 52 is still sent even unadvertised.
- app: `cargo test` no longer shells out to the host clipboard. The
  previous `cfg!(test)` guard never covered integration tests, so the
  suite overwrote the clipboard of whoever ran it.

### Changed

- **BREAKING** app: `RunConfig` gained the `hover_ink` and
  `platform_clipboard` fields. Adding fields to a constructible struct
  breaks exhaustive literals, which is why this is `0.3.0` rather than a
  patch. Construct it with `..RunConfig::default()` and the addition —
  and any later posture flag — costs you nothing:

  ```rust
  let cfg = RunConfig { hover_ink: true, ..RunConfig::default() };
  ```

- widgets: the `List` accessory column is one click target edge to edge
  on the row that draws it, and rows whose `row_accessory` returns `None`
  leave that column as ordinary body. Accessory clicks still never move
  selection.

### Performance

- widgets: `List` resolves each row's accessory label once per build and
  keeps it truncated and measured. Painting and hit-testing borrow it, so
  hover motion and row painting no longer allocate per row per frame.
- widgets: `List` measures its viewport through the shared `size_probe`
  seam instead of writing a signal from its draw closure. Paint no longer
  mutates reactive state (RT1-2), which could flush effects mid-walk and
  tear the frame being painted.

## [0.2.26] - 2026-07-29

### Added

- widgets: `List::row_accessory` / `on_accessory_click` — trailing column with
  its own hit target (engine-owned body/accessory/scrollbar widths; no manual
  column math). `List::rich_items` draws styled spans on the body column.
  `List::on_row_double_click` — Table-style timed double-click on the row
  body (`EventCtx::click_count() >= 2`); supersedes `on_activate` for that
  press when bound.
- ui: `Element::on_paste` — Capture-phase paste intercept on the path toward
  focus (`PasteAction::Consume` stops before the focused editor).
- examples: `presence_board.rs` — agent sidebar with rich rows, double-click
  DM, trailing × moderation affordance.

### Documentation

- `docs/api.md`, `docs/faq.md`: List accessories, `click_count()` semantics,
  scrollable rich list recipe, app-level paste hook.
- `examples/README.md`: `presence_board` on the learning path.

## [0.2.25] - 2026-07-28

### Added

- term: `platform_clipboard` — when the terminal does not advertise OSC 52
  copy, selection release-copy and explicit `copy_to_clipboard` calls use
  the host clipboard (`pbcopy` on macOS, `wl-copy`/`xclip` on Linux,
  `clip.exe` on Windows). The driver shows a one-time labeled notice when
  the fallback path is used.

## [0.2.24] - 2026-07-26

### Added

- app: `ReasoningSelect` — the reasoning-effort control (backlog
  app-kits/1250, the cross-seat reasoning plan's tui section). The
  effort ladder `none|minimal|low|medium|high|xhigh` + `auto`
  (`REASONING_LADDER`/`REASONING_AUTO`); capability facts arrive AS
  DATA (`ReasoningFacts::capable/non_reasoning/unknown`,
  `#[non_exhaustive]`) and the widget enforces the three-state
  coupling: capable offers auto/none + the DECLARED levels only
  (verbatim, deduplicated); non-reasoning renders locked
  (`r: none (locked) — model does not reason`), faint, unfocusable,
  and refuses to open; unknown is locked-to-none with a
  "set anyway (capability unknown — passed verbatim)" override row
  that unlocks the full ladder per instance (remount-with-fresh-facts
  is the documented model-change reset). Composes the select-family
  core (movement, type-ahead, owned SCREEN-anchored popup — the
  inside-a-Modal anchor pin carried over); `on_change(&str)` fires
  once per changing commit against the EFFECTIVE value; the engine
  mints no wire vocabulary (apps write the `thinking` key).
- app: `reasoning_label`/`reasoning_label_glyph` + `LockState` — the
  parity footer grammar (`r: <value>`, ` (locked)` /  ` ⊘` when
  locked), ONE public source for code-tui/code/console footers,
  golden-tested. Glyph research recorded: no padlock exists outside
  emoji-data; `⊘` U+2298 is the one candidate narrow in BOTH
  unicode-width conventions; the PLAIN form is canonical.
- widgets: `ThinkingFold` + `ThinkingFoldState` — the reasoning-text
  fold: a Disclosure-based card, FOLDED by default, muted "Thinking"
  title, token-count detail slot, body through the shared markdown
  typeset recipe (fences/tables tint mid-stream; capped at
  `max_body_rows` with a scrollbar past it). Streaming semantics
  pinned: `append(fragment)` re-typesets the open tail only and
  advances a PER-APPEND dot indicator (data-driven — no timers, a
  quiet or completed fold schedules nothing); `complete(aggregate)`
  REPLACES the fragments (last-wins; double-complete replaces again);
  post-complete fragments are refused. Input is result METADATA,
  never parsed from reply prose.
- widgets: `Disclosure::title_muted(bool)` +
  `Disclosure::detail_signal(Signal<String>)` — the ambient-card title
  tone and the LIVE detail slot (writes repaint the title row without
  remounting it, so a focused header keeps focus; empty = none; the
  signal wins over the static slot). ThinkingFold is the first
  consumer.
- examples: `reasoning.rs` — a fake chat turn streaming a ThinkingFold
  (fragments, then the recomposed aggregate: last-wins visible on
  screen) + a footer ReasoningSelect cycling three fake models
  (capable / locked / unknown with override), the remount-reset
  recipe, and the wire line showing the APP writing the `thinking`
  key. Headless-safe (skips cleanly without a tty).

## [0.2.23] - 2026-07-25

### Documentation

- faq.md: new entry "How does AbstractTUI compare to ratatui, Textual,
  Bubble Tea, notcurses, and Ink?" — the architectural comparison
  (update/rendering models side by side, the structural differences in
  media and headless testing, and the honest maturity limits: young
  ecosystem, Windows compile-checked only, a11y roles without a
  screen-reader bridge, no async-runtime integration), cross-linked to
  architecture.md. llms.txt/llms-full.txt re-spliced.

### Added

- tests: the modal-over-page honesty net (`tests/wave_modal_bg.rs` +
  `wave_modal_bg_parts/fixture.rs`) — the gateway-console field report
  "that modal crashes the background" (operator screenshot 2026-07-25)
  investigated repro-first: the console's exact screen shape (PageHost
  chrome, review page with grow/pinned blocks, the 76x18 sandbox
  modal) driven through the real `Driver`/`CaptureTerm` across the
  whole operator session — open (store reset riding the open's own
  batch), Select popup over the modal, toast raised + expired over the
  modal, typing, page dyn re-renders UNDER the open panel, busy-line
  ticking, resize ladders incl. width- and height-clamped panels and a
  page in clean-absence crush, close — at seven sizes with two oracles
  at every step (forced-full-redraw equality; byte integrity outside
  the panel ∪ legit bands). All green at HEAD: the incremental
  pipeline is honest for this class; the screenshot decodes as the
  DESIGNED composition of an oversized, undressed translucent panel
  over a dark page (console-side fix, one chokepoint —
  `reviews/wave13/modal-bg-diagnosis.md`, consumed by the gateway
  seat). No engine code changed.

### Added

- widgets: `Block::on_close` — the panel close affordance (backlog
  app-kits/0605, operator order: "a cross … on each discussion panel so
  I can close them and the other panels get more space"). Opt-in per
  panel (callback presence, the `on_click`/`Drawer::on_close`
  convention): a muted `✕` (U+2715 — East-Asian-narrow, emoji-data-free;
  `×` U+00D7 is Ambiguous and was rejected) rides the title row's right
  end inside the border corner; hover tints it `error` (a
  consequence-bearing action, the diff-vocabulary tint), press adds
  BOLD. MOUSE-ONLY and never focusable (a focusable ✕ steals a panel's
  first focus — the drawer 0.2.12 lesson; keyboard close stays
  app-side), activating on press + release-inside (the Button 0.2.20
  capture convention — never fire-on-down). Truncation order pinned:
  the title truncates and then disappears BEFORE the ✕ yields its
  padded 3-cell run, the pads drop next (bare glyph), and at 1–2 total
  columns the ✕ yields too — nothing ever paints on or outside the
  frame, crushed blocks (zero area either axis) paint and hit nothing.
  `on_close` may dispose the panel's scope synchronously (the 0297
  disposal law — removing the pane in the callback IS the intended
  usage; survivors re-flex into the space). Honest a11y: a `button`
  labeled `Close {title}`, outside the tab order. Composes inside
  `PageHost` pages, `Drawer` overlays (screen-space clicks translate
  to the layer) and `Scroll`ed columns mid-scroll; parked closable
  blocks cost zero idle bytes (all Driver-level test-pinned).
  `examples/widgets.rs` gained a closable-panels row (restore button
  included); docs/api.md gained the Block close-affordance section.

### Added (content rendering — wave 13, ADR-0005)

- adr: ADR-0005 "Content rendering responsibilities" — markdown / code /
  diff / JSON / YAML text rendering IS core (pure cell math, zero
  dependency pressure, every app class needs it; the `abstracttui[md]`
  feature idea is rejected per ADR-0004's classification); diagram-class
  content stays extension territory (mermaid); mdpad remains an app and
  the quality bar. Driven by the operator's console complaint ("the
  markdown viewer is absolutely terrible and it doesn't even scroll …
  not rendering tables either in panels"); the console's own bare-text
  rendering is reported to the gateway seat in
  `reviews/wave13/console-md-adoption.md`.
- widgets: `MarkdownView` and `CodeView` carry an INTRINSIC MEASURE —
  markdown answers its typeset row count at the offered width (one
  width-keyed cache shared with the draw, so clamps can never drift
  from pixels), code answers lines × (gutter + longest line).
  `Scroll::new(view)` now scrolls the true extent out of the box (the
  wave-12 "Scroll over measureless content collapses to zero" class,
  fixed in the engine), and content-sized panels hug the document
  instead of rendering NOTHING (the vanished-table-in-a-Modal repro).
  Both defaults gained `basis(Cells(0))` beside `grow(1.0)`, so
  definite flex layouts are byte-stable and fixed siblings are never
  crushed (the 0240 modal-overflow class, guarded by test).
- text: `JsonLexer` + `YamlLexer` + the `DataKind` vocabulary
  (`#[non_exhaustive]`, the `DiffKind` precedent — keys are not a
  `TokenKind` the frozen C-like vocabulary can express), and
  `widgets::data_token_color` — the ONE data-kind→ink mapping: keys
  `syntax_func`, strings `syntax_string`, numbers `syntax_number`,
  literals `syntax_keyword`, comments `syntax_comment`, punctuation
  `syntax_punct`, YAML tags/anchors/doc-markers `syntax_type`.
  `CodeView::lang("json"|"jsonc"|"json5"|"jsonl"|"ndjson"|"yaml"|"yml")`
  routes; ` ```json `/` ```yaml ` markdown/Feed fences tint through the
  same recipe. Stateless per line, total over hostile bytes
  (goldens + a mixed-UTF-8 corpus pinned).
- render/md: `TableBlock.declared` (+ `with_declared`) — records
  whether each column's alignment was WRITTEN (`:--`) or defaulted
  (bare `---`); `parse_doc` fills it from the delimiter row. Enables
  the numeric auto-alignment below without ever overriding an
  explicit marker.

### Changed (content rendering — wave 13)

- widgets/markdown tables: the overflow ladder is now HONEST. Under
  crush the old fair-share/Flex mix clamped columns to zero in
  first-come order (rightmost cells silently vanished — the operator's
  "tables don't render in panels" shape). Now every column floors at
  `min(natural, 3)` and grows toward natural proportionally to need
  (largest-remainder tiling, the shared `distribute`); when even the
  floors overflow, the grid degrades to a RECORD layout — `Header:
  value` lines per row, labels bold, records blank-separated, long
  values wrapped. Nothing is ever silently dropped (repro tests:
  `crushed_columns_floor_instead_of_zeroing`,
  `unfittable_table_degrades_to_records`).
- widgets/markdown tables: numeric columns with NO written alignment
  marker auto-right-align (the mdpad rule — "the way a human would lay
  them out"); explicit `:--`/`:-:`/`--:` are honored verbatim; a
  word-shaped cell keeps the column left; conservative numeric test
  (digits + sign/grouping/percent/currency only).
- widgets/markdown headings: H3+ carry a faint hash prefix (`### ` in
  `text_faint`, ported from mdpad) — L1/L2 stay clean (ink-differentiated),
  deeper levels stay tellable apart where the inks stop
  differentiating. The outline fold points at the same rows (anchor
  test updated deliberately: heading rows now END with the heading
  text at H3+).

## [0.2.21] - 2026-07-25

### Added

- theme: first-class polarity (backlog app-kits/0595). `ThemeMode::{Dark,
  Light}` — a closed enum (the decisive-ground invariant admits no third
  value) — `Theme::mode()` derived from the audited `dark` flag (one
  source, never a second luminance threshold), and
  `theme::themes_by_mode(mode)` listing one mode's themes in the curated
  order (house palette first, then families, runtime registrations
  trailing; ordering documented and test-pinned).
- app: `toggle_mode()` — flip dark ↔ light keeping the user's theme
  CHOICE per mode. `set_theme` (the one signal-write choke point) records
  every switch as its mode's last-used theme, so
  `nord → toggle → abstract-light → toggle → nord` round-trips; a mode
  never visited falls back to its house palette (first-of-mode by the
  documented ordering).
- app: `ThemeSwitcher` — the drop-in one-cell theme control for any
  app's chrome, composing the select-family substrate (`pub(crate)`
  select core + the OWNED anchored popup) instead of hand-rolling a
  fourth movement/type-ahead implementation. Menu face
  (`ThemeSwitcher::new()`): a `☾`/`☼` icon button (glyph shows the
  CURRENT mode; both glyphs East-Asian-neutral and emoji-data-free —
  deliberately not `☀` U+2600, which some terminal stacks promote to a
  double-width emoji) opening a grouped Dark/Light popup — headers as
  skipped rows, current theme marked `●`, live preview on movement
  (the `commit_on_move` theme-picker semantic), type-ahead with
  repeated-letter cycling, Enter/click commits, Escape restores the
  pre-open theme, outside press keeps the preview; the menu re-resolves
  its own tokens per preview step; SCREEN-space anchored (correct
  inside `Modal`/`Drawer` — the anchored-layer P1 class, test-pinned)
  with the highlight window capped to the solved rect on short
  viewports. Toggle face (`ThemeSwitcher::toggle()`): one click =
  `toggle_mode()`, no popup. `on_change(|theme|)` fires once per switch
  that sticks (never on previews, Escape, or mechanical dismissals).
  Zero idle while closed (test-pinned). A11y: `button "theme"` /
  `"toggle theme mode"` with the active theme label as value; the popup
  is a `menu` of `menuitem` rows. Wired into `examples/themes.rs` (both
  faces) and `examples/shell.rs` (footer). Docs: theming.md "Theme
  modes & the switcher" + api.md "app::ThemeSwitcher".
- Survey note (the abstractuic port audit, re-run this wave): the
  engine's 26-theme registry is a strict superset of abstractuic's 21
  `THEME_SPECS` themes, and every one of the 21 matches today's
  `theme.css` byte-for-byte on all twelve seeded fields — zero drift,
  nothing new to port, no value changes shipped (themes apps pin are
  never churned cosmetically).

## [0.2.20] - 2026-07-25

### Added

- widgets: file-attachment surfaces (backlog first-app/0273, the
  code-tui field request — commons#5407/5408). Three additive pieces:
  `TextInput::on_paste` + `TextArea::on_paste(FnMut(&str) ->
  PasteAction)` intercept every paste BEFORE insertion with the raw
  text (`PasteAction::{Insert, Consume}`, `#[non_exhaustive]`;
  `Insert` is byte-identical to an unhooked editor, `Consume` inserts
  nothing — no `on_change`, caret/history untouched; fires in masked
  fields; disposal-safe from both arms); `input::paste::classify` —
  the pure, zero-I/O file-drop classifier corpus-tested against the
  researched drop spellings of Terminal.app, iTerm2, Ghostty
  (incl. the GTK newline-joined multi-drop), WezTerm (all five
  `quote_dropped_files` modes), kitty, Windows Terminal (incl. WSL
  single-quoting), GNOME/VTE (`g_shell_quote`d paths) and raw
  `file://` uri-lists, with the documented refuse-when-ambiguous
  policy (a false positive eats user text; a false negative just
  pastes); and `FilePicker` — the modal-friendly picker widget
  (breadcrumb, live type-to-filter, kind glyphs + optional size
  column, keyboard nav, opt-in multi-select with cross-directory
  marks, `on_pick`) over the pure `FileSource` seam with
  `StdFileSource` (`std::fs`, dirs-first case-insensitive, hidden
  toggle) beside it. New example `examples/attachments.rs` wires all
  three; api.md gains the "File attachments" section with the
  terminal-drop reality table.

## [0.2.19] - 2026-07-25

### Fixed

- examples: the pixel-review wave — every example captured in staged
  states through the screenshot pipeline and reviewed as renderings;
  five examples shipped broken or degraded pixels (components stat
  cards and grid cards rendered EMPTY, gallery's badge strip
  overpainted its panel border, dashboard's io meter leaked through a
  border and its help modal crushed its key list, voice_mock's meter
  and scope were structurally invisible, shell's reader page was
  empty, decide's footer split across a gap row, screenshot's note
  dropped its filenames). All fixed; `docs/captures/` refreshed for
  the affected examples (two-run byte-identical determinism held).
- docs: guide staleness sweep — graphics-and-3d.md signature +
  canvas cross-link + screenshot-veil honesty + Viewport3D default;
  live-data.md gains the one-clock `set_loop_clock` testing note;
  faq/troubleshooting damage-visualizer honesty
  (`render::Compositor::set_debug_damage` is embedder-only today);
  graphs-and-diagrams.md mermaid subset table re-synced verbatim with
  the crate (four rows had drifted).

### Added

- rustdoc: type-level docs for eleven previously bare docs.rs pages
  (List, Table, Block, Tabs, Scroll, TextInput, MarkdownView,
  CodeView, Image, Viewport3D, PageHost) plus expanded Scope and
  Style/LayoutStyle orientation docs.
- internal: 12 of the 26 oversized engine files split into named
  `#[path]` siblings (the whole `three/` family, term/caps, ui/mod,
  ui/tree, app/overlays, testing/vt, term/unix — zero behavior
  change, every public path preserved; inventory in backlog 0990).
  All 19 perf budgets re-run and pinned
  (`reviews/wave12/perf-status.md`) — zero emission drift from the
  week's changes; the held-borrow reentrancy contract documented on
  `widgets::SharedCallback` with two tripwire tests; Windows msvc
  check clean workspace-wide.
- examples: `capture -- review` family — staged multi-state review
  shots for every example (never published, never part of `all`).

## [0.2.18] - 2026-07-25

### Added

- widgets: canonical `.view(cx)` on every element-only widget —
  Sparkline, LineChart, BarChart, Progress, Spinner, Badge, Separator,
  RichTextView, CodeView, MarkdownView, Logo (api.md's "the canonical
  build is `.view(cx)`" sentence was false for these eleven: they had
  only `element(&tokens)`). Uniform shape: theme tokens resolve from
  context; `element` stays the explicit-theming door. Pinned by
  `wave11_review::canonical_view_builds_render_for_every_element_only_widget`.
- reactive: `set_loop_clock(Option<Instant>)` is public — custom loop
  authors driving `run_due_timers` publish their clock around user-code
  phases exactly as the driver does automatically, so timer ARMS ride
  the same injected timeline as fires; `None` restores real-time
  arming for bare rigs.
- examples: `activate` — selection vs activation on `List` and `Table`
  side by side (Enter/Space always; the timing-free click-on-selected
  picker gesture; `Table`'s true double-click), with one narrated
  status line — the 0.2.16 double-click convention's smallest runnable
  teacher. Referenced from api.md's Double-click section.
- tests: ten new pty smoke cases (`tests/live_smoke.rs`, `--ignored`) —
  feed, gallery, decide, drawers, shell, screenshot, caps plus the
  extension examples workflow/network/mermaid: every example in the
  repo now runs under the VT referee (the shared build is
  `--workspace --examples`). Driver-level coverage fills in
  `tests/wave11_review.rs`: live theme switching through the Driver
  with a screenshot diff, and the first Viewport3D integration test
  (render/orbit/zoom through real SGR input).

### Fixed

- reactive: timer arm/fire clock coherence — `after`/`interval` (and
  `Connection` retry arms) measured their deadlines from a fresh
  `Instant::now()` but FIRED against the loop's injectable clock, so
  under an injected test clock on a loaded machine a zero-delay timer
  could never come due (live symptom: the drawer feed-page scroll test
  flaking in full-suite runs — the Scroll width probe's `after(0)`
  never fired). Arms now measure from the LOOP's clock: the turn's
  published time inside a driven turn (via the new `set_loop_clock`,
  published/cleared by the driver around each turn), the fire-pass
  clock inside a timer callback, real time outside any turn.
- app: a closing modal `Drawer` released the keyboard only after the
  slide finished — a key pressed during the ~160 ms closing flight
  died in the focus-trapped dying panel (Esc-then-shortcut lost the
  shortcut; found live by the new drawers pty smoke). A close now
  releases the input trap the instant it begins (modal routing off
  immediately; focus blurred on the next turn's phase U — Esc arrives
  mid-dispatch of that very tree, so the blur cannot be synchronous);
  a reopen reversing the flight re-arms the trap and re-establishes
  initial focus.
- widgets: `Viewport3D` shipped with a zero-height default layout — a
  draw-only node with no intrinsic measure solves to zero rows, so an
  un-`layout()`ed viewport silently rendered nothing and hit-tested
  nothing (every in-repo call site was passing `.grow(1.0)` by hand).
  The default is now grow-into-region, matching the Meter/AudioScope
  family. Found by this widget's first driver-level integration test.
- app: `Select` type-ahead read the wall clock for its prefix-jump
  window instead of the ambient event time the click-chain doctrine
  established. Now ambient-first with a real-time fallback — production
  behavior unchanged; injected-clock tests can script the prefix window
  deterministically.

### Documentation (quality wave 11, docs seat)

- api.md: the canvas custom-trace example now compiles (it called
  `dyn_view(cx, |_| ...)` — the real signature is
  `dyn_view(style, || ...)`); the Drawer install snippet is a complete
  compilable function (it referenced free `Duration`/`cx` with no
  imports); all 33 non-ignored api.md snippets are compile-verified.
  Section order regrouped so the guide reads top-down again (PageHost
  beside the widget library, canvas with the render family,
  "Stability and limits" closing ahead of the extensions coda);
  PageHost added to the widget catalog list; cross-links added
  (double-click ↔ List/Table sections, testing ↔ screenshots &
  captures, canvas ↔ graphs-and-diagrams).
- getting-started: the first app is genuinely ONE import (the redundant
  `use abstracttui::widgets::Button;` contradicted the "one import
  covers the common path" line — `Button` rides the prelude); the
  headless-testing section links the screenshot export recipe;
  "Where next" gains the theming / graphics-and-3d / live-data guides.
  README's first app gets the same one-import fix ("Fifteen lines").
- examples/README.md restructured as a LEARNING PATH (first contact →
  widgets → layout → interaction → content + live data → app shell →
  graphics/3D → extensions → testing/capture) with a step table;
  detail sections added for `activate`, `decide`, `caps`, and the
  extension examples. Every example source header now carries a
  `Docs:` pointer to the guide section it illustrates.
- troubleshooting: three new entries for this week's field classes —
  content vanishing on small terminals (the engine's any-size
  guarantees + the `shrink(0.0)`/`Scroll` recipes), double-click not
  activating (the deliberate Table timing rules + the ambient
  event-time requirement in headless tests), and screenshot
  pixel-region veils (honesty, and the mosaic recipe when the still
  must contain the picture). faq: how to capture a screenshot; custom
  vector graphics vs the extension crates.
- architecture: the layer-map diagram gains the `canvas` module.
- api.md, cycle-2 folds from the code seat's wave: the canonical-build
  sentence's one honest exception documented (Meter/AudioScope are
  `view(cx)`-only, with the why); the controlled-mode binding naming
  convention stated (`value`/`selection`/`active`/`folded`/`offset_*` —
  state names; `Drawer::bind` recorded as the historical outlier);
  drawer close input semantics (keys route to the app the instant a
  close begins); the one-clock story extended to timer arms
  (`set_loop_clock` in the reactive section, cross-referenced from
  Double-click); `Viewport3D`'s grow-into-region default; the
  Tabs-index vs PageHost-id `on_change` rationale.
- Stale counts fixed everywhere (22 runnable examples in `examples/`
  plus 3 extension-crate examples; CONTRIBUTING example/test counts);
  llms.txt / llms-full.txt regenerated at 0.2.17 (package facts said
  crate 0.2.13).

## [0.2.17] - 2026-07-25

### Fixed

- widgets: `Table` no longer consumes `s` when NO `on_sort_requested`
  handler is bound — the 0980 field finding itself, retrofitted (the
  0.2.16 Enter/Space consumed-only-when-bound rule now covers sort
  too). Live impact: the gateway console's `s` = steer key died
  whenever its runs table held focus; an unbound Table now lets `s`
  bubble to app shortcuts
  (`s_passes_through_to_app_shortcuts_when_no_sort_handler`).
- changelog: restored the `## [0.2.15]` heading — the 0.2.15 entries
  (fusion-class fix, Modal resize re-clamp, the wave-10 size/ratio
  sweep) had been folded under `[0.2.16]` when the double-click wave
  reused the stamped section as its Unreleased home. Errata only; no
  code change.

## [0.2.16] - 2026-07-24

### Added

- ui: double-click synthesis (app-kits 0535 — the gateway-console
  request "single click selects; double click should open like Enter").
  Terminals report only raw SGR press/release, so the ENGINE now
  synthesizes multi-click counts: each `UiTree` folds mouse events
  through an embedded chain (same button, ≤ 400 ms, ≤ 1 cell Chebyshev;
  wheel/drag/other-button reset; modifiers don't break it; a
  selection-layer gesture claim resets too) and every mouse-Down
  handler reads the press's chain position via the new
  `EventCtx::click_count()` (1 isolated, 2 = double-click's second
  press, 3 = triple's third, saturating). Both presses deliver
  normally — selection on click 1 is never suppressed; the second press
  ADDITIONALLY reads ≥ 2. Time is never an implicit wall-clock read:
  the driver publishes its (`set_clock`-injectable) clock as the
  ambient event time each turn (`ui::set_event_time`/`event_time`), so
  one injected clock drives animations, timers, AND double-click tests;
  a bare `UiTree` without a published time counts every press 1,
  deterministically. The pure state machine is public as
  `ui::ClickChain` (`observe(now, &event) -> count`, configurable
  `window`/`tolerance`) for custom input paths.
- widgets: `Table::on_activate(usize)` — the "open this row" event
  (the 0250 selection-vs-activation split applied to Table, delivering
  the activation slice of app-kits 0530 §3): fires on Enter (always),
  Space (single-select alias; a future multi-select mode claims Space
  as toggle within that mode), and double-click (`click_count() >= 2`
  on the ALREADY-selected row — the row guard: a chained press that
  drifted onto a neighbor row only re-selects, so fast click-walking
  down rows never spuriously opens). Deliberately unlike `List`, a slow
  second click on the selected row does NOT activate (a table is a
  browsing surface; re-clicking a row to focus the pane must never open
  its editor — `List`'s timing-free click-on-selected picker gesture is
  unchanged and subsumes double-click). Enter/Space are consumed ONLY
  when a callback is bound (the field-gateway 0980 rule: an
  activation-less Table leaves them to app shortcuts), and the callback
  runs after all Table bookkeeping (disposal-safety law, test-pinned).
- docs: api.md "Double-click" section (the convention, the ambient
  clock rule, the custom-row recipe with the same-logical-row guard) +
  a "Table — selection vs activation" section; List's sections updated
  (the "no double-click synthesis" claim is superseded by subsumption).

## [0.2.15] - 2026-07-24

### Fixed

- ui: a node crushed to ZERO AREA by flex overflow pressure no longer runs
  its draw closure with the degenerate rect. Empty rects never
  intersect anything, so they fell through the paint cull and a
  hand-rolled closure that clips on one axis only (a title bar
  truncating horizontally, then painting "its" row) smeared that row
  onto whichever sibling owned the y — two texts fused on one row.
  Collapse is now CLEAN ABSENCE: the node's own paint skips, its
  children still walk (their rects are truthful — absolute children
  and main-axis-min flow children of an empty parent can be non-empty
  and still paint), the zero-collapse startup notice still names the
  crush (it rides the solver, not the draw), and rects crossing the
  empty threshold in either direction repaint correctly (fresh-paint-
  oracle pinned). `probe_when_culled` measurement probes are exempt:
  a scroll extent reading zero IS the reading the offset repair
  depends on (first-app/0281).
- app: `Modal` re-clamps on terminal resize (the Drawer contract,
  extended): the panel re-solves against the fresh viewport from the
  same size request — re-centering, clamping inside the new bounds,
  and recovering its requested size when room returns. Before this,
  at-open bounds were kept forever and a shrink could park a
  focus-trapped modal ENTIRELY off-screen (an invisible panel owning
  every key reads as a locked app).

### Added

- tests: the wave-10 size/ratio adversarial sweep
  (`tests/wave_size_sweep.rs` + parts) — heavy-fixture scenes driven
  through the real `Driver`/`CaptureTerm` across
  {80x24, 100x24, 60x16, 200x20, 60x50, 40x12}: chrome survival under
  content over-demand (pinned, unpinned, Scroll-absorbed), PageHost
  tab-bar windowing at 60/40 columns (goldens), oversized modals at
  open and across resizes, drawer extent clamps at small widths, live
  resize ladders with chrome+PageHost+drawer+modal all open compared
  cell-for-cell against fresh-paint oracles and the composed-frame
  screenshot, and CJK/emoji truncation walked for wide-pair soundness
  at glyph-splitting widths. Findings + the engine-guarantees vs
  app-recipes table: `reviews/wave10/size-ratio-sweep.md`.
- docs: `api.md` layout section gains "Small terminals & content
  pressure" — the engine's any-size guarantees and the two app-side
  recipes (`shrink(0.0)` pins on incompressible chrome; render
  `use_startup_notices` somewhere visible).

## [0.2.14] - 2026-07-24

### Added

- render: screenshots (control-plane 0370) — `render::Screenshot`, a
  captured screen as a plain value (grid of `ShotCell` = glyph + fg/bg/
  underline color + the full `Attrs` set), capturable from every truth
  surface: `Driver::screenshot()` (the composed frame as last
  presented — pure read, no re-render, no damage; byte-channel image
  placements stamped as labeled `pixel_regions()` from the live session
  bookkeeping), the component-reachable `app::request_screenshot(..)`
  verb (thread-local drain in the driver's phase U, the
  `request_full_redraw` shape; served the same turn a key handler
  requests it; no default hotkey — apps bind their own), the testing
  rig's `VtScreen::screenshot()` (what emitted bytes actually
  produced), and `Screenshot::from_surface(..)` for any surface. Three
  deterministic exporters + file conveniences: `to_text()` (plain
  UTF-8, trailing blanks trimmed), `to_ansi()` (replayable-with-`cat`
  SGR text using the presenter's own minimal-transition builders,
  fidelity pinned by a roundtrip law — replaying the export through
  the VT interpreter reproduces the capture exactly, with CHA column
  re-anchors after fusion-arming clusters: ZWJ/VS16/ambiguous-width +
  trailing regional indicators; row-relative so scrollback replay
  works), and `to_svg()`/`to_svg_with(fg, bg)`
  (GitHub-renderable: merged background rects, column-pinned
  `textLength` text runs, explicit decoration rects, XML-escaped,
  labeled placeholder veils over pixel-image regions). `Screenshot` +
  `request_screenshot` join the prelude; the `capture` example now
  emits a `.svg` beside every still in `docs/captures/`; new
  `screenshot` example carries the key-binding + headless-test-artifact
  recipes (exits 0 without a tty). Docs in `docs/api.md`
  ("Screenshots & captures"). Measured (300x100, dense styling):
  capture ~0.55 ms, text ~0.07 ms, ANSI ~0.43 ms, SVG ~0.87 ms.

## [0.2.13] - 2026-07-24

### Added

- canvas: the public sub-cell vector layer (extensions 0420) —
  `DotCanvas` (braille 2x4 / quadrant 2x2 dot grids, `#[non_exhaustive]`
  `DotMode`), stroke primitives `line`/`polyline` (Bresenham with
  parametric pre-clipping: far off-grid segments cost O(grid), never
  O(length)), `bezier_quad`/`bezier_cubic` (adaptive flattening,
  flatness tolerance in dot units, depth-bounded ≤ 4096 segments) and
  `ellipse_arc` (parameter-stepped ≤ 2048 segments, in-crate
  deterministic sin/cos so dot sets are bit-identical across
  platforms), `blit`/`blit_styled` into any `Canvas`/`StyledCanvas`
  (ONE stroke color per grid; empty cells skipped, later blits win
  overlapping cells — the documented cell-color z-order; styled blits
  carry attributes + link ids), eighth-block fills `fill_v`/`fill_h`,
  and the shared glyph vocabularies (`braille_bit`, `QUADRANT_CHARS`,
  `V_EIGHTHS`, `H_EIGHTHS` — deduplicated with `gfx::mosaic_fit`,
  tables not fitters). `Sparkline`/`LineChart`/`BarChart`/`Progress`
  now draw through the layer with byte-identical goldens (the
  refactor proof); the stroke + blit steady state allocates nothing
  (pinned in `tests/alloc_budget.rs`). `DotCanvas`/`DotMode` join the
  prelude; docs in `docs/api.md` ("Canvas & vector strokes") and the
  `canvas` module docs (worked doctest).
- workspace: the sibling-crate extension family scaffold (ADR-0004
  §3) — the root manifest becomes a workspace with
  `members = ["extensions/*"]` (root package unchanged;
  `extensions/` excluded from the published core crate), CI
  build/test/clippy/rustdoc gates run `--workspace` so family crates
  ride against core HEAD (the semver gate stays scoped to the
  published core until family crates publish), and
  `extensions/README.md` records the family contract (public API
  only, dual-form core dependency, core-first publish order).
- extensions family (first residents, released alongside this
  version): `abstracttui-graph` 0.1.0 (graph auto-layout —
  `GraphDesc -> Layout` with layered/force/grid passes — plus the
  `GraphView` widget) and `abstracttui-mermaid` 0.1.0 (honest-subset
  mermaid rendering: flowcharts/state compiled onto the graph crate,
  solverless sequence diagrams, atomic fallback). Each crate carries
  its own CHANGELOG; the family guide is
  `docs/graphs-and-diagrams.md`.
- docs: `docs/graphs-and-diagrams.md` — the extension-family guide
  (layout pass selection, the data contract, `GraphView` usage, the
  mermaid subset table, install lines, worked examples); release
  workflow extended to publish the family crates after core with an
  already-published skip (a core-only re-release stays green).

## [0.2.12] - 2026-07-24

### Added

- widgets: `PageHost` — the page-level tab host (app-kits 0545, the
  maintainer's "global tab system"). N full pages addressed by id,
  each a builder `FnMut(Scope) -> View` on a per-activation
  generation scope: only the active page is mounted; switching
  disposes the outgoing scope (no keep-alive by design — hidden pages
  would keep timers ticking against the zero-idle law; durable state
  lives in app-owned signals, the documented recipe). Themed windowed
  tab bar (sticky window around the active tab, `‹`/`›` overflow
  indicators as prev/next click targets, ellipsis truncation,
  reactive count/badge slots repainting the bar only), controlled
  (`active(Signal<String>)`) or uncontrolled (`initial(id)`) with
  disposal-safe `on_change(id)` (0297). Navigation: click,
  Left/Right on the focused bar (wrap), container-reserved chords
  (default Ctrl+PgUp/PgDn, Capture-phase so modifier-blind
  scrollables cannot eat them; normalized matching covers both wire
  spellings), opt-in digit jumps 1-9 riding the shortcut table, and
  focus re-anchoring after a chord switch (the 0230 dead-keys class).
  A11y: one tab stop, `Role::Tabs`, value `"Title (i/N) [badge]"`.
  Exported from the prelude; demoed in `examples/shell.rs` (the
  app-shell demo, co-owned with the drawer wave); acceptance in
  `tests/wave_page_host.rs`.
- app: `Drawer` — the global drawer system (app-kits 0585, the
  maintainer's "entity-app drawer" brief). Edge-anchored overlay
  panels (`DrawerEdge::{Left, Right, Top, Bottom}`, `DrawerSize::
  {Cells, Percent}`) hosting FULL pages over the app without touching
  its layout; install once (`install(cx, build)`), drive through
  `DrawerHandle` (`open`/`close`/`toggle`/`is_open`) or a bound
  `Signal<bool>` (controlled mode — one truth both ways). Focus
  modes: `Modal` (default: focus-trapped tree, Esc closes, optional
  outside-press dismissal + `overlay`-token scrim — the deliberate
  divergence from the non-modal web `AfDrawer`: a keyboard-first
  terminal panel must own keys to be usable) and `Passive`
  (glanceable; click-to-focus per the focused-overlay key rule; never
  a scrim). Slide transition rides `reactive::animate` +
  `LayerHandle::set_offset` — frames only while easing, damage billed
  to the drawer band, `motion(Duration::ZERO)` is the instant mode;
  closed drawers remove their layers and dispose the mount scope
  (state survives outside the builder, the Tabs rule — a hidden
  mounted tree would spin the frame loop on undrained damage).
  Stacking: fixed per-edge z slots below `MODAL_Z` (modal-from-drawer
  layers above; popups above everything; toasts on top), ONE drawer
  per edge (`DrawerCloseReason::Replaced`), resize RE-CLAMPS instead
  of dismissing. `on_close` observes every close with its reason
  (`Api`/`Escape`/`OutsidePress`/`Replaced`/`HostGone`,
  `#[non_exhaustive]`). Exported from the prelude; demoed in
  `examples/drawers.rs` + the `examples/shell.rs` drawer regions;
  acceptance in `tests/wave_drawers.rs` (slide-frames-then-idle-zero,
  band containment, feed page scrolls, modal-from-drawer, both wire
  spellings).
- testing: `CaptureTerm::push_resize(size)` — deliver a terminal
  resize through the headless driver (the wave-8 acceptance drives
  resize-while-overlays-open scenarios with it; previously only
  in-crate tests could re-publish a viewport).

### Fixed

- reactive: `animate`'s frame task now cancels quietly when the
  follower's owning scope was disposed MID-FLIGHT (dyn_view
  regeneration, a drawer replaced/host-gone while sliding) instead of
  panicking on a disposed-signal write — the Meter frame-task rule
  applied to the shared follower (0585;
  `follower_scope_disposed_mid_flight_cancels_quietly`).
- widgets: `PageHost` tab clicks now hit-test against the plan AS
  DRAWN (the pixels the user sees) instead of recomputing from the
  live model — a badge widening in the same batch as a click shifted
  the segment geometry under the pointer, landing the press on the
  wrong tab (cycle-2 cross-review F1;
  `wave_shell_review2::click_resolves_against_the_drawn_bar_*`). The
  draw closure publishes `(plan, width)`; the handler recomputes only
  before the first draw.
- app: the drawer header's ✕ is now a MOUSE-ONLY affordance (not
  focusable) — as the panel's first focusable it stole a modal
  drawer's initial focus from the CONTENT, leaving a hosted
  `PageHost`'s container chords dead until a click (the 0230 class
  inside a drawer; cycle-2 cross-review F2;
  `wave_shell_review2::page_host_inside_a_modal_drawer_owns_chords_while_open`).
  Esc remains the keyboard close; content now receives `focus_init`.
- app: closing a drawer (and shrinking one on resize) now repaints the
  region the panel occupied. A close slides the panel to its
  off-screen closed origin BEFORE removal, so `LayerHandle::remove`'s
  current-bounds damage clipped to EMPTY and the vacated cells never
  recomposited — an instant (`motion: ZERO`) or scrimless (passive)
  close left the frozen panel on screen (a modal scrim's full-viewport
  removal masked it for modal drawers only; cycle-1's close test
  asserted `layer().is_none()`, not the pixels, so it slipped through).
  `finish`/`reclamp` now name the panel's last-visible rect via the new
  crate-internal `Overlays::damage_root_under_rect` (cycle-3 acceptance
  F1; `wave_drawers::instant_scrimless_close_repaints_the_vacated_region`,
  `wave_drawers::scrimless_right_drawer_shrink_on_resize_leaves_no_stale_edge`,
  and the end-to-end `wave_shell_accept`).
- app: a drawer open whose one-per-edge claim was STOLEN while user
  code ran mid-open (the replaced incumbent's `on_close` reopening it,
  or the build closure opening another same-edge drawer) no longer
  mounts anyway — two panels could land on ONE fixed z slot, the
  equal-z trap the slots exist to avoid. The LAST claim owns the
  slot; the preempted open aborts before creating layers and fires no
  close reason (it never completed — which is also what makes a
  mutually-reopening callback pair terminate instead of recurse).
  (Cycle-2 cross-review;
  `wave_shell_review::reopen_from_on_close_during_replacement_keeps_one_drawer_per_edge`.)
- app: opening (or reopening mid-close) a MODAL drawer now blurs
  passive drawer trees — overlay key dispatch walks topmost-z first
  and a FOCUSED non-modal tree above the modal's fixed edge slot kept
  every key, so Esc closed a passive strip while the modal stayed
  open beneath its scrim. Clicking back into an unveiled passive
  panel re-steals the keyboard deliberately (the engine's one focus
  story). (Cycle-2 cross-review;
  `wave_shell_review::modal_drawer_takes_keys_from_a_focused_passive_drawer_above_it`.)
- app: the drawer scrim's veil cell is captured AT OPEN
  (`Mount::veil`) and reused by the resize re-clamp — the re-clamp
  repainted with the CURRENT theme's `overlay` token, minting a
  mixed-theme drawer after a theme switch + resize while open
  (latent with the registry themes, which share one overlay value;
  real for runtime-registered themes). Tokens resolve at open, the
  documented rule. (Cycle-2 cross-review;
  `drawer::tests::review::scrim_repaint_on_resize_keeps_the_at_open_veil_token`.)

## [0.2.11] - 2026-07-24

### Added

- widgets: `Disclosure` — the fold/unfold card (first-app 0260 +
  field-agora 0850, both operator-requested). A one-row title header
  (fold glyph `▸`/`▾` in accent ink, truncate-ellipsis title, optional
  right-aligned muted `detail` slot) over a body that mounts on expand
  and unmounts on fold. Toggle by clicking the title row or
  Enter/Space while focused (one tab stop, selection-pair focus
  affordance); state is widget-internal (`initially_folded`, default
  FOLDED — progressive disclosure) or app-owned
  (`folded(Signal<bool>)`, two-way — the toggle-all policy hook).
  `max_body_rows(n)` (default 8) caps the unfolded body at
  `min(content, n)` rows with a scrollbar when content overflows
  (`0` = uncapped natural height); `Disclosure::text`/`::markdown`
  convenience bodies typeset once through the shared Feed recipe and
  survive fold cycles; `.body(|scope| view)` hosts any `View`, built
  per expansion. `on_toggle(FnMut(bool))` runs after the state write
  (disposal-safe, backlog-0297 law). A11y: `region` labeled by the
  title wrapping a `button` whose value reads "collapsed"/"expanded".
  Exported from the prelude; demoed in `examples/components.rs`.
- widgets: `Feed::on_item_press(FnMut(&str, i32))` (field-agora 0850)
  — item-level press hit info: a left press over an item's rows
  reports `(key, row_within_item)` (row 0 = the item's first typeset
  row, the click-on-card-title gate). Gap rows and the void past the
  tail fire nothing; unbound feeds attach no handler. The row math is
  public as `FeedState::item_at_row(row)` (the inverse of `row_of`).
- widgets: `Scroll::extent_signal(Signal<(i32, i32)>)` — read back the
  content extent (measured mode publishes the solver's answer; hint
  mode lands the hint verbatim). `Disclosure` sizes its capped body
  region from it; apps get "N more rows" chrome.
- widgets: `Scroll::scrollbar_auto_hide(bool)` — opt-in: hide the
  vertical scrollbar while content fits the viewport (the column stays
  reserved so content width never re-wraps; the hidden strip ignores
  drags). Default `false` keeps the always-on bar byte-stable.
- docs: api.md gained the Disclosure section, the Feed item-press
  section and the message-card recipe (Feed + Disclosure semantics);
  live-data.md points at them from the transcript recipes.

### Fixed

- widgets: `Disclosure` review hardening (adversarial pass,
  `tests/wave_disclosure_review.rs` + `reviews/wave7/disclosure-review.md`):
  the header no longer paints its fold glyph outside a 1-cell-wide
  rect (draw closures are not clipped to their element — damage
  contract §5), and a capped body whose content measures ZERO rows now
  settles to the 1-row floor instead of standing at the full cap
  ("limited to", never "padded to" — only `(0, 0)` is the unmeasured
  sentinel, matching Scroll's offset-repair reading).

## [0.2.10] - 2026-07-23

### Added

- app: `ChoicePrompt::body_width(cols)` (first-app 0271, the adoption
  blocker) — a minimum content width the BODY contributes to the
  panel's measure. The panel was content-derived from the options,
  prompt, hint and buttons while the body closure stayed invisible to
  width, so a 72-col approval-card body clipped inside a ~45-col panel
  sized by three short options. The declared width folds into the same
  max/clamp as every other content line: the prompt wraps at the
  widened width, options/hint gain the room, narrow viewports still
  clamp with the existing margins (the body then clips inside its
  region — never the options). Like `body_rows`, it participates only
  when a `body` is set. `examples/decide.rs` gate 2 demos the 72-col
  case.
- app: `ChoicePrompt::dismiss_label(label)` (first-app 0271) — the
  dismiss affordance's vocabulary follows the caller: the button, the
  hint's Esc segment (`Esc Defer`) and the advertised Esc shortcut all
  carry the label, for surfaces whose Esc is not a cancel (the
  approval consumer's Esc DEFERS — the gated run keeps waiting;
  "Cancel" beside a "Deny" option mislabeled the consent surface). The
  outcome stays `ChoiceOutcome::Cancelled` (the caller's wiring maps
  it); the unset default keeps the built-in "Cancel"/"Esc cancels"
  byte-identical; irrelevant under `dismissable(false)` (must-choose
  still refuses visibly). Button/hint widths are measured from the
  actual label.
- app: `ChoicePromptHandle::retire()` (first-app 0271) — HOST close
  without resolving: the modal closes, `on_resolve` never fires, and
  the consumed exactly-once flag keeps every later ending (Esc,
  buttons, `cancel()`, stray keys) inert. Retiring means the host owns
  the outcome (picker-replace, policy auto-approval while the prompt
  is up) — distinct by construction from the user's Esc, which still
  resolves `Cancelled`; consumers no longer thread a side-channel flag
  to keep "user deferred" apart from "host retired". Idempotent; a
  no-op after resolution.

## [0.2.9] - 2026-07-23

### Added

- app: `ChoicePrompt::body(|mcx| view)` + `body_rows(n)` (first-app
  0287) — a structured, optionally scrollable, reactive body between
  the prompt heading and the options: per-call approval cards, an
  alternate JSON view behind a caller signal, a live tier line
  (`dyn_view`s inside the body re-render while the gate is up). The
  body is a v1 DISPLAY region: clipped to its solved row budget, the
  options are allocated first and never crushed (the 0240 law, floor
  one row under pressure), the gate autofocuses the options so keys
  stay the gate's vocabulary, and the wheel scrolls a
  `Scroll`-wrapped body while the pointer is over it.
  `examples/decide.rs` gate 2 demos it.
- ui: `KeyChord::normalized()`, `KeyEvent::normalized()`, and
  `KeyEvent::means_char(c)` — the shifted-letter spelling fold as
  public API for app-side matchers.

### Fixed

- ui/app: a shifted letter has TWO wire spellings — legacy Shift+A
  arrives as `Char('A')` with no mods, the kitty keyboard protocol
  sends `Char('a')` + SHIFT (base-key identity) — and every matcher
  compared exactly one, so the other wire's users pressed a DEAD key
  (first-app 0288/0286; the first app's live P0). One shared fold now
  covers every match surface: `ChoicePrompt` option keys
  (`option_key(…, 'A')` fires on kitty terminals; a declared `'a'`
  still never fires on Shift+A — case stays meaningful, only the
  spelling folds), tree `Element::shortcut` resolution, the `Actions`
  registry (collisions are judged on the normalized spelling), and
  `KeyState::pressed_chord`. Registrations keep their authored
  spelling for display. Shifted non-letter symbols keep their
  documented wire split (layout-dependent; the engine does not guess).

## [0.2.8] - 2026-07-23

### Added

- app: `ChoicePrompt` — the modal decision gate (app-kits/0515): block
  a flow on a structured question (prompt + options with optional
  muted detail rows, `allow_multiple` sets, an `allow_other` free-text
  row with an inline autofocused editor) and continue in `on_resolve`,
  which fires EXACTLY ONCE with `ChoiceOutcome::{Answered, Cancelled}`
  — Enter/click-commit, Confirm/Cancel buttons, Escape, and the
  returned `ChoicePromptHandle::cancel()` all funnel through one
  resolve path; the modal closes before the callback runs (the 0297
  disposal-safety law), so resolving may dispose the opener or open
  the next gate. Outside presses never dismiss (a gate has explicit
  endings only). Movement follows the 0250 vocabulary (arrows/wheel
  move, `1-9` jump, Space toggles in multiple mode, commit is
  explicit); long lists window around the highlight with an `i/N`
  note; the panel sizes itself from the question. Model types
  (`ChoiceQuestion`/`ChoiceOption`/`ChoiceAnswer`) are plain data for
  agent-driven callers; `ChoiceSequence` chains several questions
  (`Completed(answers)` / `Cancelled { index, answers }`). All
  re-exported in the prelude; demo `examples/decide.rs`; section in
  docs/api.md.
- app: `ChoicePrompt` cycle-2 fold (wave-5 REVIEWER findings F1–F7):
  per-option shortcut letters (`option_key` / `ChoiceOption::key` —
  case-sensitive explicit activation, rendered dim in the row, named
  in the hint), must-choose mode (`dismissable(false)` — Esc refuses
  visibly, no Cancel button, `handle.cancel()` keeps the programmatic
  lever), LAYERED Esc from the Other editor (first Esc retreats to
  the list keeping the draft, second cancels/refuses — the Combobox
  precedent, position folded from review), danger-tinted options
  (`ChoiceOption::danger` / `.danger(id)` — `Error` token ink),
  `option_with(ChoiceOption)` combination escape hatch, a
  keys-truthful hint row, and the accessibility contract: Heading
  question, Menu region with current-choice value, MenuItem
  "selected" / Checkbox on/off rows, Input editor with focus truth,
  visible focus affordance (selection pair focused, accent ink
  unfocused — the RadioGroup precedent).

### Fixed

- app: selection click-through (first-app/0285, field P0) — with select
  mode on, the screen-text selection layer consumed EVERY left Down and
  Up ahead of overlay/tree routing, so a drag-less click never reached
  any widget: every `Button` in the app (including modal approve/deny
  buttons) was dead by mouse. The layer now owns the gesture only once
  it DRAGS: a plain Down passes through (the anchor arms silently), the
  first Drag off the anchor cell claims the gesture (and resolves the
  press the tree already saw — a release outside every rect un-presses
  the widget without firing and drops the pointer capture), a drag-less
  Up passes so the widget fires, and a click on a VISIBLE region stays
  consumed (dismissal, Esc parity — both halves). Same-cell drag wiggle
  still clicks (cell quantization is the drag slop). Drag-copy,
  release-copy-ends-gesture (0290), copy keys, and wheel routing are
  unchanged. Click rules stated in docs/api.md.
- ui: pointer-capture heal — a pressed widget's own visual re-render
  disposed the captured instance (Button's `pressed` write on Down
  regenerates its `dyn_view` hit leaf inside that same dispatch), and
  the stale capture was silently dropped: a release OUTSIDE the widget
  then routed by position, never reached it, and wedged the pressed
  visual until the next click. A stale capture now re-points at the
  press cell's current occupant, making the documented "capture keeps
  the release routed here" contract actually hold; when the pressed
  subtree genuinely died, the gesture tail lands on whatever is beneath,
  which never armed a press (harmless by the release-inside-decides
  rule).

## [0.2.7] - 2026-07-23

### Added

- widgets: `FeedState::sync_with(cx, read, spec)` (first-app/0282) —
  the `sync` bridge behind a borrow-based source, for items living
  INSIDE a larger reactive shape (one field of a `Signal<Fold>`, a
  focus-selected convo's nested vec). The closure hands the items over
  in place (zero copies); every signal it reads becomes a dependency
  of the sync effect; a stats-only fold write re-runs the drain but
  the fingerprint walk renders nothing. `sync` now delegates to
  `sync_with` — one shared drain core (fast paths, rebuild policy,
  one-writer self-heal), byte-identical semantics.
- app: `Completion::trigger_at(char, TriggerPosition, provider)` +
  `TriggerPosition::{Anywhere, StartOfInput, StartOfLine}`
  (first-app/0292) — per-trigger position policy: slash commands scope
  to the draft's first token (leading whitespace tolerated), mentions
  stay `Anywhere` (the default plain `trigger` registers). A token
  outside its policy never opens the dropdown nor consults the
  provider. Re-exported in the prelude.
- app: `PanelPlacement::{BelowPreferred, AbovePreferred}` +
  `place_panel_biased`, `AnchoredPanel::open_passive_biased`,
  `Completion::placement` (first-app/0294) — opener-stated side bias
  for the anchored panel: `AbovePreferred` mirrors the classic rule so
  a bottom composer's SHORT candidate list sits above the caret
  instead of on the chrome row below (the status-bar occlusion).
  Default stays `BelowPreferred` everywhere — existing callers
  byte-identical (test-pinned parity grid). Re-exported in the
  prelude.
- widgets: `FeedItem::max_rows(rows)` + `FeedItem::overflow_marker(f)`
  (first-app/0283) — width-aware row cap on the most recently appended
  Text/Rich feed block, applied POST-WRAP at the width the engine
  typesets at. Overflow shows the first `rows - 1` wrapped rows plus
  an honest marker row ("… (+K more lines)" or the closure's wording,
  `text_muted` ink); K is the hidden wrapped-row count at the current
  width, so it changes on resize. A capped block is never taller than
  `rows`, never hides content silently, and extent/windowing count the
  marker row. Uncapped blocks and streaming items are byte-identical.

### Fixed

- widgets: `Scroll` now repairs a bound offset that a CONTENT shrink
  (details fold, session switch) or viewport growth left beyond the
  new maximum (first-app/0281) — the pane used to render void until a
  gesture rescued it. The repair clamps the offset signal down when
  the measured extent or viewport box changes; in-range programmatic
  writes are never touched, growth never moves a reading user, and
  follow-tail is neither disengaged nor armed by a repair. Includes a
  crate-internal paint-walk exemption so the content-extent probe
  keeps measuring while the content wrapper is fully scrolled out of
  the clip (the state where the probe previously starved).
- widgets: `TextArea`/`TextInput` placeholders clip to the widget's
  interior in BOTH branches (first-app/0284) — a hint longer than the
  interior used to overwrite the widget's own right stroke and escape
  the rect at narrow widths (draw closures clip to damage regions,
  not element rects). Clipped with `truncate_ellipsis`, so a cut hint
  is honest about it; at interior width 1 it degrades to a bare `…`.

## [0.2.6] - 2026-07-23

### Added

- app: `request_full_redraw()` — the public Ctrl+L-class verb
  (first-app/0299). Component-reachable (thread-local request drained
  by the driver's next turn, the `mouse_capture()` shape): the next
  frame re-emits EVERY cell with absolute anchoring and re-places
  protocol images, healing terminal content destroyed externally
  (Cmd+K, `printf '\033c'`) that model-side damage can never repair.
  One full-frame emission, then idle returns to zero bytes. Re-exported
  in the prelude.
- app: `set_redraw_on_focus_gained(bool)` / `redraw_on_focus_gained()`
  — opt-in auto-heal (first-app/0299 ask 2): a full redraw whenever
  the terminal reports focus-in (DEC 1004), so an externally cleared
  screen fixes itself at the next focus round-trip. Default OFF:
  existing sessions stay byte-identical (tmux pane switches fire focus
  events constantly). Not a `RunConfig` field — that struct is
  literal-constructible, so a new field would be a semver-major
  change.
- widgets: `TextArea::placeholder_while_focused(bool)` and
  `TextInput::placeholder_while_focused(bool)` (first-app/0291) —
  opt-in placeholder while focused-and-empty, painted one cell past
  the caret in the same `text_faint` ink (the caret block stays
  visible). Without it, an `.autofocus()`ed composer never renders its
  placeholder at all (focused from boot; the classic rule paints only
  when unfocused). Default OFF: existing apps render byte-identically.

### Fixed

- app: suspend-resume (and the new full-redraw verb) now genuinely
  re-place protocol images. `resync_unknown_screen` marked image
  overlays dirty, but `ImageSession::sync` answers `Unchanged` for an
  unmoved same-version slot — so a resumed screen restored every cell
  and silently lost every kitty/iTerm2/sixel placement. The resync now
  forgets terminal-side image state per channel (kitty: `release` —
  delete + full retransmit, leak-free either way; cursor-paint
  channels: `invalidate_slot`) so the next sync re-emits in full.

## [0.2.5] - 2026-07-23

### Fixed

- examples/images (field bug, tall-narrow terminals — but width-
  independent): the four mosaic panes rendered as ~2-column EMPTY
  bordered strips bunched left. The pane row had no `grow`, so inside
  the growing `dyn_view` HOST it sat at its intrinsic width (four
  border-only panes + gaps = 11 cells) and the `grow(1.0)` panes split
  2 cells each — all chrome, zero interior (the RT8-6 multi-pane
  collapse class hidden behind a dyn_view boundary; the checked-in
  docs capture showed the same strips at 100 cols). The row now grows
  and the panes carry an explicit zero basis (exact quarters);
  `docs/captures/images{,.styled}.txt` regenerated. Regression-pinned
  headlessly at 70x60, 70x45, 100x30 and 110x30
  (`tests/wave_images_layout.rs`).
- widgets: `Image` answered 0x0 to `Auto` sizing (draw-only element, no
  measure) — the same collapse class at the widget level: images in
  unsized rows or content-sized panels vanished entirely. The widget
  now measures as its native cell footprint through the mosaic mode's
  subpixel density (CSS natural-size analog; broken sources answer the
  labeled state's 7x2 footprint so the label survives). Explicitly
  sized/grown compositions are unaffected.
- widgets: `Image` fit math (`resolve_fit`) is now total — degenerate
  rects/empty sources resolve to an empty target instead of a clamp
  panic when called directly, and any rect >= 1x1 keeps a >= 1x1
  target at every hostile aspect ratio (tall-narrow panes, one-cell
  strips, 1000x2 sources; unit-pinned).

### Added

- ui: `Element::measure(fn(Size) -> Size)` — intrinsic content size for
  draw widgets, the same contract text leaves fulfil through
  `text::measure`. A measured element mounts as a layout leaf; the
  measure wins over children aggregation. This is the engine door the
  `Image` fix rides through (and any custom chart/canvas widget with a
  real content size).
- term: pinned env-evidence test for `TERM_PROGRAM=vscode` (VS Code,
  Cursor and forks — xterm.js): truecolor + OSC 8 hyperlinks
  (xterm.js >= 4.3) + focus reporting (DEC 1004) claimed; OSC 52,
  kitty keyboard/graphics, sixel and undercurl stay probe-gated. The
  detection itself already existed; the claims are now test-pinned
  with a citation comment.

## [0.2.4] - 2026-07-23

### Added

- examples: `caps` — the live terminal-capability report (probe upgrades
  render on screen; the `images via` line names the channel the image
  ladder picks; headless runs print the environment-detected set).

### Documentation

- graphics-and-3d: new "Verifying image support on your terminal"
  section — the two-command recipe, per-terminal expectations (kitty /
  WezTerm / Ghostty / iTerm2 / VS Code / foot / Terminal.app / tmux),
  and how to read the capability rows; FAQ image answer now points at
  the `caps` report.

## [0.2.3] - 2026-07-23

### Added (input/AV wave — games/0700, media-av/0610 + 0620 + 0650)

- `app::keys` (games/0700): key press/release STATE as a first-class
  input fact. `use_key_state(cx)` arms a driver-fed service tapping the
  pre-conversion input stream (releases were decoded and then dropped at
  the routing seam): `is_down`/`keys_down` (held keys, chords included),
  per-turn `pressed`/`pressed_chord`/`released` edge sets sealed by the
  driver's phase U, and `focus_cleared` (FocusLost empties the down-set
  and synthesizes labeled release edges). CAPABILITY HONESTY:
  `KeyFidelity::Full` only where kitty release events are actually live
  (protocol spoken + event-type flags pushed, re-published at the 0293
  mid-session upgrade); on `Degraded` legacy wires press edges stay
  honest but the surface never claims "held" — deliberately NO
  repeat-timeout hold approximation (a dropped repeat would fabricate a
  release mid-hold). `hold_gesture_label(fidelity, chord)` gives hint
  lines the truthful wording. Zero cost until armed; zero per-turn cost
  while quiet (alloc-budget pinned).
- `app::PushToTalk` (media-av/0610): the capture-gesture contract over
  the key-state service. Hold-to-talk on `Full` fidelity (press starts,
  release stops; same-turn taps fire start then stop), labeled
  latch/toggle mode on `Degraded` wires (never a fake hold),
  `Signal<CaptureState>` as the one truth for meters/badges/feeds,
  `on_start`/`on_stop(reason)` callbacks, and the mic-privacy rule:
  focus loss stops capture in every mode and capture never auto-restarts
  on focus return.
- `widgets::Meter` (media-av/0620): level meter with real ballistics —
  instant attack, frame-clocked decay (default 20 dB/s over the span,
  frame-rate-independent), peak-hold marker (~1.5 s then fall), optional
  `db_floor` log mapping, one channel (horizontal/vertical) or N band
  bars, eighth-block sub-cell fill, zone inks from the `ok`/`warn`/
  `error` tokens. THE IDLE LAW, test-pinned: a silent meter reaches its
  fixpoint and stops requesting frames — unchanged input costs zero
  frames and zero allocations.
- `widgets::AudioScope` (media-av/0620): rolling waveform strip over a
  `Signal<Vec<f32>>` window on the braille chart substrate (pair with
  `bounded_source` + `DropOldest`: the source window IS the ring). No
  clock of its own — quiet data means nothing re-renders.
- `examples/voice_mock.rs` (media-av/0650): the whole voice surface with
  no audio and no network — push-to-talk on Space with the truthful
  gesture label and live key-state fidelity in the footer, a timer-driven
  sine+noise fake mic through `bounded_source` into the dB meter, band
  spectrum and scope, and a fake transcription feeding words into a
  `Feed` while "talking". Joins the live pty smoke matrix.
- tests: `tests/wave_inputav.rs` (driver-level key-state/PTT/meter
  acceptance over scripted kitty and legacy wires, incl. a WASD
  held-key pan proof for the games lane) and an alloc-budget extension
  pinning idle turns at zero allocations with a parked meter, quiet
  scope, armed key state and a bound PTT mounted.

### Added (reader wave — app-widgets 0142/0144/0146/0148)

- `render::md::DocBlock` + `parse_doc` (0142): the doc vocabulary —
  GFM tables (`TableBlock`: header, `:--`/`:-:`/`--:` alignment,
  body rows, inline styles in cells, `\|` escapes), whole-line
  `![alt](src)` image blocks (`ImageBlock`), and `- [ ]`/`- [x]`
  task items (`TaskBlock`) — additive beside the exhaustive core
  `Block` enum (`DocBlock` is `#[non_exhaustive]` from birth; on
  table-free sources `parse_doc` equals `parse` wrapped in `Core`,
  test-pinned). `DocStreamSession` streams it with the same
  freeze/equivalence contract as `StreamSession`; a table opens at
  header+delimiter, grows per pipe line, seals at the first non-pipe
  line (any chunking equals the batch parse — fuzz-pinned against the
  hostile corpus).
- `~~strikethrough~~` in the core inline vocabulary (attribute-only:
  `Attrs::STRIKE`; unclosed/empty degrade literal like `*`/`` ` ``;
  `\~` escapes).
- `render::md::outline`/`slugify`/`Heading` (0146): heading extraction
  with GitHub-compatible anchor ids (lowercase, punctuation dropped,
  spaces to dashes, `-1`/`-2` dedup — golden table incl. unicode;
  documented deviation: combining marks drop). Widget layer:
  `MarkdownView::outline_rows` (headings paired with their typeset row
  at a width — TOC jump targets from the SAME fold that draws) and
  `MarkdownView::resolve_anchor` for `[text](#anchor)` links.
- `MarkdownView` renders the doc vocabulary (0142/0144): tables typeset
  through the Table widget's own `solve_columns` (one column policy —
  natural widths when they fit, fair-share flex + per-cell ellipsis
  truncation when they don't; bold header, border-ink separator,
  alignment honored); images render as MOSAIC rows in the flow —
  header-only sizing at typeset (`gfx::probe_dimensions`, PNG IHDR +
  JPEG SOF walk, fuzz-pinned to match the real decoders), LAZY decode
  on first draw cached by (path, signature, size) across rebuilds,
  alt-text captions, labeled missing-file/decode-failure states.
  Pixel-protocol images in scrollable flow are deliberately deferred
  (mosaic cells are cell-safe in any scroll context; the
  placement/eviction question is named in 0144).
- `MarkdownView::find` + `.highlights(matches, current)` +
  `MdSearchMatch` (0148): find-in-typeset-text (literal + Unicode
  case-fold with offset-true mapping; matches snap to grapheme
  clusters, never span wrapped rows) painted as a non-destructive
  style patch in selection tones with a distinct current match
  (BOLD+UNDERLINE); zero cost with an empty query. The row-local
  text↔cells mapping (`byte offset ↔ column`, both directions) is the
  shared substrate 0160 content selection consumes.
- `gfx::probe_dimensions` (0144): header-only PNG/JPEG dimension
  probing. `widgets::Image::from_path` widened from PNG-only to the
  unified magic-routed decoder (PNG + baseline JPEG).
- `examples/reader.rs`: the mdpad-class reader — tables, lazy images
  (incl. an honestly-missing one), TOC panel with anchor jumps, `/`
  search with live count and `n`/`N` navigation, theme cycling; joins
  the live pty smoke matrix (`live_reader`).

### Changed (integration — Feed adopts the doc vocabulary)

- `Feed` markdown items (static AND streaming) now typeset the full doc
  vocabulary: `FeedItem::markdown` parses through `md::parse_doc` and
  streaming items ride `md::DocStreamSession` (was `StreamSession`) —
  GFM tables, in-flow images (probe-sized at typeset, decoded lazily on
  first draw; feed items measure and window without decoding), task
  lists and `~~strikethrough~~` render inside feed transcripts. A
  streamed markdown TABLE renders as a table live: the in-flight table
  is the OPEN region (re-typeset per delta) until its first non-pipe
  line seals it — closed blocks stay frozen, and streamed-vs-static
  pixel parity plus the per-token typeset cost pins now cover the doc
  vocabulary. Core-only sources typeset identically through the doc
  fold (the pre-existing app-shot captures regenerate byte-identical).
  No API shape changes (`cargo semver-checks` clean vs 0.2.2).
- `examples/transcript.rs` gains a fourth scripted turn streaming a
  table + task list + strikethrough; `live_transcript` joins the pty
  smoke matrix (composer-path exit through the `/quit` completion).
- `examples/capture` apps family gains `reader-table` (doc vocabulary
  as a byte-deterministic in-process still).
- Fixed the residual rustdoc warning on `gfx::probe` (unresolved
  `decode_image` intra-doc link); `RUSTDOCFLAGS="-D warnings" cargo
  doc` and `cargo clippy --all-targets` are clean tree-wide.

### Added (content wave — app-widgets 0102/0104/0190)

- Rich feed lines (0102): `FeedItem::rich(RichText)` /
  `.rich_block(...)` / `FeedItem::rich_lines(Vec<RichLine>)` — multi-ink
  spans inside one feed line (severity-tinted log lines, chat headers)
  without a `FeedBlock::Custom` draw closure. Typeset through the SAME
  span-preserving wrap and row walk as every other block (parity with
  `RichTextView` is cell-exact, test-pinned); span styles stay patches
  (`fg: None` inherits the item ink per theme). The public `FeedBlock`
  enum is exhaustive in 0.2.x, so the new kind rides `FeedItem`
  constructors; the enum gains `#[non_exhaustive]` + a true `Rich`
  variant inside the 0.3 budget (planned/0002).
- `FeedState::sync` + `widgets::SyncSpec` (0104): the diffing bridge
  from a `Signal<Vec<T>>` source of truth to the keyed feed —
  key/fingerprint/render closures plus an optional visibility filter
  (one truth, no app-side mirror predicate). Appended tail keys take
  the O(1) push path, changed fingerprints update in place, and
  everything violating push order (shrink, reorder, mid-list insert or
  visibility flip) takes the documented rebuild path inside the
  engine. Pixel parity with a hand-pushed feed is test-pinned across
  reorder, mid-list update, burst append and full replace.
- Feed selection by key (the deferred 0100 item 6):
  `Feed::selected_key(Signal<Option<String>>)` highlights the selected
  item's row band in `selection_bg` (item inks stay), and
  `FeedState::row_of(key)` answers the scroll-to-key target for a
  wrapping `Scroll`.
- `widgets::TimeSeries` + `TimeSeriesState` (0190): the bounded history
  ring monitors hand-rolled until now — `push(t, v)` with cadence-slot
  quantization, drop-by-age (`new(cadence, window)`) or drop-by-count
  (`with_slots`) retention, NAN padding for missed slots so a sampling
  pause renders as a HOLE (the chart gap contract) instead of a
  time-compressed lie, and a reactive handle whose tracked
  `samples()`/`span()` reads re-render chart panels per push. Steady
  pushes never grow the ring (test-pinned).
- Chart time axes (0190): `LineChart::time_axis(span)` embeds relative
  time labels in the existing axis rule row ("now" anchored at the
  plot's right edge, nice ticks leftward — `-15s`, `-1m` — density
  adapting to width, deterministic); `Sparkline::time_axis(span)` adds
  an optional label row (one-row rects degrade to the bare trend).
  The dashboard example's traffic panel migrated onto the ring +
  time axis, deleting its hand-walked `(0..WINDOW)` sample vectors —
  dashboard captures regenerated.

### Added (scheduled deep gates — backlog 0180, closing leg)

- `.github/workflows/perf.yml`: weekly + dispatchable scheduled run of
  the release-mode perf suites, `fuzz_big` and the soak on a hosted
  runner — timing suites retry once to absorb runner load noise (the
  budgets are load-sensitive with 30–70 % quiet-host headroom), fuzz
  and soak never retry, and the printed measurements upload as a run
  artifact for week-over-week trend reading.
- Byte-emission RATCHETS in `tests/perf_app_surfaces.rs`: the suites'
  printed byte medians are now asserted against quiet-host baselines ×
  1.5 (feed token frame, select popup open/close, selection drag,
  composer keystroke, codeview scroll — measurement added there — and
  both feed-scroll guard phases). Byte counts are load-independent, so
  the ratchets assert in every profile; emission regressions can no
  longer hide behind "the host was busy".
- Cycle-2 cross-review probes (`tests/wave_c2_review.rs`): sync-rebuild
  × selection-key interaction, one-writer/NaN-fingerprint
  characterizations, `TimeSeries` cadence-boundary pins, streamed-vs-
  batch equivalence amplified over a hostile table corpus (CRLF,
  code-span pipes, alignment lookalikes), CJK/emoji search-cell pins,
  slug-dedup literal collisions, image cache invalidation on rewrite,
  the 0293 fidelity flip mid-hold, and the physical-fact rule vs the
  selection layer's key claims.

### Added (connection lifecycle — live-data 0040)

- `reactive::connection` + `ConnState` + `Connection` +
  `ConnectionEvents`: the engine-owned reconnect story. One dial fn
  supplied by the app (the engine does NO network I/O — transports
  stay 0050's decision); a `Signal<ConnState>` the UI renders honestly
  (`Connecting` / `Connected` / `Degraded(reason)` / `Reconnecting {
  attempt, next_in }` / `Closed`); retries armed on the existing timer
  heap (zero wakeups until due, zero cost forever once `Closed` —
  test-pinned); cancellation via `close()`, `retry_now()`, or scope
  death. Reports cross threads on the posted-jobs lane; a superseded
  attempt's late reports are inert and counted (`stale_reports` — the
  `dead_sends` convention), so a zombie worker can never flip the
  live attempt's state.
- `reactive::Backoff`: pure jittered exponential backoff — FULL jitter
  (uniform in `[0, min(cap, base × 2^n)]`), defaults base 500 ms / ×2 /
  cap 30 s (the agora client's parameters), `reset()` on success,
  `seeded(n)` for deterministic tests. Ends the un-jittered
  thundering-herd hand-roll the first consumer shipped
  (`reviews/study2/field-consumer-tensions.md` §3.5).
- docs: `docs/live-data.md` § "Connection lifecycle" (state diagram +
  worker-thread example + the full-jitter rationale); `docs/api.md`
  § `reactive::connection`.

### Fixed (disposal-safety law engine-wide — first-app 0297)

- The 0250 "bookkeeping-before-callbacks" ruling is now the LAW on
  every widget callback, not a List/Table accident: a user callback
  may dispose its widget's scope synchronously (the modal
  approve/deny close), so consumers can delete their one-tick retire
  deferrals. Two offenders found and fixed: `Button`'s mouse-Up arm
  wrote `pressed` AFTER `on_click` (the confirmed 0297 filing), and
  `TextArea`'s handler re-published the caret cell AFTER
  `on_change`/`on_submit` (found by this audit — a submit-and-close
  composer panicked on the dead caret signal). Callbacks now run
  strictly LAST; one knowable consequence documented in
  `docs/api.md` § "The widget disposal-safety law" (a callback
  mutating the widget's own state sees it rendered next event).
- Disposal pinned per site: Button (both arms), Checkbox, RadioGroup,
  Tabs, TextInput (`on_change`/`on_submit`), TextArea
  (`on_change`/`on_submit`), Table `on_sort_requested` (its
  `on_select` was pinned by 0250), and the Select commit path (the
  popup follows its owner's scope down — the AnchorGone cascade,
  pinned because it hangs on more than ordering).

### Fixed (wave-3 cycle-3 close — cycle-2 review demands, CLOSER)

- `FeedState::sync` one-writer violations SELF-HEAL (review C-1, P2):
  every item mutation bumps a feed-internal counter; a drain that
  finds the counter moved past the bridge's own record takes the
  rebuild path — a stray manual `push` onto a synced feed is evicted
  at the very next drain and feed order is restored to source order
  (violations used to be silently PERMANENT: strays survived every
  fast-path drain, and a manually-pushed key the source appended later
  replaced in place at the old index, diverging order forever). One
  u64 compare per drain; self-heal semantics documented in the `sync`
  rustdoc.
- `SyncSpec` fingerprint docs (review C-2/C-3): float fingerprints
  must compare by bits (`to_bits` — IEEE `NaN != NaN` re-renders the
  item every drain, pixels correct, cost silent), and the
  rebuild-storm cost is named where consumers read (a source that
  reorders every drain rebuilds every drain: O(visible) renders — sync
  a stable order and sort at render). Doc-only by judgment: no
  engine-side fix exists for a user-supplied `PartialEq` short of
  rejecting float fingerprints wholesale.
- `TimeSeries` pause padding is UNIFORM (review C-4, boundary fixed +
  C-6): the `missed >= capacity` restart is deleted — it contradicted
  the module's own gap claim by exactly one slot and collapsed the
  display to a lone zero-span dot (an x-axis compression, the thing
  the gap contract exists to avoid). NAN padding is now capped at
  `capacity - 1` slots per push (same bounded work), so a pause of ANY
  length ≥ the window shows a full window of hole ending in the fresh
  sample; the cap applies in u64 space before the usize cast, closing
  C-6's 32-bit wrap. Tests updated deliberately (restart pin →
  uniform-padding pin, both sides).
- Markdown image cache identity gains the platform file id (review
  R-3 — the known mtime-alone class): unix folds `dev + ino` into the
  probe/decode cache signature (a write-tmp-then-rename rewrite mints
  a new inode), windows folds `creation_time` (std's file-index
  accessors are unstable; in-place same-size same-mtime overwrites
  stay undetected there — documented degradation). Same-length
  rewrites under 1s-mtime filesystems / `rsync -a` / `tar` no longer
  serve stale pixels; pinned by a rename-rewrite test with the mtime
  set back (`File::set_modified`) so only the inode discriminates.
- `Driver::suspend(app, term)` — the job-control suspend seam (review
  I-2, P2): key-state hygiene BEFORE the stop (`keys::on_suspend`
  drains held keys into synthesized releases and flags the frame —
  releases during a stop are unobservable and Ctrl+Z keeps focus, so
  no FocusLost ever covers it; the stuck-hold/stuck-mic class), then
  `Terminal::suspend`, then the resume re-sync (size re-query +
  prev-poison + presenter invalidate + damage-all + image re-place —
  both halves of "the screen is unknown"). New:
  `KeyState::suspend_cleared()` (sealed per turn like focus),
  `StopReason::Suspended` (PushToTalk stops in EVERY mode before the
  stop signal, latch included, and never auto-restarts on resume),
  `CaptureTerm` models the suspend round trip (`suspend_count()`).
  The keys module doc names suspend beside focus loss.
- Backlog id collisions renumbered (review handoff item): the
  first-app full-redraw filing 0300 → **0299** (collided with
  control-plane/0300, outside first-app's 0220–0299 band) and the
  mid-close textarea-placeholder filing 0310 → **0291** (same class,
  collided with control-plane/0310); README + overview rows updated,
  renumber notes in both files (the 0292/0294 precedent).

## [0.2.2] - 2026-07-22

### Fixed (image path — study-2 MEDIA audit)

- kitty: session-driven moves now REPLACE their placement instead of
  accumulating ghosts. `transmit_display`/`place` carry the fixed
  placement id `p=1` — the spec is explicit that pid-less `a=p` on the
  same image id creates ADDITIONAL placements, so every move left the
  old copy visible on spec-correct terminals (kitty, ghostty). The
  `KittyModel` referee now models replace-on-same-(id,pid) and
  pid-scoped deletes.
- image overlays: a moved overlay double-offset its mosaic patches
  (grid positions are already screen cells; the driver blit added the
  rect origin AGAIN), so the placement painted at 2× the offset and
  moves left the old cells behind. Blit origin fixed to zero and the
  vacated-rect lifecycle added: `Driver::pre_image_pass` folds vacated
  rects (move / remove / channel switch) into the frame's tree damage
  and, for cursor-paint byte channels (iTerm2/sixel), poisons the
  previous-frame model so the diff re-emits cells it believes
  unchanged — the repaint that actually erases the terminal-held
  pixels. New lifecycle acceptance suite: `tests/adv_image_lifecycle.rs`.
- tmux passthrough: graphics payloads are now wrapped ONE escape per
  `ESC Ptmux;` frame instead of the whole emission in a single wrapper —
  tmux discards any single input sequence over 1 MiB (tmux #487), so
  chunked kitty transmissions of real photographs vanished silently.
- scroll optimization: the driver takes the plain diff while byte-channel
  images are live (`ImageSession::live_byte_slots`) — terminals scroll
  protocol images WITH the text (kitty spec mandates it), which would
  move terminal-held placements out from under the session's
  bookkeeping.
- image ladder warnings (`#FALLBACK …`) queued by the session sync are
  now forwarded to the startup-notices lane (deduped); the driver
  previously dropped them, making degradations silent against the
  charter.
- image overlays (study-2 adversarial review): a PARKED mosaic
  placement no longer corrodes when content repaints beneath it — the
  driver's pre-image pass now re-blits mosaic slots whose cells any
  damage rect will clear+redraw (wire-free: the diff suppresses the
  byte-identical cells). iTerm2/sixel placements still decay under
  beneath-repaints (re-emission costs the full payload per frame —
  deliberate, documented on `Overlays::image`; design space of backlog
  0660). Review: `reviews/study2/quality-on-media.md`; test
  `mosaic_image_survives_content_repaint_beneath_it` (failed pre-fix).

### Added

- tests: a second explicit perf suite, `tests/perf_app_surfaces.rs`,
  measuring the app-layer surfaces through the real frame loop — feed
  token streaming, select popup open/close, full-screen selection drag,
  composer keystroke with the completion dropdown open, diff-tinted
  `CodeView` scroll, and startup time-to-first-frame under a real pty —
  with byte-emission proportionality asserts beside the timing budgets
  (run: `cargo test --test perf_app_surfaces --release -- --ignored
  --test-threads=1`). And a new allocation pin in
  `tests/alloc_budget.rs`: idle turns allocate NOTHING with a streaming
  `Feed`, an armed `interval`, and a parked `Select` popup mounted.
- tests (study-2 adversarial review of the image fixes): a two-image
  kitty move/remove test (fixed placement id `p=1` is scoped per image
  id — no cross-image collision), a scroll-guard scoping test (byte
  channels force the plain diff, mosaic keeps the optimization, a
  parked image adds zero bytes per frame), a beneath-repaint survival
  test, a per-wrapper byte bound on the tmux per-escape test, the
  parked protocol image folded into the idle allocation pin (test
  renamed `idle_turns_with_feed_interval_parked_popup_and_parked_image_allocate_nothing`),
  and an `#[ignore]`d guard-cost measurement
  (`perf_feed_scroll_with_parked_protocol_image_90x30`: 172 B/frame
  scrolled vs 1,758 B/frame plain — 10.2x, the honest price of
  correctness until 0675's re-place-by-id upgrade).
- examples: the gallery board now shows the choice family (`Select`
  trigger), the multiline composer (`TextArea`, seeded two rows), and a
  diff-tinted patch beside the code sample; the capture pipeline gained
  an in-process `apps` family (streaming transcript with the completion
  dropdown open, an open Select popup, a diff `CodeView`, a feed with
  follow-tail broken) — clockless, byte-deterministic stills under
  `docs/captures/`.

### Fixed

- docs: stale claims — the example count (12 → 14) in
  CONTRIBUTING/docs-index/getting-started, `FeedState::clear` described
  as future work in live-data.md after it shipped, and the dependency
  versions in the llms-full.txt package facts (`miniz_oxide` 0.9,
  `windows-sys` 0.61).

### Fixed (capability truth — first-app fix wave, 0293)

- kitty keyboard enter-flags now FOLLOW the probe: when the active probe
  proves the protocol on a terminal the env pass could not claim
  (iTerm2 ≥ 3.5, VS Code/Cursor, Warp), the driver pushes the standard
  flags at the upgrade moment via the new `Terminal::set_kitty_keyboard`
  verb — Shift+Enter/Ctrl+Enter-class chords start working without a
  restart. The push/pop accounting lives in the terminal's entered
  session options, so `leave` pops exactly what was pushed, job-control
  suspend/resume stays symmetric (pop on suspend, re-push on resume),
  and the panic-hook emergency restore pops while the alternate screen
  is still active (kitty flag stacks are per screen buffer). Explicit
  `RunConfig::enter` postures are never upgraded. Tests:
  `tests/wave_probe_caps.rs`,
  `pty_runtime_kitty_push_pops_on_suspend_repushes_on_resume_and_pops_on_leave`.
- the inverse over-claim on the same lines: WezTerm ships
  `enable_kitty_keyboard = false` by default, so its env claim is now
  evidence-gated — `Capabilities::detect_env` no longer asserts
  `kitty_keyboard` for WezTerm; the probe raises it (and the driver then
  pushes the flags) when the user enabled the protocol.

### Added (capability + picker APIs — first-app fix wave, 0295/0296/0685)

- `app::use_caps(cx) -> Signal<Capabilities>` + `app::current_caps()`
  (both in the prelude): the driver's LIVE capability view — env pass
  published at session enter, upgraded whenever a probe reply actually
  changes a field (equality-deduped). Apps render honest key hints and
  graphics-channel labels; the `images` example's footer and the
  `transcript` example's newline hint now derive from it (closes
  media-av 0685 with first-app 0295 — one accessor, both consumers).
- `app::select::SelectHandle` (prelude): programmatic open for
  `Select`/`Combobox`/`MultiSelect` via `.handle(&h)` + `h.open()` — the
  command-summoned picker verb (`/theme`-style flows). Anchors at the
  trigger's last-painted rect (one-frame-after-mount refusal
  documented), refuses disabled/empty/unmounted faces by returning
  `false`, and the wiring dies with the face's scope (dyn_view
  regenerations rewire; generation-guarded against stale cleanups).
- `TextArea`: Ctrl+J now inserts a newline under every submit policy —
  the UNIVERSAL fallback chord (`0x0a` IS Ctrl+J on the legacy wire), so
  composer hint text can promise a newline chord on terminals where
  Shift+Enter cannot be reported (0295's built-in-fallback ask).

### Fixed (rendering correctness — first-app fix wave, 0298/0290)

- resize: the first post-resize frame now re-anchors ABSOLUTELY —
  `Driver::apply_resize` invalidates the presenter (cursor + pen) next
  to the existing prev-poison, so the frame's first cursor motion is an
  absolute CUP and its first SGR is reset-based (backlog 0298, P0). The
  poison already re-emitted every CELL, but the first run was still
  PLACED by relative motion from the pre-resize parked cursor — a ghost
  when an emulator reflow moves the physical cursor during bottom-anchored
  growth, which offset the run and left a stale band of the previous frame
  on screen. The splash player (`boot::player`) already
  invalidated on resize; the driver now upholds the same rule. New
  acceptance suite `tests/adv_resize_modal.rs`: every
  {resize↑↓←→, modal close} interleaving — including both in one turn —
  is verified cell-for-cell against a fresh-driver oracle over a
  garbage-prefilled VT screen with a reflow-moved cursor, plus a byte
  pin that the first post-resize motion is CUP, never CUU/CUD/CUF/CR.
- selection: EVERY copy now ends the gesture (backlog 0290). The
  mouse-release copy — and the mid-drag Enter/`c`/Ctrl+C key-copies —
  clear the region along with the copy, so the app's next keystrokes
  route normally at once. The retained region used to keep consuming
  Enter/`c`/Ctrl+C after the release had already copied: typing
  "cargo check" into a composer lost both `c`s and Enter submitted
  nothing until a click/Esc, with no effective app-side workaround
  (the selection layer consumes keys before tree dispatch). Esc still
  cancels a live drag without copying; a fresh click re-anchors; wheel
  routing is untouched. `SelectionAct::Copy` now carries the region
  (crate-internal), and the highlight repaints from truth on the copy
  frame. Regression: `release_copy_frees_enter_and_c_for_the_app`
  (tests/adv_selection.rs).

## [0.2.1] - 2026-07-22

### Added

- widgets: `List::on_activate(FnMut(usize))` — the explicit activation
  event (backlog 0250, ruling in reviews/study/platform-on-appkits.md):
  fires on Enter (always), Space (no toggle meaning in a List), and a
  click on the already-selected row; `on_select` stays the
  selection-changed notification and fires on movement exactly as
  before. When unbound, Enter/Space pass through to app shortcuts
  (existing consumers unchanged).
- widgets: `TextInput::masked(bool)` — secret/password mode (backlog
  0510 §masked, shipped early): the draw substitutes one `•` per
  grapheme cluster (count-honest, geometry identical) and
  `access_value` exports the same bullets, so the accessibility/
  automation tree never carries plaintext. Editing, selection, cursor
  math, and paste untouched — except Alt+arrow word jumps, which
  treat the whole masked value as ONE word (start/end, like Home/End;
  real word boundaries would reveal the secret's word structure
  through caret positions).
- text: diff highlighting (backlog 0140's additive slice) —
  `text::DiffLexer` classifies unified-diff lines into the new
  `#[non_exhaustive]` `text::DiffKind` vocabulary (added/removed/hunk
  header/file header/meta/context; stateless per line, totality-fuzzed,
  documented `---`-content ambiguity resolved header-first).
  `widgets::diff_token_color` maps kinds onto the audited semantic inks
  (added `ok`, removed `error`, hunk `info`, chrome `text_muted`;
  measured ≥3.0:1 on the `surface_raised` code ground across all 26
  themes, test-pinned). `TokenKind` is deliberately untouched — its
  `#[non_exhaustive]` question is parked in the written 0.3 budget.
- widgets: `CodeView::lang(label)` — best-effort lexer selection by
  language label: `"diff"`/`"patch"`/`"udiff"` route to the diff
  mapping, `"rust"`/`"c"` pick the matching `CLikeLexer` preset,
  unknown labels keep today's rendering. Markdown and Feed code fences
  labeled `diff` route automatically through the same shared recipe.
- app: the anchored-popup substrate is COMPLETE (backlog 0500's two
  remaining routing modes, extending `app::anchored`): `Popup` — the
  OWNED mode, a modal tree at `top_z() + 1` (layers above any modal
  stack), placement/flip/clamp via the shipped `place_panel` contract
  plus `open_including_anchor_row` (the popup starts at the trigger
  row), Escape/outside-press/anchor-death/viewport-resize dismissal
  with `DismissReason`
  (`Commit`/`Escape`/`OutsidePress`/`AnchorGone`/`Resize`)
  delivered once through `on_dismiss` (a resize invalidates both the
  solved placement and the captured anchor rect, so an open popup
  closes instead of floating at stale coordinates); and `Tooltip` — the
  hover-timed, non-interactive passive-label mode (one-shot timer,
  zero wakeups until due; extensions 0430's consumer).
- app: the choice-control family (backlog 0500): `Select` (closed
  one-of-N over a `Signal<usize>`; popup type-ahead with same-char
  cycling; opt-in `commit_on_move` live preview whose Escape restores
  the pre-open value), `Combobox` (popup-mounted `TextInput` on the
  trigger row — zero visual jump; case-insensitive substring filter;
  the filter text is never the value; count/"no matches" status line),
  `MultiSelect` (Space/click toggles a working copy, Enter commits the
  key set once, Esc abandons; collapsed row joins labels and degrades
  to "N selected"). Shared contract: highlight-vs-value separation
  (0250 — `on_change` on commit only, and only on a real change),
  `SelectOption { key, label, hint, disabled }` with disabled rows
  skipped by movement, `Role::Button` + live access value on the
  trigger (a dedicated `Role::Select` variant would break the
  published exhaustive enum — parked in the 0.3 budget, 0002 entry 1)
  and `Menu`/`MenuItem` in the popup, theme-token styling
  consistent with `TextInput`/`List`. Faces live in `app::select`
  (they ride the overlay store; layer map R4-1) and re-export through
  the prelude; `App::mount` now provides the overlay store as reactive
  context so `Select::new(..).view(cx)` works with no wiring.
  `examples/components.rs` gained a picker section (theme Combobox
  wired to `set_theme_by_id` — the 0200 console's `/theme` recipe).
- docs/backlog: the written 0.3 breaking budget
  (`docs/backlog/planned/0002_the_0_3_breaking_budget.md`) — ADR-0001
  §2's required budget list, seeded with the `Role` non_exhaustive
  (+`Tree`/`TreeItem`) entry, the `TokenKind` non_exhaustive ruling,
  and the `Scroll::content_size` deprecation fate.
- CI: three new gates — `msrv` (pinned 1.87.0 toolchain,
  `cargo check --all-targets --locked`), `semver` (cargo-semver-checks
  against the latest published crates.io release; enforces ADR-0001's
  additive-only regime between budgeted windows), and
  `live pty (ubuntu)` (the ignored live_smoke suite under a real
  pseudo-terminal, examples prebuilt, serial — backlog 0180). Cargo.toml
  now declares `rust-version = "1.87"` (floor: `is_multiple_of`,
  stabilized 1.87, used in gfx/three; MSRV bumps are minor-version
  events per CONTRIBUTING).

### Fixed

- widgets: `List` and `Table` now complete ALL internal bookkeeping
  (selection write, ensure-visible scrolling) BEFORE invoking their
  selection callbacks — `on_select`, and on `List` also `on_activate`
  (0250 ruling clause 4; `Table` has no activation event) — so a
  callback that synchronously disposes the widget's scope (the
  modal-picker close) no longer panics on the widget's own
  post-callback signal use.
- widgets: arrow keys on an EMPTY focused `List` no longer index past
  the row prefix sums (latent panic).

## [0.2.0] - 2026-07-22

### Added

- widgets: `TextArea` — the multiline composer (backlog 0120).
  Cluster-atomic editing over the same `text::segments` authority as
  `TextInput` (shared `ClusterMap`), byte-tiling soft wrap (every byte
  keeps a visual home; hanging break-whitespace clips at the row edge),
  vertical caret movement with a remembered goal column, per-visual-row
  Home/End with honest end affinity (full rows wrap the caret to the
  next row — a phantom row when needed), selection across rows, word
  jumps across line breaks, grow-to-content within `rows(min, max)`
  then internal scroll, Enter-submits + Alt+Enter/kitty-Shift+Enter
  newline presets (`SubmitPolicy`), edge-triggered history recall with
  a draft that survives the round trip, block paste (newlines kept,
  never a submit), placeholder, disabled state, `Role::TextArea` +
  live access value. `TextAreaState` is the durable app wire: value
  signal, caret byte, focus, programmatic `replace_range`, history —
  and `caret_cell()`, the caret's solved screen cell (the dropdown
  anchor, 0120 §6).
- app: anchored passive-panel substrate + completion controller
  (`app::anchored`; the 0500 spec's PASSIVE routing slice, designed
  jointly with 0120). `place_panel` implements the placement contract
  (below-preferred, flip above when below is short and above is longer,
  viewport clamp, match-anchor or content width); `AnchoredPanel` rides
  a non-modal overlay layer above the live stack via the one budgeted
  engine delta `Overlays::top_z()`, never takes focus (keys stay with
  the anchor owner), and closes with its opener's scope (anchor-unmount
  safety). `Completion` wires trigger-character providers ('/', '@',
  any prefix) onto a `TextAreaState`: dropdown at the caret, Down/Up
  navigate, Enter/Tab accept, Esc dismisses (same-token mute), typing
  refilters, click accepts, zero idle cost while closed. The OWNED and
  TOOLTIP popup modes (select family, menus, tooltips) remain future
  0500 work. `examples/transcript.rs` gained a bottom composer with
  `/` command + `@` mention completion.
- app: screen-text selection + clipboard copy (backlog 0270, all three
  tiers). `app::selection::selection()` enables an opt-in engine selection
  layer: left-drag paints the theme selection inks over the composed frame
  (damage-contract honest — only changed cells repaint), release or
  Enter/`c`/Ctrl+C copies the rendered text via OSC 52 through presenter
  custody, Esc/click clears; selections row-flow within the pane under the
  drag anchor (new `UiTree::pane_rect_at`), never split wide glyphs, trim
  trailing whitespace per row. Honesty: this extracts SCREEN text
  (what-you-see); logical widget-content selection remains backlog 0160.
  `app::selection::mouse_capture()` suspends/resumes mouse reporting at
  runtime (new `Terminal::set_mouse_reporting` verb on both platform
  backends + `CaptureTerm`) so native terminal selection works on demand;
  `app::selection::copy_to_clipboard()` is the app-reachable clipboard
  verb (backlog 0150's clipboard leg). Modifier-bypass matrix and OSC 52
  delivery honesty documented in `docs/troubleshooting.md`; API guide
  section in `docs/api.md`; `examples/feed.rs` demonstrates drag-select.

- reactive: async source→signal bindings (`channel_source`, `latest_source`),
  bounded coalescing ingestion (`bounded_source` with `DropOldest` /
  `DropNewest` / `Coalesce` policies and an honest stats signal including
  drop and fold-panic counters — a panicking coalesce fold degrades labeled
  instead of poisoning the lane), a cancellable `interval` timer, and waker
  deduplication (one wake per posted burst). New example `examples/feed.rs`
  and guide `docs/live-data.md`.
- widgets: `Feed` — a virtualized, append-only transcript/message widget with
  keyed rich blocks (text, markdown, code, custom draw) and streaming
  markdown items (`push_stream`/`stream_append`: only the open block
  re-typesets per token). New example `examples/transcript.rs`.
- render: `md::StreamSession` — incremental markdown typesetting with a
  parse-equivalence guarantee against batch parsing.
- widgets: `Scroll::follow_tail` (pin-to-bottom that disengages on user
  scroll and re-pins at the bottom edge) and measured content extent — the
  explicit `content_size` hint is now optional.
- docs: first ADRs (`docs/adr/`): API stability policy toward 0.2/1.0, the
  two-`Style` ruling, and struct-extensibility policy.

### Fixed

- layout: the zero-collapse debug diagnostic no longer writes to stderr
  while a session is live (raw diagnostic lines corrupted the alternate
  screen), and its dedup now keys on the layout situation (parent rect,
  axis, declared size, child index) instead of the node key — `dyn`
  regenerations re-minted node keys every data tick and re-reported the
  same collapsed row endlessly. Notices now reach the in-app
  startup-notices lane each frame and flush to stderr only after the
  terminal is restored.
- examples: the dashboard's fixed-height rows (header, metric rows,
  progress/sparkline lines, legend, footer) declare `shrink(0.0)` so
  short terminals clip panels instead of collapsing their rows to zero.
- ui: `autofocus` inside a regenerated `dyn_view` subtree no longer panics
  the reactive runtime.
- app: modal content shortcuts work from the frame the modal opens
  (keyboard ownership moves to the modal tree immediately).
- app/layout: overflowing modal content no longer silently crushes
  fixed-size rows to zero; default one-row controls resist shrink, `Scroll`
  defaults take leftover space, and debug builds emit a zero-collapse
  diagnostic naming the offending node.

### Changed

- `term::Capabilities` and `GraphicsCaps` are now `#[non_exhaustive]`
  (construct via `Default` plus mutation or the new customization
  constructor; in-crate FRU continues to work).
- Compatibility note (recorded 2026-07-22, after release): this release
  also added `Role::TextArea` to the public exhaustive `ui::access::Role`
  enum — technically a breaking change for downstream code that matches
  `Role` exhaustively, shipped without a migration note (no known
  consumer matches `Role`; verified against abstractcode-tui). Migration:
  add a `Role::TextArea` arm or a `_` arm. `Role` is slated for
  `#[non_exhaustive]` in the written 0.3 budget
  (`docs/backlog/planned/0002_the_0_3_breaking_budget.md`).

## [0.1.0] - 2026-07-21

First public release.

### Added

- **Terminal kernel** — raw mode, alternate screen, and terminal capability
  detection (colors, graphics protocols, keyboard protocol, clipboard,
  notifications) with Unix and Windows backends.
- **Input** — byte-stream parser producing structured key, mouse, paste, and
  resize events; kitty keyboard protocol support with legacy fallback.
- **Compositor** — z-ordered layers with alpha blending, damage tracking,
  diff/present with minimized escape traffic, per-cell shaders, and scroll
  optimization.
- **Reactive runtime** — fine-grained signals, memos, effects, scopes, and a
  scheduler; updates repaint only what changed.
- **Layout** — flexbox-style solver with grid tracks, wrapping, and gaps.
- **Widgets** — 20+ built-ins (text input, list, table, tabs, buttons,
  checkboxes, radios, progress, spinner, charts, markdown, rich text, code,
  scroll views, images, 3D viewport, and more), styled through theme tokens
  only.
- **Themes** — design-token system with 26 built-in themes (including
  Catppuccin, Rosé Pine, Tokyo Night, Nord, One, Dracula, Monokai, Gruvbox,
  Solarized, Everforest families) and a tested contrast audit.
- **Images** — PNG and JPEG decoding delivered over four channels: kitty
  graphics, iTerm2 inline images, sixel, and unicode mosaic fallback.
- **3D** — GLB (glTF 2.0) loading and software rasterization with animation
  support, rendered into the same composited scene.
- **Boot** — AbstractTUI visual identity splash.
- **Testing** — headless test terminal, VT interpreter, golden snapshot
  harness, and randomized-input utilities, usable by downstream crates.
- **Examples** — 12 runnable examples, from `hello` to a full dashboard,
  theme browser, and 3D viewer.

[Unreleased]: https://github.com/lpalbou/abstracttui/compare/v0.16.0...HEAD
[0.16.0]: https://github.com/lpalbou/abstracttui/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/lpalbou/abstracttui/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/lpalbou/abstracttui/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/lpalbou/abstracttui/compare/v0.10.0...v0.13.0
[0.10.0]: https://github.com/lpalbou/abstracttui/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/lpalbou/abstracttui/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/lpalbou/abstracttui/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/lpalbou/abstracttui/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/lpalbou/abstracttui/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/lpalbou/abstracttui/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/lpalbou/abstracttui/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/lpalbou/abstracttui/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/lpalbou/abstracttui/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/lpalbou/abstracttui/compare/v0.3.7...v0.4.0
[0.3.7]: https://github.com/lpalbou/abstracttui/compare/v0.3.6...v0.3.7
[0.3.6]: https://github.com/lpalbou/abstracttui/compare/v0.3.5...v0.3.6
[0.3.5]: https://github.com/lpalbou/abstracttui/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/lpalbou/abstracttui/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/lpalbou/abstracttui/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/lpalbou/abstracttui/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/lpalbou/abstracttui/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/lpalbou/abstracttui/compare/v0.2.24...v0.3.0
[0.2.24]: https://github.com/lpalbou/abstracttui/compare/v0.2.23...v0.2.24
[0.2.23]: https://github.com/lpalbou/abstracttui/compare/v0.2.22...v0.2.23
[0.2.22]: https://github.com/lpalbou/abstracttui/compare/v0.2.21...v0.2.22
[0.2.21]: https://github.com/lpalbou/abstracttui/compare/v0.2.20...v0.2.21
[0.2.20]: https://github.com/lpalbou/abstracttui/compare/v0.2.19...v0.2.20
[0.2.19]: https://github.com/lpalbou/abstracttui/compare/v0.2.18...v0.2.19
[0.2.18]: https://github.com/lpalbou/abstracttui/compare/v0.2.17...v0.2.18
[0.2.17]: https://github.com/lpalbou/abstracttui/compare/v0.2.16...v0.2.17
[0.2.16]: https://github.com/lpalbou/abstracttui/compare/v0.2.15...v0.2.16
[0.2.15]: https://github.com/lpalbou/abstracttui/compare/v0.2.14...v0.2.15
[0.2.14]: https://github.com/lpalbou/abstracttui/compare/v0.2.13...v0.2.14
[0.2.13]: https://github.com/lpalbou/abstracttui/compare/v0.2.12...v0.2.13
[0.2.12]: https://github.com/lpalbou/abstracttui/compare/v0.2.11...v0.2.12
[0.2.11]: https://github.com/lpalbou/abstracttui/compare/v0.2.10...v0.2.11
[0.2.10]: https://github.com/lpalbou/abstracttui/compare/v0.2.9...v0.2.10
[0.2.9]: https://github.com/lpalbou/abstracttui/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/lpalbou/abstracttui/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/lpalbou/abstracttui/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/lpalbou/abstracttui/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/lpalbou/abstracttui/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/lpalbou/abstracttui/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/lpalbou/abstracttui/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/lpalbou/abstracttui/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/lpalbou/abstracttui/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/lpalbou/abstracttui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/lpalbou/abstracttui/releases/tag/v0.1.0
