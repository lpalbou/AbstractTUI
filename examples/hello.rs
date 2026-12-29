//! hello — the AbstractTUI hero snippet.
//!
//! A themed panel, a reactive line bound to a signal, quit on q or
//! Ctrl+C. The whole engine — raw terminal, damage-driven rendering,
//! fine-grained reactivity, themes — one import, under fifty lines.
//!
//! Try: `cargo run --example hello -- --theme rose-pine`
//! Docs: docs/getting-started.md § "Your first app".
//!
//! OWNER: DESIGN.

use abstracttui::prelude::*;

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("hello: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(80, 24));
    let quitter = app.quitter();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        let presses = cx.signal(0u32);

        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char(' ')), move |_| {
                presses.update(|n| *n += 1)
            })
            .child(dyn_view(LayoutStyle::default().grow(1.0), move || {
                let t = theme.get().tokens;
                Block::new()
                    .border(BorderKind::Rounded)
                    .title("hello")
                    .fill(t.surface)
                    .layout(LayoutStyle::column().gap(1).grow(1.0))
                    .child(Logo::new().tagline(true).element(&t).build())
                    .child(dyn_view(LayoutStyle::default(), move || {
                        text(format!("space pressed {} times", presses.get()))
                    }))
                    .child(text("space · count up      q · quit"))
                    .element(&t)
                    .build()
            }))
            .build()
    })?;
    app.run()
}
