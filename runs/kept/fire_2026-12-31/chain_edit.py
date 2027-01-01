# a building is not set where its kind would blow up as a chain
def ed(p,R):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in R: assert s.count(a)==1,(p,s.count(a),a[:70])
    for a,b in R: s=s.replace(a,b)
    open(p,'w',encoding='utf8',newline='').write(s.replace('\n','\r\n') if crlf else s)
ed('core-rs/src/defs.rs',[
("    pub death_damage: f32,\n","    pub death_damage: f32,\n    /// how much of it is kept towards the rim (`Weapon::edge`)\n    pub death_edge: f32,\n"),
("                d.death_aoe = w.aoe;\n","                d.death_aoe = w.aoe;\n                d.death_edge = w.edge;\n")])
ed('core-rs/src/brain/site.rs',[
("    pub walkers: Vec<Walker>,\n    pub walker: i32,\n","    pub walkers: Vec<Walker>,\n    pub walker: i32,\n    /// where the others of its kind stand or are about to (`chains`); none for a kind whose end hurts nobody\n    pub kin: Vec<(f32, f32)>,\n"),
("        SiteGround { lanes, groups, grounds, walkers, walker, lands: Default::default() }","""        // (an ally's are not among them: whose turbines stand beside ours is its own choice)
        let kin: Vec<(f32, f32)> = if d.death_damage > 0.0 {
            let own = self.world.own.values().filter(|o| o.def == def).map(|o| (o.pos.x, o.pos.z));
            own.chain(self.claims.iter().filter(|c| c.0 == def).map(|c| (c.1.x, c.1.z))).collect()
        } else {
            Vec::new()
        };
        SiteGround { lanes, groups, grounds, walkers, walker, kin, lands: Default::default() }"""),
("""        !sg.lanes.iter().any(|l| l.overlaps(&b))
            && g.can_build_at(def, p, 0)""","""        !sg.lanes.iter().any(|l| l.overlaps(&b))
            && !d.chains((p.x, p.z), &sg.kin)
            && g.can_build_at(def, p, 0)"""),
("""        let open = |p: Vec3| !lanes.iter().any(|l| l.overlaps(&body(d, p, 0))) && !self.killed_site(p, half);
""","""        // - and not where the whole block of its kind would go up with the few about it (`Def::chains`)
        let open = |p: Vec3| !lanes.iter().any(|l| l.overlaps(&body(d, p, 0))) && !self.killed_site(p, half) && !d.chains((p.x, p.z), &sg.kin);
"""),
("/// The ground our buildings take (`Brain::own_bodies`): what stands first",'''impl Def {
    /// Whether one more of this kind at `p` beside `kin` makes a block that blows up as a chain: with it and all that touch it gone,
    /// their blasts kill another. What a blast does is the engine's own (`blast`, GameHelper.cpp `DoExplosionDamage`, to the hull).
    /// A Wind Turbine (196 health) takes 79 from one beside it and 67 from a diagonal one: a row two wide loses what is hit, a block
    /// three wide goes whole. Liduric's later blocks are two wide with one turbine's width between (`ours-bar`, `wind_chain.py`).
    /// Owner, 2027-01-01: "you should understand his placement of them (hint: chaining explosion)"
    /// - A kind whose single blast kills its neighbour (an Energy Converter, 660) is left where it was: no shape of it keeps a chain off
    ///   but standing apart, and that ground is the later labs'
    pub fn chains(&self, p: (f32, f32), kin: &[(f32, f32)]) -> bool {
        let (w, h) = ((self.xsize * 8) as f32, (self.zsize * 8) as f32);
        // along: a blast goes straight, over whatever lies between
        let hurt = |a: (f32, f32), b: (f32, f32)| blast(self, (a.0 - b.0).hypot(a.1 - b.1) - self.radius);
        if blast(self, w.min(h) - self.radius) >= self.health {
            return false;
        }
        let (gone, rest): (Vec<_>, Vec<_>) = kin.iter().copied().partition(|k| (k.0 - p.0).abs() <= w && (k.1 - p.1).abs() <= h);
        rest.iter().any(|&r| gone.iter().chain([&p]).map(|&x| hurt(x, r)).sum::<f32>() >= self.health)
    }
}

/// The damage this kind's end does to a hull `d` elmos away: whole at the middle, falling to the rim as the engine has it
fn blast(k: &Def, d: f32) -> f32 {
    let d = d.max(0.0);
    if d >= k.death_aoe { 0.0 } else { k.death_damage * (k.death_aoe - d) / (k.death_aoe - d * k.death_edge) }
}

#[cfg(test)]
mod chain_tests {
    use super::*;

    /// BAR's armwin: a third row on a row of two is refused, the row itself goes on, and the next begins one turbine's width off. A
    /// converter, whose one blast kills its neighbour, is refused nowhere
    #[test]
    fn turbines_stand_two_wide() {
        let wind = Def { xsize: 6, zsize: 6, health: 196.0, radius: 17.0, death_aoe: 90.0, death_damage: 89.0, death_edge: 0.75, ..Default::default() };
        let row: Vec<(f32, f32)> = (0..8).flat_map(|i| [(48.0 * i as f32, 0.0), (48.0 * i as f32, 48.0)]).collect();
        assert!(!wind.chains((384.0, 0.0), &row), "the row goes on");
        assert!(!wind.chains((144.0, 144.0), &row), "the next row, a turbine's width off");
        // the third row fills up to where the block would go
        let mut all = row.clone();
        all.extend((0..8).map(|i| (48.0 * i as f32, 96.0)).filter(|&p| !wind.chains(p, &row)));
        let full: Vec<_> = (0..8).flat_map(|i| (0..3).map(move |j| (48.0 * i as f32, 48.0 * j as f32))).filter(|&p| p != (144.0, 96.0)).collect();
        assert!(wind.chains((144.0, 96.0), &full), "a block three wide");
        let conv = Def { death_damage: 660.0, ..wind.clone() };
        assert!(!conv.chains((144.0, 96.0), &full));
    }
}

/// The ground our buildings take (`Brain::own_bodies`): what stands first'''),
])
