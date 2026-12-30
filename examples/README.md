# AbstractTUI examples

Each demo is the smallest program that proves a layer of the stack in
front of a human — it runs, looks right, and survives resize.

Every example exits 0 with a one-line notice when there is no interactive
terminal, so `cargo run --example <name>` is safe anywhere (CI included).
`dashboard`, `viewer3d` and `images` also take `--caps`: print the
capability report and exit — the diagnostic surface, no tty needed.
`-- --theme <id>` themes any example from its command line. Every
source file opens with a teaching header: what it shows, the keys, and the
docs section it illustrates — the examples are meant to be READ, not just
run.

## The learning path

Read (and run) them in this order — each step assumes the vocabulary of
the previous one:

| step | example | teaches |
| --- | --- | --- |
| 1 · first contact | `hello.rs` | the whole engine in 53 lines: one prelude import, a signal, a themed panel |
| 2 · widgets | `widgets.rs` | the widget gallery: focus/hover/disabled states, tabs, scroll, closable panels (click ✕ — survivors re-flex) |
| 2 · widgets | `components.rs` | HOW to build your own: props, children slots, typed events — plus the choice controls and `Disclosure` |
| 2 · widgets | `gallery.rs` | the whole design system on one board; one keypress restyles it |
| 2 · widgets | `themes.rs` | every built-in theme, applied live, with measured contrast ratios |
| 2 · widgets | `grounds.rs` | what a theme's grounds become at 256 colours — the collapse (15 of 26 themes) beside the assignment that fixes it, plus declaring your own ground |
| 3 · layout | `grid.rs` | track grids (`fr`/cells/percent/auto), spans, live reflow |
| 3 · layout | `panels.rs` | the panel-chrome vocabulary: five border families (incl. dashed), titles + footers riding the strokes at every alignment, focus ring, shadow lift, and the full justify vocabulary (space-between/around/evenly) |
| 3 · layout | `splits.rs` | resizable workspace chrome (`SplitPane`): drag the dividers (or focus them and nudge with arrows), nested splits, app-owned positions that survive theme rebuilds, Enter collapse |
| 4 · interaction | `activate.rs` | selection vs activation on `List` and `Table`; double-click, honestly |
| 4 · interaction | `presence_board.rs` | rich list rows + trailing × accessory + timed double-click body (chat sidebar pattern) |
| 4 · interaction | `roster.rs` | `RowSelect`: the keyboard over TWO-LINE rows the engine does not render — press `m` and watch the index move while the sticky key does not |
| 4 · interaction | `interaction_affordances.rs` | hover ink, removable rows, live filtering, nested scroll wheel bubbling |
| 4 · interaction | `scrollbar.rs` | the shared scroll strip: grab the thumb, drag it, teleport from the track — `Scroll`, `List` and `Table` side by side |
| 4 · interaction | `drawer_dock.rs` | the right-edge drawer rail (`DrawerDock`): docked panels, full collapse, badge dots |
| 4 · interaction | `status_bar.rs` | app chrome from named slots (`StatusBar`): items yield by priority on resize; every item is a clickable, keyboard-reachable action span |
| 4 · interaction | `decide.rs` | the modal decision gate (`ChoicePrompt`): confirmations, multi-pick, chains |
| 4 · interaction | `prompt_line.rs` | a `❯` prompt line: the default `TextArea` (no frame, caret right after the leader) above one with `strokes(true)` |
| 4 · interaction | `modal_backdrop.rs` | a `Modal` over a busy page: the solid panel, the dimmed backdrop (toggle it), stacked modals, `ChoicePrompt` on the same backdrop |
| 4 · interaction | `toasts.rs` | typed toasts (`info`/`ok`/`warn`/`error`: tone bar, glyph, per-tone durations), the neutral chip, word-wrap, and the top-right stack closing rank |
| 4 · interaction | `pane_focus.rs` | the selected panel, highlighted by the engine: `focus_within_signal` rings (color + weight) with zero app bookkeeping, click-anywhere pane selection, Alt+arrow spatial pane jumps |
| 4 · interaction | `hovercard.rs` | `Tooltip` and rich hover cards on citation chips — reachable by hover AND by Tab, dismissed by Escape, with the `… N more` marker on a card the viewport cannot fit |
| 4 · interaction | `tree.rs` | the virtualized hierarchy (`Tree`): keyed fold + selection, lazy children loading on first expand, the file-explorer keyboard vocabulary — folding never opens, opening never folds |
| 4 · interaction | `links.rs` | clickable hyperlinks: markdown links as real OSC-8 terminal hyperlinks where supported, and `on_link` handing the app the URI on click on EVERY terminal, with a hover URI preview |
| 4 · interaction | `menu.rs` | right-click context menus on list rows: `List::on_context_menu` + `ContextMenu` — an owned, keyboard-accessible action menu at the pointer (Shift+F10 for the selected row), stable action keys, disabled items |
| 4 · interaction | `palette.rs` | the command palette (`CommandPalette`) over the `Actions` registry: fuzzy filtering with matched letters inked, chords right-aligned, and every command visibly changing the note behind it |
| 5 · content + live data | `feed.rs` | background threads → bounded ingestion → `Feed` with follow-tail |
| 5 · content + live data | `transcript.rs` | streaming markdown chat: tables render live, composer with completion |
| 5 · content + live data | `chat.rs` | `ChatPanel`: measured bubbles, assistant Markdown and a bound composer over a local echo — no network |
| 5 · content + live data | `attachments.rs` | file attachments: terminal drops classified out of pastes into chips, `FilePicker` in a modal |
| 5 · content + live data | `reader.rs` | the document surface: GFM tables, in-flow images, TOC, search |
| 5 · content + live data | `reasoning.rs` | the reasoning controls: `ThinkingFold` streaming (last-wins), `ReasoningSelect` three capability states |
| 5 · content + live data | `voice_mock.rs` | push-to-talk, dB meter, band spectrum, scope — no audio needed |
| 6 · the app shell | `shell.rs` | `PageHost` full pages behind one tab bar + `Drawer` panels from both edges |
| 6 · the app shell | `drawers.rs` | the drawer system alone: modal inspector vs passive nav panel |
| 6 · the app shell | `windows.rs` | movable windows (`Windows`): drag headers, resize from edges and corners, minimize/maximize/close buttons, raise-on-click with keys following, and a `Disclosure` with the animated fold inside one |
| 6 · the app shell | `dashboard/` | the flagship capstone: charts, log tail, sortable table, toasts, modal, pane nav |
| 7 · graphics + 3D | `images.rs` | four mosaic families, dithering, pixel-protocol placement |
| 7 · graphics + 3D | `avatar.rs` | procedural Halo/Hover, observed poses, voice level and cancellable motion (`--features avatar`) |
| 7 · graphics + 3D | `avatar_overlay.rs` | the avatar floating over a busy transcript: faint cells tint the text beneath instead of erasing it — live threshold, glyph mode, `0` for the old behavior (`--features avatar`) |
| 7 · graphics + 3D | `avatar_catalog.rs` (tool) | a headless PNG catalog of the avatar styles in one pose (`--features avatar`) |
| 7 · graphics + 3D | `animation.rs` | animated GIF/APNG played in cells — and video refused by name |
| 7 · graphics + 3D | `bigtext.rs` | text and icons several cells tall: the measured 4x3 legibility floor, the four vocabularies, and the 1:2 cell aspect that makes a "6x6" icon stretched rather than big |
| 7 · graphics + 3D | `effects.rs` | compositor layers wearing cell shaders; transforms, toasts |
| 7 · graphics + 3D | `splash.rs` | the 2-second boot identity, 3D or 2D through one player |
| 7 · graphics + 3D | `viewer3d.rs` | orbit a GLB with textures, animation, measured fps |
| 8 · extensions | `workflow` / `network` | graph auto-layout (layered / force) + `GraphView` |
| 8 · extensions | `mermaid` | the mermaid subset: flowcharts, chaining, `&` groups, flattened subgraphs, sequences, atomic fallback |
| 8 · extensions | `mermaid_doc` | ```mermaid fences rendered INSIDE a markdown document (the `FenceBlock` seam) |
| 8 · extensions | `iso.rs` | `abstracttui-iso`: a Populous-style island — procedural terrain with cliffs, mouse sculpting, walkers on a fixed-timestep `Ticker`, hover highlight, `RenderStats` honesty line |
| 9 · testing + capture | `screenshot.rs` | text/ANSI/SVG stills from a key binding or a headless test |
| 9 · testing + capture | `caps.rs` (tool) | the live terminal-capability report |
| 9 · testing + capture | `capture/` (tool) | the deterministic screenshot pipeline into `docs/captures/` |

Extension examples run with `-p`:
`cargo run --example workflow` (also `network`) and
`cargo run --example mermaid`.

The sections below describe each example in path order: keys,
requirements, and what it should look like.

## hello

The 60-second first contact: a rounded, surface-filled panel with the
wordmark, a reactive counter line bound to a signal — 53 lines
including docs, ONE import line (the prelude). Proves the public API
ergonomics bar from the vision doc (a real app in < 60 lines).

- Keys: any key counts, `q`/Ctrl+C quits.
- Needs: any tty; `-- --theme <id>` themes it.
- Looks like: one calm centered panel, accent title, muted hint line.

## widgets

The widget gallery. Tabs split "interactive" (button — incl. a disabled
one in `text_faint` outside the focus order — text input, selectable
list, and a closable-panels row: click a pane's ✕ and the survivors
re-flex into the freed space) from "visual" (border families with the
focus ring, badge tones, ramped progress, spinner sets, separators)
inside a vertical Scroll.

- Keys: Tab focus, arrows in lists, F2 advances spinners, Ctrl+T theme,
  `q` quit. Mouse hovers/clicks.
- Needs: any tty; guarded when tiny.
- Looks like: §3 of the style guide, rendered — every state visible.

## components

The reference for the shareable-component claim: three reusable
components (clickable `stat_card` with props + `on_click`, `field`
composition wrapper, `toolbar`) composed repeatedly with different props
into a settings screen; live signals flow input → summary as you type;
cards carry `Block::shadow` elevation. The form also hosts the choice
family — a channel `Select` sharing its signal with the radio group, a
theme `Combobox` applying live, a features `MultiSelect` — and a
`Disclosure` fold/unfold card. Heavily commented — this file is
documentation.

- Keys: Tab focus, Enter/space activate, type in inputs, `q` quit.
- Needs: any tty.
- Looks like: a settings page built from three lego bricks, edits
  echoing live into the summary card.

## gallery

The whole design system on one screen: token swatches (grounds, text
tiers, semantics, chart ramp, syntax-on-raised, border pair), every
widget state (badges, action/disabled buttons, input, Select trigger,
multiline TextArea, checkbox + selection pair, progress ramp, spinner
families, focused pane ring), and a content column (2-series line chart,
bar chart, syntax-colored code, a diff-tinted patch, rich markdown). One
keypress restyles the entire board — the theme-switch acceptance surface
and the marketing screenshot. Below ~104 cols the content column bows
out and the board stays composed.

- Keys: `t`/`T` cycle themes, Tab focus, Enter/space activate, space
  advances the spinners when nothing focused consumes it, `q` quit.
- Needs: 104+ cols for all three columns; degrades to two.
- Looks like: a design-system poster that repaints under one key.

## themes

Every registered theme as a card grid (name + nine-token swatch strip on
the ACTIVE ground), arrow-key navigation with scroll, Enter applies via
`set_theme_by_id` — the entire screen restyles through the one theme
signal. A live preview pane (≥ 96 cols) renders a miniature app mock in
the SELECTED theme's own tokens before you apply. The bottom panel shows
measured contrast ratios (text/muted/faint/accent/selection) from
`theme::contrast_ratio`. The top row carries the drop-in `ThemeSwitcher`
chrome: the ☾/☼ menu button (grouped Dark/Light popup, live preview,
type-ahead) and its one-click dark↔light toggle face.

- Keys: arrows move, Enter applies, Tab focuses the switcher (Enter
  opens its menu / flips the toggle), `q` quits.
- Needs: 96+ cols for the preview pane; guarded below 40x10.
- Looks like: a paint-store wall where the swatch card you point at
  becomes a little application.

## grid

`Display::Grid` live: three track recipes (equal fr · fixed+fr ·
percent-framed) over the same children, cycled with `g`; a col_span hero
card; fr largest-remainder tiling visible on resize.

- Keys: `g` cycles recipes, `t` theme, `q` quit.
- Needs: any tty; resize to watch tracks re-tile.
- Looks like: the same cards snapping between three different skeletons.

## panels

The panel-chrome vocabulary on one screen: the five border families
side by side (plain, rounded, double, heavy, dashed — the quiet frame),
title and footer text riding the strokes at left/center/right, the
focus ring and the drop-shadow lift, `Justify` distributing fixed
chips — space-between, space-around, space-evenly, center — inside
dashed rows so the spacing differences read at a glance, and STROKE
ACTIONS: the outer frame's `✎ edit` / `⚙ settings` / `? help` are
clickable runs riding the border itself — click one (or Tab to the
frame, then `←`/`→` + Enter) and the footer reports it.

- Keys: `t` theme, `q` quit, Tab + `←`/`→` + Enter for the stroke actions.
- Needs: any tty; resize to watch the spacing re-distribute.
- Looks like: a design-system page for panels — every frame, stroke
  text station, and spacing rule visible at once.

## splits

Resizable workspace chrome (`SplitPane`): a sessions list beside a
nested notes/log split — two dividers, both draggable with the mouse
(pointer capture keeps the drag alive after the pointer leaves the
strip) and both focusable for keyboard resizing. Positions are
app-owned `Signal<Option<i32>>`s, so they survive theme rebuilds and
would persist across runs in one line; min floors re-clamp on every
drag and resize; Enter collapses the second pane and restores it. The
panes themselves wear the engine's focus rings and click-to-focus.

- Keys: drag a divider · Tab/Shift-Tab (dividers are stops) ·
  ←→↑↓ resize a focused divider (Shift ×5) · Enter collapse/restore ·
  `t` theme · `q` quit.
- Needs: any tty; a mouse for dragging (keyboard resize works
  everywhere).
- Looks like: a three-pane workspace whose boundaries you move; the
  footer counts the sessions pane's width live as you drag.

## activate

Selection vs activation, side by side — the smallest program that shows
the engine's row-widget vocabulary AND the double-click convention. A
`List` (the timing-free picker gesture: a click on the already-selected
row activates and applies the theme) next to a `Table` (a browsing
surface: only a true double-click — or Enter/Space — opens a row; a slow
re-click only re-selects). One status line narrates every event, so the
difference between "the highlight moved" and "the user committed" is
visible per keystroke and per click.

- Keys: Tab pane · arrows select · Enter/Space activate · mouse: click,
  click-on-selected (list), double-click (table) · `q` quit.
- Needs: any tty; a mouse to feel the click gestures.
- Looks like: two panes answering the same gestures differently, with a
  caption explaining each answer as it happens.

## presence_board

The chat-sidebar pattern: styled agent rows inside a bordered panel,
double-click the body to open a DM, click the trailing × (or `×N` unread
badge) for moderation — separate hit targets with engine-owned column
widths (no manual `m.pos.x - rect.x` math). An action log at the bottom
records every DM and moderation click so you can verify the gestures.

- Keys: click body selects · double-click body opens DM · click × moderates
  · wheel scrolls when the list overflows · `q` quit.
- Needs: any tty; a mouse to exercise body vs accessory clicks.
- Run: `cargo run --example presence_board`
- Looks like: a rounded "agents" block with accent-colored names, unread
  counts on the accessory column, and a two-line action log.

## interaction_affordances

Hover feedback, removable rows, live filtering, and scroll boundaries in
one panel: a filter field, a button, and a list of removable channels
inside an outer `Scroll`. Hover a row and it takes accent ink; slide onto
its `✕` and the row stays lit while the glyph goes red and bold. Click
the `✕` to remove the row (`List::on_remove` — selection and scroll
position both survive). Tab to the filter and type: the list narrows on
every keystroke, and the example maps the filtered index back to its
backing data before removing, which is the rule any filtered list needs.

Scroll the list to an edge and keep wheeling — the event bubbles to the
outer `Scroll`, which moves the notes panel below the list into view
(footer shows `oy > 0`). The list has a fixed height on purpose: a
`Scroll` whose only child grows can never move, because the content
solves to exactly the viewport.

Motion with no button held is not reported by default, so this app opts
in with `RunConfig::hover_ink` via `App::run_with` — the one line any
hover-reactive app needs.

- Keys: Tab focus the filter · type to narrow · click `✕` to remove a
  row · wheel at list edge bubbles to outer scroll · `q` quit (when the
  filter is not focused).
- Needs: any tty; a mouse strongly recommended.
- Run: `cargo run --example interaction_affordances`
- Looks like: a "channels" block with a filter row, a scrollable list of
  removable channels, a notes panel below it, and a footer showing the
  match count and outer scroll offset.

## scrollbar

Four panes over the same 200 rows — two `Scroll`s, a `List` and a
`Table` — so the one strip every scrolling widget shares can be grabbed
and compared side by side. Press a thumb and NOTHING moves: the press
takes hold, and the drag that follows tracks the pointer row for row,
including after the pointer leaves the strip. Press bare track and the
thumb teleports under the cursor. Press the `Table`'s strip and the row
beside it keeps its selection (footer shows the selected row).

`w` cycles the second pane's gutter through `Scroll::scrollbar_width`
(1..=4) — the strip is a reserved column, so the cells come out of the
content and the text re-wraps as it widens. The pane keeps its position
across the rebuild because its offset signal lives outside it.

Hover ink on the strip needs motion reporting, so this app opts in with
`RunConfig::hover_ink` like `interaction_affordances` does.

- Keys: drag the bars · `w` cycle gutter width · wheel/arrows scroll ·
  `q` quit.
- Needs: any tty; a mouse is the point.
- Run: `cargo run --example scrollbar`
- Looks like: a 2×2 of bordered panes, each with a heavy `█` thumb on a
  `▏` rail at its right edge, over a footer of live offsets.

## prompt_line

A one-line prompt with a host-drawn `❯` leader: `cargo run --example
prompt_line`. The top prompt is a default `TextArea`: no frame, and the
caret sits right after the leader. The bottom prompt opts into the
`▐ … ▌` side strokes with `strokes(true)` for comparison. `Enter` shows what you
sent on the status line.

- Keys: type to edit · `Enter` sends · `Tab` / `Shift+Tab` switches
  prompt · `Ctrl+C` quits.
- Needs: any tty.

## modal_backdrop

A `Modal` you can actually see over a busy page: `cargo run --example
modal_backdrop`. The panel is solid (`surface_raised`) and the page
behind it is dimmed and veiled by the theme's `overlay` scrim, text kept
in place.

- Keys: `m` the workspace picker (`↑`/`↓`, `Enter`, `n` stacks a second
  modal, `Esc`) · `c` a `ChoicePrompt` · `s` scrim on/off for the next
  modal · `t` next theme · `q` quit. A click outside closes the top modal.
- Needs: any tty.

## toasts

The toast family: the four typed faces (`Toast::info`/`ok`/`warn`/
`error` — `▌` tone bar, glyph, semantic ink, per-tone durations so calm
news leaves sooner and failures stay readable), the original neutral
chip, long messages word-wrapping onto continuation rows, and the
top-right stack — fire a burst and watch simultaneous chips rest one
under another, then close rank as each departs.

- Keys: `i`/`s`/`w`/`e` fire one tone · `b` a burst of three · `l` a
  long wrapped error · `n` the neutral chip · `t` theme · `q` quit.
- Needs: any tty.
- Looks like: notification chips sliding into a tidy top-right stack,
  each wearing its tone's color and glyph.

## pane_focus

The selected panel, highlighted by the engine: four panes whose ring —
`border_focus` ink AND a Rounded→Heavy weight change — follows the
keyboard through `Block::focus_within_signal`, the tree's
`:focus-within`. No per-pane `dyn_view`, no remount, no focus
bookkeeping; the settings pane holds three focusables under one steady
ring (the case the inner-widget `focus_signal` recipe cannot express).
Every pane is click-to-focus (`Block::click_to_focus`): a press
anywhere in a pane — dead space included — selects it, landing on the
widget you last used there (`focus_memory`). Alt+arrows jump panes by
geometry; the footer names the selected pane from the same signals.

- Keys: click a pane · Tab/Shift-Tab cycle · Alt+←→↑↓ jump panes ·
  `t` theme · `q` quit.
- Needs: any tty.
- Looks like: exactly one pane at a time wearing a heavy, accent-inked
  frame, switching instantly as focus moves — even between widgets
  inside the same pane, where it holds still.

## tree

The virtualized hierarchy (`Tree`): a file-explorer-shaped project
outline whose directories are branches — `target/` loads its children
lazily on first expand — and whose files open into a preview pane on
Enter. Fold and selection are keyed state in `TreeState`, so a data
rebuild keeps your place, and the flatten stays one screenful of work
at ten thousand nodes. The gesture contract is pinned: folding never
opens, opening never folds.

- Keys: ↑↓ browse · → expand / first child · ← collapse / parent ·
  Enter/Space fold a folder · Enter opens a file · Tab switch pane ·
  `t` theme · `q` quit.
- Needs: any tty.
- Looks like: the left pane is a working file explorer with `▸/▾`
  folds; the right pane shows whatever file you opened last.

## links

Clickable hyperlinks, end to end: a short document whose links are
real — where the terminal speaks OSC-8 they are native hyperlinks
(Ctrl/Cmd-click per your terminal), and on EVERY terminal a plain
click fires `on_link` with the URI, which this demo answers with a
toast. Hovering a link previews its URI in the footer, truthfully even
when content wheel-scrolls under a stationary pointer. `file:` and
`app://`-style references ride the same seam — the engine treats URIs
as opaque strings and activation policy stays with the app.

