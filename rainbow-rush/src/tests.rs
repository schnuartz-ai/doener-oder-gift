use super::{game::*, geometry::World, net::*, ui::Ui, world::*};

fn tick(g: &mut Game, keys: u32, press: u32) {
    let mut input = [0; 32];
    input[0] = 1280;
    input[1] = 720;
    input[3] = 4;
    input[4] = keys;
    input[6] = press;
    let mut u = Ui::new(input, [0; 32], vec![], vec![]);
    let mut w = World::default();
    g.frame(&mut u, &mut w, 1. / 60.);
    assert!(
        w.calls.len() < 800 && u.hud.len() < 26000,
        "world {}, at {}, draws {}, hud {}",
        g.stage,
        g.players[g.active].d,
        w.calls.len(),
        u.hud.len()
    );
}

#[test]
fn keyboard_taps_move_once_even_if_released_between_frames() {
    for (key, dx, dd) in [
        (1, 0., 1.),
        (2, -1., 0.),
        (4, 0., -1.),
        (8, 1., 0.),
        (1 << 16, 0., 1.),
        (1 << 18, -1., 0.),
        (1 << 17, 0., -1.),
        (1 << 19, 1., 0.),
    ] {
        let mut g = Game::new();
        g.start(Mode::Solo, 0);
        let start = g.players[0];
        tick(&mut g, 0, key);
        let p = g.players[0];
        assert!((p.x - start.x - dx * 7.6 / 60.).abs() < 0.001, "key {key}");
        assert!((p.d - start.d - dd * 7.6 / 60.).abs() < 0.001, "key {key}");
        tick(&mut g, 0, 0);
        assert_eq!((p.x, p.d), (g.players[0].x, g.players[0].d));
    }
}

#[test]
fn keyboard_can_steer_mid_jump_and_reverse_without_drift() {
    let mut g = Game::new();
    g.start(Mode::Solo, 0);
    let start = g.players[0];
    tick(&mut g, 1, 1 | 2 | 16);
    let a = g.players[0];
    assert!(a.x < start.x && a.d > start.d && a.y > 0.);
    assert!(((a.x - start.x).hypot(a.d - start.d) - 7.6 / 60.).abs() < 0.001);
    tick(&mut g, 1 | 8, 8);
    let b = g.players[0];
    assert!(b.x > a.x && b.d > a.d && b.y > a.y);
    tick(&mut g, 2 | 8 | 1 | 4, 2 | 4);
    assert_eq!((b.x, b.d), (g.players[0].x, g.players[0].d));
    tick(&mut g, 2 | 4, 0);
    assert!(g.players[0].x < b.x && g.players[0].d < b.d);
}

#[test]
fn keyboard_has_priority_over_other_direction_inputs() {
    let mut g = Game::new();
    g.start(Mode::Solo, 0);
    let mut input = [0; 32];
    input[..4].copy_from_slice(&[1280, 720, 1f32.to_bits(), 4]);
    input[4] = 1;
    input[14] = 0.2f32.to_bits();
    input[15] = (-0.3f32).to_bits();
    let mut world = World::default();
    let mut step = |input| {
        let mut ui = Ui::new(input, [0; 32], vec![], vec![]);
        g.frame(&mut ui, &mut world, 0.1);
        (ui.ctrl.x, ui.ctrl.d)
    };
    assert_eq!(step(input), (0., 1.));
    input[4] = 0;
    assert_eq!(step(input), (0.2, -0.3));
    input[6] = 8;
    let (x, d) = step(input);
    assert!(x > 0. && x < 0.5 && d == 0.);
    input[3] = 0;
    assert_eq!(step(input), (0., 0.));
}

// Exercise each required switch through the same game loop as the local HUD.
fn stand(p: &mut Player, pad: Pad) {
    p.x = pad.0;
    p.d = pad.1;
    p.y = 0.;
    p.vy = 0.;
    p.grounded = true;
}
#[test]
fn team_puzzles_require_everyone_on_every_map() {
    for n in 2..=5 {
        for id in 0..WORLDS {
            let mut g = Game::new();
            g.team_size = n;
            g.start(Mode::Local, id);
            for i in 0..n {
                tick(&mut g, 0, 0);
                assert!(!g.launch);
                stand(&mut g.players[i], g.course.start_pad(i));
            }
            tick(&mut g, 0, 0);
            assert!(g.launch && !g.open);
            g.course.ladder = true;
            let gate = g.course.gate;
            for i in 0..n - 1 {
                stand(&mut g.players[i + 1], g.course.switch(i, false));
                tick(&mut g, 0, 0);
                assert_eq!(g.open, i == n - 2);
            }
            // Simulate each runner walking the full crossing, then stepping
            // onto the matching return switch before the holder can leave.
            let mut runner = 0;
            for k in 0..n {
                g.active = runner;
                stand(&mut g.players[runner], Pad(0., gate - 1.));
                for _ in 0..102 {
                    tick(&mut g, 1, 0);
                }
                assert!(g.players[runner].d > gate + 11.);
                if k + 1 < n {
                    assert!(!g.latch);
                    let pad = g.course.switch(k, false);
                    stand(&mut g.players[k + 1], Pad(0., gate - 2.));
                    tick(&mut g, 0, 0);
                    assert!(!g.open && !g.latch);
                    stand(&mut g.players[k + 1], pad);
                    stand(&mut g.players[runner], g.course.switch(k, true));
                    tick(&mut g, 0, 0);
                    assert!(g.open);
                    runner = k + 1;
                }
            }
            tick(&mut g, 0, 0);
            assert!(g.latch);
            for i in 0..n {
                tick(&mut g, 0, 0);
                assert_eq!(g.page, Page::Play);
                let pad = if n == 2 {
                    Pad(0., g.course.end - 3.)
                } else {
                    g.course.podium(i)
                };
                stand(&mut g.players[i], pad);
            }
            if n > 2 {
                g.players.swap(0, 1);
                tick(&mut g, 0, 0);
                assert_eq!(g.page, Page::Play);
                g.players.swap(0, 1);
            }
            tick(&mut g, 0, 0);
            assert!(matches!(g.page, Page::Finish | Page::Won));
        }
    }
}

