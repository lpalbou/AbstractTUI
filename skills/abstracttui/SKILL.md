---
name: abstracttui
description: Build terminal interfaces with the abstracttui Rust library. Use for reactive widgets, application shells, Markdown and chat panels, keyboard and mouse controls, or terminal rendering.
license: MIT
metadata:
  package-version: "0.14.0"
---

# Use AbstractTUI

AbstractTUI is a Rust terminal UI library. It renders components and dispatches
input; your application owns transport, inference, permissions and persistence.
Chat widgets do not make network calls or load models.

## Workflow

1. Add `abstracttui = "0.14"` to your Cargo dependencies. Use `abstracttui::prelude::*`.
2. Create `App::new(Size::new(width, height))`, then `app.mount(move |cx| { ... })?`.
3. Allocate persistent state with `cx.signal(value)` outside reactive child rebuilds.
   Read signals inside `Element::dyn_child` to rebuild only their dependent region.
4. Build widgets with `.view(cx)`. A layout column or row owns sizing; grow only the
   content region that should consume remaining space.
5. Call `app.run()` in an interactive terminal. Use `term::have_tty()` when a command
   should print an explanation and exit in a noninteractive environment.
6. Keep blocking work off the UI thread. Post completion through a captured
   `reactive::wake_handle()`; never access UI signals directly from worker threads.

## Choose components

- `TextInput`: single-line editor; `TextArea`: multiline editor. `.inset(1, 1)`
  gives a cell of space inside the side strokes without moving the outer frame.
  A `TextArea` draws no side strokes by default (the caret sits in the first
  column, right after a host-drawn leader such as `❯ `); `.strokes(true)` adds the
  `▐ … ▌` frame. `TextInput` always draws its strokes.
- `List`: selectable items with keyboard and mouse-wheel navigation.
- `Tree`: keyed, virtualized hierarchy with lazy children (`TreeNode::lazy`); fold
  and selection live in `TreeState` so rebuilds keep the user's place. Enter/Space
  toggle a branch; Enter activates a leaf (`on_activate`).
- `SplitPane`: resizable docked splits (`vertical`/`horizontal`); bind
  `.position(Signal<Option<i32>>)` to own and persist the boundary (None = half).
- `Block`: the pane primitive — `.focus_within_signal(sig)` + `.focused_border(kind)`
  give the engine-maintained selected-pane ring, `.click_to_focus()` makes a press
  anywhere in the pane select it. `.title_action(label, id)` / `.footer_action(label, id)`
  put clickable runs on the border strokes themselves (delivered to `.on_action`;
  add `.focusable()` for keyboard reach); `.shadow(t.shadow_ground)` lifts a card.
- `StatusBar`: one-row header or footer with left/center/right slots;
  `BarItem::action(id)` items are clickable and keyboard-reachable.
- `app::ContextMenu`: right-click menu — `ContextMenu::new(items).open(cx, screen_pos)`;
  bordered box on raised chrome, highlight follows the pointer on real terminals.
- `app::CommandPalette`: `CommandPalette::new(&actions).open(cx)` — fuzzy-filtered,
  keyboard-first palette over the `Actions` registry, chords right-aligned.
- `app::Toast`: fire-and-forget notices (`Toast::info/ok/warn/error`), stacked
  top-right, semantic inks, long messages wrap at `Toast::WRAP_CAP` (44) columns.
- `app::Windows`: movable windows over the page — `Windows::new(cx, &overlays)`
  once, then `Window::new("title").at(rect).content(|cx| view).open(&windows, cx)`.
  Headers drag, frames resize from edges/corners (12×2 floor), buttons
  minimize/maximize/close, a title double-click toggles maximize/restore,
  clicks raise and keys follow the raise; drive it
  programmatically through `WindowHandle`. Content taller than the window
  clips at the frame — put a `Scroll` in the body when it should scroll.
- Pointer feedback: on OSC 22 terminals (kitty, WezTerm, Ghostty, foot) the
  real mouse pointer adapts automatically — hand over clickables (roles,
  action spans, links), I-beam over `Input`/`TextArea`, grab/resize arrows
  on window chrome and `SplitPane` dividers. Other terminals cannot change
  the pointer image; `app::set_software_pointer(true)` (OPT-IN, default
  off — expose as a `--software-pointer` flag) has the engine patch the
  cell under the pointer instead (reversed `↔ ↕ ↘ ↙` arrows on grips, `+`
  on drag surfaces, reverse video on clickables; nothing over plain
  content). Zero annotation for widgets with semantics; custom chrome
  declares `Element::pointer(PointerShape::…)` or
  `.pointer_region(|p, rect| …)` (return `None` to fall through). The
  shape held at a press stays locked until release.
