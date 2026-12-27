use crate::{geometry::*, prizes::Prize, world::Hazard};
use std::f32::consts::PI;
impl World {
    pub(super) fn prize(&mut self, m: Mat, kind: Prize, t: f32, close: bool) {
        use Prize::*;
        let m = m.ry(0.32 * (t * 2.35).sin());
        match kind {
            Ring | SkyRing => {
                let color = if kind == Ring { 0xffc112 } else { 0x18eaff };
                let rim = if kind == Ring { 0xff8011 } else { 0x006ade };
                let m = m.scale(1.07, 1.07, 1.07);
                self.draw(HOOP, m, color);
                if close {
                    self.draw(HOOP, m.at(0., 0., -0.038).scale(1.058, 1.058, 0.82), rim);
                    self.draw(
                        HOOP,
                        m.at(0., 0., 0.099).scale(1., 1., 0.34),
                        if kind == Ring { 0xffef79 } else { 0x96ffff },
                    );
                    let glint = m.rz(t * 1.9).at(0.87, 0., 0.17);
                    self.draw(STAR, glint.scale(0.36, 0.36, 0.19), WHITE);
                }
            }
            Apple | Grapes => {
                if kind == Apple {
                    for s in [-1., 1.] {
                        self.ball(
                            m.at(s * 0.14, 0., 0.).rz(-s * 0.23),
                            0.63,
                            0.78,
                            0.78,
                            0xff1947,
                        );
                    }
                    self.ball(m.at(-0.2, 0.19, 0.34), 0.12, 0.16, 0.09, 0xffdccb);
                } else {
                    for (i, (x, y, z)) in [
                        (-0.22, 0.16, 0.),
                        (0.22, 0.18, 0.),
                        (0., 0.11, 0.23),
                        (-0.14, -0.14, 0.07),
                        (0.14, -0.14, 0.11),
                        (0., -0.39, 0.),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        self.ball(
                            m.at(x, y, z),
                            0.42,
                            0.42,
                            0.42,
                            if i % 2 == 0 { 0xbe51ff } else { 0x7925e6 },
                        );
                    }
                }
                self.block(m.at(0., 0.45, 0.).rz(0.34), 0.08, 0.32, 0.08, 0x783338);
                self.ball(m.at(0.13, 0.53, 0.).rz(0.49), 0.44, 0.19, 0.21, 0x5bfd48);
            }
            Feather => {
                let m = m.rz(0.24 * (t * 2.5).sin());
                self.block(m.at(0., 0., 0.).rz(0.55), 0.16, 1.05, 0.17, 0xffb21d);
                for i in 0..4 {
                    let q = i as f32 - 1.5;
                    self.ball(
                        m.at(q * 0.19, 0.16 + (1.5 - q.abs()) * 0.08, 0.03).rz(0.55),
                        0.34,
                        0.58,
                        0.22,
                        if i % 2 == 0 { 0xfff27a } else { 0x8ff7ff },
                    );
                }
                self.draw(STAR, m.at(0., 0.67, 0.13).scale(0.3, 0.3, 0.15), WHITE);
                if close {
                    for s in [-1., 1.] {
                        self.draw(
                            STAR,
                            m.at(0.52 * s, 0.2 + 0.12 * (t * 5. + s).sin(), 0.15)
                                .scale(0.2, 0.2, 0.12),
                            WHITE,
                        );
                    }
                }
            }
            Potion => {
                let m = m.rz(0.12 * (t * 3.).sin());
                self.ball(m, 0.94, 1., 0.94, 0x36efff);
                self.ball(m.at(0., -0.09, 0.044), 0.92, 0.83, 0.92, 0x7226fb);
                self.draw(DISC, m.at(0., 0.45, 0.).scale(0.42, 0.35, 0.42), 0x6cfaff);
                self.draw(DISC, m.at(0., 0.61, 0.).scale(0.55, 0.16, 0.55), GOLD);
                self.draw(DISC, m.at(0., 0.78, 0.).scale(0.33, 0.22, 0.33), 0xe18646);
                self.draw(
                    STAR,
                    m.at(0., -0.08, 0.52).scale(0.48, 0.48, 0.19),
                    0xffed51,
                );
                if close {
                    for s in [-1., 1.] {
                        let wing = m.at(0.58 * s, 0.09, 0.).rz(s * 0.63);
                        self.ball(wing, 0.64, 0.23, 0.18, WHITE);
                        self.ball(wing.at(0., -0.15, 0.), 0.46, 0.21, 0.16, 0x82faff);
                        self.draw(
                            STAR,
                            m.at(0.45 * s, 0.98 + 0.14 * (t * 5. + s).sin(), 0.)
                                .scale(0.23, 0.23, 0.14),
                            WHITE,
                        );
                    }
                }
            }
        }
    }

