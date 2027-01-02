//! Situations Magic Online's patch notes name as fixed (docs/other-engines/index.tsv, source
//! `mtgo`): notes of 2022 to 2026 that the files 1 to 4 left.

use crate::r_p081_common::{player_counters, tapped};
use crate::r_p114_common::{commander_game_n, make_commander};
use crate::r_p163_common::shuffles;
use crate::r_s01_common::{asked_since, attack_with, creatures, supported, tapped_lands, tokens};
use crate::r_s03_common::respond;
use crate::r_s25_common::cast_new;
use mtg_engine::commander_rules::{color_identity, computed_color_identity};
use mtg_engine::decision::{Action, Answer};
use mtg_engine::deck::{check_commander, DeckProblem};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

fn ob(o: ObjectId) -> Entity {
    Entity::Object(o)
}

fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn concede(t: &mut TestGame, p: PlayerId) {
    t.g.take_action(p, Action::Concede);
    t.g.flush_events();
    t.settle();
}

#[test]
fn hidden_strings_may_leave_both_targets_alone() {
    cr!("608.2d");
    // "You may tap or untap target permanent, then you may tap or untap another target
    // permanent."
    for (first, second) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut t = game_of(2);
        let a = t.battlefield(P1, "Grizzly Bears");
        let b = t.battlefield(P1, "Hill Giant");
        let spell = t.hand(P0, "Hidden Strings");
        t.lands(P0, "Island", 2);
        for tap in [first, second] {
            t.answer_yes(P0, tap);
            if tap {
                t.answer(P0, DecisionKind::Option, Answer::Index(0));
            }
        }
        t.cast(P0, spell).targets(&[ob(a), ob(b)]).go();
        t.resolve_all();
        assert_eq!((tapped(&t, a), tapped(&t, b)), (first, second));
        assert_eq!(t.stack_len(), 0);
    }
}

#[test]
fn awaken_the_maelstrom_copies_a_permanent_that_is_no_artifact() {
    cr!("707.2", "608.2d");
    // "Create a token that's a copy of a permanent you control."
    let mut t = game_of(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_choose(P0, &[pl(P1)]);
    let siege = t.enter(P0, "Invasion of Alara // Awaken the Maelstrom");
    t.resolve_all();
    let src = t.battlefield(P0, "Bonesplitter");
    t.g.deal_damage(src, ob(siege), 7, false);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[pl(P0)]);
    t.answer_targets(P0, &[ob(theirs)]);
    t.answer(
        P0,
        DecisionKind::EntitiesMoved,
        Answer::Entities(vec![ob(giant)]),
    );
    t.settle();
    t.resolve_all();
    let giants = t.named_on_battlefield("Hill Giant");
    assert_eq!(giants.len(), 2);
    assert!(!t.on_battlefield(theirs));
}

#[test]
fn minds_aglow_goes_on_when_a_player_concedes_with_it_on_the_stack() {
    cr!("104.3a", "800.4a");
    interp!("concede-with-priority");
    // "Each player may pay any amount of mana. Each player draws X cards, where X is the
    // total amount of mana paid this way." P1 concedes with the spell on the stack.
    let mut t = game_of(3);
    t.lands(P0, "Island", 3);
    t.lands(P2, "Island", 1);
    // P1 could pay {1} too, and would.
    let island = t.battlefield(P1, "Island");
    let spell = t.hand(P0, "Minds Aglow");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer(P1, DecisionKind::X, Answer::Number(1));
    t.answer(P2, DecisionKind::X, Answer::Number(1));
    t.cast(P0, spell).go();
    let (h0, h2) = (t.hand_size(P0), t.hand_size(P2));
    concede(&mut t, P1);
    // P1 is out at once, with the cards P1 owns, and pays nothing.
    assert!(t.has_lost(P1) && !t.on_battlefield(island));
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.hand_size(P2)), (h0 + 3, h2 + 3));
}

