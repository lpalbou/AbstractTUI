//! Tree model (app-kits 0570): keyed nodes, lazy children, the durable
//! [`TreeState`], and the FLATTEN — a tree IS the flat list of its
//! visible (expanded) nodes, so expand/collapse edits a one-dimensional
//! window and virtualization stays List-shaped. Data + geometry; the
//! widget half lives in `tree.rs` (`#[path]` sibling, file-size
//! discipline).
//!
//! OWNER: REACT.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::base::{Point, Rect, Rgba};
use crate::reactive::{Scope, Signal};
use crate::render::Style;
use crate::ui::StyledCanvas;

/// Children produced on first expand (the Tabs lazy-panel pattern).
type LoadFn = Box<dyn FnMut() -> Vec<TreeNode>>;

/// How a node gets its children. Crate-private: the public surface is
/// the three [`TreeNode`] constructors, so the enum can grow (a future
/// `Unknown`/async protocol) without a semver break.
pub(crate) enum Children {
    Leaf,
    Eager(Vec<TreeNode>),
    Lazy(LoadFn),
}

/// One node of a [`Tree`](super::tree::Tree): a stable KEY (expansion,
/// selection and lazy-load caching are all keyed by it, so a rebuild
/// with new data preserves state for surviving keys), a label, and its
/// children — eager, lazy (closure, run once on first expand), or none.
pub struct TreeNode {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) children: Children,
}

impl TreeNode {
    /// A node with no children: Enter activates it (the 0250 ruling).
    pub fn leaf(key: impl Into<String>, label: impl Into<String>) -> TreeNode {
        TreeNode {
            key: key.into(),
            label: label.into(),
            children: Children::Leaf,
        }
    }

    /// A branch whose children are known now.
    pub fn branch(
        key: impl Into<String>,
        label: impl Into<String>,
        children: Vec<TreeNode>,
    ) -> TreeNode {
        TreeNode {
            key: key.into(),
            label: label.into(),
            children: Children::Eager(children),
        }
    }

