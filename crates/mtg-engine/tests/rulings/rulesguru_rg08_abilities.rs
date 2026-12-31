//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-08), in our own
//! words: activated, mana, static and linked abilities (CR 602-607), and when an effect's
//! choices are made (CR 609.7a).

use crate::r_s01_common::{custom_card, stack_library, tokens, triggers_on_stack};
use crate::r_s02_common::{can_activate, can_cast, can_play_land};
use crate::r_s04_common::spell_targets;
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use crate::r_s24_common::{controller, pool, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn which_cards_have_mana_abilities() {
    cr!("605.1", "605.1a", "605.1b", "605.5", "605.5a");
    ruling!("Millikin", "Millikin’s ability is not a mana ability.");
    ruling!(
        "Selvala, Explorer Returned",
        "Selvala’s ability is not a mana ability."
    );
    rulesguru!(164);
    for (name, yes) in [
        ("Soulbright Flamekin", false),
        ("Millikin", false),
        ("Selvala, Explorer Returned", false),
        ("Storm Cauldron", false),
        ("Chandra, Bold Pyromancer", false),
        ("Hidden Herbalists", false),
        ("Icatian Store", true),
        ("Turn to Dust", false),
        ("Rhystic Cave", true),
        ("Forbidden Orchard", true),
        ("Valleymaker", true),
    ] {
        let mut t = game(&[name]);
        let c = t.battlefield(P0, name);
        t.g.recompute();
        let found = t.obj_now(c).chars.abilities.iter();
        let found = found.filter(|a| a.counts_as_mana_ability()).count();
        assert_eq!(found, usize::from(yes), "{name}");
    }
    // Rhystic Cave's mana comes without using the stack; Valleymaker's too, for the player
    // it names.
    let mut t = game(&["Valleymaker"]);
    let maker = t.battlefield(P0, "Valleymaker");
    t.lands(P0, "Forest", 1);
    activate_containing(&mut t, P0, maker, "Sacrifice a Forest").unwrap();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(pool(&t, P0, ManaType::G) + pool(&t, P1, ManaType::G), 3);
}

#[test]
fn words_of_war_and_selvalas_ability() {
    cr!("605.1a", "605.5");
    ruling!(
        "Selvala, Explorer Returned",
        "Selvala’s ability is not a mana ability."
    );
    rulesguru!(2106);
    // A replacement effect waiting for the draw isn't considered, but the ability moves
    // cards from libraries in any case.
    let mut t = game(&["Words of War", "Selvala, Explorer Returned"]);
    let words = t.battlefield(P0, "Words of War");
    let selvala = t.battlefield(P0, "Selvala, Explorer Returned");
    t.library_top(P0, "Gray Ogre");
    t.library_top(P1, "Gray Ogre");
    add_mana(&mut t, P0, "C");
    t.activate(P0, words, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    let (hand, hand1) = (t.hand_size(P0), t.hand_size(P1));
    activate_containing(&mut t, P0, selvala, "Each player reveals").unwrap();
    assert_eq!(t.stack_len(), 1);
    assert_eq!(pool(&t, P0, ManaType::G), 0);
    t.resolve_all();
    assert_eq!(pool(&t, P0, ManaType::G), 2);
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (hand, hand1 + 1));
}

#[test]
fn skyshroud_elf_cant_be_sacrificed_for_its_own_mana_twice() {
    cr!("605.3a", "605.3c", "118.3");
    rulesguru!(2113);
    // Tapped, the Elf needs {1} for each colored mana, and paying it with the Altar takes
    // a creature. With only the Elf to sacrifice, one colored mana is the most there is.
    let start = || {
        let mut t = game(&["Skyshroud Elf", "Ashnod's Altar", "Kirol, History Buff"]);
        let elf = t.battlefield(P0, "Skyshroud Elf");
        let altar = t.battlefield(P0, "Ashnod's Altar");
        t.g.tap(elf);
        let kirol = t.hand(P0, "Kirol, History Buff");
        (t, elf, altar, kirol)
    };
    let (mut t, elf, _, kirol) = start();
    assert!(!can_cast(&mut t, P0, kirol, CastMethod::Normal));
    assert!(t.cast(P0, kirol).try_go().is_err());
    assert!(t.on_battlefield(elf), "reversed");
    // It can be sacrificed while its own ability is paid for. That's the {R}, and there's no
    // Elf left for the {W}.
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    activate_containing(&mut t, P0, elf, "{1}").unwrap();
    assert!(!t.on_battlefield(elf));
    let made = [ManaType::R, ManaType::W, ManaType::C].map(|m| pool(&t, P0, m));
    assert_eq!(made, [1, 0, 1]);
    assert!(!can_cast(&mut t, P0, kirol, CastMethod::Normal));
    // With another creature it works (activated by hand: a payment is planned with one mana
    // ability that costs mana, docs/agents/engine-gaps.md).
    let (mut t, elf, altar, kirol) = start();
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.answer_choose(P0, &[o(ogre)]);
    t.activate(P0, altar, 0, &[]).unwrap();
    for color in [ManaType::R, ManaType::W] {
        t.answer(
            P0,
            DecisionKind::Option,
            Answer::Index(usize::from(color == ManaType::W)),
        );
        activate_containing(&mut t, P0, elf, "{1}").unwrap();
        assert_eq!(pool(&t, P0, color), 1);
    }
    t.cast(P0, kirol).go();
    t.resolve_all();
    assert!(t.on_battlefield(kirol) && t.on_battlefield(elf));
}

#[test]
fn lands_sacrificed_to_a_free_spell_arent_tapped_for_mana_first() {
    cr!("601.2g", "605.3a", "118.9d");
    ruling!(
        "Forceful Denial",
        "If the card has any mandatory additional costs, you must pay those to cast the card."
    );
    rulesguru!(2164);
    let mut t = game(&["Forceful Denial", "Gaea's Balance"]);
    let lands = t.lands(P0, "Forest", 5);
    let ogre = t.hand(P1, "Shock");
    let balance = t.library_top(P0, "Gaea's Balance");
    let denial = t.hand(P0, "Forceful Denial");
    add_mana(&mut t, P1, "R");
    t.cast(P1, ogre).target(Entity::Player(P0)).go();
    add_mana(&mut t, P0, "UUCCC");
    t.answer_yes(P0, true);
    let spell = *t.g.stack.last().unwrap();
    t.cast(P0, denial).target(spell).go();
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.zone(balance), Zone::Stack);
    for l in &lands {
        assert_eq!(t.zone(*l), Zone::Graveyard(P0));
        assert!(!t.g.obj(*l).tapped, "sacrificed untapped");
    }
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    // No chance to activate mana abilities came up during the cast: whether to cast it, what
    // to sacrifice and in which order that's put into the graveyard is all that was asked.
    assert!(matches!(
        &t.offered_since(from)[..],
        [
            (P0, Decision::YesNo { .. }),
            (P0, Decision::ChooseEntities { min: 5, .. }),
            (P0, Decision::Order { .. })
        ]
    ));
}

