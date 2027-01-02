//! Work item register-sweep-4 (Dec 4): the three behaviors compile-manual-procedures left
//! (The Mimeoplasm choosing itself as it enters from a graveyard, CR 614.13a; Sylvan
//! Library's cards put back at once, ordered by their owner, CR 608.2f and 401.4; Ezuri's
//! Predation's pairing when fewer tokens than creatures were created, its ruling), fixed
//! here, and Vesuvan Doppelganger's kept color, worked out in layer 1a with the copy effects
//! applied before its own (its review: the engine had fixed it as the copy effect began),
//! whose reading while an earlier copy effect applies is registered
//! (`copy-exception-color-retained-from-earlier-copy-effects`).

use mtg_engine::card::CardDef;
use mtg_engine::decision::Decision;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::oracle::{self, CompileContext};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use smol_str::SmolStr;
use std::sync::Arc;

/// A custom card compiled from Oracle text with the real compiler.
fn custom_card(name: &str, type_line: &str, text: &str) -> CardDef {
    let tl = TypeLine::parse(type_line);
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{name}: unsupported text {:?}",
        compiled.unsupported
    );
    CardDef::custom(Characteristics {
        name: SmolStr::new(name),
        supertypes: tl.supertypes,
        card_types: tl.card_types,
        subtypes: tl.subtypes.into_iter().collect(),
        abilities: compiled.abilities,
        rules_text: Arc::from(text),
        ..Default::default()
    })
}

fn name_of(t: &TestGame, id: ObjectId) -> String {
    t.obj(id).chars.name.to_string()
}

/// Reanimate puts The Mimeoplasm onto the battlefield from P0's graveyard: "As The
/// Mimeoplasm enters, you may exile two creature cards from graveyards." can't choose The
/// Mimeoplasm itself, the card that will become the permanent (CR 614.13a). Before the fix
/// it was offered first, and the default answer (the first two cards) exiled it with Hill
/// Giant, so it never entered.
#[test]
fn the_mimeoplasm_entering_from_a_graveyard_cant_exile_itself() {
    cr!("614.13a", "614.1c", "707.5");
    ruling!(
        "The Mimeoplasm",
        "The two creature cards may come from the same graveyard or different graveyards."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let m = t.graveyard(P0, "The Mimeoplasm");
    t.graveyard(P1, "Hill Giant");
    t.graveyard(P1, "Craw Wurm");
    t.lands(P0, "Swamp", 1);
    let reanimate = t.hand(P0, "Reanimate");
    t.cast(P0, reanimate).target(m).go();
    t.resolve_all();
    let offered: Vec<Vec<Entity>> = t
        .offered()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if p == P0 && prompt == "Choose two cards" => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offered.len(), 1, "asked for the two cards once");
    assert!(!offered[0].contains(&Entity::Object(m)));
    assert_eq!(offered[0].len(), 2);
    // By default it copies the first card exiled (Hill Giant, 3/3) with counters equal to
    // the other's power (Craw Wurm, 6).
    let now = t.named_on_battlefield("Hill Giant");
    assert_eq!(
        now.len(),
        1,
        "The Mimeoplasm entered as a copy of Hill Giant"
    );
    assert_eq!(t.counters(now[0], "+1/+1"), 6);
    assert!(t.in_exile("Hill Giant") && t.in_exile("Craw Wurm"));
    assert!(!t.in_exile("The Mimeoplasm"));
}

/// Rise of the Dark Realms puts every creature card in every graveyard onto the battlefield
/// at once: The Mimeoplasm can't exile any of the others, entering the battlefield at the
/// same time as it (CR 614.13a), so with no two cards to choose it exiles none, isn't asked,
/// and enters as itself, a 0/0 that dies (CR 704.5f); Hill Giant and Craw Wurm stay on the
/// battlefield under P0's control.
#[test]
fn the_mimeoplasm_cant_exile_cards_entering_the_battlefield_with_it() {
    cr!("614.13a", "704.5f");
    rulesguru!(1555);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.graveyard(P0, "The Mimeoplasm");
    t.graveyard(P1, "Hill Giant");
    t.graveyard(P1, "Craw Wurm");
    t.lands(P0, "Swamp", 9);
    let rise = t.hand(P0, "Rise of the Dark Realms");
    t.cast(P0, rise).go();
    t.resolve_all();
    assert!(
        !t.asked().into_iter().any(|(_, d)| matches!(
            d,
            Decision::ChooseEntities { prompt, .. } if prompt == "Choose two cards"
        )),
        "no two cards could be chosen"
    );
    for name in ["Hill Giant", "Craw Wurm"] {
        let on = t.named_on_battlefield(name);
        assert_eq!(on.len(), 1, "{name} entered");
        assert_eq!(t.obj(on[0]).controller, P0);
        assert!(!t.in_exile(name));
    }
    assert!(t.in_graveyard(P0, "The Mimeoplasm"));
}