#[test]
fn braids_under_kenriths_transformation_gives_no_choice() {
    cr!("613.1f", "603.2");
    // "Enchanted creature loses all abilities and is a green Elk creature with base power
    // and toughness 3/3."
    let mut t = game_of(2);
    let braids = t.battlefield(P0, "Braids, Arisen Nightmare");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let aura = t.hand(P0, "Kenrith's Transformation");
    t.lands(P0, "Forest", 2);
    t.cast(P0, aura).target(braids).go();
    t.resolve_all();
    assert_eq!(t.pt(braids), (3, 3));
    assert!(t.obj(braids).chars.has_subtype("Elk"));
    assert!(!t.obj(braids).chars.has_subtype("Nightmare"));
    let (from, life) = (t.asked().len(), t.life(P1));
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert!(!asked_since(&t, from)
        .iter()
        .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
    assert!(t.on_battlefield(bears));
    assert_eq!(t.life(P1), life);
}

#[test]
fn the_swarmlord_and_jeska_count_only_your_own_casts_of_a_commander() {
    cr!("903.8", "614.1c");
    // "The Swarmlord enters with two +1/+1 counters on it for each time you've cast your
    // commander from the command zone this game."; Jeska enters "with a loyalty counter on
    // her for each time you've cast a commander from the command zone this game".
    supported("The Swarmlord");
    supported("Jeska, Thrice Reborn");
    let mut t = commander_game_n(2);
    for (p, casts) in [(P0, 1), (P1, 3)] {
        t.set_step(p, Step::PrecombatMain);
        let raiders = t.command(p, "Mons's Goblin Raiders");
        make_commander(&mut t, raiders);
        for earlier in 0..casts {
            if earlier > 0 {
                t.answer_yes(p, true);
                let raiders = t.g.current(raiders);
                crate::r_s02_common::destroy(&mut t, raiders);
                t.settle();
            }
            // {R}, and {2} more for each time it was cast from the command zone before.
            let cost = 1 + 2 * earlier;
            t.lands(p, "Mountain", cost);
            let tapped = tapped_lands(&t, p);
            let raiders = t.g.current(raiders);
            assert_eq!(t.zone(raiders), Zone::Command);
            t.cast(p, raiders).go();
            assert_eq!(tapped_lands(&t, p) - tapped, cost);
            t.resolve_all();
        }
    }
    let swarm = t.enter(P0, "The Swarmlord");
    assert_eq!(t.counters(swarm, counters::PLUS1), 2);
    let jeska = t.enter(P0, "Jeska, Thrice Reborn");
    assert_eq!(t.counters(jeska, "loyalty"), 1);
}

#[test]
fn a_magma_opus_that_divides_no_damage_does_the_rest() {
    cr!("115.6", "601.2d");
    supported("Magma Opus");
    // "Deals 4 damage divided as you choose among any number of targets. Tap two target
    // permanents. Create a 4/4 blue and red Elemental creature token. Draw two cards."
    let mut t = game_of(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Mountain", 4);
    t.lands(P0, "Island", 4);
    let spell = t.hand(P0, "Magma Opus");
    let hand = t.hand_size(P0);
    t.answer_targets(P0, &[]);
    t.answer_targets(P0, &[ob(a), ob(b)]);
    t.cast(P0, spell).go();
    t.resolve_all();
    assert!(tapped(&t, a) && tapped(&t, b));
    assert_eq!((t.obj(a).damage, t.obj(b).damage), (0, 0));
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!(tokens(&t, P0).len(), 1);
    assert_eq!(t.hand_size(P0), hand - 1 + 2);
    // With targets for the damage each gets at least 1: giving them none isn't legal.
    let mut t = game_of(2);
    let wall = t.battlefield(P1, "Wall of Stone");
    let land = t.battlefield(P1, "Forest");
    t.lands(P0, "Mountain", 4);
    t.lands(P0, "Island", 4);
    let spell = t.hand(P0, "Magma Opus");
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![0, 0]));
    t.cast(P0, spell)
        .targets(&[ob(wall), pl(P1)])
        .targets(&[ob(wall), ob(land)])
        .go();
    t.resolve_all();
    let (on_wall, on_player) = (t.obj_now(wall).damage as i32, 20 - t.life(P1));
    assert!(on_wall >= 1 && on_player >= 1, "{on_wall}, {on_player}");
    assert_eq!(on_wall + on_player, 4);
}

