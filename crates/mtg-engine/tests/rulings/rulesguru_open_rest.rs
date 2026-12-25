//! Situations of RulesGuru's questions tagged "Unsupported answers" (docs/rulesguru/README.md), in
//! our own words: the rest of them (batch rg-01).

use crate::r_p198_common::choose_words;
use crate::r_residue_counters_common::{enter_together, obj, stack_library, supported};
use crate::r_s06_common::activate_containing;
use crate::r_s11_common::{can_turn_face_up, manifest_card, triggered_from, turn_face_up};
use crate::r_s21_common::castable;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::abilities_from;
use crate::rulesguru_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// P0's Persistent Nightmare, put onto the battlefield by Startled Awake's own ability.
fn nightmare(t: &mut TestGame) -> ObjectId {
    let card = t.graveyard(P0, "Startled Awake // Persistent Nightmare");
    add_mana(t, P0, "UUCCC");
    t.activate(P0, card, 0, &[]).unwrap();
    t.resolve_all();
    let n = t.g.current(card);
    assert_eq!(t.obj(n).chars.name.as_str(), "Persistent Nightmare");
    n
}

#[test]
fn a_merged_permanent_doesnt_transform_into_a_sorcery_face() {
    cr!("701.27e", "731.2i", "702.140a");
    rulesguru!(4357, 6031);
    supported("Moonmist");
    supported("Cloudpiercer");
    // Cloudpiercer is under Persistent Nightmare, whose other face is a sorcery. Then every
    // creature is a Human, and "Transform all Humans" does nothing to the merged permanent.
    let mut t = main_phase(2);
    let n = nightmare(&mut t);
    mutate_onto(&mut t, P0, "Cloudpiercer", "RCCC", n, false);
    assert!(has(&mut t, n, KeywordKind::Reach) && has(&mut t, n, KeywordKind::Skulk));
    choose_creature_type(&mut t, P0, "Human");
    cast_out(&mut t, P0, "Arcane Adaptation", "UCC", &[]);
    assert_eq!(types(&mut t, n), "Creature — Human Nightmare");
    cast_out(&mut t, P0, "Moonmist", "GC", &[]);
    assert!(t.on_battlefield(n));
    assert_eq!(t.obj_now(n).chars.name.as_str(), "Persistent Nightmare");
    assert_eq!(types(&mut t, n), "Creature — Human Nightmare");
    assert!(has(&mut t, n, KeywordKind::Reach) && has(&mut t, n, KeywordKind::Skulk));
    // With Arcane Adaptation there first, the Nightmare is a Human, which a mutating
    // creature spell can't target.
    let mut t = main_phase(2);
    let n = nightmare(&mut t);
    choose_creature_type(&mut t, P0, "Human");
    t.enter(P0, "Arcane Adaptation");
    t.g.recompute();
    let phoenix = t.hand(P0, "Everquill Phoenix");
    add_mana(&mut t, P0, "RCCC");
    let r = t
        .cast(P0, phoenix)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(n)
        .try_go();
    assert!(r.is_err());
}

#[test]
fn a_manifested_grist_cant_be_turned_face_up() {
    cr!("701.40b", "708.2", "704.5i");
    interp!("manifested-card-is-a-creature-card-as-it-is-on-the-battlefield");
    rulesguru!(4415);
    supported("Grist, the Hunger Tide");
    let mut t = main_phase(2);
    let grist = manifest_card(&mut t, P0, "Grist, the Hunger Tide");
    add_mana(&mut t, P0, "BGC");
    assert!(!can_turn_face_up(&mut t, P0, grist));
    assert!(!turn_face_up(&mut t, P0, grist));
    assert!(t.obj_now(grist).face_down);
    // A creature card can be turned face up.
    let bears = manifest_card(&mut t, P0, "Grizzly Bears");
    assert!(can_turn_face_up(&mut t, P0, bears));
    // Another effect turns it face up: it's a planeswalker with no loyalty counters.
    supported("Break Open");
    cast_out(&mut t, P1, "Break Open", "RC", &[obj(grist)]);
    assert!(t.in_graveyard(P0, "Grist, the Hunger Tide"));
}

