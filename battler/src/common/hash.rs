//! Hash maps and sets with a fixed hasher (Foresight's fork of battler).
//!
//! hashbrown's default hasher is seeded at random for every map, so two maps given the same
//! entries in the same order can iterate in different orders. Battle code iterates some maps
//! (side conditions, volatile statuses, …) to decide what happens first, so with random seeds
//! the same battle seed and the same choices could play out differently (for example, which of
//! Tailwind and Reflect ends first on the same turn), and a copy of a battle could drift from
//! the original once either made a new map. With one fixed hasher everywhere, a battle is a pure
//! function of its seed and its choices, and [`CoreBattle::try_clone`][`crate::battle::CoreBattle::try_clone`]
//! is exact.
//!
//! These are hashbrown's own types with the hasher fixed: build them with `default()`,
//! `with_capacity_and_hasher(n, FixedState::default())` or `collect()` (`new()` and
//! `with_capacity()` only exist for hashbrown's random hasher).

pub use foldhash::fast::FixedState;
pub use hashbrown::hash_map::Entry;

/// A [`hashbrown::HashMap`] with the fixed hasher.
pub type HashMap<K, V> = hashbrown::HashMap<K, V, FixedState>;

/// A [`hashbrown::HashSet`] with the fixed hasher.
pub type HashSet<T> = hashbrown::HashSet<T, FixedState>;
