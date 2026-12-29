//! Drawing contract between the ui layer and the render layer.
//!
//! CONTRACT(RENDER): `render::Surface` should implement `Canvas` when it
//! lands (request filed in reviews/cycle1/react-requests.md). The ui
//! layer draws through this trait so element draw closures, widgets and
//! tests are independent of the concrete surface: the render layer can
//! evolve cells (grapheme pools, attributes, hyperlinks) behind it.
//! Cycle-1 scope is deliberately minimal — enough for widgets to fill
//! regions and print styled text; rich attributes ride in cycle 2.

use crate::base::{Point, Rect, Rgba, Size};

/// Styled drawing: the extension trait richer widgets use (bold labels,
/// reverse-video selections, links). `render::Style` is the patch
/// vocabulary (fg/bg `None` = keep, attrs add/remove) — the same type
/// widgets pass to surfaces, so there is exactly one styling language.
///
/// Kept SEPARATE from `Canvas` (RENDER's request, adopted): the base
/// trait stays attr-free and stable; implementors opt into fidelity by
/// overriding these defaults (which degrade to fg/bg-only so a plain
/// canvas is one empty `impl StyledCanvas for X {}` away).
pub trait StyledCanvas: Canvas {
    /// Print with full styling. Default: fg/bg extracted, attrs dropped.
    fn print_styled(&mut self, p: Point, text: &str, style: &crate::render::Style) -> i32 {
        self.print(
            p,
            text,
            style.fg.unwrap_or(Rgba::WHITE),
            style.bg.unwrap_or(Rgba::TRANSPARENT),
        )
    }

    /// Mint a hyperlink id for `uri` in the target surface's link
    /// table, for [`Style::link`](crate::render::Style::link).
    ///
    /// `0` means "this canvas carries no links" — the default for
    /// canvases without a table. Text printed with a `0` link is
    /// ordinary text, so a caller never has to branch: register,
    /// attach, print. Whether the TERMINAL renders it as clickable is
    /// a capability question (`Capabilities::hyperlinks`), and a
    /// caller that wants a visible fallback for terminals without
    /// OSC-8 should check that rather than this id.
    ///
    /// ```
    /// use abstracttui::base::{Point, Rgba, Size};
    /// use abstracttui::render::Style;
    /// use abstracttui::ui::{BufferCanvas, StyledCanvas};
    ///
    /// let mut canvas = BufferCanvas::new(Size::new(20, 1));
    /// let id = canvas.register_link("https://example.com");
    /// canvas.print_styled(
    ///     Point::new(0, 0),
    ///     "docs",
    ///     &Style::new().fg(Rgba::WHITE).link(id),
    /// );
    /// ```
    fn register_link(&mut self, uri: &str) -> u16 {
        let _ = uri;
        0
    }

    /// [`StyledCanvas::print_styled`] that also TAGS the printed extent
    /// (`text::width(text)` cells, one row, clipped to the drawing
    /// element's rect) with `action` — a semantic hit target (backlog
    /// 0187). The nearest [`Element::on_action`](super::Element::on_action)
    /// host receives its clicks and keyboard activations. While that
    /// host is focused and this span is its keyboard cursor, the span
    /// prints with REVERSE added (the focus ring). Returns the cells
    /// advanced, like `print_styled`.
    ///
    /// Outside a tree's paint walk (a bare canvas) it is exactly
    /// `print_styled`: nothing records.
    fn print_action(
        &mut self,
        p: Point,
        text: &str,
        style: &crate::render::Style,
        action: &super::ActionId,
    ) -> i32 {
        let w = crate::text::width(text);
        let ring = super::action::record(Rect::new(p.x, p.y, w, 1), action);
        let style = if ring { style.reverse() } else { *style };
        self.print_styled(p, text, &style)
    }

