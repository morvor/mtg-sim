//! CR 608.3a, 608.3g: a permanent spell whose own effect replaces its entering and puts it
//! onto the battlefield itself ("If this artifact would enter, you may discard a land card
//! instead. If you do, put this artifact onto the battlefield", Mox Diamond) becomes that
//! permanent: what the spell's abilities do to "the permanent this spell becomes" is done
//! to it, and it was cast.

use crate::r614_audit_common::{cast, obj, supported};
use mtg_data::{cr, ruling};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;

#[test]
fn a_mox_diamond_cast_for_its_warp_cost_is_exiled_at_the_next_end_step() {
    // Tannuk, Steadfast Second: "Artifact cards and red creature cards in your hand have
    // warp {2}{R}." Warp: "exile the permanent this spell becomes at the beginning of the
    // next end step" (702.185a).
    cr!("608.3g", "608.3a", "702.185a", "614.6");
    supported("Tannuk, Steadfast Second");
    supported("Mox Diamond");
    // (Sculpting Steel enters as a copy of P1's Mox Diamond.)
    for name in ["Mox Diamond", "Sculpting Steel"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Tannuk, Steadfast Second");
        let mox = t.battlefield(P1, "Mox Diamond");
        t.lands(P0, "Mountain", 3);
        let spell = t.hand(P0, name);
        let forest = t.hand(P0, "Forest");
        if name == "Sculpting Steel" {
            t.answer_choose(P0, &[obj(mox)]);
        }
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(forest)]);
        let warp = CastMethod::Keyword(KeywordKind::Warp);
        t.cast(P0, spell).method(warp).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Mox Diamond").len(), 2);
        assert!(t.in_graveyard(P0, "Forest"));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.in_exile(name), "{name}: {}", t.dump_log());
        assert_eq!(t.named_on_battlefield("Mox Diamond"), [mox]);
    }
}

#[test]
fn a_mox_diamond_its_own_effect_puts_onto_the_battlefield_was_cast() {
    // "If a nontoken creature would enter and it wasn't cast, exile it instead."
    cr!("608.3a", "614.6", "614.12", "704.5f");
    ruling!(
        "Containment Priest",
        "Containment Priest's last ability won't affect any creatures that were cast"
    );
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled."
    );
    for cast_it in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Containment Priest");
        t.battlefield(P1, "March of the Machines");
        let forest = t.hand(P0, "Forest");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(forest)]);
        if cast_it {
            cast(&mut t, P0, "Mox Diamond", &[]);
            t.resolve_all();
        } else {
            t.enter(P0, "Mox Diamond");
        }
        // Cast, it enters as a 0/0 creature and dies.
        assert_eq!(
            t.in_graveyard(P0, "Mox Diamond"),
            cast_it,
            "{}",
            t.dump_log()
        );
        assert_eq!(t.in_exile("Mox Diamond"), !cast_it);
    }
}

#[test]
fn a_trigger_as_it_enters_sees_that_it_was_cast() {
    // Preston, the Vanisher: "Whenever another nontoken creature you control enters, if it
    // wasn't cast, create a token that's a copy of that creature, except it's a 0/1 white
    // Illusion." March of the Machines makes Mox Diamond a creature.
    cr!("608.3a", "603.4", "614.6");
    supported("Preston, the Vanisher");
    for cast_it in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Preston, the Vanisher");
        t.battlefield(P0, "March of the Machines");
        let forest = t.hand(P0, "Forest");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(forest)]);
        if cast_it {
            cast(&mut t, P0, "Mox Diamond", &[]);
            t.resolve();
        } else {
            let mox = t.hand(P0, "Mox Diamond");
            t.g.move_object(mox, Zone::Battlefield, MoveCause::Effect, Some(P0));
            t.settle();
        }
        assert!(t.in_graveyard(P0, "Forest") && t.in_graveyard(P0, "Mox Diamond"));
        assert_eq!(t.stack_len(), usize::from(!cast_it), "{}", t.dump_log());
    }
}