#[test]
fn deathrite_shamans_targeted_mana_doesnt_interest_leyline_of_abundance() {
    cr!("605.1a", "605.5a", "106.12a");
    ruling!(
        "Deathrite Shaman",
        "Because the first ability requires a target, it is not a mana ability. It uses the stack and can be responded to."
    );
    ruling!(
        "Leyline of Abundance",
        "triggers only if you activate a mana ability of a creature including {T} in its cost"
    );
    rulesguru!(2226);
    let mut t = game(&["Deathrite Shaman", "Leyline of Abundance"]);
    t.battlefield(P0, "Leyline of Abundance");
    let shaman = t.battlefield(P0, "Deathrite Shaman");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let land = t.graveyard(P1, "Island");
    activate_containing_at(&mut t, P0, shaman, "target land card", &[o(land)]).unwrap();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
    // (A creature's mana ability does.)
    t.activate(P0, elves, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 3);
}

#[test]
fn loyalty_costs_with_doubling_season_and_pir() {
    cr!("606.4", "614.16", "616.1f");
    ruling!(
        "Doubling Season",
        "if you activate an ability whose cost has you put loyalty counters on a planeswalker, the number you put on isn't doubled"
    );
    interp!("counters-a-replacement-effect-changed-are-put-by-an-effect");
    rulesguru!(411, 1705);
    // The Season doubles what effects put on; a cost isn't one. Pir adds one to any, and then
    // his replacement effect is what puts them.
    let mut t = game(&["Doubling Season", "Mu Yanling, Sky Dancer"]);
    t.battlefield(P0, "Doubling Season");
    let yanling = t.battlefield(P0, "Mu Yanling, Sky Dancer");
    let before = t.counters(yanling, "loyalty");
    activate_containing_at(&mut t, P0, yanling, "gets -2/-0", &[]).unwrap();
    assert_eq!(t.counters(yanling, "loyalty"), before + 2);
    let mut t = game(&[
        "Doubling Season",
        "Pir, Imaginative Rascal",
        "Teferi, Time Raveler",
    ]);
    t.battlefield(P0, "Doubling Season");
    t.battlefield(P0, "Pir, Imaginative Rascal");
    let teferi = t.battlefield(P0, "Teferi, Time Raveler");
    let before = t.counters(teferi, "loyalty");
    activate_containing(&mut t, P0, teferi, "sorcery spells").unwrap();
    assert_eq!(t.counters(teferi, "loyalty"), before + 4);
}

#[test]
fn treasure_nabber_ignores_artifacts_tapped_for_improvise() {
    cr!("702.126a", "106.12");
    ruling!(
        "Treasure Nabber",
        "Notably, tapping an artifact to pay for a spell with the improvise keyword is not tapping that artifact for mana."
    );
    rulesguru!(1646);
    let mut t = game(&[
        "Treasure Nabber",
        "Battle at the Bridge",
        "Spectrum Sentinel",
    ]);
    let nabber = t.battlefield(P1, "Treasure Nabber");
    let sentinels = [0, 1].map(|_| t.battlefield(P0, "Spectrum Sentinel"));
    let battle = t.hand(P0, "Battle at the Bridge");
    add_mana(&mut t, P0, "B");
    t.answer_choose(P0, &sentinels.map(o));
    t.cast(P0, battle).x(2).target(nabber).go();
    assert!(sentinels.iter().all(|s| tapped(&t, *s)));
    t.settle();
    assert_eq!(triggers_on_stack(&t, ""), 0);
    t.resolve_all();
    assert!(sentinels.iter().all(|s| controller(&mut t, *s) == P0));
    assert!(!t.on_battlefield(nabber));
    assert_eq!(t.life(P0), 22);
}