    /// Tag an already-painted `rect` with `action` (see
    /// [`StyledCanvas::print_action`]). Returns `true` when this target
    /// is the focused host's keyboard cursor, so a widget can draw its
    /// own focus ring.
    fn mark_action(&mut self, rect: Rect, action: &super::ActionId) -> bool {
        super::action::record(rect, action)
    }

    /// Composite `color` (straight alpha) over the cell at `p` while
    /// KEEPING its character: the background (and a glyph's ink) blend
    /// toward `color`; the text underneath stays readable. The tool for
    /// soft overlay art (a glow, a shadow) that must not erase what it
    /// covers. On an overlay layer's empty cell the tint stays glyph-less,
    /// so the compositor veils the layers below.
    ///
    /// Default (a canvas that cannot read its cells back): degrades to a
    /// cell write — a space with `color` as background — which DOES
    /// replace the character. The engine's own canvases (`Surface`,
    /// `SurfaceCanvas`, `ClippedCanvas`, `BufferCanvas`) override it with
    /// the real composite.
    fn tint(&mut self, p: Point, color: crate::base::Rgba) {
        self.put(p, ' ', crate::base::Rgba::TRANSPARENT, color);
    }

    /// [`print_styled`](Self::print_styled) with the ink taken from a
    /// gradient: each cluster wears `ramp`'s color at its own cell, and
    /// everything else (ground, attributes, link) comes from `style`.
    /// Returns the cells advanced. Lines sharing a ramp read as one block.
    fn print_ink(
        &mut self,
        p: Point,
        text: &str,
        style: &crate::render::Style,
        ramp: &crate::render::paint::InkRamp,
    ) -> i32 {
        let mut x = p.x;
        for seg in crate::text::segments(text) {
            let at = Point::new(x, p.y);
            let style = match ramp.ink(at) {
                Some(ink) => style.fg(ink),
                None => *style,
            };
            self.print_styled(at, seg.cluster, &style);
            x += seg.width;
        }
        x - p.x
    }

    /// Fill a rect with a styled character. Default: per-row prints.
    fn fill_styled(&mut self, rect: Rect, ch: char, style: &crate::render::Style) {
        let mut buf = [0u8; 4];
        let s: &str = ch.encode_utf8(&mut buf);
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                self.print_styled(Point::new(x, y), s, style);
            }
        }
    }
}

/// Minimal cell-drawing surface. Coordinates are absolute;
/// implementations clip out-of-bounds writes (never panic).
pub trait Canvas {
    fn size(&self) -> Size;

    /// The region of this canvas that can still accept ink, in absolute
    /// coordinates. Writes outside it are DISCARDED.
    ///
    /// A draw closure is handed its whole solved box, which during a
    /// scroll or a partial repaint is routinely many times taller than
    /// what is on screen. `size()` cannot answer "what is visible":
    /// a wrapper reports the surface it wraps, so it reads as the whole
    /// terminal. This does answer it, so a consumer painting its own
    /// loops can walk the visible band instead of the whole box:
    ///
    /// ```
    /// # use abstracttui::base::{Point, Rect, Rgba};
    /// # use abstracttui::ui::StyledCanvas;
    /// fn paint(canvas: &mut dyn StyledCanvas, rect: Rect) {
    ///     let visible = rect.intersect(canvas.clip_rect());
    ///     for y in visible.y..visible.bottom() {
    ///         canvas.print(Point::new(visible.x, y), "─", Rgba::WHITE, Rgba::TRANSPARENT);
    ///     }
    /// }
    /// ```
    ///
    /// Correctness never depended on this — a rogue paint cannot escape
    /// the clip, and ignoring this method still renders correctly. COST
    /// does: cells outside the returned rect are walked, composited and
    /// thrown away, and the waste grows with content length rather than
    /// with what the reader can see.
    ///
    /// The default is the whole surface, which is the truth for a plain
    /// buffer: it really does accept ink anywhere in its bounds. It is
    /// deliberately not an `Option` — a "don't know" would put a
    /// fallback branch in every consumer that no test could exercise,
    /// since the terminal path always clips.
    ///
    /// IMPLEMENTORS: a wrapper that narrows where writes land MUST
    /// override this. Inheriting the default makes the wrapper claim
    /// the whole surface, consumers over-paint, and nothing goes red —
    /// the output stays correct and only the cost is wrong.
    fn clip_rect(&self) -> Rect {
        Rect::from_size(self.size())
    }