fn exchange(host: &mut Game, guests: &mut [Game], ids: &[u32]) {
    let mut buffer = [0; OUT_WORDS];
    let mut incoming = vec![];
    for (guest, &id) in guests.iter_mut().zip(ids) {
        let n = guest.net.send(&mut buffer, 0.1, guest.room()) as usize / 4;
        assert_eq!(buffer[0], 0);
        buffer[0] = id;
        incoming.extend_from_slice(&buffer[..n]);
    }
    host.net.receive(&incoming, 0.1);
    tick(host, 0, 0);
    let len = host.net.send(&mut buffer, 0.1, host.room()) as usize / 4;
    let mut pos = 0;
    while pos < len {
        let slot = ids.iter().position(|&id| id == buffer[pos]).unwrap();
        let size = 2 + buffer[pos + 1] as usize / 4;
        buffer[pos] = 0;
        guests[slot].net.receive(&buffer[pos..pos + size], 0.1);
        tick(&mut guests[slot], 0, 0);
        pos += size;
    }
    assert_eq!(pos, len);
}

#[test]
fn five_devices_sync_seats_rejoin_gates_goal_and_next_map() {
    let mut host = Game::new();
    host.net = Session::new(1);
    host.start(Mode::Online, 3);
    let mut guests: Vec<_> = (1..5)
        .map(|i| {
            let mut g = Game::new();
            g.skin = PRESETS[i];
            g.net = Session::new(2);
            g.start(Mode::Online, 0);
            g
        })
        .collect();
    let mut ids = [8, 12, 53, 2];
    for _ in 0..3 {
        exchange(&mut host, &mut guests, &ids);
    }
    for (i, g) in guests.iter().enumerate() {
        assert_eq!(g.present, 31);
        assert_eq!(g.active, i + 1);
        assert_eq!(g.stage, 3);
        for j in 0..5 {
            assert_eq!(g.players[j].skin, PRESETS[j]);
        }
    }
    stand(&mut host.players[0], host.course.start_pad(0));
    for (i, g) in guests.iter_mut().enumerate() {
        stand(&mut g.players[i + 1], host.course.start_pad(i + 1));
    }
    host.net.receive(&[(2 << 16) | ids[2], 0], 0.01);
    tick(&mut host, 0, 0);
    assert_eq!(host.present, 23);
    assert!(!host.launch);
    guests[2].net = Session::new(2);
    guests[2].start(Mode::Online, 0);
    ids[2] = 41;
    exchange(&mut host, &mut guests, &ids);
    assert_eq!(guests[2].active, 3);
    assert!(!host.launch);
    stand(&mut guests[2].players[3], host.course.start_pad(3));
    exchange(&mut host, &mut guests, &ids);
    assert!(host.launch && guests.iter().all(|g| g.launch));
    for (i, g) in guests.iter_mut().enumerate() {
        stand(&mut g.players[i + 1], host.course.switch(i, false));
    }
    exchange(&mut host, &mut guests, &ids);
    assert!(host.open && guests.iter().all(|g| g.open));
    stand(&mut host.players[0], host.course.switch(0, true));
    for (i, g) in guests.iter_mut().enumerate() {
        stand(
            &mut g.players[i + 1],
            if i < 3 {
                host.course.switch(i + 1, true)
            } else {
                Pad(0., host.course.gate + 12.)
            },
        );
    }
    exchange(&mut host, &mut guests, &ids);
    assert!(guests.iter().all(|g| g.latch));
    for (i, g) in guests.iter_mut().enumerate() {
        stand(&mut g.players[i + 1], host.course.podium(i + 1));
    }
    exchange(&mut host, &mut guests, &ids);
    assert!(guests.iter().all(|g| g.page == Page::Play));
    stand(&mut host.players[0], host.course.podium(0));
    exchange(&mut host, &mut guests, &ids);
    assert!(guests.iter().all(|g| g.page == Page::Finish));
    host.start(Mode::Online, 4);
    exchange(&mut host, &mut guests, &ids);
    assert_eq!(host.present, 1);
    exchange(&mut host, &mut guests, &ids);
    assert!(guests.iter().all(|g| g.page == Page::Play
        && g.stage == 4
        && !g.launch
        && !g.open
        && g.present == 31));
}

#[test]
fn five_jungle_players_on_start_and_cliff() {
    let mut g = Game::new();
    g.start(Mode::Local, JUNGLE);
    tick(&mut g, 0, 0);
    for i in 0..5 {
        stand(&mut g.players[i], g.course.start_pad(i));
    }
    tick(&mut g, 0, 0);
    for i in 0..5 {
        g.players[i].d = g.course.cliff - 1.6;
    }
    tick(&mut g, 0, 0);
}

#[test]
fn assigned_numbers_cannot_be_substituted() {
    for id in 0..WORLDS {
        for size in 2..=MAX_PLAYERS {
            let c = Course::for_team(id, size);
            for slot in 0..size {
                let mut players = [Player::new(0); MAX_PLAYERS];
                for owner in 0..size {
                    for (pad, zone) in [(c.start_pad(owner), 0), (c.podium(owner), 1)] {
                        if zone == 1 && size < 3 {
                            continue;
                        }
                        stand(&mut players[slot], pad);
                        let state = c.positions(&players, 1 << slot);
                        assert_eq!(
                            if zone == 0 { state.start } else { state.finish },
                            if slot == owner { 1 << slot } else { 0 }
                        );
                        c.respect_numbers(&mut players[slot], slot, false, false);
                        assert_eq!(pad.holds(&players[slot]), slot == owner);
                    }
                }
                for far in [false, true] {
                    for j in 0..size - 1 {
                        let owner = if far { j } else { j + 1 };
                        let pad = c.switch(j, far);
                        stand(&mut players[slot], pad);
                        let state = c.positions(&players, 1 << slot);
                        assert_eq!(
                            state.near | state.far,
                            if slot == owner { 1 << j } else { 0 }
                        );
                        c.respect_numbers(&mut players[slot], slot, true, false);
                        assert_eq!(pad.holds(&players[slot]), slot == owner);
                    }
                }
            }
        }
    }
}