- `Disclosure`: the fold/unfold card; `.motion(Duration)` eases the body open
  and shut (intent stays instant; `Duration::ZERO` = the snap path).
- Theming: 31 audited built-in themes; expose a `--theme <id>` flag and call
  `set_theme_by_id(&id)` (never an environment variable), or mount the drop-in
  `ThemeSwitcher`. Gradient headlines: `BigTextStyle::ink_gradient(&GradientSpec)`.
- `MarkdownView`: document reader. Constrain its layout when it is an introduction
  above another growing region. `.on_link(|uri| ...)` fires on a clicked link on
  every terminal (OSC-8 native hyperlinks are emitted where supported); the same
  builder exists on `RichTextView` and `Feed`.
- `Feed`: measured, virtualized transcript blocks with follow-tail behavior.
- `ChatTranscript`: role-labelled message bubbles, Markdown and scrolling when
  the host provides its own composer.
- `ChatPanel`: transcript plus bound multiline composer and Send button.
- `FramePlayer`: dependency-free presentation of live `Signal<Arc<Bitmap>>` RGBA frames.
  The producer owns generation and timing; hidden views do not subscribe to frames.
- `Avatar`: opt-in convenience widget through Cargo feature `avatar`, using the
  independent AbstractAvatar catalog. The host supplies pose, amplitude and visibility.

## Host-owned chat

Inside the mount callback:

```rust
let messages = cx.signal(vec![ChatMessage::assistant("How can I help?")]);
let draft = cx.signal(String::new());
let panel = ChatPanel::new(draft, move || messages.get(), move |question| {
    messages.update(|m| m.push(ChatMessage::user(question)));
    draft.set(String::new()); // Clear only after the host accepts the message.
})
.assistant_label("Helper")
.placeholder("Ask a question…")
.view(cx);
```

The host appends the assistant reply when its own backend completes. For an async
request, bind `.busy(move || busy.get())`; this prevents duplicate sends while
allowing preparation of the next draft. Requests, cancellation, retry, history,
authentication and persistence remain host responsibilities. Keep distinct
conversations in distinct host state. `ChatMessage::author` and `.meta` accept
labels from the host; the widget does not invent timestamps.

For `@` mentions, give `ChatPanel::mentions(...)` the host's
`MentionCandidate` list and read `.on_send(|value| ...)`: `value.text` spells
each chip `@name` and `value.mentions` lists the picks in text order with their
`index`. Only a pick from the popup is a mention; never parse `@` out of the
text yourself. Name who answered a row with `ChatMessage::authored_by(ChatAuthor)`
mapped from the gateway turn's `author`; a struct literal of `ChatMessage` must
set `authored_by: None`. Hosts with their own composer use `Completion::mentions`,
`TextAreaState::submission()` and `widgets::history_notice(&names)` for the
"will read this conversation's history" sentence.

Run `cargo run --example chat` for a complete local echo application with no
framework packages or network. Use `cargo run --example hello` for the basic shell.

## Logical source selection