#[test]
fn havengul_lich_gains_the_same_once_a_turn_ability_twice() {
    cr!("602.5c", "603.7a", "603.2");
    interp!("cast-it-this-turn-any-permission");
    ruling!(
        "Havengul Lich",
        "This triggered ability will go on the stack on top of the creature spell and will resolve before the creature spell will."
    );
    ruling!(
        "Quicksilver Elemental",
        "If you make two copies of an ability that can be activated once a turn, you can activate each of them once a turn."
    );
    rulesguru!(514);
    let mut t = game(&["Havengul Lich", "Kozilek's Translator"]);
    let lich = t.battlefield(P0, "Havengul Lich");
    let translator = t.graveyard(P0, "Kozilek's Translator");
    add_mana(&mut t, P0, "CC");
    for _ in 0..2 {
        t.activate(P0, lich, 0, &[o(translator)]).unwrap();
    }
    t.resolve_all();
    add_mana(&mut t, P0, "BCCCC");
    t.cast(P0, translator).go();
    t.resolve_all();
    assert_eq!(t.zone(translator), Zone::Battlefield);
    assert_eq!(ability_count_of(&mut t, lich, "Pay 1 life"), 2);
    // Each copy once, and the Translator's own.
    let mut made = 0;
    t.g.turn.priority = Some(P0);
    for source in [lich, translator] {
        let source = t.g.current(source);
        let uids: Vec<u64> = t
            .obj_now(source)
            .chars
            .abilities
            .iter()
            .filter(|a| a.text.contains("Pay 1 life"))
            .map(|a| a.uid)
            .collect();
        for uid in uids {
            assert!(t.g.activate_ability(P0, source, uid).is_ok());
            assert!(t.g.activate_ability(P0, source, uid).is_err());
            made += 1;
        }
    }
    assert_eq!(made, 3);
    assert_eq!(pool(&t, P0, ManaType::C), 3);
    assert_eq!(t.life(P0), 17);
}

#[test]
fn havengul_lich_gains_them_whichever_permission_the_card_is_cast_with() {
    cr!("400.7h", "601.3", "603.7a");
    interp!("cast-it-this-turn-any-permission");
    interp!("permission-choice-always-asked");
    // Muldrotha allows casting the Translator from the graveyard too.
    for with_muldrotha in [false, true] {
        let mut t = game(&["Havengul Lich", "Kozilek's Translator"]);
        let lich = t.battlefield(P0, "Havengul Lich");
        let muldrotha = t.battlefield(P0, "Muldrotha, the Gravetide");
        let translator = t.graveyard(P0, "Kozilek's Translator");
        let ogre = t.graveyard(P0, "Gray Ogre");
        add_mana(&mut t, P0, "C");
        t.activate(P0, lich, 0, &[o(translator)]).unwrap();
        t.resolve_all();
        add_mana(&mut t, P0, "BCCCC");
        let source = if with_muldrotha { muldrotha } else { lich };
        t.answer_choose(P0, &[o(source)]);
        t.cast(P0, translator).go();
        let used = t.obj_now(translator).played_with.and_then(|u| u.source);
        assert_eq!(used, Some(source));
        t.resolve_all();
        assert_eq!(ability_count_of(&mut t, lich, "Pay 1 life"), 1);
        // Another card's spell isn't "it".
        if !with_muldrotha {
            add_mana(&mut t, P0, "RCC");
            t.cast(P0, ogre).go();
            t.resolve_all();
            assert_eq!(ability_count_of(&mut t, lich, "Pay 1 life"), 1);
        }
    }
}

#[test]
fn havengul_lich_gains_nothing_if_you_dont_cast_that_object_this_turn() {
    cr!("603.7b", "603.7c", "400.7", "603.3a");
    interp!("cast-it-this-turn-any-permission");
    ruling!(
        "Havengul Lich",
        "If you don’t cast the creature card that turn, Havengul Lich won’t gain any of its abilities."
    );
    // Muldrotha lets the Translator's owner cast it in each of these cases.
    let lich_and_translator = |owner: PlayerId| {
        let mut t = game(&["Havengul Lich", "Kozilek's Translator"]);
        t.set_step(owner, Step::PrecombatMain);
        let lich = t.battlefield(P0, "Havengul Lich");
        t.battlefield(owner, "Muldrotha, the Gravetide");
        let translator = t.graveyard(owner, "Kozilek's Translator");
        add_mana(&mut t, P0, "C");
        t.activate(P0, lich, 0, &[o(translator)]).unwrap();
        t.resolve_all();
        (t, lich, translator)
    };
    let gained = |mut t: TestGame, p: PlayerId, lich: ObjectId, card: ObjectId| {
        add_mana(&mut t, p, "BCCCC");
        let card = t.g.current(card);
        t.cast(p, card).go();
        t.resolve_all();
        assert!(t.on_battlefield(card));
        ability_count_of(&mut t, lich, "Pay 1 life")
    };
    // Another player casts it.
    let (t, lich, translator) = lich_and_translator(P1);
    assert_eq!(gained(t, P1, lich, translator), 0);
    // You cast it on a later turn.
    let (mut t, lich, translator) = lich_and_translator(P0);
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(gained(t, P0, lich, translator), 0);
    // It left the graveyard and came back: a new object.
    let (mut t, lich, translator) = lich_and_translator(P0);
    for zone in [Zone::Hand(P0), Zone::Graveyard(P0)] {
        let card = t.g.current(translator);
        t.g.move_object(card, zone, mtg_engine::events::MoveCause::Effect, None);
        t.g.recompute();
        t.g.flush_events();
    }
    assert_eq!(gained(t, P0, lich, translator), 0);
}

#[test]
fn a_permission_for_an_exiled_card_finds_the_spell_it_becomes() {
    cr!("400.7h", "603.7a");
    interp!("cast-it-this-turn-any-permission");
    // (No card says this of a card that isn't a target.)
    let text = "When this creature enters, exile the top card of your library. You may cast that card this turn. When you cast that card this turn, you gain 3 life.";
    let mut t = game(&[]);
    let reader = custom_card("Page Reader", "Creature — Human", "{B}", Some((1, 1)), text);
    let reader = t.custom(P0, reader, Zone::Hand(P0));
    let shock = t.library_top(P0, "Shock");
    let other = t.hand(P0, "Shock");
    add_mana(&mut t, P0, "BRR");
    t.cast(P0, reader).go();
    t.resolve_all();
    assert_eq!(t.zone(shock), Zone::Exile);
    for (card, life) in [(other, 20), (t.g.current(shock), 23)] {
        t.cast(P0, card).target(P1).go();
        t.resolve_all();
        assert_eq!(t.life(P0), life);
    }
}

