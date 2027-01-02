//! CR 603.2h: "[Trigger condition], [effect]. Do this only once each turn." The ability
//! triggers only if its source's controller hasn't yet taken the indicated action that turn.
//! Choosing to do what "you may" offers, or paying for it, is taking the action, whatever the
//! instructions after it achieve ("Once you choose to create a token copy ...", Ondu
//! Spiritdancer's ruling): counters equal to 0, or a condition that doesn't hold, don't make
//! it untaken. An action that's impossible can't be chosen (CR 608.2d), so it isn't taken.

use crate::r614_audit_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::object::{StackKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Tokens `p` controls with this subtype.
fn tokens(t: &TestGame, p: PlayerId, subtype: &str) -> usize {
    t.g.battlefield
        .iter()
        .map(|o| t.obj_now(*o))
        .filter(|o| o.is_token() && o.controller == p && o.chars.has_subtype(subtype))
        .count()
}

/// How many triggered abilities of sources with this name are on the stack.
fn triggers(t: &TestGame, name: &str) -> usize {
    t.g.stack
        .iter()
        .filter(|o| match t.obj_now(**o).stack.as_deref().map(|s| &s.kind) {
            Some(StackKind::Triggered { source, .. }) => t.obj_now(*source).chars.name == name,
            _ => false,
        })
        .count()
}

/// `p` gains 1 life and chooses, for each ability of a permanent named `name` that triggers,
/// to do what it offers. Returns how many triggered.
fn gain_life(t: &mut TestGame, p: PlayerId, name: &str) -> usize {
    t.g.gain_life(p, 1);
    t.settle();
    let n = triggers(t, name);
    for _ in 0..n {
        t.answer_yes(p, true);
    }
    t.resolve_all();
    n
}

#[test]
fn amzu_makes_one_insect_a_turn_though_it_gets_no_counters() {
    cr!("603.2h", "608.2c");
    supported("Amzu, Swarm's Hunger");
    // "... you may create a 1/1 black and green Insect creature token, then put a number of
    // +1/+1 counters on it equal to the greatest mana value among those cards. Do this only
    // once each turn." Three Ornithopters (mana value 0) leave one by one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Amzu, Swarm's Hunger");
    for first_accepted in [false, true, true] {
        let card = t.graveyard(P0, "Ornithopter");
        t.answer_yes(P0, first_accepted);
        t.g.move_object(card, Zone::Exile, MoveCause::Effect, Some(P0));
        t.resolve_all();
        // Declining isn't taking the action: the next card leaving triggers it.
        let expected = usize::from(first_accepted);
        assert_eq!(tokens(&t, P0, "Insect"), expected, "{}", t.dump_log());
    }
}

#[test]
fn graha_tia_makes_one_hero_a_turn_for_spells_with_mana_value_0() {
    cr!("603.2h", "608.2c", "118.5");
    ruling!(
        "G'raha Tia, Scion Reborn",
        "Alternative costs, additional costs, and cost reductions don't change a spell's mana value."
    );
    supported("G'raha Tia, Scion Reborn");
    supported("Foundry Inspector");
    // "... you may pay X life, where X is that spell's mana value. If you do, create a 1/1
    // colorless Hero creature token and put X +1/+1 counters on it. Do this only once each
    // turn." Lotus Petal's mana value is 0: P0 pays 0 life and the Hero gets no counters.
    // Bonesplitter ({1}), which costs {0} with Foundry Inspector, has mana value 1.
    for (first, x) in [("Lotus Petal", 0), ("Bonesplitter", 1)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "G'raha Tia, Scion Reborn");
        t.battlefield(P0, "Foundry Inspector");
        t.set_step(P0, Step::PrecombatMain);
        for spell in [first, "Lotus Petal", "Bonesplitter"] {
            t.answer_yes(P0, true);
            let card = t.hand(P0, spell);
            t.cast(P0, card).go();
            t.resolve_all();
        }
        assert_eq!(tokens(&t, P0, "Hero"), 1, "{}", t.dump_log());
        assert_eq!(t.life(P0), 20 - x, "{}", t.dump_log());
        let hero =
            *t.g.battlefield
                .iter()
                .find(|o| t.obj_now(**o).is_token())
                .unwrap();
        assert_eq!(t.counters(hero, "+1/+1"), x as u32, "{}", t.dump_log());
    }
}

