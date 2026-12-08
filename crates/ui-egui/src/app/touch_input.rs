//! Touch screens (the web build on phones and tablets, [`crate::touch`]): the finger gestures on
//! the page and the taps the web shell's text input took, turned into input the page view reads.

use crate::{WordApp, touch};
use craft::ui::runtime::focus::{self, FocusTarget};

impl WordApp {
    /// Before each frame's input reaches egui (the web shell calls it ahead of
    /// `embed::before_input`): on a touch screen a finger on the page scrolls it, flings it on,
    /// taps and long-presses ([`crate::touch_gestures`]), and a tap the shell's text input took
    /// over the page clicks there or focuses the text field ([`touch::tap_text_zone`]).
    /// Elsewhere it does nothing.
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
            Some(touch::Tap::Field(id)) => {
                focus::request(ctx, FocusTarget::Id(id));
            }
            None => {}
        }
        if let Some(view) = page {
            self.gestures.wheel(raw, raw.predicted_dt, view.center());
        }
    }

    /// At the start of the drawn window's pass: the zones publish afresh, and a hardware keyboard
    /// typing on the page (a tablet's) has the page take the platform text input from now on, so
    /// its dead keys and input methods compose.
    pub(crate) fn touch_begin_pass(&mut self, ctx: &egui::Context) {
        touch::begin_pass(ctx);
        self.canvas.page_shown = false;
        let typed = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. } | egui::Event::Text(_))));
        if typed && self.page_focused(ctx) {
            touch::note_keyboard(ctx);
        }
    }

    /// At the end of the drawn window's pass: every text field drawn is a text zone, and until a
    /// tap on the page brought the on-screen keyboard up the page asks for no platform text input,
    /// so the browser doesn't focus the shell's input from script with no keyboard to show.
    pub(crate) fn touch_end_pass(&mut self, ctx: &egui::Context) {
        if !touch::touch_screen(ctx) {
            return;
        }
        touch::zone_text_fields(ctx, self.canvas.finger_view.filter(|_| self.canvas.page_shown));
        if !touch::page_takes_typing(ctx) && self.page_focused(ctx) {
            ctx.output_mut(|o| o.ime = None);
        }
    }

    fn page_focused(&self, ctx: &egui::Context) -> bool {
        self.canvas.shown.canvas.is_some_and(|id| focus::has(ctx, id))
    }
}
