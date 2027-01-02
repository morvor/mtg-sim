//! CR 118.12: "[Do something]. If you do, [effect]" with a mandatory action made of two
//! instructions, "sacrifice it and attach this Aura to a creature you control" (Breath of Fury),
//! whose first can't be done: the action isn't started, so the second isn't done either and "if
//! you do" is false (register `mandatory-action-with-a-first-half-that-cant-be-done`). Its
//! ruling's case, where the sacrifice is done and no creature is left to attach the Aura to, is
//! tested in `rulings/r_p209_damage.rs`.

use crate::r300_common::mana_for;
use crate::r603_audit_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's Grizzly Bears, enchanted by Breath of Fury, have dealt combat damage to P1, and its
/// trigger is on the stack. P0 also has a tapped Hill Giant and a tapped Memnite.
struct Fury {
    t: TestGame,
    bears: ObjectId,
    giant: ObjectId,
    memnite: ObjectId,
    fury: ObjectId,
}

fn fury_triggers(suit: bool) -> Fury {
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let memnite = t.battlefield(P0, "Memnite");
    let fury = t.battlefield(P0, "Breath of Fury");
    assert!(t.g.attach(fury, Entity::Object(bears)));
    if suit {
        // Assault Suit: "Equipped creature gets +2/+2, has haste, can't attack you or
        // planeswalkers you control, and can't be sacrificed."
        let suit = t.battlefield(P0, "Assault Suit");
        assert!(t.g.attach(suit, Entity::Object(bears)));
    }
    t.g.tap(giant);
    t.g.tap(memnite);
    t.set_step(P0, Step::BeginningOfCombat);
    let attack = Answer::Attackers(vec![(bears, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P1), if suit { 16 } else { 18 });
    assert_eq!(t.stack_len(), 1);
    Fury {
        t,
        bears,
        giant,
        memnite,
        fury,
    }
}

fn attached(f: &Fury) -> Option<Entity> {
    f.t.on_battlefield(f.fury)
        .then(|| f.t.obj_now(f.fury).attached_to)
        .flatten()
}

/// Whether P0's creatures were untapped and there will be another combat phase, both or neither.
fn if_you_do(f: &Fury) -> bool {
    let untapped = !f.t.obj_now(f.memnite).tapped;
    let combat = f.t.g.turn.schedule.contains(&Step::DeclareAttackers);
    assert_eq!(untapped, combat);
    combat
}

#[test]
fn an_aura_isnt_moved_if_its_creature_cant_be_sacrificed_first() {
    cr!("118.12");
    interp!("mandatory-action-with-a-first-half-that-cant-be-done");
    ruling!(
        "Assault Suit",
        "If an effect instructs you to sacrifice it, you can't and it remains on the battlefield."
    );
    supported("Breath of Fury");
    // Breath of Fury: "When enchanted creature deals combat damage to a player, sacrifice it and
    // attach this Aura to a creature you control. If you do, untap all creatures you control and
    // after this phase, there is an additional combat phase."
    for suit in [false, true] {
        let mut f = fury_triggers(suit);
        f.t.answer_choose(P0, &[Entity::Object(f.giant)]);
        f.t.resolve_all();
        assert_eq!(f.t.on_battlefield(f.bears), suit);
        let on = if suit { f.bears } else { f.giant };
        assert_eq!(attached(&f), Some(Entity::Object(on)));
        assert_eq!(if_you_do(&f), !suit);
    }
}

#[test]
fn an_aura_moved_in_response_stays_there_if_the_creature_that_dealt_damage_is_gone() {
    cr!("118.12");
    interp!("mandatory-action-with-a-first-half-that-cant-be-done");
    supported("Simic Guildmage");
    // Simic Guildmage: "{1}{U}: Attach target Aura attached to a permanent to another permanent
    // with the same controller." P0 moves the Aura to Hill Giant while the trigger is on the
    // stack. "It" is still the creature that dealt damage: sacrificed if it's there, and if it
    // isn't (Unsummon), nothing is done.
    for gone in [false, true] {
        let mut f = fury_triggers(false);
        let guildmage = f.t.battlefield(P0, "Simic Guildmage");
        mana_for(&mut f.t, P0, "{1}{U}");
        f.t.answer_choose(P0, &[Entity::Object(f.giant)]);
        f.t.activate(P0, guildmage, 1, &[Entity::Object(f.fury)])
            .expect("the Aura can be moved");
        f.t.resolve_top();
        assert_eq!(attached(&f), Some(Entity::Object(f.giant)));
        if gone {
            mana_for(&mut f.t, P0, "{U}");
            let unsummon = f.t.hand(P0, "Unsummon");
            f.t.cast(P0, unsummon).target(f.bears).go();
            f.t.resolve_top();
        }
        assert_eq!(f.t.stack_len(), 1);
        f.t.answer_choose(P0, &[Entity::Object(f.memnite)]);
        f.t.resolve_all();
        assert!(!f.t.on_battlefield(f.bears));
        assert!(f.t.on_battlefield(f.giant));
        let on = if gone { f.giant } else { f.memnite };
        assert_eq!(attached(&f), Some(Entity::Object(on)), "gone: {gone}");
        assert_eq!(if_you_do(&f), !gone, "gone: {gone}");
    }
}

/// A creature exiled instead of going to the graveyard was sacrificed all the same. Rest in Peace:
/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
#[test]
fn an_aura_is_moved_though_its_creature_is_exiled_as_its_sacrificed() {
    cr!("118.12", "614.6");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    let mut f = fury_triggers(false);
    f.t.battlefield(P1, "Rest in Peace");
    f.t.answer_choose(P0, &[Entity::Object(f.giant)]);
    f.t.resolve_all();
    assert!(f.t.in_exile("Grizzly Bears"));
    assert_eq!(attached(&f), Some(Entity::Object(f.giant)));
    assert!(if_you_do(&f));
}
