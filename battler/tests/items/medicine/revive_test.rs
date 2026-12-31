use anyhow::Result;
use battler::{
    BattleType,
    CoreBattleEngineSpeedSortTieResolution,
    PublicCoreBattle,
    TeamData,
    WrapResultError,
};
use battler_test_utils::{
    LogMatch,
    TestBattleBuilder,
    assert_logs_since_turn_eq,
    static_local_data_store,
};

fn team() -> Result<TeamData> {
    serde_json::from_str(
        r#"{
            "members": [
                {
                    "name": "Pikachu",
                    "species": "Pikachu",
                    "ability": "Static",
                    "moves": [
                        "Earthquake"
                    ],
                    "nature": "Hardy",
                    "level": 50
                },
                {
                    "name": "Pichu",
                    "species": "Pichu",
                    "ability": "Static",
                    "moves": [],
                    "nature": "Hardy",
                    "level": 50
                }
            ],
            "bag": {
                "items": {
                    "Revive": 1,
                    "Max Revive": 1
                }
            }
        }"#,
    )
    .wrap_error()
}

fn make_battle(seed: u64, team_1: TeamData, team_2: TeamData) -> Result<PublicCoreBattle<'static>> {
    TestBattleBuilder::new()
        .with_battle_type(BattleType::Singles)
        .with_seed(seed)
        .with_team_validation(false)
        .with_pass_allowed(true)
        .with_bag_items(true)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_protagonist_to_side_1("protagonist", "Protagonist")
        .add_player_to_side_2("trainer", "Trainer")
        .with_team("protagonist", team_1)
        .with_team("trainer", team_2)
        .build(static_local_data_store())
}

#[test]
fn revive_revives_fainted_mon_to_half_health() {
    let mut battle = make_battle(0, team().unwrap(), team().unwrap()).unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "pass"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "switch 1"), Ok(()));
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-2"),
        Err(err) => assert_eq!(format!("{err:#}"), "invalid choice 0: cannot use item: Revive cannot be used on Pichu")
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-1"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "switch 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "pass"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pikachu,protagonist,1",
            "split|side:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "faint|mon:Pikachu,protagonist,1",
            "residual",
            "continue",
            "split|side:0",
            ["switch", "protagonist", "Pichu"],
            ["switch", "protagonist", "Pichu"],
            "turn|turn:2",
            "continue",
            "useitem|player:protagonist|name:Revive|target:Pikachu,protagonist",
            "revive|mon:Pikachu,protagonist|from:item:Revive",
            "split|side:0",
            "sethp|mon:Pikachu,protagonist|health:47/95",
            "sethp|mon:Pikachu,protagonist|health:50/100",
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pichu,protagonist,1",
            "split|side:0",
            "damage|mon:Pichu,protagonist,1|health:0",
            "damage|mon:Pichu,protagonist,1|health:0",
            "faint|mon:Pichu,protagonist,1",
            "residual",
            "continue",
            "split|side:0",
            ["switch", "protagonist", "Pikachu"],
            ["switch", "protagonist", "Pikachu"],
            "turn|turn:3",
            "continue",
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pikachu,protagonist,1",
            "split|side:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "faint|mon:Pikachu,protagonist,1",
            "win|side:1"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 1, &expected_logs);
}

#[test]
fn max_revive_revives_fainted_mon_to_full_health() {
    let mut battle = make_battle(0, team().unwrap(), team().unwrap()).unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "pass"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "switch 1"), Ok(()));
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item maxrevive,-2"),
        Err(err) => assert_eq!(format!("{err:#}"), "invalid choice 0: cannot use item: Max Revive cannot be used on Pichu")
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item maxrevive,-1"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "switch 0"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "pass"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pikachu,protagonist,1",
            "split|side:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "faint|mon:Pikachu,protagonist,1",
            "residual",
            "continue",
            "split|side:0",
            ["switch", "protagonist", "Pichu"],
            ["switch", "protagonist", "Pichu"],
            "turn|turn:2",
            "continue",
            "useitem|player:protagonist|name:Max Revive|target:Pikachu,protagonist",
            "revive|mon:Pikachu,protagonist|from:item:Max Revive",
            "split|side:0",
            "sethp|mon:Pikachu,protagonist|health:95/95",
            "sethp|mon:Pikachu,protagonist|health:100/100",
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pichu,protagonist,1",
            "split|side:0",
            "damage|mon:Pichu,protagonist,1|health:0",
            "damage|mon:Pichu,protagonist,1|health:0",
            "faint|mon:Pichu,protagonist,1",
            "residual",
            "continue",
            "split|side:0",
            ["switch", "protagonist", "Pikachu"],
            ["switch", "protagonist", "Pikachu"],
            "turn|turn:3",
            "continue",
            "move|mon:Pikachu,trainer,1|name:Earthquake",
            "supereffective|mon:Pikachu,protagonist,1",
            "split|side:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "damage|mon:Pikachu,protagonist,1|health:0",
            "faint|mon:Pikachu,protagonist,1",
            "win|side:1"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 1, &expected_logs);
}