#[test]
fn lucy_maclean_acts_once_a_turn_though_no_opponent_created_a_token() {
    cr!("603.2h", "608.2c");
    supported("Lucy MacLean, Positively Armed");
    supported("Raise the Alarm");
    // "Whenever a token enters, you may have target player other than its controller create a
    // token that's a copy of it, then you draw a card if an opponent created a token this
    // way. Do this only once each turn." P1's two Soldiers enter: both abilities trigger
    // and target P0, who gets a copy of the first and draws nothing. The second one does
    // nothing as it resolves, and P0's own Soldier doesn't trigger it: the action was taken
    // as it was chosen, before that Soldier entered.
    let lucy = "Lucy MacLean, Positively Armed";
    let mut t = TestGame::new(2);
    t.battlefield(P0, lucy);
    t.set_step(P1, Step::PrecombatMain);
    for _ in 0..6 {
        t.answer_yes(P0, true);
    }
    cast(&mut t, P1, "Raise the Alarm", &[]);
    t.resolve();
    t.settle();
    assert_eq!(triggers(&t, lucy), 2, "{}", t.dump_log());
    t.resolve();
    t.settle();
    assert_eq!(tokens(&t, P0, "Soldier"), 1, "{}", t.dump_log());
    assert_eq!(triggers(&t, lucy), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(tokens(&t, P1, "Soldier"), 2, "{}", t.dump_log());
    assert_eq!(tokens(&t, P0, "Soldier"), 1, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 0);
    cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
    assert_eq!(tokens(&t, P1, "Soldier"), 4, "{}", t.dump_log());
    assert_eq!(tokens(&t, P0, "Soldier"), 1, "{}", t.dump_log());
    // With P0's own tokens the target is P1: an opponent created a token, so P0 draws.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lucy MacLean, Positively Armed");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.set_step(P0, Step::PrecombatMain);
    for _ in 0..6 {
        t.answer_yes(P0, true);
    }
    cast_resolve(&mut t, P0, "Raise the Alarm", &[]);
    assert_eq!(tokens(&t, P1, "Soldier"), 1, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
}

#[test]
fn an_action_chosen_is_taken_though_nothing_comes_of_it() {
    cr!("603.2h", "614.6");
    ruling!(
        "Nykthos Paragon",
        "Once you have chosen to put +1/+1 counters on your creatures, further instances of gaining life will not cause the ability to trigger."
    );
    ruling!(
        "Ondu Spiritdancer",
        "Once you choose to create a token copy of an enchantment during the resolution of Ondu Spiritdancer's ability, that ability won't trigger again that turn"
    );
    supported("Vorinclex, Monstrous Raider");
    supported("Hallowed Moonlight");
    // P1's Vorinclex: "If an opponent would put one or more counters on a permanent or player,
    // they put half that many ... instead, rounded down": none.
    let mut t = TestGame::new(2);
    let paragon = t.battlefield(P0, "Nykthos Paragon");
    t.battlefield(P1, "Vorinclex, Monstrous Raider");
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 1);
    assert_eq!(t.counters(paragon, "+1/+1"), 0, "{}", t.dump_log());
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 0);
    // Hallowed Moonlight: "Until end of turn, if a creature would enter and it wasn't cast,
    // exile it instead." The token copy of Nyxborn Courser doesn't stay.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ondu Spiritdancer");
    t.set_step(P0, Step::PrecombatMain);
    t.library_top(P0, "Island");
    cast_resolve(&mut t, P0, "Hallowed Moonlight", &[]);
    for n in [1, 0] {
        let courser = cast(&mut t, P0, "Nyxborn Courser", &[]);
        t.resolve();
        t.settle();
        assert!(t.on_battlefield(courser));
        assert_eq!(triggers(&t, "Ondu Spiritdancer"), n, "{}", t.dump_log());
        t.answer_yes(P0, true);
        t.resolve_all();
        t.clear_answers();
    }
    assert_eq!(tokens(&t, P0, "Centaur"), 0, "{}", t.dump_log());
}