#[test]
fn either_name_chosen_for_medomais_prophecy_draws_the_cards() {
    cr!("607.2d", "603.7b", "715.3c");
    ruling!(
        "Medomai's Prophecy",
        "If lore counters are removed from a Saga, the appropriate chapter abilities will trigger again when the Saga receives lore counters."
    );
    interp!("the-chosen-name-is-any-name-chosen");
    rulesguru!(2027);
    for first in ["Volt Charge", "Headless Horseman"] {
        let mut t = game(&["Medomai's Prophecy", "Hex Parasite", "Volt Charge"]);
        let saga = t.battlefield(P0, "Medomai's Prophecy");
        let parasite = t.battlefield(P0, "Hex Parasite");
        for name in ["Volt Charge", "Headless Horseman"] {
            t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
        }
        for _ in t.counters(saga, "lore")..2 {
            t.g.add_counters(o(saga), "lore", 1, None);
            t.resolve_all();
        }
        // One counter removed, and proliferated back: chapter II again.
        t.answer(P0, DecisionKind::X, Answer::Number(1));
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        add_mana(&mut t, P0, "CB");
        t.activate(P0, parasite, 0, &[o(saga)]).unwrap();
        t.resolve();
        assert_eq!(t.counters(saga, "lore"), 1);
        let charge = t.hand(P0, "Volt Charge");
        t.answer_choose(P0, &[o(saga)]);
        cast_for(&mut t, P0, charge, "CCR", &[Entity::Player(P1)]);
        t.resolve_all();
        assert_eq!(t.counters(saga, "lore"), 2);
        // On their next turn, chapter III.
        t.advance_to(P1, Step::PrecombatMain);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(t.counters(saga, "lore"), 3);
        let charge = t.hand(P0, "Volt Charge");
        let horseman = t.hand(P0, "Headless Horseman");
        let ogre = t.hand(P0, "Gray Ogre");
        // Another name does nothing; the first spell with either name draws two cards; the
        // delayed ability has then triggered.
        let mut order = [(ogre, 0), (charge, 2), (horseman, 0)];
        if first == "Headless Horseman" {
            order = [(ogre, 0), (horseman, 2), (charge, 0)];
        }
        for (card, draws) in order {
            let hand = t.hand_size(P0);
            let (mana, targets) = match card {
                c if c == charge => ("CCR", vec![Entity::Player(P1)]),
                c if c == horseman => ("CCB", vec![]),
                _ => ("CCR", vec![]),
            };
            t.answer_choose(P0, &[]);
            cast_for(&mut t, P0, card, mana, &targets);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand - 1 + draws, "{first}");
        }
    }
}

#[test]
fn both_names_chosen_for_a_petrified_hamlet_count() {
    cr!("607.2d", "603.2");
    ruling!(
        "Yarok, the Desecrated",
        "If a triggered ability is linked to a second ability, additional instances of that triggered ability are also linked to that second ability."
    );
    interp!("the-chosen-name-is-any-name-chosen");
    let mut t = game(&["Yarok, the Desecrated", "Petrified Hamlet"]);
    t.battlefield(P0, "Yarok, the Desecrated");
    let lands = ["Mishra's Factory", "Mutavault", "Blinkmoth Nexus"].map(|n| t.battlefield(P1, n));
    for name in ["Mishra's Factory", "Mutavault"] {
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    }
    t.enter(P0, "Petrified Hamlet");
    t.resolve_all();
    let becomes = lands.map(|land| {
        add_mana(&mut t, P1, "C");
        t.g.turn.priority = Some(P1);
        activate_containing(&mut t, P1, land, "becomes").is_ok()
    });
    assert_eq!(becomes, [false, false, true]);
}

#[test]
fn both_names_chosen_for_a_petrified_hamlets_copied_ability_count() {
    cr!("607.2d", "707.10b");
    ruling!(
        "Strionic Resonator",
        "If a triggered ability is linked to a second ability, copies of that triggered ability are also linked to that second ability."
    );
    interp!("the-chosen-name-is-any-name-chosen");
    // The copy names Wasteland, then the ability itself Strip Mine; Ghost Quarter isn't named.
    let mut t = game(&["Strionic Resonator", "Petrified Hamlet"]);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let lands = ["Wasteland", "Strip Mine", "Ghost Quarter"].map(|n| t.battlefield(P1, n));
    let target = t.battlefield(P0, "Mishra's Factory");
    t.enter(P0, "Petrified Hamlet");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let ability = *t.g.stack.last().unwrap();
    add_mana(&mut t, P0, "CC");
    t.activate(P0, resonator, 0, &[o(ability)]).unwrap();
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    for name in ["Wasteland", "Strip Mine"] {
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    }
    t.resolve_all();
    let destroys = lands.map(|land| {
        let abilities = t.obj_now(land).chars.abilities.clone();
        let activated =
            |a: &&ability::Ability| matches!(a.kind, ability::AbilityKind::Activated(_));
        let n = (abilities.iter().filter(activated))
            .position(|a| a.text.contains("estroy"))
            .unwrap();
        t.g.turn.priority = Some(P1);
        t.activate(P1, land, n, &[o(target)]).is_ok()
    });
    assert_eq!(destroys, [false, false, true]);
}