#[test]
fn stick_keeps_the_same_finger_outside_the_circle_and_during_jump() {
    let mut stick = None;
    for (width, height) in [(390, 844), (844, 390)] {
        let mut input = [0; 32];
        input[..4].copy_from_slice(&[width, height, 1f32.to_bits(), 65536 | 4 | 2]);
        let k = (height as f32 / 720.).min(width as f32 / 461.);
        let s = if width > height { 95. } else { 62. };
        let cx = 1.73 * s * k;
        let cy = height as f32 - s * 1.76 * k;
        let mut touch = [0; 32];
        touch[..4].copy_from_slice(&[1, 65536 + 18, cx.to_bits(), (cy - 0.8 * s * k).to_bits()]);
        let mut u = Ui::new(input, touch, vec![], vec![]);
        u.controls(false, Dive::Ready, &mut stick, 1. / 60., true);
        assert!(u.ctrl.d > 0.95 && !u.ctrl.jump);
        touch[..7].copy_from_slice(&[
            2,
            65536 + 4,
            (width as f32 - s * 1.44 * 0.78 * k).to_bits(),
            (height as f32 - s * 1.44 * 0.91 * k).to_bits(),
            18,
            (cx + 2. * s * k).to_bits(),
            (cy - 3. * s * k).to_bits(),
        ]);
        let mut u = Ui::new(input, touch, vec![], vec![]);
        u.controls(false, Dive::Ready, &mut stick, 1. / 60., true);
        assert!(u.ctrl.d > 0.8 && u.ctrl.x > 0.5 && u.ctrl.jump);
        let mut u = Ui::new(input, [0; 32], vec![], vec![]);
        u.controls(false, Dive::Ready, &mut stick, 1. / 60., true);
        assert!(stick.is_none() && u.ctrl.d == 0.);
    }
}

#[test]
fn vine_holds_and_ladder_waits_for_the_summit_switch() {
    let mut g = Game::new();
    g.team_size = 2;
    g.start(Mode::Local, JUNGLE);
    g.launch = true;
    let cliff = g.course.cliff;
    stand(&mut g.players[1], Pad(1.75, cliff - 1.));
    g.active = 1;
    for _ in 0..20 {
        tick(&mut g, 1, 0);
    }
    assert_eq!(g.players[1].y, 0.);
    g.active = 0;
    stand(&mut g.players[0], Pad(-1.75, cliff - 1.));
    for _ in 0..38 {
        tick(&mut g, 1, 0);
    }
    let y = g.players[0].y;
    assert!(y > 2. && y < HEIGHT);
    for _ in 0..25 {
        tick(&mut g, 0, 0);
    }
    assert_eq!(g.players[0].y, y);
    for _ in 0..12 {
        tick(&mut g, 4, 0);
    }
    assert!(g.players[0].y < y);
    for _ in 0..80 {
        tick(&mut g, 1, 0);
    }
    assert!(g.players[0].grounded && g.players[0].y == HEIGHT && !g.course.ladder);
    stand(&mut g.players[0], Pad(1.75, cliff + 2.6));
    g.players[0].y = HEIGHT;
    tick(&mut g, 0, 0);
    assert!(g.course.ladder);
    g.active = 1;
    for _ in 0..70 {
        tick(&mut g, 1, 0);
    }
    assert_eq!(g.players[1].y, HEIGHT);
    assert_eq!(g.players[1].climb, 0);
    tick(&mut g, 0, 1024);
    assert_eq!(g.players[1].y, HEIGHT);
}

#[test]
fn jungle_belt_launch_and_shared_break_timers() {
    let mut c = Course::new(JUNGLE);
    let mut p = Player::new(0);
    let belt = *c.floors.iter().find(|f| f.kind == Kind::Belt).unwrap();
    p.d = belt.d;
    for i in 0..30 {
        p.advance(&c, true, (i + 1) as f32 / 60., 1. / 60., Control::default());
    }
    assert!(p.d > belt.d + 2.);
    let mut bounce = false;
    for i in 0..60 {
        bounce |= p.advance(
            &c,
            true,
            0.5 + (i + 1) as f32 / 60.,
            1. / 60.,
            Control {
                d: 1.,
                ..Default::default()
            },
        ) == 3;
    }
    assert!(bounce && p.y > 1.5);
    let tile = *c
        .floors
        .iter()
        .find(|f| f.kind == Kind::Fragile(0))
        .unwrap();
    stand(&mut p, Pad(tile.x, tile.d));
    c.update_stations(&[p], 5.);
    assert!(!c.gone(tile.kind, 6.39));
    assert!(c.gone(tile.kind, 6.41));
    assert!(!c.gone(tile.kind, 8.8));
    p.advance(&c, true, 6.55, 0.1, Control::default());
    assert!(!p.grounded && p.y < 0.);
    let mut host = Game::new();
    host.net = Session::new(1);
    host.team_size = 2;
    host.start(Mode::Online, JUNGLE);
    let mut guest = Game::new();
    guest.net = Session::new(2);
    guest.start(Mode::Online, 0);
    host.clock = 5.;
    host.course.ladder = true;
    host.course.breaks = c.breaks;
    exchange(&mut host, std::slice::from_mut(&mut guest), &[13]);
    assert!(guest.course.ladder && guest.course.gone(tile.kind, 6.6));
}

