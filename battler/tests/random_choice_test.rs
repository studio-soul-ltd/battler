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
                    "name": "Plusle",
                    "species": "Plusle",
                    "ability": "Plus",
                    "moves": ["Helping Hand"],
                    "nature": "Hardy",
                    "gender": "F",
                    "level": 50
                },
                {
                    "name": "Minun",
                    "species": "Minun",
                    "ability": "Minus",
                    "moves": ["Memento", "Splash"],
                    "nature": "Hardy",
                    "gender": "M",
                    "level": 50
                }
            ]
        }"#,
    )
    .wrap_error()
}

fn make_battle() -> Result<PublicCoreBattle<'static>> {
    TestBattleBuilder::new()
        .with_battle_type(BattleType::Doubles)
        .with_seed(0)
        .with_team_validation(false)
        .with_pass_allowed(false)
        .with_speed_sort_tie_resolution(CoreBattleEngineSpeedSortTieResolution::Keep)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("player-2", "Player 2")
        .with_team("player-1", team()?)
        .with_team("player-2", team()?)
        .build(static_local_data_store())
}

#[test]
fn randomall_targets_empty_position_when_no_move_has_a_target() {
    let mut battle = make_battle().unwrap();
    assert_matches::assert_matches!(battle.start(), Ok(()));

    assert_matches::assert_matches!(
        battle.set_player_choice("player-1", "move 0,-2;move 1"),
        Ok(())
    );
    assert_matches::assert_matches!(
        battle.set_player_choice("player-2", "move 0,-2;move 0,1"),
        Ok(())
    );

    // Player 2's Plusle only knows Helping Hand, and its ally is gone.
    assert_matches::assert_matches!(
        battle.set_player_choice("player-1", "move 0,-2;move 1"),
        Ok(())
    );
    assert_matches::assert_matches!(battle.set_player_choice("player-2", "randomall"), Ok(()));

    let expected_logs = serde_json::from_str::<Vec<LogMatch>>(
        r#"[
            "move|mon:Plusle,player-1,1|name:Helping Hand|target:Minun,player-1,2",
            "singleturn|mon:Minun,player-1,2|move:Helping Hand|of:Plusle,player-1,1",
            "move|mon:Plusle,player-2,1|name:Helping Hand|notarget",
            "fail|mon:Plusle,player-2,1",
            "move|mon:Minun,player-1,2|name:Splash|target:Minun,player-1,2",
            "activate|move:Splash",
            "residual",
            "turn|turn:3"
        ]"#,
    )
    .unwrap();
    assert_logs_since_turn_eq(&battle, 2, &expected_logs);
}
