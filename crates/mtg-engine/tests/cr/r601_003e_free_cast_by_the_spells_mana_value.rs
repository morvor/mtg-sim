//! "You may cast it without paying its mana cost if [that spell's mana value ...]" looks at the
//! spell the card would become (CR 601.3e): an adventurer card whose creature costs too much may
//! still be cast as its Adventure, and only as that. Found by the question sets (`tla-8` of
//! `name-the-rule`), whose own test is `tests/rulings/ntr_tla_casting.rs`.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const GIANT: &str = "Bonecrusher Giant // Stomp";

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.advance_to(P0, Step::PrecombatMain);
    t
}

#[test]
fn rashmi_casts_the_adventure_of_a_creature_that_costs_too_much() {
    cr!("601.3e", "716.3a", "202.3");
    ruling!(
        "Bonecrusher Giant",
        "The spell's color, mana cost, mana value, and so on are determined by only those alternative characteristics."
    );
    // The Giant has mana value 3 and Stomp 2, each to be less than that of the first spell.
    for (first, lands, stomped) in [("Gray Ogre", 3, true), ("Grizzly Bears", 2, false)] {
        let mut t = main_phase();
        t.battlefield(P0, "Rashmi, Eternities Crafter");
        t.lands(P0, "Mountain", lands);
        t.lands(P0, "Forest", 1);
        let giant = t.library_top(P0, GIANT);
        let first = t.hand(P0, first);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P0, first).go();
        t.resolve_all();
        let giant = t.g.current(giant);
        if stomped {
            assert_eq!(t.life(P1), 18, "{}", t.dump_log());
            assert_eq!(t.zone(giant), Zone::Exile);
        } else {
            assert_eq!(t.life(P1), 20);
            assert_eq!(t.zone(giant), Zone::Hand(P0));
        }
    }
}

#[test]
fn rashmi_and_ragavan_cast_only_the_card_just_exiled_as_a_cheap_enough_spell() {
    cr!("601.3e", "608.2c", "716.3a");
    ruling!(
        "Rashmi and Ragavan",
        "Check the number of artifacts you control as the ability resolves, including the Treasure token you just created"
    );
    // Two artifacts with the Treasure, one without it: Stomp (2) costs too much. With one more
    // it costs little enough, and the Giant (3) doesn't. A card exiled before stays where it is.
    for (relics, stomped) in [(1, false), (2, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Rashmi and Ragavan");
        for _ in 0..relics {
            t.battlefield(P0, "Darksteel Relic");
        }
        t.lands(P0, "Mountain", 1);
        let earlier = t.exile(P1, "Memnite");
        let giant = t.library_top(P1, GIANT);
        let shock = t.hand(P0, "Shock");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P0, shock).go();
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve_all();
        assert_eq!(
            t.life(P1),
            if stomped { 16 } else { 18 },
            "{}",
            t.dump_log()
        );
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
        assert_eq!(t.zone(earlier), Zone::Exile);
    }
}

/// Solstice Revelations: "... You may cast that card without paying its mana cost if the spell's
/// mana value is less than the number of Mountains you control. If you don't cast that card this
/// way, put it into your hand."
#[test]
fn solstice_revelations_casts_the_adventure_if_its_cheaper_than_the_number_of_mountains() {
    cr!("601.3e", "716.3a", "202.3");
    for (mountains, stomped) in [(3, true), (2, false)] {
        let mut t = main_phase();
        t.lands(P0, "Mountain", mountains);
        t.lands(P0, "Island", 1);
        let giant = t.library_top(P0, GIANT);
        let revelations = t.hand(P0, "Solstice Revelations");
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.cast(P0, revelations).go();
        t.resolve_all();
        let zone = if stomped { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(t.g.current(giant)), zone, "{mountains}");
        assert_eq!(t.life(P1), if stomped { 18 } else { 20 });
    }
}
