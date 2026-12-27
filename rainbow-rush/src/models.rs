use crate::{geometry::*, world::*};
use std::f32::consts::PI;
#[path = "arcade.rs"]
mod arcade;
#[path = "jungle.rs"]
mod jungle;
impl World {
    fn ball(&mut self, m: Mat, x: f32, y: f32, z: f32, c: u32) {
        self.draw(BALL, m.scale(x, y, z), c)
    }
    fn block(&mut self, m: Mat, x: f32, y: f32, z: f32, c: u32) {
        self.draw(BOX, m.scale(x, y, z), c)
    }
    pub fn hero(
        &mut self,
        m: Mat,
        skin: u32,
        stride: f32,
        jump: bool,
        dive: Dive,
        climbing: bool,
        carrying: bool,
        time: f32,
    ) {
        let col = SKINS[(skin & 7) as usize];
        let ears = (skin >> 3) & 3;
        let accent = SKINS[((skin >> 5) & 7) as usize];
        let stripe = tint(col, 0.64);
        let blink = (time * 1.72).sin() > 0.993;
        let lean = dive.pose();
        let swing = (1. - lean) * if jump { 0.78 } else { stride.sin() * 0.49 };
        let bob = 0.018 * (time * 3.).sin() + 0.055 * swing.abs();
        // Pivot at the chest. Keep the face looking ahead through the dive.
        let body = m
            .at(0., 0.85 + bob - 0.18 * lean, 0.)
            .rx(lean * 1.48)
            .at(0., -0.85, 0.);
        self.ball(body.at(0., 0.62, 0.), 0.86, 0.96, 0.73, col);
        self.ball(body.at(0., 0.62, 0.22), 0.63, 0.69, 0.37, WHITE);
        self.draw(STAR, body.at(0., 0.64, 0.412).scale(0.39, 0.39, 0.24), GOLD);
        let head = body.at(0., 1.4, 0.).rx(-1.14 * lean).rz(swing * 0.095);
        self.ball(head, 1.56, 1.31, 1.28, col);
        self.ball(head.at(0., -0.045, 0.35), 1.31, 1.035, 0.68, INK);
        self.ball(head.at(0., -0.21, 0.675), 0.17, 0.13, 0.045, 0xff6694);
        self.ball(head.at(-0.3, 0.46, 0.393), 0.18, 0.096, 0.084, WHITE);
        for s in [-1., 1.] {
            self.ball(
                head.at(s * 0.24, 0.006, 0.66),
                0.115,
                if blink { 0.035 } else { 0.26 },
                0.055,
                WHITE,
            );
            self.ball(
                head.at(s * 0.391, -0.146, 0.609),
                0.154,
                0.076,
                0.034,
                0xff6598,
            );
            let ear = head.at(s * 0.454, 0.59, -0.04).rz(-s * 0.28);
            match ears {
                0 => {
                    self.draw(EAR, ear.scale(0.6, 0.67, 0.5), col);
                    self.draw(
                        EAR,
                        ear.at(0., 0.005, 0.071).scale(0.394, 0.43, 0.373),
                        0xff8eae,
                    );
                    for i in [0., 1.] {
                        self.ball(
                            head.at(s * 0.67, 0.04 - i * 0.14, -0.23).ry(-s * 0.81),
                            0.48,
                            0.072,
                            0.23,
                            stripe,
                        );
                    }
                }
                1 => {
                    let e = ear.rx(-0.3 + swing * s * 0.2).at(0., 0.16, 0.);
                    self.ball(e, 0.36, 1.03, 0.32, col);
                    self.ball(e.at(0., 0.05, 0.09), 0.235, 0.8, 0.18, 0xffcbda);
                }
                2 => {
                    self.ball(ear, 0.54, 0.54, 0.32, col);
                    self.ball(ear.at(0., 0., 0.106), 0.33, 0.33, 0.16, 0xffc7cf);
                }
                _ => {
                    self.ball(ear.at(0., 0., 0.12), 0.39, 0.36, 0.32, WHITE);
                    self.ball(ear.at(0., 0., 0.252), 0.186, 0.22, 0.1, INK);
                }
            }
            let arm_angle = if carrying {
                2.55
            } else if climbing {
                0.37
            } else if jump {
                2.15
            } else {
                0.43
            };
            let hand = body
                .at(s * (0.38 + 0.08 * lean), 0.84, 0.)
                .rz(s * (arm_angle + (2.31 - arm_angle) * lean))
                .rx(if climbing {
                    -2.15 + s * stride.sin() * 0.72
                } else {
                    s * swing * 1.45
                })
                .at(0., -0.245 - 0.16 * lean, 0.);
            self.ball(hand, 0.31, 0.63 + 0.36 * lean, 0.35, col);
            let boot = body
                .at(s * 0.235, 0.365 - 0.08 * lean, 0.)
                .rx(if climbing {
                    -0.62 + s * stride.sin() * 0.69
                } else {
                    -s * swing * 1.76 + 0.46 * lean
                })
                .at(0., -0.165, 0.025);
            self.ball(boot, 0.395, 0.43, 0.52, col);
            self.ball(boot.at(0., -0.119, 0.018), 0.335, 0.16, 0.415, stripe);
            match dive {
                Dive::Air(age) => {
                    // Stagger the streaks as the initial burst fades.
                    let burst = lean * ((0.58 - age) / 0.36).clamp(0., 1.);
                    if burst > 0.01 {
                        for i in 0..3 {
                            let wave = (age * 5. + i as f32 * 0.37).fract();
                            let trail = m.at(
                                s * (0.55 + i as f32 * 0.23),
                                1.14 - i as f32 * 0.26,
                                -0.82 - wave * 1.4,
                            );
                            self.ball(
                                trail,
                                0.082 * burst,
                                0.082 * burst,
                                (1.75 - wave) * burst,
                                if i == 1 { GOLD } else { WHITE },
                            );
                        }
                    }
                }
                Dive::Slide(age) => {
                    let phase = age / Dive::RECOVERY;
                    for i in 0..3 {
                        let r = (0.32 - 0.06 * i as f32) * (1. - phase);
                        if r > 0.002 {
                            self.ball(
                                m.at(
                                    s * (0.42 + phase * (0.45 + i as f32 * 0.18)),
                                    0.12 + phase * 0.32,
                                    0.09 - phase - 0.31 * i as f32,
                                ),
                                r,
                                r,
                                r,
                                WHITE,
                            );
                        }
                    }
                }
                Dive::Ready => {}
            }
        }
        if ears == 0 {
            for i in 0..7 {
                let a = i as f32 * 0.24;
                self.ball(
                    body.at(
                        a * 0.34 + (time * 4.).sin() * 0.08,
                        0.44 + a * a * 0.19,
                        -0.33 - a * 0.33,
                    ),
                    0.212,
                    0.23,
                    0.21,
                    if i % 3 == 2 { stripe } else { col },
                );
            }
            for i in [-1., 0., 1.] {
                self.ball(
                    head.at(i * 0.17, 0.51, -0.28).rx(0.64),
                    0.105,
                    0.25,
                    0.52,
                    stripe,
                );
            }
        } else {
            self.ball(body.at(0., 0.49, -0.34), 0.38, 0.37, 0.36, WHITE);
        }
        if skin & 256 != 0 {
            self.draw(DISC, body.at(0., 0.872, 0.).scale(1.05, 0.18, 1.04), accent);
            self.block(
                body.at(0.25, 0.66, -0.42).rz(0.21),
                0.23,
                0.56,
                0.09,
                accent,
            );
            if skin & 512 != 0 {
                for s in [-1., 1.] {
                    self.ball(
                        head.at(0.4 + 0.12 * s, 0.47, 0.404).rz(s * 0.42),
                        0.27,
                        0.298,
                        0.143,
                        accent,
                    );
                }
                self.ball(head.at(0.4, 0.47, 0.504), 0.17, 0.17, 0.12, GOLD);
            } else {
                self.block(head.at(0., 0.38, 0.47), 1., 0.12, 0.32, accent);
            }
        }
    }
    fn island(&mut self, m: Mat, color: u32) {
        self.draw(
            EAR,
            m.at(0., -2.36, 0.).rx(PI).scale(5.2, 4.7, 5.2),
            0x8975d7,
        );
        self.draw(DISC, m.scale(5.7, 0.63, 5.7), 0x83ef75);
        for x in [-1., 0.9] {
            self.shadow(m.at(x, 0.33, 0.).scale(1.7, 0.02, 1.46));
            self.block(m.at(x, 1., 0.), 0.35, 1.7, 0.35, 0x966484);
            self.ball(m.at(x, 2. + x * 0.48, 0.), 2.3, 2.7 + x, 2.25, color);
        }
    }
    fn digit(&mut self, m: Mat, n: usize, color: u32) {
        let segments = [0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101][n];
        let m = if n == 0 { m.at(-0.31, 0., 0.) } else { m };
        for (i, (x, z)) in [
            (0., -0.60),
            (0.31, -0.30),
            (0.31, 0.30),
            (0., 0.60),
            (-0.31, 0.30),
            (-0.31, -0.30),
            (0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            if segments & (1 << i) != 0 {
                let upright = x != 0.;
                self.block(
                    m.at(x, 0., z),
                    if upright { 0.19 } else { 0.78 },
                    0.04,
                    if upright { 0.67 } else { 0.19 },
                    color,
                );
            }
        }
    }
    fn pad(&mut self, base: Mat, pad: Pad, id: usize, on: bool, star: bool) {
        let m = base.at(pad.0, 0., -pad.1);
        let y = if on { 0.125 } else { 0.215 };
        self.draw(DISC, m.at(0., 0.055, 0.).scale(2.42, 0.14, 2.42), INK);
        self.draw(
            DISC,
            m.at(0., y, 0.).scale(2.17, 0.21, 2.17),
            if on { 0x69ff8b } else { TEAM_COLORS[id] },
        );
        self.digit(m.at(0., y + 0.125, 0.), id, INK);
        if star && !on {
            self.draw(STAR, m.at(0., 1.16, -0.54).scale(0.82, 0.82, 0.27), GOLD);
        }
    }
    fn arrow(&mut self, m: Mat, c: u32) {
        for s in [-1., 1.] {
            self.block(m.at(s * 0.372, 0., 0.).ry(-s * 0.59), 1.1, 0.048, 0.37, c);
        }
    }
    pub fn course(
        &mut self,
        c: &Course,
        players: &[Player; MAX_PLAYERS],
        active: usize,
        t: f32,
        open: bool,
        launch: bool,
        latch: bool,
        slots: Relay,
    ) {
        let coop = c.size > 1;
        let p = &players[active];
        let color = COLORS[c.id];
        let base = I.at(0., 0., p.d);
        let direction = if self.rear_view { -1. } else { 1. };
        let depth = |d: f32| (d - p.d) * direction;
        if coop && !launch {
            for i in 0..c.size {
                self.pad(base, c.start_pad(i), i, slots.start & (1 << i) != 0, true);
            }
        }
        if coop && !launch && !self.rear_view {
            for i in -1..=1 {
                self.block(
                    base.at(0., 1.41 + i as f32 * 0.91, -8.51),
                    c.floors[0].w,
                    0.74,
                    0.22,
                    INK,
                );
                let stripes = (c.floors[0].w / 1.42).floor() as i32;
                for j in -stripes..=stripes {
                    self.block(
                        base.at(j as f32 * 0.71, 1.41 + i as f32 * 0.91, -8.38)
                            .rz(-0.49),
                        0.32,
                        0.77,
                        0.06,
                        GOLD,
                    );
                }
            }
        }
        if c.id == JUNGLE {
            self.rainforest(base, p, t, direction, c.floors[0].w);
            if (-8.0..46.0).contains(&depth(c.cliff)) {
                self.treehouse(c, base, t);
            }
        } else {
            for i in -1..6 {
                let j = (p.d / 12.).floor() as i32 + i * direction as i32;
                let a = j as f32 * 12.;
                let s = if j % 2 == 0 { 1. } else { -1. };
                let m = base.at(
                    s * (11. + (a * 7.).cos() * 2.),
                    (a * 3.1).cos() * 3. - 2.,
                    -a,
                );
                self.island(
                    m,
                    if j % 3 == 0 {
                        0x5ced96
                    } else {
                        tint(color, 1.4)
                    },
                );
                let cloud = base.at(-s * 8., -5.8 + (a + t * 0.42).sin() * 0.55, -a);
                for q in [-1., 0., 1.] {
                    self.ball(cloud.at(q * 3.2, -q * q * 1.1, 0.), 6., 4.7, 5.3, 0xf5f7ff);
                }
                if j % 3 == 1 {
                    let balloon = m.at(-3. * s, 9. + (t + a).sin() * 0.8, 0.);
                    self.ball(balloon, 3.8, 4.5, 3.8, color);
                    self.ball(balloon, 2., 4.6, 3.94, WHITE);
                    self.block(balloon.at(0., -2.7, 0.), 1.16, 1.25, 1.16, GOLD);
                }
            }
        }
        let bridge = c.bridge();
        for f in c
            .floors
            .iter()
            .chain(if open || c.laser { Some(&bridge) } else { None })
        {
            if depth(f.d) < -10. || depth(f.d) > 58. {
                continue;
            }
            if c.gone(f.kind, t) {
                continue;
            }
            if f.kind == Kind::BarBridge && !c.bar_open() {
                continue;
            }
            let left = if let Kind::Fragile(i) = f.kind {
                c.breaks[i] - t
            } else {
                -1.
            };
            let shake = if left > 0. {
                0.055 * (t * 49.).sin()
            } else {
                0.
            };
            let m = base.at(f.at(t), f.y + shake, -f.d);
            let slab = match f.kind {
                Kind::Belt => 0x342d62,
                Kind::Boost => 0xff8a1f,
                Kind::Fragile(_) if left > 0. && (left * 10.) as i32 % 2 == 0 => 0xff3155,
                Kind::Fragile(_) => 0xffaa34,
                Kind::Beam if c.id == JUNGLE => 0xd8833f,
                Kind::BarBridge => 0xffd125,
                _ if f.d == bridge.d => 0x23ecd0,
                _ => color,
            };
            self.draw(
                FLAT,
                m.at(0., -0.62, 0.).scale(f.w, 0.94, f.l),
                if c.id == JUNGLE {
                    0x874631
                } else {
                    tint(slab, 0.65)
                },
            );
            self.draw(
                FLAT,
                m.at(0., -0.39, 0.).scale(f.w + 0.013, 0.13, f.l + 0.013),
                WHITE,
            );
            self.draw(
                FLAT,
                m.at(0., -0.18, 0.).scale(f.w + 0.025, 0.36, f.l + 0.025),
                slab,
            );
            for s in [-1., 1.] {
                self.block(
                    m.at((f.w * 0.5 - 0.154) * s, 0.003, 0.),
                    0.09,
                    0.016,
                    f.l * 0.96,
                    0xffe6ee,
                );
            }
            if f.w > 2. {
                for s in [-1., 1.] {
                    self.block(
                        m.at(0., 0.006, s * (f.l * 0.5 - 0.18)),
                        f.w - 0.27,
                        0.018,
                        0.09,
                        0xffe6ee,
                    );
                }
                for i in 1..(f.l / 2.).round() as i32 {
                    self.block(
                        m.at(0., 0.003, f.l * 0.5 - 2. * i as f32),
                        f.w - 0.43,
                        0.012,
                        0.035,
                        tint(slab, 0.867),
                    );
                }
            }
            match f.kind {
                Kind::Belt => {
                    for i in 0..6 {
                        let shift = (t * 4.6 + i as f32 * 1.5).rem_euclid(9.) - 4.5;
                        if shift.abs() < 4. {
                            self.arrow(
                                m.at(0., 0.07, -shift),
                                if i % 2 == 0 { 0x2dffff } else { WHITE },
                            );
                        }
                    }
                    for s in [-1., 1.] {
                        self.block(m.at(2.15 * s, 0.06, 0.), 0.19, 0.15, 8.9, 0xffd536);
                    }
                }
                Kind::Boost => {
                    for i in 0..7 {
                        let shift = (t * 8.4 + i as f32 * 1.4).rem_euclid(9.8) - 4.9;
                        if shift.abs() < 4.4 {
                            self.arrow(
                                m.at(0., 0.075, -shift),
                                if i % 2 == 0 { 0xfff27a } else { WHITE },
                            );
                        }
                    }
                    for s in [-1., 1.] {
                        self.block(m.at(2.15 * s, 0.06, 0.), 0.19, 0.15, 8.2, 0xff5b17);
                    }
                }
                Kind::Fragile(_) => {
                    for (i, (x, z)) in [
                        (-1.6, -1.7),
                        (-1.2, -0.92),
                        (-1.54, -0.16),
                        (1.6, 1.48),
                        (1.27, 0.72),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        self.block(
                            m.at(x, 0.04, z).ry(if i % 2 == 0 { 0.48 } else { -0.48 }),
                            0.13,
                            0.05,
                            1.05,
                            0x793634,
                        );
                    }
                    if left > 0. {
                        self.block(m.at(0., 0.09, 1.82), 3.7 * left / 1.4, 0.07, 0.19, WHITE);
                    }
                }
                Kind::Start | Kind::Spring | Kind::Moving => {
                    let m = m.at(0., 0.04, if f.kind == Kind::Start { -2.15 } else { 0. });
                    if f.kind == Kind::Spring {
                        self.block(m.at(0., -0.024, 0.), f.w - 0.42, 0.07, f.l - 0.2, INK);
                    }
                    for a in [-0.46, 0.46] {
                        if f.kind == Kind::Start {
                            if coop && !launch {
                                continue;
                            }
                            for x in [-2.4, 2.4] {
                                self.arrow(m.at(x, 0.024, a), WHITE);
                            }
                        } else {
                            self.arrow(
                                m.at(0., 0.024, a),
                                if f.kind == Kind::Spring { GOLD } else { WHITE },
                            )
                        }
                    }
                }
                Kind::Check | Kind::Right | Kind::Left => {
                    if f.kind != Kind::Check && coop && !latch {
                        let far = f.kind == Kind::Right;
                        for i in 0..c.size - 1 {
                            let occupied =
                                (if far { slots.far } else { slots.near }) & (1 << i) != 0;
                            self.pad(
                                base,
                                c.switch(i, far),
                                if far { i } else { i + 1 },
                                occupied,
                                false,
                            );
                        }
                        if far && !latch {
                            let rail = base.at(0., 0., -c.gate - 18.75);
                            for h in [0.42, 1.08] {
                                self.block(rail.at(0., h, 0.), f.w, 0.21, 0.18, INK);
                                self.block(rail.at(0., h, 0.04), f.w - 0.2, 0.105, 0.14, GOLD);
                            }
                        }
                    } else {
                        self.block(m.at(-2.87, 1.56, 0.), 0.14, 3.12, 0.14, WHITE);
                        self.block(m.at(-2.19, 2.53, 0.), 1.35, 0.93, 0.12, GOLD);
                        self.draw(STAR, m.at(-2.19, 2.53, 0.084).scale(0.79, 0.79, 0.2), WHITE);
                        self.block(m.at(0., 0.01, 0.), f.w, 0.04, 0.4, WHITE);
                    }
                }
                Kind::Finish => {
                    if c.size > 2 {
                        for i in 0..c.size {
                            self.pad(base, c.podium(i), i, slots.finish & (1 << i) != 0, true);
                        }
                    }
                    for i in 0..10 {
                        for j in 0..2 {
                            self.block(
                                m.at(i as f32 * 0.76 - 3.42, 0.01, j as f32 * 0.76 - 0.38),
                                0.76,
                                0.045,
                                0.76,
                                if (i + j) % 2 == 0 { WHITE } else { INK },
                            );
                        }
                    }
                    for i in 0..19 {
                        let a = i as f32 * PI / 18.;
                        self.block(
                            m.at(a.cos() * 3.44, 1. + a.sin() * 3.44, 0.).rz(a),
                            0.75,
                            0.79,
                            0.8,
                            COLORS[i % 7],
                        );
                    }
                    for s in [-1., 1.] {
                        self.block(m.at(s * 3.44, 0.5, 0.), 0.73, 1., 0.8, WHITE);
                    }
                    self.draw(
                        STAR,
                        m.at(0., 4.5, 0.45).ry(t).scale(1.92, 1.92, 0.83),
                        GOLD,
                    );
                }
                _ => {}
            }
        }
        if coop && !open && !c.laser {
            for s in [-1., 1.] {
                for j in 0..11 {
                    self.block(
                        base.at(s * 1.62, -0.15, -c.gate - j as f32 - 0.5),
                        0.11,
                        0.11,
                        0.53,
                        GOLD,
                    );
                }
            }
        }
        for h in &c.traps {
            // Even after the runner passes the pivot, the tip can still hit.
            let near = match h.kind {
                Trap::Spinner => -Rod::REACH,
                Trap::Wind => -9.,
                Trap::Boulder => -2.6,
                Trap::Pendulum => -2.2,
                Trap::Monster => -2.0,
                _ => -1.6,
            };
            if depth(h.d) < near || depth(h.d) > 54. {
                continue;
            }
            let m = base.at(0., 0., -h.d);
            let s = h.side;
            match h.kind {
                Trap::SlowRay => self.ray(m, t),
                Trap::Keeper => self.keeper(m.at(c.keeper_x, 0., 0.), t),
                Trap::Pendulum => self.pendulum(m, *h, t),
                Trap::Boulder => self.boulder(m, *h, t),
                Trap::Wind => self.fan(m, *h, t),
                Trap::Monster => self.monster(m, *h, t),
                Trap::Wall => {
                    if depth(h.d) < -0.72 {
                        continue;
                    }
                    self.block(m.at(s * 1.2, 1.73, 0.), 5.25, 3.46, 1.19, tint(color, 0.71));
                    for j in 0..3 {
                        for k in [-1., 1.] {
                            self.block(
                                m.at(
                                    s * (j as f32 * 1.22 - 0.24),
                                    1.75 + k * 0.278,
                                    0.61 * direction,
                                )
                                .rz(-s * k * 0.62),
                                0.27,
                                0.87,
                                0.05,
                                WHITE,
                            )
                        }
                    }
                }
                Trap::Press => {
                    let l = h.reach(t);
                    self.block(m.at(s * 4.25, 1., 0.), 1.15, 2., 2.15, INK);
                    let arm = m.at(s * (3.75 - l * 0.5), 0.57, 0.);
                    self.block(arm, l, 1.03, 1.35, GOLD);
                    for a in [-0.33, 0., 0.33] {
                        self.block(arm.at(l * a, 0., 0.), l * 0.13, 1.08, 1.42, INK);
                    }
                    self.block(arm.at(-s * l * 0.5, 0., 0.), 0.32, 1.28, 1.55, 0xff3463);
                }
                Trap::Spinner => {
                    let rod = m.at(0., Rod::CENTER_Y, 0.).mul(h.rod(t).rotation);
                    self.block(rod, Rod::LENGTH, Rod::HEIGHT - 0.05, Rod::WIDTH - 0.03, INK);
                    for j in -4..=4 {
                        self.block(
                            rod.at(j as f32 * 0.82, 0., 0.),
                            0.42,
                            Rod::HEIGHT,
                            Rod::WIDTH,
                            GOLD,
                        )
                    }
                    self.draw(DISC, m.at(0., 0.46, 0.).scale(1., 0.92, 1.), INK)
                }
                Trap::Laser => {
                    for s in [-1., 1.] {
                        self.block(m.at(2.5 * s, 1.8, 0.), 0.4, 3.6, 0.48, INK)
                    }
                    if !open {
                        for j in 0..5 {
                            self.block(
                                m.at(0., j as f32 * 0.67 + 0.43, 0.),
                                5.,
                                0.18,
                                0.18,
                                0xff1754,
                            );
                        }
                    }
                }
            }
        }
        if let Some(b) = c.bar {
            if depth(b.d) > -12. && depth(b.d) < 55. {
                if !b.solved {
                    let ring = base.at(b.target_x, 0.045, -b.target_d);
                    self.draw(DISC, ring.scale(2.35, 0.07, 1.55), INK);
                    self.draw(
                        DISC,
                        ring.at(0., 0.025, 0.).scale(2.05, 0.07, 1.28),
                        if b.carried { 0x69ff8b } else { GOLD },
                    );
                }
                let bm = base.at(b.x, b.y, -b.d);
                self.block(
                    bm,
                    b.len,
                    0.27,
                    0.34,
                    if b.carried { 0xfff1a6 } else { GOLD },
                );
                self.block(bm.at(0., 0., 0.01), b.len * 0.86, 0.11, 0.31, 0xff9f1c);
                for side in 1..=b.need as u8 {
                    let gx = b.grip_offset(side);
                    self.block(
                        bm.at(gx, 0., 0.),
                        0.27,
                        0.37,
                        0.46,
                        if b.carried {
                            0x69ff8b
                        } else {
                            TEAM_COLORS[(side as usize - 1) % MAX_PLAYERS]
                        },
                    );
                }
            }
        }
        for (i, item) in c.prizes.iter().enumerate() {
            let z = depth(item.d);
            if p.collected & (1u64 << i) == 0 && (-1.35..40.).contains(&z) {
                self.prize(
                    base.at(item.x, item.height(t), -item.d),
                    item.kind,
                    t + item.d,
                    z < 23.,
                );
            }
        }
        for (i, (x, y, d)) in c.stars.iter().enumerate() {
            if (p.stars >> i) & 1 == 0 && depth(*d) > -2. && depth(*d) < 47. {
                self.draw(
                    STAR,
                    base.at(*x, y + (t * 3. + d).sin() * 0.14, -d)
                        .ry((t * 2. + d).sin())
                        .scale(1.09, 1.09, 0.87),
                    GOLD,
                )
            }
        }
        // Hide a teammate only when they would obstruct the active camera.
        for i in (0..c.size).filter(|i| *i != active).chain([active]) {
            let a = &players[i];
            if i != active
                && (slots.present & (1 << i) == 0
                    || depth(a.d) > 46.
                    || depth(a.d) < -7.
                    || (depth(a.d) < -1.6 && (a.x - p.x).abs() <= 1.7)
                    || ((a.d - p.d).abs() < 0.45 && (a.x - p.x).abs() < 0.6))
            {
                continue;
            }
            let m = base.at(a.x, a.y, -a.d);
            for f in c.floors.iter().chain([&bridge]) {
                if f.contains(a.x, a.d, t)
                    && !c.gone(f.kind, t)
                    && a.climb == 0
                    && a.y >= f.y - 0.1
                    && (f.d != bridge.d || open || c.laser)
                {
                    let lean = a.dive.pose();
                    self.shadow(base.at(a.x, f.y + 0.049, -a.d).ry(a.angle).scale(
                        1.39,
                        0.018,
                        0.93 + 1.34 * lean,
                    ));
                    break;
                }
            }
            let roll = ((1.1 - a.stun) / 0.55).clamp(0., 1.);
            let model = if a.stun > 0.55 {
                m.at(0., 1., 0.).rz(roll * 2. * PI).at(0., -1., 0.)
            } else {
                m
            };
            self.hero(
                model.ry(a.angle),
                a.skin,
                a.stride,
                !a.grounded && a.climb == 0,
                a.dive,
                a.climb != 0,
                a.grab != 0,
                t,
            );
            if a.flight > 0. {
                for s in [-1., 1.] {
                    let wing = m
                        .ry(a.angle)
                        .at(0.55 * s, 1.14, -0.23)
                        .rz(s * (0.6 + 0.43 * (t * 15.).sin()));
                    for j in 0..3 {
                        self.ball(
                            wing.at(s * (0.49 - j as f32 * 0.10), -0.18 * j as f32, 0.),
                            1.24 - j as f32 * 0.19,
                            0.31,
                            0.21,
                            if j == 1 { 0x70edff } else { WHITE },
                        );
                    }
                }
            }
            if a.double > 0. && a.flight <= 0. {
                self.draw(
                    HOOP,
                    m.at(0., 0.13, 0.).rx(PI * 0.5).scale(0.7, 0.7, 0.26),
                    0xffd125,
                );
            }
            if a.slowed > 0. {
                self.draw(
                    HOOP,
                    m.at(0., 0.19, 0.).rx(PI * 0.5).scale(0.74, 0.74, 0.38),
                    0xff2648,
                );
            }
            if i != active {
                let badge = m
                    .at(0., 3.12, 0.)
                    .ry(if self.rear_view { PI } else { 0. })
                    .rx(1.16);
                self.draw(DISC, badge.scale(0.82, 0.08, 0.82), INK);
                self.draw(
                    DISC,
                    badge.at(0., 0.043, 0.).scale(0.71, 0.08, 0.71),
                    TEAM_COLORS[i],
                );
                self.digit(badge.at(0., 0.103, 0.).scale(0.4, 0.4, 0.4), i, INK);
            }
        }
    }
}
