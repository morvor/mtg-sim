//! CR 608.2d with 400.7: "you may exile it" and "you may return this card from your graveyard to
//! your hand" aren't offered once the object has left the zone it was in, so "if you do" and "when
//! you do" are false; what the ability can still find where the event put it (400.7e) is offered.
//! Nor are "you may transform it", "attach it", "exchange control of it" and the like, a series of
//! which the first part is to exile it, or anything to do to a phased-out permanent (702.26b).
//! "Move any number of counters" is a number up to how many there are that can be moved. Found by
//! the reviews of items rulings-notes-1 and rulings-notes-3.

use crate::r506_common::custom_card;
use crate::r603_audit_common::{supported, tokens_named};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

pub(crate) fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// How many yes/no questions P0 has been asked since decision `from`.
pub(crate) fn questions(t: &TestGame, from: usize) -> usize {
    (t.asked()[from..].iter())
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The numbers P0 has been asked for since decision `from`: the least and the most offered.
fn numbers(t: &TestGame, from: usize) -> Vec<(i64, i64)> {
    (t.asked()[from..].iter())
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::ChooseNumber { min, max, .. } => Some((*min, *max)),
            _ => None,
        })
        .collect()
}

/// Resolves the ability on top of the stack, P0 agreeing to what it offers; how many questions.
pub(crate) fn resolve_agreeing(t: &mut TestGame) -> usize {
    assert_eq!(t.stack_len(), 1);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    questions(t, from)
}

/// Puts a graveyard's card `id` into exile, as a response would.
fn exile_from_graveyard(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    assert!(matches!(t.zone(id), Zone::Graveyard(_)));
    t.g.exile_object(id, None).expect("exiled");
}

#[test]
fn you_may_return_this_card_isnt_offered_once_it_has_left() {
    cr!("608.2d", "400.7");
    interp!("impossible-choice-options-not-offered");
    // Squee, Goblin Nabob: "At the beginning of your upkeep, you may return this card from your
    // graveyard to your hand."
    supported("Squee, Goblin Nabob");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let squee = t.graveyard(P0, "Squee, Goblin Nabob");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, squee);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let now = t.g.current(squee);
        let want = if gone { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(now), want);
    }
    // Genju of the Spires: "When enchanted Mountain is put into a graveyard, you may return Genju
    // of the Spires from your graveyard to your hand." It was still on the battlefield when that
    // triggered: the ability finds the card it became.
    supported("Genju of the Spires");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let mountain = t.battlefield(P0, "Mountain");
        let genju = t.battlefield(P0, "Genju of the Spires");
        t.g.attach(genju, e(mountain));
        t.settle();
        t.g.destroy(mountain, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, genju);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let now = t.g.current(genju);
        let want = if gone { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(now), want);
    }
}

#[test]
fn you_may_exile_it_isnt_offered_once_it_has_left_the_graveyard() {
    cr!("608.2d", "400.7", "400.7e", "118.12", "603.12");
    interp!("impossible-choice-options-not-offered");
    // Brenard, Ginger Sculptor: "Whenever another nontoken creature you control dies, you may exile
    // it. If you do, create a token that's a copy of that creature, except it's a 1/1 Food Golem
    // ..." (3/3 with Brenard's +2/+2).
    supported("Brenard, Ginger Sculptor");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Brenard, Ginger Sculptor");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, bears);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            usize::from(!gone)
        );
    }
    // Sandbender Scavengers: "When this creature dies, you may exile it. When you do, return target
    // creature card with mana value less than or equal to this creature's power from your graveyard
    // to the battlefield."
    supported("Sandbender Scavengers");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let elves = t.graveyard(P0, "Llanowar Elves");
        let scavengers = t.battlefield(P0, "Sandbender Scavengers");
        t.g.destroy(scavengers, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, scavengers);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        t.resolve_all();
        let now = t.g.current(elves);
        assert_eq!(t.on_battlefield(now), !gone);
    }
    // Containment Construct and Moonstone, Harsh Mistress: "Whenever you discard a card, you may
    // exile that card from your graveyard. If you do, [...] you may play that card."
    for name in ["Containment Construct", "Moonstone, Harsh Mistress"] {
        supported(name);
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            t.lands(P0, "Forest", 2);
            let bears = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, bears, None).expect("discarded");
            t.settle();
            if gone {
                exile_from_graveyard(&mut t, bears);
            }
            assert_eq!(resolve_agreeing(&mut t), usize::from(!gone), "{name}");
            let bears = t.g.current(bears);
            assert_eq!(t.zone(bears), Zone::Exile);
            t.g.turn.priority = Some(P0);
            let listed = (t.g.legal_actions(P0).iter())
                .any(|a| matches!(a, decision::Action::Cast { card, .. } if *card == bears));
            assert_eq!(listed, !gone, "{name}");
        }
    }
}

/// The permanent or card `id` leaves for exile, as a response would make it.
pub(crate) fn leave(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.exile_object(id, None).expect("exiled");
    t.settle();
}