#[test]
fn a_manifested_god_can_be_turned_face_up_whatever_the_devotion() {
    cr!("701.40b", "708.2");
    interp!("manifested-card-is-a-creature-card-as-it-is-on-the-battlefield");
    ruling!(
        "Soul Summons",
        "ignoring any copy effects or type-changing effects that might be applying to it"
    );
    rulesguru!(4200);
    // The card has the creature card type printed on it. That it won't be a creature once
    // it's face up, with too little devotion, doesn't matter.
    for (god, mana) in [
        ("Thassa, God of the Sea", "UCC"),
        ("Phenax, God of Deception", "UBCCC"),
    ] {
        supported(god);
        let mut t = main_phase(2);
        let card = manifest_card(&mut t, P0, god);
        add_mana(&mut t, P0, mana);
        assert!(can_turn_face_up(&mut t, P0, card), "{god}");
        assert!(turn_face_up(&mut t, P0, card), "{god}");
        let now = t.obj_now(card);
        assert!(!now.face_down, "{god}");
        assert!(!now.is(CardType::Creature), "{god}");
        assert!(now.is(CardType::Enchantment), "{god}");
    }
}

#[test]
fn a_splice_cost_counts_before_trinispheres_minimum() {
    cr!("601.2f", "702.47a", "118.8");
    ruling!("Trinisphere", "Finally, apply Trinisphere's effect");
    rulesguru!(4571);
    // {1}{U} plus the splice cost {1}{U} is four mana already.
    for (mana, ok) in [("UUC", false), ("UUCC", true)] {
        let mut t = main_phase(2);
        t.battlefield(P1, "Trinisphere");
        let first = t.hand(P0, "Dampen Thought");
        t.hand(P0, "Dampen Thought");
        add_mana(&mut t, P0, mana);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let before = t.library_size(P1);
        let r = t.cast(P0, first).target(P1).target(P1).try_go();
        if ok {
            r.unwrap();
            t.resolve_all();
            assert_eq!(before - t.library_size(P1), 8);
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
        } else {
            // The splice isn't affordable: at most the spell alone was cast, for three.
            if r.is_ok() {
                t.resolve_all();
                assert_eq!(before - t.library_size(P1), 4);
            }
        }
    }
}

#[test]
fn an_exiled_card_exiled_again_is_a_new_object_without_time_counters() {
    cr!("400.8", "122.2", "614.6", "702.62a");
    rulesguru!(4770);
    supported("Venture Forth");
    supported("Pull from Eternity");
    // Venture Forth has one time counter. Pull from Eternity would put it into its owner's
    // graveyard; Rest in Peace exiles it instead: a new object, no longer suspended.
    let mut t = main_phase(2);
    t.battlefield(P0, "Rest in Peace");
    let v = t.hand(P0, "Venture Forth");
    add_mana(&mut t, P0, "GC");
    t.g.turn.priority = Some(P0);
    t.g.perform_action(
        P0,
        mtg_engine::decision::Action::Special(mtg_engine::decision::SpecialAction::Suspend {
            card: v,
        }),
    )
    .unwrap();
    let v = t.g.current(v);
    assert_eq!(t.counters(v, "time"), 3);
    t.g.objects[v.0 as usize].counters.insert("time".into(), 1);
    cast_out(&mut t, P0, "Pull from Eternity", "W", &[obj(v)]);
    let now = t.g.current(v);
    assert_ne!(now, v);
    assert_eq!(t.zone(now), Zone::Exile);
    assert_eq!(t.counters(now, "time"), 0);
    // It isn't cast in P0's next upkeep.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Draw);
    assert_eq!(t.zone(now), Zone::Exile);
}

#[test]
fn a_copy_of_a_food_creature_becomes_three_predefined_tokens() {
    cr!("614.1a", "111.10a", "111.10b", "111.10f", "707.2");
    ruling!(
        "Academy Manufactor",
        "you will instead create that many Clue tokens, that many Food tokens, and that many Treasure tokens."
    );
    rulesguru!(4793);
    let mut t = main_phase(2);
    let brute = t.battlefield(P0, "Gingerbrute");
    t.battlefield(P0, "Academy Manufactor");
    let c = t.hand(P0, "Saheeli's Artistry");
    add_mana(&mut t, P0, "UUCCCC");
    t.cast(P0, c).modes(&[1]).target(brute).go();
    t.resolve_all();
    assert_eq!(
        token_names(&t, P0),
        ["Clue Token", "Food Token", "Treasure Token"]
    );
    for o in t.g.permanents().filter(|o| o.is_token()) {
        assert!(!o.chars.is(CardType::Creature));
    }
}