#[test]
fn a_spell_cast_with_flashback_that_goes_into_a_library_is_exiled_once() {
    cr!("702.34a");
    // Approach of the Second Sun, not cast from the hand: "put Approach of the Second Sun
    // into its owner's library seventh from the top and you gain 7 life." With flashback it
    // is exiled instead.
    let mut t = game_of(2);
    let approach = t.graveyard(P0, "Approach of the Second Sun");
    cast_new(&mut t, P0, "Past in Flames", &[]);
    t.resolve_all();
    t.lands(P0, "Plains", 7);
    let library = t.g.players[0].library.len();
    t.cast(P0, approach)
        .method(CastMethod::Keyword(KeywordKind::Flashback))
        .go();
    t.resolve_all();
    assert_eq!(t.life(P0), 27);
    assert_eq!(t.g.players[0].library.len(), library);
    let exiled =
        t.g.exile
            .iter()
            .filter(|&&o| t.obj(o).chars.name == "Approach of the Second Sun")
            .count();
    assert_eq!(exiled, 1);
}

#[test]
fn capital_punishment_does_each_part_for_each_vote() {
    cr!("701.38a");
    ruling!(
        "Capital Punishment",
        "each vote made for a council’s dilemma card adds to the ultimate effect."
    );
    // "Each opponent sacrifices a creature of their choice for each death vote and discards
    // a card for each taxes vote." Options: 0 = death, 1 = taxes.
    for (votes, creatures_left, cards_left) in [([0, 0], 1, 3), ([0, 1], 2, 2), ([1, 1], 3, 1)] {
        let mut t = game_of(2);
        for _ in 0..3 {
            t.battlefield(P1, "Grizzly Bears");
            t.hand(P1, "Forest");
        }
        let mine = t.battlefield(P0, "Hill Giant");
        assert_eq!(t.hand_size(P1), 3);
        t.answer(P0, DecisionKind::Option, Answer::Index(votes[0]));
        t.answer(P1, DecisionKind::Option, Answer::Index(votes[1]));
        cast_new(&mut t, P0, "Capital Punishment", &[]);
        t.resolve_all();
        assert_eq!(creatures(&t, P1).len(), creatures_left);
        assert_eq!(t.hand_size(P1), cards_left);
        assert!(t.on_battlefield(mine));
    }
}

#[test]
fn agility_bobblehead_gives_all_its_abilities() {
    cr!("509.1b", "702.10b");
    // "Up to X target creatures you control each gain haste until end of turn and can't be
    // blocked this turn except by creatures with haste, where X is the number of Bobbleheads
    // you control as you activate this ability."
    let mut t = game_of(2);
    let head = t.battlefield(P0, "Agility Bobblehead");
    t.battlefield(P0, "Agility Bobblehead");
    t.lands(P0, "Mountain", 3);
    let a = t.enter(P0, "Grizzly Bears");
    let b = t.enter(P0, "Hill Giant");
    let slow = t.battlefield(P1, "Grizzly Bears");
    let fast = t.battlefield(P1, "Raging Goblin");
    t.answer_targets(P0, &[ob(a), ob(b)]);
    crate::r_s06_common::activate_containing(&mut t, P0, head, "can't be blocked").unwrap();
    t.resolve_all();
    attack_with(&mut t, &[(a, pl(P1)), (b, pl(P1))]);
    assert_eq!(t.g.combat.as_ref().unwrap().attackers.len(), 2);
    for c in [a, b] {
        assert!(t.obj(c).chars.has_keyword(KeywordKind::Haste));
        assert!(!t.g.can_block(slow, c));
        assert!(t.g.can_block(fast, c));
    }
}

