//! Looks at each frame of the window through egui's own hooks: puts the
//! script's events into its input, and tells when the frame that shows their
//! effect was handed to Windows.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use deck_engine::list::model::Line;
use egui::{Event, Pos2, Shape};

use crate::ui::reveal::Reveal;

use super::super::news::Tab;
use super::super::page::Page;
use super::super::window::{viewport_id, DeckUi, Pick};
use super::super::Handle;

/// The title of a chat whose file the tool changed: this and a number.
pub const CHANGED: &str = "Changed file ";

/// What the script waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The window is on screen with its list.
    Shown,
    Picked,
    Tab,
    Page,
    Typed,
    /// A box shows over the window (`overlay`).
    Boxed,
    /// The texts moved up or down.
    Moved,
    /// The row of a chat has the name of this change.
    Changed(u32),
    /// Any frame.
    Frame,
}

/// What a frame showed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub shown: bool,
    pub listed: bool,
    pub picked: Option<Pick>,
    pub tab: Tab,
    pub page: Page,
    /// In the search box, or in the box over the window.
    pub typed: String,
    pub boxed: bool,
    pub changed: u32,
    /// Its texts and boxes with their places, as one number.
    pub picture: u64,
    /// How far down its texts stand, in order, each place once.
    pub heights: Vec<u32>,
}

/// Whether the frame `now` shows the effect, `before` being the last one
/// without the event. Some keys are read after the list is drawn: then the
/// state is new, but the picture is still the old one, and the next frame
/// counts.
pub fn shows(effect: Effect, before: &Look, now: &Look) -> bool {
    let new = before.picture != now.picture;
    match effect {
        Effect::Shown => now.shown && now.listed,
        Effect::Picked => new && before.picked != now.picked,
        Effect::Tab => new && before.tab != now.tab,
        Effect::Page => new && before.page != now.page,
        Effect::Typed => new && before.typed != now.typed,
        Effect::Boxed => new && now.boxed && !before.boxed,
        Effect::Moved => moved(&before.heights, &now.heights),
        Effect::Changed(change) => now.changed >= change,
        Effect::Frame => true,
    }
}

/// More texts at new heights than a tooltip has that came or went.
fn moved(before: &[u32], now: &[u32]) -> bool {
    let new = now.iter().filter(|at| before.binary_search(at).is_err());
    new.count() > 5
}

/// The time of one answer, in parts.
#[derive(Clone, Copy, Debug)]
pub struct Answer {
    /// From the event to the frame that shows it, handed to Windows.
    pub total: Duration,
    /// Of that last frame: building it, and then painting it.
    pub built: Duration,
    pub painted: Duration,
    /// When it was handed over.
    pub at: Instant,
}

struct Wish {
    asked: Instant,
    events: Vec<Event>,
    effect: Effect,
    /// The frame with the events has begun.
    given: bool,
    /// What this meter itself took since then.
    own: Duration,
}

/// The frame that is being made.
struct Now {
    began: Instant,
}

/// The effect is drawn; the next frame of any window begins after it was
/// handed to Windows.
struct Drawn {
    asked: Instant,
    began: Instant,
    built: Instant,
    own: Duration,
}

#[derive(Default)]
struct Inner {
    ctx: Option<egui::Context>,
    /// egui was told that the window has the keyboard.
    focused: bool,
    wish: Option<Wish>,
    now: Option<Now>,
    drawn: Option<Drawn>,
    /// The painter reached the end of the last frame.
    painted: Option<Instant>,
    before: Look,
    answer: Option<Answer>,
    /// Every text of the last frame and where it stands, when asked.
    texts: Option<Vec<(String, Pos2)>>,
    want_texts: bool,
    /// How long each frame since `watch_frames` was built and painted.
    frames: Option<Vec<(Duration, Duration)>>,
}

pub struct Meter {
    pub shared: Handle,
    pub state: Arc<Mutex<DeckUi>>,
    inner: Arc<Mutex<Inner>>,
    done: Condvar,
}

