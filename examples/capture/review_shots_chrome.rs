//! Review shots, second half: testing, design polish, splits and trees, links,
//! menus and the command palette. Same script conventions as
//! `review_shots.rs`.

use crate::Shot;

pub(super) const CHROME_SHOTS: &[Shot] = &[
    // ------------------------------------------- 9 · testing + capture
    Shot {
        name: "screenshot--initial",
        example: "screenshot",
        cols: 80,
        rows: 24,
        steps: &[(1500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "screenshot--captured",
        example: "screenshot",
        cols: 80,
        rows: 24,
        steps: &[(1500, "s"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "caps--report",
        example: "caps",
        cols: 100,
        rows: 30,
        steps: &[(2500, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------- 10 · design polish
    Shot {
        name: "toasts--legend",
        example: "toasts",
        cols: 90,
        rows: 26,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "toasts--stacked",
        example: "toasts",
        cols: 90,
        rows: 26,
        // A burst of three, then the long wrapped error: four chips
        // resting in the stack at capture time.
        steps: &[(1800, "b"), (300, "l"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "panels--chrome",
        example: "panels",
        cols: 110,
        rows: 32,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "panels--stroke-action",
        example: "panels",
        cols: 110,
        rows: 32,
        // Click the `⚙ settings` run riding the outer frame's BOTTOM
        // stroke (SGR press + release on the run): the footer readout
        // reports the id — stroke actions click like StatusBar items.
        steps: &[(1800, "\x1b[<0;93;31M\x1b[<0;93;31m"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--selected",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // One Tab: focus lands in the sessions list; its pane wears
        // the heavy ring, the other three rest rounded.
        steps: &[(1800, "\t"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--ring-holds",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // Three Tabs: focus is on the SECOND input inside the settings
        // pane — the ring held steady across the inner move.
        steps: &[(1800, "\t\t\t"), (400, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "pane_focus--click-selects",
        example: "pane_focus",
        cols: 100,
        rows: 28,
        // No Tab at all: one SGR mouse press (+release) on DEAD SPACE
        // inside the settings pane (row 10, col 70 — below the
        // checkbox) selects the pane via click-to-focus; the ring
        // lights and the footer names it.
        steps: &[(1800, "\x1b[<0;70;10M\x1b[<0;70;10m"), (400, "\x03")],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 10 · splits
    Shot {
        name: "splits--workspace",
        example: "splits",
        cols: 100,
        rows: 28,
        // At rest: sessions | (notes / log), both dividers where the
        // app's two position signals put them (30 cells, half).
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "splits--dragged",
        example: "splits",
        cols: 100,
        rows: 28,
        // SGR press ON the vertical divider (col 32 — board padding 1 +
        // the 30-cell sessions pane), drag it 10 cells left through two
        // motion steps (the pointer leaves the strip; capture keeps
        // resizing), release: sessions narrows to 20 cells, the nested
        // right split absorbs the width, the footer counts along.
        steps: &[
            (1800, "\x1b[<0;32;14M"),
            (250, "\x1b[<32;27;14M"),
            (250, "\x1b[<32;22;14M"),
            (250, "\x1b[<0;22;14m"),
            (500, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 10 · tree
    Shot {
        name: "tree--expanded",
        example: "tree",
        cols: 100,
        rows: 30,
        // Tab focuses the tree; Right expands src; Down+Right steps to
        // widgets and expands it (the lazy loader runs here).
        steps: &[(1800, "\t\x1b[C"), (300, "\x1b[B\x1b[C"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "tree--opened",
        example: "tree",
        cols: 100,
        rows: 30,
        // Expand src, browse down to lib.rs (a leaf), Enter opens it in
        // the preview pane.
        steps: &[
            (1800, "\t\x1b[C"),
            (300, "\x1b[B\x1b[B\x1b[B"),
            (300, "\r"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------ 9 · links
    Shot {
        name: "links--initial",
        example: "links",
        cols: 100,
        rows: 30,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "links--clicked",
        example: "links",
        cols: 100,
        rows: 30,
        // SGR left press + release on the "backlog item" link (1-based
        // cell coordinates, row 7 col 11): the click fires `on_link`,
        // whose toast stays staged for the capture.
        steps: &[(1800, "\x1b[<0;11;7M\x1b[<0;11;7m"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    // ------------------------------------------------------- 10 · menu
    Shot {
        name: "menu--initial",
        example: "menu",
        cols: 84,
        rows: 24,
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--open",
        example: "menu",
        cols: 84,
        rows: 24,
        // SGR right press + release on the second file row (1-based
        // col 10, row 4): `on_context_menu` opens the owned action
        // menu at the pointer, staged for the capture.
        steps: &[(1800, "\x1b[<2;10;4M\x1b[<2;10;4m"), (700, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--hovered",
        example: "menu",
        cols: 84,
        rows: 24,
        // Open the menu on row 2, then an SGR motion event (button 35)
        // over the THIRD action: the highlight bar follows the pointer.
        steps: &[
            (1800, "\x1b[<2;10;4M\x1b[<2;10;4m"),
            (500, "\x1b[<35;14;7M"),
            (500, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    Shot {
        name: "menu--acted",
        example: "menu",
        cols: 84,
        rows: 24,
        // Menu on the protected row (Delete renders faint), Escape,
        // then menu on row 2 and Enter: "Open" commits — the status
        // line and toast carry the result.
        steps: &[
            (1800, "\x1b[<2;10;5M\x1b[<2;10;5m"),
            (500, "\x1b"),
            (300, "\x1b[<2;10;4M\x1b[<2;10;4m"),
            (300, "\r"),
            (600, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    // ---------------------------------------------------- 10 · palette
    Shot {
        name: "palette--open",
        example: "palette",
        cols: 92,
        rows: 26,
        steps: &[(1800, "\x10"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "palette--filtered",
        example: "palette",
        cols: 92,
        rows: 26,
        // "li" ranks "line" and "light" by word start; matched letters
        // are inked. One Down shows the bar over a matched row.
        steps: &[(1800, "\x10"), (400, "li"), (300, "\x1b[B"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "palette--no-match",
        example: "palette",
        cols: 92,
        rows: 26,
        steps: &[(1800, "\x10"), (400, "deploy"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "palette--ran",
        example: "palette",
        cols: 92,
        rows: 26,
        // "sort" + Enter: the palette is gone, the note is sorted and
        // the status line says so.
        steps: &[(1800, "\x10"), (400, "sort"), (300, "\r"), (600, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "palette--hovered-light",
        example: "palette",
        cols: 92,
        rows: 26,
        // A light theme, with buttonless pointer motion over a row.
        steps: &[(1800, "\x10"), (500, "\x1b[<35;40;12M"), (600, "\x03")],
        args: &["--theme", "catppuccin-latte"],
        env: &[],
    },
    // ------------------------------- 12 · the 0.13 professional themes
    // One component-dense surface per new theme: the token audits
    // prove the math, these prove the picture — panel chrome, popup
    // chrome (border_raised + selection + hover), palette, semantic
    // toasts, workspace splits.
    Shot {
        name: "theme--graphite-panels",
        example: "panels",
        cols: 110,
        rows: 32,
        steps: &[(1800, "\x03")],
        args: &["--theme", "abstract-graphite"],
        env: &[],
    },
    Shot {
        name: "theme--oxford-menu",
        example: "menu",
        cols: 84,
        rows: 24,
        // Right-click opens the menu, then pointer motion over the
        // third action: box, bar and hover-follow in the new theme.
        steps: &[
            (1800, "\x1b[<2;10;4M\x1b[<2;10;4m"),
            (500, "\x1b[<35;14;7M"),
            (500, "\x03"),
        ],
        args: &["--theme", "abstract-oxford"],
        env: &[],
    },
    Shot {
        name: "theme--pine-palette",
        example: "palette",
        cols: 92,
        rows: 26,
        steps: &[(1800, "\x10"), (600, "\x03")],
        args: &["--theme", "abstract-pine"],
        env: &[],
    },
    Shot {
        name: "theme--porcelain-toasts",
        example: "toasts",
        cols: 90,
        rows: 26,
        // A burst of three plus the long error: all semantic tones on
        // the neutral light ground.
        steps: &[(1800, "b"), (300, "l"), (600, "\x03")],
        args: &["--theme", "abstract-porcelain"],
        env: &[],
    },
    Shot {
        name: "theme--sage-splits",
        example: "splits",
        cols: 100,
        rows: 28,
        steps: &[(1800, "\x03")],
        args: &["--theme", "abstract-sage"],
        env: &[],
    },
    // --------------------------------------------------- 12 · windows
    Shot {
        name: "windows--three",
        example: "windows",
        cols: 120,
        rows: 36,
        // At rest: feed, notes and health windows over the page, the
        // last-opened (health) active with the lit header.
        steps: &[(1800, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "windows--drag",
        example: "windows",
        cols: 120,
        rows: 36,
        // Press the FEED window's header (row 3, col 20) and drag it
        // down-right in three motion steps; capture MID-DRAG (no
        // release): the feed is raised above notes and follows the
        // pointer — the capture-routing proof, visually.
        steps: &[
            (1800, "\x1b[<0;20;3M"),
            (120, "\x1b[<32;40;8M"),
            (120, "\x1b[<32;60;14M"),
            (120, "\x1b[<32;72;20M"),
            (400, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    Shot {
        name: "windows--minimized",
        example: "windows",
        cols: 120,
        rows: 36,
        // Click `─` on the HEALTH window (header row 5; minimize slot
        // starts at local x=35 → col 102): it collapses to its header
        // bar; the page shows through where its body was.
        steps: &[(1800, "\x1b[<0;113;5M\x1b[<0;113;5m"), (500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "windows--maximized",
        example: "windows",
        cols: 120,
        rows: 36,
        // Click `□` on the NOTES window (header row 10; maximize slot
        // at local x=39 → col 70): it fills the viewport over everything.
        steps: &[(1800, "\x1b[<0;70;10M\x1b[<0;70;10m"), (500, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "windows--resized",
        example: "windows",
        cols: 120,
        rows: 36,
        // Press the NOTES window's south-east corner (col 74, row 23)
        // and drag to (96, 28): the frame grows on both axes, raised
        // above its siblings, form intact at the new size.
        steps: &[
            (1800, "\x1b[<0;74;23M"),
            (120, "\x1b[<32;85;24M"),
            (120, "\x1b[<32;96;28M"),
            (120, "\x1b[<0;96;28m"),
            (400, "\x03"),
        ],
        args: &[],
        env: &[],
    },
    Shot {
        name: "windows--pointer-grip",
        example: "windows",
        cols: 120,
        rows: 36,
        // Hover (no press) the NOTES window's south-east corner: on a
        // terminal without OSC 22 the software pointer patches the cell
        // — the corner glyph becomes a reversed `↘` resize arrow.
        steps: &[(1800, "\x1b[<35;74;23M"), (400, "\x03")],
        args: &["--software-pointer"],
        env: &[],
    },
    Shot {
        name: "windows--pointer-header",
        example: "windows",
        cols: 120,
        rows: 36,
        // Hover the NOTES window's header drag surface: the cell under
        // the pointer shows the reversed `+` move cross.
        steps: &[(1800, "\x1b[<35;40;10M"), (400, "\x03")],
        args: &["--software-pointer"],
        env: &[],
    },
    Shot {
        name: "windows--fold-motion",
        example: "windows",
        cols: 120,
        rows: 36,
        // Click the health window's "details" disclosure header and
        // capture ~90ms into its 160ms flight: the body is mid-grow —
        // the animated fold, caught between 0 and its settled height.
        steps: &[(1800, "\x1b[<0;85;12M\x1b[<0;85;12m"), (90, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "iso",
        example: "iso",
        cols: 100,
        rows: 30,
        // The island sandbox at rest: terrain diamonds with elevation,
        // trees, walkers mid-stroll, the stats line.
        steps: &[(2200, "\x03")],
        args: &[],
        env: &[],
    },
    Shot {
        name: "iso--sculpt",
        example: "iso",
        cols: 100,
        rows: 30,
        // Hover the island center (software pointer: the hover face
        // lights up), raise the tile three clicks — a rock summit
        // grows under the pointer — then DRAG-sculpt a ridge: press
        // and sweep south, raising a line of tiles in one stroke
        // (each raise rebuilds the view mid-gesture; the drag must
        // survive it — the adversarial-review P1).
        steps: &[
            (1800, "\x1b[<35;50;14M"),
            (250, "\x1b[<0;50;14M\x1b[<0;50;14m"),
            (120, "\x1b[<0;50;14M\x1b[<0;50;14m"),
            (120, "\x1b[<0;50;14M\x1b[<0;50;14m"),
            (150, "\x1b[<0;40;20M"),
            (80, "\x1b[<32;44;21M"),
            (80, "\x1b[<32;48;22M"),
            (80, "\x1b[<32;52;23M"),
            (80, "\x1b[<0;52;23m"),
            (400, "\x03"),
        ],
        args: &["--software-pointer"],
        env: &[],
    },
];
