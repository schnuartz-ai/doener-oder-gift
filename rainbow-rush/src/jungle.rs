use super::*;
impl World {
    fn palm(&mut self, m: Mat, t: f32, phase: f32) {
        let trunk = m.rz(phase.sin() * 0.16);
        self.draw(DISC, trunk.at(0., -3.5, 0.).scale(1.05, 7., 1.05), 0x935039);
        for j in 1..5 {
            self.draw(
                DISC,
                trunk.at(0., -j as f32 * 1.25, 0.).scale(1.15, 0.18, 1.15),
                0xb57840,
            );
        }
        let crown = trunk.rz((t * 1.4 + phase).sin() * 0.04);
        for j in 0..10 {
            let q = j as f32;
            let leaf = crown.ry(phase + 2.4 * q).rx(0.38 - j as f32 * 0.108);
            let len = 5.1 - 0.22 * q;
            self.draw(
                LEAF,
                leaf.scale(2.2, len, len),
                [0x1bd377, 0xaceb34, 0x24ad58, 0x76ed3f][j % 4],
            );
        }
        for j in 0..3 {
            self.ball(
                trunk.ry(j as f32 * 2.09).at(0., -0.4, 0.57),
                0.87,
                1.03,
                0.87,
                0xff9832,
            );
        }
    }
    fn blossom(&mut self, m: Mat, col: u32) {
        for j in 0..5 {
            self.ball(
                m.ry(j as f32 * 1.257).at(0., 0., 0.22),
                0.29,
                0.22,
                0.45,
                col,
            );
        }
        self.ball(m.at(0., 0.15, 0.), 0.32, 0.27, 0.32, GOLD);
    }
    fn bromeliad(&mut self, model: Mat, phase: f32) {
        for j in 0..6 {
            let tilt = 0.46 + (j % 3) as f32 * 0.28;
            self.draw(
                LEAF,
                model
                    .ry(phase + j as f32 * 2.4)
                    .rx(-tilt)
                    .scale(0.82, 1.05, 1.56),
                [0xa5df22, 0x24ca62, 0x5ced38][j % 3],
            );
        }
        let bloom = model.at(0., 1.24, 0.).rx(0.67);
        self.blossom(bloom, if phase.sin() > 0. { 0xff3775 } else { 0xff6627 });
    }
    pub(super) fn rainforest(
        &mut self,
        base: Mat,
        p: &Player,
        t: f32,
        direction: f32,
        start_width: f32,
    ) {
        let start = (p.d / 9.).floor();
        // Arcade track above a river, surrounded by palm-covered sandstone pillars.
        self.block(base.at(0., -8.8, -p.d), 115., 1., 166., 0x08b8c2);
        for s in [-1., 1.] {
            for j in 0..=2 {
                let d = 6. + j as f32 * 5.25;
                if (d - p.d) * direction < -4.5 {
                    continue;
                }
                let edge = if j == 0 { start_width * 0.5 } else { 4.36 };
                let m = base.at(s * (edge + 0.12), -0.22, -d);
                self.bromeliad(m, s + j as f32);
            }
        }
        for j in -1..6 {
            for side in [-1., 1.] {
                let row = start + j as f32 * direction;
                let phase = row * 2.71 + side * 1.23;
                let z = -row * 9. - side * 2.3;
                let x = side * (11.7 + 1.55 * phase.sin());
                let y = phase.cos() * 3.2;
                let m = base.at(x, y, z);
                let cliff = if j % 2 == 0 { 0x665c62 } else { 0x855045 };
                self.draw(DISC, m.at(0., -6., 0.).scale(8., 11.8, 8.), cliff);
                self.draw(DISC, m.scale(8.35, 0.88, 8.35), 0x12aa5e);
                self.ball(m.at(side * 4., 1., -4.), 9., 6., 8.5, 0x057053);
                self.ball(m.at(side * 1., 1., -3.), 5., 3., 5., 0x00a758);
                self.ball(m.at(side * 8., 4., -1.), 12., 12., 11., 0x048e70);
                if j >= 0 && j < 4 {
                    let vine = m.at(-side * 3., 0.38, 1.05);
                    self.draw(DISC, vine.at(0., -2.1, 0.).scale(0.13, 4.2, 0.13), 0x09583a);
                    for k in 0..4 {
                        self.draw(
                            LEAF,
                            vine.at(0., -k as f32, 0.)
                                .ry(if k % 2 == 0 { 1.6 } else { -1.6 })
                                .rx(0.68)
                                .scale(0.92, 1.4, 1.4),
                            0x57cd36,
                        );
                    }
                }
                if (row as i32 + side as i32).rem_euclid(3) == 0 {
                    self.block(m.at(0., -4., 3.86), 2.6, 9., 0.48, 0x54eff5);
                    self.block(m.at(0.52, -4., 4.11), 0.22, 9., 0.09, 0xb5ffff);
                }
                if j >= 0 && j < 4 && (j % 2 == 0 || side < 0.) {
                    self.palm(m.at(0., 5.4 + phase.sin() * 1.9, 0.), t, phase);
                }
            }
        }
    }
    pub(super) fn treehouse(&mut self, c: &Course, base: Mat, t: f32) {
        let m = base.at(0., 0., -c.cliff);
        self.block(m.at(0., 2.34, -2.), 8.58, 4.75, 4., 0x804632);
        for i in -5..=5 {
            let x = i as f32 * 0.759;
            self.block(
                m.at(x, 2.4, 0.),
                0.73,
                4.86,
                0.23,
                if i % 2 == 0 { 0xad5a33 } else { 0xc5753f },
            );
        }
        for s in [-1., 1.] {
            self.block(m.at(s * 3.94, 2.62, 0.19), 0.54, 5.25, 0.56, 0x623529);
            for h in [0.5, 4.47] {
                self.block(m.at(s * 3.94, h, 0.19), 0.62, 0.28, 0.64, 0xffcb43);
            }
            for i in 0..4 {
                self.draw(
                    LEAF,
                    m.at(s * 3.94, 5.2, 0.)
                        .ry(i as f32 * 1.57)
                        .rx(-0.2)
                        .scale(1.3, 1.7, 1.7),
                    0x89e535,
                );
            }
            self.blossom(m.at(s * 3.94, 5.72, 0.13).rx(0.76), 0xff3775);
        }
        // Plaited climbing vine and small leaves on alternate sides.
        let vine = m.at(-1.75, 0., 0.44);
        self.draw(DISC, vine.at(0., 2.76, 0.).scale(0.36, 5.5, 0.36), 0x166527);
        for j in 0..12 {
            let a = j as f32 * 0.46;
            let s = if j % 2 == 0 { 1. } else { -1. };
            self.ball(vine.at(0., a, 0.).rz(-0.38), 0.52, 0.28, 0.52, 0x9fe738);
            if j % 2 == 0 || j % 3 == 0 {
                self.draw(
                    LEAF,
                    vine.at(0., a + 0.12, 0.)
                        .ry(s * 1.31)
                        .rx(0.13 * t.sin() - 0.35)
                        .scale(0.77, 1.01, 1.01),
                    0x33d73f,
                );
            }
        }
        let ladder = m.at(1.75, 0., 0.43);
        let height = if c.ladder { 5.4 } else { 0.85 };
        for s in [-1., 1.] {
            self.block(
                ladder.at(s * 0.65, 5.54 - height * 0.5, 0.),
                0.15,
                height,
                0.15,
                INK,
            );
        }
        for j in 0..if c.ladder { 10 } else { 2 } {
            self.block(
                ladder.at(0., 5.24 - j as f32 * 0.53, 0.01),
                1.43,
                0.14,
                0.18,
                GOLD,
            );
        }
        let button = m.at(1.75, HEIGHT, -2.6);
        self.draw(DISC, button.at(0., 0.1, 0.).scale(2.36, 0.2, 2.36), INK);
        self.draw(
            DISC,
            button.at(0., 0.19, 0.).scale(2.1, 0.16, 2.1),
            if c.ladder { 0x84ff45 } else { GOLD },
        );
        self.draw(
            STAR,
            button.at(0., 0.31, 0.).rx(-1.57).scale(1.62, 1.62, 0.16),
            WHITE,
        );
        if !c.ladder && c.size > 1 {
            self.block(m.at(0., HEIGHT + 0.74, -7.2), 8.6, 0.38, 0.29, INK);
            self.block(m.at(0., HEIGHT + 0.74, -7.05), 8.55, 0.19, 0.09, GOLD);
        }
    }
}
