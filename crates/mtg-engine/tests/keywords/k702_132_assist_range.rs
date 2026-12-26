//! CR 801.5a: with a limited range of influence, a player out of range can't be chosen to help
//! pay for a spell with assist (CR 702.132a), so their mana doesn't make it castable.

use crate::common_k702_125_139::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_player_out_of_range_cant_help() {
    cr!("801.5a", "702.132a");
    for (helper, near) in [(P1, true), (P2, false)] {
        let mut t = TestGame::with_config(
            5,
            GameConfig {
                range_of_influence: Some(1),
                ..GameConfig::free_for_all()
            },
        );
        t.lands(P0, "Forest", 1);
        t.lands(helper, "Mountain", 7);
        let binox = t.hand(P0, "Charging Binox");
        assert_eq!(castable(&mut t, P0, binox, CastMethod::Normal), near);
        t.answer_choose(P0, &[Entity::Player(helper)]);
        t.answer(helper, DecisionKind::Number, Answer::Number(7));
        assert_eq!(t.cast(P0, binox).try_go().is_ok(), near);
        for (_, d) in t.offered() {
            if let Decision::ChooseEntities { candidates, .. } = d {
                assert_eq!(*candidates, [P1, PlayerId(4)].map(Entity::Player));
            }
        }
    }
}
