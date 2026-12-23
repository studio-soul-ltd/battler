//! Players with their own number of active positions (`PlayerOptions::active_positions`): a Multi
//! Battle of two players against one who has two Mons out.

use battler::{
    BattleType,
    CoreBattleEngineSpeedSortTieResolution,
    PublicCoreBattle,
    Request,
    TeamData,
};
use battler_test_utils::{
    TestBattleBuilder,
    static_local_data_store,
};

fn team(members: &[(&str, u8, &str)]) -> TeamData {
    let members = members
        .iter()
        .map(|(species, level, a_move)| {
            serde_json::json!({
                "name": species,
                "species": species,
                "ability": "No Ability",
                "moves": [a_move],
                "nature": "Hardy",
                "level": level,
            })
        })
        .collect::<Vec<_>>();
    serde_json::from_value(serde_json::json!({ "members": members })).unwrap()
}

fn builder(battle_type: BattleType, active_positions: usize) -> TestBattleBuilder {
    TestBattleBuilder::new()
        .with_battle_type(battle_type)
        .with_seed(0)
        .with_team_validation(false)
        .with_pass_allowed(true)
        .with_controlled_rng(true)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("foe", "Foe")
        .with_active_positions("foe", active_positions)
}

/// Two players, one Mon out each, against `foe` with two Mons out.
fn two_against_one(
    player_1: TeamData,
    player_2: TeamData,
    foe: TeamData,
) -> PublicCoreBattle<'static> {
    let mut battle = builder(BattleType::Multi, 2)
        .add_player_to_side_1("player-2", "Player 2")
        .with_team("player-1", player_1)
        .with_team("player-2", player_2)
        .with_team("foe", foe)
        .build(static_local_data_store())
        .unwrap();
    battle.start().unwrap();
    battle
}

fn choose(battle: &mut PublicCoreBattle<'static>, player: &str, choice: &str) {
    assert_matches::assert_matches!(battle.set_player_choice(player, choice), Ok(()), "{choice}");
}

/// How many Mons the player chooses for this turn.
fn active(battle: &PublicCoreBattle<'static>, player: &str) -> usize {
    match battle.request_for_player(player).unwrap() {
        Some(Request::Turn(request)) => request.active.len(),
        _ => 0,
    }
}

fn needs_switch(battle: &PublicCoreBattle<'static>, player: &str) -> Vec<usize> {
    match battle.request_for_player(player).unwrap() {
        Some(Request::Switch(request)) => request.needs_switch,
        _ => Vec::new(),
    }
}

/// The new log's lines with this title, sorted (who is faster isn't what these tests are about).
fn new_lines(battle: &mut PublicCoreBattle<'static>, title: &str) -> Vec<String> {
    let mut lines = battle
        .new_log_entries()
        .filter(|line| line.starts_with(title))
        .map(|line| line.to_string())
        .collect::<Vec<_>>();
    lines.sort();
    lines.dedup();
    lines
}

#[test]
fn a_lone_player_has_both_positions_of_its_side() {
    let mut battle = two_against_one(
        team(&[("Bulbasaur", 50, "Tackle")]),
        team(&[("Charmander", 50, "Tackle")]),
        team(&[("Pikachu", 50, "Tackle"), ("Snorlax", 50, "Tackle")]),
    );
    assert_eq!(active(&battle, "player-1"), 1);
    assert_eq!(active(&battle, "player-2"), 1);
    assert_eq!(active(&battle, "foe"), 2);
    new_lines(&mut battle, "");

    // Everyone reaches both positions of the other side.
    choose(&mut battle, "player-1", "move 0,2");
    choose(&mut battle, "player-2", "move 0,1");
    choose(&mut battle, "foe", "move 0,2;move 0,1");
    pretty_assertions::assert_eq!(
        new_lines(&mut battle, "move|"),
        [
            "move|mon:Bulbasaur,player-1,1|name:Tackle|target:Snorlax,foe,2",
            "move|mon:Charmander,player-2,2|name:Tackle|target:Pikachu,foe,1",
            "move|mon:Pikachu,foe,1|name:Tackle|target:Charmander,player-2,2",
            "move|mon:Snorlax,foe,2|name:Tackle|target:Bulbasaur,player-1,1",
        ]
    );
}

#[test]
fn a_spread_move_hits_both_foes_or_everyone_else() {
    let mut battle = two_against_one(
        team(&[("Bulbasaur", 50, "Earthquake")]),
        team(&[("Charmander", 50, "Growl")]),
        team(&[("Pikachu", 50, "Growl"), ("Snorlax", 50, "Rock Slide")]),
    );
    new_lines(&mut battle, "");
    choose(&mut battle, "player-1", "move 0");
    choose(&mut battle, "player-2", "move 0");
    choose(&mut battle, "foe", "move 0;move 0");
    pretty_assertions::assert_eq!(
        new_lines(&mut battle, "move|"),
        [
            "move|mon:Bulbasaur,player-1,1|name:Earthquake|spread:Charmander,player-2,2;Pikachu,foe,1;Snorlax,foe,2",
            "move|mon:Charmander,player-2,2|name:Growl|spread:Pikachu,foe,1;Snorlax,foe,2",
            "move|mon:Pikachu,foe,1|name:Growl|spread:Bulbasaur,player-1,1;Charmander,player-2,2",
            "move|mon:Snorlax,foe,2|name:Rock Slide|spread:Bulbasaur,player-1,1;Charmander,player-2,2",
        ]
    );
}

#[test]
fn each_player_fills_its_own_positions() {
    let mut battle = two_against_one(
        team(&[("Mewtwo", 100, "Psychic"), ("Bulbasaur", 5, "Growl")]),
        team(&[("Mew", 100, "Psychic"), ("Charmander", 5, "Growl")]),
        team(&[
            ("Pikachu", 5, "Growl"),
            ("Pidgey", 5, "Growl"),
            ("Rattata", 5, "Growl"),
        ]),
    );
    choose(&mut battle, "player-1", "move 0,1");
    choose(&mut battle, "player-2", "move 0,2");
    choose(&mut battle, "foe", "move 0;move 0");

    // Both of the lone player's Mons fainted: one is left for its two positions.
    assert_eq!(needs_switch(&battle, "foe"), [0, 1]);
    assert_eq!(needs_switch(&battle, "player-1"), [0; 0]);
    choose(&mut battle, "foe", "switch 2;pass");
    assert_eq!(active(&battle, "foe"), 1);

    choose(&mut battle, "player-1", "move 0,1");
    choose(&mut battle, "player-2", "move 0,1");
    choose(&mut battle, "foe", "move 0");
    assert!(battle.ended());
}

#[test]
fn only_a_multi_battle_takes_own_active_positions() {
    let error = |battle_type, active_positions| {
        builder(battle_type, active_positions)
            .build(static_local_data_store())
            .err()
            .map(|err| format!("{err:#}"))
            .unwrap_or_default()
    };
    assert!(error(BattleType::Doubles, 2).contains("in a multi battle"));
    assert!(error(BattleType::Multi, 0).contains("no active positions"));
    assert_eq!(error(BattleType::Multi, 2), "");
}
