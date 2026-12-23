//! A finger on the page (touch screens only, `touch::touch_screen`): a drag scrolls the document
//! and flings it on, a tap clicks, and a long press selects the word under the finger, a drag on
//! from there extending the selection (lifted without moving, the context menu opens on it).
//!
//! eframe (and the web shell for touches on its text input, `touch::finger_events`) reports a
//! finger as a primary press and touch events. [`Gestures::input`] reads them in `raw_input_hook`
//! before egui does: a single finger that lands on the page has its pointer events held back from
//! egui and replaced by what it turned into. Its touch events still reach egui (a single touch
//! does nothing there, and eframe goes on reporting a finger egui has a touch for, wherever it
//! moves), except during a long press, which egui follows as a pointer press instead (its own long
//! touch would open the menu). Two fingers go to egui as touches (a pinch zooms). In Read Mode a
//! swipe turns the page (`canvas`). Anything else (a
//! mouse, a pen, a finger on the ribbon, a pane or a dialog, whose scroll areas drag-scroll by
//! themselves) passes untouched.

use std::collections::VecDeque;

use egui::{Event, PointerButton, Pos2, TouchId, TouchPhase, Vec2};

/// How far (points) a finger may move and still tap or long-press (the web shell uses it too).
pub const SLOP: f32 = 8.0;
/// How long after a tap, and how close to it, a second one makes a double tap (seconds, points).
const DOUBLE_TAP_S: f64 = 0.5;
const DOUBLE_TAP_PT: f32 = 24.0;
/// Most fingers of a pinch followed.
const MAX_FINGERS: usize = 10;
/// Most frames of synthesised input waiting (a tap's release, a long press's clicks).
const MAX_QUEUED: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Idle,
    /// Down, not yet moved: a tap, a drag or a long press to be.
    Pending {
        id: TouchId,
        start: Pos2,
        at: f64,
    },
    /// Scrolling the page with the finger.
    Scroll {
        id: TouchId,
        last: Pos2,
    },
    /// A long press: the word is selected and the finger drags the selection on.
    Hold {
        id: TouchId,
        start: Pos2,
        moved: bool,
    },
    /// Two fingers or more (egui sees their touches, `Gestures::pinch`); until the last lifts.
    Multi,
    /// Not ours (a pen, a finger off the page): passes through until it lifts.
    Pass {
        id: TouchId,
        at: Pos2,
    },
}

/// The finger gestures on the page, and the scroll they give it.
#[derive(Debug)]
pub struct Gestures {
    phase: Phase,
    /// Input for the coming frames, one entry per frame (a click's release goes a frame after its
    /// press, so the page sees a click).
    queue: VecDeque<Vec<Event>>,
    /// Scroll not yet applied (screen points, positive = content moves down/right).
    scroll: Vec2,
    momentum: crate::touch_momentum::Momentum,
    /// A primary press passed through to egui and isn't released yet (a pen's), and whether one was
    /// before this frame (a finger's own press comes in the frame of its touch).
    pointer_down: bool,
    down_before: bool,
    /// The input clock, for a platform that reports none (tests).
    clock: f64,
    /// This frame's pointer input came from a finger.
    finger: bool,
    /// The fingers of a pinch egui has touches for, and where they landed.
    pinch: Vec<(TouchId, Pos2)>,
    /// Where and when the last tap clicked.
    last_tap: Option<(Pos2, f64)>,
    /// Read Mode: the sideways swipe of the finger on the columns so far.
    pub(crate) swipe: Vec2,
}

impl Default for Gestures {
    fn default() -> Self {
        Gestures {
            phase: Phase::Idle,
            queue: VecDeque::new(),
            scroll: Vec2::ZERO,
            momentum: Default::default(),
            pointer_down: false,
            down_before: false,
            clock: 0.0,
            finger: false,
            pinch: Vec::new(),
            last_tap: None,
            swipe: Vec2::ZERO,
        }
    }
}

