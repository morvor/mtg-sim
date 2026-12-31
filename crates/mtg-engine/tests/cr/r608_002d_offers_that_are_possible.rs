//! What can't be done isn't offered (CR 608.2d): "you may cast it", "you may tap it".

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn asked_whether(t: &TestGame) -> bool {
    let asked = t.asked();
    let may = |(p, d): &(PlayerId, Decision)| *p == P0 && matches!(d, Decision::YesNo { .. });
    asked.iter().any(may)
}

/// Memory Plunder's card can be cast from the graveyard unless the opponent controls Drannith
/// Magistrate, or it has no legal target.
#[test]
fn a_card_that_cant_be_cast_isnt_offered() {
    cr!("608.2d", "608.2g", "601.3");
    for (magistrate, card, can) in [
        (false, "Divination", true),
        (true, "Divination", false),
        (false, "Swords to Plowshares", false),
        (true, "Swords to Plowshares", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if magistrate {
            // (Shroud keeps it from being a target.)
            let m = t.battlefield(P1, "Drannith Magistrate");
            let boots = t.battlefield(P1, "Lightning Greaves");
            t.g.attach(boots, Entity::Object(m));
            t.g.recompute();
        }
        let card = t.graveyard(P1, card);
        let plunder = t.hand(P0, "Memory Plunder");
        t.lands(P0, "Swamp", 4);
        t.answer_yes(P0, true);
        t.cast(P0, plunder).target(card).go();
        t.resolve_all();
        assert_eq!(asked_whether(&t), can, "{magistrate}");
        assert_eq!(t.hand_size(P0), if can { 2 } else { 0 });
    }
}

/// "You may have it fight Grothama, All-Devouring" once Grothama has left: there is no fight to
/// have (CR 701.14b), so there is nothing to choose.
#[test]
fn a_fight_with_what_has_left_isn_t_offered() {
    cr!("608.2d", "701.14b");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bear = t.battlefield(P0, "Grizzly Bears");
        let wurm = t.battlefield(P1, "Grothama, All-Devouring");
        let attack = Answer::Attackers(vec![(bear, Entity::Player(P1))]);
        t.answer(P0, DecisionKind::Attackers, attack);
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        if gone {
            t.g.destroy(wurm, None);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(
            t.zone(bear),
            if gone {
                Zone::Battlefield
            } else {
                Zone::Graveyard(P0)
            }
        );
        assert_eq!(asked_whether(&t), !gone);
    }
}

/// The questions whether to do something `p` was asked.
fn offers(t: &TestGame, p: PlayerId) -> usize {
    let asked = t.asked();
    let may = |(q, d): &&(PlayerId, Decision)| *q == p && matches!(d, Decision::YesNo { .. });
    asked.iter().filter(may).count()
}

/// A permanent that's tapped, or has left, can't be tapped, so the opponent isn't asked.
#[test]
fn tapping_what_is_tapped_isnt_offered() {
    cr!("608.2d", "701.26a");
    ruling!(
        "Charismatic Conqueror",
        "the opponent can't choose to tap it, so you'll create a Vampire token"
    );
    for (then, asked) in [("untapped", 1), ("tapped", 0), ("gone", 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Charismatic Conqueror");
        t.set_step(P1, Step::PrecombatMain);
        let bears = t.enter(P1, "Grizzly Bears");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        match then {
            "tapped" => t.g.tap(bears),
            "gone" => t.g.destroy(bears, None),
            _ => true,
        };
        t.answer_yes(P1, true);
        t.resolve_all();
        assert_eq!(offers(&t, P1), asked, "{then}");
        let vampires = t.named_on_battlefield("Vampire Token").len();
        assert_eq!(vampires, 1 - asked, "{then}");
    }
}

/// Of the players each offered to put a card onto the battlefield, only those with such a card
/// in hand are asked.
#[test]
fn each_player_with_such_a_card_is_asked() {
    cr!("608.2d", "101.4");
    let mut t = TestGame::new(3);
    t.hand(P1, "Lightning Bolt");
    t.hand(P2, "Hill Giant");
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.enter(P0, "Hunted Wumpus");
    t.resolve_all();
    assert_eq!([offers(&t, P0), offers(&t, P1), offers(&t, P2)], [0, 0, 1]);
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
}

/// "When this creature enters, you may destroy / exchange / attach / move ...": offered while it
/// could be done, and not otherwise.
#[test]
fn what_cant_be_done_to_a_permanent_isnt_offered() {
    cr!("608.2d", "701.8a", "702.12b", "701.12a", "122.5", "303.4i");
    ruling!(
        "Noxious Gearhulk",
        "If the target creature has indestructible, it isn't destroyed this way"
    );
    ruling!("Perplexing Chimera", "you can’t make the exchange");
    // What enters, what's there or in hand that decides it, and whether that lets it be done.
    let destroy = |other: &str| {
        let mut t = TestGame::new(2);
        let other = t.battlefield(P1, other);
        t.answer_targets(P0, &[Entity::Object(other)]);
        t.answer_yes(P0, true);
        t.enter(P0, "Noxious Gearhulk");
        t.resolve_all();
        offers(&t, P0)
    };
    assert_eq!(destroy("Hill Giant"), 1);
    assert_eq!(destroy("Darksteel Myr"), 0);
    let exchange = |emperion: bool| {
        let mut t = TestGame::new(2);
        t.g.players[0].life = 12;
        if emperion {
            t.battlefield(P1, "Platinum Emperion");
        }
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.answer_yes(P0, true);
        t.enter(P0, "Mister Negative");
        t.resolve_all();
        assert_eq!(t.life(P0), if emperion { 12 } else { 20 });
        offers(&t, P0)
    };
    assert_eq!((exchange(false), exchange(true)), (1, 0));
    let enchant = |aura: &str| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Forest");
        t.hand(P0, aura);
        t.answer_yes(P0, true);
        t.enter(P0, "Academy Researchers");
        t.resolve_all();
        offers(&t, P0)
    };
    assert_eq!((enchant("Holy Strength"), enchant("Wild Growth")), (1, 0));
    let chimera = |gone: bool| {
        let mut t = TestGame::new(2);
        let chimera = t.battlefield(P0, "Perplexing Chimera");
        t.lands(P1, "Island", 3);
        t.set_step(P1, Step::PrecombatMain);
        let spell = t.hand(P1, "Divination");
        t.cast(P1, spell).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if gone {
            t.g.destroy(chimera, None);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        offers(&t, P0) > 0
    };
    assert!(chimera(false) && !chimera(true));
    let toolkit = |counters: bool| {
        let mut t = TestGame::new(2);
        let kit = t.enter(P0, "Agent's Toolkit");
        t.resolve_all();
        if !counters {
            t.g.objects[kit.0 as usize].counters.clear();
            t.g.dirty = true;
        }
        t.answer_yes(P0, true);
        t.enter(P0, "Grizzly Bears");
        t.resolve_all();
        offers(&t, P0)
    };
    assert_eq!((toolkit(true), toolkit(false)), (1, 0));
}

/// A card that can't enter the battlefield isn't offered to be put there.
#[test]
fn a_land_that_cant_enter_isnt_offered() {
    cr!("608.2d", "614.17d");
    for (worms, asked) in [(false, 1), (true, 0)] {
        let mut t = TestGame::new(2);
        if worms {
            t.battlefield(P1, "Worms of the Earth");
        }
        t.battlefield(P0, "Dread Tiller");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let counters = &mut t.g.objects[bears.0 as usize].counters;
        counters.insert("-1/-1".into(), 1);
        t.g.dirty = true;
        t.graveyard(P0, "Forest");
        t.settle();
        t.g.destroy(bears, None);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(offers(&t, P0), asked, "{worms}");
        assert_eq!(t.named_on_battlefield("Forest").len(), asked);
    }
}

/// "You may suspect it" of a creature that can't become suspected, and "you may have it become no
/// longer suspected" of one that has died.
#[test]
fn what_cant_be_suspected_isnt_offered() {
    cr!("608.2d", "701.60d");
    let attack = |alibi: bool| {
        let mut t = TestGame::new(2);
        let lizard = t.battlefield(P0, "Rubblebelt Braggart");
        if alibi {
            let aura = t.battlefield(P0, "Airtight Alibi");
            t.g.attach(aura, Entity::Object(lizard));
            t.g.recompute();
        }
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(lizard, Entity::Player(P1))]),
        );
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        t.resolve_all();
        let asked = t
            .asked()
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. }));
        (asked, t.obj(lizard).suspected)
    };
    assert_eq!(attack(false), (true, true));
    assert_eq!(attack(true), (false, false));
}

/// "You may reroll any number of stored results" with none stored offers nothing.
#[test]
fn no_stored_results_no_reroll_offered() {
    cr!("608.2d", "706.8b");
    for stored in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        if stored {
            t.enter(P0, "Centaur of Attention");
            t.resolve_all();
        } else {
            t.battlefield(P0, "Centaur of Attention");
        }
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, false);
        t.resolve_all();
        assert_eq!(asked_whether(&t), stored);
    }
}
