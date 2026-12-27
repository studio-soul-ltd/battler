use alloc::{
    string::String,
    vec::Vec,
};

use battler_data::{
    Gender,
    Nature,
    StatTable,
    Type,
};
use serde::{
    Deserialize,
    Serialize,
};

/// Pre-battle data for a specific Mon on a team.
///
/// Data here is meant to carry from battle to battle and is cleared when a Mon is healed. In
/// competitive battles, this data would be completely unused.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct MonPersistentBattleData {
    pub hp: Option<u16>,
    #[serde(default)]
    pub move_pp: Vec<u8>,
    pub status: Option<String>,
    /// Counter of a status that counts down, as its effect state's `time` (Sleep: the turns of
    /// trying to move left, the waking one included). Without it a Mon that comes in already
    /// asleep has no counter and never sleeps (`time` undefined); the summary hands it back.
    #[serde(default)]
    pub status_time: Option<u8>,
}

/// Data about a specific Mon on a team.
///
/// Data here is consistent across many battles and should not be modified inside of a battle. For
/// example, if a Mon changes its ability in a battle, the `ability` field here should not be
/// updated.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[cfg_attr(feature = "typescript", ts(export))]
pub struct MonData {
    /// Nickname.
    ///
    /// If not given, the name should be equal to the species name.
    pub name: String,
    /// Species name, including forme if applicable.
    pub species: String,
    /// Ability.
    pub ability: String,
    /// Moves.
    pub moves: Vec<String>,
    /// Held item.
    #[serde(default)]
    pub item: Option<String>,
    #[serde(default)]
    // PP boosts.
    pub pp_boosts: Vec<u8>,
    /// Nature.
    #[serde(default)]
    pub nature: Nature,
    /// The true nature.
    ///
    /// A Mon's nature can be changed for battle, but its true nature is still used for some
    /// inherent properties, like flavor preferences.
    #[serde(default)]
    pub true_nature: Option<Nature>,
    /// Gender.
    #[serde(default)]
    pub gender: Gender,
    /// Effort values, which boost stats.
    #[serde(default)]
    pub evs: StatTable,
    /// Individual values, which boost stats.
    #[serde(default)]
    pub ivs: StatTable,
    /// Level, typically between 1 and 100.
    ///
    /// If unset, the level will be inferred from the experience points.
    #[serde(default)]
    pub level: u8,
    /// Experience points.
    ///
    /// Only applicable for single player battle simulations, where Mons can gain experience.
    #[serde(default)]
    pub experience: u32,
    /// Shiny?
    #[serde(default)]
    pub shiny: bool,
    /// friendship value.
    #[serde(default)]
    pub friendship: u8,
    /// Type of ball the Mon is stored in.
    pub ball: Option<String>,
    /// Hidden power type.
    pub hidden_power_type: Option<Type>,
    /// Different original trainer.
    #[serde(default)]
    pub different_original_trainer: bool,
    /// Dynamax level.
    #[serde(default)]
    pub dynamax_level: u8,
    /// Can Gigantamax.
    #[serde(default)]
    pub gigantamax_factor: bool,
    /// Tera Type.
    pub tera_type: Option<Type>,
    /// Persistent battle data.
    #[serde(default)]
    pub persistent_battle_data: MonPersistentBattleData,
    /// Affixes (Duotone): ids of conditions that stay on the Mon for the whole battle, whether it
    /// is active or not, like a second ability that can't be suppressed, copied or swapped.
    ///
    /// Each entry is `condition_id` or `condition_id:param`; the param (e.g. a type) is put in the
    /// affix's effect state as `param`.
    #[serde(default)]
    pub affixes: Vec<String>,
    /// The only one of its player's field positions this Mon may battle in (Duotone).
    ///
    /// For one player who holds the teams of two people battling side by side: each person's Mons
    /// only ever stand in that person's position, and a position whose own Mons are all gone stays
    /// empty although the other person still has Mons left. If unset, the Mon battles anywhere.
    #[serde(default)]
    pub field_position: Option<usize>,
    /// Base stats of this Mon's own, in place of its species' (Duotone).
    ///
    /// Its stats are worked out from them wherever they are for its own species: at the start, on
    /// a new level, when it switches. In any other species or forme (Transform, a forme change) it
    /// has that species' base stats. The HP in it is ignored: base HP is always the species'.
    #[serde(default)]
    pub base_stats: Option<StatTable>,
}
