//! The animated fold: Disclosure's body region when
//! [`motion`](super::Disclosure::motion) is set. `#[path]` sibling of
//! disclosure.rs (file-size split) — same widget, different file.
//!
//! The height is a [`reactive::animate`](crate::reactive::animate)
//! follower chasing a target signal: fold intent retargets it to 0,
//! unfold retargets it to the measured settled height (through the
//! 1-row mount threshold — mount small, measure, grow; never open at
//! the cap and shrink). The body stays MOUNTED through a fold flight
//! and unmounts when the follower lands, so per-generation state still
//! dies with the fold, exactly as the instant path's contract says.
//!
//! Always a [`Scroll`]: it is the measuring tool (extent signal) AND
//! the clipper (mid-flight overflow must not paint below the card).

use std::time::Duration;

use crate::anim::Easing;
use crate::base::Rgba;
use crate::layout::{Dimension, Edges, Style as LayoutStyle};
use crate::reactive::{animate, Scope, Signal};
use crate::render::Style;
use crate::theme::TokenSet;
use crate::ui::{dyn_view_scoped, Element, View};

use super::super::scroll::Scroll;

/// The flight lands when the follower is within this of its target —
/// `f32` rounding noise, not a tunable.
const LANDED: f32 = 0.05;

#[allow(clippy::too_many_arguments)]
pub(super) fn animated_body_region(
    cx: Scope,
    mut build: Box<dyn FnMut(Scope) -> View>,
    folded: Signal<bool>,
    extent: Signal<(i32, i32)>,
    cap: i32,
    motion: Duration,
    tokens: TokenSet,
    text_fg: Rgba,
    ground: Rgba,
) -> View {
    let mounted = cx.signal(!folded.get_untracked());
    // Seed the target at the mount-time state so the first effect run
    // is a no-op: a card mounted FOLDED must not arm a phantom 1→0
    // flight (fifty folded cards in a transcript would otherwise pace
    // frames for `motion` ms at mount, animating nothing).
    let target = cx.signal(if folded.get_untracked() { 0.0f32 } else { 1.0 });
    let rows = animate(cx, target, Easing::EaseOut, motion);

    // Intent + measurement drive the target. Unfolding mounts FIRST
    // (one row — the threshold that prevents the open-at-cap overshoot:
    // the body measures itself on the mount turn, and the flight aims
    // at the real height, monotonically).
    cx.effect_labeled("disclosure-fold-target", move || {
        if folded.get() {
            target.set_if_changed(0.0);
            return;
        }
        mounted.set_if_changed(true);
        let (mw, mh) = extent.get();
        let goal = if (mw, mh) == (0, 0) {
            1 // unmeasured: hold the threshold until Scroll publishes
        } else if cap > 0 {
            mh.min(cap).max(1)
        } else {
            mh.max(1)
        };
        target.set_if_changed(goal as f32);
    });

    // A landed fold unmounts the generation (state dies with the fold).
    cx.effect_labeled("disclosure-fold-land", move || {
        if folded.get() && rows.get() <= LANDED {
            mounted.set_if_changed(false);
        }
    });

    dyn_view_scoped(
        LayoutStyle::default()
            .width(Dimension::Percent(1.0))
            .shrink(0.0),
        move |gcx| {
            if !mounted.get() {
                return Element::new().build();
            }
            let body = build(gcx);
            let fill = Style::new().fg(text_fg).bg(ground);
            let scroll = Scroll::new(body)
                .extent_signal(extent)
                .scrollbar_auto_hide(true)
                .element(gcx, &tokens)
                .build();
            Element::new()
                .style_signal(move || {
                    let shown = rows.get().round().max(0.0) as i32;
                    LayoutStyle::column()
                        .width(Dimension::Percent(1.0))
                        .height(Dimension::Cells(shown))
                        .padding(Edges::hv(1, 0))
                        .shrink(0.0)
                })
                .draw(move |canvas, rect| {
                    canvas.fill_styled(rect, ' ', &fill);
                })
                .child(scroll)
                .build()
        },
    )
}
