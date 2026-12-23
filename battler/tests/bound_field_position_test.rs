//! Mons bound to one field position (`MonData::field_position`): one player holds the teams of two
//! people who battle side by side.

use anyhow::Result;
use battler::{
    BattleType,
    CoreBattleEngineSpeedSortTieResolution,
    PublicCoreBattle,
    Request,
    TeamData,
    WrapResultError,
};
use battler_test_utils::{
    TestBattleBuilder,
    static_local_data_store,
};

fn team(members: &[(&str, u8, &str, Option<usize>)]) -> Result<TeamData> {
    let members = members
        .iter()
        .map(|(species, level, a_move, field_position)| {
            serde_json::json!({
                "name": species,
                "species": species,
                "ability": "No Ability",
                "moves": [a_move],
                "nature": "Hardy",
                "level": level,
                "field_position": field_position,
            })
        })
        .collect::<Vec<_>>();
    serde_json::from_value(serde_json::json!({ "members": members })).wrap_error()
}

fn make_battle(ours: TeamData, foes: TeamData) -> Result<PublicCoreBattle<'static>> {
    let mut battle = TestBattleBuilder::new()
        .with_battle_type(BattleType::Doubles)
        .with_seed(0)
        .with_team_validation(false)
        .with_pass_allowed(true)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("player-2", "Player 2")
        .with_team("player-1", ours)
        .with_team("player-2", foes)
        .build(static_local_data_store())?;
    battle.start()?;
    Ok(battle)
}

fn foes(a_move: &str) -> TeamData {
    team(&[
        ("Snorlax", 100, a_move, None),
        ("Pikachu", 5, "Growl", None),
    ])
    .unwrap()
}

fn choose(battle: &mut PublicCoreBattle<'static>, player: &str, choice: &str) {
    assert_matches::assert_matches!(battle.set_player_choice(player, choice), Ok(()), "{choice}");
}

fn needs_switch(battle: &mut PublicCoreBattle<'static>) -> Option<Vec<usize>> {
    match battle.request_for_player("player-1").unwrap() {
        Some(Request::Switch(request)) => Some(request.needs_switch),
        _ => None,
    }
}

#[test]
fn position_stays_empty_when_its_own_mons_are_gone() {
    // Position 1 has one Mon of its own; the bench is position 0's.
    let ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "Growl", Some(1)),
        ("Squirtle", 5, "Growl", Some(0)),
    ])
    .unwrap();
    let mut battle = make_battle(ours, foes("Tackle")).unwrap();

    choose(&mut battle, "player-1", "pass;pass");
    choose(&mut battle, "player-2", "move 0,2;pass");
    assert_eq!(needs_switch(&mut battle), None);
    assert_matches::assert_matches!(
        battle.request_for_player("player-1"),
        Ok(Some(Request::Turn(request))) => assert_eq!(request.active.len(), 1)
    );

    // Position 0 still gets its own.
    choose(&mut battle, "player-1", "pass");
    choose(&mut battle, "player-2", "move 0,1;pass");
    assert_eq!(needs_switch(&mut battle), Some(vec![0]));
    choose(&mut battle, "player-1", "switch 2");

    // The battle goes on until both teams are gone.
    assert!(!battle.ended());
    choose(&mut battle, "player-1", "pass");
    choose(&mut battle, "player-2", "move 0,1;pass");
    assert!(battle.ended());
}

#[test]
fn each_position_is_filled_by_its_own_mons() {
    let ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "Growl", Some(1)),
        ("Squirtle", 5, "Growl", Some(0)),
        ("Chikorita", 5, "Growl", Some(1)),
    ])
    .unwrap();
    let mut battle = make_battle(ours, foes("Earthquake")).unwrap();
    choose(&mut battle, "player-1", "pass;pass");
    choose(&mut battle, "player-2", "move 0;pass");
    assert_eq!(needs_switch(&mut battle), Some(vec![0, 1]));
    assert_matches::assert_matches!(
        battle.set_player_choice("player-1", "switch 3;switch 2"),
        Err(err) => assert_eq!(format!("{err:#}"), "invalid choice 0: cannot switch: Chikorita cannot battle in that position")
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("player-1", "switch 2;pass"),
        Err(err) => assert_eq!(format!("{err:#}"), "invalid choice 1: cannot pass: you must select a mon to replace Charmander")
    );
    choose(&mut battle, "player-1", "randomall");
    let active = battle.player_data("player-1").unwrap().mons;
    assert_eq!(active[2].player_active_position, Some(0));
    assert_eq!(active[3].player_active_position, Some(1));
}

#[test]
fn leads_take_their_own_positions() {
    // Position 0's first Mon can't battle: its next one leads, not position 1's.
    let mut ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "Growl", Some(1)),
        ("Squirtle", 5, "Growl", Some(0)),
    ])
    .unwrap();
    ours.members[0].persistent_battle_data.hp = Some(0);
    let mut battle = make_battle(ours, foes("Tackle")).unwrap();
    let mons = battle.player_data("player-1").unwrap().mons;
    assert_eq!(mons[2].player_active_position, Some(0));
    assert_eq!(mons[1].player_active_position, Some(1));
}

#[test]
fn moves_that_switch_find_nobody_for_a_position_without_a_bench() {
    // Position 1's only Mon uses U-turn and is the target of Roar: position 0's bench never comes.
    let ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "U-turn", Some(1)),
        ("Squirtle", 5, "Growl", Some(0)),
    ])
    .unwrap();
    let mut battle = make_battle(ours, foes("Roar")).unwrap();
    choose(&mut battle, "player-1", "pass;move 0,2");
    choose(&mut battle, "player-2", "move 0,2;pass");
    assert_eq!(needs_switch(&mut battle), None);
    let mons = battle.player_data("player-1").unwrap().mons;
    assert_eq!(mons[1].player_active_position, Some(1));
}
