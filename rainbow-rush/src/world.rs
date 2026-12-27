// Distances in metres. d increases down the course (world -Z).
use crate::geometry::{Mat, I};
use crate::prizes::{Pickup, Prize, FLIGHT, SLOW};
pub const JUNGLE: usize = 7;
pub const WORLDS: usize = 12;
pub const HEIGHT: f32 = 5.2;
pub const NAMES: [&str; WORLDS] = [
    "Kirschstart",
    "Limettenwald",
    "Mandarinenturm",
    "Lagune",
    "Sonnenhöhe",
    "Sternenpfad",
    "Wolkenschloss",
    "Lianendschungel",
    "Windgipfel",
    "Kugelhügel",
    "Pendelpalast",
    "Regenbogenkern",
];
pub const COLORS: [u32; WORLDS] = [
    0xff3451, 0x27db70, 0xff842d, 0x16c7ff, 0xffcd21, 0x655aff, 0xe349f9, 0x13b679,
    0x39c6ff, 0xd96b2b, 0xb04cff, 0xff5fa8,
];
pub const SKINS: [u32; 8] = [
    0x09eced, 0xff4385, 0xb06aff, 0xffb21d, 0x59ef62, 0x4085ff, 0xff4853, 0xfff9df,
];
pub const PRESETS: [u32; 6] = [0, 9, 18, 27, 12, 5];
pub const MAX_PLAYERS: usize = 5;
pub const TEAM_COLORS: [u32; MAX_PLAYERS] = [0x19e4ff, 0xff70bc, 0xffd928, 0xa184ff, 0xff863b];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Tile,
    Start,
    Beam,
    Moving,
    Spring,
    Belt,
    Vine,
    Canopy,
    Fragile(usize),
    Check,
    Left,
    Right,
    Finish,
    BarBridge,
    Boost,
}
use Kind::*;
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub x: f32,
    pub d: f32,
    pub y: f32,
    pub w: f32,
    pub l: f32,
    pub kind: Kind,
}
impl Floor {
    pub fn at(self, t: f32) -> f32 {
        self.x
            + if self.kind == Moving {
                (t * 1.35 + self.d).sin() * 1.65
            } else {
                0.
            }
    }
    pub fn contains(self, x: f32, d: f32, t: f32) -> bool {
        (self.at(t) - x).abs() < self.w * 0.5 + 0.12 && (self.d - d).abs() < self.l * 0.5 + 0.12
    }
}
#[derive(Clone, Copy, PartialEq)]
pub enum Trap {
    Wall,
    Press,
    Spinner,
    Laser,
    SlowRay,
    Keeper,
    Pendulum,
    Boulder,
    Wind,
    Monster,
}
#[derive(Clone, Copy)]
pub struct Hazard {
    pub kind: Trap,
    pub d: f32,
    pub side: f32,
}
impl Hazard {
    pub fn reach(self, t: f32) -> f32 {
        (2.6 + 3.1 * (t * 2.35 + self.d).sin()).clamp(0.1, 5.25)
    }
    pub fn rod(self, t: f32) -> Rod {
        Rod {
            rotation: I.ry(-(t * 1.65 + self.d)),
        }
    }
    pub fn pendulum_angle(self, t: f32) -> f32 {
        (t * 1.85 + self.d * 0.41 + self.side * 0.9).sin() * 0.92
    }
    pub fn pendulum_head(self, t: f32) -> (f32, f32) {
        let a = self.pendulum_angle(t);
        (a.sin() * 3.2, 4.35 - a.cos() * 3.2)
    }
    pub fn boulder_x(self, t: f32) -> f32 {
        (t * 1.55 + self.d * 0.53 + self.side * 1.1).sin() * 3.05
    }
    pub fn monster_x(self, t: f32) -> f32 {
        (t * 1.9 + self.d * 0.7 + self.side * 1.4).sin() * 3.1
    }
    pub fn monster_dir(self, t: f32) -> f32 {
        (t * 1.9 + self.d * 0.7 + self.side * 1.4).cos().signum()
    }
}

// Physics and rendering use the same local axes and outer dimensions.
pub struct Rod {
    pub rotation: Mat,
}
impl Rod {
    pub const LENGTH: f32 = 7.36;
    pub const WIDTH: f32 = 0.49;
    pub const HEIGHT: f32 = 0.47;
    pub const CENTER_Y: f32 = 0.54;
    const PLAYER_RADIUS: f32 = 0.20;
    pub const REACH: f32 = Self::LENGTH * 0.5 + Self::WIDTH * 0.5 + Self::PLAYER_RADIUS;

