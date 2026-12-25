//! What our allied Anarvās tell each other, and the metal and energy they send each other.
//!
//! Owner, 2026-12-25: "learn to share t2 lab and share advanced constructors, cooperate". In v1a97 one of our four teams
//! stood at 0-9 metal from 13:00 to 16:00 while the other three held 507-970 each, and 4,638 metal was thrown away.
use super::*;

/// What a team lacks, as its own forecast reads it: the metal and energy a second its jobs miss from `frame` on, what one
/// more of each is worth to it, and the room in its stores. Its allies' AIs run in this process and read it.
#[derive(Clone, Debug, Default)]
pub struct Need {
    ally: i32,
    team: i32,
    frame: i32,
    price: [f32; 2],
    gap: [Vec<f32>; 2],
    room: [f32; 2],
    /// what allies have sent it since
    sent: [f32; 2],
}

thread_local! {
    /// The last need of each of our AIs. The engine calls them all from its simulation thread
    static NEEDS: std::cell::RefCell<Vec<Need>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The needs of one game end with its last AI: the library outlives a game
pub fn forget() {
    NEEDS.with(|n| n.borrow_mut().clear());
}

impl Need {
    /// What it still lacks of `r` at `frame`: the seconds of its forecast yet to come, less what was sent, within its
    /// room. A forecast runs out, so a team that died, or whose shortage has passed, asks for nothing
    fn lacks(&self, r: usize, frame: i32) -> f32 {
        let past = ((frame - self.frame).max(0) as f32 / FPS) as usize;
        let ahead: f32 = self.gap[r].iter().skip(past).sum();
        (ahead.min(self.room[r]) - self.sent[r]).max(0.0)
    }
}

/// The needs of `team`'s allies as numbers, five a team: its number, then price and lack of metal and of energy. A need
/// from a later frame is an earlier game's
pub fn needs(ally: i32, team: i32, frame: i32) -> Vec<f64> {
    NEEDS.with(|n| {
        n.borrow()
            .iter()
            .filter(|x| x.ally == ally && x.team != team && x.frame <= frame)
            .flat_map(|x| {
                [x.team as f32, x.price[0], x.lacks(0, frame), x.price[1], x.lacks(1, frame)].map(|v| v as f64)
            })
            .collect()
    })
}

/// What our jobs never use of a store: the lowest it stands in the whole forecast (`path`), every planned job paid. Where
/// builders stand without a plan (`known` false) the forecast doesn't hold their next job, and only what is `thrown`
/// away is spare: a team saving for a building keeps its metal
pub fn spare(path: &[f32], now: f32, thrown: f32, known: bool) -> f32 {
    let low = if known { path.iter().copied().fold(now, f32::min) } else { 0.0 };
    low.max(thrown).clamp(0.0, now.max(0.0))
}

/// Who gets how much of what we can spare: the ally to whom one more is worth the most, if that is more than it is worth
/// to us. Two teams equally short, or equally full, send nothing
pub fn gift(spare: f32, ours: f32, allies: &[(i32, f32, f32)]) -> Option<(i32, f32)> {
    let (team, _, lack) = allies
        .iter()
        .filter(|a| a.1 > ours && a.2 > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let x = spare.min(*lack).floor();
    (x > 0.0).then_some((*team, x))
}

impl Brain {
    /// Tells our allies what we lack, then sends each of metal and energy that our own jobs never touch to the ally who
    /// gets the most from it. Asked at the end of an economy round, so it is weighed on the plan just made; what was sent
    /// is written off the ally's need at once, so two allies don't fill the same gap. One look a decision round
    /// (`REDECIDE_FRAMES`): the store it changes is read again only then
    pub fn share(&mut self, g: &mut Game) {
        let eco = self.eco(g);
        let span = eco.run_plan.max(1.0) as usize;
        let first = |v: &[f32]| v.iter().take(span).copied().collect::<Vec<f32>>();
        let mine = Need {
            ally: g.ally,
            team: g.team,
            frame: g.frame,
            price: [eco.p_m, eco.p_e],
            gap: [first(&eco.gap_m), first(&eco.gap_e)],
            room: [(eco.m_sto - eco.m_cur).max(0.0), (eco.e_sto - eco.e_cur).max(0.0)],
            sent: [0.0; 2],
        };
        NEEDS.with(|n| {
            let mut n = n.borrow_mut();
            n.retain(|x| (x.ally, x.team) != (g.ally, g.team) && x.frame <= g.frame);
            n.push(mine);
        });
        if self.shared_at.is_some_and(|f| g.frame - f < army::REDECIDE_FRAMES) || eco.spare.iter().all(|&x| x < 1.0) {
            return;
        }
        self.shared_at = Some(g.frame);
        let (ally, team, frame) = (g.ally, g.team, g.frame);
        let seen = crate::tape::shared(g.id, &format!("Anv_allyNeeds {ally}"), || needs(ally, team, frame));
        for (r, (res, ours)) in [(g.res_m, eco.p_m), (g.res_e, eco.p_e)].into_iter().enumerate() {
            let allies: Vec<(i32, f32, f32)> = seen
                .as_chunks::<5>()
                .0
                .iter()
                .map(|c| (c[0] as i32, c[1 + 2 * r] as f32, c[2 + 2 * r] as f32))
                .collect();
            let Some((to, x)) = gift(eco.spare[r], ours, &allies) else { continue };
            if !g.send_resource(res, x, to) {
                continue;
            }
            NEEDS.with(|n| {
                for a in n.borrow_mut().iter_mut().filter(|a| a.team == to) {
                    a.sent[r] += x;
                }
            });
            let at = allies.iter().find(|a| a.0 == to).copied().unwrap_or_default();
            g.log(&format!(
                "[ANV-TEAM] f={} send {}={x:.0} to={to} price={:.2} ours={ours:.2} lack={:.0} spare={:.0}",
                g.frame, ["m", "e"][r], at.1, at.2, eco.spare[r]
            ));
        }
    }
}

#[cfg(test)]
mod team_tests {
    use super::*;

    // v1a97, 14:00: one team at 0 metal, its jobs short; the others hold 888, 862 and 650 that nothing of theirs uses
    #[test]
    fn a_full_store_goes_to_the_ally_who_is_short() {
        let s = spare(&[888.0, 880.0, 900.0], 888.0, 0.0, true);
        assert_eq!(s, 880.0);
        assert_eq!(gift(s, 1.0, &[(1, 1.0, 0.0), (2, 6.0, 300.0), (3, 2.0, 500.0)]), Some((2, 300.0)));
    }

    // the opposite cases: metal saved for a job of the plan, or for a next job the forecast doesn't hold; an ally no
    // worse off than we are
    #[test]
    fn a_team_keeps_what_its_own_jobs_need() {
        assert_eq!(spare(&[900.0, 400.0, 0.0, 200.0], 900.0, 0.0, true), 0.0);
        assert_eq!(spare(&[900.0, 910.0], 900.0, 0.0, false), 0.0);
        assert_eq!(spare(&[900.0, 900.0], 900.0, 60.0, false), 60.0, "what is thrown away is no one's");
        assert_eq!(gift(500.0, 3.0, &[(2, 3.0, 300.0)]), None);
    }

    // a need is met once, and ends with the seconds it was forecast for (a team that died asks for nothing)
    #[test]
    fn a_need_is_met_once_and_runs_out() {
        let mut n = Need { gap: [vec![10.0; 20], vec![]], room: [1000.0, 0.0], ..Default::default() };
        assert_eq!(n.lacks(0, 0), 200.0);
        assert_eq!(n.lacks(0, 300), 100.0);
        n.sent[0] = 150.0;
        assert_eq!(n.lacks(0, 0), 50.0);
        assert_eq!(n.lacks(0, 30 * 60), 0.0);
    }
}