/// Sylvan Library: "For each of those cards, pay 4 life or put the card on top of your
/// library." The cards put back go on top at the same time (CR 608.2f), so their owner
/// arranges them (CR 401.4): P0 is asked the order, and putting the Mountain there last
/// leaves it on top. Before the fix they were moved one at a time in the order they were
/// chosen, with no order question, which left the Island on top.
#[test]
fn sylvan_librarys_cards_are_put_back_at_once_in_the_order_their_owner_chooses() {
    cr!("608.2f", "401.4");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sylvan Library");
    t.library_top(P0, "Forest");
    t.library_top(P0, "Island");
    t.library_top(P0, "Mountain");
    t.set_step(P1, Step::End);
    // Draw two more; by default the two cards chosen are the first drawn this turn (the
    // Mountain, then the Island); put both back.
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    // The order they're put there in: the Island first, then the Mountain.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.advance_to(P0, Step::Draw);
    t.resolve_all();
    let orders: Vec<Vec<String>> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::Order { items, .. } if p == P0 => Some(items),
            _ => None,
        })
        .collect();
    assert_eq!(orders.len(), 1, "P0 is asked the order once");
    assert_eq!(orders[0].len(), 2);
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.life(P0), 20);
    let top = t.g.library_top(P0).expect("a library");
    assert_eq!(name_of(&t, top), "Mountain");
    let lib = &t.g.player(P0).library;
    assert_eq!(name_of(&t, lib[lib.len() - 2]), "Island");
}

/// Ezuri's Predation creates a Beast "for each creature your opponents control", and each
/// Beast "fights a different one of those creatures". With fewer Beasts than creatures (an
/// opponent's effect halving the tokens P0 creates: three creatures, one Beast), P0 still
/// chooses which Beast fights which creature, so which creatures go unfought (its ruling).
/// Before the fix the Beast was always paired with the first creature counted.
#[test]
fn ezuris_predation_with_fewer_beasts_than_creatures_its_controller_chooses_their_creatures() {
    cr!("701.14a", "614.1a");
    ruling!(
        "Ezuri's Predation",
        "You choose which Beast is fighting which creature an opponent controls."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // Halving Season's first ability (the card is legal in no format, docs/DEFERRED.md).
    let halving = custom_card(
        "Halving Test",
        "Enchantment",
        "If an opponent would create one or more tokens, they create half that many of each of those kinds of tokens instead, rounded down.",
    );
    t.custom(P1, halving, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let angel = t.battlefield(P1, "Serra Angel");
    t.lands(P0, "Forest", 8);
    let predation = t.hand(P0, "Ezuri's Predation");
    // The one Beast fights Serra Angel.
    t.answer_choose(P0, &[Entity::Object(angel)]);
    t.cast(P0, predation).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Serra Angel"));
    assert!(t.on_battlefield(bears) && t.on_battlefield(giant));
    let beasts: Vec<ObjectId> =
        t.g.battlefield
            .iter()
            .copied()
            .filter(|id| t.obj(*id).controller == P0 && t.obj(*id).chars.is(CardType::Creature))
            .collect();
    assert!(
        beasts.is_empty(),
        "the Beast and Serra Angel, both 4/4, destroyed each other"
    );
    assert_eq!(t.g.player(P1).graveyard.len(), 1);
}

/// P0's Vesuvan Doppelganger, which entered as a copy of P1's Grizzly Bears (blue, its own
/// color), has its upkeep ability on the stack targeting P1's white Serra Angel; in
/// response Cytoshape makes it a copy of P1's red Hill Giant until end of turn; then the
/// ability resolves and it becomes a copy of Serra Angel, "except it doesn't copy that
/// creature's color".
fn doppelganger_cytoshaped_before_its_upkeep_copy() -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let angel = t.battlefield(P1, "Serra Angel");
    t.lands(P0, "Island", 5);
    let dopp = t.hand(P0, "Vesuvan Doppelganger");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.cast(P0, dopp).go();
    t.resolve();
    let dopp = t.g.current(dopp);
    assert_eq!(name_of(&t, dopp), "Grizzly Bears");
    assert_eq!(t.obj(dopp).chars.colors, ColorSet::single(Color::Blue));
    // At P0's upkeep the ability targets Serra Angel; in response Cytoshape makes the
    // Doppelganger a copy of Hill Giant until end of turn.
    t.advance_to(P1, Step::Upkeep);
    t.answer_targets(P0, &[Entity::Object(angel)]);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 2);
    let cytoshape = t.hand(P0, "Cytoshape");
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.cast(P0, cytoshape).target(dopp).go();
    t.resolve();
    assert_eq!(name_of(&t, dopp), "Hill Giant");
    assert_eq!(t.obj(dopp).chars.colors, ColorSet::single(Color::Red));
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(name_of(&t, dopp), "Serra Angel");
    assert_eq!(t.pt(dopp), (4, 4));
    (t, dopp)
}

