use crate::{geometry::*, net::*, ui::*, world::*};
#[path = "scoreboard.rs"]
mod scoreboard;
pub use scoreboard::{Record, RECORDS};

pub fn format_time(t: f32) -> String {
    // Display resolution is 2 ms, rounded to the nearest even millisecond.
    let ms = ((t.max(0.) * 500.).round() as i64) * 2;
    format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Home,
    Help,
    Pick,
    More,
    Gender,
    Editor,
    Maps,
    Team,
    Play,
    Pause,
    Scores,
    Finish,
    Won,
}
use Page::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Solo,
    Local,
    Online,
}
use Mode::*;
pub struct Game {
    pub page: Page,
    pub mode: Mode,
    pub net: Session,
    pub course: Course,
    pub players: [Player; MAX_PLAYERS],
    pub active: usize,
    pub time: f32,
    pub clock: f32,
    pub skin: u32,
    pub custom: u32,
    pub edit: u32,
    pub sound: bool,
    pub completed: u32,
    pub stage: usize,
    pub dirty: bool,
    pub cursor: usize,
    pub debounce: f32,
    pub cam_x: f32,
    pub cam_y: f32,
    pub launch: bool,
    pub team_size: usize,
    pub skins: [u32; MAX_PLAYERS],
    pub present: u32,
    pub round: u32,
    pub open: bool,
    pub latch: bool,
    stick: Option<u32>,
    next_runner: Option<usize>,
    pub medal: u32,
    pub finish_time: f32,
    pub times: [f32; MAX_PLAYERS],
    pub records: [Record; RECORDS],
    pub history: [Vec<(f32, u32)>; MAX_PLAYERS],
    pub record_broken: bool,
    grab_prev: u32,
    pub peers: [u8; MAX_PLAYERS],
}
impl Game {
    pub fn new() -> Self {
        Self {
            page: Home,
            mode: Solo,
            net: Session::default(),
            course: Course::new(0),
            players: [Player::new(0); MAX_PLAYERS],
            active: 0,
            time: 0.,
            clock: 0.,
            skin: 0,
            custom: 0,
            edit: 0,
            sound: true,
            completed: 0,
            stage: 0,
            dirty: false,
            cursor: 0,
            debounce: 0.,
            cam_x: 0.,
            cam_y: 0.,
            launch: false,
            team_size: MAX_PLAYERS,
            skins: [0, 9, 18, 27, 12],
            present: 1,
            round: 0,
            open: true,
            latch: false,
            stick: None,
            next_runner: None,
            medal: 0,
            finish_time: 0.,
            times: [0.; MAX_PLAYERS],
            records: [Record::default(); RECORDS],
            history: std::array::from_fn(|_| vec![]),
            record_broken: false,
            grab_prev: 0,
            peers: [63; MAX_PLAYERS],
        }
    }
    pub fn start(&mut self, mode: Mode, id: usize) {
        self.mode = mode;
        self.stage = id;
        let size = if mode == Solo { 1 } else { self.team_size };
        self.course = Course::for_team(id, size);
        self.page = Play;
        self.skins[0] = self.skin;
        for i in 0..size {
            self.players[i] = self.course.spawn(i, self.skins[i]);
        }
        self.present = if mode == Online { 1 } else { self.course.all() };
        self.open = mode == Solo;
        self.round = if mode == Online && self.net.role == 2 {
            0
        } else {
            self.round.wrapping_add(1).max(1)
        };
        self.active = 0;
        self.clock = 0.;
        self.cam_x = 0.;
        self.cam_y = 0.;
        self.latch = false;
        self.stick = None;
        self.next_runner = None;
        self.launch = mode == Solo;
        self.finish_time = 0.;
        self.times = [0.; MAX_PLAYERS];
        self.record_broken = false;
        for line in &mut self.history {
            line.clear();
        }
        self.grab_prev = 0;
        self.peers = [63; MAX_PLAYERS];
        if mode == Solo && self.net.peer < 63 {
            self.peers[0] = self.net.peer as u8;
        }
    }
    pub fn room(&self) -> Room {
        Room {
            stage: self.stage,
            size: self.course.size.max(2),
            round: self.round,
            slot: self.active,
            clock: self.clock,
            players: self.players,
            launch: self.launch,
            latch: self.latch,
            ladder: self.course.ladder,
            breaks: self.course.breaks,
            open: self.open,
            done: matches!(self.page, Finish | Won),
            times: self.times,
            keeper_x: self.course.keeper_x,
            present: if self.ready() { self.present.max(1) } else { 0 },
            bar: self.course.bar,
            peers: self.peers,
        }
    }
    fn peer_of(&self, slot: usize) -> Option<u32> {
        if self.mode == Local {
            return None;
        }
        let p = *self.peers.get(slot).unwrap_or(&63);
        (p < 63).then_some(p as u32)
    }
    fn sync_room(&mut self, u: &mut Ui) {
        if self.mode == Online && self.net.role == 1 {
            let ids = self.net.seat_ids();
            self.peers = [63; MAX_PLAYERS];
            self.peers[0] = 0;
            for i in 0..MAX_PLAYERS - 1 {
                if ids[i] != 0 && ids[i] < 63 {
                    self.peers[i + 1] = ids[i] as u8;
                }
            }
        }
        if !self.ready() || (self.net.role == 1 && matches!(self.page, Finish | Won)) {
            return;
        }
        match self.net.role {
            1 => {
                self.present = self
                    .net
                    .collect(self.round, &mut self.players[..self.course.size]);
            }
            2 => {
                let Some(room) = self.net.room else {
                    self.present = 0;
                    return;
                };
                if room.slot >= room.size {
                    self.present = 0;
                    return;
                }
                if self.round != room.round
                    || self.active != room.slot
                    || self.stage != room.stage
                    || self.course.size != room.size
                {
                    self.team_size = room.size;
                    self.start(Online, room.stage);
                    self.active = room.slot;
                    self.players[room.slot] = self.course.spawn(room.slot, self.skin);
                    self.round = room.round;
                }
                for i in 0..room.size {
                    if i != self.active {
                        self.players[i] = room.players[i];
                    }
                }
                let own = room.players[self.active];
                self.players[self.active].grab = own.grab;
                self.players[self.active].carried = own.carried;
                self.players[self.active].bar = own.bar;
                self.players[self.active].deaths = self.players[self.active].deaths.max(own.deaths);
                if room.done
                    || own.carried != 0
                    || (own.bar != 0 && self.course.bar.is_some_and(|b| b.carried))
                {
                    self.players[self.active] = own;
                }
                self.peers = room.peers;
                self.times = room.times;
                self.course.keeper_x = room.keeper_x;
                if self.peers[self.active] >= 63 && self.net.peer < 63 {
                    self.peers[self.active] = self.net.peer as u8;
                }
                if let Some(b) = self.course.bar.as_mut() {
                    if let Some(rb) = room.bar {
                        b.x = rb.x;
                        b.d = rb.d;
                        b.y = rb.y;
                        b.solved = rb.solved;
                        b.carried = rb.carried;
                        b.holders = rb.holders;
                    }
                }
                self.present = room.present;
                self.launch = room.launch;
                self.latch = room.latch;
                self.course.ladder = room.ladder;
                self.course.breaks = room.breaks;
                self.open = room.open;
                self.clock = if room.done || self.present != self.course.all() {
                    room.clock
                } else {
                    room.clock + self.net.age
                };
                if room.done && !matches!(self.page, Finish | Won) {
                    self.finish(u);
                }
            }
            _ => {
                self.present = 1;
                self.peers = [63; MAX_PLAYERS];
                if self.mode == Solo && self.net.peer < 63 {
                    self.peers[0] = self.net.peer as u8;
                }
            }
        }
    }
    fn home(&mut self) {
        self.page = Home;
        self.mode = Solo;
        self.active = 0;
        self.cursor = 0;
    }
    pub fn ready(&self) -> bool {
        self.mode == Online && matches!(self.page, Play | Pause | Scores | Finish | Won)
    }
    fn go(&mut self, u: &mut Ui) {
        self.dirty = true;
        if self.mode == Solo {
            self.start(Solo, self.stage)
        } else if self.net.role == 2 {
            self.start(Online, self.stage)
        } else {
            self.skins[0] = self.skin;
            for i in 1..MAX_PLAYERS {
                if self.skins[..i].contains(&self.skins[i]) {
                    self.skins[i] = *PRESETS
                        .iter()
                        .find(|p| !self.skins[..i].contains(p))
                        .unwrap();
                }
            }
            self.page = Team;
        }
        u.beep = 3;
    }
    fn avatar(&self, world: &mut World, u: &Ui, x: f32, y: f32, size: f32, skin: u32) {
        let a = u.h * 0.5;
        let m =
            I.at((x - u.w * 0.5) / a, (u.h * 0.5 - y) / a, -2.)
                .scale(size / a, size / a, size / a);
        let s = 0.15 * (self.time * 2.7).sin();
        world.shadow(m.at(0., 0., 0.).scale(1.63, 0.02, 0.96));
        world.hero(
            m.rx(0.1).ry(s + 0.29),
            skin,
            s,
            false,
            Dive::Ready,
            false,
            false,
            self.time,
        );
    }
    fn top(&mut self, u: &mut Ui) {
        let narrow = u.w < 620.;
        let size = if narrow { 57. } else { 66. };
        let touch = u.flags & 2 != 0;
        let x = if touch {
            size * 1.95
        } else if self.net.role != 0 {
            u.w * 0.5 + size * 0.65
        } else {
            u.w - size * 0.8
        };
        if u.round(x, size * 0.82, size, if self.sound { 4 } else { 5 }) {
            self.sound = !self.sound;
            self.dirty = true;
        }
        if self.page == Home {
            if u.round(x - size * 1.14, size * 0.82, size, 6) {
                self.page = Help;
            }
        } else if u.round(
            if touch {
                size * 0.8
            } else if self.net.role != 0 {
                u.w * 0.5 - size * 0.65
            } else if u.w > 940. {
                192.
            } else {
                u.w - size * 1.95
            },
            size * 0.82,
            size,
            7,
        ) || u.press & (1 << 21) != 0
        {
            match self.page {
                More | Maps | Team | Gender => self.page = Pick,
                Editor => self.page = Gender,
                _ => self.home(),
            }
        }
    }
    fn title(&mut self, u: &mut Ui) {
        let x = u.w / 2.;
        let y = u.h * 0.5;
        let bob = (self.time * 2.35).sin();
        let narrow = u.w < 818.;
        let (s, dy, dx, w, buttons) = if narrow {
            let s = (u.w * 0.42).min(216.);
            (
                s,
                y + 4.,
                s * 0.56,
                (u.w * 0.93).min(472.),
                y + s * 0.5 + 70.,
            )
        } else {
            let s = ((u.w * 0.654 - 378.).max(156.)).min((u.w * 0.277).min(398.));
            (
                s,
                y + 44.,
                (u.w * 0.337).min(515.),
                (u.w * 0.556).min(721.),
                y + 87.,
            )
        };
        for i in 0..2 {
            let sign = if i == 0 { -1. } else { 1. };
            u.sprite(
                2,
                x + dx * sign,
                dy + sign * bob * 8.,
                s,
                s,
                [i as f32 * 0.5, 0., (i + 1) as f32 * 0.5, 1.],
                WHITE,
            );
            let star = s * 0.192;
            u.icon(
                x + sign * (dx - s * 0.29),
                dy + s * 0.422 + 7. * bob,
                star,
                11,
            );
            u.icon(
                x + sign * (dx + s * 0.341),
                dy - s * 0.422 - 7. * bob,
                star * 0.63,
                11,
            );
        }
        u.title(
            x,
            if narrow {
                dy - s * 0.47 - w * 0.207
            } else {
                y - 157.
            } + 3. * bob,
            w,
        );
        if u.flags & 2 != 0 && u.h > u.w {
            u.panel(x, u.h - 48., u.w.min(420.) - 12., 46., 4);
            u.text(
                x,
                u.h - 50.,
                u.w.min(420.) - 33.,
                23.,
                WHITE,
                "Für Querformat das Handy drehen",
            );
        }
        if u.press & (BACKWARD | FORWARD | 1 << 15) != 0 {
            self.cursor = 1 - self.cursor;
        }
        let width = if narrow { 335. } else { 383. };
        for i in 0..2 {
            let yy = buttons + i as f32 * (width * 0.295);
            let h = width * 0.255;
            let selected = u.btn(x, yy, width, h, i, "");
            u.text(
                x + 9.,
                yy - h * 0.04,
                width * 0.605,
                h * 0.438,
                if i == 0 { INK } else { WHITE },
                if i == 0 {
                    "Singleplayer"
                } else {
                    "Multiplayer"
                },
            );
            u.icon(x - width * 0.377, yy - 3., width * 0.161, i as u32);
            u.icon(x + width * 0.402, yy - 3., h * 0.51, 2 + i as u32);
            if self.cursor == i && (u.keys | u.press) & (BACKWARD | FORWARD | 1 << 15) != 0 {
                u.icon(x - width * 0.57, yy, 40., 11);
            }
            if selected || self.cursor == i && u.press & (16 | 1 << 20) != 0 {
                self.mode = if i == 0 { Solo } else { Online };
                self.page = Pick;
                u.beep = 6;
            }
        }
    }
    pub fn frame(&mut self, u: &mut Ui, g: &mut World, dt: f32) {
        self.time += dt;
        self.debounce = (self.debounce - dt).max(0.);
        if self.debounce > 0. {
            u.hits.retain(|p| !p.2);
        }
        let x = u.w / 2.;
        let y = u.h / 2.;
        let width = (u.w - 40.).min(590.);

        self.sync_room(u);
        if matches!(self.page, Play | Pause | Scores) {
            let page = self.page;
            self.play(u, g, dt);
            if page != self.page {
                self.debounce = 0.21;
            }
            return;
        }
        g.camera([0., 0., 0.], 0., 2., u.w / u.h, false);
        if self.page != Home {
            u.rect(0., 0., u.w, u.h, 0x29743320);
        }
        let enter = u.press & (16 | 1 << 20) != 0;
        let page = self.page;
        match page {
            Home => self.title(u),
            Help => {
                u.heading(x, y - 228., width, "So geht’s");
                let lines = [
                    "Laufe mit Stick, Pfeilen oder WASD.",
                    "Feder einsammeln für den Doppelsprung!",
                    "Flugtrank? Halte die Sprungtaste.",
                    "Weiche Monstern, Kugeln, Pendeln und Wind aus!",
                    "Rote Strahlen bremsen für 10 Sekunden.",
                    "Halte F oder Nehmen, um jemanden zu tragen.",
                    "Hebt Stangen zu zweit oder zu dritt hoch!",
                    "Ringe und Obst bringen Punkte.",
                    "R bringt dich zur letzten Fahne.",
                    "Tippe oben für die Bestenliste oder drücke B.",
                ];
                u.panel(x, y - 4., width, 384., 2);
                for (i, line) in lines.iter().enumerate() {
                    u.text(x, y - 168. + i as f32 * 36., width - 46., 26., INK, line)
                }
                if u.btn(x, y + 236., 274., 79., 0, "Alles klar") || enter {
                    self.home()
                }
            }
            Pick => {
                u.heading(x, y - 241., width, "Wähle deine Figur");
                let names = [
                    "Mika",
                    "Lumi",
                    "Balu",
                    "Kiki",
                    "Fips",
                    if self.custom != 0 { "Du" } else { "Blitz" },
                ];
                let gap = (u.w / 3.37).min(182.);
                let mut skins = PRESETS;
                if self.custom != 0 {
                    skins[5] = self.custom
                }
                let mut idx = skins.iter().position(|v| *v == self.skin).unwrap_or(0);
                if u.press & (FORWARD | BACKWARD) != 0 {
                    idx = (idx + 3) % 6;
                    self.skin = skins[idx]
                }
                if u.press & (RIGHT | 1 << 15) != 0 {
                    idx = (idx + 1) % 6;
                    self.skin = skins[idx]
                }
                if u.press & LEFT != 0 {
                    idx = (idx + 5) % 6;
                    self.skin = skins[idx]
                }
                for (i, skin) in skins.into_iter().enumerate() {
                    let xx = x + (i % 3) as f32 * gap - gap;
                    let yy = y - 65. + (i / 3) as f32 * 151.;
                    let picked = skin == self.skin;
                    let scale = if picked { 50. } else { 43. };
                    self.avatar(g, u, xx, yy - 15., scale, skin);
                    if u.hit(xx, yy - 52., gap - 2., 148., true) {
                        self.skin = skin;
                        u.beep = 5
                    }
                    u.panel(xx, yy + 4., gap * 0.8, 38., if picked { 0 } else { 2 });
                    u.text(
                        if picked { xx + 10. } else { xx },
                        yy + 2.,
                        gap * 0.52,
                        25.,
                        INK,
                        names[i],
                    );
                    if picked {
                        u.icon(xx - gap * 0.24, yy + 2., 24., 10)
                    }
                }
                let stage = if self.net.role == 2 && self.mode == Online {
                    "Welt des Hosts".into()
                } else {
                    format!("{}. {}", self.stage + 1, NAMES[self.stage])
                };
                if u.btn(x - 38., y + 167., width.min(395.) - 73., 60., 2, &stage)
                    && !(self.net.role == 2 && self.mode == Online)
                {
                    self.page = Maps
                }
                if u.round(x + width.min(395.) * 0.5 - 32., y + 167., 63., 9) {
                    self.page = More
                }
                if u.btn(
                    x,
                    y + 254.,
                    310.,
                    82.,
                    0,
                    if self.mode == Solo {
                        "Los geht’s!"
                    } else {
                        "Weiter"
                    },
                ) || enter
                {
                    self.go(u)
                }
            }
            Maps => {
                u.heading(x, y - 240., width, "Welten");
                let cols = if WORLDS > 8 { 2 } else { 1 };
                let bw = if cols == 2 {
                    (width.min(500.) - 12.) / 2.
                } else {
                    width.min(417.)
                };
                let bh = if cols == 2 { 52. } else { 58. };
                let gap = if cols == 2 { 60. } else { 63. };
                let start = y - if cols == 2 { 172. } else { 167. };
                for i in 0..WORLDS {
                    let col = i % cols;
                    let row = i / cols;
                    let xx = x + (col as f32 - (cols - 1) as f32 * 0.5) * (bw + 12.);
                    let yy = start + row as f32 * gap;
                    if u.btn(
                        xx,
                        yy,
                        bw,
                        bh,
                        if self.stage == i {
                            0
                        } else if i == JUNGLE {
                            5
                        } else {
                            2
                        },
                        &format!("{}. {}", i + 1, NAMES[i]),
                    ) {
                        self.stage = i;
                        self.page = Pick
                    }
                    u.rect(
                        xx - bw / 2. + if cols == 2 { 20. } else { 26. },
                        yy - 11.,
                        if cols == 2 { 19. } else { 23. },
                        if cols == 2 { 19. } else { 23. },
                        rgba(COLORS[i]),
                    );
                    if self.completed & (1 << i) != 0 {
                        u.icon(xx + bw / 2. - 32., yy, if cols == 2 { 30. } else { 36. }, 10)
                    }
                }
            }
            More => {
                self.avatar(g, u, x, y - 50., 93., self.skin);
                if u.btn(x, y + 36., width.min(400.), 88., 0, "Avatar erstellen") || enter {
                    self.page = Gender
                }
                if u.btn(x, y + 141., 286., 74., 2, "Zurück") {
                    self.page = Pick
                }
            }
            Gender => {
                u.heading(x, y - 151., width, "Bist du weiblich oder männlich?");
                for i in 0..2 {
                    if u.btn(
                        x,
                        y - 23. + i as f32 * 106.,
                        337.,
                        88.,
                        if i == 0 { 1 } else { 3 },
                        if i == 0 { "Weiblich" } else { "Männlich" },
                    ) {
                        self.edit = 256 | if i == 0 { 512 } else { 0 } | self.skin & 255;
                        self.page = Editor;
                    }
                }
            }
            Editor => {
                u.heading(x, y - 247., width, "Dein Avatar");
                self.avatar(g, u, x, y + 2., 81., self.edit);
                if u.round(x - 146., y - 87., 60., 15) {
                    self.edit = (self.edit & !24) | ((self.edit + 24) & 24);
                }
                if u.round(x + 146., y - 87., 60., 13) {
                    self.edit = (self.edit & !24) | ((self.edit + 8) & 24);
                }
                for (i, label) in ["Anzug", "Schal"].iter().enumerate() {
                    let shift = i * 5;
                    let yy = y + 54. + i as f32 * 74.;
                    let gap = (width / 8.4).min(62.);
                    u.text(x, yy - 33., 260., 23., INK, label);
                    for j in 0..8 {
                        let xx = x + (j as f32 - 3.5) * gap;
                        if u.hit(xx, yy, gap, 48., true) {
                            self.edit = (self.edit & !(7 << shift)) | ((j as u32) << shift);
                            u.beep = 5
                        }
                        let m = I.at((xx - x) / y, (y - yy) / y, -2.);
                        g.draw(BALL, m.scale(44. / y, 44. / y, 44. / y), SKINS[j]);
                        if ((self.edit >> shift) & 7) == j as u32 {
                            u.icon(xx, yy, 32., 10)
                        }
                    }
                }
                if u.btn(x, y + 236., 296., 81., 0, "Speichern") || enter {
                    self.custom = self.edit;
                    self.skin = self.edit;
                    self.page = Pick;
                    self.dirty = true;
                }
            }
            Team => {
                u.heading(x, y - 245., width, "Wie viele spielen mit?");
                let gap = (width / 4.1).min(106.);
                for i in 2..=MAX_PLAYERS {
                    let picked = i == self.team_size;
                    if u.btn(
                        x + (i as f32 - 3.5) * gap,
                        y - 154.,
                        gap - 9.,
                        73.,
                        if picked { 0 } else { 2 },
                        &i.to_string(),
                    ) {
                        self.team_size = i;
                    }
                }
                let gap = (width / self.team_size as f32).min(120.);
                let scale = (gap * 0.51).min(54.);
                for i in 0..self.team_size {
                    let xx = x + (i as f32 - (self.team_size - 1) as f32 * 0.5) * gap;
                    self.avatar(g, u, xx, y + 25., scale, self.skins[i]);
                    if i > 0 && u.hit(xx, y - 27., gap - 2., 134., true) {
                        let j = PRESETS
                            .iter()
                            .position(|v| *v == self.skins[i])
                            .unwrap_or(0);
                        self.skins[i] = (1..=6)
                            .map(|k| PRESETS[(j + k) % 6])
                            .find(|v| !self.skins[..self.team_size].contains(v))
                            .unwrap();
                        u.beep = 5;
                    }
                }
                u.panel(x, y + 53., width.min(392.), 43., 4);
                u.text(
                    x,
                    y + 51.,
                    width.min(375.),
                    23.,
                    WHITE,
                    "Für jedes Teammitglied ein Stern",
                );
                let hosting = self.net.role == 1;
                if hosting || u.flags & 16 != 0 {
                    if u.btn(
                        x,
                        y + 131.,
                        width.min(397.),
                        82.,
                        1,
                        if hosting {
                            "Runde starten"
                        } else {
                            "Online spielen"
                        },
                    ) || enter
                    {
                        self.start(Online, self.stage);
                        if !hosting {
                            u.extra |= 8;
                        }
                    }
                } else {
                    u.panel(x, y + 131., width, 64., 2);
                    u.text(
                        x,
                        y + 128.,
                        width - 24.,
                        27.,
                        INK,
                        "Öffne die Lobby im Iris-Menü.",
                    );
                }
                if u.btn(x, y + 228., width.min(397.), 80., 0, "An einem Gerät") {
                    self.start(Local, self.stage);
                }
                u.panel(x, y + 291., width.min(396.), 36., 4);
                u.text(
                    x,
                    y + 289.,
                    width.min(374.),
                    21.,
                    WHITE,
                    "Am selben Gerät mit Wechsel oder Tab",
                );
            }
            Finish | Won => {
                for i in 0..36 {
                    let a = (i * 93) as f32 + self.time * 61.;
                    u.rect(
                        (a * 0.003).sin() * x + x,
                        (i as f32 * 93. + self.time * 118.) % u.h,
                        9.,
                        17.,
                        rgba(COLORS[i % 7]),
                    );
                }
                self.board(u, true);
                if self.mode == Online && self.net.role == 2 {
                    u.panel(x, y + 257., width, 55., 4);
                    u.text(
                        x,
                        y + 254.,
                        width - 28.,
                        23.,
                        WHITE,
                        "Der Host wählt die nächste Welt.",
                    );
                } else if u.btn(
                    x,
                    y + 257.,
                    328.,
                    67.,
                    0,
                    if self.page == Won {
                        "Noch mal!"
                    } else {
                        "Nächste Welt"
                    },
                ) || enter
                {
                    self.start(self.mode, (self.stage + 1) % WORLDS);
                }
                if u.btn(x, y + 320., 252., 53., 2, "Hauptmenü") || u.press & (1 << 21) != 0 {
                    self.home()
                }
            }
            _ => {}
        }
        if page == self.page && !matches!(page, Finish | Won) {
            self.top(u);
        }
        if page != self.page {
            self.debounce = 0.24;
        }
    }
    fn finish(&mut self, u: &mut Ui) {
        self.completed |= 1 << self.stage;
        self.dirty = true;
        self.finish_time = self.clock;
        self.sample_scores();
        self.remember_record();
        self.medal = self.players[self.active].stars.count_ones();
        self.page = if self.stage + 1 == WORLDS {
            Won
        } else {
            Finish
        };
        u.beep = 7;
    }
}
impl Game {
    fn play(&mut self, u: &mut Ui, g: &mut World, dt: f32) {
        let x = u.w / 2.;
        let y = u.h / 2.;
        let slim = u.w < 720.;
        let coop = self.mode != Solo;
        let online = self.mode == Online;
        let count = self.course.size;
        let waiting = online && (self.net.role == 0 || self.present != self.course.all());
        let client = online && self.net.role == 2;
        let live = self.page == Play;
        let can_grab = coop || self.course.bar.is_some_and(|b| !b.solved);
        let rear_view = live
            && u.controls(
                self.net.role != 0,
                self.players[self.active].dive,
                &mut self.stick,
                dt,
                can_grab,
            );
        if !live {
            self.stick = None;
        }
        if live && self.mode == Local && u.ctrl.x.abs() + u.ctrl.d.abs() < 0.05 {
            if let Some(i) = self.next_runner.take() {
                if u.press & (1 << 15) == 0 {
                    self.active = i;
                }
            }
        }
        if live {
            if self.mode == Local {
                if u.btn(
                    x,
                    u.h - 48.,
                    if slim { 131. } else { 210. },
                    60.,
                    1,
                    "Wechsel",
                ) || u.press & (1 << 15) != 0
                {
                    self.next_runner = None;
                    self.active = (self.active + 1) % count;
                    u.beep = 6;
                }
            }
            let (pause_x, pause_y) = if u.flags & 2 != 0 {
                (46., 48.)
            } else if self.net.role == 0 {
                (u.w - 46., 48.)
            } else if u.w * 0.5 > 349. + 165. / u.k && u.k >= 0.76 {
                (u.w - 165. / u.k - 44., 48.)
            } else {
                (47., (54. / u.k + 44.).max(101.))
            };
            if u.round(pause_x, pause_y, 66., 8) || u.press & 128 != 0 {
                self.page = Pause
            }
        }
        if live && u.active {
            if self.mode == Local {
                for p in self.players[..count].iter_mut() {
                    p.grab_held = false;
                }
            }
            self.players[self.active].grab_held = u.ctrl.grab;
        }
        if !waiting && !client && (online || live && u.active) {
            let was_down = self.course.ladder;
            self.course
                .update_stations(&self.players[..count], self.clock);
            if !was_down && self.course.ladder {
                u.beep = 4;
            }
            if self.mode == Local && self.stage == JUNGLE {
                for (i, p) in self.players[..count].iter_mut().enumerate() {
                    if i != self.active
                        && p.grounded
                        && self.course.floors.iter().any(|f| {
                            self.course.gone(f.kind, self.clock) && f.contains(p.x, p.d, self.clock)
                        })
                    {
                        p.deaths += 1;
                        p.restart(&self.course);
                    }
                }
            }
            update_grabs(&mut self.players[..count], self.present);
            let mut held = 0u32;
            for i in 0..count {
                if self.present & (1 << i) != 0 && self.players[i].grab_held {
                    held |= 1 << i;
                }
            }
            let rising = held & !self.grab_prev;
            self.grab_prev = held;
            if self
                .course
                .update_bars(&mut self.players[..count], self.present, rising)
            {
                u.beep = 4;
            }
        }
        let c = &self.course;
        let top = if slim {
            106.
        } else if self.net.role != 0 && u.w * u.k < 870. {
            96.
        } else {
            48.
        };
        if coop && live {
            let gap = if slim { 58. } else { 68. };
            for i in 0..count {
                let xx = x + (i as f32 - (count - 1) as f32 * 0.5) * gap;
                if self.mode == Local && u.hit(xx, top + 58., gap - 2., 56., true) {
                    self.next_runner = None;
                    self.active = i;
                    u.beep = 6;
                }
            }
        }
        let slots = c.positions(&self.players, self.present);
        let pairs = c.all() >> 1;
        if self.mode == Local && !self.latch && self.launch && slots.near == pairs && !self.open {
            self.next_runner = Some(0);
        }
        if !client {
            if !self.launch && slots.start == c.all() && !waiting {
                self.launch = true;
                if self.mode == Local && count > 2 {
                    self.next_runner = Some(0);
                }
                u.beep = 4;
            }
            if coop
                && self.launch
                && !self.latch
                && !waiting
                && slots.across == c.all()
                && (count == 2 || slots.far == pairs)
            {
                self.latch = true;
                u.beep = 4;
            }
            self.open = !coop
                || self.latch
                || (!waiting && self.launch && (slots.near | slots.far) == pairs);
        }
        let paused = !u.active || self.page != Play;
        if !client && !waiting && (!paused || online) {
            for i in 0..count {
                if self.mode == Local && i != self.active {
                    continue;
                }
                if slots.finish & (1 << i) == 0 {
                    if online {
                        self.times[i] = self.clock + dt;
                    } else {
                        self.times[i] += dt;
                    }
                }
            }
        }
        let me = &mut self.players[self.active];
        if (!paused || online) && !waiting {
            if !client {
                self.clock += dt;
            }
            if !paused && me.carried == 0 {
                let event = me.advance(c, self.open, self.clock, dt, u.ctrl);
                if !self.launch {
                    // The closed start gate stops a forward run on the star.
                    me.d = me.d.min(6.10);
                } else if coop && !self.latch {
                    // Nobody can leave the receiving bank before the handoff.
                    me.d = me.d.min(c.gate + 18.15);
                }
                if event != 0 {
                    u.beep = event;
                }
            }
        }
        c.respect_numbers(me, self.active, self.launch, self.latch);
        if !waiting && !client && live && u.active && !paused {
            update_grabs(&mut self.players[..count], self.present);
            if self
                .course
                .update_bars(&mut self.players[..count], self.present, 0)
            {
                u.beep = 4;
            }
        }
        if !client && !waiting && (!paused || online) {
            self.course
                .track_keeper(&self.players[..count], dt, self.clock);
        }
        self.sample_scores();
        let c = &self.course;
        let p = self.players[self.active];
        let before = slots;
        let slots = c.positions(&self.players, self.present);
        if self.mode == Local
            && !self.latch
            && self.active + 1 < count
            && (slots.far & !before.far) & (1 << self.active) != 0
        {
            self.next_runner = Some(self.active + 1);
            u.beep = 4;
        }
        // Ease out over the whole formation instead of cropping the outer
        // teammates on the wide start, relay banks and finish podium.
        let spread = if count >= 3 {
            ((13. - p.d) / 5.)
                .max((17. - (p.d - c.gate - 5.5).abs()) / 4.)
                .max((p.d - c.end + 19.) / 6.)
                .clamp(0., 1.)
        } else {
            0.
        };
        self.cam_x += (p.x * 0.79 * (1. - spread) - self.cam_x) * (dt * 10.).min(1.);
        let track = if p.flight > 0. {
            0.79
        } else if c.id == JUNGLE && p.d < c.cliff + 15. {
            0.96
        } else {
            0.53
        };
        let lift = if c.id == JUNGLE && p.d < c.cliff {
            (1.1 - p.y.max(0.) * 0.22).max(0.)
        } else {
            0.
        };
        self.cam_y += (lift + p.y.max(0.) * track - self.cam_y) * (dt * 7.).min(1.);
        let zoom = if slim { 1.61 } else { 1.87 };
        let dist = if slim {
            (u.h / u.w * 6.1).max(7.5)
        } else {
            7.64
        };
        let overview = (9.55_f32).max(9.8 * u.h / u.w);
        let dist = dist + (overview - dist).max(0.) * spread;
        let dist = if c.id == JUNGLE {
            dist + 2. * (1. - (p.d - c.cliff).abs() / 14.).clamp(0., 1.)
        } else {
            dist
        };
        g.camera(
            [self.cam_x, dist * 0.91 + self.cam_y, dist],
            if slim { 0.49 } else { 0.464 },
            zoom,
            u.w / u.h,
            rear_view,
        );
        g.course(
            c,
            &self.players,
            self.active,
            self.clock,
            self.open,
            self.launch,
            self.latch,
            slots,
        );
        if live {
            let width = (if slim { u.w - 32. } else { u.w - 196. }).min(615.);
            let px = x + width * 0.066;
            u.panel(x, top, width, 66., 4);
            u.text(
                x - width * 0.265,
                top - 5.,
                width * 0.405,
                28.,
                WHITE,
                &format!("{}. {}", self.stage + 1, NAMES[self.stage]),
            );
            u.text(
                px,
                top - 5.,
                width * 0.193,
                26.,
                GOLD,
                &format!("{} Pkt.", c.points(&p)),
            );
            let clock = self.times[self.active] as u32;
            u.text(
                x + width * 0.293,
                top - 5.,
                width * 0.17,
                25.,
                WHITE,
                &format!("{}:{:02}", clock / 60, clock % 60),
            );
            for j in 0..3 {
                let height = [13., 24., 18.][j];
                u.rect(
                    x + width * 0.423 + j as f32 * 7.,
                    top + 6. - height,
                    5.,
                    height,
                    rgba(0x66f8fe),
                );
            }
            u.rect(x - width * 0.43, top + 22., width * 0.86, 7., rgba(INK));
            u.rect(
                x - width * 0.43,
                top + 22.,
                width * 0.86 * p.d / c.end,
                7.,
                rgba(COLORS[self.stage]),
            );
            if u.hit(x, top, width, 60., true) || u.press & (1 << 13) != 0 {
                self.page = Scores;
                self.players[self.active].grab_held = false;
            }
            let local = self.mode == Local;
            if coop {
                let gap = if slim { 58. } else { 68. };
                let bar_w = count as f32 * gap + 15.;
                u.panel(x, top + 68., bar_w, 72., 4);
                for i in 0..count {
                    let xx = x + (i as f32 - (count - 1) as f32 * 0.5) * gap;
                    let here = self.present & (1 << i) != 0;
                    let selected = self.active == i;
                    let good = (if !self.launch {
                        slots.start
                    } else {
                        slots.finish
                    }) & (1 << i)
                        != 0;
                    let size = if selected { 50. } else { 39. };
                    if here {
                        u.panel(
                            xx,
                            top + 58.,
                            size,
                            size,
                            if good {
                                5
                            } else if selected {
                                0
                            } else {
                                2
                            },
                        );
                    }
                    u.text(
                        xx,
                        top + 56.,
                        28.,
                        if selected { 31. } else { 24. },
                        if here { INK } else { 0x9489b8 },
                        &(i + 1).to_string(),
                    );
                    if selected {
                        u.icon(xx + 16., top + 40., 22., 11);
                    }
                    u.name(
                        xx,
                        top + 90.,
                        gap - 2.,
                        14.,
                        if here { INK } else { 0x9489b8 },
                        self.peer_of(i),
                        &format!("Spieler {}", i + 1),
                    );
                }
            }
            let dynamic;
            let hint = if waiting {
                dynamic = if self.net.role == 0 {
                    "Öffne die Lobby und teile den Link.".to_owned()
                } else if client && self.net.room.is_some_and(|r| r.slot >= r.size) {
                    "Team voll. Der Host kann es neu bilden.".to_owned()
                } else if client && self.net.room.is_none() {
                    "Warte auf den Host …".to_owned()
                } else {
                    format!(
                        "Team bereit  {} / {}   Warte auf alle …",
                        slots.present.count_ones(),
                        count
                    )
                };
                dynamic.as_str()
            } else if rear_view {
                "Blick nach hinten"
            } else if p.flight > 0. {
                "Zum Steigen die Sprungtaste halten!"
            } else if !self.launch {
                dynamic = if slots.start & (1 << self.active) != 0 {
                    if local {
                        "Stern aktiv! Jetzt wechseln.".to_string()
                    } else {
                        format!(
                            "Bleib stehen!  {} / {} Sterne",
                            slots.start.count_ones(),
                            count
                        )
                    }
                } else {
                    format!(
                        "Lauf auf Stern {}!  {} / {}",
                        self.active + 1,
                        slots.start.count_ones(),
                        count
                    )
                };
                dynamic.as_str()
            } else if p.stun > 0.70 {
                "Fang dich mit der Steuerung!"
            } else if p.flash > 0. {
                "Zurück am Checkpoint!"
            } else if coop && (c.near_exit(&p) || count > 2 && p.d > c.end - 15.) {
                dynamic = if count > 2 && slots.finish & (1 << self.active) == 0 {
                    format!("Stell dich im Ziel auf die {}!", self.active + 1)
                } else if local {
                    format!(
                        "Im Ziel  {} / {}   Jetzt wechseln!",
                        slots.finish.count_ones(),
                        count
                    )
                } else {
                    format!(
                        "Im Ziel  {} / {}   Bleibt stehen!",
                        slots.finish.count_ones(),
                        count
                    )
                };
                dynamic.as_str()
            } else if coop && p.d > c.gate - 12. && !self.latch {
                dynamic = c.handoff_hint(self.active, &p, slots, local);
                dynamic.as_str()
            } else if c
                .bar
                .is_some_and(|b| !b.solved && p.d > b.spawn_d - 9. && p.d < b.target_d + 4.)
            {
                let b = c.bar.unwrap();
                dynamic = if b.need == 1 {
                    if b.carried {
                        "Trag die Stange in die goldene Halterung!".to_string()
                    } else if u.flags & 2 != 0 {
                        "Stange mit Nehmen hochheben und zur Halterung tragen!".to_string()
                    } else {
                        "Stange mit F hochheben und zur Halterung tragen!".to_string()
                    }
                } else if b.carried {
                    "Zusammen zur goldenen Halterung tragen!".to_string()
                } else if u.flags & 2 != 0 {
                    format!(
                        "Zu zweit an beide Enden und Nehmen drücken!  {} / 2",
                        b.holders.count_ones()
                    )
                } else {
                    format!(
                        "Zu zweit an beide Enden und F drücken!  {} / 2",
                        b.holders.count_ones()
                    )
                };
                dynamic.as_str()
            } else if count > 2 && p.d < 9. && p.x.abs() > 1.65 {
                "Lauf zuerst zur Mitte!"
            } else if c.id == JUNGLE && p.d < c.cliff + 7. {
                if p.climb > 0 {
                    "Hoch und runter klettern. Loslassen zum Halten!"
                } else if p.d >= c.cliff && !c.ladder {
                    "Rechts auf den Stern für die Leiter!"
                } else if p.d >= c.cliff {
                    "Die Leiter ist unten!"
                } else if c.ladder {
                    "Rechts an der Leiter hochklettern!"
                } else if self.active != 0 {
                    "Warte auf die Leiter von Spieler 1!"
                } else {
                    "Links zur Liane und nach oben ziehen!"
                }
            } else if c.id == JUNGLE
                && c.floors
                    .iter()
                    .any(|f| f.kind == Kind::Belt && (p.d - f.d).abs() < 6.)
            {
                "Rollband! Lauf weiter zum Trampolin!"
            } else if c.id == JUNGLE
                && c.floors.iter().any(|f| {
                    matches!(f.kind, Kind::Fragile(_)) && p.d > f.d - 8. && p.d < f.d + 2.3
                })
            {
                "Spring weiter! Die Platten brechen weg."
            } else if c
                .floors
                .iter()
                .any(|f| f.kind == Kind::Boost && p.d > f.d - 6. && p.d < f.d + 5.)
            {
                "Schubfeld! Lauf weiter geradeaus!"
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Wind && (p.d - h.d).abs() < 9.)
            {
                "Wind! Gegenlenken und auf der Plattform bleiben!"
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Pendulum && p.d > h.d - 5. && p.d < h.d + 3.)
            {
                "Pendel! Spring oder lauf unter dem Hammer durch!"
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Boulder && p.d > h.d - 6. && p.d < h.d + 3.)
            {
                "Rollende Kugel! Spring rechtzeitig drüber!"
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::SlowRay && (0.25..9.).contains(&(h.d - p.d)))
            {
                "Spring über den roten Bremsstrahl!"
            } else if c.keeper_d.is_some_and(|d| (0.15..9.).contains(&(d - p.d))) {
                "Weiche dem Torwart aus oder spring!"
            } else if p.slowed > 0. {
                dynamic = if p.double > 0. {
                    format!("Gebremst für {:.1} s   /   Doppelsprung aktiv!", p.slowed)
                } else {
                    format!("Gebremst für {:.1} s   /   Warte kurz ab!", p.slowed)
                };
                dynamic.as_str()
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Monster && p.d > h.d - 5. && p.d < h.d + 3.)
            {
                "Kleines Monster! Spring drüber oder weich aus!"
            } else if p.d < 6. && p.grounded && self.stage == 0 {
                if slim || u.flags & 2 != 0 {
                    "Links den Stick ziehen, rechts springen"
                } else {
                    "WASD oder Pfeile + Leertaste"
                }
            } else if p.d < 16. && self.stage == 0 && p.dive == Dive::Ready {
                if p.double > 0. {
                    "Jetzt Doppelsprung + Hechten testen!"
                } else {
                    "Feder holen für Doppelsprung + Hechten!"
                }
            } else if c
                .floors
                .iter()
                .any(|f| f.kind == Kind::Spring && p.d > f.d - 7. && p.d < f.d + 0.5)
            {
                "Sprungfeld! Weiter geradeaus laufen."
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Press && p.d > h.d - 8. && p.d < h.d)
            {
                "Weiche aus oder spring über die Schieber!"
            } else if c
                .traps
                .iter()
                .any(|h| h.kind == Trap::Spinner && p.d > h.d - 8. && p.d < h.d)
            {
                "Spring! Der Balken schleudert dich weg."
            } else if coop
                && self.players[..count]
                    .iter()
                    .enumerate()
                    .any(|(i, q)| i != self.active && (q.x - p.x).hypot(q.d - p.d) < 1.8)
            {
                if u.flags & 2 != 0 {
                    "Nehmen halten, um jemanden zu tragen!"
                } else {
                    "F halten, um jemanden zu tragen!"
                }
            } else {
                ""
            };
            if hint != "" {
                let hw = (hint.chars().count() as f32 * 13.9 + 40.).min(u.w - 34.);
                let ty = top + if coop { 138. } else { 72. };
                u.panel(x, ty, hw, 55., 2);
                u.text(x, ty - 3., hw - 32., 27., INK, hint);
            }
            let mut status_y = top + if coop { 196. } else { 120. };
            let effects = [
                (p.flight, crate::prizes::FLIGHT, 0x33edff, "Flugtrank"),
                (p.double, crate::prizes::DOUBLE, 0xffd125, "Doppelsprung"),
                (p.slowed, crate::prizes::SLOW, 0xff2648, "Bremsstrahl"),
            ];
            for (value, limit, col, label) in effects {
                if value > 0. {
                    u.panel(x, status_y, 324., 40., 4);
                    u.text(
                        x,
                        status_y - 6.,
                        292.,
                        18.,
                        WHITE,
                        &format!("{label} endet in {:.1} s", value),
                    );
                    u.rect(x - 144., status_y + 9., 288., 6., rgba(0x3a2d6e));
                    u.rect(
                        x - 144.,
                        status_y + 9.,
                        288. * (value / limit).clamp(0., 1.),
                        6.,
                        rgba(col),
                    );
                    status_y += 46.;
                }
            }
            if p.reward_time > 0.
                && !matches!(
                    p.last_prize,
                    Some(crate::prizes::Prize::Potion) | Some(crate::prizes::Prize::Feather)
                )
            {
                let (name, pts) = p
                    .last_prize
                    .map_or(("Stern", 5), |v| (v.label(), v.points()));
                let yy = status_y + 20. - 10. * (1. - p.reward_time);
                u.panel(x, yy, 204., 44., 0);
                u.text(x, yy - 2., 177., 22., INK, &format!("{name}  +{pts}"));
            }
            if waiting
                && self.net.role == 0
                && u.flags & 16 != 0
                && u.btn(x, y - 48., 337., 84., 1, "Lobby öffnen")
            {
                u.extra |= 8;
            }
            if waiting && self.net.role == 0 && u.flags & 16 == 0 {
                u.text(
                    x,
                    y - 46.,
                    u.w - 30.,
                    32.,
                    INK,
                    "Multiplayer im Iris-Menü öffnen",
                )
            }
            if !waiting && !client && slots.finish == c.all() && (!coop || self.latch) {
                self.finish(u);
            }
        } else if self.page == Scores {
            u.rect(0., 0., u.w, u.h, 0xaa401b16);
            self.board(u, false);
            if u.btn(x, y + 265., 302., 74., 0, "Weiter")
                || u.press & (128 | 1 << 13 | 1 << 21 | 1 << 20) != 0
            {
                self.page = Play;
            }
        } else {
            u.rect(0., 0., u.w, u.h, 0x96401b16);
            u.heading(x, y - 200., 293., "Pause");
            if u.btn(x, y - 83., 326., 83., 0, "Weiter") || u.press & 128 != 0 {
                self.page = Play
            }
            if u.btn(x, y + 15., 326., 77., 2, "Zum Checkpoint") {
                self.players[self.active].restart(&self.course);
                self.page = Play
            }
            if u.btn(
                x,
                y + 107.,
                326.,
                77.,
                2,
                if self.sound { "Ton aus" } else { "Ton an" },
            ) {
                self.sound = !self.sound;
                self.dirty = true
            }
            if u.btn(x, y + 203., 326., 77., 1, "Hauptmenü") {
                self.home()
            }
            if u.btn(x, y + 292., 326., 67., 0, "Bestenliste") || u.press & (1 << 13) != 0 {
                self.page = Scores;
            }
        }
    }
}
