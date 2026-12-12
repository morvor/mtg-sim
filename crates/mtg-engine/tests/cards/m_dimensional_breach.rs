//! Dimensional Breach (formerly hand-written; compiled by `src/oracle/patterns/remain_exiled_upkeeps.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn each_player_returns_one_card_each_upkeep() {
    cr!("603.7");
    ruling!(
        "Dimensional Breach",
        "Each player chooses which one of their exiled cards to return"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Hill Giant");
    t.battlefield(P1, "Craw Wurm");
    t.lands(P0, "Plains", 7);
    let s = t.hand(P0, "Dimensional Breach");
    t.cast(P0, s).go();
    t.resolve();
    assert!(t.g.permanents().next().is_none());
    // P1 chooses the Craw Wurm (not the Hill Giant) in their upkeep.
    let wurm =
        t.g.exile
            .iter()
            .copied()
            .find(|c| t.g.obj(*c).chars.name == "Craw Wurm")
            .unwrap();
    t.answer_choose(P1, &[Entity::Object(wurm)]);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let back: Vec<_> = t.g.permanents().map(|o| o.chars.name.to_string()).collect();
    assert_eq!(back, vec!["Craw Wurm".to_string()]);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.g.permanents().filter(|o| o.owner == P0).count(), 1);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.g.permanents().filter(|o| o.owner == P1).count(), 2);
}

#[test]
fn it_ends_once_none_of_the_cards_remain_exiled() {
    cr!("603.7b", "400.7");
    // The Bears and the seven Plains are exiled (all P0's). Once they're all back, the
    // delayed ability is gone.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 7);
    let s = t.hand(P0, "Dimensional Breach");
    t.cast(P0, s).go();
    t.resolve();
    assert!(t.g.permanents().next().is_none());
    // P1's upkeep: P1 owns none of the cards.
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert!(t.g.permanents().next().is_none());
    // P0 returns one card each of their upkeeps until none remain: 8 cards.
    for _ in 0..8 {
        t.advance_to(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
    }
    assert_eq!(t.g.permanents().count(), 8);
    assert!(
        t.g.delayed_triggers.is_empty(),
        "the delayed ability ended with no card left in exile"
    );
}

#[test]
fn a_card_that_cant_be_put_onto_the_battlefield_cant_be_chosen() {
    cr!("303.4g");
    ruling!(
        "Dimensional Breach",
        "You can’t pick a card that can’t legally be returned to the battlefield."
    );
    // P1's Pacifism (an Aura with no creature to enchant once everything is exiled) and
    // Hill Giant are exiled: in P1's first upkeep only the Giant can be returned.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = t.battlefield(P1, "Pacifism");
    t.g.attach(aura, Entity::Object(giant));
    t.lands(P0, "Plains", 7);
    let s = t.hand(P0, "Dimensional Breach");
    t.cast(P0, s).go();
    t.resolve();
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let back: Vec<_> = t.g.permanents().map(|o| o.chars.name.to_string()).collect();
    assert_eq!(back, vec!["Hill Giant".to_string()]);
}
