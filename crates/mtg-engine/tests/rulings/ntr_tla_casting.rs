//! Situations of the "Name the Rule" quiz on Avatar: The Last Airbender
//! (docs/question-sets/README.md) in our own words: casting spells and activating abilities.

use crate::ntr_common::*;
use crate::r_s01_common::stack_library;
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s07_common::cast_methods;
use crate::r_s11_common::manifest_top;
use crate::r_s17_common::name_of;
use crate::r_s24_common::{pool, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::casting::PERMISSION_COST;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::bending::AIRBEND_METHOD;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const AIRBENT: CastMethod = CastMethod::Alternative(AIRBEND_METHOD);
const KURUK: &str = "The Legend of Kuruk // Avatar Kuruk";
const BALAMB: &str = "Balamb Garden, SeeD Academy // Balamb Garden, Airborne";
const WEB_SLINGER: &str = "Spider-Man, Web-Slinger";

/// P0's Appa has airbent a manifested Ice Magic, Avatar Kuruk, Spider-Man, Web-Slinger and
/// Balamb Garden, Airborne: the cards in exile, in that order.
fn airbent() -> (TestGame, [ObjectId; 4]) {
    let mut t = game(&[
        "Appa, Steadfast Guardian",
        "Ice Magic",
        KURUK,
        WEB_SLINGER,
        BALAMB,
    ]);
    t.library_top(P0, "Ice Magic");
    let magic = manifest_top(&mut t, P0);
    let kuruk = t.battlefield(P0, KURUK);
    mtg_engine::dfc::transform(&mut t.g, kuruk);
    let spidey = t.battlefield(P0, WEB_SLINGER);
    let balamb = t.battlefield(P0, BALAMB);
    mtg_engine::dfc::transform(&mut t.g, balamb);
    t.g.recompute();
    assert_eq!(name_of(&t, kuruk), "Avatar Kuruk");
    assert_eq!(name_of(&t, balamb), "Balamb Garden, Airborne");
    let all = [magic, kuruk, spidey, balamb];
    t.answer_targets(P0, &all.map(o));
    t.enter(P0, "Appa, Steadfast Guardian");
    t.resolve_all();
    let all = all.map(|c| t.g.current(c));
    assert!(all.iter().all(|c| t.zone(*c) == Zone::Exile));
    (t, all)
}

#[test]
fn what_can_be_cast_of_what_appa_airbent() {
    cr!("701.65a", "601.2b", "118.9a", "712.6a", "702.183a");
    question!("name-the-rule", "tla-1");
    // The Legend of Kuruk, for {2}: its front face only.
    let (mut t, [_, kuruk, ..]) = airbent();
    add_mana(&mut t, P0, "CC");
    assert_eq!(cast_methods(&mut t, P0, kuruk), [AIRBENT]);
    let spell = t.cast(P0, kuruk).method(AIRBENT).go();
    assert_eq!(name_of(&t, spell), "The Legend of Kuruk");
    // Spider-Man for {2}, not for his web-slinging cost.
    let (mut t, [_, _, spidey, _]) = airbent();
    let crab = t.battlefield(P0, "Shorecomber Crab");
    tap(&mut t, crab);
    add_mana(&mut t, P0, "WWW");
    assert_eq!(cast_methods(&mut t, P0, spidey), [AIRBENT]);
    // A land card can be neither cast nor played.
    let (mut t, [.., balamb]) = airbent();
    add_mana(&mut t, P0, "CC");
    assert_eq!(cast_methods(&mut t, P0, balamb), []);
    assert!(t.play_land(P0, balamb).is_err());
    // Ice Magic for {2}, plus {2} for its second mode.
    for (mana, enough) in [("CCC", false), ("CCCC", true)] {
        let (mut t, [magic, ..]) = airbent();
        let theirs = t.battlefield(P1, "Shorecomber Crab");
        add_mana(&mut t, P0, mana);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        let cast = t.cast(P0, magic).method(AIRBENT).target(theirs).try_go();
        if enough {
            cast.unwrap();
            assert_eq!(pool(&t, P0, ManaType::C), 0);
            // (Under Appa's ability, which triggered.)
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Library(P1));
        } else if cast.is_ok() {
            // It was cast with the mode that costs {0} instead.
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Hand(P1));
        }
    }
}

