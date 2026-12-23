//! CR 608.2c, 118.12: "You may [action]. If you do, [A]. If you don't, [B]." asks one
//! question. Whether A did anything doesn't change its answer: with Solemnity, the +1/+1
//! counter "if you do" would put isn't put, and "if you don't" still doesn't apply.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0's upkeep with `name` and a Grizzly Bears (in the graveyard if `exiled`), P0 answering
/// `yes`; with Solemnity ("Counters can't be put on artifacts, creatures, enchantments, or
/// lands.") if `solemnity`. `name` starts with two +1/+1 counters.
fn upkeep(name: &str, exiled: bool, yes: bool, solemnity: bool) -> (TestGame, ObjectId) {
    supported(name);
    supported("Solemnity");
    let mut t = TestGame::new(2);
    let subject = t.battlefield(P0, name);
    t.g.add_counters(obj(subject), counters::PLUS1, 2, None);
    if solemnity {
        t.battlefield(P1, "Solemnity");
    }
    let bears = if exiled {
        t.graveyard(P0, "Grizzly Bears")
    } else {
        t.battlefield(P0, "Grizzly Bears")
    };
    t.answer_yes(P0, yes);
    t.answer_choose(P0, &[obj(bears)]);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    (t, subject)
}

#[test]
fn a_counter_that_cant_be_put_doesnt_make_it_not_done() {
    cr!("608.2c", "118.12", "614.17");
    ruling!(
        "Solemnity",
        "Solemnity doesn’t remove any counters players or permanents already have."
    );
    for (yes, solemnity, counters, tapped) in [
        (true, false, 3, false),
        (true, true, 2, false),
        (false, false, 2, true),
        (false, true, 2, true),
    ] {
        for (name, exiled) in [("Ravenous Vampire", false), ("Entrails Feaster", true)] {
            let (t, subject) = upkeep(name, exiled, yes, solemnity);
            let what = format!("{name} {yes} {solemnity}: {}", t.dump_log());
            assert_eq!(t.counters(subject, counters::PLUS1), counters, "{what}");
            assert_eq!(t.obj_now(subject).tapped, tapped, "{what}");
        }
    }
    // Crovax the Cursed: "If you don't, remove a +1/+1 counter from Crovax."
    for (yes, solemnity, counters) in [
        (true, false, 3),
        (true, true, 2),
        (false, false, 1),
        (false, true, 1),
    ] {
        let (t, crovax) = upkeep("Crovax the Cursed", false, yes, solemnity);
        assert_eq!(
            t.counters(crovax, counters::PLUS1),
            counters,
            "{yes} {solemnity}: {}",
            t.dump_log()
        );
    }
}
