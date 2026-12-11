//! CR 614.17, 614.17c: "Counters can't be put on artifacts, creatures, enchantments, or
//! lands." (Solemnity) is a "can't" effect, not a replacement effect: the event can't
//! happen, and only a self-replacement effect can replace it. Other effects that would
//! modify how many counters are put (Hardened Scales, Doubling Season) don't apply to it,
//! and its player isn't asked to order them with it. Found by nversion-replacement-2: the
//! engine offered Solemnity's effect among the others (CR 616.1e) as a prevention.

use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn counters_that_cant_be_put_arent_modified_and_no_order_is_asked() {
    cr!("614.17", "614.17c", "616.1");
    ruling!(
        "Solemnity",
        "Solemnity stops counters from being put on an artifact, creature, enchantment, or land as it enters the battlefield, as well as stopping counters from being put on them later."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Solemnity");
    t.battlefield(P0, "Hardened Scales");
    t.battlefield(P0, "Doubling Season");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Battlegrowth");
    let from = t.asked().len();
    t.cast(P0, growth).target(bears).go();
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 0);
    let orders = t.asked()[from..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
        .count();
    assert_eq!(orders, 0, "no order among the effects is asked");
}

#[test]
fn counters_another_effect_puts_instead_still_cant_be_put() {
    // Solemnity's ruling: a replacement effect that puts counters instead may still be
    // applied to its own event (Soul-Scar Mage); the counters it would put can't be put.
    cr!("614.17", "614.17c");
    ruling!(
        "Solemnity",
        "If a replacement effect allows a player to modify or replace an event by putting counters on an artifact, creature, enchantment, or land, that player may apply that replacement effect. Counters won't be put on the object, but if the original event is entirely replaced (such as by applying Soul-Scar Mage's replacement effect), the original event won't happen."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Solemnity");
    t.battlefield(P0, "Soul-Scar Mage");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(giant).go();
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.counters(giant, "-1/-1"), 0);
    assert_eq!(t.obj_now(giant).damage, 0);
}