#[test]
fn spinner_throws_and_allows_recovery_without_respawn() {
    let c = Course::new(5);
    let h = c.traps.iter().find(|h| h.kind == Trap::Spinner).unwrap();
    let time = (3. * std::f32::consts::TAU - h.d) / 1.65;
    let mut p = Player::new(0);
    p.x = 1.;
    p.d = h.d;
    assert_eq!(p.advance(&c, true, time, 1. / 120., Control::default()), 10);
    for i in 1..=50 {
        assert_ne!(
            p.advance(
                &c,
                true,
                time + i as f32 / 60.,
                1. / 60.,
                Control::default()
            ),
            1
        );
    }
    assert!(p.grounded && p.d < h.d - 1. && p.flash == 0.);
}

#[test]
fn team_handoff() {
    for id in 0..7 {
        let mut g = Game::new();
        g.team_size = 2;
        g.start(Mode::Local, id);
        for _ in 0..80 {
            tick(&mut g, 1, 0);
        }
        assert!(g.players[0].d < 8. && !g.launch);
        g.players[0].d = 5.8;
        g.players[1].d = 5.8;
        tick(&mut g, 0, 1 << 15);
        assert!(g.launch && g.active == 1);
        let gate = g.course.gate;
        // Closed bridge and closed laser both prevent a solo crossing.
        let mut p = Player::new(0);
        p.d = gate - 0.1;
        for i in 0..130 {
            p.advance(
                &g.course,
                false,
                i as f32 / 60.,
                1. / 60.,
                Control {
                    jump: i == 0,
                    d: 1.,
                    ..Default::default()
                },
            );
            assert!(p.d < gate + 11.);
        }
        g.active = 0;
        stand(&mut g.players[1], g.course.switch(0, false));
        stand(&mut g.players[0], Pad(0., gate - 2.));
        for _ in 0..118 {
            tick(&mut g, 1, 0);
        }
        assert!(g.players[0].d > gate + 12.);
        for _ in 0..14 {
            tick(&mut g, 8, 0);
        }
        assert!(g.course.switch(0, true).holds(&g.players[0]));
        tick(&mut g, 0, 0);
        assert_eq!(g.active, 1);
        for _ in 0..14 {
            tick(&mut g, 8, 0);
        }
        for _ in 0..120 {
            tick(&mut g, 1, 0);
        }
        assert!(g.latch && g.players[1].d > gate + 12.);
        g.players[0].d = g.course.end - 4.;
        tick(&mut g, 0, 0);
        assert_eq!(g.page, Page::Play);
        g.players[1].d = g.course.end - 4.;
        tick(&mut g, 0, 0);
        assert!(matches!(g.page, Page::Finish | Page::Won));
    }
}

#[test]
fn packets_and_reconnect() {
    let mut host = Game::new();
    host.net = Session::new(1);
    host.start(Mode::Online, 3);
    let mut guest = Game::new();
    guest.net = Session::new(2);
    guest.start(Mode::Online, 0);
    let mut bytes = [0; OUT_WORDS];
    let request = guest.net.send(&mut bytes, 0.1, guest.room()) as usize / 4;
    bytes[0] = 45;
    host.net.receive(&bytes[..request], 0.);
    host.players[0].x = 1.6;
    host.launch = true;
    let size = host.net.send(&mut bytes, 0.1, host.room()) as usize / 4;
    assert_eq!(bytes[0], 45);
    bytes[0] = 0;
    for n in 0..size {
        guest.net.receive(&bytes[..n], 0.);
        assert!(guest.net.room.is_none());
    }
    guest.net.receive(&bytes[..size], 0.01);
    let room = guest.net.room.unwrap();
    assert_eq!(room.stage, 3);
    assert_eq!(room.slot, 1);
    assert!(room.launch);
    assert_eq!(room.players[0].x, 1.6);
    guest.net.receive(&[], 4.1);
    assert!(guest.net.room.is_none());
    guest.net.receive(&bytes[..size], 0.1);
    assert!(guest.net.room.is_some());
    guest.net.receive(&[2 << 16, 0], 0.);
    assert!(guest.net.room.is_none());
    bytes[5] = 10000;
    guest.net.receive(&bytes[..size], 0.1);
    assert!(guest.net.room.is_none());
}

#[test]
fn respawn_on_fall_and_push() {
    for id in 0..7 {
        let c = Course::new(id);
        let mut p = Player::new(0);
        let check = c.floors.iter().find(|f| f.kind == Kind::Check).unwrap();
        p.d = check.d;
        p.advance(&c, true, 1., 0.02, Control::default());
        p.x = 6.;
        for _ in 0..9 {
            p.advance(&c, true, 2., 0.1, Control::default());
        }
        assert_eq!(p.d, check.d);
        assert_eq!(p.x, 0.);
        let press = c.traps.iter().find(|h| h.kind == Trap::Press).unwrap();
        p.d = press.d;
        p.x = 3.7 * press.side;
        assert_eq!(p.advance(&c, true, 1., 0.02, Control::default()), 1);
        assert_eq!(p.d, check.d);
    }
}

