use crate::{geometry::*, prizes::Prize};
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
