//! palette — every command one keystroke away, found by typing.
//!
//! Demonstrates [`CommandPalette`] over the [`Actions`] registry: the app
//! registers its commands once (name, optional chord, closure) and gets
//! both the chords and a searchable list of them. Typing filters by fuzzy
//! subsequence (`tln` finds "View: Toggle line numbers") with the matched
//! letters inked; the bar follows the arrows and the pointer alike; Enter
//! or a click closes the palette, then runs the command. Every command
//! here changes the note, the view or the status line, so you can see it
//! ran.
//!
//! Gestures:
//!   Ctrl+P            — open the palette
//!   type              — filter; Backspace widens it again
//!   ↑↓ Home End       — move the bar (so does the pointer)
//!   Enter / click     — run the command
//!   Escape / outside  — close without running anything
//!   Ctrl+Q            — quit (also a command)
//!
//! Try: `cargo run --example palette` (add `-- --theme rose-pine` to restyle)
//! Docs: docs/api.md § "app::CommandPalette — the searchable command list".
//!
//! OWNER: DESIGN.

use abstracttui::app::{current_viewport, Actions, Overlays};
use abstracttui::prelude::*;
use abstracttui::render::{Attrs, Style};

const PALETTE: &str = "Command palette";

const NOTE: [&str; 8] = [
    "# Release checklist",
    "tag the engine crate before the extensions",
    "run the size sweep on a slow machine",
    "refresh the screenshots",
    "ask for a second pair of eyes on the changelog",
    "check the install instructions from a clean shell",
    "announce it",
    "sleep",
];

/// The note and how it is shown: what the commands act on.
#[derive(Clone, Copy)]
struct Note {
    lines: Signal<Vec<String>>,
    current: Signal<usize>,
    numbers: Signal<bool>,
    status: Signal<String>,
}

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("palette: needs an interactive terminal — skipping cleanly");
        return Ok(());
    }
    // --theme <id> picks the starting theme (docs/theming.md lists them).
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--theme" {
            if let Some(id) = args.next() {
                set_theme_by_id(&id);
            }
        }
    }

    let mut app = App::new(Size::new(92, 26));
    let actions = app.actions();
    let overlays = app.overlays();
    let quitter = app.quitter();
    app.mount(move |cx| {
        let note = Note {
            lines: cx.signal(NOTE.map(String::from).to_vec()),
            current: cx.signal(1),
            numbers: cx.signal(true),
            status: cx.signal("Ctrl+P lists every command".into()),
        };
        register_commands(&actions, &overlays, cx, note, quitter);

        let theme = use_theme(cx);
        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)).gap(1))
            .child(dyn_view(
                LayoutStyle::default().grow(1.0).min_h(8),
                move || {
                    let t = theme.get().tokens;
                    Block::new()
                        .border(BorderKind::Rounded)
                        .title("checklist.md")
                        .footer("Ctrl+P commands · Ctrl+Q quit")
                        .fill(t.surface)
                        .layout(LayoutStyle::column().grow(1.0))
                        .child(note_view(note, &t))
                        .element(&t)
                        .build()
                },
            ))
            .child(dyn_view(LayoutStyle::line(1).shrink(0.0), move || {
                text(format!("status: {}", note.status.get()))
            }))
            .build()
    })?;
    app.run()
}

fn register_commands(actions: &Actions, ov: &Overlays, cx: Scope, note: Note, quitter: Quitter) {
    let ctrl = |c: char| Some(KeyChord::ctrl(Key::Char(c)));
    let say = move |what: &str| note.status.set(what.to_string());

    let (registry, overlays) = (actions.clone(), ov.clone());
    actions.register(PALETTE, ctrl('p'), move || {
        CommandPalette::new(&registry)
            .overlays(&overlays)
            .hide(PALETTE)
            .on_dismiss(move |why| {
                if why != DismissReason::Commit {
                    say("palette closed, nothing ran");
                }
            })
            .open(cx);
    });

    let overlays = ov.clone();
    actions.register("File: Save", ctrl('s'), move || {
        let n = note.lines.with_untracked(Vec::len);
        say(&format!("saved {n} lines"));
        Toast::ok(&overlays, cx, current_viewport(), "checklist.md saved");
    });
    actions.register("File: Revert to the original", None, move || {
        note.lines.set(NOTE.map(String::from).to_vec());
        say("reverted");
    });
    actions.register("Edit: Duplicate line", ctrl('d'), move || {
        let at = note.current.get_untracked();
        note.lines.update(|l| {
            if let Some(line) = l.get(at).cloned() {
                l.insert(at, line);
            }
        });
        say("duplicated the current line");
    });
    actions.register("Edit: Delete line", None, move || {
        let at = note.current.get_untracked();
        note.lines.update(|l| {
            if l.len() > 1 && at < l.len() {
                l.remove(at);
            }
        });
        let last = note.lines.with_untracked(Vec::len) - 1;
        note.current.set(at.min(last));
        say("deleted the current line");
    });
    actions.register("Edit: Sort lines", None, move || {
        note.lines.update(|l| l[1..].sort());
        say("sorted everything under the heading");
    });
    actions.register("Edit: Uppercase line", ctrl('u'), move || {
        let at = note.current.get_untracked();
        note.lines.update(|l| l[at] = l[at].to_uppercase());
        say("uppercased the current line");
    });
    actions.register("Go to first line", None, move || {
        note.current.set(0);
        say("line 1");
    });
    actions.register("Go to next line", ctrl('n'), move || {
        let last = note.lines.with_untracked(Vec::len) - 1;
        note.current.update(|c| *c = (*c + 1).min(last));
        say(&format!("line {}", note.current.get_untracked() + 1));
    });
    actions.register("Go to last line", None, move || {
        note.current.set(note.lines.with_untracked(Vec::len) - 1);
        say(&format!("line {}", note.current.get_untracked() + 1));
    });
    actions.register("View: Toggle line numbers", ctrl('l'), move || {
        note.numbers.update(|on| *on = !*on);
        say("toggled line numbers");
    });
    actions.register("View: Switch light and dark", ctrl('t'), move || {
        toggle_mode();
        say(&format!("theme: {}", current_theme().label));
    });
    actions.register("Quit", ctrl('q'), move || quitter.quit());
}

/// The note: optional line numbers, a bar on the current line.
fn note_view(note: Note, t: &TokenSet) -> View {
    let t = *t;
    dyn_view(LayoutStyle::column().grow(1.0), move || {
        let (lines, current, numbers) = (note.lines.get(), note.current.get(), note.numbers.get());
        Element::new()
            .style(LayoutStyle::column().grow(1.0))
            .draw(move |canvas, rect| {
                for (i, line) in lines.iter().enumerate().take(rect.h.max(0) as usize) {
                    let y = rect.y + i as i32;
                    let (fg, bg) = if i == current {
                        (t.selection_fg, t.selection_bg)
                    } else {
                        (t.text, t.surface)
                    };
                    let mut style = Style::new().fg(fg).bg(bg);
                    canvas.fill_styled(Rect::new(rect.x, y, rect.w, 1), ' ', &style);
                    let mut x = rect.x + 1;
                    if numbers {
                        let ink = if i == current { fg } else { t.text_faint };
                        canvas.print_styled(
                            Point::new(x, y),
                            &format!("{:>2}", i + 1),
                            &style.fg(ink),
                        );
                        x += 4;
                    }
                    if line.starts_with('#') {
                        style = style.attrs(Attrs::BOLD);
                    }
                    canvas.print_styled(Point::new(x, y), line, &style);
                }
            })
            .build()
    })
}