#[test]
fn the_mysterious_stranger_takes_one_card_from_each_graveyard() {
    cr!("601.2c", "603.3d");
    supported("Mysterious Stranger");
    // "For each graveyard with an instant or sorcery card in it, exile target instant or
    // sorcery card from that graveyard." P0 can't target both of theirs, together or in turn.
    for together in [true, false] {
        let mut t = game_of(2);
        let bolt = t.graveyard(P0, "Lightning Bolt");
        let shock = t.graveyard(P0, "Shock");
        t.graveyard(P1, "Opt");
        t.graveyard(P1, "Grizzly Bears");
        if together {
            t.answer_targets(P0, &[ob(bolt), ob(shock)]);
        } else {
            t.answer_targets(P0, &[ob(bolt)]);
            t.answer_targets(P0, &[ob(shock)]);
        }
        t.answer_yes(P0, false);
        t.enter(P0, "Mysterious Stranger");
        t.resolve_all();
        assert!(t.in_exile("Opt"));
        assert_ne!(t.in_exile("Lightning Bolt"), t.in_exile("Shock"));
        assert!(t.in_graveyard(P1, "Grizzly Bears"));
    }
}

#[test]
fn an_ability_of_a_creature_that_left_uses_what_it_was() {
    cr!("113.7a", "608.2h", "702.15b", "702.15c");
    // Flametongue Kavu: "When this creature enters, it deals 4 damage to target creature.";
    // Prodigal Pyromancer: "{T}: This creature deals 1 damage to any target." With lifelink as
    // it left, its damage still gains life.
    for (name, gained) in [("Flametongue Kavu", 4), ("Prodigal Pyromancer", 1)] {
        supported(name);
        let mut t = game_of(2);
        let wall = t.battlefield(P1, "Wall of Stone");
        t.answer_targets(P0, &[ob(wall)]);
        let source = t.enter(P0, name);
        crate::r_s06_common::attach_new(&mut t, P0, "Lifelink", source);
        if gained == 1 {
            t.g.objects[source.0 as usize].summoning_sick = false;
            t.activate(P0, source, 0, &[ob(wall)]).unwrap();
        }
        t.settle();
        assert_eq!(t.stack_len(), 1, "{name}");
        crate::r_s02_common::destroy(&mut t, source);
        assert!(!t.on_battlefield(source));
        t.resolve_all();
        assert_eq!(t.obj_now(wall).damage, gained, "{name}");
        assert_eq!(t.life(P0), 20 + gained as i32, "{name}");
    }
}

#[test]
fn florians_other_cards_go_to_the_bottom_and_nothing_is_shuffled() {
    cr!("608.2c");
    // "Look at the top X cards of your library, where X is the total amount of life your
    // opponents lost this turn. Exile one of those cards and put the rest on the bottom of
    // your library in a random order."
    let mut t = game_of(2);
    t.battlefield(P0, "Florian, Voldaren Scion");
    t.g.players[0].library.clear();
    for deep in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.library_top(P0, deep);
    }
    t.library_top(P0, "Shock");
    let taken = t.library_top(P0, "Grizzly Bears");
    let theirs = t.g.player(P1).library.clone();
    t.g.lose_life(P1, 2);
    t.answer_choose_moved(P0, &[ob(taken)]);
    t.advance_to(P0, Step::PostcombatMain);
    t.settle();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    // From the bottom: the card that was looked at, then the others as they were.
    let names: Vec<String> = t.g.players[0]
        .library
        .iter()
        .map(|&o| t.obj(o).chars.name.to_string())
        .collect();
    assert_eq!(
        names,
        ["Shock", "Plains", "Island", "Swamp", "Mountain", "Forest"]
    );
    // The opponent's library, whose cards another effect may have shown, is as it was.
    assert_eq!((shuffles(&t, P0), shuffles(&t, P1)), (0, 0));
    assert_eq!(t.g.player(P1).library, theirs);
}