    pub(super) fn ray(&mut self, m: Mat, t: f32) {
        for s in [-1., 1.] {
            let post = m.at(3.68 * s, 0.6, 0.);
            self.block(post, 0.52, 1.2, 0.63, INK);
            self.ball(post.at(0., 0.6, 0.), 0.57, 0.46, 0.58, 0xff1639);
            self.block(post.at(0., 0.04, 0.), 0.6, 0.38, 0.66, GOLD);
        }
        let pulse = 0.22 + 0.035 * (t * 8.).sin();
        self.block(m.at(0., 0.74, 0.), 7.34, pulse, 0.21, 0xff0529);
        self.block(m.at(0., 0.74, 0.), 7.32, 0.061, 0.228, 0xffcec1);
        self.block(m.at(0., 0.035, 0.), 7.34, 0.04, 0.27, 0xd20043);
    }

    pub(super) fn pendulum(&mut self, m: Mat, h: Hazard, t: f32) {
        let a = h.pendulum_angle(t);
        let pivot = m.at(0., 4.35, 0.);
        self.block(pivot.at(0., 0.16, 0.), 1.25, 0.38, 0.95, INK);
        self.block(pivot.at(0., 0.16, 0.38), 0.76, 0.2, 0.14, GOLD);
        let arm = pivot.rz(a);
        self.block(arm.at(0., -1.6, 0.), 0.27, 3.2, 0.27, 0x3b2c66);
        self.block(arm.at(0., -1.6, 0.06), 0.12, 3.0, 0.2, 0xffd125);
        let head = arm.at(0., -3.2, 0.);
        self.ball(head, 1.78, 1.58, 1.52, 0xff2a5e);
        self.ball(head.at(0., 0.2, 0.44), 1.02, 0.52, 0.5, 0xff9bb4);
        for s in [-1., 1.] {
            self.block(head.at(s * 0.78, 0., 0.), 0.29, 0.57, 1.58, INK);
        }
        self.draw(DISC, pivot.at(0., 0.16, 0.).scale(0.82, 0.42, 0.82), GOLD);
    }

    pub(super) fn boulder(&mut self, m: Mat, h: Hazard, t: f32) {
        let x = h.boulder_x(t);
        let b = m.at(x, 1.02, 0.);
        self.shadow(m.at(x, 0.045, 0.).scale(2.2, 0.02, 1.7));
        self.ball(b, 2.15, 2.05, 2.05, 0xff7a1c);
        self.ball(b.at(0., 0.18, 0.4), 1.55, 1.4, 1.45, 0xffb347);
        for i in 0..3 {
            let a = t * 2.2 + i as f32 * 2.094;
            self.block(b.ry(a).at(0., 0., 0.86), 0.38, 1.8, 0.22, 0xffe08a);
        }
        self.ball(b.at(-0.38, 0.55, 0.86), 0.28, 0.28, 0.16, WHITE);
    }