    /// Put one character at `p`. `bg` with alpha 0 leaves the existing
    /// background (text over an inherited fill).
    fn put(&mut self, p: Point, ch: char, fg: Rgba, bg: Rgba);

    /// Fill a rect with a character (usually space) and colors.
    fn fill(&mut self, rect: Rect, ch: char, fg: Rgba, bg: Rgba) {
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                self.put(Point::new(x, y), ch, fg, bg);
            }
        }
    }

    /// Print a string starting at `p` (no wrapping; clipped by the
    /// implementation). Returns the number of cells advanced.
    ///
    /// v1 treats each `char` as one cell. Wide-glyph correctness belongs
    /// to the text layer (measure + render agree there); the ui layer
    /// must not hand-roll width tables.
    fn print(&mut self, p: Point, text: &str, fg: Rgba, bg: Rgba) -> i32 {
        let mut x = p.x;
        for ch in text.chars() {
            self.put(Point::new(x, p.y), ch, fg, bg);
            x += 1;
        }
        x - p.x
    }
}

/// A plain in-memory canvas for unit tests and headless runs. Kept here
/// (not in `testing/`) because the ui layer's own tests need it and the
/// testing rig belongs to another owner.
pub struct BufferCanvas {
    size: Size,
    cells: Vec<(char, Rgba, Rgba)>,
    attrs: Vec<crate::render::Attrs>,
    /// Hyperlink URI table, same shape as a surface's: cell id N
    /// resolves to `links[N-1]`, 0 = no link (backlog 1210 — the test
    /// double exposes the table so widget tests can assert links
    /// without compositing into a real surface).
    links: Vec<Box<str>>,
    /// Per-cell link ids recorded by styled writes (parallel grid, like
    /// `attrs`).
    link_grid: Vec<u16>,
}

impl BufferCanvas {
    pub fn new(size: Size) -> Self {
        let n = (size.w.max(0) * size.h.max(0)) as usize;
        BufferCanvas {
            size,
            cells: vec![(' ', Rgba::WHITE, Rgba::TRANSPARENT); n],
            attrs: vec![crate::render::Attrs::NONE; n],
            links: Vec::new(),
            link_grid: vec![0; n],
        }
    }

    pub fn cell(&self, p: Point) -> Option<(char, Rgba, Rgba)> {
        if p.x < 0 || p.y < 0 || p.x >= self.size.w || p.y >= self.size.h {
            return None;
        }
        Some(self.cells[(p.y * self.size.w + p.x) as usize])
    }

    /// Attributes recorded by styled writes (kept in a parallel grid so
    /// the `cell()` tuple stays stable for existing tests). `Attrs::NONE`
    /// for plain writes and out-of-bounds.
    pub fn attrs_at(&self, p: Point) -> crate::render::Attrs {
        if p.x < 0 || p.y < 0 || p.x >= self.size.w || p.y >= self.size.h {
            return crate::render::Attrs::NONE;
        }
        self.attrs[(p.y * self.size.w + p.x) as usize]
    }

    /// Link id recorded by styled writes at `p` (`0` = no link / out of
    /// bounds), the test-double twin of `Cell::link`. Resolve it with
    /// [`BufferCanvas::link_uri`].
    pub fn link_at(&self, p: Point) -> u16 {
        if p.x < 0 || p.y < 0 || p.x >= self.size.w || p.y >= self.size.h {
            return 0;
        }
        self.link_grid[(p.y * self.size.w + p.x) as usize]
    }