- Keys: click a link · hover for the URI preview · `t` theme ·
  `q` quit.
- Needs: any tty; OSC-8-capable terminal for native hyperlinks
  (activation via click works regardless).
- Looks like: a reader page with underlined links; clicking one pops a
  toast naming exactly what the app was handed.

## menu

Right-click context menus, end to end: a file list where a
secondary-button press on a row (`List::on_context_menu`) reports
screen-space geometry and the app opens a `ContextMenu` at the pointer
— an owned popup with stable action keys, viewport clamping/flipping,
and Escape/outside-press dismissal that never acts on what is below.
Shift+F10 opens the same menu for the selected row. Actions mutate the
list (rename, duplicate, delete) so each commit is visible; Delete is
disabled on the protected row and renders faint.

- Keys: right-click a row · Shift+F10 · ↑↓ Enter inside the menu ·
  Escape dismiss · `q` quit.
- Needs: any tty with mouse reporting for right-click; the keyboard
  path works everywhere.
- Looks like: a project-files panel; right-clicking a row drops a
  compact action menu at the pointer, and the status line plus a toast
  name what was committed.

## palette

Every command one keystroke away: the app registers its commands on
`app.actions()` (name, optional chord, closure) and `CommandPalette` lists
them. Type a few letters (`tln` finds "View: Toggle line numbers"), and
Enter closes the palette and runs the command on the checklist behind it.

