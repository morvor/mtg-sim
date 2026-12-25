//! CR 400.7: a card that was cast, put back and cast again was two spells, and a permanent
//! that left and came back isn't the one it was. The only thread between them is the permanent
//! a spell becomes as it resolves (400.7a, 400.7c, 400.7d): "another spell" isn't the
//! permanent's own, and a shield for damage from a permanent spell follows it, but neither
//! goes on to what the card becomes after that.

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P1 returns the spell `s` of P0 to its owner's hand with Remand.
fn remand(t: &mut TestGame, s: ObjectId) -> ObjectId {
    t.lands(P1, "Island", 2);
    let remand = t.hand(P1, "Remand");
    t.cast(P1, remand).target(s).go();
    t.resolve();
    let card = t.g.current(s);
    assert!(
        matches!(t.zone(card), object::Zone::Hand(_)),
        "back in hand"
    );
    card
}

#[test]
fn a_card_cast_again_was_another_spell_the_first_time() {
    cr!("400.7", "601.2f", "608.2c");
    ruling!(
        "Slick Sequence",
        "The other spell may be one that was countered or didn’t resolve for some reason"
    );
    // "If you've cast another spell this turn, draw a card."
    let mut t = TestGame::new(2);
    t.lands(P0, "Volcanic Island", 4);
    let slick = t.hand(P0, "Slick Sequence");
    let first = t.cast(P0, slick).target(P1).go();
    let card = remand(&mut t, first);
    t.cast(P0, card).target(P1).go();
    t.resolve_all();
    assert_eq!((t.life(P1), t.hand_size(P0)), (18, 1));
    // "This spell costs {2} less to cast if you've cast another spell this turn."
    let mut t = TestGame::new(2);
    let islands = t.lands(P0, "Island", 8);
    let focus = t.hand(P0, "Focus the Mind");
    let first = t.cast(P0, focus).go();
    let card = remand(&mut t, first);
    let tapped = |t: &TestGame| islands.iter().filter(|i| t.g.obj(**i).tapped).count();
    assert_eq!(tapped(&t), 5);
    t.cast(P0, card).go();
    assert_eq!(tapped(&t), 8);
}

#[test]
fn a_permanent_that_came_back_counts_the_spell_it_was_cast_as() {
    cr!("400.7", "400.7d", "608.2c");
    ruling!(
        "Dream Thief",
        "its ability will still check whether you've cast a blue spell this turn, even though you didn't cast Dream Thief itself as a spell."
    );
    ruling!(
        "Cloudshift",
        "Once the exiled permanent returns, it's considered a new object with no relation to the object that it was."
    );
    // "When ~ enters, draw a card if you've cast another blue spell this turn."
    let mut t = TestGame::new(2);
    t.lands(P0, "Tundra", 4);
    let thief = t.hand(P0, "Dream Thief");
    let cloudshift = t.hand(P0, "Cloudshift");
    let thief = t.cast(P0, thief).go();
    t.resolve_all();
    // The spell that became this permanent isn't another one.
    assert_eq!(t.hand_size(P0), 1);
    let thief = t.g.current(thief);
    t.cast(P0, cloudshift).target(thief).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(thief)));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn a_shield_for_a_permanent_spell_doesnt_follow_its_card() {
    cr!("400.7", "400.7c", "609.7a");
    let attacked_for = |remanded: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.lands(P0, "Mountain", 2);
        t.lands(P1, "Plains", 1);
        let circle = t.battlefield(P1, "Circle of Protection: Red");
        let goblin = t.hand(P0, "Raging Goblin");
        let mut spell = t.cast(P0, goblin).go();
        // "The next time a red source of your choice would deal damage to you this turn,
        // prevent that damage."
        t.answer_choose(P1, &[Entity::Object(spell)]);
        t.activate(P1, circle, 0, &[]).unwrap();
        t.resolve();
        if remanded {
            let card = remand(&mut t, spell);
            spell = t.cast(P0, card).go();
        }
        t.resolve_all();
        let goblin = t.g.current(spell);
        assert!(t.on_battlefield(goblin));
        t.attack(&[(goblin, Entity::Player(P1))], &[]);
        t.life(P1)
    };
    // The permanent the spell became is the source chosen; the one its card became later isn't.
    assert_eq!(attacked_for(false), 20);
    assert_eq!(attacked_for(true), 19);
}

#[test]
fn a_creature_that_came_back_wasnt_turned_face_up() {
    cr!("400.7", "702.37e", "708.8");
    // Kaust: "Whenever a creature you control that was turned face up this turn deals combat
    // damage to a player, draw a card."
    let cards_for = |shifted: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Kaust, Eyes of the Glade");
        t.battlefield(P0, "Fervor");
        t.lands(P0, "Plateau", 7);
        let craghorn = t.hand(P0, "Battering Craghorn");
        let craghorn = t
            .cast(P0, craghorn)
            .method(object::CastMethod::FaceDown(KeywordKind::Morph))
            .go();
        t.resolve_all();
        let mut craghorn = t.g.current(craghorn);
        t.g.perform_action(
            P0,
            decision::Action::Special(decision::SpecialAction::TurnFaceUp { obj: craghorn }),
        )
        .unwrap();
        t.settle();
        assert_eq!(t.pt(craghorn), (3, 1));
        if shifted {
            let cloudshift = t.hand(P0, "Cloudshift");
            t.cast(P0, cloudshift).target(craghorn).go();
            t.resolve_all();
            craghorn = t.g.current(craghorn);
        }
        let hand = t.hand_size(P0);
        t.attack(&[(craghorn, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert_eq!(t.life(P1), 17);
        t.hand_size(P0) - hand
    };
    assert_eq!(cards_for(false), 1);
    assert_eq!(cards_for(true), 0);
}
