//! `PublicCoreBattle::try_clone`: an exact copy of a battle in progress plays out exactly like
//! the original when both get the same choices.
use anyhow::Result;
use battler::{
    BattleType,
    PublicCoreBattle,
    TeamData,
    WrapResultError,
};
use battler_test_utils::{
    TestBattleBuilder,
    static_local_data_store,
};

fn team() -> Result<TeamData> {
    serde_json::from_str(
        r#"{
            "members": [
                {
                    "name": "Garchomp",
                    "species": "Garchomp",
                    "ability": "Rough Skin",
                    "moves": ["Earthquake", "Dragon Claw", "Protect", "Swords Dance"],
                    "nature": "Jolly",
                    "level": 50
                },
                {
                    "name": "Amoonguss",
                    "species": "Amoonguss",
                    "ability": "Regenerator",
                    "moves": ["Spore", "Rage Powder", "Pollen Puff", "Protect"],
                    "nature": "Calm",
                    "level": 50
                },
                {
                    "name": "Incineroar",
                    "species": "Incineroar",
                    "ability": "Intimidate",
                    "moves": ["Fake Out", "Flare Blitz", "Parting Shot", "Knock Off"],
                    "item": "Sitrus Berry",
                    "nature": "Adamant",
                    "level": 50
                },
                {
                    "name": "Tornadus",
                    "species": "Tornadus",
                    "ability": "Prankster",
                    "moves": ["Tailwind", "Bleakwind Storm", "Taunt", "Protect"],
                    "item": "Focus Sash",
                    "nature": "Timid",
                    "level": 50
                }
            ]
        }"#,
    )
    .wrap_error()
}

fn make_battle(seed: u64) -> Result<PublicCoreBattle<'static>> {
    TestBattleBuilder::new()
        .with_battle_type(BattleType::Doubles)
        .with_seed(seed)
        .with_team_validation(false)
        .add_player_to_side_1("player-1", "Player 1")
        .add_player_to_side_2("player-2", "Player 2")
        .with_team("player-1", team()?)
        .with_team("player-2", team()?)
        .build(static_local_data_store())
}

/// Random choices (from each battle's own random number generator) for whoever is asked.
fn step(battle: &mut PublicCoreBattle) -> Result<()> {
    let ids: Vec<String> = battle.active_requests().map(|(id, _)| id).collect();
    for id in ids {
        battle.set_player_choice(&id, "randomall")?;
    }
    Ok(())
}

#[test]
fn cloned_battle_plays_out_the_same() {
    for seed in 0..6 {
        let mut battle = make_battle(seed).unwrap();
        battle.start().unwrap();
        let mut clones = Vec::new();
        let mut turns = 0;
        while !battle.ended() && turns < 40 {
            if turns % 3 == seed as usize % 3 {
                clones.push(battle.try_clone().unwrap());
            }
            step(&mut battle).unwrap();
            for clone in clones.iter_mut() {
                step(clone).unwrap();
            }
            turns += 1;
        }
        let log: Vec<&str> = battle.full_log().collect();
        assert!(!clones.is_empty());
        for clone in &clones {
            pretty_assertions::assert_eq!(clone.full_log().collect::<Vec<_>>(), log);
        }
    }
}
