//! CR 109.2, 109.2b: alternatives of a static ability's affected objects in different zones
//! ("Noble creatures you control and Lesson spells you control": permanents and spells)
//! keep each to its own zone when a qualifier shared by both is outside them.

use mtg_engine::ability::*;
use mtg_engine::card::card;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::CardType;
use mtg_engine::*;

#[test]
fn alternatives_under_a_shared_qualifier_each_apply_in_their_own_zone() {
    cr!("109.2", "109.2b", "611.3a");
    // Hand-built: Lo and Li, Twin Tutors' static ability with "you control" shared by both
    // alternatives, `And([ControlledBy(You), Or([Noble creature, Lesson spell])])` ("Noble
    // creatures and Lesson spells you control have lifelink"). The compiler distributes a
    // shared qualifier into each alternative (Lo and Li's own text compiles to
    // `Or([And([Noble, creature, you control]), And([Lesson, spell, you control])])`), and no
    // card in the pool compiles to a static ability with alternatives in different zones
    // inside an `And` (checked by compiling every paper card).
    let shared = Filter::And(vec![
        Filter::ControlledBy(PlayerRel::You),
        Filter::Or(vec![
            Filter::And(vec![
                Filter::Subtype("Noble".into()),
                Filter::Type(CardType::Creature),
            ]),
            Filter::And(vec![
                Filter::Subtype("Lesson".into()),
                Filter::SpellOnStack,
            ]),
        ]),
    ]);
    let mut def = (*card("Lo and Li, Twin Tutors")).clone();
    let mut replaced = 0;
    for a in def.faces[0].chars.abilities.iter_mut() {
        let mut x = (**a).clone();
        if let AbilityKind::Static(s) = &mut x.kind {
            if let StaticEffect::Continuous { affected, .. } = &mut s.effect {
                assert!(matches!(affected, Filter::Or(_)), "{affected:?}");
                *affected = shared.clone();
                replaced += 1;
            }
        }
        *a = std::sync::Arc::new(x);
    }
    assert_eq!(replaced, 1);
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let lifelink = |t: &TestGame, id: ObjectId| t.obj_now(id).has_keyword(KeywordKind::Lifelink);
    // A Noble creature spell: not a Noble creature (a permanent), not a Lesson spell.
    let a = t.hand(P0, "Arwen, Mortal Queen");
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Plains", 1);
    let arwen = t.cast(P0, a).go();
    assert_eq!(t.zone(arwen), Zone::Stack);
    assert!(!lifelink(&t, arwen), "a Noble creature spell");
    t.resolve_all();
    let arwen = t.g.current(arwen);
    assert!(t.on_battlefield(arwen));
    assert!(lifelink(&t, arwen), "a Noble creature");
    // A Lesson spell has it on the stack; the Lesson card in hand doesn't.
    let c = t.hand(P0, "Start from Scratch");
    let other = t.hand(P0, "Start from Scratch");
    t.lands(P0, "Mountain", 3);
    let lesson = t.cast(P0, c).modes(&[0]).target(Entity::Player(P1)).go();
    assert_eq!(t.zone(lesson), Zone::Stack);
    assert!(lifelink(&t, lesson), "a Lesson spell");
    assert!(!lifelink(&t, other), "a Lesson card in hand");
    // An opponent's Noble creature: the shared qualifier (the only "you control" now).
    let theirs = t.battlefield(P1, "Arwen, Mortal Queen");
    assert!(!lifelink(&t, theirs));
}