- Keys: Ctrl+P open · type to filter · ↑↓ Home End or the pointer move the
  bar · Enter or click run · Escape or an outside press close · Ctrl+Q quit.
- Needs: any tty; the pointer is optional.
- Looks like: a bordered panel in the upper middle of the screen, a search
  field on top, chords down the right edge, matched letters picked out in
  the theme's accent.

## decide

The decision gate (`ChoicePrompt`): three flavors of "block the flow on
a question", each behind a key — a destructive confirmation with
per-option shortcut letters and a danger-tinted option, a multi-pick
with a scrollable body (the 72-col body-width case), and a chained
sequence (`ChoiceSequence`). Must-choose mode refuses Esc visibly.

- Keys: `1`/`2`/`3` open the gates · arrows/digits/letters move or
  jump · Space toggles (multi) · Enter commits · Esc cancels/retreats ·
  `q` quit.
- Needs: any tty.
- Looks like: a focus-trapped question card over a dimmed app, options
  answering single keys.

## drawer_dock

The right-edge drawer rail (`DrawerDock`): a transcript-shaped surface
with Assistant / Files / Desk docked behind always-visible vertical
tabs. Click a tab to dock its panel open (content reflows around it);
click the active tab or the panel's ✕ to collapse to the bare rail.
The Desk tab carries a reactive badge dot that its own drawer consumes
on open — the durable-state recipe (signals outside the builders).