#[test]
fn another_player_who_controls_it_hasnt_taken_the_action() {
    cr!("603.2h");
    ruling!(
        "Nykthos Paragon",
        "As long as you haven't yet chosen to put +1/+1 counters on your creatures with it, all instances of gaining life will cause Nykthos Paragon's ability to trigger."
    );
    supported("Nykthos Paragon");
    supported("Act of Treason");
    supported("Homeward Path");
    // "... triggers only if its source's controller has not yet taken the indicated action
    // that turn": P0 has, P1 hasn't when Act of Treason gives them the Paragon.
    let mut t = TestGame::new(2);
    let paragon = t.battlefield(P0, "Nykthos Paragon");
    t.set_step(P1, Step::PrecombatMain);
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 1);
    assert_eq!(t.counters(paragon, "+1/+1"), 1);
    cast_resolve(&mut t, P1, "Act of Treason", &[obj(paragon)]);
    assert_eq!(controller(&mut t, paragon), P1);
    assert_eq!(gain_life(&mut t, P1, "Nykthos Paragon"), 1);
    assert_eq!(t.counters(paragon, "+1/+1"), 2, "{}", t.dump_log());
    assert_eq!(gain_life(&mut t, P1, "Nykthos Paragon"), 0);
    // Back under P0's control the same turn (Homeward Path: "Each player gains control of
    // all creatures they own"), who has taken it already.
    let path = t.battlefield(P0, "Homeward Path");
    t.g.turn.priority = Some(P0);
    t.activate(P0, path, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(controller(&mut t, paragon), P0, "{}", t.dump_log());
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 0);
}

#[test]
fn carpet_of_flowers_with_no_islands_hasnt_added_mana() {
    cr!("603.4", "106.4", "505.1");
    supported("Carpet of Flowers");
    // "At the beginning of each of your main phases, if you haven't added mana with this
    // ability this turn, you may add X mana of any one color, where X is the number of
    // Islands target opponent controls." P1 controls none: no mana is added, and the ability
    // triggers again in the second main phase, where P2's three Islands count.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Carpet of Flowers");
    t.lands(P2, "Island", 3);
    t.set_step(P0, Step::Upkeep);
    for (step, target, mana) in [(Step::PrecombatMain, P1, 0), (Step::PostcombatMain, P2, 3)] {
        t.answer_targets(P0, &[Entity::Player(target)]);
        t.answer_yes(P0, true);
        t.advance_to(P0, step);
        t.settle();
        assert_eq!(triggers(&t, "Carpet of Flowers"), 1, "{}", t.dump_log());
        t.resolve();
        let pool = t.g.player(P0).mana_pool.total();
        assert_eq!(pool, mana, "{}", t.dump_log());
    }
}

#[test]
fn an_impossible_action_cant_be_chosen_so_it_isnt_taken() {
    cr!("603.2h", "608.2d");
    ruling!(
        "Calix, Guided by Fate",
        "Once you choose to create a token using the last ability, that ability won't trigger again that turn."
    );
    ruling!(
        "Solemnity",
        "If a resolving spell or ability says that a player may put counters on one of those objects, that player can’t choose to do so."
    );
    supported("Solemnity");
    supported("Nykthos Paragon");
    supported("Calix, Guided by Fate");
    // Solemnity: "Counters can't be put on artifacts, creatures, enchantments, or lands."
    // Nykthos Paragon's action is still to be taken once Solemnity has left.
    let mut t = TestGame::new(2);
    let paragon = t.battlefield(P0, "Nykthos Paragon");
    let solemnity = t.battlefield(P1, "Solemnity");
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 1);
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 1);
    assert_eq!(t.counters(paragon, "+1/+1"), 0);
    t.g.destroy(solemnity, None);
    t.settle();
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 1);
    assert_eq!(t.counters(paragon, "+1/+1"), 1, "{}", t.dump_log());
    assert_eq!(gain_life(&mut t, P0, "Nykthos Paragon"), 0);
    // Calix: "... you may create a token that's a copy of a nonlegendary enchantment you
    // control. Do this only once each turn." With no such enchantment, that can't be chosen.
    let mut t = TestGame::new(2);
    let calix = t.battlefield(P0, "Calix, Guided by Fate");
    for (anthems_before, triggered, anthems_after) in [(0, 1, 0), (1, 1, 2), (2, 0, 2)] {
        if anthems_before == 1 {
            t.battlefield(P0, "Glorious Anthem");
        }
        assert_eq!(
            t.named_on_battlefield("Glorious Anthem").len(),
            anthems_before
        );
        t.g.deal_damage(calix, Entity::Player(P1), 1, true);
        t.settle();
        let what = format!("with {anthems_before}: {}", t.dump_log());
        assert_eq!(triggers(&t, "Calix, Guided by Fate"), triggered, "{what}");
        t.answer_yes(P0, true);
        t.resolve_all();
        t.clear_answers();
        assert_eq!(
            t.named_on_battlefield("Glorious Anthem").len(),
            anthems_after,
            "{what}"
        );
    }
}

