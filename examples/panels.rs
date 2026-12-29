//! panels — the panel-chrome vocabulary on one screen.
//!
//! Demonstrates what makes a panel read as designed rather than
//! assembled: the five border families side by side (plain, rounded,
//! double, heavy, and the new DASHED — the quiet frame for secondary
//! surfaces), title and FOOTER text riding the strokes at every
//! alignment (footers are the conventional home for key hints), the
//! focus ring and the drop-shadow lift, the full `Justify`
//! vocabulary — Start/Center/End/SpaceBetween joined by SPACE-AROUND
//! and SPACE-EVENLY — distributing fixed chips inside a row, and
//! STROKE ACTIONS: the outer frame's `✎ edit` (top) and `⚙ settings` /
//! `? help` (bottom) are clickable runs riding the border itself —
//! click one (or Tab to the frame, then ←/→ + Enter) and the footer
//! reports it.
//!
//! Keys: t theme · q quit · Tab + ←/→ + Enter drive the stroke actions.
//!
//! Try: `cargo run --example panels`
//! Docs: docs/api.md § "Blocks, badges, separators".
//!
//! OWNER: DESIGN.

use abstracttui::prelude::*;

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("panels: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(110, 32));
    let quitter = app.quitter();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        // The outer frame's stroke actions report here; the footer text
        // reads it, so a click repaints the readout.
        let last_action = cx.signal(String::new());
        Element::new()
            .style(LayoutStyle::column().padding(Edges::all(1)))
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), move |_| {
                toggle_mode();
            })
            .child(dyn_view(LayoutStyle::default().grow(1.0), move || {
                let t = theme.get().tokens;

                // Row 1: the five border families.
                let family = |kind: BorderKind, name: &str| {
                    Block::new()
                        .border(kind)
                        .title(name)
                        .layout(LayoutStyle::column().grow(1.0).h(5))
                        .child(text(""))
                        .element(&t)
                        .build()
                };
                let borders = Element::new()
                    .style(LayoutStyle::row().gap(2).h(5))
                    .child(family(BorderKind::Plain, "plain"))
                    .child(family(BorderKind::Rounded, "rounded"))
                    .child(family(BorderKind::Double, "double"))
                    .child(family(BorderKind::Heavy, "heavy"))
                    .child(family(BorderKind::Dashed, "dashed"))
                    .build();

                // Row 2: stroke text at every station + ring and lift.
                let chrome = Element::new()
                    .style(LayoutStyle::row().gap(2).h(6))
                    .child(
                        Block::new()
                            .border(BorderKind::Rounded)
                            .title("left title")
                            .footer("right footer")
                            .layout(LayoutStyle::column().grow(1.0))
                            .child(text("titles ride the top stroke,"))
                            .child(text("footers the bottom — the home"))
                            .child(text("for key hints."))
                            .element(&t)
                            .build(),
                    )
                    .child(
                        Block::new()
                            .border(BorderKind::Rounded)
                            .title("centered")
                            .title_align(TitleAlign::Center)
                            .footer("centered too")
                            .footer_align(TitleAlign::Center)
                            .layout(LayoutStyle::column().grow(1.0))
                            .child(text("both strokes, centered."))
                            .element(&t)
                            .build(),
                    )
                    .child(
                        Block::new()
                            .border(BorderKind::Rounded)
                            .title("focused")
                            .focused(true)
                            .footer("border_focus ring")
                            .layout(LayoutStyle::column().grow(1.0))
                            .child(text("the focus ring ink."))
                            .element(&t)
                            .build(),
                    )
                    .child(
                        Block::new()
                            .border(BorderKind::Rounded)
                            .title("lifted")
                            .fill(t.surface)
                            .shadow(t.shadow_ground)
                            .footer("shadow + fill")
                            .layout(LayoutStyle::column().grow(1.0))
                            .child(text("a drop-shadow strip"))
                            .child(text("lifts the panel."))
                            .element(&t)
                            .build(),
                    )
                    .build();

                // Row 3: the justify vocabulary over fixed chips.
                let chip =
                    |label: &str, tone: Tone| Badge::new(label).tone(tone).element(&t).build();
                let spread = |justify: Justify, name: &str| {
                    Block::new()
                        .border(BorderKind::Dashed)
                        .title(name)
                        .layout(
                            LayoutStyle::row()
                                .justify(justify)
                                .align_items(Align::Center)
                                .grow(1.0)
                                .h(3),
                        )
                        .child(chip("one", Tone::Accent))
                        .child(chip("two", Tone::Info))
                        .child(chip("three", Tone::Ok))
                        .element(&t)
                        .build()
                };
                let justify = Element::new()
                    .style(LayoutStyle::column().gap(0))
                    .child(spread(Justify::SpaceBetween, "space-between"))
                    .child(spread(Justify::SpaceAround, "space-around"))
                    .child(spread(Justify::SpaceEvenly, "space-evenly"))
                    .child(spread(Justify::Center, "center"))
                    .build();

                let hit = last_action.get();
                let footer = if hit.is_empty() {
                    "t theme · q quit".to_string()
                } else {
                    format!("clicked: {hit} · t theme · q quit")
                };
                Block::new()
                    .border(BorderKind::Rounded)
                    .title("panel chrome")
                    .title_action("✎ edit", "edit")
                    .footer(footer)
                    .footer_action("⚙ settings", "settings")
                    .footer_action("? help", "help")
                    .on_action(move |_, id| last_action.set(id.to_string()))
                    .focusable()
                    .fill(t.surface)
                    .layout(
                        LayoutStyle::column()
                            .gap(1)
                            .padding(Edges::all(1))
                            .grow(1.0),
                    )
                    .child(borders)
                    .child(chrome)
                    .child(justify)
                    .element(&t)
                    .build()
            }))
            .build()
    })?;
    app.run()
}
