//! Moves used against a side or the field while no Mon is left standing on the targeted side.
//!
//! The games never look for a target Mon for such a move, so it works as it always does.

use battler::{
    BattleType,
    CoreBattleEngineSpeedSortTieResolution,
    PublicCoreBattle,
    TeamData,
};
use battler_test_utils::{
    TestBattleBuilder,
    static_local_data_store,
};
use serde_json::{
    Value,
    json,
};

fn mon(species: &str, level: u8, moves: &[&str]) -> Value {
    json!({
        "name": species,
        "species": species,
        "ability": "No Ability",
        "moves": moves,
        "nature": "Hardy",
        "level": level,
    })
}

fn team(members: &[Value]) -> TeamData {
    serde_json::from_value(json!({ "members": members })).unwrap()
}

fn start_battle(
    battle_type: BattleType,
    team_1: &[Value],
    team_2: &[Value],
) -> PublicCoreBattle<'static> {
    let mut battle = TestBattleBuilder::new()
        .with_battle_type(battle_type)
        .with_seed(0)
        .with_team_validation(false)
        .with_pass_allowed(true)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("player-2", "Player 2")
        .with_team("player-1", team(team_1))
        .with_team("player-2", team(team_2))
        .build(static_local_data_store())
        .unwrap();
    battle.start().unwrap();
    battle
}

fn choose(battle: &mut PublicCoreBattle, player_1: &str, player_2: &str) {
    assert_matches::assert_matches!(battle.set_player_choice("player-1", player_1), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("player-2", player_2), Ok(()));
}

fn all_logs(battle: &PublicCoreBattle) -> Vec<String> {
    battle.full_log().map(str::to_owned).collect()
}

/// The position of the first log at or after `from` that starts with `prefix`.
#[track_caller]
fn find_log(logs: &[String], from: usize, prefix: &str) -> usize {
    logs.iter()
        .skip(from)
        .position(|log| log.starts_with(prefix))
        .map(|position| from + position)
        .unwrap_or_else(|| panic!("no log {prefix:?} after {from} in {logs:#?}"))
}

#[track_caller]
fn assert_no_log(logs: &[String], prefix: &str) {
    assert!(
        !logs.iter().any(|log| log.starts_with(prefix)),
        "unexpected log {prefix:?} in {logs:#?}"
    );
}

/// Garchomp's Swift (it never misses) takes out everybody on the other side, then the slower
/// Roggenrola moves.
fn doubles_after_swift(roggenrola_move: &str) -> PublicCoreBattle<'static> {
    let mut battle = start_battle(
        BattleType::Doubles,
        &[
            mon("Garchomp", 100, &["Swift"]),
            mon("Roggenrola", 20, &[roggenrola_move]),
        ],
        &[
            mon("Joltik", 5, &["Leech Life"]),
            mon("Joltik", 5, &["Leech Life"]),
            mon("Snorlax", 50, &["Splash"]),
            mon("Snorlax", 50, &["Splash"]),
        ],
    );
    choose(&mut battle, "move 0;move 0", "pass;pass");
    battle
}

#[test]
fn hazards_work_after_all_foes_fainted_in_doubles() {
    for (hazard, hurt) in [
        ("Stealth Rock", "damage|mon:Snorlax,player-2,1"),
        ("Spikes", "damage|mon:Snorlax,player-2,1"),
        ("Toxic Spikes", "status|mon:Snorlax,player-2,1"),
    ] {
        let mut battle = doubles_after_swift(hazard);
        assert_matches::assert_matches!(
            battle.set_player_choice("player-2", "switch 2;switch 3"),
            Ok(())
        );

        let logs = all_logs(&battle);
        let first_faint = find_log(&logs, 0, "faint|mon:Joltik");
        let last_faint = find_log(&logs, first_faint + 1, "faint|mon:Joltik");
        let used = find_log(
            &logs,
            last_faint,
            &format!("move|mon:Roggenrola,player-1,2|name:{hazard}"),
        );
        let started = find_log(&logs, used, &format!("sidestart|side:1|move:{hazard}"));
        // The Mons that replace the fainted ones meet the hazard.
        find_log(&logs, started, hurt);
        assert_no_log(&logs, "fail");
    }
}

