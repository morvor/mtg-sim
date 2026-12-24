//! "If you cast it", "if you cast it from your hand", "if you cast this spell during your main
//! phase": who cast it, and from whose zone.

use crate::r614_audit_common::{cast, cast_resolve, mana_for, supported};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `thief` takes `spell` with Aethersnatch.
fn snatch(t: &mut TestGame, thief: PlayerId, spell: ObjectId) {
    cast(t, thief, "Aethersnatch", &[ob(spell)]);
    t.resolve();
    assert_eq!(t.obj(spell).controller, thief);
}

fn tapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.tapped && o.is(CardType::Land))
        .count()
}

/// "Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere
/// other than your hand, it gets +2/+0 and gains haste until end of turn."
#[test]
fn alex_wilder_who_wasnt_cast_sees_what_you_cast_from_your_graveyard() {
    cr!("603.4", "601.2a");
    supported("Alex Wilder, Runaway");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Alex Wilder, Runaway");
    t.battlefield(P0, "Walking Corpse");
    t.set_step(P0, Step::PrecombatMain);
    let g = t.graveyard(P0, "Gravecrawler");
    t.lands(P0, "Swamp", 1);
    let spell = t.cast(P0, g).go();
    t.resolve_all();
    assert_eq!(t.pt(t.g.current(spell)), (4, 1), "{}", t.dump_log());
}

#[test]
fn alex_wilder_you_cast_doesnt_see_what_an_opponent_cast() {
    cr!("603.4", "608.3a");
    supported("Alex Wilder, Runaway");
    for alex_cast in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if alex_cast {
            cast_resolve(&mut t, P0, "Alex Wilder, Runaway", &[]);
        } else {
            t.battlefield(P0, "Alex Wilder, Runaway");
        }
        t.set_step(P1, Step::PrecombatMain);
        t.battlefield(P1, "Walking Corpse");
        let g = t.graveyard(P1, "Gravecrawler");
        t.lands(P1, "Swamp", 1);
        let spell = t.cast(P1, g).go();
        snatch(&mut t, P0, spell);
        t.resolve_all();
        let now = t.g.current(spell);
        assert_eq!(t.obj(now).controller, P0);
        assert_eq!(
            t.pt(now),
            (2, 1),
            "Alex cast: {alex_cast}\n{}",
            t.dump_log()
        );
    }
}

/// "Draw two cards. Addendum — If you cast this spell during your main phase, you gain 2
/// life."
#[test]
fn a_player_who_took_an_addendum_spell_didnt_cast_it() {
    cr!("207.2c", "608.2c", "109.5");
    ruling!(
        "Commandeer",
        "Any instance of \"you\" in that spell's text now refers to you"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = cast(&mut t, P0, "Sphinx's Insight", &[]);
    snatch(&mut t, P1, spell);
    let hand = t.hand_size(P1);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 2);
    assert_eq!((t.life(P0), t.life(P1)), (20, 20), "{}", t.dump_log());
}

/// "When this Aura enters, if you cast it during your main phase, enchanted creature gains
/// lifelink until end of turn." (Enchant creature you control.)
#[test]
fn a_player_who_took_sentinels_mark_didnt_cast_it() {
    cr!("603.4", "608.3a");
    supported("Sentinel's Mark");
    for take in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mine = t.battlefield(P0, "Hill Giant");
        let theirs = t.battlefield(P1, "Gray Ogre");
        let spell = cast(&mut t, P0, "Sentinel's Mark", &[ob(mine)]);
        if take {
            t.answer_yes(P1, true);
            cast(&mut t, P1, "Aethersnatch", &[ob(spell)]);
            t.answer_choose(P1, &[ob(theirs)]);
            t.answer_targets(P1, &[ob(theirs)]);
            t.resolve();
        }
        t.resolve();
        let mark = t.g.current(spell);
        assert!(t.on_battlefield(mark), "take {take}\n{}", t.dump_log());
        assert_eq!(
            t.obj(mark).attached_to,
            Some(ob(if take { theirs } else { mine })),
            "{}",
            t.dump_log()
        );
        assert_eq!(
            t.g.stack.len(),
            usize::from(!take),
            "take {take}\n{}",
            t.dump_log()
        );
    }
}