/// The delayed ability chapter III made keeps the name chosen before it, though another is
/// chosen for the same Saga that turn.
#[test]
fn medomais_prophecys_delayed_ability_keeps_the_name_it_began_with() {
    cr!("608.2h", "603.7a", "607.2d", "715.3c");
    ruling!(
        "Medomai's Prophecy",
        "If lore counters are removed from a Saga, the appropriate chapter abilities will trigger again when the Saga receives lore counters."
    );
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    let mut t = game(&["Medomai's Prophecy", "Hex Parasite"]);
    stack_library(&mut t, P0, &["Forest"; 8]);
    let saga = t.battlefield(P0, "Medomai's Prophecy");
    let parasite = t.battlefield(P0, "Hex Parasite");
    for name in ["Shock", "Divination"] {
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
    }
    // Chapter II names Shock, and chapter III makes the delayed ability.
    for _ in t.counters(saga, "lore")..3 {
        t.g.add_counters(o(saga), "lore", 1, None);
        t.resolve_all();
    }
    // Two counters removed and one put back: chapter II again, naming Divination.
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    add_mana(&mut t, P0, "CCB");
    t.activate(P0, parasite, 0, &[o(saga)]).unwrap();
    t.resolve();
    assert_eq!(t.counters(saga, "lore"), 1);
    t.g.add_counters(o(saga), "lore", 1, None);
    t.resolve_all();
    let named = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::NameCard { .. });
    assert_eq!(t.asked().iter().filter(|d| named(d)).count(), 2);
    let hand = t.hand_size(P0);
    // Divination draws its own two cards only; Shock two for the delayed ability.
    let divination = t.hand(P0, "Divination");
    cast_for(&mut t, P0, divination, "CCU", &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    let shock = t.hand(P0, "Shock");
    cast_for(&mut t, P0, shock, "R", &[Entity::Player(P1)]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2 + 2);
}

#[test]
fn protection_from_the_chosen_name_is_from_every_name_chosen() {
    cr!("607.2d", "702.16b", "607.5a");
    interp!("the-chosen-name-is-any-name-chosen");
    // (Runed Halo's name is chosen as it enters; here a triggered ability chooses it, twice.)
    let text = "When this creature enters, choose a card name.\nYou have protection from the chosen card name.\nThis creature has protection from the chosen card name.";
    for (named, safe_from) in [
        (["Shock", "Lightning Bolt"], [true, true, false]),
        (["Shock", "Shock"], [true, false, false]),
        // (No card's name: no choice.)
        (["", "Shock"], [true, false, false]),
        (["", ""], [false; 3]),
    ] {
        let mut t = game(&["Yarok, the Desecrated"]);
        t.battlefield(P0, "Yarok, the Desecrated");
        let cost = "{W}{W}";
        let echo = custom_card("Halo Echo", "Creature — Spirit", cost, Some((2, 2)), text);
        let echo = t.custom(P0, echo, Zone::Hand(P0));
        for name in named {
            t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
        }
        add_mana(&mut t, P0, "WW");
        t.cast(P0, echo).go();
        t.resolve_all();
        let echo = t.g.current(echo);
        for whom in [Entity::Player(P0), o(echo)] {
            let safe = ["Shock", "Lightning Bolt", "Lightning Strike"]
                .map(|spell| !spell_targets(&mut t, P1, spell).contains(&whom));
            assert_eq!(safe, safe_from, "{named:?}");
        }
        // With no name chosen it has no such ability at all.
        let protected = t.obj_now(echo).chars.has_keyword(KeywordKind::Protection);
        assert_eq!(protected, safe_from[0]);
    }
}

#[test]
fn cursed_scroll_means_the_name_chosen_this_time() {
    cr!("608.2c", "607.2d");
    interp!("the-chosen-name-is-any-name-chosen");
    let mut t = game(&["Cursed Scroll"]);
    let scroll = t.battlefield(P0, "Cursed Scroll");
    t.hand(P0, "Lightning Bolt");
    for (name, life) in [("Shock", 20), ("Lightning Bolt", 18), ("Shock", 18)] {
        t.g.untap(scroll);
        add_mana(&mut t, P0, "CCC");
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
        t.activate(P0, scroll, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{name}");
    }
}

#[test]
fn a_copy_of_sewer_nemesis_doesnt_use_the_choice_it_made_before() {
    cr!("607.5", "607.5a", "607.2d");
    rulesguru!(598);
    let mut t = game(&["True-Name Nemesis", "Sewer Nemesis", "Mirrorweave"]);
    t.answer(
        P1,
        DecisionKind::Entities,
        Answer::Entities(vec![Entity::Player(P0)]),
    );
    let merfolk = t.enter(P1, "True-Name Nemesis");
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(vec![Entity::Player(P1)]),
    );
    t.graveyard(P1, "Gray Ogre");
    let horror = t.enter(P0, "Sewer Nemesis");
    t.resolve_all();
    assert_eq!(t.pt(horror), (1, 1));
    // (As a copy it's 0/0: counters keep it on the battlefield.)
    t.g.add_counters(o(merfolk), "+1/+1", 2, None);
    respond(&mut t, P0, "Mirrorweave", "WWWW", &[o(horror)]);
    t.settle();
    assert_eq!(t.obj_now(merfolk).chars.name, "Sewer Nemesis");
    assert_eq!(t.pt(merfolk), (2, 2));
    // P0 casts another spell: the copy's choice is undefined, so nothing triggers.
    let shock = t.hand(P0, "Shock");
    let library = t.library_size(P0);
    add_mana(&mut t, P0, "R");
    t.cast(P0, shock).target(Entity::Player(P1)).go();
    t.settle();
    assert_eq!(waiting(&t), 0);
    t.resolve_all();
    assert_eq!(t.library_size(P0), library);
    // The Horror's own choice, P1, still works.
    let shock = t.hand(P1, "Shock");
    add_mana(&mut t, P1, "R");
    t.cast(P1, shock).target(Entity::Player(P0)).go();
    t.settle();
    assert_eq!(waiting(&t), 1);
}

