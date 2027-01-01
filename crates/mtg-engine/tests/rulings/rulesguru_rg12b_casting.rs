//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-12), in our own
//! words: casting spells with and without the keywords of CR 702 (alternative costs, the
//! zones an ability works in, cascade, suspend, foretell).

use crate::r_s01_common::{asked_since, stack_library, tokens, triggers_on_stack};
use crate::r_s02_common::{can_activate, can_attack, can_cast, can_play_land, target_candidates};
use crate::r_s04_common::spell_targets;
use crate::r_s07_common::cast_methods;
use crate::r_s17_common::name_of;
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

const FACE_DOWN: CastMethod = CastMethod::FaceDown(KeywordKind::Morph);

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn by(k: KeywordKind) -> CastMethod {
    CastMethod::Keyword(k)
}

/// Whether `p` could take the special action of exiling `card` with suspend now.
fn can_suspend(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    let suspend = Action::Special(SpecialAction::Suspend { card });
    t.g.legal_actions(p).contains(&suspend)
}

#[test]
fn a_bestowed_shieldmate_is_countered_as_a_noncreature_spell_after_its_target_died() {
    cr!("702.103b", "702.103e");
    ruling!(
        "Nyxborn Shieldmate",
        "On the stack, a spell with bestow is either a creature spell or an Aura spell."
    );
    rulesguru!(919);
    let mut t = game(&[
        "Nyxborn Shieldmate",
        "Crime Novelist",
        "Pongify",
        "An Offer You Can't Refuse",
        "Essence Scatter",
    ]);
    let novelist = t.battlefield(P0, "Crime Novelist");
    let card = t.hand(P0, "Nyxborn Shieldmate");
    add_mana(&mut t, P0, "WCC");
    let bestowed = t.cast(P0, card).method(by(KeywordKind::Bestow));
    let spell = bestowed.target(novelist).go();
    respond(&mut t, P1, "Pongify", "U", &[o(novelist)]);
    assert!(!t.on_battlefield(novelist));
    // Still an Aura spell: it becomes a creature spell only as it begins to resolve.
    assert!(!spell_targets(&mut t, P1, "Essence Scatter").contains(&o(spell)));
    respond(&mut t, P1, "An Offer You Can't Refuse", "U", &[o(spell)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Nyxborn Shieldmate"));
    assert_eq!(
        token_names(&t, P0),
        ["Ape Token", "Treasure Token", "Treasure Token"]
    );
}

#[test]
fn ramunap_excavator_doesnt_let_a_land_be_cast_face_down_from_the_graveyard() {
    cr!("702.37c", "708.4", "701.18a", "601.3");
    ruling!(
        "Tomik, Distinguished Advokist",
        "If a player finds a way to do so, Tomik’s last ability takes precedence over that permission."
    );
    rulesguru!(1087);
    for tomik in [true, false] {
        let mut t = game(&[
            "Tomik, Distinguished Advokist",
            "Ramunap Excavator",
            "Zoetic Cavern",
        ]);
        if tomik {
            t.battlefield(P1, "Tomik, Distinguished Advokist");
        }
        t.battlefield(P0, "Ramunap Excavator");
        let cavern = t.graveyard(P0, "Zoetic Cavern");
        t.lands(P0, "Wastes", 3);
        assert_eq!(cast_methods(&mut t, P0, cavern), [], "{tomik}");
        assert!(t.cast(P0, cavern).method(FACE_DOWN).try_go().is_err());
        assert_eq!(t.zone(cavern), Zone::Graveyard(P0));
        // As the land it is, it's played from there unless Tomik forbids it.
        assert_eq!(can_play_land(&mut t, P0, cavern), !tomik);
        // From the hand, morph allows it.
        let other = t.hand(P0, "Zoetic Cavern");
        assert!(can_cast(&mut t, P0, other, FACE_DOWN));
    }
}

#[test]
fn rhino_tokens_of_a_suspended_crashing_footfalls_have_no_haste() {
    cr!("702.62a", "302.6");
    rulesguru!(1089);
    let mut t = game(&["Crashing Footfalls"]);
    let card = t.hand(P0, "Crashing Footfalls");
    add_mana(&mut t, P0, "G");
    t.g.turn.priority = Some(P0);
    let suspend = Action::Special(SpecialAction::Suspend { card });
    t.g.perform_action(P0, suspend).expect("suspend");
    assert_eq!(t.counters(card, "time"), 4);
    for left in [3, 2, 1, 0] {
        assert!(tokens(&t, P0).is_empty());
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.answer_yes(P0, true);
        t.resolve_all();
        t.clear_answers();
        assert_eq!(t.counters(card, "time"), left);
    }
    // Cast in this upkeep.
    let rhinos = tokens(&t, P0);
    assert_eq!(token_names(&t, P0), ["Rhino Token"; 2]);
    t.advance_to(P0, Step::BeginningOfCombat);
    for r in &rhinos {
        assert!(!has(&mut t, *r, KeywordKind::Haste));
        assert!(!can_attack(&mut t, *r));
    }
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert!(rhinos.iter().all(|r| can_attack(&mut t, *r)));
}

#[test]
fn ardenn_gets_two_extort_triggers_from_the_creatures_there_as_its_cast() {
    cr!("702.101a", "702.101b", "603.2");
    rulesguru!(1479);
    let mut t = game(&[
        "Endrek Sahr, Master Breeder",
        "Pontiff of Blight",
        "Ardenn, Intrepid Archaeologist",
    ]);
    t.battlefield(P0, "Endrek Sahr, Master Breeder");
    t.battlefield(P0, "Pontiff of Blight");
    let ardenn = t.hand(P0, "Ardenn, Intrepid Archaeologist");
    // Mana for six extort payments.
    cast_for(&mut t, P0, ardenn, "WCCWWWWWW", &[]);
    for _ in 0..6 {
        t.answer_yes(P0, true);
    }
    let from = t.asked().len();
    t.settle();
    assert_eq!(triggers_on_stack(&t, "Extort"), 2);
    assert_eq!(waiting(&t), 3, "and Endrek Sahr's");
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Thrull Token"; 3]);
    assert_eq!(yes_no_since(&t, P0, from), 2);
    assert_eq!((t.life(P0), t.life(P1)), (22, 18));
}

#[test]
fn sakashima_entering_as_maelstrom_wanderer_doesnt_cascade() {
    cr!("702.85a", "707.2", "601.2i");
    rulesguru!(2382);
    let mut t = game(&["Sakashima of a Thousand Faces", "Maelstrom Wanderer"]);
    let original = t.battlefield(P0, "Maelstrom Wanderer");
    stack_library(&mut t, P0, &["Golden Bear", "Golden Bear"]);
    let library = t.library_size(P0);
    let sakashima = t.hand(P0, "Sakashima of a Thousand Faces");
    cast_for(&mut t, P0, sakashima, "UCCC", &[]);
    t.settle();
    assert_eq!(waiting(&t), 0);
    t.answer_choose(P0, &[o(original)]);
    t.resolve();
    assert_eq!(name_of(&t, sakashima), "Maelstrom Wanderer");
    assert!(has(&mut t, sakashima, KeywordKind::Cascade));
    assert_eq!(waiting(&t), 0);
    assert_eq!(t.library_size(P0), library);
    // Cast itself, a Wanderer does.
    let wanderer = t.hand(P0, "Maelstrom Wanderer");
    cast_for(&mut t, P0, wanderer, "GURCCCCC", &[]);
    t.settle();
    assert_eq!(waiting(&t), 2);
}

#[test]
fn a_cascaded_greathorn_cant_be_cast_for_its_mutate_cost() {
    cr!("118.9a", "702.85a", "702.140a");
    rulesguru!(3190);
    let mut t = game(&[
        "Moss Monster",
        "Call Forth the Tempest",
        "Migratory Greathorn",
    ]);
    let monster = t.battlefield(P0, "Moss Monster");
    stack_library(&mut t, P0, &["Migratory Greathorn"]);
    let tempest = t.hand(P0, "Call Forth the Tempest");
    // Mana for the mutate cost too.
    cast_for(&mut t, P0, tempest, "RRRCCCCCGCC", &[]);
    t.settle();
    assert_eq!(waiting(&t), 2);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    // It's a creature spell without a target, and no other way to cast it was offered.
    assert_eq!(
        name_of(&t, *t.g.stack.last().unwrap()),
        "Migratory Greathorn"
    );
    assert_eq!(target_candidates(&t, P0, from), Vec::<Vec<Entity>>::new());
    let choices = asked_since(&t, from).into_iter();
    let choices: Vec<_> = choices
        .filter(|(_, d)| !matches!(d, Decision::YesNo { .. }))
        .collect();
    assert!(choices.is_empty(), "{choices:?}");
    t.resolve();
    let horn = t.named_on_battlefield("Migratory Greathorn");
    assert_eq!(horn.len(), 1);
    assert_ne!(horn[0], monster);
    assert_eq!(name_of(&t, monster), "Moss Monster");
}

#[test]
fn apex_devastator_cascades_five_times_with_imoti() {
    cr!("702.85c", "702.85a");
    rulesguru!(3873);
    for (imoti, triggers) in [(true, 5), (false, 4)] {
        let mut t = game(&["Imoti, Celebrant of Bounty", "Apex Devastator"]);
        if imoti {
            t.battlefield(P0, "Imoti, Celebrant of Bounty");
        }
        let apex = t.hand(P0, "Apex Devastator");
        cast_for(&mut t, P0, apex, "GGCCCCCCCC", &[]);
        t.settle();
        assert_eq!(triggers_on_stack(&t, "Cascade"), triggers);
        assert_eq!(waiting(&t), triggers);
    }
}

#[test]
fn a_card_exiled_by_spinneret_and_spiderling_is_cast_but_not_cycled() {
    cr!("702.29a", "701.18b");
    rulesguru!(4120);
    let mut t = game(&["Lórien Revealed", "Spinneret and Spiderling"]);
    let spider = t.battlefield(P0, "Spinneret and Spiderling");
    t.g.add_counters(o(spider), "+1/+1", 3, None);
    t.lands(P0, "Island", 5);
    let card = t.library_top(P0, "Lórien Revealed");
    t.attack(&[(spider, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.zone(card), Zone::Exile);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(!can_activate(&mut t, P0, card));
    assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
    let other = t.hand(P0, "Lórien Revealed");
    assert!(can_activate(&mut t, P0, other));
}

#[test]
fn a_card_with_madness_exiled_to_pay_for_force_of_despair_isnt_discarded() {
    cr!("702.35a", "701.9a");
    rulesguru!(4182);
    let mut t = game(&["Force of Despair", "Psychotic Haze", "Zombie Infestation"]);
    t.set_step(P1, Step::PrecombatMain);
    let force = t.hand(P0, "Force of Despair");
    let haze = t.hand(P0, "Psychotic Haze");
    t.lands(P0, "Swamp", 2);
    let ways = crate::r_p102_common::alternatives(&mut t, P0, force);
    assert_eq!(ways.len(), 1, "{ways:?}");
    t.cast(P0, force).method(ways[0].clone()).go();
    t.settle();
    assert_eq!(t.zone(haze), Zone::Exile);
    assert_eq!(waiting(&t), 0);
    assert_eq!(cast_methods(&mut t, P0, haze), []);
    t.resolve_all();
    assert_eq!(t.zone(haze), Zone::Exile);
    // Discarded for a cost, it may be cast for its madness cost.
    let infestation = t.battlefield(P0, "Zombie Infestation");
    let other = t.hand(P0, "Psychotic Haze");
    let swamp = t.hand(P0, "Swamp");
    t.answer_choose(P0, &[o(other), o(swamp)]);
    crate::r_s06_common::activate_containing(&mut t, P0, infestation, "Discard two").unwrap();
    t.settle();
    assert_eq!(t.zone(other), Zone::Exile);
    assert_eq!(triggers_on_stack(&t, "Madness"), 1);
}

#[test]
fn a_foretold_caligo_skin_witch_can_be_kicked() {
    cr!("702.33a", "702.143a", "118.9d", "601.2f");
    ruling!(
        "Dream Devourer",
        "You can, however, pay additional costs, such as kicker costs."
    );
    rulesguru!(4434);
    let foretold = by(KeywordKind::Foretell);
    for (mana, kicked) in [("BBCCC", true), ("BBCC", false)] {
        let mut t = game(&["Dream Devourer", "Caligo Skin-Witch"]);
        t.battlefield(P0, "Dream Devourer");
        let witch = t.hand(P0, "Caligo Skin-Witch");
        for _ in 0..3 {
            t.hand(P1, "Golden Bear");
        }
        add_mana(&mut t, P0, "CC");
        t.g.turn.priority = Some(P0);
        let foretell = Action::Special(SpecialAction::Foretell { card: witch });
        t.g.perform_action(P0, foretell).expect("foretell");
        t.resolve_all();
        add_mana(&mut t, P0, mana);
        assert_eq!(cast_methods(&mut t, P0, witch), [], "not this turn");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        add_mana(&mut t, P0, mana);
        let hand = t.hand_size(P1);
        let from = t.asked().len();
        let witch = t.g.current(witch);
        t.cast(P0, witch).method(foretold.clone()).kicked(true).go();
        let optional = |d: &Decision| matches!(d, Decision::OptionalCost { .. });
        assert_eq!(asked_of(&t, P0, from, optional), usize::from(kicked));
        if kicked {
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
        } else {
            // The foretell cost is {B} alone.
            assert_eq!(t.g.player(P0).mana_pool.total(), 3);
        }
        t.resolve_all();
        let discarded = if kicked { 2 } else { 0 };
        assert_eq!(t.hand_size(P1), hand - discarded);
    }
}

#[test]
fn a_card_escaping_with_underworld_breach_isnt_dashed_or_evoked() {
    cr!("118.9a", "702.138a", "702.109a", "702.74a");
    ruling!(
        "Underworld Breach",
        "you can't choose to apply any other alternative costs or to cast it without paying its mana cost"
    );
    rulesguru!(5465, 6777);
    for (name, other) in [
        ("Ragavan, Nimble Pilferer", KeywordKind::Dash),
        ("Mournwhelk", KeywordKind::Evoke),
    ] {
        let mut t = game(&["Underworld Breach", name]);
        let breach = t.battlefield(P0, "Underworld Breach");
        let card = t.graveyard(P0, name);
        for _ in 0..3 {
            t.graveyard(P0, "Golden Bear");
        }
        t.lands(P0, "Swamp", 7);
        t.lands(P0, "Mountain", 7);
        assert_eq!(cast_methods(&mut t, P0, card), [by(KeywordKind::Escape)]);
        assert!(t.cast(P0, card).method(by(other)).try_go().is_err());
        assert_eq!(t.zone(card), Zone::Graveyard(P0));
        // From the hand, it's one of the two ways.
        let held = t.hand(P0, name);
        let ways = cast_methods(&mut t, P0, held);
        assert_eq!(ways, [CastMethod::Normal, by(other)]);
        assert!(t.on_battlefield(breach));
    }
}

#[test]
fn living_end_cascaded_into_under_grafdiggers_cage_returns_the_exiled_creatures() {
    cr!("702.85a", "400.7", "608.2c");
    ruling!(
        "Grafdigger's Cage",
        "If an effect exiles a card from a library and allows a player to cast it, that player may do so. The spell is cast from exile, not a library."
    );
    rulesguru!(5610);
    let mut t = game(&[
        "Grafdigger's Cage",
        "Horned Turtle",
        "Ogre Resister",
        "Deny Reality",
        "Living End",
    ]);
    let cage = t.battlefield(P1, "Grafdigger's Cage");
    let turtle = t.battlefield(P0, "Horned Turtle");
    let resister = t.graveyard(P0, "Ogre Resister");
    stack_library(&mut t, P0, &["Living End"]);
    let deny = t.hand(P0, "Deny Reality");
    cast_for(&mut t, P0, deny, "UBCCC", &[o(cage)]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(name_of(&t, *t.g.stack.last().unwrap()), "Living End");
    t.resolve();
    assert!(t.on_battlefield(cage), "Deny Reality hasn't resolved");
    assert!(t.on_battlefield(resister));
    assert_eq!(t.zone(turtle), Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(t.zone(cage), Zone::Hand(P1));
}

#[test]
fn festering_march_is_suspended_before_the_one_spell_rule_of_law_allows() {
    cr!("702.62a", "702.62c", "116.2f");
    rulesguru!(5671);
    let mut t = game(&["Rule of Law", "Festering March", "Shock"]);
    t.battlefield(P0, "Rule of Law");
    let march = t.hand(P0, "Festering March");
    let late = t.hand(P0, "Festering March");
    t.lands(P0, "Swamp", 6);
    t.lands(P0, "Mountain", 2);
    assert!(can_suspend(&mut t, P0, march));
    let suspend = Action::Special(SpecialAction::Suspend { card: march });
    t.g.perform_action(P0, suspend).expect("suspend");
    assert_eq!(t.counters(march, "time"), 3);
    assert_eq!(t.stack_len(), 0);
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // That was the turn's spell: a March that can't be cast can't be suspended either.
    assert!(!can_suspend(&mut t, P0, late));
}

#[test]
fn a_card_isnt_suspended_while_maelstrom_archangels_ability_resolves() {
    cr!("116.2f", "702.62a", "608.2g", "117.2e");
    rulesguru!(5863);
    // Suspending is an action of a player who has priority, and nobody has it while an ability
    // resolves. (RulesGuru has it possible whenever the card could be cast.)
    let mut t = game(&["Maelstrom Archangel", "Resurgent Belief"]);
    let archangel = t.battlefield(P0, "Maelstrom Archangel");
    let belief = t.hand(P0, "Resurgent Belief");
    t.lands(P0, "Plains", 2);
    assert!(can_suspend(&mut t, P0, belief), "in the main phase");
    let p1 = Entity::Player(P1);
    fight(&mut t, &[(archangel, p1)], P1, &[]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    // With priority in the combat damage step, a sorcery couldn't be cast.
    assert!(!can_suspend(&mut t, P0, belief));
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(belief)]);
    t.resolve();
    // It was cast as the ability resolved, and no action was asked for meanwhile.
    let first = asked_since(&t, from);
    let priority = |d: &Decision| matches!(d, Decision::Priority { .. });
    assert!(!first.iter().any(|(_, d)| priority(d)), "{first:?}");
    assert_eq!(t.stack_len(), 1);
    assert_eq!(name_of(&t, t.g.stack[0]), "Resurgent Belief");
    assert_eq!(t.zone(belief), Zone::Stack);
}

#[test]
fn chord_of_calling_paid_with_creatures_alone_sets_off_roiling_vortex() {
    cr!("702.51a", "603.2");
    rulesguru!(6575);
    for (creatures, life) in [(5, 15), (4, 20)] {
        let mut t = game(&["Chord of Calling", "Roiling Vortex"]);
        t.battlefield(P1, "Roiling Vortex");
        let bears: Vec<_> = (0..creatures)
            .map(|_| t.battlefield(P0, "Golden Bear"))
            .collect();
        t.lands(P0, "Forest", 5 - creatures);
        let found = t.library_top(P0, "Shorecomber Crab");
        let chord = t.hand(P0, "Chord of Calling");
        t.cast(P0, chord).x(2).go();
        assert!(bears.iter().all(|b| tapped(&t, *b)));
        t.answer_choose(P0, &[o(found)]);
        t.resolve_all();
        assert_eq!(t.life(P0), life, "{creatures} creatures");
    }
}

#[test]
fn a_rift_bolt_ragavan_exiled_is_cast_but_not_suspended() {
    cr!("702.62a", "116.2f");
    rulesguru!(6590);
    let mut t = game(&["Ragavan, Nimble Pilferer", "Rift Bolt"]);
    let ragavan = t.battlefield(P0, "Ragavan, Nimble Pilferer");
    let bolt = t.library_top(P1, "Rift Bolt");
    t.lands(P0, "Mountain", 3);
    t.attack(&[(ragavan, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(!can_suspend(&mut t, P0, bolt));
    assert_eq!(cast_methods(&mut t, P0, bolt), [CastMethod::Normal]);
    let own = t.hand(P0, "Rift Bolt");
    assert!(can_suspend(&mut t, P0, own));
}

#[test]
fn paying_the_last_life_for_angels_grace_loses_before_it_resolves() {
    cr!("704.3", "704.5a", "601.2g", "119.4");
    rulesguru!(6603);
    for life in [1, 2] {
        let mut t = game(&["Mana Confluence", "Angel's Grace"]);
        t.g.players[P0.idx()].life = life;
        t.battlefield(P0, "Mana Confluence");
        let grace = t.hand(P0, "Angel's Grace");
        t.cast(P0, grace).go();
        assert_eq!(t.life(P0), life - 1);
        assert_eq!(t.zone(grace), Zone::Stack);
        t.settle();
        assert_eq!(t.has_lost(P0), life == 1);
    }
}

#[test]
fn no_mode_of_sublime_epiphany_targets_a_foretold_card() {
    cr!("702.143b", "109.2", "115.1a");
    rulesguru!(2915);
    let mut t = game(&["Dream Devourer", "Ethereal Valkyrie", "Sublime Epiphany"]);
    t.battlefield(P0, "Dream Devourer");
    let valkyrie = t.hand(P0, "Ethereal Valkyrie");
    add_mana(&mut t, P0, "CC");
    t.g.turn.priority = Some(P0);
    let foretell = Action::Special(SpecialAction::Foretell { card: valkyrie });
    t.g.perform_action(P0, foretell).expect("foretell");
    assert_eq!(t.zone(valkyrie), Zone::Exile);
    // Only Dream Devourer's trigger is on the stack: foretelling doesn't use it.
    t.settle();
    assert_eq!((t.stack_len(), waiting(&t)), (1, 1));
    t.resolve_all();
    t.battlefield(P1, "Golden Bear");
    let epiphany = t.hand(P1, "Sublime Epiphany");
    add_mana(&mut t, P1, "UUCCCC");
    let from = t.asked().len();
    t.cast(P1, epiphany).modes(&[2, 3, 4]).go();
    let asked = asked_since(&t, from);
    let modes = asked.iter().find_map(|(_, d)| match d {
        Decision::ChooseModes { available, .. } => Some(available.clone()),
        _ => None,
    });
    // No spell and no ability to counter.
    assert_eq!(modes, Some(vec![2, 3, 4]));
    let offered = target_candidates(&t, P1, from);
    assert_eq!(offered.len(), 3, "{offered:?}");
    let card = o(t.g.current(valkyrie));
    assert!(offered.iter().all(|c| !c.contains(&card)), "{offered:?}");
}

#[test]
fn underworld_rage_hound_gets_its_counter_only_if_it_escaped() {
    cr!("702.138b", "702.138c");
    rulesguru!(1787);
    for escapes in [false, true] {
        let mut t = game(&["Too Greedily, Too Deep", "Underworld Rage-Hound"]);
        let hound = t.graveyard(P0, "Underworld Rage-Hound");
        if escapes {
            for _ in 0..3 {
                t.graveyard(P0, "Lightning Bolt");
            }
            add_mana(&mut t, P0, "RCCC");
            t.cast(P0, hound).method(by(KeywordKind::Escape)).go();
            t.resolve_all();
        } else {
            let greedily = t.hand(P0, "Too Greedily, Too Deep");
            cast_for(&mut t, P0, greedily, "BRCCCCC", &[o(hound)]);
            t.resolve_all();
        }
        assert!(t.on_battlefield(hound));
        assert!(t.obj_now(hound).is(CardType::Creature));
        assert_eq!(t.counters(hound, "+1/+1"), u32::from(escapes));
        assert_eq!(t.pt(hound), if escapes { (4, 2) } else { (3, 1) });
    }
}
