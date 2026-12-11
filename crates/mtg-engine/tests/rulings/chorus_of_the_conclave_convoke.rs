//! Chorus of the Conclave: "As an additional cost to cast creature spells, you may pay any
//! amount of mana. If you do, that creature enters with that many additional +1/+1
//! counters on it." The amount is announced (CR 601.2b) and paid with the total cost, and
//! convoke pays for part of that total (702.51a), so creatures tapped for convoke pay for
//! counters too. (The amount was stopped at the mana the player had before the cost was
//! paid, which left convoke out: item ci-2.)

use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn creatures_tapped_for_convoke_pay_for_chorus_counters() {
    cr!("601.2b", "601.2f", "601.2h", "702.51a");
    ruling!(
        "Chorus of the Conclave",
        "Chorus of the Conclave's ability combines well with the convoke mechanic, effectively letting you tap creatures to put +1/+1 counters on the creature with convoke that you're casting, if you choose to do so."
    );
    // Chorus's additional cost is in the total cost convoke pays for.
    ruling!(
        "Siege Wurm",
        "When calculating a spell's total cost, include any alternative costs, additional costs, or anything else that increases or reduces the cost to cast the spell. Convoke applies after the total cost is calculated."
    );
    for name in ["Chorus of the Conclave", "Siege Wurm"] {
        assert!(card(name).is_fully_supported(), "{name}");
    }
    let mut t = TestGame::new(2);
    // Siege Wurm {5}{G}{G} with three more for Chorus: {8}{G}{G}, paid with two Forests
    // and eight creatures (Chorus and seven green Bears). Two lands alone couldn't pay
    // for three counters.
    let mut creatures = vec![t.battlefield(P0, "Chorus of the Conclave")];
    creatures.extend((0..7).map(|_| t.battlefield(P0, "Grizzly Bears")));
    t.lands(P0, "Forest", 2);
    let wurm = t.hand(P0, "Siege Wurm");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(3));
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(creatures.iter().map(|c| Entity::Object(*c)).collect()),
    );
    t.cast(P0, wurm).go();
    for c in &creatures {
        assert!(t.obj_now(*c).tapped, "every creature convoked");
    }
    assert!(t.g.permanents().all(|o| !o.chars.is_land() || o.tapped));
    t.resolve_all();
    let wurm = t.named_on_battlefield("Siege Wurm")[0];
    assert_eq!(t.counters(wurm, "+1/+1"), 3);
    assert_eq!(t.pt(wurm), (8, 8));

    // Four counters would cost eleven: one more than the two lands and eight creatures can
    // pay, so the casting is reversed (CR 733.1) and nothing is tapped.
    let mut t = TestGame::new(2);
    let mut creatures = vec![t.battlefield(P0, "Chorus of the Conclave")];
    creatures.extend((0..7).map(|_| t.battlefield(P0, "Grizzly Bears")));
    t.lands(P0, "Forest", 2);
    let wurm = t.hand(P0, "Siege Wurm");
    t.answer(P0, DecisionKind::OptionalCost, Answer::Number(4));
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(creatures.iter().map(|c| Entity::Object(*c)).collect()),
    );
    assert!(t.cast(P0, wurm).try_go().is_err());
    assert!(t.in_hand(P0, "Siege Wurm"));
    assert!(t.g.permanents().all(|o| !o.tapped));
}