#[test]
fn the_additional_mana_is_there_to_pay_for_waterbending() {
    cr!("602.2b", "605.1b", "605.4a", "106.12a", "701.67a", "302.6");
    question!("name-the-rule", "tla-2");
    for leaper_too in [true, false] {
        let mut t = game(&["Raucous Audience", "Badgermole Cub", "Geyser Leaper"]);
        let audience = t.battlefield(P0, "Raucous Audience");
        let cub = t.battlefield(P0, "Badgermole Cub");
        let leaper = t.battlefield_sick(P0, "Geyser Leaper");
        let mut taps = vec![o(cub)];
        if leaper_too {
            taps.push(o(leaper));
        }
        t.answer_choose(P0, &taps);
        activate_containing(&mut t, P0, leaper, "Draw a card").unwrap();
        // {G}{G} and the additional {G}: one is left if two creatures were tapped.
        assert!(tapped(&t, audience) && tapped(&t, cub));
        assert_eq!(tapped(&t, leaper), leaper_too);
        assert_eq!(pool(&t, P0, ManaType::G), u32::from(leaper_too));
        // Tapped for the waterbend cost they weren't tapped for mana.
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.resolve();
        assert_eq!(pool(&t, P0, ManaType::G), u32::from(leaper_too));
    }
}

/// P0 attacks with Aurelia (under P0's Oppressive Rays), Azula and a crewed Conqueror's
/// Galleon with `wastes` Wastes to pay for the attack; the triggered abilities resolved.
/// Returns Aurelia, Azula and the Galleon.
fn firebending_attack(wastes: usize) -> (TestGame, [ObjectId; 3]) {
    let mut t = game(&[
        "Aurelia, the Warleader",
        "Oppressive Rays",
        "Azula, Ruthless Firebender",
        "Conqueror's Galleon // Conqueror's Foothold",
        "Kaito, Bane of Nightmares",
    ]);
    let aurelia = t.battlefield(P0, "Aurelia, the Warleader");
    attach_new(&mut t, P0, "Oppressive Rays", aurelia);
    let azula = t.battlefield(P0, "Azula, Ruthless Firebender");
    let galleon = t.battlefield(P0, "Conqueror's Galleon // Conqueror's Foothold");
    let wurm = t.battlefield(P0, "Craw Wurm");
    crew(&mut t, P0, galleon, wurm);
    t.lands(P0, "Wastes", wastes);
    let all = [aurelia, azula, galleon];
    let decl: Vec<_> = all.iter().map(|a| (*a, P1.into())).collect();
    t.answer_yes(P0, true);
    crate::r_s09_common::declare(&mut t, P0, &decl);
    t.clear_answers();
    t.resolve_all();
    (t, all)
}

#[test]
fn what_firebending_mana_can_pay_for() {
    cr!("702.189a", "500.5a", "508.1j", "511.2", "511.3", "106.4");
    question!("name-the-rule", "tla-4");
    let red = |t: &TestGame| pool(t, P0, ManaType::R);
    // The cost of attacking is paid before there is any.
    let (t, [aurelia, ..]) = firebending_attack(2);
    let attackers = |t: &TestGame| -> Vec<_> {
        crate::r_s09_common::attacks_now(t)
            .iter()
            .map(|a| a.0)
            .collect()
    };
    assert!(!attackers(&t).contains(&aurelia));
    // Azula's own ability, in the declare attackers step.
    let (mut t, [aurelia, azula, _]) = firebending_attack(3);
    assert!(attackers(&t).contains(&aurelia) && attackers(&t).contains(&azula));
    assert_eq!((t.g.turn.step, red(&t)), (Step::DeclareAttackers, 1));
    add_mana(&mut t, P0, "BC");
    activate_containing(&mut t, P0, azula, "gains menace").unwrap();
    assert_eq!(red(&t), 0);
    // Kaito's ninjutsu, once combat damage was dealt.
    let (mut t, [_, azula, _]) = firebending_attack(3);
    let kaito = t.hand(P0, "Kaito, Bane of Nightmares");
    t.advance_to(P0, Step::CombatDamage);
    t.resolve_all();
    assert_eq!(red(&t), 1);
    add_mana(&mut t, P0, "UB");
    t.answer_choose(P0, &[o(azula)]);
    activate_containing(&mut t, P0, kaito, "Ninjutsu").unwrap();
    t.resolve_all();
    assert_eq!(red(&t), 0);
    assert!(t.on_battlefield(kaito) && !t.on_battlefield(azula));
    // Conqueror's Foothold, back in the end of combat step.
    let (mut t, [.., galleon]) = firebending_attack(3);
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
    let foothold = t.named_on_battlefield("Conqueror's Foothold")[0];
    assert_ne!(foothold, galleon);
    assert_eq!(red(&t), 1);
    add_mana(&mut t, P0, "C");
    activate_containing(&mut t, P0, foothold, "then discard a card").unwrap();
    assert_eq!(red(&t), 0);
    // It's gone in the additional combat phase.
    let (mut t, _) = firebending_attack(3);
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
    assert_eq!(red(&t), 1);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(red(&t), 0);
}

