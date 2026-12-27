use crate::{
    font::*,
    geometry::*,
    world::{Control, Dive},
};

// Iris reports WASD and the matching arrow as separate bits.
pub const FORWARD: u32 = 1 | (1 << 16);
pub const BACKWARD: u32 = 4 | (1 << 17);
pub const LEFT: u32 = 2 | (1 << 18);
pub const RIGHT: u32 = 8 | (1 << 19);

pub struct Ui {
    pub w: f32,
    pub h: f32,
    pub k: f32,
    pub hud: Vec<u32>,
    pub names: Vec<u8>,
    pub hits: Vec<(f32, f32, bool, u32)>,
    pub pointer: (f32, f32),
    pub active: bool,
    pub keys: u32,
    pub press: u32,
    pub flags: u32,
    pub extra: u32,
    pub ctrl: Control,
    pub beep: u32,
}
impl Ui {
    pub fn new(input: [u32; 32], touch: [u32; 32], mut hud: Vec<u32>, mut names: Vec<u8>) -> Self {
        hud.clear();
        names.clear();
        if names.capacity() < 4096 {
            names.reserve(4096);
        }
        let w = input[0].max(1) as f32;
        let h = input[1].max(1) as f32;
        let k = (h / 720.).min(w / 461.);
        let flags = input[3];
        let active = flags & 4 != 0;
        let (keys, press) = if active { (input[4], input[6]) } else { (0, 0) };
        let px = |x: u32| f32::from_bits(x) / k;
        let pointer = (px(input[10]), px(input[11]));
        let mut hits = vec![];
        if active {
            if input[13] & 257 != 0 {
                hits.push((pointer.0, pointer.1, input[13] & 256 != 0, 65536));
            }
            if flags & 65536 != 0 {
                for i in 0..touch[0].min(10) as usize {
                    let state = touch[i * 3 + 1] >> 16;
                    if state != 2 {
                        hits.push((
                            px(touch[i * 3 + 2]),
                            px(touch[i * 3 + 3]),
                            state & 1 != 0,
                            touch[i * 3 + 1] & 65535,
                        ))
                    }
                }
            }
        }
        let mut ctrl = Control {
            jump: press & 16 != 0,
            thrust: keys & 16 != 0,
            dive: press & (1 << 5) != 0,
            reset: press & 1024 != 0,
            grab: keys & (1 << 9) != 0,
            ..Control::default()
        };
        let analog = (f32::from_bits(input[14]), f32::from_bits(input[15]));
        if active && analog.0.hypot(analog.1) > 0.08 {
            (ctrl.x, ctrl.d) = analog;
        }
        Self {
            w: w / k,
            h: h / k,
            k,
            hud,
            names,
            hits,
            pointer,
            active,
            keys,
            press,
            flags,
            extra: if flags & 65536 != 0 { 128 } else { 0 },
            ctrl,
            beep: 0,
        }
    }
    pub fn hit(&self, x: f32, y: f32, w: f32, h: f32, fresh: bool) -> bool {
        self.hits.iter().any(|&(a, b, p, _)| {
            (!fresh || p) && (a - x).abs() <= w * 0.5 && (b - y).abs() <= h * 0.5
        })
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let k = self.k;
        self.hud.extend([
            1,
            (x * k).to_bits(),
            (y * k).to_bits(),
            (w * k).to_bits(),
            (h * k).to_bits(),
            color,
        ])
    }
    pub fn sprite(&mut self, id: u32, x: f32, y: f32, w: f32, h: f32, uv: [f32; 4], color: u32) {
        let k = self.k;
        self.hud.extend([
            2 | (id << 16),
            ((x - w / 2.) * k).to_bits(),
            ((y - h / 2.) * k).to_bits(),
            (w * k).to_bits(),
            (h * k).to_bits(),
        ]);
        self.hud.extend(uv.map(f32::to_bits));
        self.hud.extend([rgba(color), 0]);
    }
    fn art(&mut self, x: f32, y: f32, w: f32, h: f32, a: f32, b: f32, sw: f32, sh: f32, col: u32) {
        self.sprite(
            3,
            x,
            y,
            w,
            h,
            [a / 2048., b / 2560., (a + sw) / 2048., (b + sh) / 2560.],
            col,
        )
    }
    pub fn text(&mut self, x: f32, y: f32, max: f32, size: f32, col: u32, text: &str) {
        let idx = |ch| CHARS.chars().position(|v| v == ch).unwrap_or(62);
        let length = text.chars().map(|ch| WIDTHS[idx(ch)] as f32).sum::<f32>();
        let sc = (size / 82.).min(max / length.max(1.));
        let mut xx = x - length * sc / 2.;
        for ch in text.chars() {
            let i = idx(ch);
            let w = WIDTHS[i] as f32 * sc;
            if ch != ' ' {
                self.art(
                    xx + w * 0.5,
                    y,
                    102. * sc,
                    110. * sc,
                    (i % 20) as f32 * 102.,
                    (if col == INK { 1794. } else { 1224. }) + (i / 20) as f32 * 110.,
                    102.,
                    110.,
                    col,
                );
            }
            xx += w;
        }
    }
    // Online names use the host's inline peer token so Iris can substitute
    // the player's display name; local and older hosts keep the fallback.
    pub fn name(
        &mut self,
        x: f32,
        y: f32,
        max: f32,
        size: f32,
        col: u32,
        peer: Option<u32>,
        fallback: &str,
    ) {
        if let Some(id) = peer {
            if id < 63 && self.flags & 64 != 0 {
                let start = self.names.len();
                self.names.push(0x1e);
                self.names.extend_from_slice(id.to_string().as_bytes());
                self.names.push(b':');
                self.names.extend_from_slice(fallback.as_bytes());
                self.names.push(0x1f);
                let len = self.names.len() - start;
                let sc = size.min(max / ((fallback.chars().count() as f32 * 0.56).max(1.)));
                let word = 3u32 | (1 << 16) | (3 << 24);
                self.hud.extend([
                    word,
                    (x * self.k).to_bits(),
                    (y * self.k).to_bits(),
                    (sc * self.k).to_bits(),
                    rgba(col),
                    self.names.as_ptr() as u32 + start as u32,
                    len as u32,
                ]);
                return;
            }
        }
        self.text(x, y, max, size, col, fallback);
    }
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32, id: usize) {
        if (w - h).abs() < 0.5 {
            self.art(x, y, w, h, 4. + id as f32 * 186., 2362., 175., 181., WHITE);
            return;
        }
        let a = (id % 3) as f32 * 650.;
        let b = 710. + (id / 3) as f32 * 180.;
        let edge = (h * 0.48).min(w * 0.48);
        self.art(x - w * 0.5 + edge / 2., y, edge, h, a, b, 85., 176., WHITE);
        self.art(x, y, w - edge * 2. + 1.8, h, a + 86., b, 467., 176., WHITE);
        self.art(
            x + w * 0.5 - edge / 2.,
            y,
            edge,
            h,
            a + 554.,
            b,
            86.,
            176.,
            WHITE,
        );
    }
    pub fn icon(&mut self, x: f32, y: f32, size: f32, i: u32) {
        self.art(x, y, size, size, i as f32 * 128., 1068., 120., 120., WHITE)
    }
    pub fn btn(&mut self, x: f32, y: f32, w: f32, h: f32, id: usize, label: &str) -> bool {
        let hit = self.hit(x, y, w, h, true);
        let hovered = self.flags & 2 == 0
            && (self.pointer.0 - x).abs() < w * 0.5
            && (self.pointer.1 - y).abs() < h * 0.5;
        let dy = if hit {
            3.
        } else if hovered {
            -3.
        } else {
            0.
        };
        self.panel(x, y + dy, w, h, id);
        self.text(
            x,
            y + dy - h * 0.04,
            w * 0.82,
            h * 0.465,
            if id == 1 || id == 4 { WHITE } else { INK },
            label,
        );
        if hit {
            self.beep = 6
        }
        hit
    }
    pub fn round(&mut self, x: f32, y: f32, size: f32, i: u32) -> bool {
        let hit = self.btn(x, y, size, size, 2, "");
        self.icon(x, y - size * 0.045, size * 0.79, i);
        hit
    }
    pub fn title(&mut self, x: f32, y: f32, w: f32) {
        self.art(x, y, w, w * 700. / 1536., 0., 0., 1536., 700., WHITE)
    }
    pub fn heading(&mut self, x: f32, y: f32, width: f32, text: &str) {
        self.panel(x, y, width, 75., 4);
        self.text(x, y - 3., width - 29., 39., WHITE, text);
    }
    pub fn controls(
        &mut self,
        online: bool,
        dive: Dive,
        stick: &mut Option<u32>,
        dt: f32,
        can_grab: bool,
    ) -> bool {
        let wide = self.w > 670.;
        let s = if wide {
            if self.flags & 2 != 0 {
                95.
            } else {
                81.
            }
        } else {
            62.
        };
        let x = 1.73 * s;
        let y = self.h - s * 1.76 - if online { (44. / self.k).min(76.) } else { 0. };
        let radius = s * 1.45;
        // Capture the finger until release, even if it is dragged out of the
        // circle. A second finger can still jump, dive or look backwards.
        let held = self
            .hits
            .iter()
            .find(|h| Some(h.3) == *stick)
            .or_else(|| {
                self.hits
                    .iter()
                    .find(|h| (h.0 - x).hypot(h.1 - y) < radius * 1.08)
            })
            .copied();
        *stick = held.map(|h| h.3);
        let r = 0.64 * radius;
        let keyboard = (self.keys | self.press) & (FORWARD | BACKWARD | LEFT | RIGHT) != 0;
        let mut knob = (0., 0.);
        if let Some((tx, ty, _, id)) = held {
            let (dx, dy) = (tx - x, ty - y);
            let len = dx.hypot(dy);
            let unit = (dx / len.max(0.01), dy / len.max(0.01));
            knob = (unit.0 * len.min(r), unit.1 * len.min(r));
            let amount = ((len / r - 0.13) / 0.70).clamp(0., 1.);
            self.ctrl.x = unit.0 * amount;
            self.ctrl.d = -unit.1 * amount;
            self.hits.retain(|h| h.3 != id);
        }
        if keyboard {
            // A quick tap can arrive in keysPressed with no held key. Count it
            // once, capped at 40 ms on slow frames. Resolve each axis separately
            // so that a tap on A or D can correct a held W in midair.
            let axis = |positive, negative| {
                let held = self.keys & (positive | negative);
                let (bits, amount) = if held != 0 {
                    (held, 1.)
                } else {
                    (self.press, 0.04 / dt.max(0.04))
                };
                let down = |mask| if bits & mask != 0 { amount } else { 0. };
                down(positive) - down(negative)
            };
            self.ctrl.x = axis(RIGHT, LEFT);
            self.ctrl.d = axis(FORWARD, BACKWARD);
        }
        self.ctrl.normalize();
        if keyboard || held.is_none() {
            knob = (self.ctrl.x * r, -self.ctrl.d * r);
        }
        self.art(
            x,
            y,
            2. * radius,
            2. * radius,
            1520.,
            2356.,
            194.,
            194.,
            WHITE,
        );
        self.art(
            x + knob.0,
            y + knob.1,
            radius * 0.83,
            radius * 0.83,
            1730.,
            2360.,
            180.,
            180.,
            WHITE,
        );
        let q = s * 1.44;
        let jx = self.w - q * 0.78;
        let jy = self.h - q * 0.91;
        self.ctrl.jump |= self.hit(jx, jy, q * 1.14, q * 1.14, true);
        self.ctrl.thrust |= self.hit(jx, jy, q * 1.14, q * 1.14, false);
        self.panel(
            jx,
            jy,
            q,
            q,
            if self.keys & 16 != 0 || self.ctrl.jump || self.hit(jx, jy, q, q, false) {
                5
            } else {
                0
            },
        );
        self.icon(jx, jy - 4., q * 0.83, 12);
        let eye_y = jy - q * 1.02;
        let size = s * 0.98;
        let show_key = self.flags & 2 == 0 && wide;
        // Offset it upwards on narrow screens to leave room for "Wechsel".
        let dx = jx - q * 1.04;
        let dy = jy - q * if wide { 0.24 } else { 0.8 };
        let ds = q * 0.87;
        self.ctrl.dive |= self.hit(dx, dy, ds * 1.05, ds * 1.05, true);
        let pressed = dive != Dive::Ready || self.ctrl.dive;
        let dy = dy + if pressed { 3. } else { 0. };
        self.panel(dx, dy, ds, ds, if pressed { 5 } else { 3 });
        self.art(
            dx,
            dy - ds * 0.14,
            ds * 0.78,
            ds * 0.42,
            1310.,
            2400.,
            200.,
            108.,
            WHITE,
        );
        self.text(
            dx,
            dy + ds * 0.15,
            ds * 0.74,
            ds * 0.26,
            INK,
            if show_key { "Shift" } else { "Hechten" },
        );
        if can_grab {
            let gx = dx;
            let gy = dy - ds * 1.08;
            let grab_held = self.hit(gx, gy, ds * 1.05, ds * 1.05, false);
            self.ctrl.grab |= grab_held;
            self.panel(gx, gy, ds, ds, if grab_held { 5 } else { 3 });
            self.icon(gx, gy - ds * 0.18, ds * 0.46, 1);
            self.text(
                gx,
                gy + ds * 0.20,
                ds * 0.82,
                ds * 0.25,
                INK,
                if show_key { "F" } else { "Nehmen" },
            );
        } else {
            self.ctrl.grab = false;
        }
        let width = if show_key { size * 1.48 } else { size };
        let rear = self.keys & (1 << 11) != 0 || self.hit(jx, eye_y, width, size, false);
        self.panel(jx, eye_y, width, size, if rear { 3 } else { 2 });
        let eye_x = if show_key { jx - size * 0.19 } else { jx };
        self.art(
            eye_x,
            eye_y - 3.,
            size * 0.78,
            size * 0.78,
            1170.,
            2390.,
            120.,
            120.,
            WHITE,
        );
        if show_key {
            self.text(
                jx + size * 0.33,
                eye_y - 3.,
                size * 0.38,
                size * 0.44,
                INK,
                "C",
            );
        }
        rear
    }
}