Use `widgets::ContentSelection::new(cx)` and bind it with
`Feed::content_selection(selection.clone())` for Markdown, plain/rich text,
code blocks and streamed Markdown. Read `selection.value()` for application
controls; release retains the selection and performs no send or clipboard action.
`clear()` cancels it; `expand(ContentKind::Sentence)` changes the unit around the
original clicked anchor. Table hits carry header/row/column identity and code hits
carry language/lines. Preserve the source snapshot and use producer-owned geometry;
never guess Markdown source from composed glyphs. Unsupported custom rows keep
screen-copy fallback. See [the API](../../docs/api.md#feed--logical-content-selection).

## Sharp edges

- Nested `grow` regions divide available space: a brief introduction should not
  grow alongside the transcript.
- Set `.busy` from real backend state; a rendering indicator alone cannot protect
  application actions against duplicates.
- Default input inset is zero. Explicitly set it on composers that need spacing.
- A `Modal` is a solid `surface_raised` panel over a dimmed backdrop (the `overlay`
  scrim); paint modal content on `surface_raised`, never on `overlay`.
  `modal.set_scrim(false)` keeps the panel solid without dimming the page.
- A press outside a `Modal` closes it. Call `modal.set_close_on_outside(false)` for a
  prompt that must be answered through its own controls, or
  `overlays.on_outside_press(modal.layer(), ...)` to route the press through an
  unsaved-changes guard. Read `modal.layer().is_alive()` rather than tracking
  "modal open" yourself.
- `Modal::close()` and `LayerHandle::remove()` are idempotent: closing an
  already-closed modal or removing a dead layer is a no-op, so teardown paths
  may call them unconditionally.
- A delayed callback that touches scope-owned state belongs on
  `cx.after(delay, f)` (fires only if the scope is still alive), not the free
  `reactive::after`.
- Deterministic tests: `Driver::set_clock(...)` injects the loop clock, so
  timers, animation flights and toast durations run on a scripted timeline
  (`reactive::run_frame_tasks(now)` / `run_due_timers(now)` in bare rigs).
- Terminal image support depends on the terminal; use cell-based rendering when
  pixel protocols are unavailable. The library supplies presentation, not speech
  synthesis, microphone recognition or an assistant service.

See [API](https://raw.githubusercontent.com/lpalbou/AbstractTUI/main/docs/api.md), [getting started](https://raw.githubusercontent.com/lpalbou/AbstractTUI/main/docs/getting-started.md),
[architecture](https://raw.githubusercontent.com/lpalbou/AbstractTUI/main/docs/architecture.md) and [graphics](https://raw.githubusercontent.com/lpalbou/AbstractTUI/main/docs/graphics-and-3d.md).

## Activity avatar recipe

Enable `abstracttui`'s default-off Cargo feature `avatar` before importing the
Avatar convenience types. Base TUI applications can use `FramePlayer` with any
RGBA producer and carry no avatar generator in their compiled dependency graph.

Inside an application mount callback, allocate `pose = cx.signal(AvatarPose::Ready)`,
`level = cx.signal(0.0f32)`, `visible = cx.signal(true)` and `motion = cx.signal(false)`.
Build `Avatar::new(pose).style(AVATAR_DEFAULT_STYLE).level(level).active(visible)
.animated(motion).view(cx)`. Poses also include Thinking, Working, Listening,
Speaking, Waiting and Error. Offer users only `avatar_ready_styles()`, the seven ready
designs (`watch-halo`, the default, `watch-rings`, `watch-wave`, `watch-well`,
`watch-murmuration`, `watch-hover`, `iphone-weave`); the other designs are
experimental and draw only when the host sets one explicitly. Bind active to real
host visibility and motion to user preferences. Enabled Ready breathes at 2 fps,
Waiting pulses at about 6 fps, active phases run at roughly 12 fps, and Error is static.
Animation stops its clock when hidden,
reduced-motion or disposed. Compose in a host Button for activation and collapse
below useful cell sizes. `cargo run --features avatar --example avatar` demonstrates every input.
Allocate about 28×15 cells for recognizable art or 48×25 for a detailed preview.
Colour terminals use shaded quadrants, with braille as a monochrome fallback
and half blocks for legacy environments. Use `.mode(MosaicMode::HalfBlock)` to
select a specific glyph family, or sextants only when the terminal font supports
them. The widget uses shared composited RGBA, antialiasing and theme-cached ramps;
it does not require or automatically place a terminal image protocol.
When composing inside Button, position Avatar absolutely at left/top zero with
full percentage bounds; do not add it beside Button's existing label in row flow.
Keep the button label at the bottom for visible keyboard focus. Hover's Listening
leans, Waiting pulses in a lower posture with sequential dots, and Working bobs
with deterministic thruster sparks. Halo Listening takes rings inward and Speaking
emits them outward; fixed audio input still gives distinct active motion.

For shape-only overlays, opt into Avatar::transparent_background(true) (faint glow and
edge cells then tint the text beneath instead of erasing it; `tint_below` tunes it), remove any
host rectangle fill, and apply Button::transparent_background(true) to a wrapping
picture button. Empty cells preserve underlying glyphs/styles; faint cells tint them;
cells with real ink replace a whole terminal glyph. Keep the underlying
view in the paint tree for restoration after motion/hide. Opaque previews remain
the default; focus/press on the button retains a visible selection cue.

Ready pointer tracking is opt-in: create `AvatarPointer::new(cx)`, pass
`.follow_pointer(pointer)`, and forward actual `MouseKind::Move` positions through
`pointer.moved(pos)`. Forward actual presses through `pointer.pressed(pos)` without
consuming the host event. It expires after 2 s, ignores non-Ready/reduced motion and samples
at 12 fps without polling. Clear on host hide. Error faces show red X eyes. Geometry
and the 44-design catalog live in the independent AbstractAvatar repository,
usable through Rust/C/Wasm/Python. Never copy generation equations into a client.
See [the API](https://raw.githubusercontent.com/lpalbou/AbstractTUI/main/docs/api.md) and ADR-0006.