/// A token P0 has created that's a copy of their creature `of` (with Cackling Counterpart).
pub(crate) fn token_copy(t: &mut TestGame, of: ObjectId) -> ObjectId {
    t.lands(P0, "Island", 3);
    let counterpart = t.hand(P0, "Cackling Counterpart");
    t.cast_with(P0, counterpart, &[e(of)]).expect("cast");
    t.resolve();
    let tokens: Vec<ObjectId> = (t.g.battlefield.iter().copied())
        .filter(|o| t.g.obj(*o).is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    tokens[0]
}

/// P0 attacks P1 with `attacker`, blocked by `blockers`, up to `step` with its triggers on the
/// stack.
pub(crate) fn attacks(t: &mut TestGame, attacker: ObjectId, blockers: &[ObjectId], step: Step) {
    t.set_step(P0, Step::BeginningOfCombat);
    let attack = vec![(attacker, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    let blocks = blockers.iter().map(|b| (*b, attacker)).collect();
    t.answer(P1, DecisionKind::Blockers, Answer::Blockers(blocks));
    t.advance_to(P0, step);
    t.settle();
}

/// P0's upkeep begins, and its triggers are on the stack.
pub(crate) fn to_upkeep(t: &mut TestGame) {
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
}

#[test]
fn a_series_beginning_with_exiling_what_has_left_isnt_offered() {
    cr!("608.2d", "400.7", "118.3", "118.12", "111.8");
    interp!("impossible-choice-options-not-offered");
    // Sinister Concierge: "When this creature dies, you may exile it and put three time counters on
    // it. If you do, exile up to one target creature and put three time counters on it." A token
    // that died is no longer there either.
    supported("Sinister Concierge");
    for (token, gone) in [(false, false), (false, true), (true, true)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let concierge = t.battlefield(P0, "Sinister Concierge");
        let concierge = match token {
            true => token_copy(&mut t, concierge),
            false => concierge,
        };
        t.settle();
        t.g.destroy(concierge, None);
        t.answer_targets(P0, &[e(bears)]);
        t.settle();
        if gone && !token {
            leave(&mut t, concierge);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone), "{token}");
        assert_eq!(t.on_battlefield(bears), gone, "{token}");
        if !gone {
            for id in [concierge, bears] {
                assert_eq!(t.zone(id), Zone::Exile);
                assert_eq!(t.counters(id, "time"), 3);
            }
        }
    }
    // Ajani, Nacatl Pariah: "Whenever one or more other Cats you control die, you may exile Ajani,
    // then return him to the battlefield transformed under his owner's control."
    supported("Ajani, Nacatl Pariah");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let ajani = t.battlefield(P0, "Ajani, Nacatl Pariah");
        let lions = t.battlefield(P0, "Savannah Lions");
        t.g.destroy(lions, None);
        t.settle();
        if gone {
            leave(&mut t, ajani);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let found = t.named_on_battlefield("Ajani, Nacatl Avenger").len();
        assert_eq!(found, usize::from(!gone));
    }
}

#[test]
fn a_cost_of_two_actions_isnt_offered_when_one_of_them_cant_be_done() {
    cr!("118.3", "118.12", "608.2d", "701.59b", "400.7");
    ruling!(
        "Lamplight Phoenix",
        "You can't exile Lamplight Phoenix from your graveyard to pay the collect evidence cost of its triggered ability."
    );
    // Lamplight Phoenix: "When this creature dies, you may exile it and collect evidence 4. If you
    // do, return this card to the battlefield tapped." Surveillance Monitor: "Whenever you collect
    // evidence, create a 1/1 colorless Thopter artifact creature token with flying."
    for name in ["Lamplight Phoenix", "Surveillance Monitor"] {
        supported(name);
    }
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Case {
        Paid,
        PhoenixGone,
        Token,
        NoEvidence,
    }
    for case in [Case::Paid, Case::PhoenixGone, Case::Token, Case::NoEvidence] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Surveillance Monitor");
        // Mana value 4, or 1 beside the Phoenix's own 3.
        let evidence = match case {
            Case::NoEvidence => "Llanowar Elves",
            _ => "Hill Giant",
        };
        let evidence = t.graveyard(P0, evidence);
        let phoenix = t.battlefield(P0, "Lamplight Phoenix");
        let phoenix = match case {
            Case::Token => token_copy(&mut t, phoenix),
            _ => phoenix,
        };
        t.settle();
        t.g.destroy(phoenix, None);
        t.settle();
        if case == Case::PhoenixGone {
            leave(&mut t, phoenix);
        }
        let paid = case == Case::Paid;
        assert_eq!(resolve_agreeing(&mut t), usize::from(paid), "{case:?}");
        t.resolve_all();
        assert_eq!(
            tokens_named(&t, P0, "Thopter"),
            usize::from(paid),
            "{case:?}"
        );
        assert_eq!(t.zone(evidence) == Zone::Exile, paid, "{case:?}");
        assert_eq!(t.on_battlefield(phoenix), paid, "{case:?}");
        assert_eq!(paid, t.obj_now(phoenix).tapped, "{case:?}");
    }
}

#[test]
fn a_phased_out_permanent_isnt_offered_to_be_exiled() {
    cr!("608.2d", "702.26b", "702.26d");
    interp!("impossible-choice-options-not-offered");
    // Obzedat, Ghost Council: "At the beginning of your end step, you may exile Obzedat. If you do,
    // return it to the battlefield under its owner's control at the beginning of your next upkeep."
    supported("Obzedat, Ghost Council");
    for phased in [false, true] {
        let mut t = TestGame::new(2);
        let obzedat = t.battlefield(P0, "Obzedat, Ghost Council");
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P0, Step::End);
        t.settle();
        if phased {
            mtg_engine::kw::phasing::phase_out(&mut t.g, vec![obzedat]);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!phased));
        assert_eq!(t.zone(obzedat) == Zone::Exile, !phased);
        assert_eq!(t.obj_now(obzedat).phased_out, phased);
    }
}