// A runner uses only normal controls, including landing on moving platforms.
// Vary launch times to allow for rotating obstacles.
fn run(c: &mut Course, start: f32) -> bool {
    let mut p = Player::new(0);
    let mut t = start;
    let mut last = -1.;
    for _ in 0..3200 {
        let mut input = Control {
            d: 1.,
            ..Default::default()
        };
        let mut target = 0.;
        for pair in c.floors.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let edge = a.d + a.l * 0.5;
            if b.kind != Kind::Right
                && b.d - b.l * 0.5 > edge + 0.3
                && a.kind != Kind::Spring
                && p.d >= edge - 1.42
                && p.d < edge + 0.1
                && p.grounded
            {
                input.jump = true;
            }
        }
        for h in &c.traps {
            let ahead = h.d - p.d;
            if h.kind == Trap::Wall && (-1.35..6.3).contains(&ahead) {
                target = -2.54 * h.side;
            }
            if h.kind == Trap::Press && (2.6..3.0).contains(&ahead) && p.grounded {
                input.jump = true
            }
            if matches!(h.kind, Trap::Spinner | Trap::SlowRay | Trap::Keeper)
                && (2.6..3.0).contains(&ahead)
                && p.grounded
            {
                input.jump = true
            }
        }
        if c.id == JUNGLE && p.d < c.cliff {
            target = -1.75;
        }
        c.update_stations(&[p], t);
        input.x = (target - p.x).clamp(-1., 1.);
        input.normalize();
        t += 1. / 60.;
        if p.advance(c, true, t, 1. / 60., input) == 1 {
            return false;
        }
        if c.near_exit(&p) {
            return true;
        }
        if p.d == last && input.x.abs() < 0.05 && p.climb == 0 {
            return false;
        }
        last = p.d;
    }
    false
}
#[test]
fn every_world_is_runnable() {
    let mut length = 0.;
    for id in 0..WORLDS {
        let c = Course::new(id);
        length += c.end;
        assert!(
            (0..100).any(|i| run(&mut Course::new(id), i as f32 * 0.23)),
            "world {}",
            id + 1
        );
    }
    println!("Total course length {length:.1} m");
    assert!(length > 1000.);
}
#[test]
fn iris_overlay_keeps_pause_accessible() {
    let mut g = Game::new();
    g.net.role = 1;
    g.start(Mode::Online, 0);
    let mut input = [0; 32];
    input[..4].copy_from_slice(&[1280, 720, 1f32.to_bits(), 4]);
    input[10] = 1071f32.to_bits();
    input[11] = 48f32.to_bits();
    input[13] = 257;
    let mut ui = Ui::new(input, [0; 32], vec![], vec![]);
    g.frame(&mut ui, &mut World::default(), 0.016);
    assert_eq!(g.page, Page::Pause);
}

#[test]
fn spinner_follows_both_ends_through_a_full_turn() {
    let c = Course::new(5);
    let h = c.traps.iter().find(|h| h.kind == Trap::Spinner).unwrap();
    for i in 0..360 {
        let angle = (i as f32).to_radians();
        let time = (angle + 3. * std::f32::consts::TAU - h.d) / 1.65;
        let rod = h.rod(time);
        for side in [-1., 1.] {
            // A point on the visible arm, transformed exactly as in the draw call.
            let tip = rod.rotation.at(side * 3.6, 0., 0.).0;
            let (x, d) = (tip[12], -tip[14]);
            assert!(rod.hits(x, d, 0.), "miss at {i}°");
            assert!(!rod.hits(x, d, 0.8), "jump blocked at {i}°");
            assert!(!rod.hits(-d, x, 0.), "false hit beside rod at {i}°");
            assert!(!rod.hits(x * 1.1, d * 1.1, 0.), "hit beyond end at {i}°");
            let mut runner = Player::new(0);
            runner.x = x;
            runner.d = h.d + d;
            assert_eq!(
                runner.advance(&c, true, time, 1. / 120., Control::default()),
                10
            );
        }
    }
    // At 45° the old, mirrored hitbox punished exactly the opposite diagonal.
    let t = (std::f32::consts::FRAC_PI_4 + 3. * std::f32::consts::TAU - h.d) / 1.65;
    assert!(h.rod(t).hits(2., -2., 0.));
    assert!(!h.rod(t).hits(2., 2., 0.));
}

#[test]
fn rear_view_is_momentary_and_preserves_motion() {
    let mut g = Game::new();
    g.start(Mode::Solo, 0);
    let mut world = World::default();
    let mut input = [0; 32];
    input[..4].copy_from_slice(&[1280, 720, 1f32.to_bits(), 4]);
    let heading = g.players[0].angle;
    for rear in [false, true, true, false] {
        let d = g.players[0].d;
        input[4] = 1 | ((rear as u32) << 11);
        let mut ui = Ui::new(input, [0; 32], vec![], vec![]);
        world.calls.clear();
        g.frame(&mut ui, &mut world, 1. / 60.);
        assert_eq!(world.rear_view, rear);
        assert_eq!(f32::from_bits(world.scene[18]) < 0., rear);
        assert_eq!(f32::from_bits(world.scene[0]) < 0., rear);
        assert!(g.players[0].d > d);
        assert_eq!(g.players[0].angle, heading);
    }
}

#[test]
fn shift_launches_once_and_recovers_on_the_belly() {
    let mut g = Game::new();
    g.start(Mode::Solo, 0);
    let shift = 1 << 5;
    tick(&mut g, shift, shift);
    assert!(matches!(g.players[0].dive, Dive::Air(_)));
    for _ in 0..10 {
        tick(&mut g, shift, 0);
    }
    let flying = g.players[0];
    assert!(flying.d > 5. && flying.dive.pose() == 1. && flying.y > 0.4);
    for _ in 0..18 {
        tick(&mut g, shift, 0);
    }
    let sliding = g.players[0];
    assert!(sliding.grounded && matches!(sliding.dive, Dive::Slide(_)));
    for _ in 0..50 {
        tick(&mut g, shift, 0);
    }
    let p = g.players[0];
    assert!(p.grounded && p.dive == Dive::Ready && p.d > sliding.d);
    assert!((8.8..9.12).contains(&p.d));
    tick(&mut g, 8 | shift, shift);
    assert!(g.players[0].x > 0.2 && (g.players[0].d - p.d).abs() < 0.01);
    tick(&mut g, 0, 1024);
    assert_eq!(g.players[0].dive, Dive::Ready);
}

