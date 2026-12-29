//! CommandPalette tests through the real overlay router (the
//! context_menu_tests rig).

use super::*;
use crate::reactive::{create_root, flush_effects, RootScope};
use crate::ui::{BufferCanvas, KeyChord, KeyEvent, MouseButton, MouseEvent, UiTree};

const VP: Size = Size::new(60, 20);

type Log = Rc<RefCell<Vec<String>>>;

struct Rig {
    _root: RootScope,
    root_tree: UiTree,
    overlays: Overlays,
    ran: Log,
    ended: Rc<RefCell<Vec<DismissReason>>>,
}

/// `Alpha one` .. in registration order; two carry chords.
const NAMES: [&str; 6] = [
    "Open file",
    "Save file",
    "Split right",
    "Toggle theme",
    "Go to line",
    "Close tab",
];

fn registry(ran: &Log) -> Actions {
    let actions = Actions::new();
    for name in NAMES {
        let chord = match name {
            "Save file" => Some(KeyChord::ctrl(Key::Char('s'))),
            "Go to line" => Some(KeyChord::ctrl(Key::Char('g'))),
            _ => None,
        };
        let ran = ran.clone();
        assert!(actions.register(name, chord, move || ran.borrow_mut().push(name.into())));
    }
    actions
}

fn rig_with(vp: Size, tune: impl FnOnce(CommandPalette) -> CommandPalette) -> Rig {
    super::super::viewport::publish_viewport(vp);
    let overlays = Overlays::new();
    overlays.ensure_root(vp);
    let mut root_tree = UiTree::new(vp);
    let ran = Log::default();
    let ended: Rc<RefCell<Vec<DismissReason>>> = Default::default();
    let actions = registry(&ran);
    let (ov, e) = (overlays.clone(), ended.clone());
    let (root, ()) = create_root(|cx| {
        root_tree.mount(cx, crate::ui::text("root"));
        tune(
            CommandPalette::new(&actions)
                .overlays(&ov)
                .on_dismiss(move |why| e.borrow_mut().push(why)),
        )
        .open(cx);
    });
    root_tree.layout();
    flush_effects();
    Rig {
        _root: root,
        root_tree,
        overlays,
        ran,
        ended,
    }
}

fn rig() -> Rig {
    rig_with(VP, |p| p)
}

impl Rig {
    fn send(&mut self, event: &UiEvent) -> bool {
        let consumed = self
            .overlays
            .dispatch(event)
            .unwrap_or_else(|| self.root_tree.dispatch(event));
        flush_effects();
        consumed
    }

    fn key(&mut self, key: Key) -> bool {
        self.send(&UiEvent::Key(KeyEvent::plain(key)))
    }

    fn chord(&mut self, key: Key, mods: Mods) -> bool {
        let mut ev = KeyEvent::plain(key);
        ev.mods = mods;
        self.send(&UiEvent::Key(ev))
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.key(Key::Char(c));
        }
    }

    fn mouse(&mut self, kind: MouseKind, pos: Point) {
        self.send(&UiEvent::Mouse(MouseEvent {
            pos,
            kind,
            mods: Mods::NONE,
        }));
    }

    fn popup(&self) -> Option<(UiTree, Rect)> {
        let store = self.overlays.store().borrow();
        store
            .meta
            .iter()
            .zip(&store.layers)
            .find_map(|(meta, layer)| match &meta.content {
                super::super::overlays::OverlayContent::Tree {
                    tree, modal: true, ..
                } => Some((tree.handle(), layer.bounds())),
                _ => None,
            })
    }

    fn canvas(&self) -> BufferCanvas {
        let (mut tree, bounds) = self.popup().expect("palette open");
        tree.layout();
        let mut canvas = BufferCanvas::new(bounds.size());
        tree.draw(&mut canvas);
        canvas
    }

    fn rows(&self) -> Vec<String> {
        let canvas = self.canvas();
        (0..self.popup().unwrap().1.h)
            .map(|y| canvas.row_text(y))
            .collect()
    }

    /// Command names currently listed, top to bottom.
    fn listed(&self) -> Vec<String> {
        self.rows()[3..]
            .iter()
            .filter_map(|row| NAMES.iter().find(|n| row.contains(**n)))
            .map(|n| n.to_string())
            .collect()
    }

    /// The name on the row wearing the full-width selection bar.
    fn selected(&self) -> String {
        let bar = current_theme().tokens.selection_bg;
        let canvas = self.canvas();
        let (_, bounds) = self.popup().unwrap();
        let hot: Vec<i32> = (3..bounds.h - 1)
            .filter(|&y| (1..bounds.w - 1).all(|x| canvas.cell(Point::new(x, y)).unwrap().2 == bar))
            .collect();
        assert_eq!(hot.len(), 1, "exactly one full-width bar");
        let row = canvas.row_text(hot[0]);
        NAMES
            .iter()
            .find(|n| row.contains(**n))
            .expect("named row")
            .to_string()
    }
}