#[test]
fn a_countered_spell_or_cards_that_have_left_arent_offered_to_be_moved() {
    cr!("608.2d", "400.7", "608.2c");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Tergrid, God of Fright // Tergrid's Lantern",
        "If the card leaves the graveyard before Tergrid's ability resolves, you can't put it onto the battlefield, even if it returns to the graveyard before the ability resolves."
    );
    ruling!(
        "Dawnbreak Reclaimer",
        "you’ll still have the option to return a creature card from your graveyard to the battlefield"
    );
    // Neera, Wild Mage: "Whenever you cast a spell, you may put it on the bottom of its owner's
    // library. If you do, reveal cards from the top of your library until you reveal a nonland
    // card. You may cast that card without paying its mana cost."
    supported("Neera, Wild Mage");
    for countered in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Neera, Wild Mage");
        t.library_top(P0, "Grizzly Bears");
        t.lands(P0, "Mountain", 1);
        let shock = t.hand(P0, "Shock");
        let shock = t.cast_with(P0, shock, &[Entity::Player(P1)]).expect("cast");
        t.settle();
        if countered {
            assert!(t.g.counter(shock, None));
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), if countered { 0 } else { 2 });
        t.resolve_all();
        let bears = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(bears, usize::from(!countered));
        let want = if countered {
            Zone::Graveyard(P0)
        } else {
            Zone::Library(P0)
        };
        assert_eq!(t.zone(shock), want);
        assert_eq!(t.life(P1), 20);
    }
    // Forger's Foundry: "{T}: Add {U}. When you spend this mana to cast an instant or sorcery spell
    // with mana value 3 or less, you may exile that spell instead of putting it into its owner's
    // graveyard as it resolves."
    supported("Forger's Foundry");
    for countered in [false, true] {
        let mut t = TestGame::new(2);
        let foundry = t.battlefield(P0, "Forger's Foundry");
        t.activate(P0, foundry, 0, &[]).expect("activated");
        let opt = t.hand(P0, "Opt");
        let spell = t.cast_with(P0, opt, &[]).expect("cast");
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if countered {
            assert!(t.g.counter(spell, None));
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), usize::from(!countered));
        t.resolve_all();
        let want = if countered {
            Zone::Graveyard(P0)
        } else {
            Zone::Exile
        };
        assert_eq!(t.zone(opt), want);
    }
    // Tergrid, God of Fright: "Whenever an opponent sacrifices a nontoken permanent or discards a
    // permanent card, you may put that card from a graveyard onto the battlefield under your
    // control." Even if it returned to the graveyard.
    supported("Tergrid, God of Fright");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Tergrid, God of Fright");
        let giant = t.hand(P1, "Hill Giant");
        t.g.discard(P1, giant, None).expect("discarded");
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, giant);
            let now = t.g.current(giant);
            t.g.move_object(now, Zone::Graveyard(P1), MoveCause::Effect, None);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        assert_eq!(t.on_battlefield(giant), !gone);
    }
    // Dawnbreak Reclaimer: "At the beginning of your end step, choose a creature card in an
    // opponent's graveyard, then that player chooses a creature card in your graveyard. You may
    // return those cards to the battlefield under their owners' control." One of them is enough.
    supported("Dawnbreak Reclaimer");
    for (mine, theirs) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Dawnbreak Reclaimer");
        if mine {
            t.graveyard(P0, "Grizzly Bears");
        }
        if theirs {
            t.graveyard(P1, "Hill Giant");
        }
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(mine || theirs));
        for (name, there) in [("Grizzly Bears", mine), ("Hill Giant", theirs)] {
            assert_eq!(
                t.named_on_battlefield(name).len(),
                usize::from(there),
                "{name}"
            );
        }
    }
    // Terastodon: "When this creature enters, you may destroy up to three target noncreature
    // permanents. For each permanent put into a graveyard this way, its controller creates a 3/3
    // green Elephant creature token." With no targets there's nothing to destroy.
    supported("Terastodon");
    for n in 0..3 {
        let mut t = TestGame::new(2);
        let lands = t.lands(P1, "Forest", 2);
        let chosen: Vec<Entity> = lands[..n].iter().map(|l| e(*l)).collect();
        t.answer_targets(P0, &chosen);
        t.enter(P0, "Terastodon");
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(n > 0), "{n}");
        assert_eq!(t.named_on_battlefield("Forest").len(), 2 - n);
        assert_eq!(tokens_named(&t, P1, "Elephant"), n);
    }
}

#[test]
fn what_has_left_isnt_offered_to_be_transformed_or_converted() {
    cr!("608.2d", "400.7", "118.12", "603.12");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Soul Seizer // Ghastly Haunting",
        "If Soul Seizer leaves the battlefield in response to its triggered ability, you won't be able to transform it"
    );
    // Aang, Master of Elements: "At the beginning of each upkeep, you may transform Aang, Master of
    // Elements. If you do, you gain 4 life, draw four cards, put four +1/+1 counters on him, and he
    // deals 4 damage to each opponent."
    supported("Avatar Aang // Aang, Master of Elements");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let aang = t.battlefield(P0, "Avatar Aang");
        assert!(mtg_engine::dfc::transform(&mut t.g, aang));
        to_upkeep(&mut t);
        if gone {
            leave(&mut t, aang);
        }
        let n = usize::from(!gone);
        assert_eq!(resolve_agreeing(&mut t), n);
        assert_eq!(t.life(P0), 20 + 4 * n as i32);
        assert_eq!(t.hand_size(P0), 4 * n);
        assert_eq!(t.life(P1), 20 - 4 * n as i32);
    }
    // Soul Seizer: "When this creature deals combat damage to a player, you may transform it. If
    // you do, attach it to target creature that player controls."
    supported("Soul Seizer // Ghastly Haunting");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let seizer = t.battlefield(P0, "Soul Seizer");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        attacks(&mut t, seizer, &[], Step::CombatDamage);
        if gone {
            leave(&mut t, seizer);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        t.settle();
        assert_eq!(t.obj_now(bears).controller, if gone { P1 } else { P0 });
    }
    // Megatron, Tyrant: "At the beginning of each of your postcombat main phases, you may convert
    // Megatron. If you do, add {C} for each 1 life your opponents have lost this turn."
    supported("Megatron, Tyrant // Megatron, Destructive Force");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let megatron = t.battlefield(P0, "Megatron, Tyrant");
        t.g.lose_life(P1, 3);
        t.set_step(P0, Step::EndOfCombat);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        if gone {
            leave(&mut t, megatron);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let mana = t.g.player(P0).mana_pool.total();
        assert_eq!(mana, if gone { 0 } else { 3 });
    }
    // Ratchet, Field Medic: "Whenever you gain life, you may convert Ratchet. When you do, return
    // target artifact card with mana value less than or equal to the amount of life you gained this
    // turn from your graveyard to the battlefield tapped."
    supported("Ratchet, Field Medic // Ratchet, Rescue Racer");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let ratchet = t.battlefield(P0, "Ratchet, Field Medic");
        let ring = t.graveyard(P0, "Sol Ring");
        t.g.gain_life(P0, 1);
        t.settle();
        if gone {
            leave(&mut t, ratchet);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        t.resolve_all();
        assert_eq!(t.on_battlefield(ring), !gone);
    }
}