#[test]
fn hazards_work_after_the_foe_fainted_by_its_own_move_in_singles() {
    for (hazard, hurt) in [
        ("Stealth Rock", "damage|mon:Snorlax,player-2,1"),
        ("Spikes", "damage|mon:Snorlax,player-2,1"),
        ("Toxic Spikes", "status|mon:Snorlax,player-2,1"),
        ("Sticky Web", "unboost|mon:Snorlax,player-2,1|stat:spe"),
    ] {
        let mut battle = start_battle(
            BattleType::Singles,
            &[mon("Roggenrola", 20, &[hazard])],
            &[
                mon("Gengar", 50, &["Memento"]),
                mon("Snorlax", 50, &["Splash"]),
            ],
        );
        choose(&mut battle, "move 0", "move 0");
        assert_matches::assert_matches!(battle.set_player_choice("player-2", "switch 1"), Ok(()));

        let logs = all_logs(&battle);
        let fainted = find_log(&logs, 0, "faint|mon:Gengar");
        let started = find_log(&logs, fainted, &format!("sidestart|side:1|move:{hazard}"));
        find_log(&logs, started, hurt);
        assert_no_log(&logs, "fail");
    }
}

#[test]
fn hazard_that_is_already_there_still_fails_without_target() {
    let mut battle = start_battle(
        BattleType::Singles,
        &[mon("Roggenrola", 20, &["Stealth Rock"])],
        &[
            mon("Gengar", 50, &["Memento"]),
            mon("Snorlax", 50, &["Splash"]),
        ],
    );
    choose(&mut battle, "move 0", "pass");
    choose(&mut battle, "move 0", "move 0");

    let logs = all_logs(&battle);
    let fainted = find_log(&logs, 0, "faint|mon:Gengar");
    find_log(&logs, fainted, "fail|mon:Roggenrola,player-1,1");
}

#[test]
fn field_moves_work_after_all_foes_fainted() {
    for (field_move, started) in [
        ("Rain Dance", "weather|weather:Rain"),
        ("Trick Room", "fieldstart|move:Trick Room"),
        ("Grassy Terrain", "fieldstart|move:Grassy Terrain"),
    ] {
        let battle = doubles_after_swift(field_move);
        let logs = all_logs(&battle);
        let used = find_log(&logs, 0, "move|mon:Roggenrola,player-1,2");
        find_log(&logs, used, started);
        assert_no_log(&logs, "fail");
    }
}

#[test]
fn ally_side_moves_work_after_the_partner_and_all_foes_fainted() {
    for side_move in ["Tailwind", "Reflect", "Light Screen", "Safeguard"] {
        let mut battle = start_battle(
            BattleType::Doubles,
            &[
                mon("Gengar", 50, &["Explosion"]),
                mon("Gastly", 20, &[side_move]),
                mon("Snorlax", 50, &["Splash"]),
            ],
            &[
                mon("Joltik", 5, &["Leech Life"]),
                mon("Joltik", 5, &["Leech Life"]),
                mon("Snorlax", 50, &["Splash"]),
                mon("Snorlax", 50, &["Splash"]),
            ],
        );
        choose(&mut battle, "move 0;move 0", "pass;pass");

        let logs = all_logs(&battle);
        find_log(&logs, 0, "faint|mon:Gengar");
        let used = find_log(&logs, 0, "move|mon:Gastly,player-1,2");
        assert_eq!(
            logs[..used]
                .iter()
                .filter(|log| log.starts_with("faint|"))
                .count(),
            3,
            "{logs:#?}"
        );
        find_log(&logs, used, &format!("sidestart|side:0|move:{side_move}"));
        assert_no_log(&logs, "fail");
    }
}

#[test]
fn moves_against_mons_still_fail_after_all_foes_fainted() {
    for direct_move in ["Growl", "Rock Slide"] {
        let battle = doubles_after_swift(direct_move);
        let logs = all_logs(&battle);
        let used = find_log(&logs, 0, "move|mon:Roggenrola,player-1,2");
        find_log(&logs, used, "fail|mon:Roggenrola,player-1,2");
    }
}
