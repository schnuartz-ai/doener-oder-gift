use std::f32::consts::{PI, TAU};
pub const BOX: u32 = 1;
pub const BALL: u32 = 2;
pub const DISC: u32 = 3;
pub const STAR: u32 = 4;
pub const SKY: u32 = 5;
pub const EAR: u32 = 6;
pub const FLAT: u32 = 7;
pub const LEAF: u32 = 8;
pub const HOOP: u32 = 9;
pub const WHITE: u32 = 0xffffff;
pub const INK: u32 = 0x25164e;
pub const GOLD: u32 = 0xffd125;
pub fn rgba(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8 | 0xff000000
}
pub fn tint(c: u32, k: f32) -> u32 {
    let scale = |v: u32| (((v & 255) as f32 * k) as u32).min(255);
    scale(c >> 16) << 16 | scale(c >> 8) << 8 | scale(c)
}
pub type V = [f32; 3];
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Mat(pub [f32; 16]);
pub const I: Mat = Mat([
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
]);
impl Mat {
    pub fn mul(self, b: Self) -> Self {
        let mut out = [0.; 16];
        for col in 0..4 {
            for r in 0..4 {
                for i in 0..4 {
                    out[col * 4 + r] += self.0[i * 4 + r] * b.0[col * 4 + i];
                }
            }
        }
        Self(out)
    }
    pub fn at(self, x: f32, y: f32, z: f32) -> Self {
        let mut a = self;
        for i in 0..4 {
            a.0[12 + i] += self.0[i] * x + self.0[i + 4] * y + self.0[i + 8] * z;
        }
        a
    }
    pub fn scale(self, x: f32, y: f32, z: f32) -> Self {
        let mut a = self;
        for i in 0..12 {
            a.0[i] *= [x, y, z][i / 4];
        }
        a
    }
    pub fn rx(self, r: f32) -> Self {
        let (s, c) = r.sin_cos();
        self.mul(Mat([
            1., 0., 0., 0., 0., c, s, 0., 0., -s, c, 0., 0., 0., 0., 1.,
        ]))
    }
    pub fn ry(self, r: f32) -> Self {
        let (s, c) = r.sin_cos();
        self.mul(Mat([
            c, 0., -s, 0., 0., 1., 0., 0., s, 0., c, 0., 0., 0., 0., 1.,
        ]))
    }
    pub fn rz(self, r: f32) -> Self {
        let (s, c) = r.sin_cos();
        self.mul(Mat([
            c, s, 0., 0., -s, c, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ]))
    }
}
#[repr(C)]
struct Vertex {
    p: V,
    n: V,
    uv: [f32; 2],
    color: u32,
}
#[derive(Default)]
pub struct Mesh {
    v: Vec<Vertex>,
    i: Vec<u32>,
}
impl Mesh {
    fn push(&mut self, p: V, n: V, k: f32) {
        let light = if k > 0. {
            k
        } else {
            (0.82 + 0.19 * n[1] - 0.08 * n[0] + 0.05 * n[2]).clamp(0.54, 1.)
        };
        let color = rgba(tint(WHITE, light));
        self.v.push(Vertex {
            p,
            n,
            uv: [p[0] + 0.5, 0.5 - p[1]],
            color,
        })
    }
    fn grid(&mut self, base: u32, n: u32, m: u32) {
        for j in 0..m {
            for i in 0..n {
                let a = base + j * (n + 1) + i;
                let b = a + n + 1;
                self.i.extend([a, a + 1, b, b, b + 1, a + 1]);
            }
        }
    }
    fn block(r: f32) -> Self {
        let mut s = Self::default();
        let q = 0.5 - r;
        for axis in 0..3 {
            for sign in [-1., 1.] {
                let base = s.v.len() as u32;
                for v in [-0.5, -q, q, 0.5] {
                    for u in [-0.5, -q, q, 0.5] {
                        let mut p = [0.; 3];
                        p[axis] = sign * 0.5;
                        p[(axis + 1) % 3] = u * sign;
                        p[(axis + 2) % 3] = v;
                        let mid = p.map(|a| a.clamp(-q, q));
                        let mut n = [p[0] - mid[0], p[1] - mid[1], p[2] - mid[2]];
                        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                        for i in 0..3 {
                            n[i] /= len;
                            p[i] = mid[i] + r * n[i]
                        }
                        s.push(p, n, 0.);
                    }
                }
                s.grid(base, 3, 3);
            }
        }
        s
    }
    fn round(id: u32) -> Self {
        let mut s = Self::default();
        let rings = if id == BALL { 12 } else { 3 };
        let seg = if id == EAR { 6 } else { 20 };
        for j in 0..=rings {
            let a = PI * (j as f32 / rings as f32 - 0.5);
            let (y, r) = match id {
                DISC => [(-1., 0.), (-1., 1.), (1., 1.), (1., 0.)][j],
                EAR => [(-1., 0.), (-1., 1.), (0.8, 0.22), (1., 0.)][j],
                _ => a.sin_cos(),
            };
            for i in 0..=seg {
                let (x, z) = (TAU * i as f32 / seg as f32).sin_cos();
                s.push([x * r * 0.5, y * 0.5, z * r * 0.5], [x * r, y, z * r], 0.);
            }
        }
        s.grid(0, seg, rings as u32);
        s
    }
    fn hoop() -> Self {
        let mut s = Self::default();
        for j in 0..=10 {
            let (z, r) = (TAU * j as f32 / 10.).sin_cos();
            for i in 0..=36 {
                let (y, x) = (TAU * i as f32 / 36.).sin_cos();
                let radius = 0.86 + 0.14 * r;
                s.push([x * radius, y * radius, z * 0.14], [x * r, y * r, z], 0.);
            }
        }
        s.grid(0, 36, 10);
        s
    }
    fn star() -> Self {
        let mut s = Self::default();
        for sign in [-1., 1.] {
            let b = s.v.len() as u32;
            s.push([0., 0., sign * 0.2], [0., 0., sign], 1.);
            for i in 0..10 {
                let (x, y) = (i as f32 * TAU / 10.).sin_cos();
                let r = if i % 2 == 0 { 0.52 } else { 0.29 };
                s.push([x * r, y * r, 0.], [x, y, sign], 0.);
                s.i.extend([b, b + i + 1, b + (i + 1) % 10 + 1])
            }
        }
        s
    }
    // A folded tropical leaf, with a bright central rib and a drooping tip.
    fn frond() -> Self {
        let mut s = Self::default();
        for j in 0..=10 {
            let z = j as f32 / 10.;
            let h = (z * PI).sin();
            for side in [-1., 0., 1.] {
                let x = side * 0.49 * h.sqrt() * (if j % 3 == 1 { 0.72 } else { 1. });
                s.push(
                    [x, 0.22 * h - 0.18 * z * z - 0.16 * x.abs(), z],
                    [0.2 * side, 1., z - 0.35],
                    if side == 0. {
                        1.
                    } else if side < 0. {
                        0.6
                    } else {
                        0.8
                    },
                );
            }
        }
        s.grid(0, 2, 10);
        s
    }
    pub fn all() -> Vec<Self> {
        let mut sky = Self::default();
        for y in [-0.5, 0.5] {
            for x in [-0.5, 0.5] {
                sky.push([x, y, 0.], [0., 0., 1.], 1.);
            }
        }
        sky.grid(0, 1, 1);
        vec![
            Self::block(0.075),
            Self::round(BALL),
            Self::round(DISC),
            Self::star(),
            sky,
            Self::round(EAR),
            Self::block(0.013),
            Self::frond(),
            Self::hoop(),
        ]
    }
    pub fn upload(&self, id: u32) -> [u32; 7] {
        [
            if id == SKY { 1 | (1 << 16) } else { 1 },
            id,
            0,
            self.v.as_ptr() as u32,
            self.v.len() as u32,
            self.i.as_ptr() as u32,
            self.i.len() as u32,
        ]
    }
}
#[repr(C)]
pub struct Draw {
    mesh: u32,
    flags: u32,
    color: u32,
    tex: u32,
    mat: Mat,
}
#[derive(Default)]
pub struct World {
    pub calls: Vec<Draw>,
    pub scene: [u32; 32],
    pub rear_view: bool,
}
impl World {
    pub fn draw(&mut self, mesh: u32, mat: Mat, c: u32) {
        self.calls.push(Draw {
            mesh,
            flags: 6,
            color: rgba(c),
            tex: 0,
            mat,
        })
    }
    pub fn shadow(&mut self, mat: Mat) {
        self.calls.push(Draw {
            mesh: DISC,
            flags: 7,
            color: 0x68421931,
            tex: 0,
            mat,
        })
    }
    pub fn camera(&mut self, mut pos: V, pitch: f32, zoom: f32, aspect: f32, rear_view: bool) {
        self.rear_view = rear_view;
        // Swing the camera to the opposite side and turn 180° around Y.
        let direction = if rear_view { -1. } else { 1. };
        pos[2] *= direction;
        let yaw = I.scale(direction, 1., direction);
        let proj = Mat([
            zoom / aspect,
            0.,
            0.,
            0.,
            0.,
            zoom,
            0.,
            0.,
            0.,
            0.,
            -1.001,
            -1.,
            0.,
            0.,
            -0.1,
            0.,
        ]);
        let view = I.rx(pitch).mul(yaw).at(-pos[0], -pos[1], -pos[2]);
        let vp = proj.mul(view);
        self.scene[..16].copy_from_slice(&vp.0.map(f32::to_bits));
        self.scene[16..19].copy_from_slice(&pos.map(f32::to_bits));
        self.scene[19] = 2;
        self.scene[20..23].copy_from_slice(&[0.3f32, 0.85, 0.4].map(f32::to_bits));
        self.scene[25] = rgba(0x219cff);
        self.scene[26] = rgba(0xd2faff);
        self.scene[28] = rgba(WHITE);
        self.scene[29] = rgba(WHITE);
        let w = 180. / zoom * aspect;
        let h = 180. / zoom;
        let sky = I
            .at(pos[0], pos[1], pos[2])
            .mul(yaw)
            .rx(-pitch)
            .at(0., 0., -90.)
            .scale(w.max(h * 1.35), h, 1.);
        self.draw(SKY, sky, WHITE);
    }
}
