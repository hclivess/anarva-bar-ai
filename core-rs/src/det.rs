//! Hash maps that visit their entries in the same order in every run.
//!
//! The standard `HashMap` seeds its hasher at random per process, so a walk over one visits entries in a different
//! order each run: sums of floats over it round differently and ties go to a different entry. The same tape replayed
//! twice gave different picks (rs267 team 1 decide: 318 log lines differed between two runs of one binary), and the
//! same game could differ on two machines. These use the same hash (SipHash) with fixed keys: no decision depends on
//! chance.

pub type Hasher = std::hash::BuildHasherDefault<std::collections::hash_map::DefaultHasher>;
pub type HashMap<K, V> = std::collections::HashMap<K, V, Hasher>;
pub type HashSet<K> = std::collections::HashSet<K, Hasher>;

/// A map hashed by multiply-and-rotate over the key's words (the Fx hash rustc uses): fixed, so as deterministic as
/// `HashMap`, and several times cheaper than SipHash on small integer keys. Only for maps that no decision walks in
/// order (a lookup, a `retain` that filters by value): the walk cache is asked about a million times a game minute,
/// nearly all answered from it (vfy280 replayed, 0:00-1:00: `travel=803/1207474`, SipHash and a timer on every hit)
#[derive(Default, Clone, Copy)]
pub struct FxHasher(u64);

impl std::hash::Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64);
    }
    fn write_i32(&mut self, i: i32) {
        self.write_u64(i as u32 as u64);
    }
    fn write_u64(&mut self, i: u64) {
        // the constant of the Fx hash (rustc_hash): a fixed odd multiplier, part of the hash's definition
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

pub type FxMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<FxHasher>>;