#[test]
fn what_cant_transform_isnt_offered_to_be_transformed() {
    cr!("608.2d", "101.2", "702.145b");
    interp!("impossible-choice-options-not-offered");
    // Vildin-Pack Alpha: "Whenever a Werewolf you control enters, you may transform it." Immerwolf:
    // "Non-Human Werewolves you control can't transform." A permanent with daybound transforms only
    // because of that ability (Brutal Cathar).
    let alpha = "Geier Reach Bandit // Vildin-Pack Alpha";
    for name in [alpha, "Immerwolf"] {
        supported(name);
    }
    for (entering, immerwolf, able) in [
        ("Village Messenger", false, true),
        ("Village Messenger", true, true),
        ("Brutal Cathar", false, false),
    ] {
        let mut t = TestGame::new(2);
        let bandit = t.battlefield(P0, "Geier Reach Bandit");
        assert!(mtg_engine::dfc::transform(&mut t.g, bandit));
        if immerwolf {
            t.battlefield(P0, "Immerwolf");
        }
        t.g.recompute();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        let wolf = t.enter(P0, entering);
        t.resolve_all();
        assert_eq!(questions(&t, from), usize::from(able), "{entering}");
        let changed = t.obj_now(wolf).face == object::FaceState::Back;
        assert_eq!(changed, able, "{entering}");
    }
}