#[test]
fn a_mana_filter_can_be_paid_by_sacrificing_the_filter() {
    cr!("602.2b", "605.3a", "605.3b", "113.7a");
    rulesguru!(5148);
    // Blood Celebrant's {B} is paid with Phyrexian Tower's {B}{B}, sacrificing the Celebrant
    // itself. The mana ability still resolves: {R} for Renegade Tactics.
    let mut t = main_phase(2);
    let celebrant = t.battlefield(P0, "Blood Celebrant");
    let tower = t.battlefield(P0, "Phyrexian Tower");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let tactics = t.hand(P0, "Renegade Tactics");
    let hand = t.hand_size(P0);
    assert!(castable(&mut t, P0, tactics));
    t.answer_choose(P0, &[obj(celebrant)]);
    t.cast_with(P0, tactics, &[obj(bears)]).expect("castable");
    assert!(!t.on_battlefield(celebrant) && t.in_graveyard(P0, "Blood Celebrant"));
    assert!(t.obj_now(tower).tapped);
    assert_eq!(t.life(P0), 19);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert!(t.in_graveyard(P0, "Renegade Tactics"));
}

#[test]
fn a_filter_sacrificed_for_its_own_cost_cant_pay_the_spells_other_costs() {
    cr!("601.2g", "601.2h", "118.3", "118.8");
    supported("Collateral Damage");
    // Collateral Damage costs {R} and the sacrifice of a creature. Blood Celebrant makes the
    // {R} if Phyrexian Tower sacrifices a creature for its {B}: that takes two creatures.
    for two in [false, true] {
        let mut t = main_phase(2);
        t.battlefield(P0, "Blood Celebrant");
        t.battlefield(P0, "Phyrexian Tower");
        if two {
            t.battlefield(P0, "Grizzly Bears");
        }
        let damage = t.hand(P0, "Collateral Damage");
        assert_eq!(castable(&mut t, P0, damage), two);
        assert_eq!(t.cast(P0, damage).target(P1).try_go().is_ok(), two);
        t.resolve_all();
        // (The attempt with one creature is reversed.)
        assert_eq!(t.graveyard_size(P0), if two { 3 } else { 0 });
        assert_eq!(t.life(P0), if two { 19 } else { 20 });
        assert_eq!(t.life(P1), if two { 17 } else { 20 });
    }
}