#[test]
fn a_player_who_cant_gain_life_cant_choose_to() {
    cr!("119.7", "608.2d", "603.2h");
    ruling!(
        "Ancient Cornucopia",
        "Once you choose to gain life using Ancient Cornucopia’s triggered ability, that ability won’t trigger again that turn."
    );
    ruling!(
        "Earth Kingdom General",
        "Once you choose to gain life using Earth Kingdom General's second ability, that ability won't trigger again that turn."
    );
    supported("Leyline of Punishment");
    supported("Skyfisher Spider");
    supported("Ancient Cornucopia");
    supported("Earth Kingdom General");
    // Skyfisher Spider: "When this creature dies, you may gain 1 life for each creature card
    // in your graveyard. If you do, exile this card from your graveyard."
    for leyline in [false, true] {
        let mut t = TestGame::new(2);
        if leyline {
            t.battlefield(P1, "Leyline of Punishment");
        }
        let spider = t.battlefield(P0, "Skyfisher Spider");
        t.answer_yes(P0, true);
        t.g.destroy(spider, None);
        t.resolve_all();
        let zone = match leyline {
            true => Zone::Graveyard(P0),
            false => Zone::Exile,
        };
        assert_eq!(t.zone(spider), zone, "{}", t.dump_log());
        assert_eq!(t.life(P0), if leyline { 20 } else { 21 });
    }
    // "... you may gain ... life. Do this only once each turn": not while the Leyline is on
    // the battlefield, once after it left.
    for name in ["Ancient Cornucopia", "Earth Kingdom General"] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let leyline = t.battlefield(P1, "Leyline of Punishment");
        t.set_step(P0, Step::PrecombatMain);
        // Battlegrowth ({G}): "Put a +1/+1 counter on target creature."
        for (triggered, life) in [(1, 20), (1, 21), (0, 21)] {
            t.answer_yes(P0, true);
            cast(&mut t, P0, "Battlegrowth", &[obj(bears)]);
            t.settle();
            let mut n = triggers(&t, name);
            while t.stack_len() > 0 {
                t.resolve();
                t.settle();
                n = n.max(triggers(&t, name));
            }
            t.clear_answers();
            assert_eq!(
                (n, t.life(P0)),
                (triggered, life),
                "{name}: {}",
                t.dump_log()
            );
            if t.on_battlefield(leyline) {
                t.g.destroy(leyline, None);
            }
        }
    }
}

#[test]
fn an_action_offered_for_each_opponent_is_taken_if_any_offer_is_accepted() {
    cr!("603.2h", "608.2f");
    interp!("choices-for-each-player-made-in-turn");
    // "Do this only once each turn" with an offer for each opponent, all of them decided
    // before anything is done.
    let card = crate::r506_common::custom_card(
        "Tithe Keeper",
        "Enchantment",
        None,
        "Whenever you gain life, for each opponent, you may have that player lose 1 life. Do this only once each turn.",
    );
    let mut t = TestGame::new(3);
    t.custom(P0, card, Zone::Battlefield);
    let gain = |t: &mut TestGame, answers: &[bool]| {
        for a in answers {
            t.answer_yes(P0, *a);
        }
        t.g.gain_life(P0, 1);
        t.settle();
        let n = triggers(t, "Tithe Keeper");
        t.resolve_all();
        (n, t.life(P1), t.life(P2))
    };
    // Declined for both: not taken. Accepted for the first only: taken.
    assert_eq!(gain(&mut t, &[false, false]), (1, 20, 20));
    assert_eq!(
        gain(&mut t, &[true, false]),
        (1, 19, 20),
        "{}",
        t.dump_log()
    );
    assert_eq!(gain(&mut t, &[true, true]), (0, 19, 20));
}

