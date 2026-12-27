//! Base stats of a Mon's own (`MonData::base_stats`) in place of its species'.

use battler::{
    BattleType,
    CoreBattleEngineSpeedSortTieResolution,
    PartialStatTable,
    PublicCoreBattle,
    Stat,
    TeamData,
    WrapResultError,
};
use battler_test_utils::{
    TestBattleBuilder,
    static_local_data_store,
};

/// One Mon at level 100 with no EVs or IVs: a stat is twice its base stat + 5, HP twice + 110.
fn team(species: &str, moves: &[&str], base_stats: Option<serde_json::Value>) -> TeamData {
    serde_json::from_value(serde_json::json!({ "members": [{
        "name": species,
        "species": species,
        "ability": "No Ability",
        "moves": moves,
        "nature": "Hardy",
        "level": 100,
        "base_stats": base_stats,
    }]}))
    .wrap_error()
    .unwrap()
}

fn make_battle(ours: TeamData, foes: TeamData) -> PublicCoreBattle<'static> {
    let mut battle = TestBattleBuilder::new()
        .with_battle_type(BattleType::Singles)
        .with_seed(0)
        .with_team_validation(false)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("player-2", "Player 2")
        .with_team("player-1", ours)
        .with_team("player-2", foes)
        .build(static_local_data_store())
        .unwrap();
    battle.start().unwrap();
    battle
}

fn stats(battle: &mut PublicCoreBattle<'static>, player: &str) -> (u16, PartialStatTable) {
    let mon = battle.player_data(player).unwrap().mons.remove(0);
    (mon.max_hp, mon.stats)
}

/// Charmander has 39 52 43 60 50 65.
fn own() -> serde_json::Value {
    serde_json::json!({ "hp": 200, "atk": 60, "def": 61, "spa": 62, "spd": 63, "spe": 64 })
}

#[test]
fn stats_come_from_them_and_hp_from_the_species() {
    let mut battle = make_battle(
        team("Charmander", &["Splash"], Some(own())),
        team("Charmander", &["Splash"], None),
    );
    let (hp, ours) = stats(&mut battle, "player-1");
    let (their_hp, theirs) = stats(&mut battle, "player-2");
    assert_eq!((hp, their_hp), (188, 188));
    let of = |table: &PartialStatTable| {
        [Stat::Atk, Stat::Def, Stat::SpAtk, Stat::SpDef, Stat::Spe].map(|stat| table[&stat])
    };
    assert_eq!(of(&ours), [125, 127, 129, 131, 133]);
    assert_eq!(of(&theirs), [109, 91, 125, 105, 135]);
}

#[test]
fn another_species_has_its_own_and_a_copy_what_it_sees() {
    // it turns into a Snorlax: a Snorlax's stats
    let mut battle = make_battle(
        team("Charmander", &["Transform"], Some(own())),
        team("Snorlax", &["Splash"], None),
    );
    assert_matches::assert_matches!(battle.set_player_choice("player-1", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("player-2", "move 0"), Ok(()));
    let (hp, ours) = stats(&mut battle, "player-1");
    assert_eq!(hp, 188);
    assert_eq!(ours, stats(&mut battle, "player-2").1);

    // one that turns into it has the stats it sees
    let mut battle = make_battle(
        team("Charmander", &["Splash"], Some(own())),
        team("Ditto", &["Transform"], None),
    );
    assert_matches::assert_matches!(battle.set_player_choice("player-1", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("player-2", "move 0"), Ok(()));
    let ours = stats(&mut battle, "player-1").1;
    assert_eq!(ours[&Stat::Atk], 125);
    assert_eq!(ours, stats(&mut battle, "player-2").1);
}
