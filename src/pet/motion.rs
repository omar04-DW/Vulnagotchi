//! How the panda moves on the desktop: it walks on the taskbar, climbs along the windows, walks on
//! top of them, hops from a folder to another, and falls when the ground goes away.

/// Something that can carry it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot { Floor, Window(usize), Icon(usize) }

#[derive(Clone, PartialEq, Debug)]
pub struct Ledge {
    pub spot: Spot,
    /// Left, top, right, bottom.
    pub area: [f32; 4],
    /// The parts of its top that no other window hides.
    pub tops: Vec<[f32; 2]>,
    /// Whether its left and right edges can be climbed.
    pub sides: [bool; 2],
}

#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    On(Spot),
    /// On a side: -1 for the left edge, 1 for the right one.
    Wall(Spot, f32),
    /// A jump whose end is known.
    Leap { from: [f32; 2], to: [f32; 2], time: f32, length: f32, rise: f32, end: Box<Place> },
    Air,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Step {
    Go(f32),
    /// Jump from the ground to the side of a window, then climb to its top.
    Climb(Spot, f32),
    Hop(Spot, f32),
    /// Walk over the edge and go down head first.
    Down(f32),
}

/// What has just happened, for the face to show it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event { Lost, Landed(f32), Arrived }

pub struct Mover {
    pub x: f32,
    pub y: f32,
    pub speed: [f32; 2],
    pub place: Place,
    pub steps: Vec<Step>,
    /// 1 to go up along a wall, -1 to go down.
    pub up: f32,
    /// Wants to be quick.
    pub hurry: bool,
    /// Runs, by choice or because it goes far.
    pub runs: bool,
    /// -1 or 1 while it walks, 0 when it stays.
    pub way: f32,
    pub crouch: f32,
    pub unit: f32,
    seen: Option<[f32; 4]>,
}

const GRAVITY: f32 = 40.;

impl Mover {
    pub fn new(x: f32, y: f32, unit: f32) -> Self {
        Self { x, y, speed: [0.; 2], place: Place::On(Spot::Floor), steps: vec![], up: 1., hurry: false, runs: false, way: 0., crouch: 0., unit, seen: None }
    }

    pub fn spot(&self) -> Option<Spot> { match self.place { Place::On(spot) | Place::Wall(spot, _) => Some(spot), _ => None } }
    pub fn still(&self) -> bool { matches!(self.place, Place::On(_)) && self.steps.is_empty() }
    pub fn flying(&self) -> bool { matches!(self.place, Place::Air | Place::Leap { .. }) }

    pub fn fall(&mut self, speed: [f32; 2]) {
        (self.place, self.speed, self.seen, self.way, self.crouch) = (Place::Air, speed, None, 0., 0.);
        self.steps.clear();
    }

    /// Let go by the hand: it holds on to an edge if there is one just there.
    pub fn release(&mut self, speed: [f32; 2], ledges: &[Ledge]) {
        self.fall(speed);
        if speed[0].abs() + speed[1].abs() > 900. { return; }
        for ledge in ledges {
            for (index, side) in [-1f32, 1.].into_iter().enumerate() {
                let edge = if side < 0. { ledge.area[0] } else { ledge.area[2] };
                let outside = (self.x - edge) * side;
                if ledge.sides[index] && (-0.4..0.9).contains(&(outside / self.unit)) && self.y > ledge.area[1] + self.unit * 0.3 && self.y < ledge.area[3] - self.unit * 0.4 {
                    (self.place, self.x, self.up, self.speed) = (Place::Wall(ledge.spot, side), edge, 1., [0.; 2]);
                    self.steps.push(Step::Go(edge - side * self.unit * 2.));
                    return;
                }
            }
        }
    }

    fn leap(&mut self, to: [f32; 2], end: Place) {
        let from = [self.x, self.y];
        let high = (from[1] - to[1]).max(0.);
        let rise = high * 0.12 + self.unit * 0.9 + (to[0] - from[0]).abs() * 0.12;
        let length = (0.34 + ((high + rise + (to[1] - from[1]).max(0.) * 0.5) / self.unit).sqrt() * 0.12).min(1.1);
        self.way = if (to[0] - from[0]).abs() > 1. { (to[0] - from[0]).signum() } else { self.way };
        self.place = Place::Leap { from, to, time: 0., length, rise, end: Box::new(end) };
        self.seen = None;
        self.crouch = 0.;
    }