#[test]
fn a_second_transformation_is_ignored_but_was_chosen() {
    cr!("701.27g", "701.28f", "118.12", "603.12");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    ruling!(
        "Ratchet, Field Medic // Ratchet, Rescue Racer",
        "Once it has converted due to that triggered ability, the rest of the abilities will resolve and do nothing."
    );
    // Katara, the Fearless: "If a triggered ability of an Ally you control triggers, that ability
    // triggers an additional time." Aang transforms once, but what "if you do" gives comes twice:
    // the player has chosen to transform him both times (Matt Tabak of Wizards, Nov 19, 2025,
    // https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wzglbgmc2p).
    supported("Katara, the Fearless");
    for second in [true, false] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Katara, the Fearless");
        let aang = t.battlefield(P0, "Avatar Aang");
        assert!(mtg_engine::dfc::transform(&mut t.g, aang));
        to_upkeep(&mut t);
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, second);
        t.resolve();
        assert_eq!(t.obj_now(aang).chars.name, "Avatar Aang");
        assert_eq!((t.life(P0), t.life(P1)), (24, 16));
        t.resolve();
        assert_eq!(questions(&t, from), 2);
        assert_eq!(t.obj_now(aang).chars.name, "Avatar Aang");
        let n = if second { 2 } else { 1 };
        assert_eq!((t.life(P0), t.life(P1)), (20 + 4 * n, 20 - 4 * n));
        assert_eq!(t.hand_size(P0), 4 * n as usize);
        assert_eq!(t.counters(aang, PLUS1), 4 * n as u32);
    }
    // So with Megatron, Tyrant's ability copied by Strionic Resonator ("{2}, {T}: Copy target
    // triggered ability you control."): the mana comes twice.
    supported("Strionic Resonator");
    let mut t = TestGame::new(2);
    let megatron = t.battlefield(P0, "Megatron, Tyrant");
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Swamp", 2);
    t.g.lose_life(P1, 3);
    t.set_step(P0, Step::EndOfCombat);
    t.advance_to(P0, Step::PostcombatMain);
    t.settle();
    let ability = *t.g.stack.last().expect("triggered");
    t.activate(P0, resonator, 0, &[e(ability)]).expect("copied");
    t.resolve();
    for n in [1, 2] {
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.g.player(P0).mana_pool.total(), 3 * n);
        let now = t.obj_now(megatron).chars.name.clone();
        assert_eq!(now, "Megatron, Destructive Force");
    }
    // But "when you do" asks what happened (Ratchet, Field Medic): one artifact card returns.
    let mut t = TestGame::new(2);
    let ratchet = t.battlefield(P0, "Ratchet, Field Medic");
    let rings = [t.graveyard(P0, "Sol Ring"), t.graveyard(P0, "Sol Ring")];
    t.g.gain_life(P0, 1);
    t.g.gain_life(P0, 1);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.resolve_all();
    assert_eq!(t.obj_now(ratchet).chars.name, "Ratchet, Rescue Racer");
    let back = rings.iter().filter(|r| t.on_battlefield(**r));
    assert_eq!(back.count(), 1);
    // So with a creature that transforms (no card today has those words): one card is drawn.
    let text =
        "At the beginning of your upkeep, you may transform this creature. When you do, draw a card.";
    let front = custom_card("Test Wolf", "Creature — Human", Some((1, 1)), text);
    let mut def = (*card("Delver of Secrets")).clone();
    def.faces[0].chars = front.faces[0].chars.clone();
    let mut t = TestGame::new(2);
    let wolf = t.custom(P0, def, Zone::Battlefield);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Swamp", 2);
    to_upkeep(&mut t);
    let ability = *t.g.stack.last().expect("triggered");
    t.activate(P0, resonator, 0, &[e(ability)]).expect("copied");
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.resolve_all();
    assert_eq!(t.obj_now(wolf).chars.name, "Insectile Aberration");
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn an_exchange_a_fight_or_an_attaching_isnt_offered_without_both() {
    cr!("608.2d", "400.7", "701.12a", "701.14b", "701.3b");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Perplexing Chimera",
        "If Perplexing Chimera leaves the battlefield or the spell leaves the stack before the triggered ability resolves, you can’t make the exchange."
    );
    ruling!(
        "Grothama, All-Devouring",
        "Once Grothama has been defeated, any remaining attacking creatures can't fight it."
    );
    // Perplexing Chimera: "Whenever an opponent casts a spell, you may exchange control of this
    // creature and that spell. If you do, you may choose new targets for the spell."
    supported("Perplexing Chimera");
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Gone {
        Neither,
        This,
        Other,
    }
    for gone in [Gone::Neither, Gone::This, Gone::Other] {
        let mut t = TestGame::new(2);
        let chimera = t.battlefield(P0, "Perplexing Chimera");
        t.lands(P1, "Mountain", 1);
        let shock = t.hand(P1, "Shock");
        let shock = t.cast_with(P1, shock, &[Entity::Player(P0)]).expect("cast");
        t.settle();
        match gone {
            Gone::Neither => {}
            Gone::This => leave(&mut t, chimera),
            Gone::Other => assert!(t.g.counter(shock, None)),
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve();
        // (Whether to exchange them, and whether to choose new targets.)
        let asked = questions(&t, from);
        assert_eq!(asked > 0, gone == Gone::Neither, "{gone:?}");
        t.resolve_all();
        let want = match gone {
            Gone::Neither => (20, 18),
            Gone::This => (18, 20),
            Gone::Other => (20, 20),
        };
        assert_eq!((t.life(P0), t.life(P1)), want, "{gone:?}");
        if gone != Gone::This {
            let to = if gone == Gone::Neither { P1 } else { P0 };
            assert_eq!(t.obj_now(chimera).controller, to, "{gone:?}");
        }
    }
    // Grothama, All-Devouring: "Other creatures have 'Whenever this creature attacks, you may have
    // it fight Grothama, All-Devouring.'"
    supported("Grothama, All-Devouring");
    for gone in [Gone::Neither, Gone::This, Gone::Other] {
        let mut t = TestGame::new(2);
        let grothama = t.battlefield(P1, "Grothama, All-Devouring");
        let wurm = t.battlefield(P0, "Craw Wurm");
        attacks(&mut t, wurm, &[], Step::DeclareAttackers);
        match gone {
            Gone::Neither => {}
            Gone::This => leave(&mut t, wurm),
            Gone::Other => leave(&mut t, grothama),
        }
        while t.stack_len() > 1 {
            t.resolve();
        }
        assert_eq!(
            resolve_agreeing(&mut t),
            usize::from(gone == Gone::Neither),
            "{gone:?}"
        );
        if gone == Gone::Neither {
            assert_eq!(t.obj(grothama).damage, 6);
            assert!(!t.on_battlefield(wurm));
        }
    }
    // Magitek Scythe: "When this Equipment enters, you may attach it to target creature you control.
    // If you do, that creature gains first strike until end of turn ..."
    supported("Magitek Scythe");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        let scythe = t.enter(P0, "Magitek Scythe");
        t.settle();
        if gone {
            leave(&mut t, scythe);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        t.g.recompute();
        let first_strike = keywords::KeywordKind::FirstStrike;
        assert_eq!(t.obj_now(bears).chars.has_keyword(first_strike), !gone);
    }
    // Gustcloak Harrier: "Whenever this creature becomes blocked, you may untap it and remove it
    // from combat."
    supported("Gustcloak Harrier");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let harrier = t.battlefield(P0, "Gustcloak Harrier");
        let blocker = t.battlefield(P1, "Wind Drake");
        attacks(&mut t, harrier, &[blocker], Step::DeclareBlockers);
        if gone {
            leave(&mut t, harrier);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        if !gone {
            assert!(!t.obj_now(harrier).tapped);
        }
    }
}

#[test]
fn any_number_of_counters_goes_up_to_how_many_can_be_moved() {
    cr!("122.5", "107.1c", "608.2d");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    // Forgotten Ancient: "At the beginning of your upkeep, you may move any number of +1/+1 counters
    // from this creature onto other creatures." Melira's Keepers "can't have counters put on it":
    // it's not asked about; nor is a creature once no counters are left.
    supported("Forgotten Ancient");
    supported("Melira's Keepers");
    for (first, asked) in [(1, vec![(0, 3), (0, 2)]), (3, vec![(0, 3)])] {
        let mut t = TestGame::new(2);
        let ancient = t.battlefield(P0, "Forgotten Ancient");
        t.g.add_counters(e(ancient), PLUS1, 3, None);
        let keepers = t.battlefield(P0, "Melira's Keepers");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Number, Answer::Number(first));
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        assert_eq!(resolve_agreeing(&mut t), 1);
        assert_eq!(numbers(&t, from), asked);
        assert_eq!(t.counters(keepers, PLUS1), 0);
        let mut got = [t.counters(bears, PLUS1), t.counters(giant, PLUS1)];
        got.sort();
        let want = if first == 1 { [1, 1] } else { [0, 3] };
        assert_eq!(got, want);
        assert_eq!(t.counters(ancient, PLUS1), 3 - got[0] - got[1]);
    }
    // Aetherborn Marauder: "When this creature enters, move any number of +1/+1 counters from other
    // permanents you control onto this creature." Only those that have some are asked about.
    supported("Aetherborn Marauder");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(e(bears), PLUS1, 2, None);
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    let marauder = t.enter(P0, "Aetherborn Marauder");
    t.resolve_all();
    assert_eq!(numbers(&t, from), [(0, 2)]);
    assert_eq!(t.counters(marauder, PLUS1), 2);
    // Resourceful Defense: "{4}{W}: Move any number of counters from target permanent you control
    // onto a second target permanent you control." How many of each kind.
    supported("Resourceful Defense");
    let mut t = TestGame::new(2);
    let defense = t.battlefield(P0, "Resourceful Defense");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(e(bears), PLUS1, 2, None);
    t.g.add_counters(e(bears), "flying", 1, None);
    t.lands(P0, "Plains", 5);
    let from = t.asked().len();
    t.activate(P0, defense, 0, &[e(bears), e(giant)])
        .expect("activated");
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.resolve();
    let asked = numbers(&t, from);
    let mut offered: Vec<i64> = asked.into_iter().map(|(_, most)| most).collect();
    offered.sort();
    assert_eq!(offered, [1, 2]);
    for kind in [PLUS1, "flying"] {
        assert_eq!(t.counters(giant, kind), 1, "{kind}");
    }
    assert_eq!(t.counters(bears, PLUS1), 1);
    assert_eq!(t.counters(bears, "flying"), 0);
}

