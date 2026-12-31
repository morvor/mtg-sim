//! What a permanent is as it enters, for the replacement effects on its entering and the counters
//! it enters with (CR 614.12): it isn't on the battlefield yet, so it doesn't count itself, and
//! what it has lost by then gives it nothing.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// "Creatures your opponents control enter tapped."
#[test]
fn an_entering_permanent_doesnt_count_itself_as_it_becomes_a_creature() {
    cr!("614.12", "614.1d");
    ruling!(
        "Rhythm of the Wild",
        "Thassa, God of the Sea while your other permanents contribute only four to your devotion"
    );
    ruling!(
        "Thassa, God of the Sea",
        "the mana symbols in its mana cost won't be counted when determining this"
    );
    let enters_tapped = |others: &[&str], name: &str| {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Authority of the Consuls");
        for o in others {
            t.battlefield(P0, o);
        }
        let id = t.enter(P0, name);
        t.g.recompute();
        (
            t.obj_now(id).tapped,
            t.obj_now(id).chars.is(CardType::Creature),
        )
    };
    // (Air Elemental's mana cost has {U}{U}, Phantasmal Bear's {U}.)
    assert_eq!(
        enters_tapped(
            &["Air Elemental", "Air Elemental"],
            "Thassa, God of the Sea"
        ),
        (false, true)
    );
    assert_eq!(
        enters_tapped(
            &["Air Elemental", "Air Elemental", "Phantasmal Bear"],
            "Thassa, God of the Sea"
        ),
        (true, true)
    );
    let stones = ["Mind Stone"; 3];
    assert_eq!(enters_tapped(&stones[..2], "Rusted Relic"), (false, true));
    assert_eq!(enters_tapped(&stones, "Rusted Relic"), (true, true));
}

/// A planeswalker that is a creature loses, as it enters under Humility, the ability that has it
/// enter with loyalty counters (CR 306.5b, 613.1f): with none, it's put into its owner's
/// graveyard. A Saga that is a creature likewise gets no lore counter as it enters.
#[test]
fn an_intrinsic_ability_to_enter_with_counters_can_be_lost() {
    cr!("614.12", "306.5b", "613.1f", "704.5i");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Humility");
    t.set_step(P0, Step::PrecombatMain);
    t.enter(P0, "Gideon, Champion of Justice");
    t.settle();
    let gideon = t.named_on_battlefield("Gideon, Champion of Justice");
    assert_eq!(gideon.len(), 1, "it's no creature");
    assert_eq!(t.counters(gideon[0], "loyalty"), 4);
    t.enter(P0, "Gideon Blackblade");
    t.settle();
    assert!(t.in_graveyard(P0, "Gideon Blackblade"), "{}", t.dump_log());
    // On another player's turn it isn't one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Humility");
    t.set_step(P1, Step::PrecombatMain);
    let gideon = t.enter(P0, "Gideon Blackblade");
    t.settle();
    assert_eq!(t.counters(gideon, "loyalty"), 4);
}

/// A counter that can't be put on the creature isn't among those its controller may choose
/// (CR 608.2d, 614.17b).
#[test]
fn a_counter_that_cant_be_put_on_it_isnt_offered() {
    cr!("608.2d", "614.17b", "122.6");
    interp!("impossible-choice-options-not-offered");
    let counters = |beetle: bool| {
        let mut t = TestGame::new(2);
        if beetle {
            t.battlefield(P1, "Blightbeetle");
        }
        let charger = t.graveyard(P0, "Tizerus Charger");
        for _ in 0..5 {
            t.graveyard(P0, "Shock");
        }
        t.lands(P0, "Swamp", 5);
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.cast(P0, charger)
            .method(mtg_engine::object::CastMethod::Keyword(
                mtg_engine::keywords::KeywordKind::Escape,
            ))
            .go();
        t.resolve_all();
        let id = t.named_on_battlefield("Tizerus Charger")[0];
        (t.counters(id, "+1/+1"), t.counters(id, "flying"))
    };
    assert_eq!(counters(false), (1, 0));
    assert_eq!(counters(true), (0, 1));
}
