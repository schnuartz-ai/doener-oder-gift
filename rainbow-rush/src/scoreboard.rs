use super::*;
use crate::prizes::Prize;
pub const RECORDS: usize = WORLDS * MAX_PLAYERS;

#[derive(Clone, Copy, Default)]
pub struct Record {
    pub points: u32,
    pub ticks: u32,
}
impl Game {
    fn record_index(&self) -> usize {
        self.stage * MAX_PLAYERS + self.course.size - 1
    }
    pub(super) fn remember_record(&mut self) {
        let key = self.record_index();
        let best = self.records[key];
        let ticks = (self.finish_time * 500.).round().max(1.) as u32;
        let points = self.players[..self.course.size]
            .iter()
            .map(|p| self.course.points(p))
            .sum();
        if best.ticks == 0 || points > best.points || (points == best.points && ticks < best.ticks)
        {
            self.record_broken = true;
            self.records[key] = Record { points, ticks };
        }
    }
    pub(super) fn sample_scores(&mut self) {
        for i in 0..self.course.size {
            let points = self.course.points(&self.players[i]);
            let line = &mut self.history[i];
            if line.last().is_some_and(|&(_, v)| v > points) {
                line.clear();
            }
            if line.last().map_or(0, |p| p.1) != points {
                line.push((self.times[i], points));
            }
        }
    }
    pub fn ranking(&self) -> [usize; MAX_PLAYERS] {
        let mut order = std::array::from_fn(|i| i);
        order[..self.course.size].sort_by_key(|&i| {
            (
                std::cmp::Reverse(self.course.points(&self.players[i])),
                (self.times[i] * 500.).round() as u32,
                i,
            )
        });
        order
    }
    fn chart(&self, u: &mut Ui, x: f32, y: f32, w: f32) {
        let count = self.course.size;
        let hi = (0..count)
            .map(|i| self.course.points(&self.players[i]))
            .max()
            .unwrap_or(0)
            .max(10);
        let last = self.times[..count]
            .iter()
            .copied()
            .fold(0., f32::max)
            .max(1.);
        let left = x - w / 2. + 18.;
        let full = w - 36.;
        let bottom = y + 24.;
        u.text(x, y - 38., w - 18., 18., WHITE, "Punkte im Zeitverlauf");
        for j in 0..=2 {
            u.rect(left, bottom - j as f32 * 24., full, 1.6, rgba(0x7565a8));
        }
        for i in (0..count).rev() {
            let color = rgba(TEAM_COLORS[i]);
            let mut px = left;
            let mut py = bottom;
            for &(t, points) in &self.history[i] {
                let xx = left + full * (t / last).clamp(0., 1.);
                let yy = bottom - 48. * points as f32 / hi as f32;
                u.rect(px, py - 1.6, (xx - px).max(0.) + 2., 3.2, color);
                u.rect(xx - 1.6, yy, 3.2, (py - yy).max(0.) + 1., color);
                px = xx;
                py = yy;
            }
            let end = left + self.times[i] / last * full;
            u.rect(px, py - 1.6, (end - px).max(0.) + 2., 3.2, color);
            u.rect(end - 3., py - 3., 6., 6., color);
        }
        u.text(left + 15., bottom + 14., 45., 15., WHITE, "0 s");
        u.text(
            left + full - 36.,
            bottom + 14.,
            78.,
            15.,
            WHITE,
            &format!("{:.1} s", last),
        );
    }
    pub(super) fn board(&self, u: &mut Ui, done: bool) {
        let x = u.w / 2.;
        let y = u.h / 2.;
        let width = (u.w - 26.).min(646.);
        let small = width < 500.;
        let count = self.course.size;
        let total: u32 = self.players[..count]
            .iter()
            .map(|p| self.course.points(p))
            .sum();
        let title = if done {
            if self.page == Page::Won {
                "Alle Welten geschafft!"
            } else {
                "Welt geschafft!"
            }
        } else {
            "Bestenliste"
        };
        u.panel(x, y - 272., width, 64., 0);
        u.text(x, y - 275., width - 32., 36., INK, title);
        // A flat background keeps tall scoreboards crisp instead of stretching
        // the small rounded panel artwork.
        let top = y - 226.;
        let bottom = y + 206.;
        u.rect(x - width / 2., top, width, bottom - top, rgba(0x2a1d5c));
        u.rect(x - width / 2. + 16., top + 2., width - 32., 2., rgba(0x7565a8));
        u.rect(
            x - width / 2. + 16.,
            bottom - 4.,
            width - 32.,
            2.,
            rgba(0x7565a8),
        );
        u.text(
            x,
            y - 202.,
            width - 28.,
            25.,
            GOLD,
            &format!(
                "{}  {} Pkt.   /   {}",
                if count > 1 { "Team" } else { "Solo" },
                total,
                format_time(self.clock)
            ),
        );
        let name = x - width * 0.252;
        let score = x + width * 0.005;
        let time = x + width * 0.213;
        let falls = x + width * 0.402;
        for (xx, txt, span) in [
            (name, "Figur", 0.22),
            (score, "Punkte", 0.145),
            (time, "Zeit", 0.19),
            (falls, "Stürze", 0.13),
        ] {
            u.text(xx, y - 170., width * span, 17., 0xd8d3ff, txt);
        }
        let order = self.ranking();
        for (rank, &i) in order[..count].iter().enumerate() {
            let yy = y - 141. + rank as f32 * 40.;
            let p = &self.players[i];
            let col = TEAM_COLORS[i];
            u.panel(
                x,
                yy,
                width - 28.,
                38.,
                if i == self.active { 2 } else { 4 },
            );
            let ink = if i == self.active { INK } else { WHITE };
            u.text(
                x - width * 0.411,
                yy - 2.,
                28.,
                20.,
                ink,
                &format!("{}.", rank + 1),
            );
            u.rect(x - width * 0.373, yy - 10., 5., 17., rgba(col));
            let label = if count == 1 {
                "Du".to_string()
            } else {
                format!("Nr. {}", i + 1)
            };
            u.name(
                name,
                yy - 2.,
                width * 0.214,
                if small { 17. } else { 21. },
                ink,
                self.peer_of(i),
                &label,
            );
            u.text(
                score,
                yy - 2.,
                width * 0.147,
                22.,
                ink,
                &self.course.points(p).to_string(),
            );
            u.text(
                time,
                yy - 2.,
                width * 0.221,
                20.,
                ink,
                &format_time(self.times[i]),
            );
            u.text(
                falls,
                yy - 2.,
                width * 0.109,
                20.,
                ink,
                &p.deaths.to_string(),
            );
        }
        if count == 1 {
            let p = &self.players[0];
            let qty = |kind| {
                self.course
                    .prizes
                    .iter()
                    .enumerate()
                    .filter(|(i, f)| p.collected & (1u64 << i) != 0 && f.kind == kind)
                    .count()
            };
            for (j, (title, n, rate)) in [
                ("Goldringe", qty(Prize::Ring), 10),
                ("Himmelsringe", qty(Prize::SkyRing), 25),
                ("Äpfel", qty(Prize::Apple), 15),
                ("Trauben", qty(Prize::Grapes), 30),
            ]
            .into_iter()
            .enumerate()
            {
                let xx = x + if j % 2 == 0 { -0.226 } else { 0.226 } * width;
                let yy = y - 93. + (j / 2) as f32 * 38.;
                u.text(
                    xx,
                    yy,
                    width * 0.418,
                    20.,
                    WHITE,
                    &format!("{title}  {n} x {rate}"),
                );
            }
            u.icon(x - 75., y - 8., 29., 11);
            u.text(
                x + 11.,
                y - 9.,
                width * 0.54,
                20.,
                GOLD,
                &format!(
                    "Sterne  {} / {}   x 5",
                    p.stars.count_ones(),
                    self.course.stars.len()
                ),
            );
        }
        let chart_y = if count == 1 { y + 80. } else { y + 104. };
        self.chart(u, x, chart_y, width - 46.);
        let rec = self.records[self.record_index()];
        let text = if rec.ticks != 0 {
            format!(
                "{}   {} Pkt.   /   {}",
                if self.record_broken {
                    "Neuer Rekord!"
                } else {
                    "Rekord"
                },
                rec.points,
                format_time(rec.ticks as f32 / 500.)
            )
        } else if count > 1 {
            "Bei Gleichstand zählt die kürzere Zeit".into()
        } else {
            "Goldring +10    Himmelsring +25".into()
        };
        u.panel(x, y + 178., width, 42., 2);
        u.text(x, y + 176., width - 24., 21., INK, &text);
    }
}