    pub fn hits(&self, x: f32, delta_d: f32, feet: f32) -> bool {
        if feet >= Self::CENTER_Y + Self::HEIGHT * 0.5 {
            return false;
        }
        // Project world (x, -delta_d) onto the two columns of the rendered
        // rotation, then measure the runner's distance to the local box.
        let m = self.rotation.0;
        let along = x * m[0] - delta_d * m[2];
        let across = x * m[8] - delta_d * m[10];
        let dx = (along.abs() - Self::LENGTH * 0.5).max(0.);
        let dz = (across.abs() - Self::WIDTH * 0.5).max(0.);
        dx * dx + dz * dz < Self::PLAYER_RADIUS * Self::PLAYER_RADIUS
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Bar {
    pub spawn_x: f32,
    pub spawn_d: f32,
    pub x: f32,
    pub d: f32,
    pub y: f32,
    pub len: f32,
    pub need: usize,
    pub target_x: f32,
    pub target_d: f32,
    pub solved: bool,
    pub carried: bool,
    pub holders: u8,
}
impl Bar {
    pub fn grip_offset(&self, side: u8) -> f32 {
        if self.need == 1 {
            0.
        } else if self.need == 2 {
            if side == 2 {
                self.len * 0.5
            } else {
                -self.len * 0.5
            }
        } else {
            match side {
                1 => -self.len * 0.5,
                2 => 0.,
                _ => self.len * 0.5,
            }
        }
    }
}
pub struct Course {
    pub id: usize,
    pub size: usize,
    pub floors: Vec<Floor>,
    pub traps: Vec<Hazard>,
    pub stars: Vec<(f32, f32, f32)>,
    pub prizes: Vec<Pickup>,
    pub keeper_x: f32,
    pub keeper_d: Option<f32>,
    pub gate: f32,
    pub end: f32,
    pub laser: bool,
    pub cliff: f32,
    pub ladder: bool,
    pub breaks: [f32; 4],
    pub bar: Option<Bar>,
}
impl Course {
    pub fn new(id: usize) -> Self {
        Self::for_team(id, 1)
    }
    pub fn for_team(id: usize, size: usize) -> Self {
        assert!((1..=MAX_PLAYERS).contains(&size));
        let mut c = Self {
            id,
            size,
            floors: vec![],
            traps: vec![],
            stars: vec![],
            prizes: vec![],
            keeper_x: 0.,
            keeper_d: None,
            gate: 0.,
            end: 0.,
            laser: id % 2 == 1 && id != JUNGLE,
            cliff: 0.,
            ladder: false,
            breaks: [0.; 4],
            bar: None,
        };
        let team_width = (2.55 * size as f32 + 0.8).max(8.);
        let bank = if size > 2 { 12.8 } else { 7. };
        c.tile(Start, 0., 0., team_width, 9., 0.);
        let patterns = [
            "jbczhgwqjp",
            "wpmchgzbrjq",
            "sbrchgjpwoq",
            "mpwchgrmsaq",
            "sjmchgpbrdq",
            "rpmchgswmoq",
            "wsmprchgbspmrdq",
            "vtfchgrtmbs",
            "zawmdcgzsbrHq",
            "ozfcmoghkdzbq",
            "dzmbacgdzksHq",
            "zafmdocbgkdoszHbmrq",
        ];
        let mut side = 1.;
        for part in patterns[id].chars() {
            side = -side;
            match part {
                'j' => {
                    for i in 0..3 {
                        c.tile(
                            Tile,
                            if i == 1 { side * 1.4 } else { 0. },
                            if i == 1 { 0.65 } else { 0. },
                            4.,
                            4.,
                            2.3 + id as f32 * 0.12,
                        );
                    }
                }
                'b' => {
                    c.tile(Tile, 0., 0., 5., 4., 0.);
                    c.tile(Beam, 0., 0., 1.35 - id as f32 * 0.085, 12., 0.);
                    c.tile(Tile, 0., 0., 5., 4., 0.);
                }
                'm' => {
                    for _ in 0..3 {
                        c.tile(Moving, 0., 0., 3.7, 4.2, 2.4);
                    }
                }
                'v' => {
                    c.tile(Vine, 0., 0., 8.6, 8.5, 0.);
                    c.cliff = c.end;
                    c.tile(Canopy, 0., HEIGHT, 8.6, 8., 0.);
                    for i in [2., 1., 0.] {
                        c.tile(Tile, 0., HEIGHT * i / 3., 6., 5.6, 1.3);
                    }
                }
                'f' => {
                    for i in 0..4 {
                        c.tile(
                            Fragile(i),
                            if i % 2 == 0 { -0.65 } else { 0.65 },
                            0.,
                            4.6,
                            4.4,
                            1.95,
                        );
                    }
                }
                't' | 's' => {
                    if part == 't' {
                        c.tile(Belt, 0., 0., 5., 9., 0.);
                    }
                    c.tile(Spring, 0., 0., 5., 4.5, 0.);
                    c.tile(Tile, 0., 1.4, 6., 6., 5.25);
                    c.tile(Tile, side * 1.5, 0.7, 4., 4., 2.);
                }
                'w' | 'p' | 'r' => {
                    let length = if part == 'r' { 12. } else { 18. };
                    c.tile(Tile, 0., 0., 7.6, length, 0.);
                    if part == 'r' {
                        c.traps.push(Hazard {
                            kind: Trap::Spinner,
                            d: c.end - 6.,
                            side,
                        });
                    } else {
                        for i in 0..2 {
                            c.traps.push(Hazard {
                                kind: if part == 'p' { Trap::Press } else { Trap::Wall },
                                d: c.end - 5. - 8. * i as f32,
                                side: if i == 0 { side } else { -side },
                            });
                        }
                    }
                }
                'c' => {
                    c.tile(Check, 0., 0., 7., 6., 0.);
                }
                'h' | 'H' => {
                    let heavy = part == 'H';
                    let need = if heavy { size.min(3) } else if id == 0 { 1 } else { 2 };
                    let len = match need {
                        1 => 2.2,
                        2 => 4.2,
                        _ => 5.8,
                    };
                    let width = if need == 3 { 11.5 } else { 9. };
                    c.tile(Tile, 0., 0., width, 9., 0.);
                    let target_x = 0.;
                    let target_d = c.end - 1.2;
                    let solved = size == 1;
                    let (x, d, y) = if solved {
                        (target_x, target_d, 0.45)
                    } else {
                        (0., c.end - 4.6, 0.18)
                    };
                    c.bar = Some(Bar {
                        spawn_x: 0.,
                        spawn_d: c.end - 4.6,
                        x,
                        d,
                        y,
                        len,
                        need,
                        target_x,
                        target_d,
                        solved,
                        carried: false,
                        holders: 0,
                    });
                    let start = c.end;
                    let gap = 3.2;
                    c.floors.push(Floor {
                        kind: BarBridge,
                        x: 0.,
                        d: start + gap * 0.5,
                        y: 0.,
                        w: if need == 3 { 3.4 } else { 2.6 },
                        l: gap + 0.6,
                    });
                    c.end = start + gap;
                }
                'z' => {
                    c.tile(Tile, 0., 0., 7., 5.5, 0.);
                    c.tile(Boost, 0., 0., 6., 8.5, 0.);
                    c.tile(Tile, 0., 0., 7., 5.5, 0.);
                }
                'a' => {
                    c.tile(Tile, 0., 0., 10.5, 16., 0.);
                    c.traps.push(Hazard {
                        kind: Trap::Wind,
                        d: c.end - 8.,
                        side,
                    });
                }
                'd' => {
                    c.tile(Tile, 0., 0., 8.5, 18., 0.);
                    for i in 0..2 {
                        c.traps.push(Hazard {
                            kind: Trap::Pendulum,
                            d: c.end - 5. - 7.5 * i as f32,
                            side: if i == 0 { side } else { -side },
                        });
                    }
                }
                'o' => {
                    c.tile(Tile, 0., 0., 8.5, 20., 0.);
                    for i in 0..2 {
                        c.traps.push(Hazard {
                            kind: Trap::Boulder,
                            d: c.end - 5. - 9.5 * i as f32,
                            side: if i == 0 { side } else { -side },
                        });
                    }
                }
                'k' => {
                    c.tile(Tile, 0., 0., 8., 14., 0.);
                    let kd = c.end - 7.;
                    c.keeper_d = Some(kd);
                    c.traps.push(Hazard {
                        kind: Trap::Keeper,
                        d: kd,
                        side: 1.,
                    });
                }
                'q' => {
                    c.tile(Tile, 0., 0., 8.5, 15., 0.);
                    for i in 0..2 {
                        c.traps.push(Hazard {
                            kind: Trap::Monster,
                            d: c.end - 4.5 - 6.5 * i as f32,
                            side: if i == 0 { side } else { -side },
                        });
                    }
                }
                'g' => {
                    c.tile(Left, 0., 0., bank, 8., 0.);
                    c.gate = c.end;
                    if c.laser {
                        c.traps.push(Hazard {
                            kind: Trap::Laser,
                            d: c.gate + 4.,
                            side: 1.,
                        })
                    }
                    c.tile(Right, 0., 0., bank, 8., 11.);
                    c.tile(Tile, 0., 0., 8., 13., 0.);
                    c.traps.push(Hazard {
                        kind: Trap::SlowRay,
                        d: c.end - 7.,
                        side: 1.,
                    });
                    if matches!(id, 2 | 4 | 6 | JUNGLE) {
                        c.tile(Tile, 0., 0., 8., 12., 0.);
                        c.keeper_d = Some(c.end - 6.);
                        c.traps.push(Hazard {
                            kind: Trap::Keeper,
                            d: c.end - 6.,
                            side: 1.,
                        });
                    }
                }
                _ => unreachable!(),
            }
        }
        c.tile(
            Finish,
            0.,
            0.,
            team_width,
            if size > 2 { 14. } else { 10. },
            1.75,
        );
        c.place_prizes();
        c
    }
    fn tile(&mut self, kind: Kind, x: f32, y: f32, w: f32, l: f32, gap: f32) {
        let d = self.end + l * 0.5 + gap;
        self.floors.push(Floor {
            x,
            d,
            y,
            w,
            l,
            kind,
        });
        self.end = d + l * 0.5;
        if (kind == Tile && l < 7. || kind == Beam) && self.stars.len() < 30 {
            self.stars.push((x, y + 1., d));
        }
    }
    pub fn start_pad(&self, slot: usize) -> Pad {
        let spacing = if self.size == 2 { 3.3 } else { 2.55 };
        Pad((slot as f32 - (self.size - 1) as f32 * 0.5) * spacing, 5.8)
    }
    pub fn spawn(&self, slot: usize, skin: u32) -> Player {
        let mut p = Player::new(skin);
        p.x = self.start_pad(slot).0;
        p.slot = slot;
        p
    }
    pub fn switch(&self, pair: usize, far: bool) -> Pad {
        if self.size <= 2 {
            return if far {
                Pad(1.75, self.gate + 13.)
            } else {
                Pad(-1.75, self.gate - 2.)
            };
        }
        // Keep a clear middle lane. Pair j links runner j+2 on this bank
        // to runner j+1 on the far bank, whose pad frees them.
        let index = if far {
            (pair + self.id) % (self.size - 1)
        } else {
            pair
        };
        let side = if index % 2 == 0 { -1. } else { 1. };
        let row = index / 2;
        let (offset, depth) = match self.id {
            0 | 1 => (2.35 + row as f32 * 2.54, 2.45),
            2 | 3 => (3.4, 2.1 + row as f32 * 3.65),
            4 | 5 => (2.4 + row as f32 * 2.5, 2.1 + row as f32 * 3.5),
            _ => (
                4.8 - row as f32 * 2.4,
                if index == 0 || index == 3 { 2.1 } else { 5.75 },
            ),
        };
        Pad(
            side * offset,
            if far {
                self.gate + 11. + depth
            } else {
                self.gate - depth
            },
        )
    }
    pub fn podium(&self, slot: usize) -> Pad {
        let x = self.start_pad((slot + self.id) % self.size).0;
        let curve = if self.id % 2 == 0 { 0.34 } else { -0.34 };
        Pad(x, self.end - 3.65 + curve * x.abs())
    }
    pub fn positions(&self, players: &[Player; MAX_PLAYERS], present: u32) -> Relay {
        let mut r = Relay {
            present,
            ..Default::default()
        };
        for (i, p) in players[..self.size].iter().enumerate() {
            if present & (1 << i) == 0 {
                continue;
            }
            if self.start_pad(i).holds(p) {
                r.start |= 1 << i;
            }
            for j in 0..self.size - 1 {
                if i == j + 1 && self.switch(j, false).holds(p) {
                    r.near |= 1 << j;
                }
                if i == j && self.switch(j, true).holds(p) {
                    r.far |= 1 << j;
                }
            }
            if p.grounded && p.d >= self.gate + 11. {
                r.across |= 1 << i;
            }
            let at_goal = if self.size > 2 {
                self.podium(i).holds(p)
            } else {
                self.near_exit(p)
            };
            if at_goal {
                r.finish |= 1 << i;
            }
        }
        r
    }
    // The host timestamps collapsing tiles on the shared course clock.
    pub fn update_stations(&mut self, players: &[Player], now: f32) {
        if self.id != JUNGLE {
            return;
        }
        for p in players.iter().filter(|p| p.grounded) {
            if !self.ladder
                && (p.y - HEIGHT).abs() < 0.05
                && (p.x - 1.75).hypot(p.d - self.cliff - 2.6) < 1.17
            {
                self.ladder = true;
            }
            for f in &self.floors {
                if let Fragile(i) = f.kind {
                    if (self.breaks[i] == 0. || self.breaks[i] + 2.35 <= now)
                        && p.y.abs() < 0.05
                        && f.contains(p.x, p.d, now)
                    {
                        self.breaks[i] = now + 1.4;
                    }
                }
            }
        }
    }
    pub fn gone(&self, kind: Kind, t: f32) -> bool {
        if let Fragile(i) = kind {
            let at = self.breaks[i];
            at > 0. && t >= at && t < at + 2.35
        } else {
            false
        }
    }
    pub fn all(&self) -> u32 {
        (1 << self.size) - 1
    }
    pub fn handoff_hint(&self, slot: usize, p: &Player, r: Relay, local: bool) -> String {
        if p.d > self.gate + 10. {
            if slot + 1 == self.size {
                return "Warte hier auf alle im Team!".into();
            }
            if r.far & (1 << slot) != 0 {
                return if local {
                    format!("{} ist frei! Jetzt wechseln.", slot + 2)
                } else {
                    format!("Halte die {} für Spieler {}!", slot + 1, slot + 2)
                };
            }
            return format!("Stell dich hier auf die {}!", slot + 1);
        }
        let held = (r.near | r.far).count_ones();
        if slot > 0 && r.far & (1 << (slot - 1)) == 0 {
            return if r.near & (1 << (slot - 1)) != 0 {
                if local {
                    format!("{} aktiv! Jetzt wechseln.", slot + 1)
                } else {
                    format!("Halte die {}, bis {} drüben ist!", slot + 1, slot)
                }
            } else {
                format!(
                    "Halte die {}!   {} / {} aktiv",
                    slot + 1,
                    held,
                    self.size - 1
                )
            };
        }
        if held < self.size as u32 - 1 {
            return format!(
                "{}  {} / {}   Warte auf die anderen!",
                if self.laser { "Laser" } else { "Brücke" },
                held,
                self.size - 1
            );
        }
        if slot + 1 == self.size {
            "Jetzt kannst du hinüber!".into()
        } else {
            format!("Lauf rüber auf die {}!", slot + 1)
        }
    }
    // Raised numbered discs only admit their own runner. Deflect a wrong
    // landing to the rim rather than triggering the pad or resetting them.
    pub fn respect_numbers(&self, p: &mut Player, slot: usize, launch: bool, latch: bool) {
        if self.size == 1 || !p.grounded || p.y.abs() > 0.05 {
            return;
        }
        let mut guard = |pad: Pad, owner: usize| {
            if slot == owner {
                return;
            }
            let dx = p.x - pad.0;
            let dd = p.d - pad.1;
            let dist = dx.hypot(dd);
            if dist < 1.17 {
                if dist < 0.001 {
                    p.d = pad.1 - 1.18;
                } else {
                    p.x = pad.0 + 1.18 * dx / dist;
                    p.d = pad.1 + 1.18 * dd / dist;
                }
            }
        };
        for j in 0..self.size {
            if !launch {
                guard(self.start_pad(j), j);
            }
            if self.size > 2 {
                guard(self.podium(j), j);
            }
            if j + 1 < self.size && !latch {
                guard(self.switch(j, false), j + 1);
                guard(self.switch(j, true), j);
            }
        }
    }
    pub fn bridge(&self) -> Floor {
        Floor {
            kind: Tile,
            x: 0.,
            d: self.gate + 5.5,
            w: if self.laser { 5. } else { 3.4 },
            l: 11.,
            y: 0.,
        }
    }
    pub fn bar_open(&self) -> bool {
        self.bar.as_ref().map_or(true, |b| b.solved)
    }
    pub fn near_exit(&self, p: &Player) -> bool {
        p.grounded && p.d >= self.end - 5.8
    }
    // Two (or one) runners toggle onto the grips, lift the pole and carry it
    // together into the socket. The host runs this for every seat.
    pub fn update_bars(&mut self, players: &mut [Player], present: u32, rising: u32) -> bool {
        let mut ps = [Player::new(0); MAX_PLAYERS];
        let n = players.len().min(MAX_PLAYERS);
        ps[..n].copy_from_slice(&players[..n]);
        let mut solved_now = false;
        if let Some(bar) = self.bar.as_mut() {
            if !bar.solved {
                for i in 0..n {
                    if present & (1 << i) == 0 {
                        ps[i].bar = 0;
                        continue;
                    }
                    if ps[i].carried != 0 && ps[i].bar != 0 {
                        ps[i].bar = 0;
                    }
                    if rising & (1 << i) != 0 && ps[i].carried == 0 && ps[i].grab == 0 {
                        if ps[i].bar != 0 {
                            ps[i].bar = 0;
                        } else if (ps[i].y - bar.y).abs() < 0.75 {
                            let near_d = (ps[i].d - bar.d).abs() < 1.05;
                            let mut chosen = 0u8;
                            for side in 1..=bar.need as u8 {
                                if ps[..n].iter().any(|q| q.bar == side) {
                                    continue;
                                }
                                let gx = bar.x + bar.grip_offset(side);
                                if near_d && (ps[i].x - gx).abs() < 1.05 {
                                    chosen = side;
                                    break;
                                }
                            }
                            if chosen != 0 {
                                ps[i].bar = chosen;
                            }
                        }
                    }
                }
                let mut holders = 0u32;
                let mut count = 0usize;
                for i in 0..n {
                    if ps[i].bar != 0 && present & (1 << i) != 0 {
                        holders |= 1 << i;
                        count += 1;
                    }
                }
                bar.holders = holders as u8;
                if count >= bar.need {
                    let mut sx = 0.;
                    let mut sd = 0.;
                    let mut sy = 0.;
                    for i in 0..n {
                        if ps[i].bar != 0 {
                            sx += ps[i].x;
                            sd += ps[i].d;
                            sy += ps[i].y;
                        }
                    }
                    let k = count as f32;
                    bar.x = sx / k;
                    bar.d = sd / k;
                    bar.y = sy / k + 0.95;
                    bar.carried = true;
                    if (bar.x - bar.target_x).hypot(bar.d - bar.target_d) < 1.15 {
                        bar.solved = true;
                        bar.carried = false;
                        bar.x = bar.target_x;
                        bar.d = bar.target_d;
                        bar.y = 0.45;
                        bar.holders = 0;
                        for p in ps[..n].iter_mut() {
                            p.bar = 0;
                        }
                        solved_now = true;
                    } else {
                        let bx = bar.x;
                        let bd = bar.d;
                        for i in 0..n {
                            let side = ps[i].bar;
                            if side != 0 {
                                ps[i].x = bx + bar.grip_offset(side);
                                ps[i].d = bd;
                                ps[i].vy = 0.;
                            }
                        }
                    }
                } else {
                    if bar.carried {
                        bar.x = bar.spawn_x;
                        bar.d = bar.spawn_d;
                    }
                    bar.carried = false;
                    bar.y = 0.18;
                    let bx = bar.x;
                    let bd = bar.d;
                    for i in 0..n {
                        let side = ps[i].bar;
                        if side != 0 {
                            ps[i].x = bx + bar.grip_offset(side);
                            ps[i].d = bd;
                        }
                    }
                }
            }
        }
        players[..n].copy_from_slice(&ps[..n]);
        solved_now
    }
}

// Carry a teammate while grab is held. Works from the host snapshot and on
// a single device, where only the active runner advances.
pub fn update_grabs(players: &mut [Player], present: u32) {
    let mut ps = [Player::new(0); MAX_PLAYERS];
    let n = players.len().min(MAX_PLAYERS);
    ps[..n].copy_from_slice(&players[..n]);
    for i in 0..n {
        if present & (1 << i) == 0 {
            ps[i].grab = 0;
            ps[i].carried = 0;
            continue;
        }
        if ps[i].carried != 0 {
            let c = (ps[i].carried - 1) as usize;
            if c >= n || present & (1 << c) == 0 || ps[c].grab != (i + 1) as u8 {
                ps[i].carried = 0;
            }
        }
        if ps[i].grab != 0 {
            let t = (ps[i].grab - 1) as usize;
            let release = t >= n
                || t == i
                || present & (1 << t) == 0
                || ps[t].carried != (i + 1) as u8
                || !ps[i].grab_held
                || ps[i].bar != 0;
            if release {
                if t < n {
                    ps[t].carried = 0;
                    ps[t].x = ps[i].x;
                    ps[t].d = ps[i].d;
                    ps[t].y = ps[i].y;
                    ps[t].grounded = ps[i].grounded;
                    ps[t].vy = 0.;
                }
                ps[i].grab = 0;
            }
        }
    }
    for i in 0..n {
        if present & (1 << i) == 0
            || ps[i].carried != 0
            || ps[i].bar != 0
            || !ps[i].grab_held
            || ps[i].grab != 0
        {
            continue;
        }
        let mut best: Option<(usize, f32)> = None;
        for j in 0..n {
            if j == i || present & (1 << j) == 0 {
                continue;
            }
            if ps[j].carried != 0 || ps[j].bar != 0 {
                continue;
            }
            let dist = (ps[i].x - ps[j].x).hypot(ps[i].d - ps[j].d);
            if dist < 1.8 && (ps[i].y - ps[j].y).abs() < 1.5 {
                if best.map_or(true, |(_, bd)| dist < bd) {
                    best = Some((j, dist));
                }
            }
        }
        if let Some((j, _)) = best {
            ps[i].grab = (j + 1) as u8;
            ps[j].carried = (i + 1) as u8;
        }
    }
    for i in 0..n {
        let carrier = ps[i].carried;
        if carrier != 0 {
            let c = (carrier - 1) as usize;
            if c < n && ps[c].grab == (i + 1) as u8 {
                ps[i].x = ps[c].x;
                ps[i].d = ps[c].d;
                ps[i].y = ps[c].y + 1.95;
                ps[i].vy = 0.;
                ps[i].grounded = false;
                ps[i].climb = 0;
                ps[i].stun = 0.;
                ps[i].dive = Dive::Ready;
                ps[i].bar = 0;
            } else {
                ps[i].carried = 0;
            }
        }
    }
    players[..n].copy_from_slice(&ps[..n]);
}
#[derive(Clone, Copy, Debug)]
pub struct Pad(pub f32, pub f32);
impl Pad {
    pub fn holds(self, p: &Player) -> bool {
        p.grounded && p.y.abs() < 0.05 && (p.x - self.0).hypot(p.d - self.1) <= 1.16
    }
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Relay {
    pub present: u32,
    pub start: u32,
    pub near: u32,
    pub far: u32,
    pub across: u32,
    pub finish: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dive {
    Ready,
    Air(f32),
    Slide(f32),
}
impl Dive {
    pub const RECOVERY: f32 = 0.26;
    pub fn pose(self) -> f32 {
        let t = match self {
            Self::Ready => 0.,
            Self::Air(age) => age / 0.12,
            Self::Slide(age) => (Dive::RECOVERY - age) / 0.17,
        }
        .clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub x: f32,
    pub d: f32,
    pub y: f32,
    pub vy: f32,
    pub skin: u32,
    pub angle: f32,
    pub stride: f32,
    pub grounded: bool,
    pub dive: Dive,
    pub check: usize,
    pub stars: u32,
    pub collected: u64,
    pub last_prize: Option<Prize>,
    pub reward_time: f32,
    pub flight: f32,
    pub double: f32,
    pub slowed: f32,
    pub air_jump: bool,
    pub grace: f32,
    pub buffer: f32,
    pub flash: f32,
    pub slot: usize,
    pub climb: u8,
    pub stun: f32,
    pub impulse: [f32; 2],
    grip_delay: f32,
    pub deaths: u32,
    pub bar: u8,
    pub grab: u8,
    pub carried: u8,
    pub grab_held: bool,
}
impl Player {
    pub fn new(skin: u32) -> Self {
        Self {
            x: 0.,
            d: 3.,
            y: 0.,
            vy: 0.,
            skin,
            angle: std::f32::consts::PI,
            stride: 0.,
            grounded: true,
            dive: Dive::Ready,
            check: 0,
            stars: 0,
            collected: 0,
            last_prize: None,
            reward_time: 0.,
            flight: 0.,
            double: 0.,
            slowed: 0.,
            air_jump: false,
            grace: 0.1,
            buffer: 0.,
            flash: 0.,
            slot: 0,
            climb: 0,
            stun: 0.,
            impulse: [0.; 2],
            grip_delay: 0.,
            deaths: 0,
            bar: 0,
            grab: 0,
            carried: 0,
            grab_held: false,
        }
    }
    pub fn restart(&mut self, c: &Course) {
        let checkpoint = c.floors[self.check];
        self.x = if self.check == 0 {
            c.start_pad(self.slot).0
        } else {
            checkpoint.x
        };
        self.d = checkpoint.d;
        self.y = checkpoint.y;
        self.stun = 0.;
        self.air_jump = false;
        self.flight = 0.;
        self.double = 0.;
        self.reward_time = 0.;
        self.climb = 0;
        self.grip_delay = 0.;
        self.vy = 0.;
        self.grounded = true;
        self.dive = Dive::Ready;
        self.angle = std::f32::consts::PI;
        self.grace = 0.1;
        self.buffer = 0.;
        self.flash = 0.44;
    }
    fn climb_step(&mut self, c: &Course, step: f32, input: Control) -> bool {
        if c.id != JUNGLE {
            return false;
        }
        self.grip_delay = (self.grip_delay - step).max(0.);
        if self.climb == 0
            && self.grip_delay == 0.
            && input.d > 0.1
            && self.d >= c.cliff - 1.33
            && self.d < c.cliff
            && self.y >= -0.05
            && self.y < HEIGHT
            && self.stun < 0.7
            && (self.slot == 0 || c.ladder)
        {
            if (self.x + 1.75).abs() < 1.05 {
                self.climb = 1;
            } else if c.ladder && (self.x - 1.75).abs() < 1.05 {
                self.climb = 2;
            }
            if self.climb != 0 {
                self.vy = 0.;
                self.grace = 0.;
                self.grounded = false;
                self.buffer = 0.;
                self.dive = Dive::Ready;
                self.angle = std::f32::consts::PI;
            }
        }
        if self.climb == 0 {
            return false;
        }
        if self.buffer > 0. {
            self.buffer = 0.;
            self.vy = 7.6;
            self.grip_delay = 0.36;
            self.climb = 0;
            return false;
        }
        self.x = if self.climb == 1 { -1.75 } else { 1.75 };
        self.d = c.cliff - 0.58;
        self.y += step * input.d * if self.climb == 1 { 3.5 } else { 5. };
        self.stride += step * input.d * 9.;
        if self.y >= HEIGHT {
            self.y = HEIGHT;
            self.d = c.cliff + 0.55;
            self.grounded = true;
            self.climb = 0;
        } else if self.y < 0. {
            self.y = 0.;
            self.grounded = true;
            self.climb = 0;
            self.d -= 0.5;
        }
        true
    }
    // Small steps keep landings and the laser barriers stable at low frame rates.
    pub fn advance(&mut self, c: &Course, open: bool, t: f32, dt: f32, input: Control) -> u32 {
        let mut event = 0;
        if input.jump {
            self.buffer = 0.14
        }
        if input.reset {
            self.restart(c);
            return 1;
        }
        let steps = (dt * 120.).ceil().max(1.) as usize;
        let step = dt / steps as f32;
        for i in 0..steps {
            let now = t - dt + step * (i + 1) as f32;
            self.flash = (self.flash - step).max(0.);
            self.stun = (self.stun - step).max(0.);
            self.slowed = (self.slowed - step).max(0.);
            self.flight = (self.flight - step).max(0.);
            self.double = (self.double - step).max(0.);
            self.reward_time = (self.reward_time - step).max(0.);
            if self.climb_step(c, step, input) {
                continue;
            }
            let old = (self.x, self.d, self.y);
            if self.grounded {
                self.grace = 0.105;
                for floor in &c.floors {
                    if floor.kind == Belt && floor.contains(self.x, self.d, now - step) {
                        self.d += step * 4.6;
                    }
                    if floor.kind == Boost && floor.contains(self.x, self.d, now - step) {
                        self.d += step * 8.4;
                    }
                    if floor.kind == Moving && floor.contains(self.x, self.d, now - step) {
                        self.x += floor.at(now) - floor.at(now - step);
                    }
                }
            } else {
                self.grace -= step
            }
            let moving = input.x.abs() + input.d.abs() > 0.01;
            if moving && self.dive == Dive::Ready {
                self.angle = input.x.atan2(-input.d);
            }
            let flying = self.flight > 0. && self.dive == Dive::Ready;
            if flying {
                self.buffer = 0.;
                self.air_jump = false;
            } else if self.buffer > 0.
                && (self.grace > 0. || (self.air_jump && self.double > 0.))
                && self.dive == Dive::Ready
            {
                let first = self.grace > 0.;
                self.air_jump = first;
                self.vy = if first { 9.8 } else { 9.1 } * if self.slowed > 0. { 0.83 } else { 1. };
                self.buffer = 0.;
                self.grace = 0.;
                event = if first { 2 } else { 3 };
            }
            // Only the first substep sees the button edge. Lock the launch
            // direction so releasing the pad mid-flight keeps the momentum.
            if i == 0 && input.dive && self.dive == Dive::Ready && self.stun < 0.8 {
                self.vy = if self.grace > 0. {
                    5.3
                } else {
                    // Briefly flatten a late dive without granting a second
                    // full jump or making an already missed ledge reachable.
                    (self.vy + 2.6).clamp(-1.2, 7.2)
                };
                self.dive = Dive::Air(0.);
                self.air_jump = false;
                self.flight = 0.;
                self.grace = 0.;
                self.buffer = 0.;
                event = 8;
            }
            self.buffer -= step;
            let (vx, vd) = match self.dive {
                Dive::Ready => {
                    self.stride = if moving { self.stride + step * 14. } else { 0. };
                    (input.x * 7.6, input.d * 7.6)
                }
                Dive::Air(age) => {
                    self.stride = 0.;
                    self.dive = Dive::Air(age + step);
                    let speed = 7.6 + 6.8 * (1. - age / 0.48).max(0.);
                    (self.angle.sin() * speed, -self.angle.cos() * speed)
                }
                Dive::Slide(age) => {
                    let speed = 7.2 * (1. - age / Dive::RECOVERY).max(0.);
                    self.dive = if age + step >= Dive::RECOVERY {
                        Dive::Ready
                    } else {
                        Dive::Slide(age + step)
                    };
                    (self.angle.sin() * speed, -self.angle.cos() * speed)
                }
            };
            let speed_factor = if self.slowed > 0. { 0.78 } else { 1. };
            let (vx, vd) = (vx * speed_factor, vd * speed_factor);
            let kick = ((self.stun - 0.62) / 0.48).clamp(0., 1.);
            self.x += (vx * (1. - kick) + self.impulse[0] * kick) * step;
            self.d = (self.d + (vd * (1. - kick) + self.impulse[1] * kick) * step)
                .clamp(0.55, c.end - 0.65);
            if c.id == JUNGLE && old.1 < c.cliff && self.y < HEIGHT {
                self.d = self.d.min(c.cliff - 0.52);
            }
            if c.id == JUNGLE && !c.ladder && c.size > 1 {
                self.d = self.d.min(c.cliff + 6.65);
            }
            // Air moves must respect unsolved team stations, including gaps
            // which used to be too long for a single jump.
            if let Some(b) = c.bar.filter(|b| !b.solved) {
                let edge = b.target_d + 1.12;
                if old.1 <= edge {
                    self.d = self.d.min(edge);
                }
            }
            if !open && old.1 <= c.gate + 4. {
                self.d = self.d.min(c.gate + 4.);
            }
            if self.flight > 0. && self.dive == Dive::Ready {
                let target = if input.thrust || self.flight > FLIGHT - 0.44 {
                    4.8
                } else {
                    -2.65
                };
                self.vy += (target - self.vy).clamp(-25. * step, 25. * step);
                self.vy = self.vy.min(((5.35 - self.y) * 6.).max(0.));
            } else {
                self.vy -= 23.5 * step;
            }
            self.y += self.vy * step;
            self.grounded = false;
            for h in &c.traps {
                let rel = self.d - h.d;
                match h.kind {
                    Trap::SlowRay => {
                        if rel.abs() < 0.34
                            && self.x.abs() < 3.78
                            && self.y < 0.88
                            && self.y > -1.5
                            && self.slowed <= 0.
                        {
                            self.slowed = SLOW;
                            event = 12;
                        }
                    }
                    Trap::Wind => {
                        if rel.abs() < 8. && self.y < 4.2 {
                            self.x += h.side * 2.4 * (now * 1.25 + h.d).sin() * step;
                        }
                    }
                    Trap::Pendulum => {
                        if self.stun <= 0. && rel.abs() < 0.88 {
                            let (hx, hy) = h.pendulum_head(now);
                            if (self.x - hx).abs() < 1.22
                                && self.y < hy + 0.85
                                && self.y + 2.1 > hy - 0.85
                            {
                                let side = if self.x >= hx { 1. } else { -1. };
                                self.impulse = [side * 8.8, -5.4];
                                self.stun = 1.1;
                                self.vy = 6.6;
                                self.air_jump = false;
                                self.flight = 0.;
                                self.dive = Dive::Ready;
                                self.buffer = 0.;
                                self.grace = 0.;
                                event = 10;
                            }
                        }
                    }
                    Trap::Boulder => {
                        if self.stun <= 0. && rel.abs() < 1.35 {
                            let bx = h.boulder_x(now);
                            if (self.x - bx).abs() < 1.62 && self.y < 1.78 {
                                let side = if self.x >= bx { 1. } else { -1. };
                                self.impulse = [side * 9.2, -4.8];
                                self.stun = 1.05;
                                self.vy = 6.4;
                                self.air_jump = false;
                                self.flight = 0.;
                                self.dive = Dive::Ready;
                                self.buffer = 0.;
                                self.grace = 0.;
                                event = 10;
                            }
                        }
                    }
                    Trap::Monster => {
                        if self.stun <= 0. && rel.abs() < 0.82 {
                            let mx = h.monster_x(now);
                            if (self.x - mx).abs() < 1.08 && self.y < 1.28 {
                                let side = if self.x >= mx { 1. } else { -1. };
                                self.impulse = [side * 8.4, -4.4];
                                self.stun = 0.95;
                                self.vy = 6.2;
                                self.air_jump = false;
                                self.flight = 0.;
                                self.dive = Dive::Ready;
                                self.buffer = 0.;
                                self.grace = 0.;
                                event = 10;
                            }
                        }
                    }
                    Trap::Keeper => {
                        if self.stun <= 0.
                            && rel.abs() < 0.77
                            && (self.x - c.keeper_x).abs() < 1.25
                            && self.y < 1.38
                            && self.y > -1.
                        {
                            let side = if self.x >= c.keeper_x { 1. } else { -1. };
                            self.impulse = [side * 8.6, -7.2];
                            self.stun = 1.1;
                            self.vy = 6.9;
                            self.air_jump = false;
                            self.flight = 0.;
                            self.dive = Dive::Ready;
                            self.buffer = 0.;
                            self.grace = 0.;
                            event = 10;
                        }
                    }
                    Trap::Wall => {
                        if rel.abs() < 0.89 && self.x * h.side > -1.68 && self.x * h.side < 4.2 {
                            if (old.1 - h.d).abs() >= 0.89 {
                                self.d = old.1
                            } else {
                                self.x = old.0
                            }
                        }
                    }
                    Trap::Laser => {
                        if !open && rel.abs() < 0.6 {
                            self.d = old.1;
                        }
                    }
                    Trap::Press => {
                        if rel.abs() < 0.97
                            && self.x * h.side > 3.75 - h.reach(now) - 0.25
                            && self.y < 1.12
                        {
                            self.deaths += 1;
                            self.restart(c);
                            return 1;
                        }
                    }
                    Trap::Spinner => {
                        if self.stun <= 0.
                            && rel.abs() <= Rod::REACH
                            && h.rod(now).hits(self.x, rel, self.y)
                        {
                            // Tangent of the rotating arm in (x,d). At the hub
                            // use the arm's normal instead of a zero vector.
                            let r = self.x.hypot(rel);
                            let speed = 9.6 + 0.85 * r;
                            let m = h.rod(now).rotation.0;
                            self.impulse = if r > 0.08 {
                                [speed * rel / r, -speed * self.x / r]
                            } else {
                                [-speed * m[2], -speed * m[0]]
                            };
                            self.stun = 1.1;
                            self.air_jump = false;
                            self.flight = 0.;
                            self.dive = Dive::Ready;
                            self.vy = 6.9;
                            self.buffer = 0.;
                            self.grace = 0.;
                            event = 10;
                        }
                    }
                }
            }
            let bridge = c.bridge();
            let extra = if open || c.laser { Some(&bridge) } else { None };
            if self.vy <= 0. {
                for (j, f) in c.floors.iter().chain(extra).enumerate() {
                    if c.gone(f.kind, now) {
                        continue;
                    }
                    if f.kind == BarBridge && !c.bar_open() {
                        continue;
                    }
                    if self.y <= f.y && old.2 >= f.y - 0.002 && f.contains(self.x, self.d, now) {
                        self.grounded = true;
                        self.air_jump = false;
                        self.y = f.y;
                        self.vy = 0.;
                        if f.kind == Spring && self.d > f.d + 0.1 {
                            self.vy = 14.;
                            self.air_jump = true;
                            self.grounded = false;
                            self.dive = Dive::Ready;
                            self.grace = 0.;
                            event = 3;
                        } else if matches!(self.dive, Dive::Air(_)) {
                            self.dive = Dive::Slide(0.);
                            event = 9;
                        }
                        if matches!(f.kind, Check | Left | Right | Canopy) && j > self.check {
                            self.check = j;
                            event = 4;
                        }
                        break;
                    }
                }
            }
            if self.y < -4.8 {
                self.deaths += 1;
                self.restart(c);
                return 1;
            }
            for (i, (x, y, d)) in c.stars.iter().enumerate() {
                if self.stars & (1 << i) == 0
                    && (x - self.x).abs() < 1.
                    && (d - self.d).abs() < 1.
                    && (y - self.y - 0.85).abs() < 1.5
                {
                    self.stars |= 1 << i;
                    self.last_prize = None;
                    self.reward_time = 0.85;
                    event = 5;
                }
            }
            let pickup = self.collect(c, now);
            if pickup != 0 {
                event = pickup;
            }
        }
        event
    }
}
#[derive(Default, Clone, Copy)]
pub struct Control {
    pub x: f32,
    pub d: f32,
    pub jump: bool,
    pub thrust: bool,
    pub dive: bool,
    pub reset: bool,
    pub grab: bool,
}
impl Control {
    pub fn normalize(&mut self) {
        let len = (self.x * self.x + self.d * self.d).sqrt().max(1.);
        self.x /= len;
        self.d /= len;
    }
}