#[test]
fn what_has_left_isnt_offered_to_be_airbent_or_to_hold_back_its_combat_damage() {
    cr!("608.2d", "400.7", "701.65a", "118.12");
    interp!("impossible-choice-options-not-offered");
    interp!("if-you-do-holds-though-the-action-was-replaced");
    // Monk Gyatso: "Whenever another creature you control becomes the target of a spell or
    // ability, you may airbend that creature."
    supported("Monk Gyatso");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Monk Gyatso");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P1, "Mountain", 1);
        let shock = t.hand(P1, "Shock");
        t.cast_with(P1, shock, &[e(bears)]).expect("cast");
        t.settle();
        assert_eq!(t.stack_len(), 2);
        if gone {
            t.g.destroy(bears, None);
            t.settle();
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(questions(&t, from), usize::from(!gone));
        let to = if gone {
            Zone::Graveyard(P0)
        } else {
            Zone::Exile
        };
        assert_eq!(t.obj_now(bears).zone, to);
    }
    // Cloak of Confusion: "Whenever enchanted creature attacks and isn't blocked, you may have it
    // assign no combat damage this turn. If you do, defending player discards a card at random."
    supported("Cloak of Confusion");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let cloak = t.battlefield(P0, "Cloak of Confusion");
        t.g.attach(cloak, e(bears));
        t.hand(P1, "Shock");
        attacks(&mut t, bears, &[], Step::DeclareBlockers);
        if gone {
            leave(&mut t, bears);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        assert_eq!(t.hand_size(P1), usize::from(gone));
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), 20);
    }
    // Giant Ambush Beetle: "When this creature enters, you may have target creature block it this
    // turn if able."
    supported("Giant Ambush Beetle");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        let beetle = t.enter(P0, "Giant Ambush Beetle");
        t.settle();
        if gone {
            leave(&mut t, beetle);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
    }
}

#[test]
fn an_aura_isnt_offered_to_be_returned_attached_to_what_it_cant_enchant() {
    cr!("608.2d", "303.4i", "400.7");
    interp!("impossible-choice-options-not-offered");
    // Dragon Breath (red): "When a creature with mana value 6 or greater enters, you may return
    // this card from your graveyard to the battlefield attached to that creature." Akroma, Angel
    // of Wrath has protection from red.
    supported("Dragon Breath");
    for (name, gone, offered) in [
        ("Craw Wurm", false, true),
        ("Craw Wurm", true, false),
        ("Akroma, Angel of Wrath", false, false),
    ] {
        let mut t = TestGame::new(2);
        let breath = t.graveyard(P0, "Dragon Breath");
        let creature = t.enter(P0, name);
        t.settle();
        if gone {
            leave(&mut t, creature);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(offered), "{name}");
        let now = t.obj_now(breath);
        let (zone, to) = match offered {
            true => (Zone::Battlefield, Some(e(creature))),
            false => (Zone::Graveyard(P0), None),
        };
        assert_eq!((now.zone, now.attached_to), (zone, to), "{name}");
    }
    // An Equipment enters unattached instead. Sword of the Meek: "Whenever a 1/1 creature you
    // control enters, you may return this card from your graveyard to the battlefield, then attach
    // it to that creature."
    ruling!(
        "Sword of the Meek",
        "most likely because that creature has left the battlefield, Sword of the Meek returns to the battlefield and remains unattached."
    );
    supported("Sword of the Meek");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let sword = t.graveyard(P0, "Sword of the Meek");
        let elves = t.enter(P0, "Llanowar Elves");
        t.settle();
        if gone {
            leave(&mut t, elves);
        }
        assert_eq!(resolve_agreeing(&mut t), 1);
        let now = t.obj_now(sword);
        assert_eq!(now.zone, Zone::Battlefield);
        assert_eq!(now.attached_to, (!gone).then_some(e(elves)));
    }
}

#[test]
fn exiling_kaya_isnt_offered_once_kaya_is_gone() {
    cr!("608.2d", "400.7");
    interp!("impossible-choice-options-not-offered");
    // "0: Exile Kaya or up to one target creature. Return that card to the battlefield under its
    // owner's control at the beginning of your next upkeep. You lose 2 life."
    const KAYA: &str = "Kaya, Ghost Assassin";
    supported(KAYA);
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let kaya = t.battlefield(P0, KAYA);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.activate(P0, kaya, 0, &[e(bears)]).unwrap();
        if gone {
            t.g.destroy(kaya, None);
            t.settle();
        }
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.resolve();
        let asked = (t.asked()[from..].iter())
            .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
            .count();
        assert_eq!(asked, usize::from(!gone));
        let exiled = if gone { "Grizzly Bears" } else { KAYA };
        assert!(t.in_exile(exiled));
        assert_eq!(t.on_battlefield(bears), !gone);
        assert_eq!(t.life(P0), 18);
        t.clear_answers();
        to_upkeep(&mut t);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(exiled).len(), 1);
    }
}