    /// Walks toward `to`. True once there.
    fn walk(&mut self, to: f32, dt: f32) -> bool {
        let left = to - self.x;
        if left.abs() < 1.5 { self.way = 0.; return true; }
        self.way = left.signum();
        // It stops running a little later than it starts, so that it does not hesitate.
        self.runs = self.hurry || left.abs() > self.unit * if self.runs { 3. } else { 5. };
        self.x += self.way * (self.unit * if self.runs { 3.6 } else { 1.6 } * dt).min(left.abs());
        false
    }

    /// `ready`: whether it is on its four legs and turned the right way.
    pub fn update(&mut self, dt: f32, ready: bool, ledges: &[Ledge], free: [f32; 4]) -> Option<Event> {
        let u = self.unit;
        let floor = Ledge { spot: Spot::Floor, area: [free[0], free[3], free[2], free[3] + 1.], tops: vec![[free[0], free[2]]], sides: [false; 2] };
        let find = |spot: Spot| if spot == Spot::Floor { Some(&floor) } else { ledges.iter().find(|ledge| ledge.spot == spot) };

        // The window under it can move, and carries it.
        if let Some(spot) = self.spot() {
            let Some(ledge) = find(spot) else { self.fall([0., 0.]); return Some(Event::Lost) };
            if let Some(before) = self.seen {
                let along = match self.place { Place::Wall(_, side) if side > 0. => ledge.area[2] - before[2], _ => ledge.area[0] - before[0] };
                self.x += along;
                self.y += ledge.area[1] - before[1];
                for step in &mut self.steps { if let Step::Go(x) = step { *x += along; } }
            }
            self.seen = Some(ledge.area);
        }

        match self.place.clone() {
            Place::On(spot) => {
                let ledge = find(spot)?;
                self.y = ledge.area[1];
                // Another window came in front, or the edge moved away.
                if !ledge.tops.iter().any(|[left, right]| (left - u * 0.5..=right + u * 0.5).contains(&self.x)) { self.fall([0.; 2]); return Some(Event::Lost); }
                let Some(step) = self.steps.first().cloned() else { (self.way, self.crouch) = (0., 0.); return None };
                match step {
                    Step::Go(x) => {
                        let near = ledge.tops.iter().find(|[left, right]| (left - u * 0.5..=right + u * 0.5).contains(&self.x)).copied()?;
                        let x = x.clamp(near[0] + u * 0.7, (near[1] - u * 0.7).max(near[0] + u * 0.7));
                        self.way = if (x - self.x).abs() < 1.5 { 0. } else { (x - self.x).signum() };
                        if (ready || self.way == 0.) && self.walk(x, dt) { self.steps.remove(0); return Some(Event::Arrived); }
                    }
                    Step::Climb(to, side) => {
                        let Some(wall) = find(to).filter(|wall| wall.sides[(side > 0.) as usize]).cloned() else { self.steps.clear(); return None };
                        let edge = if side < 0. { wall.area[0] } else { wall.area[2] };
                        let start = edge + side * u * 1.5;
                        if (self.x - start).abs() > u * 0.25 { if ready { self.walk(start, dt); } else { self.way = (start - self.x).signum(); } return None; }
                        // It looks at the wall, gathers itself, and jumps.
                        self.way = -side;
                        if !ready { return None; }
                        self.crouch += dt;
                        if self.crouch > 0.45 {
                            let hold = (wall.area[3] - u * 0.9).min(self.y - u * 1.3).max(wall.area[1] + u * 0.6);
                            self.steps.remove(0);
                            self.up = 1.;
                            self.leap([edge, hold], Place::Wall(to, side));
                        }
                    }
                    Step::Hop(to, x) => {
                        let Some(top) = find(to).map(|ledge| ledge.area[1]) else { self.steps.clear(); return None };
                        self.way = if (x - self.x).abs() < u * 0.2 { self.way } else { (x - self.x).signum() };
                        if !ready { return None; }
                        self.crouch += dt;
                        if self.crouch > 0.4 { self.steps.remove(0); self.leap([x, top], Place::On(to)); }
                    }
                    Step::Down(side) => {
                        let edge = if side < 0. { ledge.area[0] } else { ledge.area[2] };
                        if !ledge.sides[(side > 0.) as usize] { self.steps.clear(); return None; }
                        if (self.x - edge).abs() > 2. { if ready { self.walk(edge, dt); } else { self.way = side; } return None; }
                        self.steps.remove(0);
                        (self.place, self.x, self.y, self.up) = (Place::Wall(spot, side), edge, ledge.area[1] + 1., -1.);
                    }
                }
            }
            Place::Wall(spot, side) => {
                let wall = find(spot)?;
                if !wall.sides[(side > 0.) as usize] { self.fall([side * u * 2., 0.]); return Some(Event::Lost); }
                self.x = if side < 0. { wall.area[0] } else { wall.area[2] };
                self.way = 1.;
                self.y -= self.up * u * if self.up > 0. { 1.8 } else { 2.2 } * dt;
                if self.up > 0. && self.y <= wall.area[1] + u * 0.25 {
                    // Over the edge, onto the top.
                    let x = self.x - side * u * 0.95;
                    self.leap([x, wall.area[1]], Place::On(spot));
                } else if self.up < 0. && self.y > wall.area[3].min(free[3]) - u * 0.7 {
                    let steps = std::mem::take(&mut self.steps);
                    self.fall([side * u * 1.6, 0.]);
                    self.steps = steps;
                }
            }
            Place::Leap { from, to, time, length, rise, end } => {
                let time = time + dt;
                // What it aims at can move, or close, during the jump.
                let (mut from, mut to) = (from, to);
                let target = match &*end { Place::On(spot) | Place::Wall(spot, _) => *spot, _ => Spot::Floor };
                let Some(ledge) = find(target) else { self.fall([(to[0] - from[0]) / length, 0.]); return Some(Event::Lost) };
                if let Some(before) = self.seen { for point in [&mut from, &mut to] { point[0] += ledge.area[0] - before[0]; point[1] += ledge.area[1] - before[1]; } }
                self.seen = Some(ledge.area);
                let t = (time / length).min(1.);
                self.x = from[0] + (to[0] - from[0]) * t;
                self.y = from[1] + (to[1] - from[1]) * t - rise * 4. * t * (1. - t);
                self.place = Place::Leap { from, to, time, length, rise, end: end.clone() };
                if t >= 1. { self.place = *end; (self.x, self.y) = (to[0], to[1]); return matches!(self.place, Place::On(_)).then_some(Event::Landed(u * 7.)); }
            }
            Place::Air => {
                let before = self.y;
                self.speed[1] += GRAVITY * u * dt;
                self.x = (self.x + self.speed[0] * dt).clamp(free[0] + u * 0.8, free[2] - u * 0.8);
                self.y += self.speed[1] * dt;
                if self.speed[1] <= 0. { return None; }
                let under = ledges.iter().chain([&floor]).filter(|ledge| before <= ledge.area[1] + 1. && self.y >= ledge.area[1] && ledge.tops.iter().any(|[left, right]| (left..=right).contains(&&self.x))).min_by(|a, b| a.area[1].total_cmp(&b.area[1]));
                // Below the floor without crossing it: the taskbar has just moved.
                let Some(ledge) = under.or((self.y > free[3]).then_some(&floor)) else { return None };
                let hit = self.speed[1];
                self.y = ledge.area[1];
                if hit > u * 24. { self.speed = [self.speed[0] * 0.45, -hit * 0.24]; self.y -= 1.; } else { (self.place, self.speed) = (Place::On(ledge.spot), [0.; 2]); }
                return Some(Event::Landed(hit));
            }
        }
        None
    }
}