#[test]
fn a_sutured_ghoul_adds_a_terravores_size_in_exile() {
    cr!("604.3", "208.2a");
    ruling!(
        "Sutured Ghoul",
        "has a characteristic-defining ability that defines its power and/or toughness, that ability will apply."
    );
    // Terravore: "power and toughness are each equal to the number of land cards in all
    // graveyards."
    let mut t = game_of(2);
    let terravore = t.graveyard(P0, "Terravore");
    let bears = t.graveyard(P0, "Grizzly Bears");
    for p in [P0, P0, P1] {
        t.graveyard(p, "Forest");
    }
    t.answer_choose(P0, &[ob(terravore), ob(bears)]);
    let ghoul = t.enter(P0, "Sutured Ghoul");
    assert_eq!(t.pt(ghoul), (5, 5));
    t.graveyard(P1, "Island");
    t.settle();
    assert_eq!(t.pt(ghoul), (6, 6));
}

#[test]
fn brimaz_incubates_for_each_phyrexian_or_artifact_creature_spell() {
    cr!("701.53a", "601.2i");
    ruling!(
        "Brimaz, Blight of Oreskos",
        "If you cast a Phyrexian artifact creature spell, Brimaz's first ability will trigger only once."
    );
    // "Whenever you cast a Phyrexian creature or artifact creature spell, incubate X, where
    // X is that spell's mana value."
    for (card, counters_on_it) in [
        ("Phyrexian Rager", Some(3)),
        ("Phyrexian Walker", Some(0)),
        ("Hill Giant", None),
        ("Sol Ring", None),
        ("Stonework Packbeast", Some(2)),
    ] {
        let mut t = game_of(2);
        t.battlefield(P0, "Brimaz, Blight of Oreskos");
        cast_new(&mut t, P0, card, &[]);
        t.resolve_all();
        let incubators: Vec<u32> = tokens(&t, P0)
            .iter()
            .map(|&o| t.counters(o, counters::PLUS1))
            .collect();
        let expected: Vec<u32> = counters_on_it.into_iter().collect();
        assert_eq!(incubators, expected, "{card}");
    }
    // Casting it triggers the ability, not its entering.
    let mut t = game_of(2);
    t.battlefield(P0, "Brimaz, Blight of Oreskos");
    t.enter(P0, "Phyrexian Rager");
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    let rager = cast_new(&mut t, P0, "Phyrexian Rager", &[]);
    t.resolve();
    assert_eq!(tokens(&t, P0).len(), 1);
    assert!(t.g.stack.contains(&rager));
}

#[test]
fn skyfisher_spider_exiles_itself_from_the_graveyard() {
    cr!("608.2c", "603.10a");
    // "When this creature dies, you may gain 1 life for each creature card in your
    // graveyard. If you do, exile this card from your graveyard."
    for take in [true, false] {
        let mut t = game_of(2);
        let spider = t.battlefield(P0, "Skyfisher Spider");
        t.graveyard(P0, "Grizzly Bears");
        t.answer_yes(P0, take);
        crate::r_s02_common::destroy(&mut t, spider);
        t.settle();
        t.resolve_all();
        assert_eq!(t.life(P0), if take { 22 } else { 20 });
        assert_eq!(t.in_exile("Skyfisher Spider"), take);
        assert_eq!(t.in_graveyard(P0, "Skyfisher Spider"), !take);
    }
}

