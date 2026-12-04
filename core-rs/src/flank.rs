//! The engine's flanking bonus: a hit's damage times `avg - attackDir . flankDir x dif` (Recoil
//! `CUnit::GetFlankingDamageBonus`, applied in `CUnit::DoDamage` to every hit with a shooter). Each unit carries a
//! flanking direction: it starts at its def's (`flankingBonusDir`) with a mobility of `flankingBonusMobilityAdd x 1000`
//! (`CUnit::PreInit`), so the first hit swings it to face the shooter; each hit spends the mobility and every slow update
//! (`CUnit::SlowUpdate`, 15 frames) adds `flankingBonusMobilityAdd` back. In modes 2 and 3 the shot's direction is taken in
//! the unit's own axes (right, up, front); mode 3 never swings. BAR (modrules `flankingBonus`): mode 1 on every unit, 1x
//! from the side the unit faces up to 2x from behind it. Checked against the engine's code by `tools/parity.py flank`.

/// A def's flanking facts (`UnitDef_FlankingBonus_*`)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlankDef {
    pub mode: i32,
    pub dir: [f32; 3],
    pub min: f32,
    pub max: f32,
    pub add: f32,
}

/// One unit's flanking state
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flank {
    pub dir: [f32; 3],
    pub mobility: f32,
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The engine's `math::isqrt` (`fastmath::isqrt2_nosse`): the bit-trick guess and two Newton steps, its own rounding
pub fn isqrt(x: f32) -> f32 {
    let xh = 0.5 * x;
    let mut y = f32::from_bits(0x5f37_5a86u32.wrapping_sub(x.to_bits() >> 1));
    y = y * (1.5 - xh * (y * y));
    y * (1.5 - xh * (y * y))
}

/// `float3::SafeNormalize` (the engine's `Normalize` too): unchanged when too short to divide by (`nrm_eps`, 1e-12 on the
/// squared length)
pub fn normalize(v: [f32; 3]) -> [f32; 3] {
    let sql = dot(v, v);
    if sql > 1e-12 {
        let k = isqrt(sql);
        [v[0] * k, v[1] * k, v[2] * k]
    } else {
        v
    }
}

impl Flank {
    pub fn new(fd: &FlankDef) -> Self {
        Flank { dir: fd.dir, mobility: fd.add * 1000.0 }
    }

    /// One slow update
    pub fn slow(&mut self, fd: &FlankDef) {
        self.mobility += fd.add;
    }

    /// The damage multiplier of a hit from `adir` (the unit vector from the unit to its shooter), swinging the direction
    /// as the engine does. `axes`: the unit's (right, up, front), read in modes 2 and 3 only.
    pub fn hit(&mut self, fd: &FlankDef, adir: [f32; 3], axes: [[f32; 3]; 3]) -> f32 {
        if fd.mode <= 0 {
            return 1.0;
        }
        let avg = (fd.max + fd.min) * 0.5;
        let dif = (fd.max - fd.min) * 0.5;
        let a = if fd.mode == 1 { adir } else { [dot(adir, axes[0]), dot(adir, axes[1]), dot(adir, axes[2])] };
        if fd.mode <= 2 {
            self.dir = normalize([
                self.dir[0] + a[0] * self.mobility,
                self.dir[1] + a[1] * self.mobility,
                self.dir[2] + a[2] * self.mobility,
            ]);
            self.mobility = 0.0;
        }
        avg - dot(a, self.dir) * dif
    }
}
