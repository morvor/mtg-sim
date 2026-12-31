//! Replacement and prevention effects (CR 614-616): whose untap step they speak of, the order of
//! what they add to an instruction's steps, what's left of them when a copy of a spell, a player
//! or the prevention itself is gone.

use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// "If this creature would untap during your untap step, ...": not as Seedborn Muse untaps it
/// during another player's.
#[test]
fn bewitching_leechcraft_is_about_your_untap_step() {
    cr!("614.1a", "502.3");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Island", 2);
    let leech = t.hand(P1, "Bewitching Leechcraft");
    t.set_step(P1, Step::PrecombatMain);
    t.cast(P1, leech).target(giant).go();
    t.resolve_all();
    assert!(t.obj_now(giant).tapped);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.obj_now(giant).tapped, "it has no +1/+1 counter");
    t.battlefield(P0, "Seedborn Muse");
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.obj_now(giant).tapped);
}

/// "If damage would be dealt to this creature, prevent that damage. When damage is prevented
/// this way, ...": none is while damage can't be prevented (CR 615.12), and the damage is dealt.
#[test]
fn a_prevention_that_prevents_nothing_has_nothing_happen() {
    cr!("615.12", "615.13", "603.12");
    for unpreventable in [false, true] {
        let mut t = TestGame::new(2);
        let vindicator = t.battlefield(P0, "Phyrexian Vindicator");
        if unpreventable {
            t.battlefield(P1, "Spider-Punk");
        }
        t.lands(P1, "Mountain", 1);
        let shock = t.hand(P1, "Shock");
        t.answer_targets(P0, &[P1.into()]);
        t.cast(P1, shock).target(vindicator).go();
        t.resolve_all();
        let life = if unpreventable { 20 } else { 18 };
        assert_eq!(t.life(P1), life);
        assert_eq!(t.obj_now(vindicator).damage > 0, unpreventable);
    }
}

/// "All damage that would be dealt to target creature this turn by a source of your choice is
/// dealt to this creature instead": only that source's.
#[test]
fn oracles_attendants_take_the_damage_of_the_chosen_source() {
    cr!("614.9", "609.7a");
    let mut t = TestGame::new(2);
    let attendants = t.battlefield(P0, "Oracle's Attendants");
    let elephant = t.battlefield(P0, "War Elephant");
    let pinger = t.battlefield(P1, "Prodigal Sorcerer");
    let other = t.battlefield(P1, "Prodigal Pyromancer");
    t.answer_choose(P0, &[pinger.into()]);
    t.activate(P0, attendants, 0, &[elephant.into()]).unwrap();
    t.resolve_all();
    for source in [pinger, other] {
        t.activate(P1, source, 0, &[elephant.into()]).unwrap();
        t.resolve_all();
    }
    assert_eq!(t.obj_now(attendants).damage, 1);
    assert_eq!(t.obj_now(elephant).damage, 1);
}

/// Land Equilibrium has the opponent sacrifice a land as part of putting it onto the
/// battlefield: before the next step of what they're doing.
#[test]
fn a_land_is_sacrificed_before_the_next_step() {
    cr!("614.6", "608.2c");
    ruling!(
        "Land Equilibrium",
        "This effect applies no matter how the land would enter"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Land Equilibrium");
    for land in ["Forest", "Mountain", "Plains", "Swamp"] {
        t.lands(P1, land, 1);
    }
    t.library_top(P1, "Island");
    let borders = t.hand(P1, "Exploding Borders");
    t.set_step(P1, Step::PrecombatMain);
    t.cast(P1, borders).target(P0).go();
    t.resolve_all();
    // Whichever land P1 sacrificed, there are four basic land types as the damage is dealt.
    assert_eq!(t.life(P0), 16, "{}", t.dump_log());
    assert_eq!(t.graveyard_size(P1), 2, "the spell and a land");
}

/// "Instead exile that spell and you may play that card without paying its mana cost": a copy of
/// a spell isn't a card (CR 707.10a).
#[test]
fn a_countered_copy_is_no_card_to_play() {
    cr!("707.10a", "704.5e", "614.6");
    ruling!(
        "Guile",
        "You have the option to cast it immediately upon its exile"
    );
    for copied in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Guile");
        t.lands(P1, "Mountain", 3);
        t.lands(P0, "Island", 2);
        let shock = t.hand(P1, "Shock");
        let shock = t.cast(P1, shock).target(P0).go();
        let mut target = shock;
        if copied {
            t.lands(P1, "Mountain", 2);
            let twin = t.hand(P1, "Reverberate");
            t.cast(P1, twin).target(shock).go();
            t.answer_yes(P1, false);
            t.resolve();
            target = *t.g.stack.last().unwrap();
            assert_ne!(target, shock);
        }
        let counterspell = t.hand(P0, "Counterspell");
        t.cast(P0, counterspell).target(target).go();
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        t.settle();
        // The spell itself is still there when its copy was exiled.
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        t.resolve_all();
        let (p0, p1) = if copied { (18, 20) } else { (20, 18) };
        assert_eq!((t.life(P0), t.life(P1)), (p0, p1));
    }
}

/// The effect of Gather Specimens ends as its controller leaves the game: creatures no longer
/// enter under their control (CR 800.4a).
#[test]
fn a_departed_player_gathers_no_specimens() {
    cr!("800.4a", "614.1a");
    let mut t = TestGame::new(3);
    t.lands(P1, "Island", 6);
    let gather = t.hand(P1, "Gather Specimens");
    t.cast(P1, gather).go();
    t.resolve_all();
    let first = t.enter(P0, "Grizzly Bears");
    assert_eq!(t.obj_now(first).controller, P1);
    t.g.perform_action(P1, mtg_engine::decision::Action::Concede)
        .unwrap();
    t.settle();
    let second = t.enter(P0, "Hill Giant");
    assert_eq!(t.obj_now(second).controller, P0);
    assert!(t.on_battlefield(second));
}

/// "Enchanted creature can't become untapped": it can't be untapped to pay a cost (CR 118.3).
#[test]
fn a_permanent_that_cant_become_untapped_pays_no_cost() {
    cr!("614.17b", "118.3", "701.26b");
    for bound in [false, true] {
        let mut t = TestGame::new(2);
        let explorers = t.battlefield(P0, "Benthic Explorers");
        let land = t.lands(P1, "Forest", 1)[0];
        t.battlefield(P1, "Ashaya, Soul of the Wild");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.tap(bears);
        if bound {
            t.lands(P0, "Island", 2);
            let bind = t.hand(P0, "Blossombind");
            t.cast(P0, bind).target(bears).go();
            t.resolve_all();
        }
        let _ = land;
        assert_eq!(t.activate(P0, explorers, 0, &[]).is_ok(), !bound);
        assert_eq!(t.obj_now(bears).tapped, bound);
    }
}

/// All mana pools empty at the same time (CR 703.4q), so under Yurlok of Scorch Thrash the
/// players lose life at the same time: two who end at 0 lose together, and nobody wins.
#[test]
fn life_lost_with_unspent_mana_is_lost_by_all_at_once() {
    cr!("703.4q", "104.4a");
    interp!("life-total-reduced-by-an-event-replaced-once");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Yurlok of Scorch Thrash");
    for p in [P0, P1] {
        t.g.players[p.idx()].life = 2;
        let pool = &mut t.g.players[p.idx()].mana_pool;
        pool.add_type(mtg_engine::mana::ManaType::R, 2);
    }
    t.g.run_until(10_000, |g| g.turn.step == Step::End);
    assert!(t.g.result.is_some());
    assert!(!t.g.player(P0).in_game() && !t.g.player(P1).in_game());
}