/// "When Zacama enters, if you cast it, untap all lands you control."
#[test]
fn blinked_isnt_cast() {
    cr!("400.7", "603.4");
    supported("Cloudshift");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let z = cast_resolve(&mut t, P0, "Zacama, Primal Calamity", &[]);
    assert_eq!(tapped_lands(&t, P0), 0, "{}", t.dump_log());
    let z = t.g.current(z);
    cast_resolve(&mut t, P0, "Cloudshift", &[ob(z)]);
    assert_eq!(tapped_lands(&t, P0), 1, "{}", t.dump_log());
}

#[test]
fn control_changed_before_the_trigger_resolves() {
    cr!("603.3a", "603.4");
    supported("Ray of Command");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let z = cast(&mut t, P0, "Zacama, Primal Calamity", &[]);
    t.resolve();
    assert_eq!(t.g.stack.len(), 1, "{}", t.dump_log());
    let z = t.g.current(z);
    cast(&mut t, P1, "Ray of Command", &[ob(z)]);
    t.resolve();
    assert_eq!(t.obj(z).controller, P1);
    assert!(tapped_lands(&t, P0) > 0);
    t.resolve_all();
    assert_eq!(tapped_lands(&t, P0), 0, "{}", t.dump_log());
}

#[test]
fn a_copy_of_a_permanent_spell_isnt_cast() {
    cr!("707.10", "608.3f");
    // "When this creature enters, if you cast it, discover 3."
    supported("Geological Appraiser");
    supported("Double Major");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for _ in 0..4 {
        t.library_top(P0, "Forest");
    }
    let spell = cast(&mut t, P0, "Geological Appraiser", &[]);
    cast(&mut t, P0, "Double Major", &[ob(spell)]);
    t.resolve();
    // The copy enters as a token: no trigger.
    t.resolve();
    assert_eq!(t.named_on_battlefield("Geological Appraiser").len(), 1);
    assert_eq!(t.g.stack.len(), 1, "{}", t.dump_log());
    // The card: a trigger.
    t.resolve();
    assert_eq!(t.named_on_battlefield("Geological Appraiser").len(), 2);
    assert_eq!(t.g.stack.len(), 1, "{}", t.dump_log());
}

#[test]
fn an_opponents_card_you_cast() {
    cr!("601.2a", "603.4");
    supported("Hostage Taker");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let theirs = t.battlefield(P1, "Zacama, Primal Calamity");
    let taker = cast(&mut t, P0, "Hostage Taker", &[]);
    t.answer_targets(P0, &[ob(theirs)]);
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(taker)));
    let card = t.g.current(theirs);
    assert_eq!(t.zone(card), Zone::Exile);
    mana_for(&mut t, P0, "Zacama, Primal Calamity");
    t.cast(P0, card).go();
    t.resolve_all();
    assert_eq!(t.obj_now(card).controller, P0);
    assert_eq!(tapped_lands(&t, P0), 0, "{}", t.dump_log());
}

#[test]
fn cast_while_another_player_controls_you() {
    cr!("724.3", "603.4");
    let mut t = TestGame::new(2);
    supported("Mindslaver");
    let slaver = t.battlefield(P1, "Mindslaver");
    t.lands(P1, "Wastes", 4);
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, slaver, 0, &[Entity::Player(P0)]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Zacama, Primal Calamity", &[]);
    assert_eq!(tapped_lands(&t, P0), 0, "{}", t.dump_log());
}