#[test]
fn lists_every_action_in_order_with_chords_right_aligned() {
    let r = rig();
    assert_eq!(r.listed(), NAMES);
    let rows = r.rows();
    assert!(rows[0].contains("Commands") && rows[0].starts_with('╭'));
    assert!(rows[2].contains("6 of 6"), "{rows:?}");
    let save = rows.iter().find(|row| row.contains("Save file")).unwrap();
    // One inset cell, then the border.
    assert!(save.trim_end().ends_with("Ctrl+S │"), "{save:?}");
    // Centered, and in the upper part of the screen.
    let (_, b) = r.popup().unwrap();
    assert!((b.x - (VP.w - b.right())).abs() <= 1, "{b:?}");
    assert!(b.y < VP.h - b.bottom(), "{b:?}");
}

#[test]
fn typing_filters_fuzzily_and_enter_runs_the_best_match_once() {
    let mut r = rig();
    r.key(Key::Down);
    r.type_text("sr");
    assert_eq!(r.listed(), ["Split right"]);
    assert!(r.rows()[2].contains("1 of 6"));
    assert_eq!(r.selected(), "Split right", "highlight returns to the top");
    r.key(Key::Backspace);
    assert!(r.listed().len() > 1, "widening the query brings rows back");
    r.type_text("r");
    r.key(Key::Enter);
    assert_eq!(&*r.ran.borrow(), &["Split right"]);
    assert_eq!(&*r.ended.borrow(), &[DismissReason::Commit]);
    assert!(r.popup().is_none());
}

#[test]
fn matched_letters_are_inked_and_the_rest_of_the_label_is_not() {
    let mut r = rig();
    // "Toggle theme" is second; the bar sits on another row.
    r.type_text("t");
    let t = current_theme().tokens;
    let canvas = r.canvas();
    let y = (3..9)
        .find(|&y| canvas.row_text(y).contains("Close tab"))
        .expect("listed");
    let cell = |x| canvas.cell(Point::new(x, y)).unwrap();
    // Border, inset, then the label: "Close tab"[6] is the word start.
    assert_eq!((cell(8).0, cell(8).1), ('t', t.syntax_keyword));
    assert_eq!((cell(2).0, cell(2).1), ('C', t.text));
}

#[test]
fn movement_keys_reach_the_list_not_the_editor() {
    let mut r = rig();
    assert_eq!(r.selected(), "Open file");
    r.key(Key::Down);
    r.key(Key::Down);
    assert_eq!(r.selected(), "Split right");
    r.key(Key::Up);
    assert_eq!(r.selected(), "Save file");
    r.key(Key::End);
    assert_eq!(r.selected(), "Close tab");
    r.key(Key::Down);
    assert_eq!(r.selected(), "Close tab", "clamped, no wrap");
    r.key(Key::Home);
    assert_eq!(r.selected(), "Open file");
    r.key(Key::Enter);
    assert_eq!(&*r.ran.borrow(), &["Open file"]);
}

#[test]
fn no_match_says_so_and_enter_keeps_the_palette_open() {
    let mut r = rig();
    r.type_text("zzz");
    let rows = r.rows();
    assert!(rows[3].contains("No command matches “zzz”"), "{rows:?}");
    assert!(rows[2].contains("0 of 6"));
    r.key(Key::Enter);
    assert!(r.ran.borrow().is_empty());
    assert!(r.popup().is_some(), "the query can still be corrected");
}

#[test]
fn escape_and_outside_press_close_without_running() {
    let mut r = rig();
    r.type_text("save");
    r.key(Key::Escape);
    assert!(r.popup().is_none());
    assert_eq!(&*r.ended.borrow(), &[DismissReason::Escape]);
    assert!(r.ran.borrow().is_empty());

    let mut r = rig();
    r.mouse(MouseKind::Down(MouseButton::Left), Point::new(0, VP.h - 1));
    assert!(r.popup().is_none());
    assert_eq!(&*r.ended.borrow(), &[DismissReason::OutsidePress]);
    assert!(r.ran.borrow().is_empty());
}

