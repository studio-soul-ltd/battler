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

/// One turn in which something would switch out position 1's Mon (or drag it out).
struct SwitchCase {
    name: &'static str,
    /// Position 1's Mon: a Snorlax, with these values on top.
    ours: serde_json::Value,
    our_move: &'static str,
    /// The first foe: a level 5 Pikachu, with these values on top.
    foe: serde_json::Value,
    foe_move: &'static str,
}

struct TurnResult {
    needs_switch: Option<Vec<usize>>,
    logs: Vec<String>,
    /// The name and HP of the Mon in position 1.
    in_position: Option<(String, u16)>,
}

impl TurnResult {
    fn logged(&self, text: &str) -> bool {
        self.logs.iter().any(|log| log.contains(text))
    }
}

fn mon(
    species: &str,
    field_position: Option<usize>,
    values: &serde_json::Value,
) -> serde_json::Value {
    let mut mon = serde_json::json!({
        "name": species,
        "species": species,
        "ability": "No Ability",
        "moves": ["Splash"],
        "nature": "Hardy",
        "level": 100,
        "field_position": field_position,
    });
    for (key, value) in values.as_object().unwrap() {
        mon[key] = value.clone();
    }
    mon
}

/// Plays the case's turn. Position 0 always has a Mon on the bench; position 1 only with
/// `own_bench`.
fn play_switch_case(case: &SwitchCase, own_bench: bool) -> TurnResult {
    let none = serde_json::json!({});
    let mut ours = vec![
        mon("Bulbasaur", Some(0), &none),
        mon("Snorlax", Some(1), &case.ours),
        mon("Squirtle", Some(0), &none),
    ];
    if own_bench {
        ours.push(mon("Chikorita", Some(1), &none));
    }
    let mut foe = serde_json::json!({ "level": 5 });
    for (key, value) in case.foe.as_object().unwrap() {
        foe[key] = value.clone();
    }
    let foes = vec![mon("Pikachu", None, &foe), mon("Charmander", None, &none)];
    let team = |members: Vec<serde_json::Value>| {
        serde_json::from_value(serde_json::json!({ "members": members })).unwrap()
    };
    let mut battle = make_battle(team(ours), team(foes)).unwrap();
    choose(&mut battle, "player-1", &format!("pass;{}", case.our_move));
    choose(&mut battle, "player-2", &format!("{};pass", case.foe_move));
    TurnResult {
        needs_switch: needs_switch(&mut battle),
        logs: battle.full_log().map(|log| log.to_owned()).collect(),
        in_position: battle
            .player_data("player-1")
            .unwrap()
            .mons
            .iter()
            .find(|mon| mon.player_active_position == Some(1))
            .map(|mon| (mon.summary.name.clone(), mon.hp)),
    }
}

/// The Mon in position 1 leaves only for a Mon of its own: with one on the bench the effect works
/// (so the turn really does what the case says), without one it does nothing, whatever position 0
/// has on the bench.
fn assert_only_for_its_own(case: &SwitchCase, sign: &str) -> TurnResult {
    let with_bench = play_switch_case(case, true);
    assert!(
        with_bench.logged(sign),
        "{}: {:#?}",
        case.name,
        with_bench.logs
    );
    assert!(
        with_bench.needs_switch == Some(vec![1])
            || with_bench
                .in_position
                .as_ref()
                .is_some_and(|(name, _)| name == "Chikorita"),
        "{}: {:#?}",
        case.name,
        with_bench.logs
    );

    let alone = play_switch_case(case, false);
    assert_eq!(alone.needs_switch, None, "{}: {:#?}", case.name, alone.logs);
    assert_matches::assert_matches!(&alone.in_position, Some((name, hp)) => {
        assert_eq!(name, "Snorlax", "{}: {:#?}", case.name, alone.logs);
        assert!(*hp > 0, "{}: {:#?}", case.name, alone.logs);
    });
    alone
}

#[test]
fn items_and_abilities_that_switch_are_not_used_up_without_a_bench_of_its_own() {
    for (case, sign) in [
        (
            SwitchCase {
                name: "Eject Button",
                ours: serde_json::json!({ "item": "Eject Button" }),
                our_move: "pass",
                foe: serde_json::json!({ "moves": ["Tackle"] }),
                foe_move: "move 0,2",
            },
            "item:Eject Button",
        ),
        (
            SwitchCase {
                name: "Eject Pack",
                ours: serde_json::json!({ "item": "Eject Pack" }),
                our_move: "pass",
                foe: serde_json::json!({ "moves": ["Growl"] }),
                foe_move: "move 0",
            },
            "item:Eject Pack",
        ),
        (
            SwitchCase {
                name: "a foe's Red Card",
                ours: serde_json::json!({ "moves": ["Tackle"], "level": 5 }),
                our_move: "move 0,1",
                foe: serde_json::json!({ "item": "Red Card", "level": 100 }),
                foe_move: "pass",
            },
            "item:Red Card",
        ),
        (
            SwitchCase {
                name: "Emergency Exit",
                // one HP over the half of its 430
                ours: serde_json::json!({
                    "ability": "Emergency Exit",
                    "persistent_battle_data": { "hp": 216 },
                }),
                our_move: "pass",
                foe: serde_json::json!({ "moves": ["Tackle"] }),
                foe_move: "move 0,2",
            },
            "ability:Emergency Exit",
        ),
    ] {
        let alone = assert_only_for_its_own(&case, sign);
        assert!(!alone.logged(sign), "{}: {:#?}", case.name, alone.logs);
    }
}