#[test]
fn harmonizing_a_spell_with_a_waterbend_cost() {
    cr!("702.180a", "702.180b", "601.2b", "601.2f", "701.67b");
    ruling!(
        "Songcrafter Mage",
        "add any cost increases, then apply any cost reductions (such as the cost reduction from tapping a creature)"
    );
    question!("name-the-rule", "tla-5");
    // {1}{U}{U} and {6} of the waterbend cost, less the Mage's power 3.
    let attempt = |mana: &str, others: usize| {
        let mut t = game(&["Spirit Water Revival", "Songcrafter Mage"]);
        let revival = t.graveyard(P0, "Spirit Water Revival");
        t.answer_targets(P0, &[o(revival)]);
        let mage = t.enter(P0, "Songcrafter Mage");
        t.resolve_all();
        let crabs: Vec<_> = (0..others)
            .map(|_| t.battlefield(P0, "Shorecomber Crab"))
            .collect();
        add_mana(&mut t, P0, mana);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &[o(mage)]);
        if others > 0 {
            t.answer_choose(P0, &crabs.iter().copied().map(o).collect::<Vec<_>>());
        }
        let method = CastMethod::Keyword(KeywordKind::Harmonize);
        t.cast(P0, revival).method(method).try_go().ok()?;
        assert!(tapped(&t, mage) && crabs.iter().all(|c| tapped(&t, *c)));
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.zone(revival), Zone::Exile);
        Some(t.hand_size(P0) - hand)
    };
    assert_eq!(attempt("UUCCCC", 0), Some(7));
    // The Mage doesn't pay for {1} of the waterbend cost as well: only the spell without the
    // additional cost can be paid for.
    assert_eq!(attempt("UUCCC", 0), Some(2));
    // Other creatures do.
    assert_eq!(attempt("UUCC", 2), Some(7));
}

#[test]
fn what_solstice_revelations_finds_and_what_can_be_cast() {
    cr!("608.2g", "202.3", "601.3e", "712.6a", "712.8c", "118.8", "716.4", "113.6");
    question!("name-the-rule", "tla-8");
    const GWEN: &str = "Gwen Stacy // Ghost-Spider";
    const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";
    let resolve = |top: &[&str]| {
        let mut t = game(&["Solstice Revelations", top[0]]);
        t.lands(P0, "Mountain", 4);
        let cards = stack_library(&mut t, P0, top);
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.answer_targets(P0, &[P1.into()]);
        let from = t.asked().len();
        let spell = t.hand(P0, "Solstice Revelations");
        add_mana(&mut t, P0, "CCR");
        t.cast(P0, spell).go();
        t.resolve();
        let asked = t.asked()[from..].to_vec();
        (t, cards, asked)
    };
    // Gwen Stacy may be cast, and only as Gwen Stacy.
    let (mut t, cards, asked) = resolve(&[GWEN]);
    let methods = asked
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseCastingMethod { .. }));
    assert!(!methods);
    t.resolve_all();
    assert_eq!(name_of(&t, cards[0]), "Gwen Stacy");
    assert!(t.on_battlefield(cards[0]));
    // Ashaya isn't a land card there, and her mana value is 5.
    let (t, cards, _) = resolve(&["Ashaya, Soul of the Wild", "Shorecomber Crab"]);
    assert_eq!(t.zone(cards[0]), Zone::Hand(P0));
    assert_eq!(t.zone(cards[1]), Zone::Library(P0));
    // Lindblum is a land card.
    let (mut t, cards, _) = resolve(&[LINDBLUM, "Shorecomber Crab"]);
    t.resolve_all();
    assert_eq!(t.zone(cards[0]), Zone::Exile);
    assert!(t.on_battlefield(cards[1]));
    // Foundry Helix is cast for its additional cost.
    let (mut t, cards, _) = resolve(&["Foundry Helix"]);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.zone(cards[0]), Zone::Graveyard(P0));
    assert_eq!(t.named_on_battlefield("Mountain").len(), 3);
}