- Keys: `1`/`2`/`3` open drawers · `0` collapse · `q` quit — the keys
  write the same `open` signal the tabs do.
- Needs: any tty; mouse for the tabs and ✕.
- Looks like: the web team-page drawer rail, in cells.
- Run: `cargo run --example drawer_dock`

## feed

Live background data done the sanctioned way: a worker thread produces
bursty synthetic log events into `bounded_source` (capacity, overflow
policy, honest drop counters), rendered by `Feed` (keyed rich items,
windowed paint) inside `Scroll` with the engine's follow-tail. A whole
burst arrives as ONE repaint; the quiet gaps are byte-for-byte idle;
the status line counts dropped events honestly; events/sec samples
through `reactive::interval`. Drag-select is enabled throughout — drag
paints the highlight, releasing (or `c`) copies via OSC 52.

- Keys: space pauses/resumes the producer · `f` jumps to the tail ·
  wheel/arrows scroll · drag selects, `c` copies · `q` or Ctrl+C quits.
- Needs: any tty.
- Looks like: a log pane filling in bursts, pinned to the tail until
  you scroll up, with a drop counter that never lies.

## transcript

The streaming-conversation proof: scripted turns stream in token by
token through `Feed` + `md::DocStreamSession` — closed blocks freeze,
only the open region re-typesets, code fences tint from their opening
line, and the fourth answer streams a markdown TABLE that renders as
a table live (growing a row per line) plus task-list checkboxes and
strikethrough — while follow-tail breaks on scroll-up and re-pins at
the bottom; an `s` stress toggle rebuilds with 10,000 history items to
prove windowed drawing. The bottom composer is a `TextArea` (grows
1..4 rows, Enter sends, Alt+Enter newline, ↑↓ history at the buffer
edges) with `/` command + `@` mention completion in an anchored
dropdown at the caret.