    /// A branch whose children are produced on FIRST expand (an
    /// unscanned directory). The closure runs exactly once per key —
    /// the result is cached in the [`TreeState`](super::tree::TreeState)
    /// so collapse/re-expand and data rebuilds never re-run it, and an
    /// already-expanded lazy subtree keeps its fold state.
    ///
    /// A loader may write its own `TreeState` (the auto-expand recipe:
    /// `state.set_expanded("dir/sub", true)` inside `dir`'s loader).
    /// Such a write is DEFERRED past the running flatten — a
    /// synchronous write would re-enter the very computation the fold
    /// set tracks — and lands on the next frame via a zero-delay
    /// timer; the subtree it opens appears one frame after the one
    /// that ran the loader.
    pub fn lazy(
        key: impl Into<String>,
        label: impl Into<String>,
        load: impl FnMut() -> Vec<TreeNode> + 'static,
    ) -> TreeNode {
        TreeNode {
            key: key.into(),
            label: label.into(),
            children: Children::Lazy(Box::new(load)),
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

pub(crate) struct StateInner {
    /// The fold set, keyed by node key — app-ownable: "collapse all" is
    /// one write, and external writes load lazy children on the next
    /// build exactly like the widget's own gesture.
    pub(crate) expanded: Signal<HashSet<String>>,
    /// The selected node's KEY (sticky across rebuilds).
    pub(crate) selection: Signal<String>,
    /// Slot memory for a vanished selection key (the List clamp rule).
    pub(crate) last_idx: Signal<usize>,
    /// First visible flat row (the `Scroll::offset_y` convention).
    pub(crate) offset: Signal<i32>,
    /// Lazy-loaded subtrees, keyed by node key: the cache that makes a
    /// loader run once per key, ever — across folds AND data rebuilds.
    pub(crate) loaded: RefCell<HashMap<String, Vec<TreeNode>>>,
    /// True while [`TreeState::run_flatten`] runs loaders: state writes
    /// arriving then (a loader writing its own tree) are deferred —
    /// written synchronously they would re-enter the computation that
    /// tracks the fold set (borrow panic / flush re-entry).
    pub(crate) flattening: Cell<bool>,
    /// Writes a flatten deferred, in arrival order; a zero-delay timer
    /// drains them (armed with the first entry).
    pub(crate) deferred: RefCell<Vec<DeferredWrite>>,
    /// Count of real flatten passes — the probe that pins the widget's
    /// flatten memo (a hover crossing must not re-flatten).
    pub(crate) flattens: Cell<u32>,
}

/// One [`TreeState`] write that arrived mid-flatten (see
/// [`StateInner::flattening`]); applied by the drain timer in order.
pub(crate) enum DeferredWrite {
    Fold { key: String, expanded: bool },
    CollapseAll,
    Select(String),
}

/// Durable, cloneable tree state — create once on a stable scope, bind
/// with [`Tree::state`](super::Tree::state), read or write from
/// anywhere (the TextAreaState pattern). Everything keyed survives a
/// rebuild: fold set, selection key, scroll offset, and the
/// lazy-children cache.
///
/// ## Persisting fold + selection
///
/// Save [`expanded_keys`](TreeState::expanded_keys) (sorted, so the
/// saved form is deterministic) and the selection key; restore with
/// [`set_expanded`](TreeState::set_expanded) in a loop plus
/// [`select`](TreeState::select):
///
/// ```
/// use abstracttui::reactive::create_root;
/// use abstracttui::widgets::TreeState;
///
/// let (root, ()) = create_root(|cx| {
///     let state = TreeState::new(cx);
///     state.set_expanded("src", true);
///     // Save:
///     let folds = state.expanded_keys();
///     let selection = state.selection_key().get_untracked();
///     // Restore (a later session):
///     let restored = TreeState::new(cx);
///     for key in &folds {
///         restored.set_expanded(key, true);
///     }
///     restored.select(selection);
///     assert!(restored.is_expanded("src"));
/// });
/// root.dispose();
/// ```
#[derive(Clone)]
pub struct TreeState {
    pub(crate) inner: Rc<StateInner>,
}

impl TreeState {
    pub fn new(cx: Scope) -> TreeState {
        TreeState {
            inner: Rc::new(StateInner {
                expanded: cx.signal(HashSet::new()),
                selection: cx.signal(String::new()),
                last_idx: cx.signal(0usize),
                offset: cx.signal(0i32),
                loaded: RefCell::new(HashMap::new()),
                flattening: Cell::new(false),
                deferred: RefCell::new(Vec::new()),
                flattens: Cell::new(0),
            }),
        }
    }

    /// The fold-set signal — crate-internal (the widget's tracked
    /// read). The PUBLIC surface is `set_expanded`/`collapse_all` to
    /// write and `is_expanded`/`expanded_keys` to read: exposing
    /// `Signal<HashSet<String>>` would freeze the concrete collection
    /// type into the published API.
    pub(crate) fn expanded(&self) -> Signal<HashSet<String>> {
        self.inner.expanded
    }

    /// Every expanded key, SORTED (deterministic — the save half of the
    /// persistence recipe on [`TreeState`]). An untracked peek, like
    /// [`is_expanded`](TreeState::is_expanded).
    pub fn expanded_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .inner
            .expanded
            .with_untracked(|s| s.iter().cloned().collect());
        keys.sort_unstable();
        keys
    }

    /// The selected node's KEY. Writing it moves the selection to that
    /// key on the next build (an invisible or unknown key settles back
    /// to the nearest surviving slot).
    pub fn selection_key(&self) -> Signal<String> {
        self.inner.selection
    }

    pub fn is_expanded(&self, key: &str) -> bool {
        self.inner.expanded.with_untracked(|s| s.contains(key))
    }

    /// Expand or collapse one key. Synchronous — except from inside a
    /// lazy loader (mid-flatten), where it defers one frame (see
    /// [`TreeNode::lazy`]).
    pub fn set_expanded(&self, key: &str, expanded: bool) {
        self.write(DeferredWrite::Fold {
            key: key.to_string(),
            expanded,
        });
    }

    /// One write folds every branch.
    pub fn collapse_all(&self) {
        self.write(DeferredWrite::CollapseAll);
    }

    /// Select by key (the keyboard/mouse equivalent writes the same
    /// signal; the next build scrolls it into view only via gestures —
    /// a programmatic select does not steal the viewport).
    pub fn select(&self, key: impl Into<String>) {
        self.write(DeferredWrite::Select(key.into()));
    }

    /// Apply now — or, mid-flatten, queue and arm the drain timer with
    /// the queue's first entry. A synchronous write from a loader would
    /// re-enter the computation that tracks these signals: the borrow
    /// panic / flush re-entry class this seam exists to prevent.
    fn write(&self, w: DeferredWrite) {
        if !self.inner.flattening.get() {
            self.apply(w);
            return;
        }
        let first = {
            let mut q = self.inner.deferred.borrow_mut();
            q.push(w);
            q.len() == 1
        };
        if first {
            let state = self.clone();
            crate::reactive::after(std::time::Duration::ZERO, move || state.apply_deferred());
        }
    }

    fn apply(&self, w: DeferredWrite) {
        match w {
            DeferredWrite::Fold { key, expanded } => self.inner.expanded.update(|s| {
                if expanded {
                    s.insert(key);
                } else {
                    s.remove(&key);
                }
            }),
            DeferredWrite::CollapseAll => self.inner.expanded.update(|s| s.clear()),
            DeferredWrite::Select(key) => self.inner.selection.set(key),
        }
    }

    /// The drain timer's landing: deferred writes applied in arrival
    /// order, coalesced into one notification wave. A state whose scope
    /// died in the meantime drops them — "gone" is the right answer for
    /// a disposed tree.
    fn apply_deferred(&self) {
        let writes = std::mem::take(&mut *self.inner.deferred.borrow_mut());
        if writes.is_empty() || !self.inner.expanded.is_alive() {
            return;
        }
        crate::reactive::batch(|| {
            for w in writes {
                self.apply(w);
            }
        });
    }

    /// One REAL flatten pass (the widget's build calls this on a fold
    /// change; same-set builds reuse the memoized rows instead): takes
    /// a tracked SNAPSHOT of the fold set — no signal borrow is held
    /// while loaders run — flags the state as mid-flatten so loader
    /// writes defer (panic-safe via guard), and counts the pass (the
    /// memo probe). Returns the snapshot (the memo key) with the rows.
    pub(crate) fn run_flatten(&self, nodes: &mut [TreeNode]) -> (HashSet<String>, Vec<FlatRow>) {
        struct FlattenGuard<'a>(&'a StateInner);
        impl Drop for FlattenGuard<'_> {
            fn drop(&mut self) {
                self.0.flattening.set(false);
            }
        }
        let set = self.inner.expanded.get();
        let rows = {
            let mut loaded = self.inner.loaded.borrow_mut();
            self.inner.flattening.set(true);
            let _guard = FlattenGuard(&self.inner);
            flatten(nodes, &set, &mut loaded)
        };
        self.inner.flattens.set(self.inner.flattens.get() + 1);
        (set, rows)
    }
}