impl Meter {
    pub fn new(shared: &Handle, state: &Arc<Mutex<DeckUi>>) -> Self {
        Meter {
            shared: Arc::clone(shared),
            state: Arc::clone(state),
            inner: Arc::default(),
            done: Condvar::new(),
        }
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn join(self: Arc<Self>, ctx: &egui::Context) {
        self.inner().ctx = Some(ctx.clone());
        ctx.add_plugin(Hooks(self));
    }

    /// Starts to wait for an effect. With `wake` a frame is asked for, as
    /// Windows' input does.
    pub fn wish(&self, events: Vec<Event>, effect: Effect, wake: bool) {
        let ctx = {
            let mut inner = self.inner();
            inner.answer = None;
            if effect == Effect::Shown {
                inner.before = Look::default();
            }
            inner.wish = Some(Wish {
                asked: Instant::now(),
                events,
                effect,
                given: false,
                own: Duration::ZERO,
            });
            inner.ctx.clone()
        };
        if let (Some(ctx), true) = (ctx, wake) {
            ctx.request_repaint_of(viewport_id());
        }
    }

    /// The answer to the last wish; None when it did not come in time.
    pub fn wait(&self, longest: Duration) -> Option<Answer> {
        let inner = self.inner();
        let (mut inner, _) = self
            .done
            .wait_timeout_while(inner, longest, |inner| inner.answer.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        inner.wish = None;
        inner.drawn = None;
        inner.answer.take()
    }

    /// The last frame's look.
    pub fn look(&self) -> Look {
        self.inner().before.clone()
    }

    /// The texts of the next frame, which is asked for.
    pub fn texts(&self) -> Vec<(String, Pos2)> {
        self.inner().want_texts = true;
        self.wish(Vec::new(), Effect::Frame, true);
        self.wait(Duration::from_secs(2));
        self.inner().texts.take().unwrap_or_default()
    }

    pub fn watch_frames(&self) {
        self.inner().frames = Some(Vec::new());
    }

    pub fn frames(&self) -> Vec<(Duration, Duration)> {
        self.inner().frames.take().unwrap_or_default()
    }

    /// Asks for one frame. `wish` gets two, as every input does, and the
    /// second one waits until the monitor has shown the first.
    pub fn one_frame(&self) {
        let ctx = self.inner().ctx.clone();
        if let Some(ctx) = ctx {
            ctx.request_repaint_after_for(Duration::from_millis(1), viewport_id());
        }
    }

    /// The window's size in points, and its scale.
    pub fn window(&self) -> Option<(egui::Vec2, f32)> {
        let ctx = self.inner().ctx.clone()?;
        ctx.input_for(viewport_id(), |input| {
            Some((input.content_rect().size(), input.pixels_per_point))
        })
    }

    /// What the window shows now, without the picture.
    fn look_now(&self) -> Look {
        let (Ok(shared), Ok(state)) = (self.shared.lock(), self.state.lock()) else {
            return Look::default();
        };
        let changed = state.cache.lines.iter().filter_map(|line| match line {
            Line::Chat(line) => line.chat.title.strip_prefix(CHANGED)?.parse().ok(),
            _ => None,
        });
        Look {
            shown: shared.open && !shared.home.hidden && state.reveal == Reveal::Shown,
            listed: !state.chats.is_empty() || super::PLAN.get().is_some_and(|plan| plan.no_chats),
            picked: state.selected.clone(),
            tab: state.news.tab,
            page: state.page.page,
            typed: state.over.text().unwrap_or(&state.find.text).to_string(),
            boxed: state.over.is_open(),
            changed: changed.max().unwrap_or(0),
            ..Look::default()
        }
    }

    fn begins(&self, raw: &mut egui::RawInput) {
        let now = Instant::now();
        let mut inner = self.inner();
        if inner.now.is_some() {
            // The same frame, laid out once more.
            raw.focused = true;
            return;
        }
        if let Some(drawn) = inner.drawn.take() {
            let painted = inner.painted.unwrap_or(drawn.built);
            inner.answer = Some(Answer {
                total: now.duration_since(drawn.asked).saturating_sub(drawn.own),
                built: drawn.built.duration_since(drawn.began),
                painted: painted.saturating_duration_since(drawn.built),
                at: now,
            });
            self.done.notify_all();
        }
        if raw.viewport_id != viewport_id() {
            return;
        }
        raw.focused = true;
        if !std::mem::replace(&mut inner.focused, true) {
            raw.events.push(Event::WindowFocused(true));
        }
        if let Some(wish) = inner.wish.as_mut().filter(|wish| !wish.given) {
            wish.given = true;
            raw.events.append(&mut wish.events);
        }
        inner.now = Some(Now { began: now });
        inner.painted = None;
    }

    fn ends(self: &Arc<Self>, ctx: &egui::Context, output: &mut egui::FullOutput) {
        if laid_out_again(ctx, output) {
            return;
        }
        let built = Instant::now();
        let Some(Now { began }) = self.inner().now.take() else {
            return;
        };
        let mut look = self.look_now();
        let mut inner = self.inner();
        let mut texts = std::mem::take(&mut inner.want_texts).then(Vec::new);
        let mut seen = Seen::default();
        for shape in &output.shapes {
            read(&shape.shape, &mut seen, &mut texts);
        }
        look.picture = seen.picture.finish();
        look.heights = seen.heights;
        look.heights.sort_unstable();
        look.heights.dedup();
        if texts.is_some() {
            inner.texts = texts;
        }
        output.shapes.push(self.end_mark(built, began));
        let before = std::mem::replace(&mut inner.before, look.clone());
        let Some(wish) = inner.wish.as_mut().filter(|wish| wish.given) else {
            return;
        };
        wish.own += built.elapsed();
        let (asked, own) = (wish.asked, wish.own);
        if !shows(wish.effect, &before, &look) {
            if wish.effect != Effect::Shown {
                // The next frame is compared with the one before the event.
                inner.before = Look {
                    changed: look.changed,
                    ..before
                };
            }
            return;
        }
        inner.wish = None;
        if drawn_while_covered(&before, &look) {
            // The picture was drawn in the frame before, while the window
            // was covered; this one only uncovered it, as it began.
            inner.answer = Some(Answer {
                total: began.duration_since(asked),
                built: built.duration_since(began),
                painted: Duration::ZERO,
                at: began,
            });
            self.done.notify_all();
            return;
        }
        inner.drawn = Some(Drawn {
            asked,
            began,
            built,
            own,
        });
        drop(inner);
        ctx.request_repaint_of(viewport_id());
    }

    /// Painted last: it only looks at the clock.
    fn end_mark(self: &Arc<Self>, built: Instant, began: Instant) -> egui::epaint::ClippedShape {
        let meter = Arc::clone(self);
        let own = built.elapsed();
        let note = eframe::egui_glow::CallbackFn::new(move |_, _| {
            let now = Instant::now();
            let mut inner = meter.inner();
            inner.painted = Some(now);
            if let Some(frames) = &mut inner.frames {
                frames.push((
                    built.duration_since(began),
                    now.duration_since(built).saturating_sub(own),
                ));
            }
        });
        let rect = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1.0, 1.0));
        egui::epaint::ClippedShape {
            clip_rect: rect,
            shape: Shape::Callback(egui::PaintCallback {
                rect,
                callback: Arc::new(note),
            }),
        }
    }
}