- Keys (composer focused, its keys win while typing): Enter send ·
  Alt+Enter newline (Shift+Enter on kitty) · ↑↓ caret then history ·
  `/help` `/theme` `/clear` `/quit` · Ctrl+C quit. Tab off the
  composer for `f` re-follow, space pause, `s` stress, `q`.
- Needs: any tty.
- Looks like: a chat client answering itself — markdown typesetting
  live under a composer that completes your commands.

## chat

The host-owned conversation surface: `ChatPanel` lays out measured,
width-aware bubbles (assistant replies typeset as Markdown), scrolls to
the latest message, and binds a multiline composer to a draft signal.
The example's "host" echoes each message locally, so it needs no
framework package, model or network.

- Keys: Enter send · Ctrl+J newline · Ctrl+Q quit.
- Needs: any tty.
- Looks like: a messaging pane that answers by quoting you.

## attachments

File attachments in a composer, both doors. Terminals have no drop
protocol — dropping a file PASTES its path, quoted differently per
terminal — so the composer's `on_paste` hook runs
`input::paste::classify` on every paste: recognized drops become
attachment chips (a real client would fs-check and offer an undo
here — the classifier itself does no I/O), everything else inserts as
ordinary text. Ctrl+O opens the second door: a `FilePicker` in a
`Modal` — breadcrumb, type-to-filter, multi-select with Space, size
column. Enter "sends" (status line) and clears the chips.

- Keys: drop or paste a path · Ctrl+O picker (type filters, Space
  marks, Enter picks, Backspace parent, Esc closes) · Enter send ·
  Ctrl+C quit.
- Needs: any tty; a terminal to drag files onto to feel the classifier.
- Looks like: a chat composer where dropped files land as chips above
  the text, never as pasted paths.

## reader