#[test]
fn a_creature_with_negative_power_can_be_tapped_for_harmonize() {
    cr!("702.180a", "107.1b");
    // "... tapping up to one untapped creature you control": its power, negative, reduces the
    // cost by nothing.
    let mut t = game_of(2);
    let weak = t.battlefield(P0, "Char-Rumbler");
    assert_eq!(t.pt(weak).0, -1);
    let card = t.graveyard(P0, "Channeled Dragonfire");
    t.lands(P0, "Mountain", 7);
    t.answer_choose(P0, &[ob(weak)]);
    // Harmonize {5}{R}{R}: all seven Mountains.
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Harmonize))
        .target(P1)
        .go();
    assert!(tapped(&t, weak));
    assert!(t
        .named_on_battlefield("Mountain")
        .iter()
        .all(|&m| tapped(&t, m)));
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn taskmaster_can_use_the_power_up_ability_of_each_creature_he_copies() {
    cr!("702.193a", "602.5c", "707.2");
    // A power-up ability can be activated only once, by the object that has it. An ability
    // acquired from another object isn't the same ability, nor is that of the same creature
    // copied again (the rulings on Volrath, the Shapestealer, 2019-08-23, and Lazav, the
    // Multifarious, 2018-10-05, say so of "only once each turn").
    let mut t = game_of(2);
    let task = t.battlefield(P0, "Taskmaster, Mercenary Mimic");
    let brawler = t.battlefield(P1, "Brave Brawler");
    let legionnaire = t.battlefield(P1, "Unliving Legionnaire");
    t.lands(P0, "Plains", 9);
    t.lands(P0, "Swamp", 9);
    for creature in [brawler, brawler, legionnaire, brawler] {
        t.advance_to(P1, Step::PrecombatMain);
        t.answer_targets(P0, &[ob(creature)]);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        t.resolve_all();
        let before = t.counters(task, counters::PLUS1);
        t.answer_targets(P0, &[]);
        let used = t.activate(P0, task, 0, &[]).is_ok();
        t.clear_answers();
        t.resolve_all();
        assert!(used);
        assert_eq!(t.counters(task, counters::PLUS1), before + 2);
        // Not twice while he's the same copy.
        assert!(t.activate(P0, task, 0, &[]).is_err());
    }
}

#[test]
fn the_turn_of_a_player_who_concedes_goes_on() {
    cr!("800.4j", "514.2");
    let mut t = game_of(3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_new(&mut t, P0, "Giant Growth", &[ob(bears)]);
    t.resolve_all();
    let turn = t.g.turn.number;
    concede(&mut t, P0);
    assert_eq!(t.g.turn.number, turn);
    // What P0's spell does "until end of turn" goes on until then.
    t.advance_to(P0, Step::End);
    assert_eq!((t.g.turn.number, t.pt(bears)), (turn, (5, 5)));
    t.hand(P1, "Lightning Bolt");
    t.lands(P1, "Mountain", 1);
    // The other players get priority in what is left of the turn.
    respond(&mut t, P1, |g, d| {
        let Decision::Priority { actions, .. } = d else {
            return None;
        };
        (g.turn.step == Step::End)
            .then(|| actions.iter().find(|a| matches!(a, Action::Cast { .. })))
            .flatten()
            .cloned()
            .map(Answer::Action)
    });
    t.answer_targets(P1, &[pl(P2)]);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.turn.number, turn + 1);
    assert_eq!(t.life(P2), 17);
    assert_eq!(t.pt(bears), (2, 2));
}

#[test]
fn a_restarted_game_knows_nothing_of_the_monarch_and_the_spells_cast_before() {
    cr!("728.1", "726.1");
    ruling!(
        "Karn Liberated",
        "No actions taken in the game that was restarted apply to the new game."
    );
    // Karn Liberated: "−14: Restart the game, ..."
    let mut t = game_of(2);
    mtg_engine::designations::become_monarch(&mut t.g, P1);
    cast_new(&mut t, P0, "Shock", &[pl(P1)]);
    t.resolve_all();
    // "If this spell is the first spell you've cast this game, you may cast it without
    // paying its mana cost."
    let free = |t: &mut TestGame| {
        let card = t.hand(P0, "Once Upon a Time");
        t.g.turn.priority = Some(P0);
        t.g.recompute();
        t.g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
    };
    assert!(!free(&mut t));
    let karn = t.battlefield(P0, "Karn Liberated");
    t.g.objects[karn.0 as usize]
        .counters
        .insert("loyalty".into(), 30);
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    assert_eq!(t.g.monarch, None);
    assert!(free(&mut t));
    mtg_engine::designations::become_monarch(&mut t.g, P1);
    assert_eq!(t.g.monarch, Some(P1));
}