#[test]
fn jump_dive_reaches_first_island_once_at_any_frame_rate() {
    let c = Course::new(0);
    for hz in [10, 30, 60, 120, 144] {
        let dt = 1. / hz as f32;
        let simulate = |at: i32, spam: bool| {
            let mut p = Player::new(0);
            for i in 0..(hz * 13 / 10) {
                let event = p.advance(
                    &c,
                    true,
                    (i + 1) as f32 * dt,
                    dt,
                    Control {
                        jump: i == 0,
                        dive: i == at || (spam && i > at && !p.grounded),
                        d: if i <= at { 1. } else { 0. },
                        ..Default::default()
                    },
                );
                if event == 1 {
                    return None;
                }
            }
            Some(p)
        };
        assert!(simulate(999, false).is_none());
        let p = simulate(hz * 4 / 10, false).unwrap();
        let spam = simulate(hz * 4 / 10, true).unwrap();
        assert!(p.grounded && p.dive == Dive::Ready && c.floors[1].contains(p.x, p.d, 0.));
        assert_eq!(p.d, spam.d);
        println!(
            "{hz} Hz: jump + dive reaches {:.2} m including slide",
            p.d - 3.
        );
    }
}

#[test]
fn dive_cannot_skip_team_gate_or_pass_through_a_wall() {
    for id in [0, 1] {
        let c = Course::new(id);
        // Jump even at the last instant of edge grace, then dive at any
        // point during the arc. A closed gate must stay impassable.
        for delay in 0..106 {
            let mut p = Player::new(0);
            p.d = c.gate + 0.11;
            for i in 0..185 {
                let event = p.advance(
                    &c,
                    false,
                    (i + 1) as f32 / 120.,
                    1. / 120.,
                    Control {
                        d: 1.,
                        jump: i == 12,
                        dive: i == 12 + delay,
                        ..Default::default()
                    },
                );
                assert!(
                    !(p.grounded && p.d > c.gate + 10.),
                    "stage {id}, delay {delay}"
                );
                if event == 1 {
                    break;
                }
            }
        }
        let wall = c.traps.iter().find(|h| h.kind == Trap::Wall).unwrap();
        let mut p = Player::new(0);
        p.d = wall.d - 2.;
        for i in 0..10 {
            p.advance(
                &c,
                true,
                (i + 1) as f32 * 0.1,
                0.1,
                Control {
                    dive: i == 0,
                    ..Default::default()
                },
            );
            assert!(p.d < wall.d - 0.88);
        }
    }
}

#[test]
fn online_dive_shares_pose_and_preserves_existing_flags() {
    let mut host = Game::new();
    host.net = Session::new(1);
    host.start(Mode::Online, 4);
    let mut guest = Game::new();
    guest.net = Session::new(2);
    guest.start(Mode::Online, 0);
    let mut out = [0; OUT_WORDS];
    let n = guest.net.send(&mut out, 0.1, guest.room()) as usize / 4;
    out[0] = 9;
    host.net.receive(&out[..n], 0.);
    host.launch = true;
    for dive in [Dive::Air(0.083), Dive::Slide(0.161), Dive::Ready] {
        host.players[0].dive = dive;
        host.players[0].grounded = !matches!(dive, Dive::Air(_));
        let size = host.net.send(&mut out, 0.1, host.room()) as usize / 4;
        out[0] = 0;
        guest.net.receive(&out[..size], 0.1);
        let room = guest.net.room.unwrap();
        assert_eq!(room.players[0].dive, dive);
        assert_eq!(room.players[0].grounded, host.players[0].grounded);
        assert!(room.launch && !room.done);
    }
}

#[test]
fn touch_combo_works_with_one_thumb_on_the_arrows() {
    let mut g = Game::new();
    g.start(Mode::Solo, 0);
    let mut w = World::default();
    let mut input = [0; 32];
    input[..4].copy_from_slice(&[390, 844, 1f32.to_bits(), 65536 | 4 | 2]);
    for frame in 0..85 {
        let mut touch = [0; 32];
        if frame <= 24 {
            touch[0] = 1;
            touch[1..4].copy_from_slice(&[0, 90f32.to_bits(), 705f32.to_bits()]);
            if frame == 0 || frame == 24 {
                let (x, y): (f32, f32) = if frame == 0 {
                    (331., 775.)
                } else {
                    (253., 714.)
                };
                touch[0] = 2;
                touch[4..7].copy_from_slice(&[65537, x.to_bits(), y.to_bits()]);
            }
        }
        let mut ui = Ui::new(input, touch, vec![], vec![]);
        w.calls.clear();
        g.frame(&mut ui, &mut w, 1. / 60.);
        assert!(!w.rear_view);
        if frame == 24 {
            assert!(matches!(g.players[0].dive, Dive::Air(_)));
            assert!(!ui.ctrl.jump);
        }
    }
    let p = g.players[0];
    assert!(p.grounded && p.dive == Dive::Ready && p.stars & 1 == 1);
    assert!(g.course.floors[1].contains(p.x, p.d, 0.));
}

#[test]
fn spring_resets_dive_and_low_dive_still_hits_a_spinner() {
    let c = Course::new(2);
    let spring = c.floors.iter().find(|f| f.kind == Kind::Spring).unwrap();
    let mut p = Player::new(0);
    p.d = spring.d - 4.5;
    for i in 0..5 {
        p.advance(
            &c,
            true,
            (i + 1) as f32 * 0.1,
            0.1,
            Control {
                dive: i == 0,
                ..Default::default()
            },
        );
    }
    assert!(p.vy > 11. && p.dive == Dive::Ready);
    let c = Course::new(5);
    let h = c.traps.iter().find(|h| h.kind == Trap::Spinner).unwrap();
    p = Player::new(0);
    p.d = h.d - 3.;
    for i in 0..4 {
        let event = p.advance(
            &c,
            true,
            (i + 1) as f32 * 0.1,
            0.1,
            Control {
                dive: i == 0,
                ..Default::default()
            },
        );
        if event == 10 {
            assert!(p.vy > 5. && p.d > h.d - 3.1 && p.flash == 0.);
            assert_eq!(p.dive, Dive::Ready);
            return;
        }
    }
    panic!("dive slipped through the spinner");
}

