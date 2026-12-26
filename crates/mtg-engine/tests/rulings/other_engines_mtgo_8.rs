//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`) in few words, as a crash or an interaction: what the rules say happens there.

use crate::r_p015_common::energy;
use crate::r_p081_common::{priority_steps, tapped};
use crate::r_p108_common::{obj, put_counters};
use crate::r_s01_common::{
    attack_with, creatures, stack_library, supported, tokens, watch, with_subtype,
};
use crate::r_s02_common::destroy;
use crate::r_s04_common::graveyard_names;
use crate::r_s06_common::activate_containing;
use crate::r_s11_common::turn_face_up;
use crate::r_s25_common::cast_new;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::player_control::can_see;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn game() -> TestGame {
    game_of(2)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The ways `p` may cast the card now.
fn casts(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let card = t.g.current(card);
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

#[test]
fn magecraft_triggers_for_chain_of_smog_and_each_of_its_copies() {
    cr!("603.2", "707.10");
    supported("Witherbloom Apprentice");
    // "That player may copy this spell and may choose a new target for that copy." P0 has no
    // cards to discard and copies it twice.
    let mut t = game();
    t.battlefield(P0, "Witherbloom Apprentice");
    cast_new(&mut t, P0, "Chain of Smog", &[pl(P0)]);
    for copy in [true, true, false] {
        t.answer_yes(P0, copy);
        if copy {
            t.answer_yes(P0, false);
        }
    }
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (23, 17));
}

#[test]
fn invasion_of_ikoria_not_cast_finds_a_creature_of_mana_value_zero() {
    cr!("107.3g", "107.3i", "107.3m");
    supported("Invasion of Ikoria // Zilortha, Apex of Ikoria");
    supported("Deputy of Detention");
    // "When this Siege enters, search your library and/or graveyard for a non-Human creature
    // card with mana value X or less and put it onto the battlefield."
    let mut t = game();
    let thopter = t.graveyard(P0, "Ornithopter");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let siege = t.enter(P0, "Invasion of Ikoria // Zilortha, Apex of Ikoria");
    t.settle();
    t.answer_choose(P0, &[obj(thopter)]);
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.on_battlefield(siege) && t.on_battlefield(thopter));
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    let offered = |id: ObjectId| {
        t.offered_since(from).iter().any(|(_, d)| {
            matches!(d, Decision::ChooseEntities { candidates, .. }
                if candidates.contains(&obj(id)))
        })
    };
    assert!(!offered(bears));
    // Cast with X = 2 it finds Grizzly Bears; back from Deputy of Detention's exile, X is 0.
    let mut t = game();
    let [thopter, lions, bears] =
        ["Ornithopter", "Savannah Lions", "Grizzly Bears"].map(|n| t.graveyard(P0, n));
    t.lands(P0, "Forest", 4);
    let siege = t.hand(P0, "Invasion of Ikoria // Zilortha, Apex of Ikoria");
    t.cast(P0, siege).x(2).go();
    t.resolve();
    t.answer_choose(P0, &[obj(bears)]);
    t.resolve_all();
    assert!(t.on_battlefield(siege) && t.on_battlefield(bears));
    let cast = t.g.current(siege);
    t.answer_targets(P1, &[obj(cast)]);
    let deputy = t.enter(P1, "Deputy of Detention");
    t.resolve_all();
    assert_eq!(t.zone(siege), Zone::Exile);
    destroy(&mut t, deputy);
    t.answer_choose(P0, &[obj(thopter)]);
    let from = t.asked().len();
    t.resolve_all();
    assert!(t.on_battlefield(siege) && t.on_battlefield(thopter));
    assert!(!t.offered_since(from).iter().any(|(_, d)| {
        matches!(d, Decision::ChooseEntities { candidates, .. }
            if candidates.contains(&obj(lions)))
    }));
}

