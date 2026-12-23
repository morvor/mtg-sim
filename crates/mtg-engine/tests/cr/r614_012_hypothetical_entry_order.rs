//! CR 614.12: a replacement effect that modifies how a permanent enters applies if the
//! permanent as it would exist on the battlefield fits it. The permanent as it would exist
//! (`Game::with_hypothetical_entry`) has the characteristics it will have once it's there:
//! the effects it enters with in the order they'll have there, the characteristics listed
//! for a permanent put onto the battlefield face down as its face-down characteristics
//! (layer 1b, CR 708.2, 613.2b), and the face-down characteristics of the way it's put there
//! face down (disguise's ward {2}, CR 702.168a). It doesn't have the counters it enters
//! with, nor what they'll give it (register `entering-counters-dont-count-as-it-enters`).
//! GI17's parts (docs/agents/engine-gaps.md; mutation-2/replacement, batch 4).

use crate::r105_util::card_from_text;
use crate::r608_each_player_common::cast_body;
use mtg_engine::ability::*;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn enchantment(t: &mut TestGame, p: PlayerId, name: &str, text: &str) {
    t.custom(
        p,
        card_from_text(name, "{1}", "Enchantment", None, text),
        Zone::Battlefield,
    );
}

/// "Return all creature cards from your graveyard to the battlefield with [counters] on
/// them. They lose [mods]." (built by hand).
fn return_with(counters: Vec<(&str, i32)>, mods: Vec<Modification>, face_down: bool) -> Effect {
    let mut to = Destination::battlefield();
    to.with_counters = counters
        .into_iter()
        .map(|(k, n)| (k.into(), Value::c(n)))
        .collect();
    to.with_mods = mods;
    to.face_down = face_down;
    Effect::Move {
        what: Sel::All(Filter::creature().in_zone(ZoneKind::Graveyard)),
        to,
    }
}

/// A creature card returned with a flying counter by an effect that says it loses flying:
/// the counter is put on it after the effect is created, so it has flying on the
/// battlefield (CR 613.7b, 613.7c; no rule orders the two, register
/// `entering-counters-after-what-the-effect-says-it-is`). "Creatures with flying enter
/// tapped." doesn't apply to it: the counters it enters with don't count until it has
/// entered (register `entering-counters-dont-count-as-it-enters`).
#[test]
fn a_keyword_counter_it_enters_with_is_later_than_the_effect_it_enters_with() {
    cr!("614.12", "613.7b", "613.7c", "122.1b");
    interp!("entering-counters-after-what-the-effect-says-it-is");
    interp!("entering-counters-dont-count-as-it-enters");
    for counter in [true, false] {
        let mut t = TestGame::new(2);
        enchantment(
            &mut t,
            P1,
            "Grounded Gate",
            "Creatures with flying enter tapped.",
        );
        let bears = t.graveyard(P0, "Grizzly Bears");
        let counters = if counter { vec![("flying", 1)] } else { vec![] };
        cast_body(
            &mut t,
            return_with(
                counters,
                vec![Modification::LoseKeyword(Keyword::new(KeywordKind::Flying))],
                false,
            ),
        );
        t.resolve_all();
        let b = t.g.current(bears);
        assert!(t.on_battlefield(b), "counter {counter}");
        assert_eq!(
            t.obj_now(b).has_keyword(KeywordKind::Flying),
            counter,
            "counter {counter}"
        );
        assert!(!t.obj_now(b).tapped, "counter {counter}");
    }
    // The counter alone doesn't make a creature enter tapped either; flying of its own does.
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P1,
        "Grounded Gate",
        "Creatures with flying enter tapped.",
    );
    let bears = t.graveyard(P0, "Grizzly Bears");
    let drake = t.graveyard(P0, "Wind Drake");
    cast_body(&mut t, return_with(vec![("flying", 1)], vec![], false));
    t.resolve_all();
    let bears = t.obj_now(t.g.current(bears));
    assert!(bears.has_keyword(KeywordKind::Flying) && !bears.tapped);
    assert!(t.obj_now(t.g.current(drake)).tapped);
}