#[test]
fn finish_time_is_shown_with_two_millisecond_steps() {
    assert_eq!(format_time(0.), "0:00.000");
    assert_eq!(format_time(1.234), "0:01.234");
    assert_eq!(format_time(1.235), "0:01.236");
    assert_eq!(format_time(61.001), "1:01.002");
    assert_eq!(format_time(0.001), "0:00.002");
}

#[test]
fn two_players_carry_the_bar_into_the_socket() {
    let mut c = Course::for_team(1, 2);
    let b = c.bar.unwrap();
    assert_eq!(b.need, 2);
    assert!(!b.solved && !c.bar_open());
    let mut players = [Player::new(0); MAX_PLAYERS];
    stand(&mut players[0], Pad(b.x - b.len * 0.5, b.d));
    stand(&mut players[1], Pad(b.x + b.len * 0.5, b.d));
    players[0].grab_held = true;
    assert!(!c.update_bars(&mut players[..2], 3, 1));
    assert_eq!(players[0].bar, 1);
    players[0].grab_held = false;
    players[1].grab_held = true;
    assert!(!c.update_bars(&mut players[..2], 3, 2));
    assert_eq!(players[1].bar, 2);
    assert!(c.bar.unwrap().carried);
    let mut solved = false;
    for _ in 0..80 {
        for i in 0..2 {
            players[i].d += 0.1;
            players[i].x += (b.target_x - players[i].x).clamp(-0.1, 0.1);
        }
        if c.update_bars(&mut players[..2], 3, 0) {
            solved = true;
            break;
        }
    }
    assert!(solved && c.bar.unwrap().solved && c.bar_open());
    assert_eq!(players[0].bar, 0);
    assert_eq!(players[1].bar, 0);
    assert!(Course::new(1).bar_open());
    // The tutorial bar only needs one runner.
    let single = Course::for_team(0, 2).bar.unwrap();
    assert_eq!(single.need, 1);
}

#[test]
fn grab_carries_a_teammate_and_deaths_are_counted() {
    let mut ps = [Player::new(0); MAX_PLAYERS];
    ps[0].x = 0.;
    ps[0].d = 10.;
    ps[1].x = 1.;
    ps[1].d = 10.;
    ps[0].grab_held = true;
    update_grabs(&mut ps[..2], 3);
    assert_eq!(ps[0].grab, 2);
    assert_eq!(ps[1].carried, 1);
    assert_eq!(ps[1].x, ps[0].x);
    assert!((ps[1].y - ps[0].y - 1.95).abs() < 0.01);
    ps[0].x = 2.;
    ps[0].grab_held = false;
    update_grabs(&mut ps[..2], 3);
    assert_eq!(ps[0].grab, 0);
    assert_eq!(ps[1].carried, 0);
    assert_eq!(ps[1].x, ps[0].x);
    assert_eq!(ps[1].y, ps[0].y);
    let c = Course::new(0);
    let mut p = Player::new(0);
    p.y = -5.;
    p.advance(&c, true, 1., 0.02, Control::default());
    assert_eq!(p.deaths, 1);
}

#[test]
fn hud_names_embed_peer_tokens_when_the_host_supports_them() {
    let mut input = [0; 32];
    input[..4].copy_from_slice(&[1280, 720, 1f32.to_bits(), 4 | 64]);
    let mut u = Ui::new(input, [0; 32], vec![], vec![]);
    u.name(100., 100., 200., 24., 0x25164e, Some(7), "Spieler 2");
    assert_eq!(u.names, b"\x1e7:Spieler 2\x1f");
    assert_eq!(u.hud[0] & 0xffff, 3);
    assert_eq!(u.hud[6], u.names.len() as u32);
    // Without the host flag the custom fallback text is used instead.
    input[3] = 4;
    let mut u = Ui::new(input, [0; 32], vec![], vec![]);
    u.name(100., 100., 200., 24., 0x25164e, Some(7), "Spieler 2");
    assert!(u.names.is_empty());
    assert_eq!(u.hud[0] & 0xffff, 2);
}

#[test]
fn local_game_lifts_the_bar_and_carries_a_teammate() {
    let mut g = Game::new();
    g.team_size = 2;
    g.start(Mode::Local, 1);
    g.launch = true;
    let b = g.course.bar.unwrap();
    stand(&mut g.players[0], Pad(b.x - b.len * 0.5, b.d));
    stand(&mut g.players[1], Pad(b.x + b.len * 0.5, b.d));
    tick(&mut g, 1 << 9, 1 << 9);
    assert_eq!(g.players[0].bar, 1);
    tick(&mut g, 1 << 15, 1 << 15);
    assert_eq!(g.active, 1);
    tick(&mut g, 1 << 9, 1 << 9);
    assert_eq!(g.players[1].bar, 2);
    assert!(g.course.bar.unwrap().carried);
    for _ in 0..20 {
        tick(&mut g, 1, 0);
    }
    assert!(g.course.bar.unwrap().d > b.d);

    let mut g = Game::new();
    g.team_size = 2;
    g.start(Mode::Local, 0);
    g.launch = true;
    stand(&mut g.players[0], Pad(0., 3.));
    stand(&mut g.players[1], Pad(1., 3.));
    tick(&mut g, 1 << 9, 1 << 9);
    assert_eq!(g.players[0].grab, 2);
    assert_eq!(g.players[1].carried, 1);
    assert!((g.players[1].y - g.players[0].y - 1.95).abs() < 0.05);
    tick(&mut g, 1, 0);
    assert_eq!(g.players[1].x, g.players[0].x);
}