    pub(super) fn fan(&mut self, m: Mat, h: Hazard, t: f32) {
        let side = h.side;
        let housing = m.at(-side * 4.65, 1.45, 0.);
        self.block(housing.at(0., -0.62, 0.), 0.48, 1.95, 0.58, INK);
        self.draw(DISC, housing.rx(PI / 2.).scale(1.38, 0.24, 1.38), 0x3b2c66);
        self.draw(
            DISC,
            housing.rx(PI / 2.).at(0., 0., 0.14).scale(1.02, 0.13, 1.02),
            0x8b7cff,
        );
        for i in 0..4 {
            self.block(
                housing.rz(t * 4.5 + i as f32 * PI / 2.).at(0., 0., 0.22),
                0.32,
                1.35,
                0.16,
                GOLD,
            );
        }
        for i in 0..6 {
            let wave = (t * 2.6 + i as f32 * 0.63).fract();
            let x = -side * 3.9 + side * wave * 7.8;
            self.block(
                m.at(x, 0.95 + (i % 3) as f32 * 0.62, 0.16),
                0.62,
                0.1,
                0.12,
                if i % 2 == 0 { 0xd8fbff } else { WHITE },
            );
        }
    }

    pub(super) fn monster(&mut self, m: Mat, h: Hazard, t: f32) {
        let x = h.monster_x(t);
        let dir = h.monster_dir(t);
        let bob = 0.07 * (t * 9. + h.d).sin();
        let m = m.at(x, bob, 0.);
        self.shadow(m.at(0., 0.045 - bob, 0.).scale(1.45, 0.02, 1.05));
        // Round fuzzy body with little feet, horns and big eyes.
        for s in [-1., 1.] {
            let foot = m.at(s * 0.36, 0.1 + 0.05 * (t * 9. + s).sin(), 0.12);
            self.ball(foot, 0.46, 0.28, 0.55, 0x5a1a7a);
            self.ball(
                m.at(s * 0.34, 0.83, 0.02).rz(-s * 0.32),
                0.23,
                0.42,
                0.23,
                0xffd125,
            );
            self.ball(m.at(s * 0.31, 0.69, 0.5), 0.29, 0.33, 0.15, WHITE);
            self.ball(m.at(s * 0.31 + dir * 0.06, 0.67, 0.58), 0.15, 0.18, 0.09, INK);
            self.ball(m.at(s * 0.54, 0.4, 0.34), 0.17, 0.11, 0.11, 0xff6598);
        }
        self.ball(m, 1.25, 1.02, 1.08, 0x9b3dff);
        self.ball(m.at(0., -0.12, 0.34), 0.88, 0.64, 0.65, 0x5c1b9e);
        self.ball(m.at(-0.28 * dir, 0.72, 0.08), 0.25, 0.12, 0.1, 0xfff27a);
        // Jagged little mouth.
        for i in 0..3 {
            self.block(
                m.at((i as f32 - 1.) * 0.25, 0.27, 0.5),
                0.14,
                0.17,
                0.12,
                WHITE,
            );
        }
    }

    pub(super) fn keeper(&mut self, m: Mat, t: f32) {
        self.shadow(m.at(0., 0.055, 0.).scale(1.72, 0.02, 0.76));
        let m = m.at(0., 0.04 * (t * 8.).sin(), 0.);
        self.block(m.at(0., 0.64, 0.), 0.85, 0.84, 0.59, 0x36367e);
        self.block(m.at(0., 1.0, 0.), 1.27, 0.74, 0.86, 0xff7c1d);
        self.block(m.at(0., 1.0, 0.36), 1.11, 0.5, 0.22, INK);
        for s in [-1., 1.] {
            self.block(
                m.at(s * 0.24, 1., 0.49).rz(s * 0.25),
                0.22,
                0.11,
                0.04,
                0x3cffff,
            );
            self.ball(m.at(s * 0.35, 0.23, 0.), 0.49, 0.45, 0.56, INK);
            let glove = m.at(s * 0.85, 0.73 + 0.09 * (t * 8. + s).sin(), 0.11);
            self.ball(glove, 0.76, 0.76, 0.76, 0xff174e);
            self.ball(glove.at(-0.22 * s, -0.09, 0.23), 0.34, 0.34, 0.32, 0xff7192);
        }
    }
}
