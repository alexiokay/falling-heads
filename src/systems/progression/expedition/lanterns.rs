//! Optional steering trials. Each lantern follows the hero's altitude, while
//! its horizontal position belongs to the world. Steering through its column
//! counts even between frames. Moving the world during a trip never scores.
mod effects;
use super::Book;
use bevy::prelude::*;
pub(crate) use effects::Notes;
pub(super) use effects::{display, drive, prepare};

pub(crate) const COURSES: [Course; 2] = [Course::Meadow, Course::Tempest];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Course {
    Meadow,
    Tempest,
}

impl Course {
    pub fn index(self) -> usize {
        usize::from(self == Self::Tempest)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Meadow => "Meadow",
            Self::Tempest => "Tempest",
        }
    }
    pub fn quota(self) -> u32 {
        match self {
            Self::Meadow => 6,
            Self::Tempest => 10,
        }
    }
    pub fn seconds(self) -> f32 {
        match self {
            Self::Meadow => 60.,
            Self::Tempest => 45.,
        }
    }
    pub fn seals(self) -> u32 {
        1 + self.index() as u32
    }
    pub fn xp(self) -> u32 {
        90 * self.seals()
    }
    pub fn best(self, book: &Book) -> String {
        let t = book.best_runs_ms[self.index()];
        if t == 0 {
            "No clear yet".to_owned()
        } else {
            format!("Best  {:.2}s", t as f64 / 1000.)
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct Lanterns {
    pub active: Option<Run>,
    pub last: Option<ResultCard>,
}
pub(crate) struct Run {
    pub course: Course,
    pub score: u32,
    pub time: f32,
    last_x: Option<f32>,
    x: f32,
    age: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ResultCard {
    pub course: Course,
    pub score: u32,
    pub ms: u32,
    pub record: bool,
}
impl ResultCard {
    pub fn won(self) -> bool {
        self.score == self.course.quota()
    }
    pub fn label(self) -> String {
        let title = self.course.name();
        if self.won() {
            format!(
                "{}   {:.2}s   +{} XP   +{} {}",
                if self.record { "New best" } else { title },
                self.ms as f64 / 1000.,
                self.course.xp(),
                self.course.seals(),
                if self.course.seals() == 1 {
                    "seal"
                } else {
                    "seals"
                }
            )
        } else {
            format!(
                "{}   {}/{} lights     L   Try again",
                title,
                self.score,
                self.course.quota()
            )
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beat {
    Quiet,
    Tick(u32),
    Go,
    Light { x: f32, index: u32 },
    Finish(ResultCard),
}
const WARMUP: f32 = 2.5;
const REACH: f32 = 40.;
const OFFSETS: [f32; 10] = [
    142., -192., -136., 196., 148., -168., 195., -158., -132., 183.,
];

impl Lanterns {
    pub fn start(&mut self, course: Course) -> bool {
        if self.active.is_some() {
            return false;
        }
        self.active = Some(Run {
            course,
            score: 0,
            time: -WARMUP,
            last_x: None,
            x: 0.,
            age: 0.,
        });
        true
    }
    pub fn stop(&mut self) {
        self.active = None;
    }
    fn advance(&mut self, book: &mut Book, dt: f32, x: Option<f32>, dive: bool) -> Beat {
        let Some(run) = &mut self.active else {
            return Beat::Quiet;
        };
        match run.step(dt, x, dive) {
            Beat::Finish(mut result) => {
                if result.won() {
                    let slot = result.course.index();
                    let old = book.best_runs_ms[slot];
                    result.record = old == 0 || result.ms < old;
                    if result.record {
                        book.best_runs_ms[slot] = result.ms;
                    }
                    book.clears[slot] = book.clears[slot].saturating_add(1);
                    book.seals = book.seals.saturating_add(result.course.seals());
                }
                self.last = Some(result);
                self.active = None;
                Beat::Finish(result)
            }
            other => other,
        }
    }
}

impl Run {
    fn offset(&self) -> f32 {
        // Fixed distances give the player the same course on every attempt.
        OFFSETS[self.score as usize]
    }
    pub fn blue(&self) -> bool {
        self.course == Course::Tempest && matches!(self.score, 2 | 5 | 8)
    }
    pub fn remaining(&self) -> f32 {
        (self.course.seconds() - self.time.max(0.)).max(0.)
    }
    pub fn caption(&self) -> String {
        if self.time < 0. {
            format!("Ready   {:.0}", (-self.time).ceil())
        } else {
            format!("{}   {:.1}s", self.course.name(), self.remaining())
        }
    }
    pub fn hint(&self) -> &'static str {
        let dx = self.x - self.last_x.unwrap_or(self.x);
        match (self.blue(), dx.abs() <= REACH, dx > 0.) {
            (_, _, _) if self.time < 0. => "A / D    Steer",
            (true, true, _) => "SHIFT    Dive here",
            (true, _, true) => "Right, then dive",
            (true, _, false) => "Left, then dive",
            (_, _, true) => "D    Steer right",
            _ => "A    Steer left",
        }
    }
    fn end(&self) -> Beat {
        Beat::Finish(ResultCard {
            course: self.course,
            score: self.score,
            ms: (self.time.min(self.course.seconds()) * 1000.)
                .round()
                .max(1.) as u32,
            record: false,
        })
    }
    fn step(&mut self, dt: f32, hero_x: Option<f32>, dive: bool) -> Beat {
        let Some(x) = hero_x.filter(|x| x.is_finite()) else {
            self.last_x = None;
            return Beat::Quiet;
        };
        if !dt.is_finite() || dt <= 0. {
            return Beat::Quiet;
        }
        let prev = self.last_x.replace(x);
        let old = self.time;
        self.time += dt;
        if old < 0. {
            self.x = x + self.offset();
            if self.time >= 0. {
                return Beat::Go;
            }
            if (-old).ceil() > (-self.time).ceil() {
                return Beat::Tick((-self.time).ceil() as u32);
            }
            return Beat::Quiet;
        }
        if self.time > self.course.seconds() {
            return self.end();
        }
        self.age += dt;
        // A teleport, vehicle drop or return from a different game state
        // places a fresh target relative to the exit. Never sweep the gap.
        let Some(before) = prev.filter(|last| (last - x).abs() <= 256.) else {
            self.x = x + self.offset();
            self.age = 0.;
            return Beat::Quiet;
        };
        let within = self.x >= x.min(before) - REACH && self.x <= x.max(before) + REACH;
        if within && (!self.blue() || dive) {
            let hit = self.x;
            self.score += 1;
            if self.score >= self.course.quota() {
                return self.end();
            }
            self.x = x + self.offset();
            self.age = 0.;
            return Beat::Light {
                x: hit,
                index: self.score,
            };
        }
        // Keep a missed lantern visible within a portrait camera. Moving
        // away cannot collect it. A blocked lane gets closer after 5 s.
        let reach = (212. - (self.age - 5.).max(0.) * 24.).max(86.);
        self.x = x + (self.x - x).clamp(-reach, reach);
        Beat::Quiet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ready(course: Course) -> Lanterns {
        let mut l = Lanterns::default();
        l.start(course);
        assert_eq!(
            l.advance(&mut Book::default(), WARMUP, Some(0.), false),
            Beat::Go
        );
        l
    }
    #[test]
    fn large_jump_and_vehicle_return_cannot_collect_a_lantern() {
        let mut l = ready(Course::Meadow);
        let mut book = Book::default();
        assert_eq!(l.advance(&mut book, 0.2, Some(918.), false), Beat::Quiet);
        l.advance(&mut book, 5., None, false);
        assert_eq!(l.advance(&mut book, 0.2, Some(1060.), true), Beat::Quiet);
        let r = l.active.unwrap();
        assert_eq!(r.score, 0);
        assert!((r.time - 0.4).abs() < 0.001);
    }
    #[test]
    fn swept_crossing_counts_once_and_idling_never_auto_scores() {
        let mut l = ready(Course::Meadow);
        let mut b = Book::default();
        assert!(matches!(
            l.advance(&mut b, 0.2, Some(240.), false),
            Beat::Light { index: 1, .. }
        ));
        for _ in 0..240 {
            l.advance(&mut b, 0.25, Some(240.), false);
        }
        assert!(l.active.is_none());
        assert_eq!(l.last.unwrap().score, 1);
        assert_eq!(b.seals, 0);
        assert_eq!(b.best_runs_ms, [0, 0]);
    }
    #[test]
    fn blue_gates_require_a_dive_and_can_be_entered_while_waiting_for_it() {
        let mut l = ready(Course::Tempest);
        let mut b = Book::default();
        for n in 1..=3 {
            let at = l.active.as_ref().unwrap().x;
            let tick = l.advance(&mut b, 0.8, Some(at), false);
            if n == 3 {
                assert_eq!(tick, Beat::Quiet);
                assert!(l.active.as_ref().unwrap().hint().contains("SHIFT"));
                assert!(matches!(
                    l.advance(&mut b, 0.1, Some(at), true),
                    Beat::Light { index: 3, .. }
                ));
            }
        }
        assert!(!l.start(Course::Meadow));
        l.stop();
        assert!(l.active.is_none() && l.last.is_none());
        assert_eq!(b.seals, 0);
    }
    #[test]
    fn records_are_independent_persisted_and_paid_once_per_finish() {
        let mut b = Book::default();
        for (i, (course, step)) in [
            (Course::Meadow, 1.),
            (Course::Tempest, 1.),
            (Course::Meadow, 2.),
        ]
        .into_iter()
        .enumerate()
        {
            let mut l = ready(course);
            for _ in 0..course.quota() {
                let x = l.active.as_ref().unwrap().x;
                l.advance(&mut b, step, Some(x), true);
            }
            let card = l.last.unwrap();
            assert!(card.won());
            assert_eq!(card.record, i < 2);
            assert_eq!(l.advance(&mut b, 1., Some(0.), true), Beat::Quiet);
        }
        assert_eq!(b.best_runs_ms, [6000, 10000]);
        assert_eq!(b.clears, [2, 1]);
        assert_eq!(b.seals, 4);
        let round: Book = serde_json::from_slice(&serde_json::to_vec(&b).unwrap()).unwrap();
        assert_eq!(b, round);
        let old: Book = serde_json::from_str(r#"{"timber":7}"#).unwrap();
        assert_eq!(old.best_runs_ms, [0, 0]);
        assert_eq!(old.timber, 7);
    }
}