/// A card put onto the battlefield face down as a 4/4 ("It's a 4/4 creature."): the
/// listed characteristics are its face-down characteristics, its copiable values (CR
/// 708.2), so "Creatures you control have base power and toughness 1/1." (layer 7b)
/// applies after them and it's a 1/1, there and as it would exist there: "Creatures with
/// power greater than 3 enter tapped." doesn't apply. Before, the hypothetical permanent had
/// the 4/4 as a layer 7b effect later than the static ability's, so it entered tapped.
#[test]
fn listed_face_down_characteristics_are_copiable_values_as_it_would_exist() {
    cr!("614.12", "708.2", "613.2b", "613.4b");
    for shrink in [true, false] {
        let mut t = TestGame::new(2);
        if shrink {
            enchantment(
                &mut t,
                P0,
                "Shrinking Gate",
                "Creatures you control have base power and toughness 1/1.",
            );
        }
        enchantment(
            &mut t,
            P1,
            "Heavy Gate",
            "Creatures with power greater than 3 enter tapped.",
        );
        let bears = t.graveyard(P0, "Grizzly Bears");
        cast_body(
            &mut t,
            return_with(
                vec![],
                vec![Modification::SetPT(Some(Value::c(4)), Some(Value::c(4)))],
                true,
            ),
        );
        t.resolve_all();
        let b = t.g.current(bears);
        assert!(
            t.on_battlefield(b) && t.obj_now(b).face_down,
            "shrink {shrink}"
        );
        let pt = if shrink { (1, 1) } else { (4, 4) };
        assert_eq!(t.pt(b), pt, "shrink {shrink}");
        assert_eq!(t.obj_now(b).tapped, !shrink, "shrink {shrink}");
    }
}

/// A disguised creature spell resolving becomes a face-down 2/2 with ward {2} (CR
/// 702.168a), and is one as it would exist on the battlefield: "Creatures with ward enter
/// tapped." applies to it. (The hypothetical permanent now records the way it's put onto
/// the battlefield face down, as `perform_move` does; a resolving spell's was already
/// known from its cast, so this held before too: a regression test.)
#[test]
fn a_disguised_permanent_has_ward_as_it_would_exist() {
    cr!("614.12", "702.168a", "708.2");
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P1,
        "Warded Gate",
        "Creatures with ward enter tapped.",
    );
    let card = t.hand(P0, "Nightdrinker Moroii");
    t.g.players[P0.idx()]
        .mana_pool
        .add_type(mtg_engine::mana::ManaType::C, 3);
    let spell = t
        .cast(P0, card)
        .method(CastMethod::FaceDown(KeywordKind::Disguise))
        .go();
    t.resolve_all();
    let id = t.g.current(spell);
    assert!(t.on_battlefield(id) && t.obj_now(id).face_down);
    assert!(t.obj_now(id).has_keyword(KeywordKind::Ward));
    assert!(t.obj_now(id).tapped);
}

/// A cloaked card is a 2/2 face-down creature with ward {2} as it enters (CR 701.58a), and
/// so as it would exist on the battlefield: "Creatures with ward enter tapped." applies to
/// it. Before, it entered as a plain face-down 2/2 whose way was recorded only after it
/// entered, so it entered untapped (with ward).
#[test]
fn a_cloaked_permanent_has_ward_as_it_would_exist() {
    cr!("614.12", "701.58a", "708.2");
    ruling!(
        "Cryptic Coat",
        "It becomes a 2/2 face-down creature card with ward {2} and no name, mana cost, or creature types."
    );
    let mut t = TestGame::new(2);
    enchantment(
        &mut t,
        P1,
        "Warded Gate",
        "Creatures with ward enter tapped.",
    );
    let card = t.library_top(P0, "Hill Giant");
    t.enter(P0, "Cryptic Coat");
    t.resolve_all();
    let c = t.g.current(card);
    assert!(t.on_battlefield(c) && t.obj_now(c).face_down);
    assert!(t.obj_now(c).has_keyword(KeywordKind::Ward));
    assert!(t.obj_now(c).tapped);
}