    /// Resolves a link id back to its URI (0 = no link = `None`) —
    /// the same contract as `Surface::link_uri`.
    pub fn link_uri(&self, id: u16) -> Option<&str> {
        if id == 0 {
            None
        } else {
            self.links.get(id as usize - 1).map(|u| &**u)
        }
    }

    /// Registered URIs (dedup'd) — the dedup assertion's one number.
    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// Row text (chars only) — handy for golden-string assertions.
    pub fn row_text(&self, y: i32) -> String {
        (0..self.size.w)
            .map(|x| self.cell(Point::new(x, y)).map(|c| c.0).unwrap_or(' '))
            .collect()
    }
}

impl Canvas for BufferCanvas {
    fn size(&self) -> Size {
        self.size
    }

    fn put(&mut self, p: Point, ch: char, fg: Rgba, bg: Rgba) {
        if p.x < 0 || p.y < 0 || p.x >= self.size.w || p.y >= self.size.h {
            return; // clip, never panic
        }
        let idx = (p.y * self.size.w + p.x) as usize;
        let prev = self.cells[idx];
        // Alpha-0 bg means "keep what's under me" — matches compositor
        // semantics so tests reflect real layering behavior.
        let bg = if bg.is_transparent() { prev.2 } else { bg };
        self.cells[idx] = (ch, fg, bg);
        self.attrs[idx] = crate::render::Attrs::NONE; // fresh plain write
        self.link_grid[idx] = 0; // plain writes carry no link
    }
}

impl StyledCanvas for BufferCanvas {
    /// A REAL link table, same contract as `Surface::register_link`
    /// (dedup by URI, id = index + 1, 0 past the u16 id space), so
    /// headless widget tests exercise the registration door instead of
    /// the no-table default.
    fn register_link(&mut self, uri: &str) -> u16 {
        if let Some(i) = self.links.iter().position(|u| &**u == uri) {
            return (i + 1) as u16;
        }
        if self.links.len() >= u16::MAX as usize {
            return 0;
        }
        self.links.push(uri.into());
        self.links.len() as u16
    }

    /// The real composite, so headless tests see what a surface would.
    fn tint(&mut self, p: Point, color: Rgba) {
        if color.is_transparent() || p.x < 0 || p.y < 0 || p.x >= self.size.w || p.y >= self.size.h
        {
            return;
        }
        let idx = (p.y * self.size.w + p.x) as usize;
        let (ch, fg, bg) = self.cells[idx];
        let fg = if ch != ' ' && !fg.is_transparent() {
            color.over(fg)
        } else {
            fg
        };
        self.cells[idx] = (ch, fg, color.over(bg));
    }

    fn print_styled(&mut self, p: Point, text: &str, style: &crate::render::Style) -> i32 {
        let advanced = self.print(
            p,
            text,
            style.fg.unwrap_or(Rgba::WHITE),
            style.bg.unwrap_or(Rgba::TRANSPARENT),
        );
        // Record the attr patch over the written span so tests can assert
        // BOLD/REVERSE/UNDERLINE placement; the link id rides the same
        // walk (styled writes always overwrite it — `Style::apply`'s
        // stale-link rule).
        let attrs = crate::render::Attrs::NONE
            .without(style.remove)
            .with(style.add);
        for x in p.x..p.x + advanced {
            if x >= 0 && x < self.size.w && p.y >= 0 && p.y < self.size.h {
                let idx = (p.y * self.size.w + x) as usize;
                self.attrs[idx] = attrs;
                self.link_grid[idx] = style.link;
            }
        }
        advanced
    }
}

/// Adapter: draw through `ui::Canvas` into a `render::Surface` (the root
/// compositor layer). The surface tracks its own damage on every write,
/// so painting here feeds the flatten/diff pipeline with no extra
/// bookkeeping.
///
/// RENDER may later implement `Canvas` on `Surface` directly (request
/// filed); this adapter is the app-side default meanwhile and stays as
/// the place where ui color conventions (alpha-0 = inherit) translate
/// into `render::Style` patch semantics.
pub struct SurfaceCanvas<'a> {
    surface: &'a mut crate::render::Surface,
}