#[test]
fn phyrexian_ingester_adds_up_the_creatures_two_triggers_exiled() {
    cr!("607.3", "603.2d");
    rulesguru!(717);
    let mut t = game(&["Elesh Norn, Mother of Machines", "Phyrexian Ingester"]);
    t.battlefield(P0, "Elesh Norn, Mother of Machines");
    let ogre = t.battlefield(P1, "Gray Ogre");
    let giant = t.battlefield(P1, "Hill Giant");
    let ingester = t.hand(P0, "Phyrexian Ingester");
    add_mana(&mut t, P0, "UCCCCCC");
    t.cast(P0, ingester).go();
    t.answer_targets(P0, &[o(giant)]);
    t.answer_targets(P0, &[o(ogre)]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve();
    t.settle();
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!((t.zone(ogre), t.zone(giant)), (Zone::Exile, Zone::Exile));
    assert_eq!(t.pt(ingester), (8, 8));
}

#[test]
fn phyrexian_ingester_loses_the_bonus_of_a_card_that_leaves_exile() {
    cr!("607.3", "607.2a", "707.10");
    rulesguru!(1411);
    let mut t = game(&["Phyrexian Ingester", "Strionic Resonator", "Void Attendant"]);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let attendant = t.battlefield(P1, "Void Attendant");
    let elf = t.battlefield(P0, "Cylian Elf");
    let lizard = t.battlefield(P0, "Lagac Lizard");
    t.answer_targets(P0, &[o(elf)]);
    let ingester = t.enter(P0, "Phyrexian Ingester");
    t.settle();
    let trigger = *t.g.stack.last().unwrap();
    add_mana(&mut t, P0, "CC");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[o(trigger)]);
    activate_containing(&mut t, P0, resonator, "Copy target").unwrap();
    t.answer_targets(P0, &[o(lizard)]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!((t.zone(elf), t.zone(lizard)), (Zone::Exile, Zone::Exile));
    assert_eq!(t.pt(ingester), (8, 8));
    add_mana(&mut t, P1, "GC");
    t.answer_choose_moved(P1, &[o(elf)]);
    activate_containing(&mut t, P1, attendant, "from exile into").unwrap();
    assert_eq!(t.zone(elf), Zone::Graveyard(P0));
    assert_eq!(t.pt(ingester), (6, 6));
    t.resolve_all();
    assert_eq!(tokens(&t, P1).len(), 1);
}

#[test]
fn a_blinked_jeleva_forgets_the_first_exiled_cards() {
    cr!("400.7", "607.2a");
    ruling!(
        "Jeleva, Nephalia's Scourge",
        "If Jeleva enters the battlefield again, it won't be associated with the cards the \"other\" Jeleva exiled."
    );
    ruling!(
        "Jeleva, Nephalia's Scourge",
        "If Jeleva enters the battlefield without being cast, then no mana was spent to cast it."
    );
    rulesguru!(582);
    for blink in [true, false] {
        let mut t = game(&["Jeleva, Nephalia's Scourge", "Momentary Blink"]);
        let bolt = t.library_top(P1, "Lightning Bolt");
        let jeleva = t.hand(P0, "Jeleva, Nephalia's Scourge");
        add_mana(&mut t, P0, "UBRC");
        t.cast(P0, jeleva).go();
        t.resolve_all();
        assert_eq!(t.zone(bolt), Zone::Exile);
        assert_eq!(t.g.exile.len(), 8);
        if blink {
            let old = t.g.current(jeleva);
            respond(&mut t, P0, "Momentary Blink", "WC", &[o(old)]);
            t.resolve_all();
        }
        assert_eq!(t.g.exile.len(), 8);
        let now = t.named_on_battlefield("Jeleva, Nephalia's Scourge")[0];
        fresh(&mut t);
        t.answer_choose_moved(P0, &[o(bolt)]);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.attack(&[(now, Entity::Player(P1))], &[]);
        assert_eq!(t.zone(bolt) == Zone::Exile, blink);
        assert_eq!(t.life(P1), if blink { 19 } else { 16 });
    }
}

#[test]
fn windbrisk_heights_plays_both_cards_of_a_copied_hideaway() {
    cr!("607.3", "702.75a", "608.2g");
    ruling!(
        "Windbrisk Heights",
        "you'll get to play the card if you declared three different creatures as attackers at any point in the turn"
    );
    rulesguru!(323);
    let mut t = game(&["Strionic Resonator", "Windbrisk Heights"]);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let ogres = [0, 1, 2].map(|_| t.battlefield(P0, "Gray Ogre"));
    let cards = stack_library(
        &mut t,
        P0,
        &[
            "Hill Giant",
            "Island",
            "Island",
            "Island",
            "Shock",
            "Island",
            "Island",
            "Island",
        ],
    );
    let heights = t.hand(P0, "Windbrisk Heights");
    t.play_land(P0, heights).unwrap();
    t.settle();
    let trigger = *t.g.stack.last().unwrap();
    add_mana(&mut t, P0, "CC");
    t.answer_targets(P0, &[o(trigger)]);
    activate_containing(&mut t, P0, resonator, "Copy target").unwrap();
    t.answer_choose(P0, &[o(cards[0])]);
    t.answer_choose(P0, &[o(cards[4])]);
    t.resolve_all();
    assert_eq!(
        (t.zone(cards[0]), t.zone(cards[4])),
        (Zone::Exile, Zone::Exile)
    );
    fresh(&mut t);
    t.attack(&ogres.map(|c| (c, Entity::Player(P1))), &[]);
    assert_eq!(t.life(P1), 14);
    t.set_step(P0, Step::PostcombatMain);
    add_mana(&mut t, P0, "W");
    activate_containing(&mut t, P0, heights, "exiled card").unwrap();
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve_all();
    assert_eq!(t.zone(cards[0]), Zone::Battlefield);
    assert_eq!(t.zone(cards[4]), Zone::Graveyard(P0));
    assert_eq!(t.life(P1), 12);
}

#[test]
fn mirage_mirror_as_rona_again_cant_cast_what_it_exiled_before() {
    cr!("607.5", "607.2a");
    ruling!(
        "Mirage Mirror",
        "it will become whatever the target is copying"
    );
    rulesguru!(1062);
    let mut t = game(&["Mirage Mirror", "Rona, Disciple of Gix"]);
    let mirror = t.battlefield(P0, "Mirage Mirror");
    // (Rona is P1's, so the legend rule doesn't come up; an instant leaves timing out.)
    let rona = t.battlefield(P1, "Rona, Disciple of Gix");
    let bolt = t.library_top(P0, "Lightning Bolt");
    let become_rona = |t: &mut TestGame| {
        add_mana(t, P0, "CC");
        t.activate(P0, mirror, 0, &[o(rona)]).unwrap();
        t.resolve_all();
        assert_eq!(t.obj_now(mirror).chars.name, "Rona, Disciple of Gix");
    };
    become_rona(&mut t);
    add_mana(&mut t, P0, "CCCC");
    activate_containing(&mut t, P0, mirror, "Exile the top card").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    add_mana(&mut t, P0, "R");
    assert!(can_cast(&mut t, P0, bolt, CastMethod::Normal));
    t.advance_to(P1, Step::Upkeep);
    become_rona(&mut t);
    add_mana(&mut t, P0, "R");
    assert!(!can_cast(&mut t, P0, bolt, CastMethod::Normal));
}

#[test]
fn quicksilver_elemental_cant_return_the_brokers_exiled_card() {
    cr!("607.1", "607.2a", "607.5");
    ruling!(
        "Quicksilver Elemental",
        "so you treat the abilities as if they were printed on Quicksilver Elemental"
    );
    ruling!(
        "Bane Alley Broker",
        "apply to cards exiled with that specific Bane Alley Broker, not any other creature named Bane Alley Broker"
    );
    rulesguru!(1229);
    let mut t = game(&["Quicksilver Elemental", "Bane Alley Broker"]);
    let elemental = t.battlefield(P0, "Quicksilver Elemental");
    let broker = t.battlefield(P0, "Bane Alley Broker");
    let cat = t.hand(P0, "Savai Sabertooth");
    t.answer_choose_moved(P0, &[o(cat)]);
    activate_containing(&mut t, P0, broker, "Draw a card").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(cat), Zone::Exile);
    add_mana(&mut t, P0, "U");
    t.activate(P0, elemental, 0, &[o(broker)]).unwrap();
    t.resolve_all();
    // It may be activated, but finds no card exiled with the Elemental.
    add_mana(&mut t, P0, "UU");
    t.answer_choose_moved(P0, &[o(cat)]);
    activate_containing(&mut t, P0, elemental, "Return a card exiled").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(cat), Zone::Exile);
}