/// Imagines a walk: `dice` gives numbers from 0 to 1.
pub fn plan(mover: &Mover, ledges: &[Ledge], free: [f32; 4], dice: &mut dyn FnMut() -> f32) -> Vec<Step> {
    let u = mover.unit;
    let Some(spot) = mover.spot() else { return vec![] };
    fn pick(list: &[Step], dice: &mut dyn FnMut() -> f32) -> Option<Step> { if list.is_empty() { None } else { list.get((dice() * list.len() as f32) as usize).or(list.last()).cloned() } }
    let along = |ledge: &Ledge, x: f32| ledge.tops.iter().find(|[left, right]| (left - u * 0.5..=right + u * 0.5).contains(&x)).copied();
    // Windows whose side can be reached from the ground.
    let walls: Vec<Step> = if spot == Spot::Floor { ledges.iter().filter(|ledge| matches!(ledge.spot, Spot::Window(_))).flat_map(|ledge| [-1f32, 1.].into_iter().enumerate().filter(|(index, side)| ledge.sides[*index] && { let edge = if *side < 0. { ledge.area[0] } else { ledge.area[2] }; edge + side * u * 1.5 > free[0] + u && edge + side * u * 1.5 < free[2] - u }).map(|(_, side)| Step::Climb(ledge.spot, side)).collect::<Vec<_>>()).collect() } else { vec![] };
    // Folders and tops of windows close enough for a jump.
    let hops: Vec<Step> = ledges.iter().filter(|ledge| ledge.spot != spot).flat_map(|ledge| ledge.tops.iter().map(move |[left, right]| (ledge, mover.x.clamp(left + u * 0.5, (right - u * 0.5).max(left + u * 0.5))))).filter(|(ledge, x)| (x - mover.x).abs() < u * 4.5 && (-u * 7. ..u * 4.5).contains(&(mover.y - ledge.area[1]))).map(|(ledge, x)| Step::Hop(ledge.spot, x)).collect();
    let here = if spot == Spot::Floor { None } else { ledges.iter().find(|ledge| ledge.spot == spot) };
    let mut out = vec![];
    match here {
        None => {
            let choice = dice();
            let (first, second) = if choice < 0.5 { (&walls, &hops) } else { (&hops, &walls) };
            if choice < 0.75 { out.extend(pick(first, dice).or_else(|| pick(second, dice))); }
            if out.is_empty() { out.push(Step::Go(free[0] + u + dice() * (free[2] - free[0] - u * 2.))); }
        }
        Some(ledge) => {
            let sides: Vec<Step> = [-1f32, 1.].into_iter().enumerate().filter(|(index, side)| ledge.sides[*index] && along(ledge, mover.x).is_some_and(|[left, right]| if *side < 0. { left <= ledge.area[0] + 2. } else { right >= ledge.area[2] - 2. })).map(|(_, side)| Step::Down(side)).collect();
            let choice = dice();
            let next = if choice < 0.4 { None } else if choice < 0.65 { pick(&hops, dice) } else { pick(&sides, dice).or_else(|| pick(&hops, dice)) };
            out.push(next.unwrap_or_else(|| { let [left, right] = along(ledge, mover.x).unwrap_or([mover.x, mover.x]); Step::Go(left + dice() * (right - left)) }));
            // Nothing leads down: it lets itself fall in front.
            if choice > 0.9 && sides.is_empty() { out = vec![Step::Hop(Spot::Floor, mover.x)]; }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: [f32; 4] = [0., 0., 1920., 1032.];
    fn window(area: [f32; 4]) -> Ledge { Ledge { spot: Spot::Window(7), area, tops: vec![[area[0], area[2]]], sides: [true; 2] } }
    fn live(mover: &mut Mover, ledges: &[Ledge], seconds: f32) -> Vec<Event> {
        (0..(seconds * 30.) as i32).filter_map(|_| mover.update(1. / 30., true, ledges, FREE)).collect()
    }

    #[test]
    fn it_climbs_to_the_top_of_a_window_and_comes_down() {
        for (side, bottom) in [(-1., 1032.), (1., 1032.), (-1., 700.), (1., 600.)] {
            let ledges = [window([600., 400., 1300., bottom])];
            let mut mover = Mover::new(1000., 1032., 58.);
            mover.steps = vec![Step::Climb(Spot::Window(7), side)];
            live(&mut mover, &ledges, 25.);
            assert_eq!((mover.place.clone(), mover.y), (Place::On(Spot::Window(7)), 400.), "{side} {bottom}");
            assert!((600. ..1300.).contains(&mover.x));
            mover.steps = vec![Step::Down(side)];
            live(&mut mover, &ledges, 25.);
            assert_eq!((mover.place.clone(), mover.y), (Place::On(Spot::Floor), 1032.), "{side} {bottom}");
        }
    }

    #[test]
    fn a_change_of_mind_before_a_jump_does_not_block_it() {
        let ledges = [window([600., 400., 1300., 900.])];
        let mut mover = Mover::new(520., 1032., 58.);
        mover.steps = vec![Step::Climb(Spot::Window(7), -1.)];
        live(&mut mover, &ledges, 0.3);
        assert!(mover.crouch > 0.);
        mover.steps.clear();
        live(&mut mover, &ledges, 0.1);
        assert_eq!((mover.crouch, mover.still()), (0., true));
    }

    #[test]
    fn a_window_carries_it_and_drops_it_when_it_closes() {
        let mut mover = Mover::new(900., 1032., 58.);
        mover.steps = vec![Step::Hop(Spot::Window(7), 900.)];
        live(&mut mover, &[window([600., 800., 1300., 1000.])], 3.);
        assert_eq!((mover.x, mover.y), (900., 800.));
        mover.update(0.03, true, &[window([700., 750., 1400., 950.])], FREE);
        assert_eq!((mover.x, mover.y), (1000., 750.));
        assert_eq!(mover.update(0.03, true, &[], FREE), Some(Event::Lost));
        assert!(matches!(live(&mut mover, &[], 3.)[0], Event::Landed(speed) if speed > 0.));
        assert_eq!((mover.place.clone(), mover.y), (Place::On(Spot::Floor), 1032.));
    }

    #[test]
    fn it_falls_on_what_is_below_and_holds_on_to_an_edge() {
        let ledges = [window([600., 500., 1300., 900.])];
        let mut mover = Mover::new(900., 100., 58.);
        mover.release([0.; 2], &ledges);
        live(&mut mover, &ledges, 4.);
        assert_eq!(mover.place, Place::On(Spot::Window(7)));
        let mut mover = Mover::new(580., 700., 58.);
        mover.release([0.; 2], &ledges);
        assert_eq!(mover.place, Place::Wall(Spot::Window(7), -1.));
        live(&mut mover, &ledges, 10.);
        assert_eq!(mover.place, Place::On(Spot::Window(7)));
    }

    #[test]
    fn a_long_life_never_leaves_the_screen() {
        let mut seed = 12345u32;
        let mut dice = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed as f32 / u32::MAX as f32 };
        let mut mover = Mover::new(900., 1032., 58.);
        let mut visited = std::collections::HashSet::new();
        for frame in 0..200_000 {
            // Windows that move, close and come back, and two folders.
            let slide = ((frame / 900) % 5) as f32 * 40.;
            let mut ledges = vec![Ledge { spot: Spot::Icon(1), area: [20., 900., 90., 980.], tops: vec![[20., 90.]], sides: [false; 2] }, Ledge { spot: Spot::Icon(2), area: [20., 700., 90., 780.], tops: vec![[20., 90.]], sides: [false; 2] }];
            if frame % 7000 < 6000 { ledges.push(window([300. + slide, 500., 1100. + slide, 900.])); }
            if mover.still() { mover.steps = plan(&mover, &ledges, FREE, &mut dice); }
            mover.update(1. / 30., true, &ledges, FREE);
            assert!(mover.x.is_finite() && (-60. ..1980.).contains(&mover.x) && (0. ..=1033.).contains(&mover.y), "{frame} {} {} {:?}", mover.x, mover.y, mover.place);
            visited.insert(format!("{:?}", mover.spot()));
        }
        assert!(visited.len() >= 4, "{visited:?}");
    }
}