impl<'a> SurfaceCanvas<'a> {
    pub fn new(surface: &'a mut crate::render::Surface) -> Self {
        SurfaceCanvas { surface }
    }

    /// ui alpha-0 = "keep what's underneath" maps onto `Style`'s patch
    /// `None` = "keep the cell's current value".
    fn style_for(fg: Rgba, bg: Rgba) -> crate::render::Style {
        let mut style = crate::render::Style::new();
        if !fg.is_transparent() {
            style = style.fg(fg);
        }
        if !bg.is_transparent() {
            style = style.bg(bg);
        }
        style
    }
}

impl Canvas for SurfaceCanvas<'_> {
    fn size(&self) -> Size {
        self.surface.size()
    }

    fn put(&mut self, p: Point, ch: char, fg: Rgba, bg: Rgba) {
        // Encode without allocating; draw_text handles width (wide chars
        // become leader+continuation pairs) and clipping.
        let mut buf = [0u8; 4];
        let s: &str = ch.encode_utf8(&mut buf);
        self.surface.draw_text(p.x, p.y, s, Self::style_for(fg, bg));
    }

    fn fill(&mut self, rect: Rect, ch: char, fg: Rgba, bg: Rgba) {
        // A space fill is the common erase: use the surface's rect fill
        // (cheaper, and it repairs wide pairs at the edges itself).
        if ch == ' ' {
            let cell = crate::render::Cell::new(crate::render::Glyph::SPACE)
                .with_fg(fg)
                .with_bg(bg);
            self.surface.fill_rect(rect, cell);
            return;
        }
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                self.put(Point::new(x, y), ch, fg, bg);
            }
        }
    }

    fn print(&mut self, p: Point, text: &str, fg: Rgba, bg: Rgba) -> i32 {
        // The surface measures with text::cluster_width — the ONE width
        // authority — so ui-level printing agrees with rendering.
        self.surface
            .draw_text(p.x, p.y, text, Self::style_for(fg, bg))
    }
}

impl StyledCanvas for SurfaceCanvas<'_> {
    fn register_link(&mut self, uri: &str) -> u16 {
        self.surface.register_link(uri)
    }

    fn tint(&mut self, p: Point, color: Rgba) {
        self.surface.tint(p.x, p.y, color);
    }

    /// Full fidelity: the style patch goes straight to the surface —
    /// attrs, links, underline color all survive.
    fn print_styled(&mut self, p: Point, text: &str, style: &crate::render::Style) -> i32 {
        self.surface.draw_text(p.x, p.y, text, *style)
    }

    fn fill_styled(&mut self, rect: Rect, ch: char, style: &crate::render::Style) {
        if ch == ' ' {
            let cell = style.apply(&crate::render::Cell::new(crate::render::Glyph::SPACE));
            self.surface.fill_rect(rect, cell);
            return;
        }
        let mut buf = [0u8; 4];
        let s: &str = ch.encode_utf8(&mut buf);
        for y in rect.y..rect.bottom() {
            for x in rect.x..rect.right() {
                self.surface.draw_text(x, y, s, *style);
            }
        }
    }
}

/// Clips every write to `clip`. Phase D wraps the frame canvas in one of
/// these per damage rect, so a widget painting outside the damaged region
/// costs nothing and a widget painting outside its OWN rect cannot smear
/// neighbors during a partial repaint.
pub struct ClippedCanvas<'a> {
    inner: &'a mut dyn StyledCanvas,
    clip: Rect,
}

impl<'a> ClippedCanvas<'a> {
    pub fn new(inner: &'a mut dyn StyledCanvas, clip: Rect) -> Self {
        ClippedCanvas { inner, clip }
    }
}