#[test]
fn a_player_who_cant_gain_life_triggers_no_life_gain() {
    cr!("119.9", "603.2g");
    // Rampaging Ferocidon: "Players can't gain life." Ajani's Pridemate: "Whenever you gain
    // life, put a +1/+1 counter on this creature."
    for locked in [false, true] {
        let mut t = game_of(2);
        let mate = t.battlefield(P0, "Ajani's Pridemate");
        if locked {
            t.battlefield(P1, "Rampaging Ferocidon");
        }
        cast_new(&mut t, P0, "Healing Salve", &[pl(P0)]);
        t.resolve_all();
        assert_eq!(t.life(P0), if locked { 20 } else { 23 });
        assert_eq!(t.counters(mate, counters::PLUS1), u32::from(!locked));
    }
}

#[test]
fn a_color_identity_counts_both_halves_and_no_other_colors() {
    cr!("903.4", "903.5c", "709.4b");
    for (name, colors) in [
        ("Fire // Ice", "UR"),
        ("Cease // Desist", "BGW"),
        ("The Mightstone and Weakstone", ""),
        ("Julian Bashir, Frontier Doctor", "W"),
    ] {
        let identity = colors
            .chars()
            .filter_map(Color::from_letter)
            .collect::<ColorSet>();
        assert_eq!(computed_color_identity(&card(name)), identity, "{name}");
        assert_eq!(color_identity(&card(name)), identity, "{name}");
    }
    // Each color of a card has to be in the commander's identity too.
    let fits = |commander: &str, name: &str| {
        let mut deck = vec![card(commander), card(name)];
        deck.extend((0..98).map(|_| card("Wastes")));
        !check_commander(&deck, &card(commander), &[], false)
            .iter()
            .any(|p| matches!(p, DeckProblem::OutsideColorIdentity { .. }))
    };
    for (commander, name, allowed) in [
        ("Niv-Mizzet, Parun", "Fire // Ice", true),
        ("Krenko, Mob Boss", "Fire // Ice", false),
        ("Talrand, Sky Summoner", "Fire // Ice", false),
        ("Karn, Silver Golem", "The Mightstone and Weakstone", true),
        ("Julian Bashir, Frontier Doctor", "Savannah Lions", true),
        ("Julian Bashir, Frontier Doctor", "Opt", false),
    ] {
        assert_eq!(fits(commander, name), allowed, "{name} with {commander}");
    }
}