impl Gestures {
    /// Rewrites this frame's input on a touch screen. `page`: the page's viewport (screen points)
    /// last frame, where a finger is ours if nothing lies over it.
    pub fn input(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput, page: Option<egui::Rect>) {
        let now = raw.time.unwrap_or(self.clock + f64::from(raw.predicted_dt));
        self.clock = now;
        // Pens (an iPad's Pencil also sends touches) select as with a mouse.
        let stylus: Vec<TouchId> = ctx.data_mut(|d| d.remove_temp::<Vec<TouchId>>(egui::Id::unique(STYLUS))).unwrap_or_default();
        let (hold, ours) = (ctx.options(|o| o.input_options.max_click_duration), |p: Pos2| {
            page.is_some_and(|r| r.contains(p)) && ctx.layer_id_at(p).is_none_or(|l| l.order == egui::Order::Background)
        });
        // Nothing takes a fling while the page isn't shown (File, the Start screen).
        if page.is_none() {
            self.momentum.cancel();
        }
        // A finger alone on the screen: a touch still followed lost its end (lifted where nothing
        // reported it), and is done.
        let alone = ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique(ALONE))).unwrap_or(false);
        let mut out = if alone { self.abandon() } else { self.queue.pop_front().unwrap_or_default() };
        self.down_before = self.pointer_down;
        self.finger = !out.is_empty();
        // Where this frame's own pointer events went in `out`: a finger's comes just before its touch.
        let mut pointer_at = Vec::new();
        for event in std::mem::take(&mut raw.events) {
            match event {
                Event::Touch { id, phase, pos, .. } if phase == TouchPhase::Start && stylus.contains(&id) && self.phase == Phase::Idle => {
                    self.phase = Phase::Pass { id, at: pos };
                    out.push(event);
                }
                Event::Touch { id, phase, pos, .. } => {
                    self.touch(&mut out, &mut pointer_at, event.clone(), id, phase, pos, &ours);
                    // Pointer events before another finger's touch are that finger's.
                    pointer_at.clear();
                }
                Event::PointerButton { .. } | Event::PointerMoved(_) | Event::PointerGone if self.holds_pointer() => {}
                Event::PointerButton { button: PointerButton::Primary, pressed, .. } => {
                    self.pointer_down = pressed;
                    // Released (a finger passing through lifted): a finger landing after it in
                    // this frame isn't a pen's.
                    self.down_before &= pressed;
                    pointer_at.push(out.len());
                    out.push(event);
                }
                Event::PointerButton { .. } | Event::PointerMoved(_) | Event::PointerGone => {
                    pointer_at.push(out.len());
                    out.push(event);
                }
                _ => out.push(event),
            }
        }
        // Held still long enough: a long press, which selects the word (a double click held down).
        if let Phase::Pending { id, start, at } = self.phase {
            if now - at >= hold {
                self.phase = Phase::Hold { id, start, moved: false };
                // egui follows it as a pointer press from now on: its touch ends.
                out.push(touch_event(id, TouchPhase::Cancel, start));
                self.click(&mut out, start, PointerButton::Primary);
                self.later(vec![press(start, PointerButton::Primary, true)]);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((hold - (now - at)).clamp(0.0, 10.0)));
            }
        }
        // A coast goes on by itself; a finger resting on the page sends its own events.
        if !self.queue.is_empty() || (self.momentum.is_active() && !self.scrolling() && page.is_some()) {
            ctx.request_repaint();
        }
        let held = matches!(self.phase, Phase::Hold { .. });
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(HELD), held));
        raw.events = out;
    }

    /// Drops the gesture in progress; returns the input that ends what egui was told of it.
    fn abandon(&mut self) -> Vec<Event> {
        let ended = match self.phase {
            Phase::Pending { id, start: at, .. } | Phase::Scroll { id, last: at } => vec![touch_event(id, TouchPhase::Cancel, at)],
            Phase::Hold { start, .. } => vec![press(start, PointerButton::Primary, false), Event::PointerGone],
            // A finger passing through may have pressed egui's pointer (eframe's own events): released too,
            // or the next finger on the page would pass through instead of scrolling.
            Phase::Pass { id, at } if self.pointer_down => {
                vec![touch_event(id, TouchPhase::Cancel, at), press(at, PointerButton::Primary, false), Event::PointerGone]
            }
            Phase::Pass { id, at } => vec![touch_event(id, TouchPhase::Cancel, at)],
            Phase::Multi => self.pinch.iter().map(|(id, at)| touch_event(*id, TouchPhase::Cancel, *at)).collect(),
            Phase::Idle => Vec::new(),
        };
        // What was queued still goes to egui (a click's release), ahead of the ends.
        let queued: Vec<Event> = self.queue.drain(..).flatten().collect();
        if matches!(self.phase, Phase::Pass { .. }) {
            self.pointer_down = false;
        }
        self.pinch.clear();
        self.momentum.cancel();
        self.phase = Phase::Idle;
        queued.into_iter().chain(ended).collect()
    }

    /// The finger is dragging the page (a swipe, in Read Mode).
    pub fn scrolling(&self) -> bool {
        matches!(self.phase, Phase::Scroll { .. })
    }

    /// Two fingers or more are on the page (a pinch, which is no swipe).
    pub fn pinching(&self) -> bool {
        self.phase == Phase::Multi
    }

    /// The scroll for this frame (`dt` seconds after the last): what the finger moved, or the fling
    /// after it lifted.
    pub fn take_scroll(&mut self, dt: f32) -> Vec2 {
        let moved = std::mem::take(&mut self.scroll);
        if matches!(self.phase, Phase::Scroll { .. }) {
            // Also a frame without movement: fingers that rest before lifting don't fling.
            self.momentum.feed(moved, dt);
            moved
        } else {
            moved + self.momentum.tick(dt)
        }
    }

    /// A tap the web shell's text input took over the page: a click there, its release next frame.
    pub(crate) fn tap(&mut self, raw: &mut egui::RawInput, at: Pos2) {
        self.click(&mut raw.events, at, PointerButton::Primary);
    }

    /// The page can scroll no farther: stop the fling.
    pub fn hit_edge(&mut self) {
        self.momentum.cancel();
    }

    /// No finger is on the page, and none is being followed.
    pub fn idle(&self) -> bool {
        self.phase == Phase::Idle && self.queue.is_empty()
    }

    /// This frame's pointer input stands for a finger (no mouse click).
    pub fn finger(&self) -> bool {
        self.finger
    }

    /// The finger's own pointer events (from eframe, or the web shell) don't reach egui.
    fn holds_pointer(&self) -> bool {
        matches!(self.phase, Phase::Pending { .. } | Phase::Scroll { .. } | Phase::Hold { .. } | Phase::Multi)
    }

    #[allow(clippy::too_many_arguments)]
    fn touch(
        &mut self,
        out: &mut Vec<Event>,
        pointer_at: &mut Vec<usize>,
        event: Event,
        id: TouchId,
        phase: TouchPhase,
        pos: Pos2,
        ours: &dyn Fn(Pos2) -> bool,
    ) {
        if phase == TouchPhase::Start {
            // A new touch stops a fling.
            self.momentum.cancel();
        }
        match (self.phase, phase) {
            (Phase::Idle, TouchPhase::Start) if !self.down_before && ours(pos) => {
                // The finger's press may have come just before its touch, in this frame (only that:
                // not the input that ends a gesture dropped this frame, nor a queued release).
                for at in pointer_at.drain(..).rev() {
                    if at < out.len() {
                        out.remove(at);
                    }
                }
                self.pointer_down = false;
                self.phase = Phase::Pending { id, start: pos, at: self.clock };
                out.push(event);
            }
            (Phase::Idle, TouchPhase::Start) => {
                self.phase = Phase::Pass { id, at: pos };
                out.push(event);
            }
            (Phase::Pass { id: own, .. }, TouchPhase::End | TouchPhase::Cancel) if own == id => {
                self.phase = Phase::Idle;
                out.push(event);
            }
            (Phase::Pass { .. } | Phase::Idle, _) => out.push(event),
            // A second finger: a pinch, which egui reads from the touches.
            (
                Phase::Pending { id: first, start: at, .. } | Phase::Scroll { id: first, last: at } | Phase::Hold { id: first, start: at, .. },
                TouchPhase::Start,
            ) => {
                // egui has the first finger's touch, but for a long press's.
                if let Phase::Hold { .. } = self.phase {
                    self.now_or_later(out, vec![press(at, PointerButton::Primary, false), Event::PointerGone]);
                    out.push(touch_event(first, TouchPhase::Start, at));
                }
                out.push(event);
                self.scroll = Vec2::ZERO;
                self.pinch = vec![(first, at), (id, pos)];
                self.phase = Phase::Multi;
                self.point_at_pinch(out);
            }
            (Phase::Multi, TouchPhase::Start) => {
                if self.pinch.len() < MAX_FINGERS {
                    self.pinch.push((id, pos));
                }
                out.push(event);
                self.point_at_pinch(out);
            }
            (Phase::Multi, TouchPhase::End | TouchPhase::Cancel) => {
                self.pinch.retain(|(own, _)| *own != id);
                out.push(event);
                if self.pinch.is_empty() {
                    self.phase = Phase::Idle;
                    self.now_or_later(out, vec![Event::PointerGone]);
                }
            }
            (Phase::Multi, _) => {
                if let Some(finger) = self.pinch.iter_mut().find(|(own, _)| *own == id) {
                    finger.1 = pos;
                }
                out.push(event);
                self.point_at_pinch(out);
            }
            (Phase::Pending { id: own, start, .. }, TouchPhase::Move) if own == id => {
                out.push(event);
                if (pos - start).length() > SLOP {
                    // Scrolling from where the finger landed, so the page stays under it.
                    self.scroll += pos - start;
                    self.phase = Phase::Scroll { id, last: pos };
                }
            }
            (Phase::Pending { id: own, start, .. }, TouchPhase::End) if own == id => {
                out.push(event);
                self.phase = Phase::Idle;
                self.click(out, start, PointerButton::Primary);
            }
            (Phase::Scroll { id: own, last }, TouchPhase::Move) if own == id => {
                out.push(event);
                self.scroll += pos - last;
                self.phase = Phase::Scroll { id, last: pos };
            }
            (Phase::Scroll { id: own, .. }, TouchPhase::End) if own == id => {
                out.push(event);
                self.phase = Phase::Idle;
                self.momentum.release();
            }
            (Phase::Hold { id: own, start, moved }, TouchPhase::Move) if own == id => {
                self.phase = Phase::Hold { id, start, moved: moved || (pos - start).length() > SLOP };
                self.now_or_later(out, vec![Event::PointerMoved(pos)]);
            }
            (Phase::Hold { id: own, moved, .. }, TouchPhase::End | TouchPhase::Cancel) if own == id => {
                self.phase = Phase::Idle;
                self.now_or_later(out, vec![press(pos, PointerButton::Primary, false)]);
                // Lifted where it was pressed: the context menu, on the word.
                if !moved && phase == TouchPhase::End {
                    self.later(vec![press(pos, PointerButton::Secondary, true)]);
                    self.later(vec![press(pos, PointerButton::Secondary, false), Event::PointerGone]);
                } else {
                    self.later(vec![Event::PointerGone]);
                }
            }
            // A cancelled touch (the web shell's tap, which its text input takes) does nothing.
            (Phase::Pending { id: own, .. } | Phase::Scroll { id: own, .. }, TouchPhase::Cancel) if own == id => {
                out.push(event);
                self.phase = Phase::Idle;
                self.momentum.cancel();
            }
            _ => {}
        }
    }

    /// The pointer between the pinch's fingers: the page zooms only under the pointer, and keeps
    /// the point there in place (the fingers' own pointer events are held back).
    fn point_at_pinch(&mut self, out: &mut Vec<Event>) {
        let n = self.pinch.len().max(1) as f32;
        let centre = self.pinch.iter().fold(Vec2::ZERO, |sum, (_, at)| sum + at.to_vec2()) / n;
        self.now_or_later(out, vec![Event::PointerMoved(centre.to_pos2())]);
    }

    /// A press now and its release next frame (the page sees one click per frame). A tap close to
    /// the last one, soon after it, lands where that one did: fingers miss by more than a mouse,
    /// and the page counts a double click only within a few points.
    fn click(&mut self, out: &mut Vec<Event>, at: Pos2, button: PointerButton) {
        let at = match self.last_tap {
            Some((last, when)) if button == PointerButton::Primary && self.clock - when <= DOUBLE_TAP_S && last.distance(at) <= DOUBLE_TAP_PT => last,
            _ => at,
        };
        if button == PointerButton::Primary {
            self.last_tap = Some((at, self.clock));
        }
        self.now_or_later(out, vec![Event::PointerMoved(at), press(at, button, true)]);
        self.later(vec![press(at, button, false)]);
    }

    /// Events for this frame, after those still queued.
    fn now_or_later(&mut self, out: &mut Vec<Event>, events: Vec<Event>) {
        self.finger = true;
        match self.queue.back_mut() {
            Some(last) => last.extend(events),
            None => out.extend(events),
        }
    }

    /// Events for a frame after the queued ones.
    fn later(&mut self, events: Vec<Event>) {
        if self.queue.len() < MAX_QUEUED {
            self.queue.push_back(events);
        }
    }
}

/// Whether a long press holds the page (the web shell then takes the finger for no tap).
pub fn long_pressed(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(egui::Id::unique(HELD))).unwrap_or(false)
}

/// The web shell saw a finger land with no other on the screen: any gesture still in progress
/// lost its end.
pub fn finger_alone(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ALONE), true));
}

fn touch_event(id: TouchId, phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch { device_id: egui::TouchDeviceId(0), id, phase, pos, force: None }
}

/// The web shell saw these touches start from a pen (Safari's `touchType` "stylus").
pub fn stylus(ctx: &egui::Context, id: TouchId) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<TouchId>>(egui::Id::unique(STYLUS)).push(id));
}

const STYLUS: &str = "wordcraft.touch_stylus";
const HELD: &str = "wordcraft.touch_held";
const ALONE: &str = "wordcraft.touch_alone";

fn press(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton { pos, button, pressed, modifiers: egui::Modifiers::NONE }
}
