//! Touch screens (the web build on phones and tablets, [`crate::touch`]): the finger gestures on
//! the page and the taps the web shell's text input took, turned into input the page view reads.

use crate::{WordApp, touch};
use craft::ui::runtime::focus;

/// How far (points) a finger swipes sideways on Read Mode's columns to turn the page.
const READ_SWIPE: f32 = 50.0;

impl WordApp {
    /// Before each frame's input reaches egui (the web shell calls it ahead of
    /// `embed::before_input`): on a touch screen a finger on the page scrolls it, flings it on,
    /// taps and long-presses ([`crate::touch_gestures`]), a swipe on Read Mode's columns turns the
    /// page, and a tap the shell's text input took over the page or a text field clicks there
    /// ([`touch::tap_text_zone`]). Elsewhere it does nothing.
    pub fn touch_input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if !touch::touch_screen(ctx) {
            return;
        }
        // Only a page drawn last frame: File and the Start screen take their own fingers.
        let page = self.canvas.finger_view.filter(|_| self.canvas.page_shown);
        self.gestures.input(ctx, raw, page);
        match touch::take_tap(ctx) {
            Some(touch::Tap::Page(at)) => {
                self.gestures.tap(raw, at);
                self.canvas.focus_page_after_pass();
            }
            Some(touch::Tap::Field(at)) => self.gestures.tap(raw, at),
            None => {}
        }
        let scroll = self.gestures.take_scroll(raw.predicted_dt);
        if page.is_none() || !scroll.is_finite() {
            return;
        }
        if self.session.view.read_mode {
            self.read_swipe(scroll);
        } else if scroll != egui::Vec2::ZERO {
            // The finger's scroll moves the page view as far as the finger went (a wheel would scale it by the
            // user's wheel speed); the view keeps itself inside the document.
            let offset = &mut self.canvas.view.offset;
            *offset = (offset.0 - f64::from(scroll.x), offset.1 - f64::from(scroll.y));
            ctx.request_repaint();
        }
    }

    /// Read Mode: a finger swiped sideways turns the page once it lifts (no fling); a drag that
    /// turned into a pinch turns none.
    fn read_swipe(&mut self, scroll: egui::Vec2) {
        self.gestures.swipe += scroll;
        if self.gestures.pinching() {
            self.gestures.swipe = egui::Vec2::ZERO;
        }
        if self.gestures.scrolling() || self.gestures.swipe == egui::Vec2::ZERO {
            return;
        }
        let swipe = std::mem::take(&mut self.gestures.swipe);
        self.gestures.hit_edge();
        if swipe.x.abs() >= READ_SWIPE && swipe.x.abs() > swipe.y.abs() {
            // A swipe to the left (content moving left) turns forward; right to left text turns the other way.
            let forward = if crate::i18n::current().rtl() { swipe.x > 0.0 } else { swipe.x < 0.0 };
            let count = self.session.layout().pages.len();
            self.canvas.reading.turn(if forward { 1 } else { -1 }, count);
        }
    }

    /// At the start of the drawn window's pass: the zones publish afresh, and a hardware keyboard
    /// typing on the page (a tablet's), or a mouse clicking it, has the page take the platform text
    /// input from now on, so dead keys and input methods compose.
    pub(crate) fn touch_begin_pass(&mut self, ctx: &egui::Context) {
        touch::begin_pass(ctx);
        self.canvas.page_shown = false;
        if !touch::touch_screen(ctx) {
            return;
        }
        let typed = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. } | egui::Event::Text(_))));
        // A click no finger made (an iPad's trackpad): the web shell's input takes no pointer events then.
        let clicked = ctx.input(|i| {
            !i.any_touches()
                && !i.events.iter().any(|e| matches!(e, egui::Event::Touch { .. }))
                && i.events.iter().any(|e| {
                    matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, pos, .. }
                        if self.canvas.finger_view.is_some_and(|v| v.contains(*pos)))
                })
        }) && !self.gestures.finger()
            && self.gestures.idle();
        if (typed && self.page_focused(ctx)) || clicked {
            touch::note_keyboard(ctx);
        }
    }

    /// At the end of the drawn window's pass: every text field drawn is a text zone, and the page's
    /// platform text input follows the on-screen keyboard ([`touch::end_pass`]).
    pub(crate) fn touch_end_pass(&mut self, ctx: &egui::Context) {
        if !touch::touch_screen(ctx) {
            return;
        }
        touch::zone_text_fields(ctx, self.canvas.finger_view.filter(|_| self.canvas.page_shown));
        touch::end_pass(ctx, self.page_focused(ctx));
    }

    fn page_focused(&self, ctx: &egui::Context) -> bool {
        self.canvas.shown.canvas.is_some_and(|id| focus::has(ctx, id))
    }
}