#[test]
fn a_restarted_game_has_no_last_turn() {
    cr!("728.1", "302.6", "508.1c");
    ruling!(
        "Karn Liberated",
        "Permanents put onto the battlefield due to Karn's ability will have been under the starting controller's control continuously since the beginning of that player's first turn."
    );
    rulesguru!(5149);
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    let turtle = t.battlefield(P0, "Giant Turtle");
    // It attacked this turn, "during your last turn" of the old game.
    t.attack(&[(turtle, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let karn = t.battlefield(P0, "Karn Liberated");
    t.g.objects[karn.0 as usize]
        .counters
        .insert("loyalty".into(), 30);
    t.activate(P0, karn, 1, &[obj(turtle)]).unwrap();
    t.resolve();
    t.g.objects[karn.0 as usize].activations_this_turn.clear();
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    assert_eq!(t.g.turn.number, 1);
    let turtle = t.named_on_battlefield("Giant Turtle")[0];
    t.advance_to(P0, Step::PrecombatMain);
    let life = t.life(P1);
    t.attack(&[(turtle, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), life - 2);
}

#[test]
fn a_card_is_no_longer_encoded_on_a_creature_that_has_phased_out() {
    cr!("702.99c", "702.26b", "702.26f");
    interp!("encoding-ends-as-the-creature-phases-out");
    rulesguru!(5288);
    use mtg_engine::kw::cipher::encoded_on;
    supported("Warping Wurm");
    let mut t = main_phase(2);
    let wurm = t.battlefield(P0, "Warping Wurm");
    let own = ability_count(&mut t, wurm);
    let card = t.hand(P0, "Paranoid Delusions");
    cast_for(&mut t, P0, card, "UB", &[Entity::Player(P1)]);
    t.answer_choose(P0, &[obj(wurm)]);
    t.resolve_all();
    let card = t.g.current(card);
    assert_eq!(encoded_on(&t.g, card), Some(wurm));
    assert_eq!(ability_count(&mut t, wurm), own + 1);
    // Phasing: it phases out in P0's next untap step and in again in the one after.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(t.obj(wurm).phased_out);
    assert_eq!(encoded_on(&t.g, card), None);
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P0, false);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj(wurm).phased_out);
    // The card stays exiled, but the Wurm hasn't cipher's ability any more.
    assert_eq!(encoded_on(&t.g, card), None);
    assert!(t.in_exile("Paranoid Delusions"));
    assert_eq!(ability_count(&mut t, wurm), own);
}

#[test]
fn different_creatures_attacking_in_two_combat_phases_count_together() {
    cr!("508.1a", "602.5b");
    ruling!(
        "Windbrisk Heights",
        "you'll get to play the card if you declared three different creatures as attackers at any point in the turn. A creature declared as an attacker in two different attack phases counts only once."
    );
    rulesguru!(5507);
    supported("Minas Tirith");
    // P0's Samurai attacks alone; it's untapped and there's an additional combat phase, in
    // which another creature (or only the Samurai again) attacks.
    for (other, ok) in [(true, true), (false, false)] {
        let mut t = main_phase(2);
        let tirith = t.battlefield(P0, "Minas Tirith");
        let raiyuu = t.battlefield(P0, "Raiyuu, Storm's Edge");
        let captain = t.battlefield(P0, "Catapult Captain");
        t.attack(&[(raiyuu, Entity::Player(P1))], &[]);
        t.advance_to(P0, Step::BeginningOfCombat);
        let second = if other { captain } else { raiyuu };
        t.attack(&[(second, Entity::Player(P1))], &[]);
        t.advance_to(P0, Step::PostcombatMain);
        add_mana(&mut t, P0, "WC");
        let hand = t.hand_size(P0);
        let r = activate_containing(&mut t, P0, tirith, "Draw a card");
        assert_eq!(r.is_ok(), ok, "other creature: {other}");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + usize::from(ok));
    }
}

#[test]
fn hazezon_with_both_words_changed_wants_both_types() {
    cr!("612.1", "612.2", "205.3m");
    ruling!(
        "Hazezon Tamar",
        "Permanents that have just one of those types are unaffected."
    );
    rulesguru!(5860);
    supported("Artificial Evolution");
    let mut t = main_phase(2);
    let hazezon = t.battlefield(P0, "Hazezon Tamar");
    let spawn = t.battlefield(P0, "Elder Spawn");
    // An Elder Spawn: a Shapeshifter that's every creature type.
    let changeling = t.battlefield(P0, "Woodland Changeling");
    // A Sand Warrior isn't named any more.
    for (from, to) in [("Sand", "Elder"), ("Warrior", "Spawn")] {
        choose_words(&mut t, P0, &[from, to]);
        cast_out(&mut t, P0, "Artificial Evolution", "U", &[obj(hazezon)]);
    }
    assert!(has_text(&mut t, hazezon, "Elder Spawn"));
    cast_out(&mut t, P0, "Unsummon", "U", &[obj(hazezon)]);
    assert!(t.in_hand(P0, "Hazezon Tamar"));
    // Elder Spawn is a Spawn but not an Elder.
    assert!(t.on_battlefield(spawn));
    assert!(!t.on_battlefield(changeling));
}

#[test]
fn an_object_already_targeted_doesnt_become_a_target_again() {
    cr!("115.7a", "603.2");
    ruling!(
        "Bonecrusher Giant // Stomp",
        "If a spell targets Bonecrusher Giant more than once, its ability triggers only once."
    );
    rulesguru!(6274);
    // P1's Kolaghan's Command destroys P0's Spellskite and deals 2 damage to P0. P0 has
    // Spellskite's ability change the damage's target to Spellskite, already a target.
    let mut t = main_phase(2);
    let sanctuary = t.battlefield(P0, "Shapers' Sanctuary");
    let skite = t.battlefield(P0, "Spellskite");
    t.set_step(P1, Step::PrecombatMain);
    let command = t.hand(P1, "Kolaghan's Command");
    add_mana(&mut t, P1, "BRC");
    let spell = t
        .cast(P1, command)
        .modes(&[2, 3])
        .target(skite)
        .target(P0)
        .go();
    t.settle();
    assert_eq!(triggered_from(&t, sanctuary), 1);
    t.resolve();
    add_mana(&mut t, P0, "U");
    t.activate(P0, skite, 0, &[obj(spell)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(
        crate::r_s25_common::targets_of(&t, spell),
        [obj(skite), obj(skite)]
    );
    assert_eq!(triggered_from(&t, sanctuary), 1);
    assert_eq!(abilities_from(&t, sanctuary).len(), 0);
    // A creature that wasn't a target does become one.
    let mut t = main_phase(2);
    let sanctuary = t.battlefield(P0, "Shapers' Sanctuary");
    let skite = t.battlefield(P0, "Spellskite");
    t.set_step(P1, Step::PrecombatMain);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = cast_for(&mut t, P1, bolt, "R", &[Entity::Player(P0)]);
    add_mana(&mut t, P0, "U");
    t.activate(P0, skite, 0, &[obj(spell)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(triggered_from(&t, sanctuary), 1);
}

#[test]
fn half_a_split_card_has_only_that_halfs_color_until_it_leaves_the_stack() {
    cr!("709.3b", "709.4b", "614.12");
    ruling!(
        "Sanctifier en-Vec",
        "if you cast Order, the white half of the split card Order//Chaos, it will not be exiled as it resolves because it is not red before it goes to the graveyard."
    );
    rulesguru!(6327);
    // Ice is a blue spell; it goes to the graveyard, where the card is blue and red.
    let mut t = main_phase(2);
    let sanctifier = t.battlefield(P0, "Sanctifier en-Vec");
    t.set_step(P1, Step::PrecombatMain);
    let fire_ice = t.hand(P1, "Fire // Ice");
    add_mana(&mut t, P1, "UC");
    t.cast(P1, fire_ice)
        .method(CastMethod::Half(1))
        .target(sanctifier)
        .go();
    t.resolve_all();
    assert!(t.obj_now(sanctifier).tapped);
    assert!(t.in_graveyard(P1, "Fire // Ice"));
}

#[test]
fn lier_can_be_countered() {
    cr!("113.6", "113.6g", "701.6a");
    rulesguru!(6484);
    // "Spells can't be countered" works only while Lier is on the battlefield.
    let mut t = main_phase(2);
    let lier = t.hand(P0, "Lier, Disciple of the Drowned");
    let spell = cast_for(&mut t, P0, lier, "UUCCC", &[]);
    cast_out(&mut t, P1, "Counterspell", "UU", &[obj(spell)]);
    assert!(t.in_graveyard(P0, "Lier, Disciple of the Drowned"));
    // Once it's on the battlefield, the next one can't be.
    let mut t = main_phase(2);
    t.battlefield(P0, "Lier, Disciple of the Drowned");
    let bears = t.hand(P0, "Grizzly Bears");
    let spell = cast_for(&mut t, P0, bears, "GG", &[]);
    cast_out(&mut t, P1, "Counterspell", "UU", &[obj(spell)]);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn text_boxes_exchanged_while_face_down_stay_empty() {
    cr!("701.12h", "612.5", "708.8");
    ruling!(
        "Exchange of Words",
        "further changes to either creature’s text box won’t change the other’s text box."
    );
    rulesguru!(6574);
    // Both creatures were manifested and are turned face up after the exchange.
    let mut t = main_phase(2);
    let hermit = manifest_card(&mut t, P0, "Nightwhorl Hermit");
    let jason = manifest_card(&mut t, P0, "Jason Bright, Glowing Prophet");
    t.answer_targets(P0, &[obj(hermit), obj(jason)]);
    let e = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    add_mana(&mut t, P0, "UUCCCC");
    assert!(turn_face_up(&mut t, P0, hermit) && turn_face_up(&mut t, P0, jason));
    for (id, name) in [
        (hermit, "Nightwhorl Hermit"),
        (jason, "Jason Bright, Glowing Prophet"),
    ] {
        assert_eq!(ability_count(&mut t, id), 0, "{name}");
        assert_eq!(t.obj_now(id).chars.name.as_str(), name);
    }
    // It ends once Exchange of Words leaves the battlefield.
    cast_out(&mut t, P0, "Disenchant", "WC", &[obj(e)]);
    assert!(has(&mut t, hermit, KeywordKind::Vigilance));
    assert!(ability_count(&mut t, jason) > 0);
}