#[test]
fn two_auguries_let_two_instants_be_cast() {
    cr!("607.2a", "611.2a");
    rulesguru!(2507);
    let mut t = game(&["Aminatou's Augury"]);
    let lands = ["Island"; 6];
    let first = stack_library(&mut t, P0, &[&["Sol Ring", "Shock"][..], &lands].concat());
    let augury = t.hand(P0, "Aminatou's Augury");
    t.answer_choose(P0, &[]);
    cast_for(&mut t, P0, augury, "UUCCCCCC", &[]);
    t.resolve_all();
    let second = stack_library(&mut t, P0, &[&["Opt"][..], &lands, &["Island"]].concat());
    let augury = t.hand(P0, "Aminatou's Augury");
    t.answer_choose(P0, &[]);
    cast_for(&mut t, P0, augury, "UUCCCCCC", &[]);
    t.resolve_all();
    for card in [first[0], first[1], second[0]] {
        assert_eq!(t.zone(card), Zone::Exile);
        assert!(can_cast(&mut t, P0, card, CastMethod::Free));
        t.answer_targets(P0, &[Entity::Player(P1)]);
        let now = t.g.current(card);
        t.cast(P0, now).method(CastMethod::Free).go();
        t.resolve_all();
    }
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.zone(second[0]), Zone::Graveyard(P0));
}

#[test]
fn a_tibalt_emblem_works_for_the_tibalt_that_made_it() {
    cr!("607.1d", "607.2a", "114.1", "704.5j");
    ruling!(
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        "The emblem given to you by Tibalt allows you to play cards exiled with that specific Tibalt, Cosmic Impostor"
    );
    rulesguru!(3742);
    const CARD: &str = "Valki, God of Lies // Tibalt, Cosmic Impostor";
    const TIBALT: &str = "Tibalt, Cosmic Impostor";
    let mut t = game(&[CARD]);
    let enter = |t: &mut TestGame, p: PlayerId| {
        t.set_step(p, Step::PrecombatMain);
        let card = t.hand(p, CARD);
        add_mana(t, p, "BRCCCCC");
        t.cast(p, card).method(CastMethod::Half(1)).go();
        t.resolve_all();
        *t.named_on_battlefield(TIBALT)
            .iter()
            .find(|x| t.g.obj(**x).controller == p)
            .unwrap()
    };
    let theirs = enter(&mut t, P1);
    let mine = enter(&mut t, P0);
    // The legend rule: P0 keeps P1's.
    t.answer_choose(P0, &[o(theirs)]);
    give_control(&mut t, theirs, P0);
    assert!(!t.on_battlefield(mine));
    assert_eq!(controller(&mut t, theirs), P0);
    let bolt = t.library_top(P0, "Lightning Bolt");
    activate_containing(&mut t, P0, theirs, "Exile the top card").unwrap();
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    add_mana(&mut t, P0, "R");
    assert!(!can_cast(&mut t, P0, bolt, CastMethod::Normal));
    // P1's emblem does cover it.
    add_mana(&mut t, P1, "G");
    assert!(can_cast(&mut t, P1, bolt, CastMethod::Normal));
}