#[test]
fn what_a_merged_permanent_became_is_offered_while_a_card_of_it_is_there() {
    cr!("608.2d", "400.7", "731.3c");
    interp!("impossible-choice-options-not-offered");
    // Zodiac Dragon: "When this creature is put into your graveyard from the battlefield, you may
    // return it to your hand." Gemrazer has mutated over it.
    supported("Zodiac Dragon");
    supported("Gemrazer");
    for gone in [
        &[][..],
        &["Zodiac Dragon"],
        &["Gemrazer"],
        &["Zodiac Dragon", "Gemrazer"],
    ] {
        let mut t = TestGame::new(2);
        let dragon = t.battlefield(P0, "Zodiac Dragon");
        let gemrazer = t.hand(P0, "Gemrazer");
        t.lands(P0, "Forest", 3);
        t.cast(P0, gemrazer)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(dragon)
            .go();
        t.answer(P0, DecisionKind::Option, Answer::Index(0));
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
        let merged = t.named_on_battlefield("Gemrazer")[0];
        t.g.destroy(merged, None);
        t.settle();
        for name in gone {
            assert!(t.in_graveyard(P0, name));
            let card = t.g.players[P0.idx()].graveyard.clone();
            let card = card.into_iter().find(|c| t.g.obj(*c).chars.name == *name);
            leave(&mut t, card.unwrap());
        }
        assert_eq!(
            resolve_agreeing(&mut t),
            usize::from(gone.len() < 2),
            "{gone:?}"
        );
        for name in ["Zodiac Dragon", "Gemrazer"] {
            assert_eq!(
                t.in_hand(P0, name),
                !gone.contains(&name),
                "{gone:?} {name}"
            );
        }
    }
}

#[test]
fn a_commander_put_into_the_command_zone_isnt_offered_to_be_exiled() {
    cr!("608.2d", "400.7", "903.9a");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Iname, Life Aspect",
        "you may choose to put it in the command zone after it dies, but if you do, you won't be able to exile it."
    );
    supported("Iname, Life Aspect");
    for moved in [false, true] {
        let mut t = TestGame::with_config(
            2,
            game::GameConfig {
                variant: game::Variant::Commander,
                ..Default::default()
            },
        );
        let iname = t.battlefield(P0, "Iname, Life Aspect");
        t.g.objects[iname.0 as usize].is_commander = true;
        t.g.players[P0.idx()]
            .commander_names
            .push("Iname, Life Aspect".into());
        let spirit = t.graveyard(P0, "Kami of Ancient Law");
        t.answer_yes(P0, moved);
        t.answer_targets(P0, &[e(spirit)]);
        t.g.destroy(iname, None);
        t.settle();
        t.clear_answers();
        let to = if moved {
            Zone::Command
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.obj_now(iname).zone, to);
        assert_eq!(resolve_agreeing(&mut t) > 0, !moved);
        assert_eq!(t.in_hand(P0, "Kami of Ancient Law"), !moved);
    }
}

/// The zones in which there's a card (or a copy) named `name`.
pub(crate) fn everywhere(t: &TestGame, name: &str) -> Vec<Zone> {
    (t.g.objects.iter())
        .filter(|o| t.g.is_live(o.id) && o.card.as_ref().is_some_and(|d| d.name == name))
        .map(|o| o.zone)
        .collect()
}

/// Mana of every type for P0, more than any card here costs.
pub(crate) fn rich(t: &mut TestGame) {
    use mtg_engine::mana::ManaType::*;
    for ty in [W, U, B, R, G, C] {
        t.g.players[P0.idx()].mana_pool.add_type(ty, 10);
    }
}

#[test]
fn a_card_that_has_left_isnt_offered_to_be_cast() {
    cr!("608.2d", "608.2g", "400.7");
    interp!("impossible-choice-options-not-offered");
    // "At the beginning of your end step, if you gained life this turn, you may cast this creature
    // from your graveyard"; "Whenever another Phoenix you control dies, you may cast this card from
    // your graveyard". It's cast from there, or not at all: what it became isn't that card.
    for name in ["Sproutback Trudge", "Syrix, Carrier of the Flame"] {
        supported(name);
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            let card = t.graveyard(P0, name);
            if name == "Sproutback Trudge" {
                t.set_step(P0, Step::PostcombatMain);
                t.g.gain_life(P0, 3);
                t.advance_to(P0, Step::End);
            } else {
                let phoenix = t.battlefield(P0, "Skarrgan Firebird");
                t.g.destroy(phoenix, None);
            }
            t.settle();
            if gone {
                exile_from_graveyard(&mut t, card);
            }
            rich(&mut t);
            assert_eq!(resolve_agreeing(&mut t), usize::from(!gone), "{name}");
            let want = if gone { Zone::Exile } else { Zone::Stack };
            assert_eq!(everywhere(&t, name), vec![want], "{name}");
        }
    }
    // Power Pack: "... exile target instant or sorcery card from your graveyard chosen at random.
    // At the beginning of your next upkeep, you may cast that card without paying its mana cost."
    // Not once it has left exile, even if it has come back.
    supported("Power Pack");
    for (moves, castable) in [
        (vec![], true),
        (vec![Zone::Graveyard(P0)], false),
        (vec![Zone::Hand(P0)], false),
        (vec![Zone::Graveyard(P0), Zone::Exile], false),
    ] {
        let mut t = TestGame::new(2);
        let pack = t.battlefield(P0, "Power Pack");
        let card = t.graveyard(P0, "Divination");
        attacks(&mut t, pack, &[], Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.zone(card), Zone::Exile);
        for zone in &moves {
            let now = t.g.current(card);
            t.g.move_object(now, *zone, MoveCause::Effect, None);
        }
        let last = moves.last().copied().unwrap_or(Zone::Exile);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(castable), "{moves:?}");
        let want = if castable { Zone::Stack } else { last };
        assert_eq!(everywhere(&t, "Divination"), vec![want], "{moves:?}");
    }
    // Surge to Victory: "Whenever a creature you control deals combat damage to a player this turn,
    // copy the exiled card. You may cast the copy without paying its mana cost." There's no copy of
    // a card that isn't in exile, so nothing to cast.
    supported("Surge to Victory");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let card = t.graveyard(P0, "Divination");
        let bears = t.battlefield(P0, "Grizzly Bears");
        rich(&mut t);
        let surge = t.hand(P0, "Surge to Victory");
        t.cast_with(P0, surge, &[e(card)]).expect("cast");
        t.resolve();
        assert_eq!(t.zone(card), Zone::Exile);
        if gone {
            let now = t.g.current(card);
            t.g.move_object(now, Zone::Hand(P0), MoveCause::Effect, None);
        }
        attacks(&mut t, bears, &[], Step::CombatDamage);
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        assert_eq!(t.stack_len(), usize::from(!gone));
    }
}