/// One visible row of the flatten: plain data the draw closure captures
/// (damage contract §5 — no node graph, no closures, no signals).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FlatRow {
    pub key: String,
    pub label: String,
    pub depth: i32,
    pub is_branch: bool,
    pub expanded: bool,
}

/// Flatten the VISIBLE nodes: every node whose ancestors are all
/// expanded, in document order, with its depth. An expanded lazy branch
/// whose children are not in `loaded` yet runs its closure HERE (build
/// time, never draw time) and caches the result by key — which also
/// makes an app-side "expand" write on the fold set load on the next
/// build, not only the widget's own gesture.
pub(crate) fn flatten(
    nodes: &mut [TreeNode],
    expanded: &HashSet<String>,
    loaded: &mut HashMap<String, Vec<TreeNode>>,
) -> Vec<FlatRow> {
    let mut out = Vec::new();
    flatten_into(nodes, expanded, loaded, 0, &mut out);
    out
}

fn flatten_into(
    nodes: &mut [TreeNode],
    expanded: &HashSet<String>,
    loaded: &mut HashMap<String, Vec<TreeNode>>,
    depth: i32,
    out: &mut Vec<FlatRow>,
) {
    for node in nodes {
        let is_branch = !matches!(node.children, Children::Leaf);
        let open = is_branch && expanded.contains(&node.key);
        out.push(FlatRow {
            key: node.key.clone(),
            label: node.label.clone(),
            depth,
            is_branch,
            expanded: open,
        });
        if !open {
            continue;
        }
        match &mut node.children {
            Children::Leaf => {}
            Children::Eager(kids) => flatten_into(kids, expanded, loaded, depth + 1, out),
            Children::Lazy(load) => {
                // Take the cached subtree out of the map for the
                // recursion (grandchildren may be lazy too and need the
                // same map), then put it back. Cache-miss = FIRST
                // expand: the closure runs now, once per key, ever.
                let mut kids = loaded.remove(&node.key).unwrap_or_else(load);
                flatten_into(&mut kids, expanded, loaded, depth + 1, out);
                loaded.insert(node.key.clone(), kids);
            }
        }
    }
}