#[test]
fn moves_that_switch_their_user_need_a_bench_of_its_own() {
    for (name, fails) in [
        ("U-turn", false),
        ("Baton Pass", true),
        ("Teleport", true),
        ("Healing Wish", true),
        ("Lunar Dance", true),
        ("Shed Tail", true),
    ] {
        let case = SwitchCase {
            name,
            ours: serde_json::json!({ "moves": [name] }),
            our_move: if fails { "move 0" } else { "move 0,2" },
            foe: serde_json::json!({ "level": 100 }),
            foe_move: "pass",
        };
        let alone = assert_only_for_its_own(&case, &format!("name:{name}"));
        assert!(
            alone.logged(&format!("name:{name}")),
            "{name}: {:#?}",
            alone.logs
        );
        assert_eq!(alone.logged("fail|"), fails, "{name}: {:#?}", alone.logs);
    }
}

#[test]
fn moves_that_drag_out_their_target_need_a_bench_of_its_own() {
    for (name, fails) in [("Roar", true), ("Dragon Tail", false)] {
        let case = SwitchCase {
            name,
            ours: serde_json::json!({}),
            our_move: "pass",
            foe: serde_json::json!({ "moves": [name] }),
            foe_move: "move 0,2",
        };
        let alone =
            assert_only_for_its_own(&case, "drag|player:player-1|position:2|name:Chikorita");
        assert!(!alone.logged("drag|"), "{name}: {:#?}", alone.logs);
        assert_eq!(alone.logged("fail|"), fails, "{name}: {:#?}", alone.logs);
        assert_eq!(
            alone.logged("damage|mon:Snorlax"),
            !fails,
            "{name}: {:#?}",
            alone.logs
        );
    }
}

#[test]
fn chosen_switch_takes_a_mon_of_its_own() {
    let ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "Growl", Some(1)),
        ("Squirtle", 5, "Growl", Some(0)),
        ("Chikorita", 5, "Growl", Some(1)),
    ])
    .unwrap();
    let mut battle = make_battle(ours, foes("Splash")).unwrap();
    assert_matches::assert_matches!(
        battle.set_player_choice("player-1", "pass;switch 2"),
        Err(err) => assert_eq!(format!("{err:#}"), "invalid choice 1: cannot switch: Squirtle cannot battle in that position")
    );
    choose(&mut battle, "player-1", "switch 2;switch 3");
    choose(&mut battle, "player-2", "pass;pass");
    let mons = battle.player_data("player-1").unwrap().mons;
    assert_eq!(mons[2].player_active_position, Some(0));
    assert_eq!(mons[3].player_active_position, Some(1));
}

#[test]
fn ally_switch_fails_for_bound_mons() {
    // Either Mon being bound is enough: the user, or the one it would change places with.
    for (user, ally) in [(Some(0), Some(1)), (Some(0), None), (None, Some(1))] {
        let ours = team(&[
            ("Bulbasaur", 5, "Ally Switch", user),
            ("Charmander", 5, "Growl", ally),
        ])
        .unwrap();
        let mut battle = make_battle(ours, foes("Splash")).unwrap();
        choose(&mut battle, "player-1", "move 0;pass");
        choose(&mut battle, "player-2", "pass;pass");
        let logs = battle
            .full_log()
            .map(|log| log.to_owned())
            .collect::<Vec<_>>();
        assert!(
            logs.iter().any(|log| log.starts_with("fail|mon:Bulbasaur")),
            "{logs:#?}"
        );
        assert!(
            !logs.iter().any(|log| log.starts_with("swap|")),
            "{logs:#?}"
        );
        let mons = battle.player_data("player-1").unwrap().mons;
        assert_eq!(mons[0].player_active_position, Some(0));
        assert_eq!(mons[1].player_active_position, Some(1));
    }
}

#[test]
fn position_must_exist() {
    let ours = team(&[
        ("Bulbasaur", 5, "Growl", Some(0)),
        ("Charmander", 5, "Growl", Some(2)),
    ])
    .unwrap();
    assert_matches::assert_matches!(
        make_battle(ours, foes("Splash")).map(|_| ()),
        Err(err) => assert!(format!("{err:#}").contains("Charmander is bound to position 2, but the player only has 2"), "{err:#}")
    );
}