#[test]
fn a_creature_taken_as_it_enters_or_on_the_stack_gets_no_counters_for_casting_it() {
    cr!("614.12", "608.3a");
    supported("Gather Specimens");
    // "This creature enters with eight revival counters on it if you cast it."
    supported("Nine-Lives Familiar");
    let counters = |t: &TestGame, id: ObjectId| -> u32 { t.obj_now(id).counters.values().sum() };
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let c = cast_resolve(&mut t, P0, "Nine-Lives Familiar", &[]);
    assert_eq!(counters(&t, c), 8, "{}", t.dump_log());
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let c = cast(&mut t, P0, "Nine-Lives Familiar", &[]);
    cast(&mut t, P1, "Gather Specimens", &[]);
    t.resolve_all();
    assert_eq!(t.obj_now(c).controller, P1);
    assert_eq!(counters(&t, c), 0, "{}", t.dump_log());
    // The spell taken.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let c = cast(&mut t, P0, "Nine-Lives Familiar", &[]);
    snatch(&mut t, P1, c);
    t.resolve_all();
    assert_eq!(t.obj_now(c).controller, P1);
    assert_eq!(counters(&t, c), 0, "{}", t.dump_log());
}

/// "Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it
/// gains haste until your next turn."
#[test]
fn chainer_sees_a_taken_spell_as_not_cast() {
    cr!("603.4", "608.3a");
    supported("Chainer, Nightmare Adept");
    for take in [false, true] {
        let mut t = TestGame::new(2);
        let (caster, owner) = if take { (P0, P1) } else { (P1, P1) };
        t.battlefield(owner, "Chainer, Nightmare Adept");
        t.set_step(caster, Step::PrecombatMain);
        let c = cast(&mut t, caster, "Hill Giant", &[]);
        if take {
            snatch(&mut t, P1, c);
        }
        t.resolve_all();
        let now = t.g.current(c);
        assert_eq!(t.obj(now).controller, P1);
        assert_eq!(
            t.obj(now).chars.has_keyword(KeywordKind::Haste),
            take,
            "{}",
            t.dump_log()
        );
    }
}

/// "This creature enters with three +1/+1 counters on it if you didn't cast it from your
/// hand."
#[test]
fn epochrasite_taken_on_the_stack_enters_with_counters() {
    cr!("614.12", "608.3a");
    supported("Epochrasite");
    for take in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let c = cast(&mut t, P0, "Epochrasite", &[]);
        if take {
            snatch(&mut t, P1, c);
        }
        t.resolve_all();
        let n = if take { 3 } else { 0 };
        assert_eq!(t.pt(t.g.current(c)), (1 + n, 1 + n), "{}", t.dump_log());
    }
    let mut t = TestGame::new(2);
    let c = t.enter(P0, "Epochrasite");
    assert_eq!(t.pt(t.g.current(c)), (4, 4));
}

#[test]
fn clone_of_an_avatar_you_cast_from_your_hand() {
    cr!("707.2", "603.4");
    ruling!(
        "Wakening Sun's Avatar",
        "If you cast a creature spell that enters the battlefield as a copy of Wakening Sun's Avatar, such as Clone"
    );
    supported("Wakening Sun's Avatar");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let avatar = t.battlefield(P1, "Wakening Sun's Avatar");
    let ogre = t.battlefield(P1, "Gray Ogre");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(avatar)]);
    cast_resolve(&mut t, P0, "Clone", &[]);
    assert_eq!(
        t.named_on_battlefield("Wakening Sun's Avatar").len(),
        2,
        "{}",
        t.dump_log()
    );
    assert!(!t.on_battlefield(ogre), "{}", t.dump_log());
}

/// "Whenever a creature you control enters, if you cast it from your hand, you may search
/// your library ..." and "Whenever a creature you control enters, if you cast it, destroy
/// that creature, then create a 2/2 black Zombie Druid creature token."
#[test]
fn wild_pair_and_sibsig_ceremony() {
    cr!("603.4", "608.3a");
    for name in ["Wild Pair", "The Sibsig Ceremony"] {
        supported(name);
        for take in [false, true] {
            let mut t = TestGame::new(2);
            let caster = if take { P0 } else { P1 };
            t.battlefield(P1, name);
            t.set_step(caster, Step::PrecombatMain);
            let c = cast(&mut t, caster, "Hill Giant", &[]);
            if take {
                snatch(&mut t, P1, c);
            }
            t.resolve();
            assert_eq!(t.obj_now(c).controller, P1);
            assert_eq!(
                t.g.stack.len(),
                usize::from(!take),
                "{name} {take}\n{}",
                t.dump_log()
            );
        }
    }
}