impl Canvas for ClippedCanvas<'_> {
    fn size(&self) -> Size {
        self.inner.size()
    }

    /// The clip, not the wrapped surface — this is the whole point of
    /// the type, and `size()` above is exactly the trap it exists to
    /// fix (it delegates, so it reports the full terminal).
    ///
    /// No intersection with `inner.clip_rect()` is needed: nested clips
    /// are built as `clip.intersect(content)` by the paint walk
    /// (`draw.rs`), so `self.clip` is already the tightest of the chain.
    fn clip_rect(&self) -> Rect {
        self.clip
    }

    fn put(&mut self, p: Point, ch: char, fg: Rgba, bg: Rgba) {
        if self.clip.contains(p) {
            self.inner.put(p, ch, fg, bg);
        }
    }

    fn fill(&mut self, rect: Rect, ch: char, fg: Rgba, bg: Rgba) {
        let clipped = rect.intersect(self.clip);
        if !clipped.is_empty() {
            self.inner.fill(clipped, ch, fg, bg);
        }
    }

    fn print(&mut self, p: Point, text: &str, fg: Rgba, bg: Rgba) -> i32 {
        if p.y < self.clip.y || p.y >= self.clip.bottom() {
            return 0;
        }
        let total = crate::text::width(text);
        if p.x >= self.clip.x && p.x + total <= self.clip.right() {
            // Fully inside: one delegated print keeps wide-glyph handling
            // in the underlying canvas.
            return self.inner.print(p, text, fg, bg);
        }
        // Straddles the clip edge: walk chars (std only in this layer),
        // widths from the engine's ONE authority via per-char lookup.
        // A wide char half-in half-out is dropped (blank edge beats a
        // smeared half glyph). Multi-scalar clusters (ZWJ emoji) may
        // mis-slice on this degraded edge path — labeled limitation;
        // fully-inside prints (the overwhelmingly common case) delegate
        // whole and stay cluster-correct.
        let mut x = p.x;
        let mut buf = [0u8; 4];
        for ch in text.chars() {
            let s: &str = ch.encode_utf8(&mut buf);
            let w = crate::text::cluster_width(s);
            if w <= 0 {
                continue;
            }
            if x >= self.clip.x && x + w <= self.clip.right() {
                self.inner.print(Point::new(x, p.y), s, fg, bg);
            }
            x += w;
        }
        x - p.x
    }
}

impl StyledCanvas for ClippedCanvas<'_> {
    /// Links belong to the target surface, not to the clip: delegate.
    fn register_link(&mut self, uri: &str) -> u16 {
        self.inner.register_link(uri)
    }

    fn tint(&mut self, p: Point, color: Rgba) {
        if self.clip.contains(p) {
            self.inner.tint(p, color);
        }
    }

    fn print_styled(&mut self, p: Point, text: &str, style: &crate::render::Style) -> i32 {
        if p.y < self.clip.y || p.y >= self.clip.bottom() {
            return 0;
        }
        let total = crate::text::width(text);
        if p.x >= self.clip.x && p.x + total <= self.clip.right() {
            return self.inner.print_styled(p, text, style);
        }
        // Edge path: per-char, same degradation notes as `print`.
        let mut x = p.x;
        let mut buf = [0u8; 4];
        for ch in text.chars() {
            let s: &str = ch.encode_utf8(&mut buf);
            let w = crate::text::cluster_width(s);
            if w <= 0 {
                continue;
            }
            if x >= self.clip.x && x + w <= self.clip.right() {
                self.inner.print_styled(Point::new(x, p.y), s, style);
            }
            x += w;
        }
        x - p.x
    }

    fn fill_styled(&mut self, rect: Rect, ch: char, style: &crate::render::Style) {
        let clipped = rect.intersect(self.clip);
        if !clipped.is_empty() {
            self.inner.fill_styled(clipped, ch, style);
        }
    }
}