#[test]
fn the_bar_follows_the_pointer_and_a_click_runs_the_row() {
    let mut r = rig();
    let (_, b) = r.popup().unwrap();
    // Border, query, rule, then rows: the fourth command.
    let row = Point::new(b.x + 5, b.y + 6);
    r.mouse(MouseKind::Move, row);
    assert_eq!(r.selected(), "Toggle theme");
    r.mouse(MouseKind::ScrollDown, row);
    assert_eq!(r.selected(), "Go to line", "the wheel moves the bar");
    r.mouse(MouseKind::Down(MouseButton::Left), row);
    assert_eq!(&*r.ran.borrow(), &["Toggle theme"]);
    assert!(r.popup().is_none());
}

/// Hover inside a scrolled list must not re-scroll it: the row under the
/// pointer is the row that lights.
#[test]
fn hovering_a_windowed_list_leaves_the_window_still() {
    let mut r = rig_with(VP, |p| p.max_visible(3));
    r.key(Key::End);
    let bottom = r.listed();
    assert_eq!(bottom, ["Toggle theme", "Go to line", "Close tab"]);
    let (_, b) = r.popup().unwrap();
    r.mouse(MouseKind::Move, Point::new(b.x + 5, b.y + 3));
    assert_eq!(r.listed(), bottom);
    assert_eq!(r.selected(), "Toggle theme");
    r.key(Key::Up);
    assert_eq!(r.listed(), ["Split right", "Toggle theme", "Go to line"]);
}

#[test]
fn app_chords_are_held_back_while_open_but_ctrl_c_is_not() {
    let mut r = rig();
    // `consumed` is what keeps the driver from dispatching the action.
    assert!(r.chord(Key::Char('s'), Mods::CTRL));
    assert!(r.key(Key::F(5)));
    assert!(!r.chord(Key::Char('c'), Mods::CTRL), "quit stays reachable");
    assert!(r.popup().is_some());
}

#[test]
fn hidden_actions_and_cramped_viewports() {
    let r = rig_with(VP, |p| p.hide("Open file").hide("Close tab"));
    assert_eq!(r.listed(), &NAMES[1..5]);
    let r = rig_with(VP, |p| NAMES.iter().fold(p, |p, n| p.hide(*n)));
    assert!(r.popup().is_none(), "nothing to list");

    assert!(rig_with(Size::new(60, 4), |p| p).popup().is_none());
    let mut r = rig_with(Size::new(16, 6), |p| p);
    let (_, b) = r.popup().expect("room for two commands");
    assert_eq!((b.w, b.h, b.y), (16, 6, 0));
    let rows = r.rows();
    assert!(
        rows.iter().all(|row| row.ends_with(['╮', '│', '┤', '╯'])),
        "labels stay inside the box: {rows:?}"
    );
    r.key(Key::End);
    assert_eq!(r.selected(), "Close tab", "the window reaches the last row");
}

/// The chosen action may open the palette again (or any popup): it runs
/// only after this one is gone.
#[test]
fn an_action_can_open_another_palette() {
    super::super::viewport::publish_viewport(VP);
    let overlays = Overlays::new();
    overlays.ensure_root(VP);
    let actions = Actions::new();
    let depth = Rc::new(std::cell::Cell::new(0));
    let (root, first) = create_root(|cx| {
        let (inner, ov, d) = (actions.clone(), overlays.clone(), depth.clone());
        actions.register("Again", None, move || {
            d.set(d.get() + 1);
            assert_eq!(ov.top_z(), 0, "the first palette is already gone");
            CommandPalette::new(&inner)
                .overlays(&ov)
                .open(cx)
                .expect("second");
        });
        CommandPalette::new(&actions)
            .overlays(&overlays)
            .open(cx)
            .expect("first")
    });
    overlays.dispatch(&UiEvent::Key(KeyEvent::plain(Key::Enter)));
    flush_effects();
    assert_eq!(depth.get(), 1);
    assert!(!first.is_open());
    assert!(overlays.top_z() > 0, "the second is up");
    root.dispose();
}
