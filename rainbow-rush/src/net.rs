use crate::world::*;

// Bits 0..3 retain the original session flags. Send the animation phase
// and its age in milliseconds in the unused bits of the same packet.
fn dive_flags(dive: Dive) -> u32 {
    let (phase, age) = match dive {
        Dive::Ready => return 0,
        Dive::Air(t) => (1, t),
        Dive::Slide(t) => (2, t),
    };
    (phase << 4) | (((age.min(2.) * 1000.).round() as u32) << 6)
}

fn remote_dive(flags: u32) -> Dive {
    let age = ((flags >> 6).min(2000) as f32) / 1000.;
    match (flags >> 4) & 3 {
        1 => Dive::Air(age),
        2 => Dive::Slide(age.min(Dive::RECOVERY)),
        _ => Dive::Ready,
    }
}

// A guest controls one runner. Only the host assigns seats, resolves shared
// gates and finishes the round. Never use an Iris peer id as an array index.
const RUNNER: u32 = 0x52553250;
const TEAM: u32 = 0x52553254;
const BODY: usize = 14;
const BAR_AT: usize = 11 + BODY * MAX_PLAYERS;
const SNAP: usize = BAR_AT + 6 + MAX_PLAYERS;
pub const OUT_WORDS: usize = (2 + SNAP) * (MAX_PLAYERS - 1);

fn encode(p: Player, dst: &mut [u32]) {
    dst.copy_from_slice(&[
        p.skin,
        p.x.to_bits(),
        p.y.to_bits(),
        p.d.to_bits(),
        p.angle.to_bits(),
        p.stride.to_bits(),
        (p.grounded as u32)
            | dive_flags(p.dive)
            | ((p.climb as u32) << 1)
            | (((p.stun * 1000.).round() as u32) << 18)
            | ((p.grab_held as u32) << 29),
        p.deaths.min(1_000_000),
        (p.bar as u32) | ((p.grab as u32) << 8) | ((p.carried as u32) << 16),
        p.stars,
        p.collected as u32,
        ((p.flight * 1000.).round() as u32) | (((p.slowed * 1000.).round() as u32) << 16),
        (p.collected >> 32) as u32,
        (p.double * 1000.).round().min(60000.) as u32,
    ]);
}
fn decode(src: &[u32]) -> Option<Player> {
    if src[0] > 1023 || src[1..6].iter().any(|v| !f32::from_bits(*v).is_finite()) {
        return None;
    }
    if src[7] > 1_000_000 {
        return None;
    }
    let state = src[8];
    let bar = (state & 255) as u8;
    let grab = ((state >> 8) & 255) as u8;
    let carried = ((state >> 16) & 255) as u8;
    if bar > 3 || grab as usize > MAX_PLAYERS || carried as usize > MAX_PLAYERS {
        return None;
    }
    let mut p = Player::new(src[0]);
    p.x = f32::from_bits(src[1]).clamp(-12., 12.);
    p.y = f32::from_bits(src[2]).clamp(-6., 9.);
    p.d = f32::from_bits(src[3]).clamp(0., 320.);
    p.angle = f32::from_bits(src[4]).clamp(-3.2, 3.2);
    p.stride = f32::from_bits(src[5]) % 10000.;
    p.grounded = src[6] & 1 != 0;
    p.dive = remote_dive(src[6] & 0x3ffff);
    p.climb = ((src[6] >> 1) & 3).min(2) as u8;
    p.stun = (((src[6] >> 18) & 0x7ff).min(1100) as f32) * 0.001;
    p.grab_held = src[6] & (1 << 29) != 0;
    p.deaths = src[7];
    p.bar = bar;
    p.grab = grab;
    p.carried = carried;
    p.stars = src[9];
    p.collected = src[10] as u64 | ((src[12] as u64) << 32);
    p.flight = ((src[11] & 65535).min(6000) as f32) * 0.001;
    p.slowed = ((src[11] >> 16).min(10000) as f32) * 0.001;
    p.double = (src[13].min(60000) as f32) * 0.001;
    Some(p)
}

