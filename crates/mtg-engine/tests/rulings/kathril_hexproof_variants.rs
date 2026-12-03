//! Kathril, Aspect Warper: "When Kathril enters, put a flying counter on any creature you
//! control if a creature card in your graveyard has flying. Repeat this process for first
//! strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach,
//! trample, and vigilance. Then put a +1/+1 counter on Kathril for each counter put on a
//! creature this way." With variants of hexproof in the graveyard, a counter of each
//! variant (CR 122.1b: "... as well as any variants of those keywords.").

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn kathril_puts_a_counter_of_each_hexproof_variant() {
    cr!("122.1b", "702.11d", "613.1f");
    ruling!(
        "Kathril, Aspect Warper",
        "If cards in your graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a counter of each variant kind will be put onto a creature."
    );
    let mut t = TestGame::new(2);
    // Hexproof from black and from white (and first strike from both), and hexproof.
    t.graveyard(P0, "Knight of Grace");
    t.graveyard(P0, "Knight of Malice");
    t.graveyard(P0, "Gladecover Scout");
    let k = t.enter(P0, "Kathril, Aspect Warper");
    t.resolve_all();
    assert_eq!(t.counters(k, "first strike"), 1, "{}", t.dump_log());
    assert_eq!(t.counters(k, "hexproof"), 1);
    assert_eq!(t.counters(k, "hexproof from black"), 1);
    assert_eq!(t.counters(k, "hexproof from white"), 1);
    // Four counters were put on creatures this way.
    assert_eq!(t.counters(k, "+1/+1"), 4);
    // The variant counters give their keywords (CR 122.1b).
    let hexproofs: Vec<_> = t
        .obj_now(k)
        .chars
        .keywords_of(KeywordKind::Hexproof)
        .map(|kw| kw.filter.is_some())
        .collect();
    assert_eq!(hexproofs.len(), 3, "{hexproofs:?}");
    assert_eq!(hexproofs.iter().filter(|f| **f).count(), 2);
}

#[test]
fn a_hexproof_from_counter_protects_only_from_its_quality() {
    cr!("122.1b", "702.11d");
    // A creature with a hexproof from white counter can't be the target of a white spell
    // an opponent controls; a red one can target it.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.obj_mut(bears)
        .counters
        .insert("hexproof from white".into(), 1);
    t.g.dirty = true;
    t.g.recompute();
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Hexproof));
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    t.lands(P1, "Plains", 2);
    let swords = t.hand(P1, "Swords to Plowshares");
    assert!(t
        .cast(P1, swords)
        .target(Entity::Object(bears))
        .try_go()
        .is_err());
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    t.cast(P1, shock).target(Entity::Object(bears)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

#[test]
fn hexproof_from_each_color_is_a_variant_for_each_color() {
    cr!("122.1b", "702.11d");
    ruling!(
        "Kathril, Aspect Warper",
        "If cards in your graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a counter of each variant kind will be put onto a creature."
    );
    // Breaker of Creation's "Hexproof from each color" is five hexproof abilities (as
    // "protection from each color", CR 702.16h), so it has five variants: a counter of
    // each (before the review of gaps-fixes-1, none, as its variants couldn't be named).
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Breaker of Creation");
    let k = t.enter(P0, "Kathril, Aspect Warper");
    t.resolve_all();
    for c in ["white", "blue", "black", "red", "green"] {
        assert_eq!(
            t.counters(k, &format!("hexproof from {c}")),
            1,
            "{c}: {}",
            t.dump_log()
        );
    }
    assert_eq!(t.counters(k, "hexproof"), 0);
    assert_eq!(t.counters(k, "+1/+1"), 5);
}

#[test]
fn indominus_rex_enters_with_a_counter_of_each_hexproof_variant_discarded() {
    // Indominus Rex, Alpha: "As Indominus Rex enters, discard any number of creature cards.
    // It enters with a flying counter on it if a card discarded this way has flying. The
    // same is true for ... hexproof ...": Kathril's ruling on hexproof variants applied by
    // analogy. Discarding Knight of Grace (first strike, hexproof from black) and two
    // Gladecover Scouts (hexproof): a first strike, one hexproof (one of each kind, however
    // many cards have it) and a hexproof from black counter, and three cards drawn.
    cr!("122.1b", "614.1c", "702.11d");
    interp!("keyword-counter-of-each-variant");
    ruling!(
        "Kathril, Aspect Warper",
        "If cards in your graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and hexproof from black), a counter of each variant kind will be put onto a creature."
    );
    ruling!(
        "Indominus Rex, Alpha",
        "Indominus Rex's first ability will give it only one of each kind of counter, even if you discard more than one creature card with the relevant ability."
    );
    let mut t = TestGame::new(2);
    let knight = t.hand(P0, "Knight of Grace");
    let scout = t.hand(P0, "Gladecover Scout");
    let scout2 = t.hand(P0, "Gladecover Scout");
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Island", 2);
    let rex = t.hand(P0, "Indominus Rex, Alpha");
    let hand = t.hand_size(P0);
    t.cast(P0, rex).go();
    t.answer_choose(
        P0,
        &[
            Entity::Object(knight),
            Entity::Object(scout),
            Entity::Object(scout2),
        ],
    );
    t.resolve_all();
    let r = t.named_on_battlefield("Indominus Rex, Alpha")[0];
    assert_eq!(t.counters(r, "first strike"), 1, "{}", t.dump_log());
    assert_eq!(t.counters(r, "hexproof"), 1);
    assert_eq!(t.counters(r, "hexproof from black"), 1);
    assert_eq!(t.counters(r, "hexproof from white"), 0);
    // Cast it (-1), discarded three (-3), drew a card for each of its three counters.
    assert_eq!(t.hand_size(P0), hand - 1 - 3 + 3);
}