#[test]
fn meathook_massacre_ii_wants_x_creatures_only_when_cast() {
    cr!("107.3m", "701.21a");
    supported("Meathook Massacre II");
    // "When Meathook Massacre II enters, each player sacrifices X creatures of their choice."
    for cast in [false, true] {
        let mut t = game_of(2);
        for p in [P0, P1] {
            t.battlefield(p, "Grizzly Bears");
            t.battlefield(p, "Hill Giant");
        }
        if cast {
            t.lands(P0, "Swamp", 6);
            let card = t.hand(P0, "Meathook Massacre II");
            t.cast(P0, card).x(1).go();
            t.resolve();
        } else {
            let card = t.graveyard(P0, "Meathook Massacre II");
            t.g.move_object(
                card,
                Zone::Battlefield,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            t.settle();
        }
        assert_eq!(t.stack_len(), 1);
        t.resolve();
        let left = 2 - usize::from(cast);
        assert_eq!(
            (creatures(&t, P0).len(), creatures(&t, P1).len()),
            (left, left)
        );
    }
}

#[test]
fn doubling_season_doubles_no_counters_a_player_gets() {
    cr!("614.1a", "107.14", "110.1");
    supported("Doubling Season");
    supported("Attune with Aether");
    supported("Mizzix of the Izmagnus");
    supported("Caress of Phyrexia");
    let mut t = game_of(2);
    t.battlefield(P0, "Doubling Season");
    // "Whenever you cast an instant or sorcery spell with mana value greater than the number
    // of experience counters you have, you get an experience counter."
    t.battlefield(P0, "Mizzix of the Izmagnus");
    let bear = t.battlefield(P0, "Grizzly Bears");
    // "... Then shuffle. You get {E}{E}."
    cast_new(&mut t, P0, "Attune with Aether", &[]);
    t.resolve_all();
    assert_eq!(player_counters(&t, P0, "energy"), 2);
    assert_eq!(player_counters(&t, P0, "experience"), 1);
    // "Target player draws three cards, loses 3 life, and gets three poison counters."
    for p in [P0, P1] {
        cast_new(&mut t, P0, "Caress of Phyrexia", &[pl(p)]);
        t.resolve_all();
        assert_eq!(player_counters(&t, p, "poison"), 3);
    }
    // "Put a +1/+1 counter on target creature."
    cast_new(&mut t, P0, "Battlegrowth", &[ob(bear)]);
    t.resolve_all();
    assert_eq!(t.counters(bear, "+1/+1"), 2);
}

#[test]
fn delirium_counts_both_halves_of_a_split_card() {
    cr!("709.4c");
    supported("Demonic Counsel");
    // Commit // Memory is an instant card and a sorcery card.
    for land in [false, true] {
        let mut t = game_of(2);
        t.graveyard(P0, "Commit // Memory");
        t.graveyard(P0, "Grizzly Bears");
        if land {
            t.graveyard(P0, "Forest");
        }
        let giant = t.library_top(P0, "Hill Giant");
        t.answer_choose(P0, &[ob(giant)]);
        cast_new(&mut t, P0, "Demonic Counsel", &[]);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Hill Giant"), land);
    }
}

#[test]
fn a_graveyard_shuffled_into_a_library_leaves_as_one_event() {
    cr!("603.2c");
    supported("Tormod, the Desecrator");
    supported("Elixir of Immortality");
    supported("Krosan Reclamation");
    // "Whenever one or more cards leave your graveyard, create a tapped 2/2 black Zombie
    // creature token."
    let mut t = game_of(2);
    t.battlefield(P0, "Tormod, the Desecrator");
    let elixir = t.battlefield(P0, "Elixir of Immortality");
    for card in ["Hill Giant", "Forest", "Shock"] {
        t.graveyard(P0, card);
    }
    t.lands(P0, "Wastes", 2);
    t.activate(P0, elixir, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(tokens(&t, P0).len(), 1);
    // "Target player shuffles up to two target cards from their graveyard into their library."
    let mut t = game_of(2);
    t.battlefield(P0, "Tormod, the Desecrator");
    let [a, b] = ["Hill Giant", "Forest"].map(|c| ob(t.graveyard(P0, c)));
    t.lands(P0, "Forest", 2);
    let spell = t.hand(P0, "Krosan Reclamation");
    t.answer_targets(P0, &[pl(P0)]);
    t.answer_targets(P0, &[a, b]);
    t.cast(P0, spell).go();
    t.resolve_all();
    // The Reclamation itself.
    assert_eq!(t.graveyard_size(P0), 1);
    assert_eq!(tokens(&t, P0).len(), 1);
}

#[test]
fn mana_without_a_restriction_stays_apart_from_restricted_mana() {
    cr!("106.6", "106.4");
    supported("The Mightstone and Weakstone");
    let mut t = game_of(2);
    let stones = t.battlefield(P0, "The Mightstone and Weakstone");
    let wastes = t.battlefield(P0, "Wastes");
    // {C}, then "Add {C}{C}. This mana can't be spent to cast nonartifact spells."
    t.activate(P0, wastes, 0, &[]).unwrap();
    t.activate(P0, stones, 0, &[]).unwrap();
    t.g.players[0].mana_pool.add_type(ManaType::G, 2);
    let first = t.hand(P0, "Grizzly Bears");
    let second = t.hand(P0, "Grizzly Bears");
    let rock = t.hand(P0, "Mind Stone");
    t.cast(P0, first).go();
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
    // {G} and the restricted {C}{C} are left.
    assert!(t.cast(P0, second).try_go().is_err());
    t.cast(P0, rock).go();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
}