#[test]
fn an_action_impossible_for_every_opponent_isnt_taken() {
    cr!("603.2h", "608.2d", "608.2f");
    interp!("choices-for-each-player-made-in-turn");
    let card = crate::r506_common::custom_card(
        "Grave Keeper",
        "Enchantment",
        None,
        "Whenever you gain life, for each opponent, you may exile a creature card from that player's graveyard. Do this only once each turn.",
    );
    let mut t = TestGame::new(3);
    t.custom(P0, card, Zone::Battlefield);
    let gain = |t: &mut TestGame| {
        t.clear_answers();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.g.gain_life(P0, 1);
        t.settle();
        let n = triggers(t, "Grave Keeper");
        t.resolve_all();
        n
    };
    // There's nothing to exile: it can't be chosen.
    assert_eq!(gain(&mut t), 1);
    t.graveyard(P2, "Grizzly Bears");
    assert_eq!(gain(&mut t), 1);
    assert!(t.in_exile("Grizzly Bears"), "{}", t.dump_log());
    t.graveyard(P1, "Hill Giant");
    assert_eq!(gain(&mut t), 0);
    assert!(t.in_graveyard(P1, "Hill Giant"));
}

#[test]
fn an_action_on_a_card_thats_gone_isnt_taken() {
    cr!("603.2h", "608.2f", "400.7");
    interp!("choices-for-each-player-made-in-turn");
    use mtg_engine::ability::{AbilityKind, Effect, PlayerRef};
    let mut card = crate::r506_common::custom_card(
        "Grave Tender",
        "Enchantment",
        None,
        "Whenever a creature you control dies, you may return it to its owner's hand. Do this only once each turn.",
    );
    // The same as "for each opponent, you may return it to its owner's hand".
    let ability = std::sync::Arc::make_mut(&mut card.faces[0].chars.abilities[0]);
    let AbilityKind::Triggered(triggered) = &mut ability.kind else {
        panic!("{ability:?}");
    };
    let offer = std::mem::replace(&mut triggered.body.effect, Effect::Noop);
    triggered.body.effect = Effect::ForEachPlayer {
        who: PlayerRef::EachOpponent,
        effect: Box::new(offer),
    };
    let mut t = TestGame::new(3);
    t.custom(P0, card, Zone::Battlefield);
    // Exiled in response, the card isn't there to be returned: nothing was done for either
    // opponent, whatever P0 chose. The next one is returned.
    for (exiled, triggered) in [(true, 1), (false, 1), (false, 0)] {
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        assert_eq!(triggers(&t, "Grave Tender"), triggered, "{}", t.dump_log());
        let bears = t.g.current(bears);
        if exiled {
            t.g.exile_object(bears, None);
        }
        t.clear_answers();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let zone = match (exiled, triggered) {
            (true, _) => Zone::Exile,
            (_, 1) => Zone::Hand(P0),
            _ => Zone::Graveyard(P0),
        };
        assert_eq!(t.zone(t.g.current(bears)), zone, "{}", t.dump_log());
    }
}

#[test]
fn a_card_being_cast_is_the_action_taken() {
    cr!("603.2h", "608.2g", "118.9");
    // Emet-Selch of the Third Seat: "Whenever one or more opponents lose life, you may cast target
    // instant or sorcery card from your graveyard. ... Do this only once each turn." P1 loses 3
    // life while P0 casts Invigorate ("If you control a Forest, rather than pay this spell's mana
    // cost, you may have an opponent gain 3 life"), because of Tainted Remedy ("If an opponent
    // would gain life, that player loses that much life instead").
    const EMET: &str = "Emet-Selch of the Third Seat";
    for name in [EMET, "Invigorate", "Tainted Remedy"] {
        supported(name);
    }
    for cast in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, EMET);
        t.battlefield(P0, "Tainted Remedy");
        t.battlefield(P0, "Forest");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let invigorate = t.graveyard(P0, "Invigorate");
        t.graveyard(P0, "Opt");
        t.answer_targets(P0, &[Entity::Object(invigorate)]);
        t.g.lose_life(P1, 1);
        t.settle();
        assert_eq!(triggers(&t, EMET), 1);
        t.answer_yes(P0, cast);
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.resolve();
        assert_eq!(t.life(P1), if cast { 16 } else { 19 });
        assert_eq!(t.stack_len(), usize::from(cast));
        assert_eq!(triggers(&t, EMET), 0);
        // Declined, it can still be done this turn.
        t.clear_answers();
        t.g.lose_life(P1, 1);
        t.settle();
        assert_eq!(triggers(&t, EMET), usize::from(!cast));
    }
}