The mdpad-class markdown reader: loads a `.md` file from the first
argument or an embedded sample exercising the whole doc vocabulary —
GFM tables with alignment + per-cell ellipsis, in-flow mosaic images
decoded LAZILY on first view including a generated PNG and an
honestly-missing one, heading anchors + intra-doc links, and
find-in-document with a highlight overlay, live match count and
next/previous hopping. The TOC panel is a `List` over
`MarkdownView::outline_rows`; jumps scroll via anchor rows from the
same typeset fold that draws — position and pixels cannot drift.

- Keys: `/` search (type, Enter jumps + keeps the query, Esc clears) ·
  `n`/`N` next/previous match · `t` TOC (Enter jumps) · arrows/PgUp/
  PgDn/Home/End + wheel scroll · Ctrl+T theme · `q` quit.
- Needs: any tty. `cargo run --example reader -- README.md` reads a
  real file.
- Looks like: a document you can actually read — tables aligned,
  pictures in the flow, search hits glowing in selection tones.

## reasoning

The reasoning-controls proof (app-kits/1250): one fake chat turn whose
`ThinkingFold` streams reasoning fragments — folded by default, a dot
indicator advancing PER FRAGMENT (no timer: pause the stream and it
freezes), markdown fences/tables tinting live in the capped body —
then receives the trailing COMPLETE aggregate and visibly recomposes
(last wins). The footer `ReasoningSelect` cycles three fake models:
capable (auto/none + its three declared levels only), non-reasoning
(locked, refuses to open, why-line on the trigger) and
capability-unknown (locked-to-none behind a "set anyway" override
that unlocks the full ladder). Each swap REMOUNTS the control with
fresh facts — the documented reset recipe — and the wire line shows
the APP writing the `thinking` key from `on_change` (the engine mints
no wire vocabulary). The footer-right label renders
`reasoning_label`/`reasoning_label_glyph`, the parity grammar.

- Keys: `m` cycle model · `p` replay the turn · Tab focus ·
  Enter/click open the picker, toggle the fold · Ctrl+C quit.
- Needs: any tty.
- Looks like: an agent turn thinking out loud behind a muted fold,
  with the effort picker and its `r: <value>` footer grammar below.

## voice_mock

The whole voice-app surface, zero external anything: Space is
push-to-talk through the key-state service — HOLD-to-talk where kitty
release events are live, PRESS-to-toggle on legacy wires, with the
footer printing the truthful gesture label and the key-state fidelity
(`Full`/`Degraded`).
While "talking", a 30 ms timer synthesizes a deterministic sine+noise
envelope through `bounded_source` into a dB `Meter` (instant attack,
timed decay, peak hold), an 8-band spectrum, and a rolling `AudioScope`
waveform; a fake transcription appends words into a `Feed`. Release (or
toggle off, or focus loss — the mic-privacy rule) stops the synth, the
meters decay to their fixpoint, and the app parks fully idle.

- Keys: Space talk (hold or toggle per fidelity) · `c` clear transcript
  · `q`/Ctrl+C quit.
- Needs: any tty; a kitty-protocol terminal shows Hold mode, everything
  else shows the labeled Latch mode.
- Looks like: a broadcast level meter breathing under your spacebar,
  words landing in the transcript while you "speak".

## shell

The app shell (co-owned: page host + drawers). A global `PageHost`
hosts three full pages — a dashboard-ish overview with status chips
and a live tab badge, a scrolling markdown reader, a settings form —
behind one themed tab bar. Durable page state lives in app-owned
signals (type into Settings, switch away, come back: the draft
survives the remount); the badge follows the alert count without
remounting anything. `Drawer` panels slide over this same shell from
both edges on demand.

- Keys: Ctrl+PgUp/PgDn or click pages, 1-3 jump, `i` inspector drawer,
  `g` nav drawer, Tab focus, `n` raise an alert (watch the Overview
  badge), wheel/PgUp/PgDn scroll the Reader page, Ctrl+T cycles all
  themes, the footer's ☾/☼ `ThemeSwitcher` opens the grouped theme
  menu (upward — the anchor is the bottom row), `q` quit.
- Needs: any tty; `-- --theme <id>` themes it.
- Looks like: one calm shell — a tab bar with an underline strip and
  a count badge over one full page at a time, with drawers sliding
  over it from both edges on demand.

## drawers

The drawer system in isolation. A right MODAL inspector (scrim, focus
trap, Esc/✕ close, outside press dismisses) hosting a full scrollable
Feed page, and a left PASSIVE nav panel — glanceable: the app keeps
the keyboard until you click into it. Both keep their page state
across close/reopen because it lives in app-owned signals outside the
builders (the Tabs rule); `n` appends feed lines that keep arriving
while the inspector is open.

- Keys: `i` inspector · `g` nav · `n` add a feed line · Ctrl+T theme ·
  `q` quit.
- Needs: any tty; `-- --theme <id>` themes it.
- Looks like: a live page dimming under an opaque right panel sliding
  in; the left panel floats over it undimmed, keys staying with the
  page until clicked.

## windows

Movable windows over a live page: an event feed streaming inside a
`Scroll`, a notes form (two inputs and a checkbox whose state survives
minimize), and a health monitor holding a `Disclosure` with the
animated fold (`motion(160ms)`). Drag any header to move its window —
the drag follows the pointer outside the frame; drag a side stroke,
the bottom row or a corner to resize (the grabbed edge moves, the far
edge stays pinned, 12×2 floor); click anywhere to raise, and the
keyboard follows the raise. Header buttons: minimize `─` collapses to
the bar, maximize `□` fills the viewport (`❐` restores — or drag the
header to restore under the cursor), close `✕` fires `on_close` once.
Content taller than its window clips at the frame, never crushes.

- Keys: drag headers/edges · double-click a title to maximize/restore ·
  click to raise · `n` reopen notes · `t` theme · `q` quit.
- Needs: any tty; a mouse for dragging and the header buttons.

## dashboard