fn doubles_team(reserve: bool) -> Result<TeamData> {
    let mut team = serde_json::from_str::<TeamData>(
        r#"{
            "members": [
                {
                    "name": "Gyarados",
                    "species": "Gyarados",
                    "ability": "Intimidate",
                    "moves": [
                        "Memento",
                        "Splash"
                    ],
                    "nature": "Hardy",
                    "level": 50
                },
                {
                    "name": "Pikachu",
                    "species": "Pikachu",
                    "ability": "No Ability",
                    "moves": [
                        "Splash"
                    ],
                    "nature": "Hardy",
                    "level": 50
                },
                {
                    "name": "Pichu",
                    "species": "Pichu",
                    "ability": "No Ability",
                    "moves": [
                        "Splash"
                    ],
                    "nature": "Hardy",
                    "level": 50
                }
            ],
            "bag": {
                "items": {
                    "Revive": 1
                }
            }
        }"#,
    )?;
    if !reserve {
        team.members.pop();
    }
    Ok(team)
}

fn make_doubles_battle(team_1: TeamData, team_2: TeamData) -> Result<PublicCoreBattle<'static>> {
    make_battle_of_type(BattleType::Doubles, team_1, team_2)
}

fn make_battle_of_type(
    battle_type: BattleType,
    team_1: TeamData,
    team_2: TeamData,
) -> Result<PublicCoreBattle<'static>> {
    TestBattleBuilder::new()
        .with_battle_type(battle_type)
        .with_seed(0)
        .with_team_validation(false)
        .with_pass_allowed(true)
        .with_bag_items(true)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_protagonist_to_side_1("protagonist", "Protagonist")
        .add_player_to_side_2("trainer", "Trainer")
        .with_team("protagonist", team_1)
        .with_team("trainer", team_2)
        .build(static_local_data_store())
}

#[test]
fn revived_mon_returns_to_its_own_position() {
    let mut battle = make_doubles_battle(doubles_team(false).unwrap(), team().unwrap()).unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 0,1;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "pass;pass"), Ok(()));
    // Nobody can replace Gyarados, so its position stays empty.
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-1"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0;pass"), Ok(()));
    // Both Mons can act again.
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 1;move 0"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "pass;pass"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "useitem|player:protagonist|name:Revive|target:Gyarados,protagonist",
            "revive|mon:Gyarados,protagonist|from:item:Revive",
            "split|side:0",
            "sethp|mon:Gyarados,protagonist|health:77/155",
            "sethp|mon:Gyarados,protagonist|health:50/100",
            "split|side:0",
            ["switch", "protagonist", "Gyarados"],
            ["switch", "protagonist", "Gyarados"],
            "activate|mon:Gyarados,protagonist,1|ability:Intimidate",
            "unboost|mon:Pikachu,trainer,1|stat:atk|by:1|from:ability:Intimidate|of:Gyarados,protagonist,1",
            "unboost|mon:Pichu,trainer,2|stat:atk|by:1|from:ability:Intimidate|of:Gyarados,protagonist,1",
            "move|mon:Pikachu,trainer,1|name:Earthquake|spread:Pichu,trainer,2;Pikachu,protagonist,2",
            "immune|mon:Gyarados,protagonist,1",
            "supereffective|mon:Pichu,trainer,2",
            "supereffective|mon:Pikachu,protagonist,2",
            "split|side:1",
            "damage|mon:Pichu,trainer,2|health:12/80",
            "damage|mon:Pichu,trainer,2|health:15/100",
            "split|side:0",
            "damage|mon:Pikachu,protagonist,2|health:67/95",
            "damage|mon:Pikachu,protagonist,2|health:71/100",
            "residual",
            "turn|turn:3",
            "continue",
            "move|mon:Pikachu,protagonist,2|name:Splash|target:Pikachu,protagonist,2",
            "activate|move:Splash",
            "move|mon:Gyarados,protagonist,1|name:Splash|target:Gyarados,protagonist,1",
            "activate|move:Splash",
            "residual",
            "turn|turn:4"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 2, &expected_logs);
}