/// The nearest ancestor row: last row before `idx` with a smaller
/// depth. `None` at the root level (Left there is a no-op).
pub(crate) fn parent_of(rows: &[FlatRow], idx: usize) -> Option<usize> {
    let depth = rows.get(idx)?.depth;
    rows[..idx].iter().rposition(|r| r.depth < depth)
}

/// Exclusive end of `idx`'s subtree in the flatten: the first later row
/// at the same depth or shallower (collapse uses it to notice the
/// selection being swallowed).
pub(crate) fn subtree_end(rows: &[FlatRow], idx: usize) -> usize {
    let depth = rows[idx].depth;
    rows[idx + 1..]
        .iter()
        .position(|r| r.depth <= depth)
        .map(|n| idx + 1 + n)
        .unwrap_or(rows.len())
}

/// Resolved row inks (damage contract §5: plain `Rgba` into the draw
/// closure). One struct keeps `draw_rows` under clippy's argument limit
/// without losing names.
#[derive(Copy, Clone)]
pub(crate) struct RowInks {
    pub text: Rgba,
    pub ground: Rgba,
    pub sel_fg: Rgba,
    pub sel_bg: Rgba,
    /// Fold-glyph ink and hover ink (the Disclosure/List vocabulary).
    pub accent: Rgba,
}

/// Indent cells per depth level.
pub(crate) const INDENT: i32 = 2;
/// The fold glyphs — the same pair `Disclosure` draws.
const COLLAPSED: &str = "▸";
const EXPANDED: &str = "▾";

/// Paint the visible window: rows `first..first+rect.h` of the flatten,
/// each as `[indent][fold glyph][space][label]`, into the body columns
/// (`body_w` excludes the scrollbar strip). Selected row wears the
/// selection pair across the body; the hovered row takes accent ink.
/// Only this one screenful is touched — the virtualization promise.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_rows(
    canvas: &mut dyn StyledCanvas,
    rect: Rect,
    rows: &[FlatRow],
    first: i32,
    sel: Option<usize>,
    hover: Option<usize>,
    body_w: i32,
    inks: RowInks,
) {
    let base = Style::new().fg(inks.text).bg(inks.ground);
    canvas.fill_styled(rect, ' ', &base);
    if rows.is_empty() || body_w <= 0 {
        return;
    }
    let last = ((first + rect.h) as usize).min(rows.len());
    for (i, row) in rows
        .iter()
        .enumerate()
        .take(last)
        .skip(first.max(0) as usize)
    {
        let y = rect.y + (i as i32 - first);
        let selected = sel == Some(i);
        let hot = hover == Some(i);
        let style = if selected {
            Style::new().fg(inks.sel_fg).bg(inks.sel_bg)
        } else if hot {
            Style::new().fg(inks.accent).bg(inks.ground)
        } else {
            base
        };
        if selected {
            canvas.fill_styled(Rect::new(rect.x, y, body_w, 1), ' ', &style);
        }
        let indent = row.depth * INDENT;
        // Glyph column, then a one-cell gap, then the label. The canvas
        // is NOT clipped to the element (damage contract §5): anything
        // past the body columns must simply not be printed.
        if row.is_branch && indent < body_w {
            let (glyph_ink, glyph_bg) = if selected {
                (inks.sel_fg, inks.sel_bg)
            } else {
                (inks.accent, inks.ground)
            };
            canvas.print_styled(
                Point::new(rect.x + indent, y),
                if row.expanded { EXPANDED } else { COLLAPSED },
                &Style::new().fg(glyph_ink).bg(glyph_bg),
            );
        }
        let label_x = indent + INDENT;
        let label = crate::text::truncate_ellipsis(&row.label, (body_w - label_x).max(0));
        if !label.is_empty() {
            canvas.print_styled(Point::new(rect.x + label_x, y), &label, &style);
        }
    }
}
