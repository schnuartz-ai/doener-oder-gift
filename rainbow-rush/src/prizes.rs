use crate::world::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prize {
    Ring,
    SkyRing,
    Apple,
    Grapes,
    Potion,
    Feather,
}
use Prize::*;
impl Prize {
    pub fn points(self) -> u32 {
        match self {
            Ring => 10,
            SkyRing => 25,
            Apple => 15,
            Grapes => 30,
            Potion | Feather => 0,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Ring => "Goldring",
            SkyRing => "Himmelsring",
            Apple => "Apfel",
            Grapes => "Trauben",
            Potion => "Flugtrank",
            Feather => "Feder",
        }
    }
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub kind: Prize,
    pub x: f32,
    pub y: f32,
    pub d: f32,
}
impl Pickup {
    pub fn height(self, t: f32) -> f32 {
        self.y + 0.11 * (3.4 * t + self.d).sin()
    }
}
pub const FLIGHT: f32 = 6.;
pub const DOUBLE: f32 = 12.;
pub const SLOW: f32 = 10.;

impl Course {
    pub fn place_prizes(&mut self) {
        let prizes = &mut self.prizes;
        let mut add = |kind, x, y, d| prizes.push(Pickup { kind, x, y, d });
        // Each character sees their own set, including in pass-and-play.
        add(Ring, 0., 1.25, 7.8);
        add(Apple, -2.35, 0.95, 7.8);
        add(Feather, 0., 1.3, 12.5);
        if self.id != JUNGLE {
            add(Potion, 2.35, 1.04, 7.8);
            for (x, d, y) in [(1.65, 13., 3.55), (0., 19.5, 5.25), (-1.5, 26., 5.8)] {
                add(SkyRing, x, y, d);
            }
        } else {
            // Keep the vine and the ladder as the only way up the cliff.
            add(Grapes, 2.35, 1., 14.);
            let belt = self.floors.iter().find(|f| f.kind == Kind::Belt).unwrap();
            add(Potion, 1.5, 1., belt.d - 2.);
            add(SkyRing, 0., 5., belt.d + 8.);
            add(SkyRing, 0., 5.85, belt.d + 16.);
        }
        let mut fruit = 0;
        for f in &self.floors {
            match f.kind {
                Kind::Beam => {
                    add(Ring, 0., 1.15, f.d - 4.);
                    add(Ring, 0., 1.15, f.d + 4.);
                }
                Kind::Check => add(Grapes, 1.8, 1., f.d),
                Kind::Fragile(i) if i % 2 == 0 => add(Apple, f.x, 1., f.d),
                Kind::Tile if f.l < 7. && f.y < 1.5 => {
                    if fruit % 3 == 1 {
                        add(SkyRing, f.x, 3.55 + f.y, f.d - 1.);
                    }
                    fruit += 1;
                }
                Kind::Moving => add(Ring, 0., 1.2, f.d),
                Kind::Spring => add(SkyRing, 0., 4.5, f.d + 4.),
                _ => {}
            }
        }
        let lane = self.gate + 19.;
        add(Ring, 0., 1.2, lane + 2.);
        add(SkyRing, 0., 2.85, lane + 6.);
        add(Apple, -2., 1., lane + 10.);
        if let Some(d) = self.keeper_d {
            add(Grapes, 2.1, 1., d + 3.);
        }
        let last = lane + if self.keeper_d.is_some() { 25. } else { 13. };
        add(Potion, 2.25, 1., last - 1.);
        add(Feather, -2.25, 1., last - 1.);
        for (x, d) in [(1.6, 6.), (0., 13.), (-1.5, 20.)] {
            add(SkyRing, x, if d < 8. { 4.35 } else { 5.8 }, last + d);
        }
        add(
            Grapes,
            0.,
            1.,
            self.end - if self.size > 2 { 11.6 } else { 7.8 },
        );
        assert!(prizes.len() <= 64);
    }
    pub fn points(&self, p: &Player) -> u32 {
        let mask = (1u32 << self.stars.len()) - 1;
        5 * (p.stars & mask).count_ones()
            + self
                .prizes
                .iter()
                .enumerate()
                .filter(|(i, _)| p.collected & (1u64 << i) != 0)
                .map(|(_, item)| item.kind.points())
                .sum::<u32>()
    }
    pub fn track_keeper(&mut self, players: &[Player], dt: f32, t: f32) {
        let Some(d) = self.keeper_d else { return };
        // Watch the closest approaching runner, then commit to the lane.
        let target = players
            .iter()
            .filter(|p| (0.0..11.).contains(&(d - p.d)))
            .max_by(|a, b| a.d.total_cmp(&b.d));
        let aim = match target {
            Some(p) if d - p.d < 3. => self.keeper_x,
            Some(p) => p.x.clamp(-2.6, 2.6),
            None => 2.35 * (t * 1.6).sin(),
        };
        self.keeper_x += (aim - self.keeper_x).clamp(-3.6 * dt, 3.6 * dt);
    }
}
impl Player {
    pub fn collect(&mut self, c: &Course, now: f32) -> u32 {
        let mut sound = 0;
        for (i, p) in c.prizes.iter().enumerate() {
            if self.collected & (1u64 << i) != 0 || (self.d - p.d).abs() > 0.86 {
                continue;
            }
            let ring = matches!(p.kind, Ring | SkyRing);
            let dy = self.y + 1. - p.height(now);
            if (self.x - p.x).hypot(dy * 0.8) > if ring { 1.12 } else { 0.92 } {
                continue;
            }
            self.collected |= 1u64 << i;
            self.last_prize = Some(p.kind);
            self.reward_time = 0.85;
            sound = 5;
            if p.kind == Potion {
                self.flight = FLIGHT;
                self.air_jump = false;
                self.vy = 4.8;
                self.grounded = false;
                self.grace = 0.;
                self.dive = Dive::Ready;
                sound = 11;
            }
            if p.kind == Feather {
                self.double = DOUBLE;
                if !self.grounded {
                    self.air_jump = true;
                }
                sound = 11;
            }
        }
        sound
    }
}