The flagship. Header bar (mark + UTC clock + theme name + top-right
`ThemeSwitcher`), nav sidebar
(List), braille rx/tx line chart with legend riding a `TimeSeriesState`
history ring + relative time axis ("-15s … now"), load cluster
(ramped Progress + Sparkline histories), live event log tail (level-coherent,
ellipsis-clipped), sortable sessions Table, toasts, focus-trapped help
modal, optional spinning 3D mark panel. Startup degradations arrive as
staggered auto-dismissing toasts (REACT's reactive notices bridge);
`caps:` summary lines stay off the glass. Deterministic sin/hash data
walks — no rand, no wall entropy.

- Keys: Tab focus, Alt+arrows pane-hop (spatial nav by geometry), arrows
  select rows, `s` sort, `n` toast, `b` 3D mark (truecolor only), `?`
  help, Ctrl+T cycle themes, the header's top-right ☾/☼ `ThemeSwitcher`
  opens the grouped theme menu, `q` quit.
- Needs: 80x24 minimum (guarded below 40x10), gorgeous at 120x35;
  truecolor for the 3D mark. Flags: `--theme <id>`,
  `--fixed-clock <secs>` (capture determinism), `--caps`.
- Looks like: a shipped ops product — elevated panels on a quiet ground,
  one accent doing the work, data moving only where data lives.

## images

One image, four mosaic families side by side (halfblock 1x2 / quadrant
2x2 / sextant 2x3 / braille 2x4) with aspect-correct fitting; `d`
toggles a 16-color median-cut + Floyd–Steinberg pre-dither, `p` places
the image through the pixel-protocol ladder with the chosen channel
named (kitty/iterm2/sixel/mosaic — degradation visible, never silent).
Takes a PNG/JPEG path or generates a procedural test card.

- Keys: `d` dither, `p` protocol placement, `t` theme, `q` quit.
  `--caps` prints the capability report.
- Needs: any tty; pixel protocols where the terminal offers one.
- Looks like: the same picture four ways, sharpening left to right.

## avatar

The procedural activity avatar behind the default-off `avatar` feature:
`cargo run --features avatar --example avatar`. The host drives pose,
audio level, visibility and motion; the widget only presents them.

- Keys: `1`–`7` pose · `s` style · space animation · `+`/`-` level ·
  `h` visibility · `q` quit.
- Needs: any tty; the `avatar` feature.
- Looks like: a shaded Halo or Hover figure breathing, listening or
  speaking in terminal cells.

`avatar_overlay` floats the avatar over a busy transcript on its own
overlay layer: `cargo run --features avatar --example avatar_overlay`.
Arrows move it; `[`/`]` change the tint threshold (`0` = the 0.8 behavior,
where every touched cell erases its text; `5` = the default); `g` cycles
the glyph mode, `b` the opaque card, `p` the pose, `s` the design.

`avatar_catalog` is the headless companion: `cargo run --features avatar
--example avatar_catalog -- /tmp/avatars.png error` renders every style in
one pose through the real cell renderer and writes a PNG — no tty needed.

## animation

A moving picture in the cell grid: decode an animated GIF or an APNG and
play it with `widgets::AnimatedImage` — space pauses, `r` restarts, `f`
cycles the mosaic family under the picture. Without an argument it plays
a generated hue-sweep clip, so the example runs with no assets.

Point it at a video file (`.mp4`, `.mov`, `.avi`) to see the other half
of the design: the engine decodes no video codecs, so the file is
recognized, named, and refused with the `ffmpeg` line that converts it
into an animation it can play.

- Keys: `space` play/pause, `r` restart, `f` family, `s` fit, `t` theme,
  `q` quit. `--caps` prints the capability report.
- Needs: any tty. Playback costs one timer per frame and nothing between
  frames; a paused or finished clip costs nothing at all.
- Looks like: motion that reads at cell resolution, with the cost stated
  in the footer.

## effects

Compositor-level: overlay layers via `app.overlays()` wearing RENDER's
cell shaders — a gradient headline (static ink, no shader), a Shimmer line, a Dissolve-in panel, a HueDrift-breathing
accent card — plus layer ColorTransforms and REACT's Toast. One
`reactive::after` loop advances shader clocks at 30 fps.

- Keys: `d` replays the dissolve, `m` cycles dim/grayscale/tint, `n`
  toast, `p` pauses the clock (app goes fully idle), `q` quit.
- Needs: truecolor recommended (shaders quantize below).
- Looks like: motion with restraint — three shader accents on a still UI.

## splash

Plays the 2-second identity sequence from `docs/design/theme-identity.md`
§2 through the real splash player — wall-clock pacing with frame drop,
per-frame skip checks, hard 2.5 s cutoff, tty/env gates
(`boot::should_splash`). Default AUTO picks the three-planes 3D "A" on
truecolor terminals and the pure-cell 2D fallback (with its own particle
field) elsewhere; both read the same `boot::identity` constants (the
drift test pins the shared beats). The brand sign-off surface.

- Keys: any key or mouse click skips (fast fade).
- Needs: any tty; truecolor for the 3D source. Force with
  `--3d`/`--2d`; `ABSTRACTTUI_NO_SPLASH=1`, `TERM=dumb`, `NO_COLOR`
  auto-skip. `-- --theme <id>` grounds it.
- Looks like: three planes flying into an A, a spark burst on the
  alignment beat, the wordmark tracking open — gone in two seconds.

## viewer3d

`cargo run --example viewer3d -- model.glb` (defaults to the workspace
test assets — helmet, x-wing — with friendly instructions when absent).
Titled chrome shows filename + triangle count; the status row carries a
MEASURED fps (painted frames over a 1 s window). Degradations surface in
a reactive warn-ink footer line (notices bridge); `caps:` lines stay off
the glass.

- Keys: drag orbits, wheel zooms, space toggles spin, `1-4` mosaic
  modes, `l/L` light azimuth, `r` reset, `t` theme, `q` quit. `--caps`.
- Needs: a GLB with embedded buffers; truecolor recommended.
- Looks like: a lit, textured model turning inside themed chrome.

## workflow and network

The graph-family examples, run with
`cargo run --example workflow` (or `network`).
`workflow` lays a pipeline DAG through the LAYERED pass — status
tints, badge counts, a dotted async edge, and a deliberate retry cycle
so the broken-edge honesty marker is on screen. `network` runs cyclic
concept data through the FORCE pass — seeded placement (same seed,
same picture), hover tooltips, pan across an oversized canvas.

- Keys: Tab focuses the graph · arrows pan · Enter selects, arrows
  then walk nodes, Escape returns to pan · hover for tooltips · `q`.
- Needs: any tty.
- Looks like: node cards joined by sub-cell strokes, laid out for you.

## mermaid

The mermaid-subset renderer over embedded samples or a `.mmd` file:
`cargo run --example mermaid [-- file.mmd]`.
Nine samples show the honest range — flowcharts in both directions,
edge chaining with infix labels, `&` groups across the shape
vocabulary, a `subgraph` flattening with its notice on screen,
sequence diagrams with `alt`/`else` frames and activation bars, and a
gantt chart falling back ATOMICALLY (verbatim code fence + named
reason + mermaid.live link).

- Keys: Left/Right (or h/l) switch samples · Tab focuses the diagram
  (arrows pan, Enter selects flowchart nodes) · `q` quit.
- Needs: any tty.
- Looks like: real diagrams in the terminal, the labeled downgrades
  said out loud, and an honest refusal when the dialect is out of
  subset.

## mermaid_doc

Diagrams INSIDE a document:
`cargo run --example mermaid_doc [-- NOTES.md]`.
A markdown page whose ```mermaid fences render as diagrams in place —
one widget, one scroll offset, one search index — with a ```rust fence
left as code and an out-of-subset diagram falling back in place, so the
whole contract is visible on one screen. The integration is one call:
`MarkdownView::new(doc).fence_block(Rc::new(MermaidFence::new()))`.

- Keys: ↑/↓ (or j/k) scroll · PgUp/PgDn page · g/G ends · `t` theme ·
  `q` quit.
- Needs: any tty.
- Looks like: a README that draws its own diagrams.

## iso

The `abstracttui-iso` sandbox: `cargo run --example iso`.
A procedurally generated island — water, beaches, grass terraces, a
rock summit — rendered through the isometric extension with cliff
skirts so elevation steps read as solid walls, 3x supersampled
(`IsoView::supersample`) so edges come out antialiased in any
terminal. All art is painted in code (no asset files). Walkers wander on a fixed-timestep `Ticker`,
the hovered tile lights up (a plain highlight sprite), and the status
bar carries the `RenderStats` honesty line (`missing 0` = every
referenced kind had atlas art).

- Keys: LMB raise · RMB lower (drag sculpts) · wheel/arrows scroll ·
  `1`-`4` mosaic density · `r` new island · `q` quit.
- Flags: `--software-pointer` (cell cursor + hover highlights on
  conventional terminals), `--caps`.
- Needs: any tty.
- Looks like: Populous in your terminal.

## screenshot

The capture recipe, live: a themed panel with `s` bound to
`app::request_screenshot` — each press writes the LAST PRESENTED frame
as `screenshot-demo.{txt,ansi,svg}` under the system temp dir (`cat`
the `.ansi` to replay it; the `.svg` renders on GitHub). Deliberately
no engine-default hotkey — this binding is the documented recipe.
Without a tty it drives the same scene headlessly through
`Driver` + `CaptureTerm`, captures from BOTH truth surfaces (composed
frame and VT-modeled bytes), asserts they agree, writes the same three
artifacts, and exits 0 — the test-artifact recipe in miniature.

- Keys: `s` capture · `q`/Ctrl+C quit.
- Needs: nothing — with a tty it is interactive, without one it
  exports and exits 0 (CI-safe).
- Looks like: a calm panel that names the three files it just wrote.

## caps (tool)

The live terminal-capability report: what the two-pass detection found
on THIS terminal (colors, kitty keyboard, graphics protocols, OSC 52,
pixel geometry), with probe upgrades appearing live — watch the
"images via" line settle on the channel the image ladder will pick.
Headless it prints the environment-detected set and exits 0. The first
stop when images or Shift+Enter behave unexpectedly (see
docs/graphics-and-3d.md § "Verifying image support on your terminal").

- Keys: `q` quits.
- Needs: nothing; most useful on the terminal you are curious about.
- Looks like: a two-column capability table that fills itself in.

## capture (tool)

The deterministic screenshot pipeline: runs the built examples under a
real pty at fixed sizes/themes, interprets the bytes with the testing
rig's `VtScreen`, and dumps plain + styled text renders — and a
rendered `.svg` per shot (`VtScreen::screenshot().to_svg()`) — into
`docs/captures/` — plus `themes-table.md` (every theme's token hex from
the registry), in-process splash stills (2D/3D at the burst and settled
beats), and in-process APP stills driven headlessly through
`Driver` + `CaptureTerm` (streaming transcript with the completion
dropdown open, an open Select popup, a diff-tinted `CodeView`, a feed
with follow-tail broken, a doc-vocabulary reader table) — those five
are clockless and byte-deterministic. The docs embed these as
fenced "screenshots".

- Run: `cargo build --examples && cargo run --example capture`
  (`-- themes|splash|shots|apps` for one family).
- Needs: unix `script(1)` for the pty shots; nothing for the rest.

## common/ (helpers)

Shared helpers for the demos (small-terminal guard, key legend) — not
a runnable target.