#[test]
fn each_of_several_cards_is_cast_or_not_and_only_from_where_it_was() {
    cr!("608.2g", "608.2d", "400.7", "601.2h");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Finale of Promise",
        "first you cast the target instant card and/or the target sorcery card in either order"
    );
    ruling!(
        "Finale of Promise",
        "once you cast that card once, it can't be cast a second time"
    );
    // "You may cast up to one target instant card and/or up to one target sorcery card from your
    // graveyard each with mana value X or less without paying their mana costs."
    supported("Finale of Promise");
    supported("Harvest Pyre");
    let finale = |t: &mut TestGame, instant: ObjectId, sorcery: ObjectId| {
        rich(t);
        let card = t.hand(P0, "Finale of Promise");
        (t.cast(P0, card).x(4))
            .targets(&[e(instant)])
            .targets(&[e(sorcery)])
            .go();
        t.clear_answers();
    };
    // Either of them, both, or neither.
    for (first, second) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = TestGame::new(2);
        let instant = t.graveyard(P0, "Think Twice");
        let sorcery = t.graveyard(P0, "Divination");
        finale(&mut t, instant, sorcery);
        t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1]));
        t.answer_yes(P0, first).answer_yes(P0, second);
        let from = t.asked().len();
        t.resolve();
        assert_eq!(questions(&t, from), 2);
        for (name, cast) in [("Think Twice", first), ("Divination", second)] {
            let want = if cast {
                Zone::Stack
            } else {
                Zone::Graveyard(P0)
            };
            assert_eq!(everywhere(&t, name), vec![want], "{first} {second}");
        }
    }
    // Harvest Pyre: "As an additional cost to cast this spell, exile X cards from your graveyard."
    // The sorcery card exiled that way can't be cast any more; cast first, it can't be exiled.
    for order in [[0, 1], [1, 0]] {
        let mut t = TestGame::new(2);
        let instant = t.graveyard(P0, "Harvest Pyre");
        let sorcery = t.graveyard(P0, "Divination");
        let wurm = t.battlefield(P1, "Craw Wurm");
        finale(&mut t, instant, sorcery);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order.to_vec()));
        t.answer_yes(P0, true).answer_yes(P0, true);
        let pyre_first = order == [0, 1];
        t.answer(P0, DecisionKind::X, Answer::Number(i64::from(pyre_first)));
        t.answer_targets(P0, &[e(wurm)]);
        let from = t.asked().len();
        t.resolve();
        assert_eq!(questions(&t, from), if pyre_first { 1 } else { 2 });
        assert_eq!(everywhere(&t, "Harvest Pyre"), vec![Zone::Stack]);
        let want = if pyre_first { Zone::Exile } else { Zone::Stack };
        assert_eq!(everywhere(&t, "Divination"), vec![want], "{order:?}");
    }
    // Incubation // Incongruity is a sorcery card and an instant card: the target of both, but
    // cast once.
    let mut t = TestGame::new(2);
    let split = t.graveyard(P0, "Incubation // Incongruity");
    t.battlefield(P1, "Craw Wurm");
    finale(&mut t, split, split);
    t.answer_yes(P0, true).answer_yes(P0, true);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(questions(&t, from), 1);
    assert_eq!(
        everywhere(&t, "Incubation // Incongruity"),
        vec![Zone::Stack]
    );
}

#[test]
fn a_card_that_cant_be_played_now_isnt_offered() {
    cr!("608.2d", "608.2g", "305.2b", "305.3", "601.3");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Djinn of Wishes",
        "you can play it only if it's your turn and you haven't yet played a land this turn"
    );
    // "Reveal the top card of your library. You may play that card without paying its mana cost. If
    // you don't, exile it."
    supported("Djinn of Wishes");
    for (card, turn, land_played, playable) in [
        ("Forest", P0, false, true),
        ("Forest", P0, true, false),
        ("Forest", P1, false, false),
        ("Divination", P1, false, true),
        // No artifact or enchantment to destroy.
        ("Disenchant", P0, false, false),
    ] {
        let mut t = TestGame::new(2);
        let djinn = t.battlefield(P0, "Djinn of Wishes");
        t.g.add_counters(e(djinn), "wish", 1, None);
        t.library_top(P0, card);
        t.set_step(turn, Step::PrecombatMain);
        if land_played {
            let land = t.hand(P0, "Island");
            t.play_land(P0, land).expect("played");
        }
        rich(&mut t);
        t.g.turn.priority = Some(P0);
        t.activate(P0, djinn, 0, &[]).expect("activated");
        let case = format!("{card} {turn:?} {land_played}");
        assert_eq!(resolve_agreeing(&mut t), usize::from(playable), "{case}");
        let want = match (playable, card) {
            (false, _) => Zone::Exile,
            (true, "Forest") => Zone::Battlefield,
            _ => Zone::Stack,
        };
        assert_eq!(everywhere(&t, card), vec![want], "{case}");
    }
}