#[test]
fn diaochans_ability_when_the_combat_phases_are_skipped() {
    cr!("506.8e", "602.5", "115.3", "601.2c", "702.11b");
    question!("name-the-rule", "tla-13");
    let text = "Destroy target creature";
    let mut start = game(&[
        "Avatar Kyoshi, Earthbender",
        "Diaochan, Artful Beauty",
        "Avatar Enthusiasts",
        "Empty City Ruse",
    ]);
    let kyoshi = start.battlefield(P0, "Avatar Kyoshi, Earthbender");
    let diaochan = start.battlefield(P0, "Diaochan, Artful Beauty");
    let enthusiasts = start.battlefield(P1, "Avatar Enthusiasts");
    sorcery(&mut start, P1, "Empty City Ruse", "W", &[P0.into()]);
    let mut t = start;
    t.advance_to(P0, Step::PrecombatMain);
    let everything = vec![o(kyoshi), o(diaochan), o(enthusiasts)];
    let from = t.asked().len();
    // Both choose the same creature, one with hexproof that the ability's controller controls.
    t.answer_targets(P0, &[o(kyoshi)]);
    t.answer_targets(P1, &[o(kyoshi)]);
    activate_containing(&mut t, P0, diaochan, text).unwrap();
    for p in [P0, P1] {
        let mut offered = target_choices(&t, p, from).concat();
        offered.sort();
        let mut all = everything.clone();
        all.sort();
        assert_eq!(offered, all);
    }
    t.resolve_all();
    assert!(!t.on_battlefield(kyoshi));
    assert!(t.on_battlefield(diaochan) && t.on_battlefield(enthusiasts));
    // Not once the first main phase is over.
    for step in [Step::PostcombatMain, Step::End] {
        t.g.untap(diaochan);
        t.advance_to(P0, step);
        assert!(activate_containing(&mut t, P0, diaochan, text).is_err());
    }
}

#[test]
fn what_iroh_gives_flashback() {
    cr!("716.3a", "716.3d", "702.34a", "601.3e", "616.1", "400.7g");
    ruling!(
        "Iroh, Grand Lotus",
        "A spell cast using flashback will always be exiled afterward, whether it resolves, is countered, or leaves the stack in some other way."
    );
    interp!("cast-from-graveyard-grant-stays-on-the-spell");
    interp!("leaving-the-stack-exile-among-other-replacements");
    question!("name-the-rule", "tla-17");
    const ZANARKAND: &str = "Zanarkand, Ancient Metropolis // Lasting Fayth";
    let mut t = game(&["Iroh, Grand Lotus", ZANARKAND, "Boomerang Basics"]);
    let iroh = t.battlefield(P0, "Iroh, Grand Lotus");
    let zanarkand = t.graveyard(P0, ZANARKAND);
    let basics = t.graveyard(P0, "Boomerang Basics");
    add_mana(&mut t, P0, "GGCCCC");
    assert_eq!(t.zone(zanarkand), Zone::Graveyard(P0));
    let flashback = CastMethod::Keyword(KeywordKind::Flashback);
    assert_eq!(cast_methods(&mut t, P0, basics), [flashback.clone()]);
    let hand = t.hand_size(P0);
    t.cast(P0, basics)
        .method(flashback.clone())
        .target(iroh)
        .go();
    t.resolve_all();
    assert_eq!(t.zone(iroh), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), hand + 2);
    // The flashback that Iroh gave the card stayed on the spell though Iroh left (the published
    // answer has it put into the graveyard).
    assert_eq!(t.zone(basics), Zone::Exile);
    // Lasting Fayth is exiled too, but P0 may have it exiled as an Adventure instead, and then
    // play the land.
    for adventure in [true, false] {
        let mut t = game(&["Iroh, Grand Lotus", ZANARKAND]);
        t.battlefield(P0, "Iroh, Grand Lotus");
        let zanarkand = t.graveyard(P0, ZANARKAND);
        add_mana(&mut t, P0, "GGCCCC");
        assert_eq!(cast_methods(&mut t, P0, zanarkand), [flashback.clone()]);
        let spell = t.cast(P0, zanarkand).method(flashback.clone()).go();
        assert_eq!(name_of(&t, spell), "Lasting Fayth");
        t.answer(
            P0,
            DecisionKind::Replacement,
            Answer::Index(usize::from(!adventure)),
        );
        t.resolve_all();
        let zanarkand = t.g.current(zanarkand);
        assert_eq!(t.zone(zanarkand), Zone::Exile);
        assert_eq!(t.play_land(P0, zanarkand).is_ok(), adventure);
    }
}

