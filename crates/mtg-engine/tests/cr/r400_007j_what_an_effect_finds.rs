//! CR 400.7e, 400.7j: a spell's or ability's effect finds an object that it, its cost or the
//! event it triggered on put into a public zone. One that had left before the effect moved it
//! isn't what the effect was about.

use crate::merged_permanents_second_look::{main_phase, merged};
use crate::r614_audit_common::{cast, obj, supported};
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

#[test]
fn a_card_discarded_isnt_the_creature_that_was_returned_to_the_hand() {
    cr!("400.7", "400.7j", "608.2c", "731.3c");
    supported("Jiang Yanggu, Alone");
    // "Whenever a creature you control attacks a player alone, discard a card, then draw a card.
    // Then put a +1/+1 counter on that creature for each card you've discarded this turn."
    let attack = |made_of: &str, returned: bool| {
        let mut t = main_phase();
        t.battlefield(P0, "Jiang Yanggu, Alone");
        let creature = match made_of {
            "one card" => t.battlefield(P0, "Grizzly Bears"),
            made_of => merged(&mut t, P0, "Grizzly Bears", made_of == "Bears on top"),
        };
        t.library_top(P0, "Forest");
        let attack = Answer::Attackers(vec![(creature, Entity::Player(P1))]);
        t.answer(P0, DecisionKind::Attackers, attack);
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        assert_eq!(t.g.stack.len(), 1, "{}", t.dump_log());
        if returned {
            cast(&mut t, P0, "Unsummon", &[obj(creature)]);
            t.resolve();
            assert!(!t.g.is_live(creature), "{}", t.dump_log());
        } else {
            t.hand(P0, "Plains");
        }
        t.resolve();
        (t, creature)
    };
    for made_of in ["one card", "Bears on top", "Bears underneath"] {
        let (t, creature) = attack(made_of, false);
        assert_eq!(
            t.counters(creature, PLUS1),
            1,
            "{made_of}: {}",
            t.dump_log()
        );
        // Its card is discarded: a card in the graveyard, not "that creature".
        let (t, _) = attack(made_of, true);
        let graveyard = t.g.player(P0).graveyard.clone();
        assert_eq!(graveyard.len(), 2, "{made_of}: {}", t.dump_log());
        for card in graveyard {
            assert_eq!(t.counters(card, PLUS1), 0, "{made_of}: {}", t.dump_log());
        }
    }
}

#[test]
fn an_ability_that_returns_its_sources_card_isnt_about_the_new_permanent() {
    cr!("400.7", "400.7j", "608.2c", "704.5j", "707.10");
    supported("General Leo Cristophe");
    supported("Phantasmal Image");
    supported("Strionic Resonator");
    const LEO: &str = "General Leo Cristophe";
    // "When General Leo Cristophe enters, return up to one target creature card with mana value 3
    // or less from your graveyard to the battlefield. Then put a +1/+1 counter on General Leo
    // Cristophe for each creature you control."
    let mut t = main_phase();
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    let leo = t.enter(P0, LEO);
    t.resolve_all();
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert_eq!(t.counters(leo, PLUS1), 2);
    // A Phantasmal Image that entered as a copy of him goes to the graveyard by the legend rule
    // before its ability is put on the stack. Copied by Strionic Resonator, the ability returns the
    // Image's own card (mana value 2), which enters as a copy of Hill Giant: another object than
    // the one the ability is of.
    let mut t = main_phase();
    let leo = t.battlefield(P0, LEO);
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.answer_yes(P0, true);
    // (What the Image is a copy of, then which of the two to keep.)
    t.answer_choose(P0, &[obj(leo)]);
    t.answer_choose(P0, &[obj(leo)]);
    t.answer_targets(P0, &[obj(bears)]);
    let image = t.enter(P0, "Phantasmal Image");
    t.settle();
    assert!(t.in_graveyard(P0, "Phantasmal Image"), "{}", t.dump_log());
    let ability = t.g.stack[0];
    let card = t.g.current(image);
    t.lands(P0, "Wastes", 2);
    t.g.turn.priority = Some(P0);
    t.activate(P0, resonator, 0, &[obj(ability)])
        .expect("activate");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(card)]);
    t.resolve();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    t.resolve();
    let back = t.g.current(card);
    assert!(t.on_battlefield(back), "{}", t.dump_log());
    assert_eq!(t.g.obj(back).chars.name, "Hill Giant");
    t.resolve_all();
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    for o in [leo, giant, back, t.g.current(bears)] {
        assert_eq!(t.counters(o, PLUS1), 0, "{}", t.dump_log());
    }
}