/// egui throws this layout away and makes another one for the same frame
/// (`Context::request_discard`): only the last one is painted.
fn laid_out_again(ctx: &egui::Context, output: &egui::FullOutput) -> bool {
    let made = output.platform_output.num_completed_passes;
    output.platform_output.requested_discard() && made < ctx.options(|o| o.max_passes.get())
}

/// The window came on screen with a list it had drawn already.
fn drawn_while_covered(before: &Look, now: &Look) -> bool {
    !before.shown && before.listed && now.shown
}

#[derive(Default)]
struct Seen {
    picture: DefaultHasher,
    heights: Vec<u32>,
}

/// Adds the texts and the boxes of a shape to the picture.
fn read(shape: &Shape, seen: &mut Seen, texts: &mut Option<Vec<(String, Pos2)>>) {
    let picture = &mut seen.picture;
    let place = |at: Pos2, picture: &mut DefaultHasher| {
        at.x.to_bits().hash(picture);
        at.y.to_bits().hash(picture);
    };
    match shape {
        Shape::Vec(more) => {
            for shape in more {
                read(shape, seen, texts);
            }
        }
        Shape::Text(text) => {
            place(text.pos, picture);
            seen.heights.push(text.pos.y.to_bits());
            text.galley.text().hash(picture);
            if let Some(texts) = texts {
                let middle = text.pos + text.galley.rect.center().to_vec2();
                texts.push((text.galley.text().to_string(), middle));
            }
        }
        Shape::Rect(rect) => {
            place(rect.rect.min, picture);
            place(rect.rect.max, picture);
            rect.fill.to_array().hash(picture);
        }
        _ => {}
    }
}

/// The meter as egui sees it.
struct Hooks(Arc<Meter>);

impl egui::Plugin for Hooks {
    fn debug_name(&self) -> &'static str {
        "fleet-measure"
    }

    fn input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        self.0.begins(input);
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut egui::FullOutput) {
        self.0.ends(ctx, output);
    }
}
