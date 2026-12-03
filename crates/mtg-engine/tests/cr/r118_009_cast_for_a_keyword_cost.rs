//! CR 118.9, 608.2g: an instruction to cast a spell with a keyword from the hand paying its
//! keyword cost rather than its mana cost (The Face of Boe's wording, with suspend). For a
//! keyword that is itself an alternative cost (evoke: "You may cast this card by paying
//! [cost] rather than paying its mana cost", CR 702.74a), the spell is cast that way, so
//! "if its evoke cost was paid" applies. (Suspend: `tests/cards/m_the_face_of_boe.rs`.)

use crate::r105_util::card_from_text;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// P0's artifact with "{T}: You may cast a spell with [keyword] from your hand. If you do,
/// pay its [keyword] cost rather than its mana cost."
fn engine(t: &mut TestGame, keyword: &str) -> ObjectId {
    let text = format!(
        "{{T}}: You may cast a spell with {keyword} from your hand. If you do, pay its {keyword} cost rather than its mana cost."
    );
    let c = card_from_text("Keyword Engine", "{3}", "Artifact", None, &text);
    t.custom(P0, c, Zone::Battlefield)
}

/// Activates the engine choosing `card` and resolves the ability: the spell is cast.
fn cast_with_engine(t: &mut TestGame, engine: ObjectId, card: ObjectId) {
    t.answer_choose(P0, &[Entity::Object(card)]);
    t.activate(P0, engine, 0, &[]).unwrap();
    t.resolve();
}

/// The lands P0 has tapped.
fn tapped_lands(t: &TestGame) -> usize {
    t.g.permanents()
        .filter(|o| o.tapped && o.chars.is(CardType::Land))
        .count()
}

#[test]
fn a_spell_cast_for_its_evoke_cost_is_evoked() {
    cr!("118.9", "608.2g", "702.74a");
    ruling!(
        "Mulldrifter",
        "If you pay the evoke cost, you can have Mulldrifter's own triggered ability resolve before the evoke triggered ability."
    );
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "evoke");
    // Mulldrifter ({4}{U}; evoke {2}{U}) with three Islands: cast for {2}{U}.
    let drifter = t.hand(P0, "Mulldrifter");
    let islands = t.lands(P0, "Island", 3);
    t.library_top(P0, "Plains");
    t.library_top(P0, "Plains");
    cast_with_engine(&mut t, engine, drifter);
    assert!(islands.iter().all(|i| t.obj_now(*i).tapped));
    assert_eq!(t.stack_len(), 1, "Mulldrifter is on the stack");
    // It enters: its own ability and the evoke sacrifice trigger, ordered with the draw on
    // top of the stack.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    // The draw resolves first, while it's still on the battlefield...
    t.resolve();
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.named_on_battlefield("Mulldrifter").len(), 1);
    // ...then it's sacrificed: its evoke cost was paid.
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Mulldrifter"));
    assert!(t.named_on_battlefield("Mulldrifter").is_empty());
}

#[test]
fn a_card_without_the_keyword_isnt_offered() {
    cr!("118.9", "608.2g");
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "evoke");
    let bears = t.hand(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, engine, 0, &[]).unwrap();
    t.resolve();
    assert!(!t.asked().iter().any(|(_, d)| matches!(
        d,
        Decision::ChooseEntities { candidates, .. } if candidates.contains(&Entity::Object(bears))
    )));
    assert_eq!(t.stack_len(), 0);
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn a_spell_cast_for_its_overload_cost_is_overloaded() {
    cr!("118.9", "608.2g", "702.96a");
    // Vandalblast ({R}; overload {4}{R}): "Destroy target artifact you don't control."
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "overload");
    let blast = t.hand(P0, "Vandalblast");
    let mountains = t.lands(P0, "Mountain", 5);
    let thopters = [
        t.battlefield(P1, "Ornithopter"),
        t.battlefield(P1, "Ornithopter"),
    ];
    cast_with_engine(&mut t, engine, blast);
    assert!(mountains.iter().all(|m| t.obj_now(*m).tapped));
    t.resolve_all();
    // Each artifact P0 doesn't control is destroyed; the engine isn't.
    assert!(thopters.iter().all(|o| !t.on_battlefield(*o)));
    assert!(t.on_battlefield(engine));
}

#[test]
fn a_spell_cast_for_its_bestow_cost_is_cast_bestowed() {
    cr!("118.9", "608.2g", "702.103a", "702.103b");
    // Nimbus Naiad ({2}{U}; bestow {4}{U}): "Enchanted creature gets +2/+2 and has flying."
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "bestow");
    let naiad = t.hand(P0, "Nimbus Naiad");
    let islands = t.lands(P0, "Island", 5);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    cast_with_engine(&mut t, engine, naiad);
    assert!(islands.iter().all(|i| t.obj_now(*i).tapped));
    t.resolve_all();
    let aura = t.named_on_battlefield("Nimbus Naiad")[0];
    assert_eq!(t.obj_now(aura).attached_to, Some(Entity::Object(bears)));
    assert!(!t.obj_now(aura).chars.is(CardType::Creature));
    assert_eq!(t.pt(bears), (4, 4));
    assert!(t.obj_now(bears).chars.has_keyword(KeywordKind::Flying));
}

