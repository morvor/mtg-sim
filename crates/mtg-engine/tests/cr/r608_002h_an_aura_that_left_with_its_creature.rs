//! CR 608.2h, 113.7a: an Aura's "when enchanted creature dies" ability uses the Aura's last
//! known information, though it can also find the card in the graveyard (CR 400.7f).

use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::types::Color;
use mtg_engine::*;

/// `owner`'s `name`, which P0 controls, on a new creature of P1's, with two counters of `kind`.
fn aura(t: &mut TestGame, owner: PlayerId, name: &str, kind: &str) -> ObjectId {
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = t.battlefield(owner, name);
    t.g.objects[aura.0 as usize].controller = P0;
    t.g.objects[aura.0 as usize].base_controller = P0;
    assert!(t.g.attach(aura, Entity::Object(bears)));
    t.g.add_counters(Entity::Object(aura), kind, 2, None);
    t.settle();
    bears
}

#[test]
fn the_counters_on_the_aura_are_those_it_had() {
    cr!("608.2h", "603.10a", "704.5m");
    let mut t = TestGame::new(2);
    let bears = aura(&mut t, P0, "Private Research", "page");
    let hand = t.g.player(P0).hand.len();
    t.g.destroy(bears, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Private Research"));
    assert_eq!(t.g.player(P0).hand.len(), hand + 2);
}

#[test]
fn the_aura_deals_the_damage_as_it_last_existed() {
    cr!("608.2h", "113.7a");
    // "If a red source you control would deal damage to an opponent ..., it deals that much
    // damage plus 2 instead.": P0 controlled the Aura that is now in P1's graveyard.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Torbran, Thane of Red Fell");
    let bears = aura(&mut t, P1, "Incendiary", "fuse");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.g.destroy(bears, None);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Incendiary"));
    assert_eq!(t.life(P1), 20 - 4);
}

#[test]
fn the_aura_card_that_moved_on_doesnt_change_what_it_was() {
    cr!("608.2h", "603.6e", "400.7");
    // P0's Aura is put into exile instead of P0's graveyard (P1's Leyline of the Void: P1's
    // creature still dies), or its card is exiled from there before the ability resolves, or
    // it's back on the battlefield by then, without counters.
    for case in 0..3 {
        let mut t = TestGame::new(2);
        let bears = aura(&mut t, P0, "Private Research", "page");
        let other = t.battlefield(P1, "Hill Giant");
        if case == 0 {
            t.battlefield(P1, "Leyline of the Void");
        }
        let hand = t.hand_size(P0);
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.in_graveyard(P0, "Private Research"), case != 0);
        let card = t.g.player(P0).graveyard.first().copied();
        match case {
            0 => {}
            1 => {
                let cremate = t.hand(P1, "Cremate");
                t.lands(P1, "Swamp", 1);
                t.cast(P1, cremate).target(card.unwrap()).go();
                t.resolve();
            }
            _ => {
                let to = object::Zone::Battlefield;
                let cause = events::MoveCause::Effect;
                let back = t.g.move_object(card.unwrap(), to, cause, Some(P0)).unwrap();
                t.settle();
                assert_eq!(t.obj(back).attached_to, Some(Entity::Object(other)));
                assert_eq!(t.counters(back, "page"), 0);
            }
        }
        assert_eq!(t.in_exile("Private Research"), case != 2);
        assert_eq!((t.stack_len(), t.hand_size(P0)), (1, hand));
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + 2, "case {case}");
    }
}

#[test]
fn a_token_aura_is_known_as_it_was() {
    cr!("608.2h", "111.7");
    // A token that's a copy of the Aura ceases to exist.
    let mut t = TestGame::new(2);
    aura(&mut t, P0, "Private Research", "page");
    let giant = t.battlefield(P1, "Hill Giant");
    let yenna = t.battlefield(P0, "Yenna, Redtooth Regent");
    t.lands(P0, "Forest", 2);
    t.set_step(P0, turn::Step::PrecombatMain);
    let printed = t.named_on_battlefield("Private Research")[0];
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.activate(P0, yenna, 0, &[Entity::Object(printed)])
        .unwrap();
    t.resolve_all();
    let all = t.named_on_battlefield("Private Research");
    let token = all.into_iter().find(|o| *o != printed).unwrap();
    assert_eq!(t.obj(token).attached_to, Some(Entity::Object(giant)));
    t.g.add_counters(Entity::Object(token), "page", 3, None);
    let hand = t.hand_size(P0);
    t.g.destroy(giant, None);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Private Research"), [printed]);
    assert!(!t.in_graveyard(P0, "Private Research"));
    assert_eq!(t.hand_size(P0), hand + 3);
}

#[test]
fn the_auras_color_is_the_one_it_had() {
    cr!("608.2h", "113.7a", "702.16b");
    // Incendiary (red) deals 2 damage to any target. Torbran: "If a red source you control
    // would deal damage to an opponent or a permanent an opponent controls, it deals that much
    // damage plus 2 instead." A creature with protection from its color can't be its target
    // (Silver Knight: from red; White Knight: from black).
    for black in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Torbran, Thane of Red Fell");
        let bears = aura(&mut t, P0, "Incendiary", "fuse");
        let silver = t.battlefield(P1, "Silver Knight");
        let white = t.battlefield(P1, "White Knight");
        let giant = t.battlefield(P1, "Serra Angel");
        let card = t.named_on_battlefield("Incendiary")[0];
        if black {
            let lace = t.hand(P0, "Deathlace");
            t.lands(P0, "Swamp", 1);
            t.cast(P0, lace).target(card).go();
            t.resolve();
        }
        let from = t.asked().len();
        t.answer_targets(P0, &[Entity::Object(giant)]);
        t.g.destroy(bears, None);
        t.settle();
        // The card in the graveyard is red again.
        let card = t.g.current(card);
        assert_eq!(t.zone(card), object::Zone::Graveyard(P0));
        assert!(t.obj(card).chars.colors.contains(Color::Red));
        let could = t
            .offered_since(from)
            .into_iter()
            .find_map(|(_, d)| match d {
                Decision::ChooseTargets { candidates, .. } => Some(candidates),
                _ => None,
            });
        let could = could.unwrap();
        assert_eq!(could.contains(&Entity::Object(silver)), black);
        assert_eq!(could.contains(&Entity::Object(white)), !black);
        t.resolve_all();
        assert_eq!(t.obj(giant).damage, if black { 2 } else { 4 });
    }
}

#[test]
fn an_aura_that_had_deathtouch_deals_damage_with_deathtouch() {
    cr!("608.2h", "113.7a", "702.2e");
    // Teyo: "target permanent you control gains deathtouch until end of turn."
    for (touch, player) in [(false, false), (true, false), (true, true)] {
        let mut t = TestGame::new(2);
        let bears = aura(&mut t, P0, "Incendiary", "fuse");
        let angel = t.battlefield(P1, "Serra Angel");
        if touch {
            let card = t.named_on_battlefield("Incendiary")[0];
            t.answer_targets(P0, &[Entity::Object(card)]);
            t.enter(P0, "Teyo, Diamondblade Mage");
            t.settle();
            t.resolve();
        }
        let to = if player {
            Entity::Player(P1)
        } else {
            Entity::Object(angel)
        };
        t.answer_targets(P0, &[to]);
        t.g.destroy(bears, None);
        t.resolve_all();
        assert_eq!(t.life(P1), if player { 18 } else { 20 });
        assert_eq!(t.in_graveyard(P1, "Serra Angel"), touch && !player);
        if !touch {
            assert_eq!(t.obj(angel).damage, 2);
        }
    }
}