/// While Cytoshape's effect applies, the Doppelganger's upkeep copy effect, applied after it
/// in layer 1a (timestamp order), leaves the color it gives alone: a red Serra Angel.
/// (Alternative (B) of `copy-exception-color-retained-from-earlier-copy-effects`, its
/// printed color throughout, would make it blue.)
#[test]
fn vesuvan_doppelganger_retains_the_color_an_earlier_copy_effect_gives_it() {
    cr!("707.9c", "707.4", "613.2a", "613.7");
    interp!("copy-exception-color-retained-from-earlier-copy-effects");
    ruling!(
        "Vesuvan Doppelganger",
        "copies the mana cost of the creature it's copying but doesn't copy its color"
    );
    let (t, dopp) = doppelganger_cytoshaped_before_its_upkeep_copy();
    assert_eq!(t.obj(dopp).chars.colors, ColorSet::single(Color::Red));
    assert_eq!(t.g.mana_value_of(dopp), 5, "Serra Angel's mana cost");
}

/// Cytoshape's effect ends in the cleanup step (CR 514.2), and an effect that has ended
/// applies to nothing (CR 613.1): the Doppelganger, still a copy of Serra Angel by its
/// upkeep ability, has its own color again, blue. Before register-sweep-4's review the
/// engine fixed the kept color as the copy effect began, and it stayed red.
#[test]
fn vesuvan_doppelganger_is_its_own_color_again_once_the_earlier_copy_effect_ends() {
    cr!("707.9c", "613.1", "514.2");
    ruling!(
        "Cytoshape",
        "At the end of the turn, the creature reverts to what it was before."
    );
    let (mut t, dopp) = doppelganger_cytoshaped_before_its_upkeep_copy();
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(name_of(&t, dopp), "Serra Angel");
    assert_eq!(t.pt(dopp), (4, 4));
    assert_eq!(t.obj(dopp).chars.colors, ColorSet::single(Color::Blue));
}

/// The more common case of the same reading. P0's Evil Twin (blue and black) enters as a copy
/// of P1's Vesuvan Doppelganger, itself a blue Grizzly Bears: it copies that color and the
/// upkeep ability. At P0's upkeep it becomes a copy of the white Serra Angel "except it
/// doesn't copy that creature's color": it stays blue. (Alternative (B): blue and black.)
#[test]
fn an_evil_twin_that_copied_a_vesuvan_doppelganger_keeps_its_blue() {
    cr!("707.9c", "707.2", "613.2a", "613.7");
    interp!("copy-exception-color-retained-from-earlier-copy-effects");
    ruling!(
        "Vesuvan Doppelganger",
        "will copy Vesuvan Doppelganger's color, and will gain Vesuvan Doppelganger's triggered ability"
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let angel = t.battlefield(P1, "Serra Angel");
    t.lands(P1, "Island", 5);
    t.set_step(P1, Step::PrecombatMain);
    let dopp = t.hand(P1, "Vesuvan Doppelganger");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(bears)]);
    t.cast(P1, dopp).go();
    t.resolve();
    let dopp = t.g.current(dopp);
    assert_eq!(name_of(&t, dopp), "Grizzly Bears");
    // Evil Twin enters under P0, copying it.
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(dopp)]);
    let twin = t.enter(P0, "Evil Twin");
    t.settle();
    assert_eq!(name_of(&t, twin), "Grizzly Bears");
    assert_eq!(t.obj(twin).chars.colors, ColorSet::single(Color::Blue));
    // P0's next upkeep.
    t.answer_targets(P0, &[Entity::Object(angel)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve_all();
    assert_eq!(name_of(&t, twin), "Serra Angel");
    assert_eq!(t.obj(twin).chars.colors, ColorSet::single(Color::Blue));
}