#[test]
fn new_worlds_bring_wind_boulders_pendulums_and_triple_bars() {
    for id in [8, 9, 10, 11] {
        let c = Course::new(id);
        assert!(c.end > 150., "world {}", id + 1);
        assert!(c.prizes.len() <= 64 && c.prizes.len() > 12);
        assert!(c.floors.iter().any(|f| f.kind == Kind::Boost));
    }
    assert!(Course::new(8).traps.iter().any(|h| h.kind == Trap::Wind));
    assert!(Course::new(9).traps.iter().any(|h| h.kind == Trap::Boulder));
    assert!(Course::new(10).traps.iter().any(|h| h.kind == Trap::Pendulum));
    let heavy = Course::for_team(11, 4).bar.unwrap();
    assert_eq!(heavy.need, 3);
    assert_eq!(Course::for_team(11, 2).bar.unwrap().need, 2);
}

#[test]
fn three_players_carry_the_heavy_bar_into_the_socket() {
    let mut c = Course::for_team(11, 4);
    let b = c.bar.unwrap();
    assert_eq!(b.need, 3);
    let mut ps = [Player::new(0); MAX_PLAYERS];
    for side in 1..=3u8 {
        stand(&mut ps[(side - 1) as usize], Pad(b.x + b.grip_offset(side), b.d));
        ps[(side - 1) as usize].grab_held = true;
    }
    for i in 0..3 {
        let rising = 1 << i;
        c.update_bars(&mut ps[..4], 0b1111, rising);
        ps[i].grab_held = false;
    }
    assert!(c.bar.unwrap().carried);
    assert_eq!(c.bar.unwrap().holders.count_ones(), 3);
    let mut solved = false;
    for _ in 0..80 {
        for i in 0..3 {
            ps[i].d += 0.1;
            ps[i].x += (b.target_x - ps[i].x).clamp(-0.1, 0.1);
        }
        if c.update_bars(&mut ps[..4], 0b1111, 0) {
            solved = true;
            break;
        }
    }
    assert!(solved && c.bar.unwrap().solved && c.bar_open());
}

#[test]
fn boost_floor_pushes_forward_and_wind_moves_sideways() {
    let c = Course::new(8);
    let boost = *c.floors.iter().find(|f| f.kind == Kind::Boost).unwrap();
    let mut p = Player::new(0);
    stand(&mut p, Pad(boost.x, boost.d));
    let start = p.d;
    p.advance(&c, true, 0.5, 0.5, Control::default());
    assert!(p.d > start + 2., "boost moved {} m", p.d - start);
    let h = *c.traps.iter().find(|h| h.kind == Trap::Wind).unwrap();
    let mut w = Player::new(0);
    stand(&mut w, Pad(0., h.d));
    let t = (std::f32::consts::FRAC_PI_2 - h.d) / 1.25;
    w.advance(&c, true, t, 0.05, Control::default());
    assert!(w.x.abs() > 0.01);
}

#[test]
fn boulder_and_pendulum_knock_back_without_counting_a_death() {
    let c = Course::new(9);
    let h = *c.traps.iter().find(|h| h.kind == Trap::Boulder).unwrap();
    let t = (-h.d * 0.53 - h.side * 1.1) / 1.55;
    let mut p = Player::new(0);
    stand(&mut p, Pad(0., h.d));
    let ev = p.advance(&c, true, t, 0.02, Control::default());
    assert_eq!(ev, 10);
    assert_eq!(p.deaths, 0);
    let c = Course::new(10);
    let h = *c.traps.iter().find(|h| h.kind == Trap::Pendulum).unwrap();
    let t = (-h.d * 0.41 - h.side * 0.9) / 1.85;
    let mut p = Player::new(0);
    stand(&mut p, Pad(0., h.d));
    let ev = p.advance(&c, true, t, 0.02, Control::default());
    assert_eq!(ev, 10);
    assert_eq!(p.deaths, 0);
}

#[test]
fn double_jump_only_works_with_a_feather() {
    let c = Course::new(0);
    let feather = *c
        .prizes
        .iter()
        .find(|p| p.kind == crate::prizes::Prize::Feather)
        .unwrap();
    let mut p = Player::new(0);
    p.grounded = false;
    p.grace = 0.;
    p.air_jump = true;
    p.double = 0.;
    p.vy = -2.;
    p.y = 3.;
    p.buffer = 0.14;
    p.advance(&c, true, 0.1, 0.016, Control::default());
    assert!(p.vy < 0., "air jump worked without a feather");
    let mut p = Player::new(0);
    p.x = feather.x;
    p.d = feather.d;
    p.y = feather.y - 1.;
    p.collect(&c, 0.);
    assert!((p.double - crate::prizes::DOUBLE).abs() < 0.01);
    p.grounded = false;
    p.grace = 0.;
    p.air_jump = true;
    p.vy = -2.;
    p.y = 3.;
    p.buffer = 0.14;
    p.advance(&c, true, 0.1, 0.016, Control::default());
    assert!(p.vy > 5., "air jump did not trigger with feather");
}

#[test]
fn little_monsters_patrol_and_knock_back_without_killing() {
    let c = Course::new(0);
    let h = *c.traps.iter().find(|h| h.kind == Trap::Monster).unwrap();
    let t = (-h.d * 0.7 - h.side * 1.4) / 1.9;
    let mut p = Player::new(0);
    stand(&mut p, Pad(0., h.d));
    let ev = p.advance(&c, true, t, 0.02, Control::default());
    assert_eq!(ev, 10);
    assert_eq!(p.deaths, 0);
    let _ = h.monster_dir(t);
    assert!(h.monster_x(t + 0.4).abs() > 0.2);
}