#[test]
fn a_spell_cast_for_its_dash_cost_is_dashed() {
    cr!("118.9", "608.2g", "702.109a");
    // Mardu Scout ({R}{R}; dash {1}{R}) with a Mountain and a Forest.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let engine = engine(&mut t, "dash");
    let scout = t.hand(P0, "Mardu Scout");
    t.battlefield(P0, "Mountain");
    t.battlefield(P0, "Forest");
    cast_with_engine(&mut t, engine, scout);
    assert_eq!(tapped_lands(&t), 2);
    t.resolve_all();
    let s = t.named_on_battlefield("Mardu Scout")[0];
    assert!(t.obj_now(s).chars.has_keyword(KeywordKind::Haste));
    // Returned to its owner's hand at the beginning of the next end step.
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_hand(P0, "Mardu Scout"));
}

#[test]
fn a_spell_cast_for_its_awaken_cost_awakens_a_land() {
    cr!("118.9", "608.2g", "702.113a");
    // Coastal Discovery ({3}{U}; awaken 4—{5}{U}): "Draw two cards."
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "awaken");
    for _ in 0..2 {
        t.library_top(P0, "Plains");
    }
    let discovery = t.hand(P0, "Coastal Discovery");
    let islands = t.lands(P0, "Island", 6);
    t.answer_targets(P0, &[Entity::Object(islands[0])]);
    cast_with_engine(&mut t, engine, discovery);
    assert!(islands.iter().all(|i| t.obj_now(*i).tapped));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.counters(islands[0], "+1/+1"), 4);
    assert!(t.obj_now(islands[0]).chars.is(CardType::Creature));
    assert_eq!(t.pt(islands[0]), (4, 4));
}

#[test]
fn a_spell_cast_for_its_emerge_cost_sacrifices_a_creature() {
    cr!("118.9", "608.2g", "702.119a");
    // Wretched Gryff ({7}; emerge {5}{U}) sacrificing Grizzly Bears (mana value 2): {3}{U}.
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "emerge");
    t.library_top(P0, "Plains");
    let gryff = t.hand(P0, "Wretched Gryff");
    let islands = t.lands(P0, "Island", 4);
    t.battlefield(P0, "Grizzly Bears");
    cast_with_engine(&mut t, engine, gryff);
    assert!(islands.iter().all(|i| t.obj_now(*i).tapped));
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Wretched Gryff").len(), 1);
}

#[test]
fn a_spell_cast_for_its_mutate_cost_mutates() {
    cr!("118.9", "608.2g", "702.140a");
    // Gemrazer ({3}{G}; mutate {1}{G}{G}): "Whenever this creature mutates, destroy target
    // artifact or enchantment an opponent controls."
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "mutate");
    let gemrazer = t.hand(P0, "Gemrazer");
    let forests = t.lands(P0, "Forest", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let thopter = t.battlefield(P1, "Ornithopter");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.answer_targets(P0, &[Entity::Object(thopter)]);
    cast_with_engine(&mut t, engine, gemrazer);
    assert!(forests.iter().all(|f| t.obj_now(*f).tapped));
    t.resolve_all();
    // One merged creature with Gemrazer's abilities; its mutate trigger destroyed the
    // Ornithopter.
    let creatures: Vec<ObjectId> =
        t.g.permanents()
            .filter(|o| o.chars.is(CardType::Creature) && o.controller == P0)
            .map(|o| o.id)
            .collect();
    assert_eq!(creatures.len(), 1);
    assert!(t
        .obj_now(creatures[0])
        .chars
        .has_keyword(KeywordKind::Trample));
    assert!(!t.on_battlefield(thopter));
}

#[test]
fn a_spell_cast_for_its_cleave_cost_loses_its_bracketed_words() {
    cr!("118.9", "608.2g", "702.148a");
    // Dig Up ({G}; cleave {1}{B}{B}{G}): "Search your library for a [basic land] card,
    // [reveal it,] put it into your hand, then shuffle."
    let mut t = TestGame::new(2);
    let engine = engine(&mut t, "cleave");
    let bears = t.library_top(P0, "Grizzly Bears");
    let dig = t.hand(P0, "Dig Up");
    t.lands(P0, "Swamp", 2);
    t.lands(P0, "Forest", 2);
    cast_with_engine(&mut t, engine, dig);
    assert_eq!(tapped_lands(&t), 4);
    // Any card can be found.
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
}

#[test]
fn a_spell_cast_for_its_blitz_cost_is_blitzed() {
    cr!("118.9", "608.2g", "702.152a");
    // Riveteers Requisitioner ({1}{R}; blitz {2}{R}): "When this creature dies, create a
    // Treasure token."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let engine = engine(&mut t, "blitz");
    t.library_top(P0, "Plains");
    let req = t.hand(P0, "Riveteers Requisitioner");
    let mountains = t.lands(P0, "Mountain", 3);
    cast_with_engine(&mut t, engine, req);
    assert!(mountains.iter().all(|m| t.obj_now(*m).tapped));
    t.resolve_all();
    let r = t.named_on_battlefield("Riveteers Requisitioner")[0];
    assert!(t.obj_now(r).chars.has_keyword(KeywordKind::Haste));
    // Sacrificed at the beginning of the next end step: it dies, so a Treasure and a card.
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Riveteers Requisitioner"));
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 1);
    assert_eq!(t.hand_size(P0), hand + 1);
}