#[test]
fn revived_mon_with_its_position_taken_stays_in_the_party() {
    let mut battle = make_doubles_battle(doubles_team(true).unwrap(), team().unwrap()).unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 0,1;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "pass;pass"), Ok(()));
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "switch 2"), Ok(()));
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-1;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "pass;pass"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "useitem|player:protagonist|name:Revive|target:Gyarados,protagonist",
            "revive|mon:Gyarados,protagonist|from:item:Revive",
            "split|side:0",
            "sethp|mon:Gyarados,protagonist|health:77/155",
            "sethp|mon:Gyarados,protagonist|health:50/100",
            "residual",
            "turn|turn:3"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 2, &expected_logs);
}

#[test]
fn revived_mon_can_faint_again_on_entry() {
    // Gyarados comes back with half its health, and Stealth Rock takes all of that.
    let mut trainer = team().unwrap();
    trainer.members[0].moves = Vec::from_iter(["Stealth Rock".to_owned()]);
    let mut protagonist = doubles_team(false).unwrap();
    protagonist.members[0].species = "Volcarona".to_owned();
    let mut battle = make_doubles_battle(protagonist, trainer).unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 0,1;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "move 0;pass"), Ok(()));
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-1"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("trainer", "pass;pass"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "useitem|player:protagonist|name:Revive|target:Gyarados,protagonist",
            "revive|mon:Gyarados,protagonist|from:item:Revive",
            "split|side:0",
            "sethp|mon:Gyarados,protagonist|health:72/145",
            "sethp|mon:Gyarados,protagonist|health:50/100",
            "split|side:0",
            ["switch", "protagonist", "Gyarados"],
            ["switch", "protagonist", "Gyarados"],
            "split|side:0",
            "damage|mon:Gyarados,protagonist,1|from:move:Stealth Rock|health:0",
            "damage|mon:Gyarados,protagonist,1|from:move:Stealth Rock|health:0",
            "faint|mon:Gyarados,protagonist,1",
            "residual",
            "turn|turn:3"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 2, &expected_logs);

    // Its position is empty again, and the battle goes on with the other Mon.
    assert_matches::assert_matches!(battle.set_player_choice("protagonist", "move 0"), Ok(()));
}

#[test]
fn revived_mon_returns_to_its_own_position_in_triples() {
    let mut battle = make_battle_of_type(
        BattleType::Triples,
        doubles_team(true).unwrap(),
        doubles_team(true).unwrap(),
    )
    .unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 0,2;pass;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("trainer", "pass;pass;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "item revive,-1;pass"),
        Ok(())
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("trainer", "pass;pass;pass"),
        Ok(())
    );

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(r#"[
            "useitem|player:protagonist|name:Revive|target:Gyarados,protagonist",
            "revive|mon:Gyarados,protagonist|from:item:Revive",
            "split|side:0",
            "sethp|mon:Gyarados,protagonist|health:77/155",
            "sethp|mon:Gyarados,protagonist|health:50/100",
            "split|side:0",
            ["switch", "protagonist", "Gyarados"],
            ["switch", "protagonist", "Gyarados"],
            "activate|mon:Gyarados,protagonist,1|ability:Intimidate",
            "unboost|mon:Pikachu,trainer,2|stat:atk|by:1|from:ability:Intimidate|of:Gyarados,protagonist,1",
            "unboost|mon:Pichu,trainer,3|stat:atk|by:1|from:ability:Intimidate|of:Gyarados,protagonist,1",
            "residual",
            "turn|turn:3"
        ]"#).unwrap();
    assert_logs_since_turn_eq(&battle, 2, &expected_logs);

    // All three can act again.
    assert_matches::assert_matches!(
        battle.set_player_choice("protagonist", "move 1;move 0;move 0"),
        Ok(())
    );
}