#[derive(Clone, Copy, Default)]
struct Peer {
    id: u32,
    age: f32,
    stamp: u32,
    round: u32,
    player: Option<Player>,
}
#[derive(Clone, Copy)]
pub struct Room {
    pub stage: usize,
    pub size: usize,
    pub round: u32,
    pub slot: usize,
    pub clock: f32,
    pub present: u32,
    pub players: [Player; MAX_PLAYERS],
    pub launch: bool,
    pub latch: bool,
    pub open: bool,
    pub done: bool,
    pub ladder: bool,
    pub breaks: [f32; 4],
    pub bar: Option<Bar>,
    pub peers: [u8; MAX_PLAYERS],
    pub times: [f32; MAX_PLAYERS],
    pub keeper_x: f32,
}
#[derive(Default)]
pub struct Session {
    pub role: u32,
    pub peer: u32,
    peers: [Peer; MAX_PLAYERS],
    pub room: Option<Room>,
    pub age: f32,
    timer: f32,
    stamp: u32,
    received: u32,
}
impl Session {
    pub fn new(role: u32) -> Self {
        Self {
            role,
            ..Self::default()
        }
    }
    pub fn seat_ids(&self) -> [u32; MAX_PLAYERS - 1] {
        std::array::from_fn(|i| self.peers[i + 1].id)
    }
    pub fn collect(&self, round: u32, players: &mut [Player]) -> u32 {
        let mut present = 1;
        for (i, p) in players.iter_mut().enumerate().skip(1) {
            let peer = self.peers[i];
            if let Some(other) = peer.player.filter(|_| peer.round == round) {
                *p = other;
                present |= 1 << i;
            }
        }
        present
    }
    fn guest_packet(&mut self, peer: u32, kind: u32, msg: &[u32]) {
        if peer == 0 || peer == 65535 {
            return;
        }
        let seats = &mut self.peers[1..];
        let known = seats.iter().position(|v| v.id == peer);
        if kind == 1 || kind == 2 {
            if let Some(i) = known {
                seats[i] = Peer::default();
            }
            return;
        }
        if kind != 0 || msg.len() != 4 + BODY || msg[0] != RUNNER {
            return;
        }
        let Some(p) = decode(&msg[4..]) else {
            return;
        };
        let Some(i) = known.or_else(|| seats.iter().position(|v| v.id == 0)) else {
            return;
        };
        let seat = &mut seats[i];
        if msg[1] < seat.stamp && seat.age < 1. {
            return;
        }
        if msg[3] == 0 {
            *seat = Peer::default();
        } else {
            *seat = Peer {
                id: peer,
                age: 0.,
                stamp: msg[1],
                round: msg[2],
                player: Some(p),
            };
        }
    }
    fn host_packet(&mut self, kind: u32, msg: &[u32]) {
        if kind == 1 || kind == 2 {
            self.room = None;
            self.received = 0;
            return;
        }
        if kind != 0 || msg.len() != SNAP || msg[0] != TEAM || msg[1] < self.received {
            return;
        }
        let stage = (msg[3] & 255) as usize;
        let size = ((msg[3] >> 8) & 255) as usize;
        let slot = (msg[3] >> 16) as usize;
        let clock = f32::from_bits(msg[4]);
        if stage >= WORLDS
            || !(2..=MAX_PLAYERS).contains(&size)
            || !(1..MAX_PLAYERS).contains(&slot)
            || !clock.is_finite()
            || msg[5] >= (1 << size)
        {
            return;
        }
        let breaks = std::array::from_fn(|i| f32::from_bits(msg[7 + i]));
        if breaks
            .iter()
            .any(|t| !t.is_finite() || *t < 0. || *t > clock + 2.)
        {
            return;
        }
        let mut players = [Player::new(0); MAX_PLAYERS];
        for (dst, src) in players.iter_mut().zip(msg[11..].chunks_exact(BODY)) {
            let Some(p) = decode(src) else {
                return;
            };
            *dst = p;
        }
        let bx = f32::from_bits(msg[BAR_AT]);
        let bd = f32::from_bits(msg[BAR_AT + 1]);
        let by = f32::from_bits(msg[BAR_AT + 2]);
        if [bx, bd, by].iter().any(|v| !v.is_finite()) {
            return;
        }
        let bf = msg[BAR_AT + 3];
        if bf & 0x380 != 0 {
            return;
        }
        let holders = ((bf >> 2) & 31) as u8;
        if holders & !((1 << size) - 1) != 0 {
            return;
        }
        let bar = (bf & 1024 != 0).then_some(Bar {
            spawn_x: 0.,
            spawn_d: 0.,
            x: bx.clamp(-12., 12.),
            d: bd.clamp(0., 320.),
            y: by.clamp(-6., 9.),
            len: 4.2,
            need: 2,
            target_x: 0.,
            target_d: 0.,
            solved: bf & 1 != 0,
            carried: bf & 2 != 0,
            holders,
        });
        let peers = std::array::from_fn(|i| ((msg[BAR_AT + 4] >> (i * 6)) & 63) as u8);
        let keeper_x = f32::from_bits(msg[BAR_AT + 5]);
        let times = std::array::from_fn(|i| f32::from_bits(msg[BAR_AT + 6 + i]));
        if !keeper_x.is_finite()
            || keeper_x.abs() > 2.61
            || times
                .iter()
                .any(|t| !t.is_finite() || *t < 0. || *t > clock + 0.5)
        {
            return;
        }
        self.received = msg[1];
        self.age = 0.;
        let flags = msg[6];
        self.room = (msg[5] & 1 != 0).then_some(Room {
            stage,
            size,
            slot,
            round: msg[2],
            clock: clock.clamp(0., 90000.),
            present: msg[5],
            players,
            launch: flags & 1 != 0,
            latch: flags & 2 != 0,
            open: flags & 4 != 0,
            done: flags & 8 != 0,
            ladder: flags & 16 != 0,
            breaks,
            bar,
            peers,
            times,
            keeper_x,
        });
    }
    pub fn receive(&mut self, words: &[u32], dt: f32) {
        self.age += dt;
        if self.age > 4. {
            self.room = None;
            self.received = 0;
        }
        for peer in &mut self.peers[1..] {
            peer.age += dt;
            if peer.age > 4. {
                *peer = Peer::default();
            }
        }
        let mut at = 0;
        while at + 2 <= words.len() {
            let peer = words[at] & 65535;
            let kind = (words[at] >> 16) & 255;
            let size = (words[at + 1] & 65535) as usize;
            at += 2;
            let end = at + (size + 3) / 4;
            if end > words.len() {
                break;
            }
            if size % 4 == 0 {
                let msg = &words[at..end];
                if self.role == 1 {
                    self.guest_packet(peer, kind, msg);
                }
                if self.role == 2 && peer == 0 {
                    self.host_packet(kind, msg);
                }
            }
            at = end;
        }
    }
    pub fn send(&mut self, out: &mut [u32; OUT_WORDS], dt: f32, room: Room) -> u32 {
        self.timer -= dt;
        if self.role == 0 || self.timer > 0. {
            return 0;
        }
        self.timer = if room.present != 0 { 0.041 } else { 0.25 };
        self.stamp = self.stamp.wrapping_add(1);
        if self.role == 2 {
            // The first packet requests a seat. The echoed round prevents
            // an old position from opening a gate in the next world.
            out[..6].copy_from_slice(&[
                0,
                ((4 + BODY) * 4) as u32,
                RUNNER,
                self.stamp,
                room.round,
                (room.present != 0) as u32,
            ]);
            encode(room.players[room.slot], &mut out[6..6 + BODY]);
            return ((6 + BODY) * 4) as u32;
        }
        let flags = room.launch as u32
            | ((room.latch as u32) << 1)
            | ((room.open as u32) << 2)
            | ((room.done as u32) << 3)
            | ((room.ladder as u32) << 4);
        let mut n = 0;
        for (slot, peer) in self.peers.iter().enumerate().skip(1) {
            if peer.id == 0 {
                continue;
            }
            let frame = &mut out[n..n + 2 + SNAP];
            frame[..9].copy_from_slice(&[
                peer.id,
                (4 * SNAP) as u32,
                TEAM,
                self.stamp,
                room.round,
                (room.stage | (room.size << 8) | (slot << 16)) as u32,
                room.clock.to_bits(),
                room.present,
                flags,
            ]);
            frame[9..13].copy_from_slice(&room.breaks.map(f32::to_bits));
            for (dst, p) in frame[13..BAR_AT + 2]
                .chunks_exact_mut(BODY)
                .zip(room.players)
            {
                encode(p, dst);
            }
            if let Some(b) = room.bar {
                frame[BAR_AT + 2] = b.x.to_bits();
                frame[BAR_AT + 3] = b.d.to_bits();
                frame[BAR_AT + 4] = b.y.to_bits();
                frame[BAR_AT + 5] = (b.solved as u32)
                    | ((b.carried as u32) << 1)
                    | ((b.holders as u32) << 2)
                    | (1 << 10);
            } else {
                frame[BAR_AT + 2..BAR_AT + 6].fill(0);
            }
            frame[BAR_AT + 6] = room
                .peers
                .iter()
                .enumerate()
                .fold(0u32, |acc, (i, p)| acc | ((*p as u32 & 63) << (i * 6)));
            frame[BAR_AT + 7] = room.keeper_x.to_bits();
            frame[BAR_AT + 8..].copy_from_slice(&room.times.map(f32::to_bits));
            n += 2 + SNAP;
        }
        (n * 4) as u32
    }
}