#[test]
fn nahiris_equipment_goes_to_one_of_two_soldiers() {
    cr!("614.6", "701.3a");
    supported("Nahiri, the Lithomancer");
    // "+2: Create a 1/1 white Kor Soldier creature token. You may attach an Equipment you
    // control to it."
    let mut t = game();
    t.battlefield(P0, "Parallel Lives");
    let blade = t.battlefield(P0, "Bonesplitter");
    let nahiri = t.battlefield(P0, "Nahiri, the Lithomancer");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(blade)]);
    t.activate(P0, nahiri, 0, &[]).unwrap();
    t.resolve_all();
    let mut powers: Vec<_> = tokens(&t, P0).iter().map(|s| t.pt(*s)).collect();
    powers.sort();
    assert_eq!(powers, [(1, 1), (3, 1)]);
}

#[test]
fn a_shield_counter_used_up_by_damage_changes_no_controller() {
    cr!("122.1c");
    // P0 controls P1's Bears until end of turn.
    let mut t = game();
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.g.add_counters(obj(bears), "shield", 1, None);
    cast_new(&mut t, P0, "Act of Treason", &[obj(bears)]);
    t.resolve_all();
    cast_new(&mut t, P1, "Shock", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(
        (t.counters(bears, "shield"), t.obj_now(bears).damage),
        (0, 0)
    );
    assert_eq!(t.obj_now(bears).controller, P0);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj_now(bears).controller, P1);
}

#[test]
fn amalia_and_wildgrowth_walker_go_on_until_her_power_is_twenty() {
    cr!("701.44a", "104.4b");
    // "Whenever you gain life, Amalia Benavides Aguirre explores. Then destroy all other
    // creatures if its power is exactly 20." and "Whenever a creature you control explores,
    // put a +1/+1 counter on this creature and you gain 3 life."
    let mut t = game();
    let amalia = t.battlefield(P0, "Amalia Benavides Aguirre");
    let walker = t.battlefield(P0, "Wildgrowth Walker");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.library_top(P0, "Craw Wurm");
    t.g.gain_life(P0, 1);
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    // The loop has a way to stop: 18 explorations make her 20/20. The Walker's ability has
    // triggered for the last of them too, and she explores once more.
    assert!(!t.g.is_over());
    assert!(!t.on_battlefield(walker) && !t.on_battlefield(bears));
    assert_eq!(t.pt(amalia), (21, 21));
    assert_eq!(t.life(P0), 20 + 1 + 18 * 3);
}

#[test]
fn chthonian_nightmare_returns_ornithopter_for_nothing_and_amped_raptor_for_two() {
    cr!("602.2b", "107.3a", "608.2c");
    supported("Amped Raptor");
    // "Pay X {E}, Sacrifice a creature, Return this enchantment to its owner's hand: Return
    // target creature card with mana value X from your graveyard to the battlefield." and
    // "When this creature enters, you get {E}{E}. Then if you cast it from your hand, exile
    // cards from the top of your library until ..."
    for (card, x) in [("Ornithopter", 0), ("Amped Raptor", 2)] {
        let mut t = game();
        let nightmare = t.battlefield(P0, "Chthonian Nightmare");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let target = t.graveyard(P0, card);
        t.g.add_counters(pl(P0), "energy", x, None);
        t.answer(P0, DecisionKind::X, Answer::Number(x as i64));
        t.activate(P0, nightmare, 0, &[obj(target)]).unwrap();
        assert_eq!(energy(&t, P0), 0);
        t.resolve_all();
        assert!(t.on_battlefield(target) && !t.on_battlefield(bears));
        assert_eq!(energy(&t, P0), x, "{card}");
        assert!(t.g.exile.is_empty());
    }
}

