mod font;
mod game;
mod geometry;
mod models;
mod net;
mod prizes;
mod ui;
mod world;
use game::*;
use geometry::*;
use ui::*;

const SAVE_WORDS: usize = 5 + 2 * RECORDS;
const SAVE_BYTES: u32 = (SAVE_WORDS * 4) as u32;

// Stable buffers for the single-threaded Iris wasm-v1 host. All sizes in
// the ABI header are bytes, except draw and audio counts.
#[repr(C, align(8))]
struct App {
    head: [u32; 32],
    input: [u32; 32],
    touch: [u32; 32],
    sound: [u32; 5],
    save: [u32; SAVE_WORDS],
    inbox: [u32; 8192],
    out: [u32; net::OUT_WORDS],
    hud: Vec<u32>,
    names: Vec<u8>,
    meshes: Vec<Mesh>,
    ops: Vec<[u32; 7]>,
    scene: World,
    game: Game,
    uploaded: bool,
    touch_lock: f32,
}
static mut APP: Option<Box<App>> = None;
fn app() -> &'static mut App {
    unsafe { (&mut *(&raw mut APP)).as_deref_mut().unwrap() }
}
#[no_mangle]
pub extern "C" fn init(_seed: i32, _role: i32) -> u32 {
    let meshes = Mesh::all();
    let ops = meshes
        .iter()
        .enumerate()
        .map(|(i, m)| m.upload(i as u32 + 1))
        .collect();
    let mut a = Box::new(App {
        head: [0; 32],
        input: [0; 32],
        touch: [0; 32],
        sound: [0; 5],
        save: [0; SAVE_WORDS],
        inbox: [0; 8192],
        out: [0; net::OUT_WORDS],
        hud: Vec::with_capacity(15000),
        names: Vec::with_capacity(4096),
        meshes,
        ops,
        scene: World::default(),
        game: Game::new(),
        uploaded: false,
        touch_lock: 0.,
    });
    let h = &mut a.head;
    h[0] = 0x5741534d;
    h[1] = 1;
    h[2] = a.input.as_ptr() as u32;
    h[3] = a.scene.scene.as_ptr() as u32;
    h[4] = a.ops.as_ptr() as u32;
    h[12] = a.sound.as_ptr() as u32;
    h[14] = a.inbox.as_ptr() as u32;
    h[15] = (a.inbox.len() * 4) as u32;
    h[17] = a.out.as_ptr() as u32;
    h[18] = (a.out.len() * 4) as u32;
    h[20] = a.save.as_ptr() as u32;
    h[21] = SAVE_BYTES;
    h[31] = a.touch.as_ptr() as u32;
    let address = h.as_ptr() as u32;
    unsafe { APP = Some(a) };
    address
}
#[no_mangle]
pub extern "C" fn step(ms: f32) -> u32 {
    let a = app();
    let dt = ms.clamp(0., 100.) / 1000.;
    // Touch browsers can emit a synthetic mouse press on release as well.
    let mut input = a.input;
    a.touch_lock = (a.touch_lock - dt).max(0.);
    if input[3] & 65536 != 0 && a.touch[0] != 0 {
        a.touch_lock = 0.46;
    }
    if a.touch_lock > 0. {
        input[13] = 0;
    }
    let mut u = Ui::new(
        input,
        a.touch,
        std::mem::take(&mut a.hud),
        std::mem::take(&mut a.names),
    );
    let g = &mut a.game;
    let role = a.input[16];
    if role != g.net.role {
        g.net = net::Session::new(role);
        if role == 2 && !g.ready() {
            g.page = Page::Pick;
            g.mode = Mode::Online;
        }
    }
    g.net.peer = a.input[17];
    g.net
        .receive(&a.inbox[..(a.head[16] as usize / 4).min(a.inbox.len())], dt);
    a.scene.calls.clear();
    g.frame(&mut u, &mut a.scene, dt);
    let room = g.room();
    a.head[19] = g.net.send(&mut a.out, dt, room);
    let mut flags = u.extra;
    if g.sound && u.beep != 0 {
        let (kind, hz, duration): (u32, f32, f32) = match u.beep {
            1 => (2, 158., 221.),
            2 => (5, 503., 108.),
            3 => (5, 655., 210.),
            4 => (5, 874., 242.),
            5 => (5, 1110., 136.),
            7 => (5, 783., 620.),
            8 => (4, 1250., 245.),
            9 => (2, 112., 83.),
            10 => (4, 420., 260.),
            11 => (5, 1350., 410.),
            12 => (2, 185., 310.),
            _ => (1, 650., 65.),
        };
        a.sound = [
            kind,
            hz.to_bits(),
            duration.to_bits(),
            0.135f32.to_bits(),
            0,
        ];
        a.head[13] = 1;
    }
    if g.dirty {
        flags |= 4;
        g.dirty = false;
    }
    a.hud = u.hud;
    a.names = u.names;
    if u.flags & 256 == 0 {
        if !a.uploaded {
            a.head[5] = a.ops.len() as u32 * 28;
            a.uploaded = true;
        }
        a.head[8] = a.scene.calls.as_ptr() as u32;
        a.head[9] = a.scene.calls.len() as u32;
        a.head[10] = a.hud.as_ptr() as u32;
        a.head[11] = a.hud.len() as u32 * 4;
        flags |= 1;
    }
    flags
}
#[no_mangle]
pub extern "C" fn write_save() -> u32 {
    let a = app();
    let g = &a.game;
    a.save[..5].copy_from_slice(&[0x525231, g.skin, g.custom, g.completed, g.sound as u32]);
    for (dst, rec) in a.save[5..].chunks_exact_mut(2).zip(g.records) {
        dst.copy_from_slice(&[rec.points, rec.ticks]);
    }
    SAVE_BYTES
}
#[no_mangle]
pub extern "C" fn load_save(len: u32) -> u32 {
    let a = app();
    let s = a.save;
    if (len != 20 && len != SAVE_BYTES)
        || s[0] != 0x525231
        || s[1] > 1023
        || s[2] > 1023
        || s[3] >= (1 << world::WORLDS)
        || s[4] > 1
    {
        return 0;
    }
    if a.input[3] & 8 == 0 {
        let g = &mut a.game;
        g.skin = s[1];
        g.custom = s[2];
        g.completed = s[3];
        g.sound = s[4] == 1;
        g.records.fill(Record::default());
        if len == SAVE_BYTES {
            for (dst, pair) in g.records.iter_mut().zip(s[5..].chunks_exact(2)) {
                if pair[0] <= 6000 && pair[1] > 0 && pair[1] <= 45_000_000 {
                    *dst = Record {
                        points: pair[0],
                        ticks: pair[1],
                    };
                }
            }
        }
    }
    1
}
#[cfg(test)]
mod tests;