/// Prized Amalgam: "Whenever a creature enters, if it entered from your graveyard or you cast
/// it from your graveyard, return this card from your graveyard to the battlefield tapped at
/// the beginning of the next end step." Whoever controls the creature.
#[test]
fn prized_amalgam_sees_what_its_owner_cast_though_another_player_took_it() {
    cr!("603.4", "608.3a");
    supported("Prized Amalgam");
    for take in [false, true] {
        let mut t = TestGame::new(2);
        t.graveyard(P0, "Prized Amalgam");
        t.battlefield(P0, "Walking Corpse");
        t.set_step(P0, Step::PrecombatMain);
        let g = t.graveyard(P0, "Gravecrawler");
        t.lands(P0, "Swamp", 1);
        let spell = t.cast(P0, g).go();
        if take {
            snatch(&mut t, P1, spell);
        }
        t.resolve();
        assert_eq!(t.obj_now(spell).controller, if take { P1 } else { P0 });
        assert_eq!(t.g.stack.len(), 1, "{take}\n{}", t.dump_log());
    }
    // An opponent's own graveyard: not P0's.
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Prized Amalgam");
    t.battlefield(P1, "Walking Corpse");
    t.set_step(P1, Step::PrecombatMain);
    let g = t.graveyard(P1, "Gravecrawler");
    t.lands(P1, "Swamp", 1);
    t.cast(P1, g).go();
    t.resolve();
    assert_eq!(t.g.stack.len(), 0, "{}", t.dump_log());
}

#[test]
fn cast_from_an_opponents_hand_isnt_from_your_hand() {
    cr!("603.4", "601.2a");
    ruling!(
        "Virulent Swipe",
        "or from your opponent\u{2019}s hand due to Sen Triplets"
    );
    supported("Sen Triplets");
    // "When this creature enters, if you cast it from your hand, destroy all non-Dinosaur
    // creatures."
    supported("Wakening Sun's Avatar");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Sen Triplets");
    let ogre = t.battlefield(P1, "Gray Ogre");
    let theirs = t.hand(P1, "Wakening Sun's Avatar");
    t.advance_to(P0, Step::Upkeep);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    mana_for(&mut t, P0, "Wakening Sun's Avatar");
    let spell = t.cast(P0, theirs).go();
    t.resolve_all();
    assert_eq!(t.obj_now(spell).controller, P0);
    assert!(t.on_battlefield(ogre), "{}", t.dump_log());
}

/// "When this creature enters, if it entered from your graveyard or you cast it from your
/// graveyard, exile it. If you do, create a 5/5 black Demon creature token with flying."
#[test]
fn cast_from_an_opponents_graveyard_isnt_from_your_graveyard() {
    cr!("603.4", "601.2a");
    supported("Tinybones, the Pickpocket");
    supported("Archfiend's Vessel");
    let mut t = TestGame::new(2);
    let tiny = t.battlefield(P0, "Tinybones, the Pickpocket");
    let theirs = t.graveyard(P1, "Archfiend's Vessel");
    t.lands(P0, "Swamp", 1);
    t.answer_targets(P0, &[ob(theirs)]);
    t.answer_yes(P0, true);
    t.set_step(P0, Step::CombatDamage);
    t.g.deal_damage(tiny, Entity::Player(P1), 1, true);
    t.resolve_all();
    let now = t.g.current(theirs);
    println!("{}", t.dump_log());
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert_eq!(t.obj(now).controller, P0);
}