#[test]
fn both_of_flamerush_riders_doubled_tokens_are_exiled() {
    cr!("603.7c", "614.1", "511.2");
    ruling!(
        "Flamerush Rider",
        "if Flamerush Rider creates multiple tokens due to a replacement effect (like the one Doubling Season creates), you'll exile each of those tokens"
    );
    rulesguru!(301);
    let mut t = game(&["Kaya, Geist Hunter", "Flamerush Rider", "Swab Goblin"]);
    let kaya = t.battlefield(P0, "Kaya, Geist Hunter");
    let rider = t.battlefield(P0, "Flamerush Rider");
    let goblin = t.battlefield(P0, "Swab Goblin");
    activate_containing(&mut t, P0, kaya, "twice that many").unwrap();
    t.resolve_all();
    t.answer_targets(P0, &[o(goblin)]);
    let you = Entity::Player(P1);
    crate::r_s01_common::attack_with(&mut t, &[(rider, you), (goblin, you)]);
    t.resolve_all();
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 2);
    assert!(made.iter().all(|x| tapped(&t, *x)));
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(tokens(&t, P0).len(), 0);
    assert!(t.on_battlefield(goblin));
    assert_eq!(t.life(P1), 20 - 3 - 3 * t.pt(goblin).0);
}

#[test]
fn forcefields_creature_is_chosen_as_the_ability_resolves() {
    cr!("609.7a", "608.2d", "615.1");
    rulesguru!(1553);
    let mut t = game(&["Forcefield"]);
    let field = t.battlefield(P1, "Forcefield");
    let ogre = t.battlefield(P0, "Gray Ogre");
    let giant = t.battlefield(P0, "Hill Giant");
    let you = Entity::Player(P1);
    crate::r_s01_common::attack_with(&mut t, &[(ogre, you), (giant, you)]);
    t.advance_to(P0, Step::DeclareBlockers);
    add_mana(&mut t, P1, "C");
    let asked_creature = |d: &Decision| matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.len() == 2);
    let from = t.asked().len();
    t.activate(P1, field, 0, &[]).unwrap();
    assert_eq!(asked_of(&t, P1, from, asked_creature), 0);
    t.answer_choose(P1, &[o(giant)]);
    t.resolve();
    assert_eq!(asked_of(&t, P1, from, asked_creature), 1);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(asked_of(&t, P1, from, asked_creature), 1);
    assert_eq!(t.life(P1), 20 - 2 - 1);
}

#[test]
fn dauthi_voidwalker_can_be_sacrificed_for_nothing() {
    cr!("602.2", "608.2d", "609.3");
    rulesguru!(4033);
    let mut t = game(&["Dauthi Voidwalker"]);
    let walker = t.battlefield(P0, "Dauthi Voidwalker");
    assert!(can_activate(&mut t, P0, walker));
    t.activate(P0, walker, 0, &[]).unwrap();
    assert!(!t.on_battlefield(walker));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.g.exile.len(), 0);
}

#[test]
fn bloom_tender_ends_old_man_of_the_seas_control_as_it_taps() {
    cr!("611.2b", "613.4d", "602.2b", "605.3b");
    ruling!(
        "Old Man of the Sea",
        "Old Man of the Sea remains tapped and its power remains large enough"
    );
    rulesguru!(2925);
    let mut t = game(&[
        "Old Man of the Sea",
        "Merfolk Thaumaturgist",
        "Bloom Tender",
        "Sword of the Paruns",
        "Rotting Mastodon",
    ]);
    let man = t.battlefield(P0, "Old Man of the Sea");
    let wizard = t.battlefield(P1, "Merfolk Thaumaturgist");
    let tender = t.battlefield(P0, "Bloom Tender");
    attach_new(&mut t, P0, "Sword of the Paruns", tender);
    let mastodon = t.battlefield(P1, "Rotting Mastodon");
    t.g.tap(mastodon);
    // Untapped, the 2/3 Old Man has +0/+2, switched.
    t.activate(P1, wizard, 0, &[o(man)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(man), (5, 2));
    t.activate(P0, man, 0, &[o(mastodon)]).unwrap();
    t.resolve_all();
    assert_eq!(t.pt(man), (3, 2));
    assert_eq!(controller(&mut t, mastodon), P0);
    // Tapping the Tender gives the tapped creatures +2/+0: a 4/8 Mastodon and, switched, a
    // 3/4 Old Man. Black is gone before the ability counts colors.
    t.activate(P0, tender, 0, &[]).unwrap();
    assert_eq!(controller(&mut t, mastodon), P1);
    assert_eq!(pool(&t, P0, ManaType::U), 1);
    assert_eq!(pool(&t, P0, ManaType::G), 1);
    assert_eq!(t.g.player(P0).mana_pool.total(), 2);
    assert_eq!(t.pt(man), (3, 4));
}

#[test]
fn devoted_hero_enters_with_elesh_norns_bonus() {
    cr!("603.6b", "603.6a");
    rulesguru!(2744);
    let mut t = game(&[
        "Elesh Norn, Grand Cenobite",
        "Elemental Bond",
        "Devoted Hero",
    ]);
    t.battlefield(P0, "Elesh Norn, Grand Cenobite");
    t.battlefield(P0, "Elemental Bond");
    let hero = t.hand(P0, "Devoted Hero");
    let hand = t.hand_size(P0);
    add_mana(&mut t, P0, "W");
    t.cast(P0, hero).go();
    t.resolve();
    assert_eq!(t.pt(hero), (3, 4));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
}