#[test]
fn both_ways_to_cast_the_card_hama_exiled() {
    cr!("716.3a", "716.4", "118.9b", "202.3", "701.67a");
    interp!("cost-by-its-mana-value-is-the-spells");
    ruling!(
        "Hama, the Bloodbender",
        "You may only cast a spell this way by paying the waterbend cost."
    );
    question!("name-the-rule", "tla-19");
    const PROMISE: &str = "Promise of Aclazotz // Foul Rebirth";
    let start = |mana: &str| {
        let mut t = game(&["Hama, the Bloodbender", PROMISE]);
        let promise = t.graveyard(P1, PROMISE);
        t.answer_targets(P0, &[P1.into()]);
        t.answer_choose(P0, &[o(promise)]);
        t.enter(P0, "Hama, the Bloodbender");
        t.resolve_all();
        let promise = t.g.current(promise);
        assert_eq!(t.zone(promise), Zone::Exile);
        // Hama can't help to pay.
        let hama = t.named_on_battlefield("Hama, the Bloodbender")[0];
        tap(&mut t, hama);
        add_mana(&mut t, P0, mana);
        (t, promise)
    };
    let waterbend = CastMethod::Alternative(PERMISSION_COST);
    // Each is cast by waterbending its own mana value, 2 and 3 (the published answer has both
    // cost the 2 of the card in exile): what the card can be cast as with this much mana.
    let (promise, rebirth) = ("Promise of Aclazotz", "Foul Rebirth");
    for (mana, castable) in [
        ("C", vec![]),
        ("CC", vec![promise]),
        ("CCC", vec![promise, rebirth]),
    ] {
        let (mut t, card) = start(mana);
        let methods = cast_methods(&mut t, P0, card);
        assert_eq!(methods, vec![waterbend.clone(); castable.len()], "{mana}");
        for (way, name) in castable.into_iter().enumerate() {
            let (mut t, card) = start(mana);
            t.answer(P0, DecisionKind::Option, Answer::Index(way));
            let spell = t.cast(P0, card).method(waterbend.clone()).go();
            assert_eq!(name_of(&t, spell), name);
        }
    }
    // Not for its mana cost.
    let (mut t, card) = start("CCB");
    let methods = cast_methods(&mut t, P0, card);
    assert!(methods.iter().all(|m| *m == waterbend), "{methods:?}");
}

/// Matt Tabak of Wizards on what "its mana value" refers to there (Sept 24, 2026; the link is in
/// the register).
#[test]
fn amped_raptor_and_either_half_of_a_split_card() {
    cr!("709.3a", "709.4b", "118.9", "107.14", "608.2g");
    interp!("cost-by-its-mana-value-is-the-spells");
    ruling!(
        "Wear // Tear",
        "On the stack, a split spell that hasn't been fused has only that half's characteristics and mana value."
    );
    for (half, name, energy_left) in [(0, "Wear", 0), (1, "Tear", 1)] {
        let mut t = game(&["Amped Raptor", "Wear // Tear"]);
        let artifact = t.battlefield(P1, "Sol Ring");
        let enchantment = t.battlefield(P1, "Glorious Anthem");
        let card = t.library_top(P0, "Wear // Tear");
        let raptor = t.hand(P0, "Amped Raptor");
        add_mana(&mut t, P0, "RR");
        t.cast(P0, raptor).go();
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(half));
        t.resolve_all();
        // The card's mana value is 3 in exile, more than the two energy the Raptor gave.
        assert_eq!(
            t.zone(card),
            Zone::Graveyard(P0),
            "{name}: {}",
            t.dump_log()
        );
        assert_eq!(t.g.player(P0).counter("energy"), energy_left, "{name}");
        let left = [artifact, enchantment].map(|p| t.on_battlefield(p));
        assert_eq!(left, [name != "Wear", name != "Tear"], "{name}");
    }
}