#[test]
fn a_sorcery_with_plot_that_forgers_foundry_exiles_isnt_plotted() {
    cr!("702.170a", "702.170d", "607.2b");
    supported("Forger's Foundry");
    supported("Lock and Load");
    let mut t = game();
    let foundry = t.battlefield(P0, "Forger's Foundry");
    t.lands(P0, "Island", 2);
    let card = t.hand(P0, "Lock and Load");
    t.activate(P0, foundry, 0, &[]).unwrap();
    t.answer_yes(P0, true);
    t.cast(P0, card).go();
    t.resolve_all();
    assert_eq!(t.zone(card), Zone::Exile);
    // On a later turn it can't be cast from exile as a plotted card, only with the Foundry's
    // last ability.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(casts(&mut t, P0, card), []);
    t.lands(P0, "Island", 3);
    let hand = t.hand_size(P0);
    let now = t.g.current(card);
    t.answer_choose_moved(P0, &[obj(now)]);
    t.answer_yes(P0, true);
    t.activate(P0, foundry, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(t.zone(card), Zone::Graveyard(P0));
}

#[test]
fn a_manifested_card_leaves_the_graveyard_only_if_it_was_there() {
    cr!("701.40a", "701.58a", "603.2");
    supported("Tormod, the Desecrator");
    supported("Ghastly Conscription");
    // "Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie
    // creature token."
    // The top card of the library is manifested, or cloaked: then it has ward {2}.
    for (name, ward) in [("Soul Summons", false), ("Cryptic Coat", true)] {
        supported(name);
        let mut t = game();
        t.battlefield(P0, "Tormod, the Desecrator");
        cast_new(&mut t, P0, name, &[]);
        t.resolve_all();
        let all = creatures(&t, P0);
        assert_eq!(all.len(), 2, "{name}");
        let face_down = all.into_iter().find(|c| t.obj_now(*c).face_down);
        let card = t.obj_now(face_down.unwrap());
        assert_eq!(card.has_keyword(KeywordKind::Ward), ward, "{name}");
        assert!(tokens(&t, P0).is_empty());
    }
    // Two cards exiled together and manifested.
    let mut t = game();
    t.battlefield(P0, "Tormod, the Desecrator");
    t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Hill Giant");
    cast_new(&mut t, P0, "Ghastly Conscription", &[pl(P0)]);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
    let face_down = creatures(&t, P0)
        .into_iter()
        .filter(|c| t.obj_now(*c).face_down);
    assert_eq!(face_down.count(), 2);
}

#[test]
fn a_treasure_made_by_firions_copy_of_an_equipment_works() {
    cr!("707.2", "603.7a", "111.10a");
    supported("Firion, Wild Rose Warrior");
    supported("Goldvein Pick");
    // "Whenever a nontoken Equipment you control enters, create a token that's a copy of it,
    // except it has "This Equipment's equip abilities cost {2} less to activate." Sacrifice
    // that token at the beginning of the next upkeep."; "Whenever equipped creature deals
    // combat damage to a player, create a Treasure token."; equip {1}.
    let mut t = game();
    t.battlefield(P0, "Firion, Wild Rose Warrior");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.enter(P0, "Goldvein Pick");
    t.resolve_all();
    let pick = tokens(&t, P0)[0];
    t.activate(P0, pick, 0, &[obj(bears)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
    attack_with(&mut t, &[(bears, pl(P1))]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 17);
    let treasures = with_subtype(&t, P0, "Treasure");
    assert_eq!(treasures.len(), 1);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(pick));
    t.activate(P0, treasures[0], 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    assert!(!t.on_battlefield(treasures[0]));
}

#[test]
fn a_taken_spell_that_lost_its_target_goes_to_its_owners_graveyard() {
    cr!("608.2b", "115.7d", "117.3b");
    supported("Commandeer");
    let mut t = game();
    let bears = t.battlefield(P1, "Grizzly Bears");
    let bolt = cast_new(&mut t, P0, "Lightning Bolt", &[obj(bears)]);
    cast_new(&mut t, P1, "Commandeer", &[obj(bolt)]);
    // The Bolt has lost its target when it changes controllers; P1 leaves it unchanged.
    destroy(&mut t, bears);
    t.answer_yes(P1, false);
    assert!(t.g.run_until(10, |g| g.stack.len() == 1));
    assert_eq!(t.obj_now(bolt).controller, P1);
    assert_eq!(t.g.turn.priority, Some(P0));
    assert!(t.g.run_until(10, |g| g.stack.is_empty()));
    assert_eq!(t.stack_len(), 0);
    let asked = [P0, P1].map(|p| priority_steps(&mut t, p));
    assert_eq!(t.zone(bolt), Zone::Graveyard(P0));
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    // The game goes on: both players can act.
    t.lands(P0, "Forest", 2);
    t.lands(P1, "Forest", 2);
    for p in [P0, P1] {
        t.advance_to(p, Step::PrecombatMain);
        let card = t.hand(p, "Grizzly Bears");
        assert_eq!(casts(&mut t, p, card).len(), 1);
    }
    // Each was asked for an action in the phase in which the Bolt left the stack.
    for steps in asked {
        assert_eq!(steps.lock().unwrap().first(), Some(&Step::PrecombatMain));
    }
}

#[test]
fn deadly_precision_cast_through_hama_keeps_its_additional_cost() {
    cr!("118.9d", "601.2b");
    ruling!(
        "Hama, the Bloodbender",
        "If the spell has mandatory additional costs, you must pay those."
    );
    supported("Hama, the Bloodbender");
    supported("Deadly Precision");
    // "As an additional cost to cast this spell, pay {4} or sacrifice an artifact or
    // creature."
    let mut t = game();
    let card = t.graveyard(P1, "Deadly Precision");
    t.answer_targets(P0, &[pl(P1)]);
    t.answer_choose(P0, &[obj(card)]);
    let hama = t.enter(P0, "Hama, the Bloodbender");
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(t.zone(card), Zone::Exile);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let relic = t.battlefield(P0, "Darksteel Relic");
    // Waterbend {1}: Hama is tapped for it. Without lands, only a sacrifice pays the rest.
    t.answer_choose(P0, &[obj(hama)]);
    t.answer_choose(P0, &[obj(relic)]);
    let pay = CastMethod::Alternative(mtg_engine::casting::PERMISSION_COST);
    t.cast(P0, card).method(pay).target(bears).go();
    assert!(tapped(&t, hama) && !t.on_battlefield(relic));
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
}

#[test]
fn kangee_blocks_while_another_player_is_attacked_too() {
    cr!("802.4", "509.1i");
    supported("Kangee, Sky Warden");
    // "Whenever Kangee blocks, blocking creatures with flying get +0/+2 until end of turn."
    let mut t = game_of(3);
    let attackers = [0; 2].map(|_| t.battlefield(P0, "Hill Giant"));
    let kangee = t.battlefield(P1, "Kangee, Sky Warden");
    let crow = t.battlefield(P2, "Storm Crow");
    attack_with(&mut t, &[(attackers[0], pl(P1)), (attackers[1], pl(P2))]);
    for (p, blocker, attacker) in [(P1, kangee, attackers[0]), (P2, crow, attackers[1])] {
        let blocks = Answer::Blockers(vec![(blocker, attacker)]);
        t.answer(p, DecisionKind::Blockers, blocks);
    }
    let step = |g: &Game| g.turn.step == Step::DeclareBlockers && !g.stack.is_empty();
    assert!(t.g.run_until(1000, step));
    assert_eq!(t.stack_len(), 1);
    t.resolve();
    assert_eq!((t.pt(kangee), t.pt(crow)), ((3, 5), (1, 4)));
}

#[test]
fn kharn_must_block_though_the_first_defending_player_cant() {
    cr!("802.4", "509.1c");
    supported("Khârn the Betrayer");
    // "Khârn the Betrayer attacks or blocks each combat if able."
    let mut t = game_of(3);
    let attackers = [0; 2].map(|_| t.battlefield(P0, "Hill Giant"));
    let idle = t.battlefield(P1, "Grizzly Bears");
    t.g.objects[idle.0 as usize].tapped = true;
    t.battlefield(P2, "Khârn the Betrayer");
    attack_with(&mut t, &[(attackers[0], pl(P1)), (attackers[1], pl(P2))]);
    for p in [P1, P2] {
        t.answer(p, DecisionKind::Blockers, Answer::Blockers(vec![]));
    }
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!((t.life(P1), t.life(P2)), (17, 20));
}

#[test]
fn opposition_agents_controller_sees_the_hand_of_the_player_searching() {
    cr!("724.4");
    supported("Opposition Agent");
    // "You control your opponents while they're searching their libraries."
    let mut t = game();
    t.battlefield(P0, "Opposition Agent");
    let bolt = t.hand(P1, "Lightning Bolt");
    t.library_top(P1, "Forest");
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Rampant Growth", &[]);
    assert!(!can_see(&t.g, P0, bolt));
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::ChooseEntities { .. }),
        |g| g.player(P1).hand.iter().all(|c| can_see(g, P0, *c)),
    );
    t.resolve_all();
    assert_eq!(*seen.lock().unwrap(), [true]);
    assert!(!can_see(&t.g, P0, bolt));
}

#[test]
fn a_vote_is_for_one_of_two_permanents_alike() {
    cr!("701.38b");
    supported("Council's Judgment");
    // "Starting with you, each player votes for a nonland permanent you don't control. Exile
    // each permanent with the most votes or tied for most votes."
    let mut t = game_of(3);
    let bears = [0; 2].map(|_| t.battlefield(P1, "Grizzly Bears"));
    cast_new(&mut t, P0, "Council's Judgment", &[]);
    for (p, vote) in [(P0, 1), (P1, 0), (P2, 1)] {
        t.answer_choose(p, &[obj(bears[vote])]);
    }
    t.resolve_all();
    assert_eq!(bears.map(|b| t.on_battlefield(b)), [true, false]);
}

#[test]
fn cards_put_on_the_bottom_as_a_cost_are_arranged_by_their_owner() {
    cr!("401.4", "602.2b");
    supported("Battlefield Scrounger");
    // "Put three cards from your graveyard on the bottom of your library: ..."
    for order in [[0, 1, 2], [2, 0, 1]] {
        let mut t = game();
        let scrounger = t.battlefield(P0, "Battlefield Scrounger");
        let names = [
            "Shock",
            "Opt",
            "Bonesplitter",
            "Forest",
            "Forest",
            "Forest",
            "Forest",
        ];
        let cards = names.map(|n| t.graveyard(P0, n));
        t.answer_choose(P0, &[obj(cards[0]), obj(cards[1]), obj(cards[2])]);
        t.answer(P0, DecisionKind::Order, Answer::Indices(order.to_vec()));
        t.activate(P0, scrounger, 0, &[]).unwrap();
        // The order given is from the top; the bottom card is the first of the library.
        let library = &t.g.player(P0).library;
        let bottom = [2, 1, 0].map(|i| library[i]);
        assert_eq!(bottom, order.map(|i| t.g.current(cards[i])));
    }
}

#[test]
fn cards_put_into_the_graveyard_from_the_library_are_arranged_by_their_owner() {
    cr!("404.3");
    // The five cards on top of P0's library, and those of them put into the graveyard.
    let top = ["Hill Giant", "Shock", "Craw Wurm", "Opt", "Forest"];
    let cases: [(&str, &[&str]); 4] = [
        ("Fact or Fiction", &["Shock", "Opt"]),
        ("Grisly Salvage", &["Shock", "Craw Wurm", "Opt", "Forest"]),
        ("Old Stickfingers", &["Hill Giant", "Craw Wurm"]),
        ("Hermit Druid", &["Hill Giant", "Shock", "Craw Wurm", "Opt"]),
    ];
    for (name, buried) in cases {
        supported(name);
        let play = |order: Vec<usize>| {
            let mut t = game();
            let cards = stack_library(&mut t, P0, &top);
            match name {
                "Fact or Fiction" => {
                    // P1 makes a pile of Shock and Opt, and P0 takes the other.
                    t.answer_choose(P1, &[obj(cards[1]), obj(cards[3])]);
                    t.answer(P0, DecisionKind::Option, Answer::Index(1));
                    cast_new(&mut t, P0, name, &[]);
                }
                "Grisly Salvage" => {
                    t.answer_choose(P0, &[obj(cards[0])]);
                    cast_new(&mut t, P0, name, &[]);
                }
                "Old Stickfingers" => {
                    let card = t.hand(P0, name);
                    t.lands(P0, "Swamp", 2);
                    t.lands(P0, "Forest", 2);
                    t.cast(P0, card).x(2).go();
                }
                _ => {
                    let druid = t.battlefield(P0, name);
                    t.lands(P0, "Forest", 1);
                    t.activate(P0, druid, 0, &[]).unwrap();
                }
            }
            t.answer(P0, DecisionKind::Order, Answer::Indices(order));
            t.resolve_all();
            let mut graveyard = graveyard_names(&t, P0);
            graveyard.retain(|n| n != name);
            graveyard
        };
        let first_to_last: Vec<usize> = (0..buried.len()).collect();
        assert_eq!(play(first_to_last.clone()), buried, "{name}");
        let mut reversed = play(first_to_last.into_iter().rev().collect());
        reversed.reverse();
        assert_eq!(reversed, buried, "{name}");
    }
}

#[test]
fn mana_in_the_pool_stays_when_a_payment_is_declined() {
    cr!("106.4", "118.12", "118.12a");
    interp!("automatic-mana-payment");
    supported("Chain Lightning");
    supported("Esper Sentinel");
    // "Then that player or that permanent's controller may pay {R}{R}. If the player does,
    // they may copy this spell and may choose a new target for that copy." The mana is in the
    // pool before the question: the engine asks whether to pay and then pays by itself, so nobody
    // can tap lands for a payment and then decline it.
    for pays in [false, true] {
        let mut t = game();
        let mountains = t.lands(P1, "Mountain", 2);
        cast_new(&mut t, P0, "Chain Lightning", &[pl(P1)]);
        for land in mountains {
            t.activate(P1, land, 0, &[]).unwrap();
        }
        t.answer_yes(P1, pays);
        if pays {
            t.answer_yes(P1, true);
            t.answer_yes(P1, true);
            t.answer_targets(P1, &[pl(P0)]);
        }
        t.resolve_all();
        assert_eq!(t.g.player(P1).mana_pool.total(), if pays { 0 } else { 2 });
        assert_eq!((t.life(P0), t.life(P1)), (if pays { 17 } else { 20 }, 17));
        // "Draw a card unless that player pays {X}, where X is this creature's power."
        let mut t = game();
        t.battlefield(P0, "Esper Sentinel");
        let hand = t.hand_size(P0);
        cast_new(&mut t, P1, "Shock", &[pl(P0)]);
        let island = t.lands(P1, "Island", 1)[0];
        t.activate(P1, island, 0, &[]).unwrap();
        t.answer_yes(P1, pays);
        t.resolve_all();
        assert_eq!(t.g.player(P1).mana_pool.total(), if pays { 0 } else { 1 });
        assert_eq!(t.hand_size(P0), hand + !pays as usize);
    }
}

#[test]
fn three_hundred_mana_can_be_added_and_spent_at_once() {
    cr!("106.4", "107.3a");
    supported("The Eternity Elevator");
    // "{T}: Add X mana of any one color, where X is the number of charge counters on The
    // Eternity Elevator." Blaze: "Blaze deals X damage to any target."
    let mut t = game();
    let elevator = t.battlefield(P0, "The Eternity Elevator");
    put_counters(&mut t, elevator, "charge", 300);
    t.g.players[P1.idx()].life = 1000;
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    activate_containing(&mut t, P0, elevator, "X mana").unwrap();
    assert_eq!(t.player(P0).mana_pool.count(ManaType::R), 300);
    let blaze = t.hand(P0, "Blaze");
    t.cast(P0, blaze).x(299).target(P1).go();
    assert!(t.player(P0).mana_pool.is_empty());
    t.resolve_all();
    assert_eq!(t.life(P1), 701);
}

#[test]
fn harmonize_with_mana_in_the_pool_may_still_tap_a_creature() {
    cr!("702.180a", "702.180b");
    supported("Channeled Dragonfire");
    // Harmonize {5}{R}{R}, less Hill Giant's 3.
    let mut t = game();
    let giant = t.battlefield(P0, "Hill Giant");
    for land in t.lands(P0, "Mountain", 7) {
        t.activate(P0, land, 0, &[]).unwrap();
    }
    let card = t.graveyard(P0, "Channeled Dragonfire");
    t.answer_choose(P0, &[obj(giant)]);
    let harmonize = CastMethod::Keyword(KeywordKind::Harmonize);
    t.cast(P0, card).method(harmonize).target(P1).go();
    assert!(tapped(&t, giant));
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
}

#[test]
fn a_split_card_taken_or_copied_is_cast_as_either_half_and_never_fused() {
    cr!("709.3", "709.3c", "702.102a");
    // Kheru Spellsnatcher: "You may cast that card without paying its mana cost for as long as
    // it remains exiled." Mizzix's Mastery and Eye of the Storm copy the card and let the
    // copy be cast without paying its mana cost. Only a card in the hand can be fused.
    for card_name in ["Fire // Ice", "Wear // Tear"] {
        for name in [
            "Kheru Spellsnatcher",
            "Mizzix's Mastery",
            "Eye of the Storm",
        ] {
            supported(name);
            let mut t = game();
            let ring = t.battlefield(P1, "Sol Ring");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            // The first half is cast, or the card is in the graveyard; the second half of the
            // card or its copy is then cast.
            let first = |t: &mut TestGame, p: PlayerId| {
                let card = t.hand(p, card_name);
                t.lands(p, "Mountain", 2);
                let target = if card_name == "Fire // Ice" {
                    pl(P1)
                } else {
                    obj(ring)
                };
                let spell = t.cast(p, card).method(CastMethod::Half(0));
                spell.targets(&[target]).go()
            };
            let second = if card_name == "Fire // Ice" {
                ring
            } else {
                anthem
            };
            let from = match name {
                "Kheru Spellsnatcher" => {
                    let snatcher = t.battlefield(P0, name);
                    assert!(mtg_engine::facedown::turn_face_down(&mut t.g, snatcher));
                    let spell = first(&mut t, P1);
                    t.lands(P0, "Island", 6);
                    t.answer_targets(P0, &[obj(spell)]);
                    assert!(turn_face_up(&mut t, P0, snatcher));
                    t.resolve_all();
                    assert_eq!(t.zone(spell), Zone::Exile);
                    assert_eq!(casts(&mut t, P0, spell), [CastMethod::Free]);
                    let from = t.asked().len();
                    t.answer(P0, DecisionKind::Option, Answer::Index(1));
                    let card = t.g.current(spell);
                    let cast = t.cast(P0, card).method(CastMethod::Free);
                    cast.targets(&[obj(second)]).go();
                    from
                }
                _ => {
                    if name == "Mizzix's Mastery" {
                        let card = t.graveyard(P0, card_name);
                        cast_new(&mut t, P0, name, &[obj(card)]);
                        t.answer_yes(P0, true);
                    } else {
                        t.battlefield(P0, name);
                        first(&mut t, P0);
                        t.answer_yes(P0, true);
                        t.answer_yes(P0, true);
                    }
                    t.answer(P0, DecisionKind::Option, Answer::Index(1));
                    t.answer_targets(P0, &[obj(second)]);
                    t.asked().len()
                }
            };
            let hand = t.hand_size(P0);
            t.resolve_all();
            let halves = t.asked()[from..].iter().find_map(|(_, d)| match d {
                Decision::ChooseCastingMethod { options, .. }
                | Decision::ChooseOption { options, .. } => Some(options.len()),
                _ => None,
            });
            assert_eq!(halves, Some(2), "{card_name}, {name}");
            // Ice: "Tap target permanent. Draw a card." Tear: "Destroy target enchantment."
            let ice = card_name == "Fire // Ice";
            assert_eq!(tapped(&t, ring), ice, "{card_name}, {name}");
            assert_eq!(t.hand_size(P0), hand + usize::from(ice));
            assert_eq!(t.on_battlefield(anthem), ice, "{card_name}, {name}");
            assert!(t.on_battlefield(ring));
            assert_eq!(t.life(P1), 20);
        }
    }
}
