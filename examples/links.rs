//! links — clickable hyperlinks end to end (backlog 1210 + 0165): a
//! markdown document whose links are REAL terminal hyperlinks (OSC 8,
//! where the terminal supports them) and REAL app events everywhere
//! else — clicking one fires `on_link`, which shows a toast naming the
//! activated URI (honest and testable: nothing opens a browser). URIs
//! stay opaque strings, so `file:`-style code references ride the same
//! channel as web URLs.
//!
//! Keys: click a link (toast names the URI) · hover previews it in the
//! footer · `t` theme · `q` quit.
//!
//! Try: hover a link first — the footer tells you what a click will do
//! before you commit; then click it.
//!
//! Docs: docs/backlog/proposed/app-widgets/0165_link_hit_testing.md
//! (and 1210 beside it — the widget-path OSC-8 door this demo rides).
//!
//! OWNER: DESIGN.

use std::time::Duration;

use abstracttui::prelude::*;
use abstracttui::theme::themes;
use abstracttui::widgets::MarkdownView;

const DOC: &str = "\
# links

Click a link — the app hears it (`on_link`) and shows a toast. Where
the terminal speaks OSC 8, the same spans are native hyperlinks too.

- the [abstracttui guide](https://example.org/guide) (a web URL)
- the [backlog item](https://example.org/backlog/0165)
- jump to [rich.rs:302](file:src/render/rich.rs:302) (a code reference)
- jump to [link.rs:1](file:src/ui/link.rs:1)

App-internal references work on EVERY terminal — activation is
app-side, so even a terminal with zero OSC 8 support delivers the
click. The engine treats URIs as opaque strings; the `file:` scheme
above is this app's own vocabulary.
";

fn main() -> abstracttui::base::Result<()> {
    if !abstracttui::term::have_tty() {
        println!("links: needs an interactive terminal — skipping cleanly");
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

    let mut app = App::new(Size::new(100, 30));
    let quitter = app.quitter();
    let overlays = app.overlays();
    app.mount(move |cx| {
        let theme = use_theme(cx);
        let viewport = use_viewport(cx);
        let theme_ix = cx.signal(0usize);
        // The hover affordance: `on_link_hover` keeps this truthful —
        // Some(uri) over a link, None off it. The footer previews it.
        let hovered = cx.signal(Option::<String>::None);

        let toast_overlays = overlays.clone();
        let on_link = move |uri: &str| {
            Toast::show(
                &toast_overlays,
                cx,
                viewport.get_untracked(),
                format!("open {uri}"),
                Duration::from_secs(4),
            );
        };

        Element::new()
            .style(LayoutStyle::column())
            .shortcut(KeyChord::plain(Key::Char('q')), move |_| quitter.quit())
            .shortcut(KeyChord::plain(Key::Char('t')), move |_| {
                theme_ix.update(|i| *i = (*i + 1) % themes().len());
                set_theme_by_id(themes()[theme_ix.get_untracked()].id);
            })
            // basis 0 beside grow: the document's intrinsic height must
            // never crush the fixed footer row (backlog 0185).
            .child(dyn_view(
                LayoutStyle::default()
                    .grow(1.0)
                    .basis(Dimension::Cells(0)),
                move || {
                    let t = theme.get().tokens;
                    let fire = on_link.clone();
                    MarkdownView::new(DOC)
                        .on_link(move |uri| fire(uri))
                        .layout(
                            LayoutStyle::default()
                                .grow(1.0)
                                .basis(Dimension::Cells(0)),
                        )
                        .element(&t)
                        .on_link_hover(move |_ctx, uri| {
                            hovered.set(uri.map(str::to_string));
                        })
                        .build()
                },
            ))
            // Footer hint line: fixed one-row lane (load-bearing with
            // the basis(Cells(0)) above — backlog 0185).
            .child(dyn_view(LayoutStyle::line(1), move || {
                let t = theme.get().tokens;
                let label = theme.get().label;
                let hint = match hovered.get() {
                    Some(uri) => format!("open {uri} · click to activate"),
                    None => format!("{label} · click a link · t theme · q quit"),
                };
                Element::new()
                    .style(LayoutStyle::line(1))
                    .draw(move |canvas, rect| {
                        canvas.print(rect.origin(), &hint, t.text_muted, Rgba::TRANSPARENT);
                    })
                    .build()
            }))
            .build()
    })?;
    app.run()
}
