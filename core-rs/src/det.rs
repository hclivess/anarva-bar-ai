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
