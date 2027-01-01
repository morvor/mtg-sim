//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-12), in our own
//! words: combat damage and the keywords about it, control of attackers, ward, names that
//! stop abilities, and replaced or doubled tokens, counters and mills.

use crate::r_residue_counters_common::{dealt_to, marked};
use crate::r_s01_common::{asked_since, attack_with};
use crate::r_s02_common::{can_activate, target_candidates};
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::{crew, graveyard_names, spell_targets};
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use crate::r_s17_common::enter_transformed;
use crate::r_s24_common::controller;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::cipher::encoded_on;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const FOE: Entity = Entity::Player(P1);

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// The combat damage assignments asked of `p` since decision `from`: the amount to assign
/// and what is lethal for each blocker.
fn assignments(t: &TestGame, p: PlayerId, from: usize) -> Vec<(u32, Vec<u32>)> {
    let asked = asked_since(t, from).into_iter();
    let asked = asked.filter(|(q, _)| *q == p);
    asked
        .filter_map(|(_, d)| match d {
            Decision::AssignCombatDamage { amount, lethal, .. } => Some((amount, lethal)),
            _ => None,
        })
        .collect()
}

/// A Voidstone Gargoyle of `p`'s naming `name`.
fn gargoyle_naming(t: &mut TestGame, p: PlayerId, name: &str) {
    t.answer(p, DecisionKind::Name, Answer::Text(name.into()));
    let gargoyle = t.enter(p, "Voidstone Gargoyle");
    let named = t.obj_now(gargoyle).choices.card_name.clone();
    assert_eq!(named.as_deref(), Some(name));
}

#[test]
fn a_minotaur_gaining_first_strike_after_the_first_step_deals_damage_in_the_second() {
    cr!("702.7c", "510.4");
    rulesguru!(965);
    let mut t = game(&[
        "Elvish Archers",
        "Pensive Minotaur",
        "Rise to the Challenge",
    ]);
    let archers = t.battlefield(P0, "Elvish Archers");
    let minotaur = t.battlefield(P0, "Pensive Minotaur");
    attack_with(&mut t, &[(archers, FOE), (minotaur, FOE)]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    assert_eq!(t.life(P1), 18);
    respond(&mut t, P1, "Rise to the Challenge", "CR", &[o(minotaur)]);
    assert!(has(&mut t, minotaur, KeywordKind::FirstStrike));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(dealt_to(&t, FOE), [2, 4]);
    assert_eq!(t.life(P1), 14);
}

#[test]
fn a_stolen_attacker_returned_for_ninjutsu_goes_to_its_owners_hand() {
    cr!("702.49a", "400.3");
    rulesguru!(1097);
    let mut t = game(&["Shadow Glider", "Silver-Fur Master"]);
    let glider = t.battlefield(P1, "Shadow Glider");
    give_control(&mut t, glider, P0);
    t.g.objects[glider.0 as usize].summoning_sick = false;
    let master = t.hand(P0, "Silver-Fur Master");
    to_blockers(&mut t, &[(glider, FOE)], &[]);
    add_mana(&mut t, P0, "UB");
    activate_containing(&mut t, P0, master, "Ninjutsu").unwrap();
    assert_eq!(t.zone(glider), Zone::Hand(P1));
    t.resolve_all();
    assert!(t.on_battlefield(master));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(dealt_to(&t, FOE), [2]);
}

#[test]
fn a_creature_taken_with_a_card_encoded_on_it_casts_the_copy_for_its_new_controller() {
    cr!("702.99a", "702.99c");
    ruling!(
        "Call of the Nightwing",
        "If another player gains control of the creature, that player will control the triggered ability. That player will create a copy of the encoded card and may cast it."
    );
    rulesguru!(1654);
    let mut t = game(&[
        "The Lady of the Mountain",
        "Call of the Nightwing",
        "Bloody Betrayal",
    ]);
    let lady = t.battlefield(P0, "The Lady of the Mountain");
    let call = t.hand(P0, "Call of the Nightwing");
    cast_for(&mut t, P0, call, "UBCC", &[]);
    t.answer_choose(P0, &[o(lady)]);
    t.resolve_all();
    assert_eq!(encoded_on(&t.g, t.g.current(call)), Some(lady));
    assert_eq!(token_names(&t, P0), ["Horror Token"]);
    sorcery(&mut t, P1, "Bloody Betrayal", "RCC", &[o(lady)]);
    assert_eq!(controller(&mut t, lady), P1);
    fight(&mut t, &[(lady, Entity::Player(P0))], P0, &[]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    let from = t.asked().len();
    t.answer_yes(P1, true);
    t.resolve_all();
    assert_eq!(yes_no_since(&t, P0, from), 0);
    assert_eq!(yes_no_since(&t, P1, from), 1);
    assert_eq!(token_names(&t, P0), ["Horror Token"]);
    assert_eq!(token_names(&t, P1), ["Blood Token", "Horror Token"]);
}

#[test]
fn a_teammates_creature_isnt_one_you_control() {
    cr!("702.5a", "810.5", "109.5", "115.1b");
    rulesguru!(1781);
    let mut t = crate::r_p050_common::two_headed_giant();
    crate::r_s01_common::supported("Warbriar Blessing");
    crate::r_s01_common::supported("Nether Horror");
    t.set_step(P0, Step::PrecombatMain);
    let own = t.battlefield(P0, "Nether Horror");
    let teammates = t.battlefield(P1, "Nether Horror");
    let enemys = t.battlefield(P2, "Nether Horror");
    let blessing = t.hand(P0, "Warbriar Blessing");
    let from = t.asked().len();
    cast_for(&mut t, P0, blessing, "CG", &[o(own)]);
    assert_eq!(target_candidates(&t, P0, from), [[o(own)]]);
    // The Blessing's ability does offer the teammate's: a creature you don't control.
    let from = t.asked().len();
    t.answer_targets(P0, &[o(teammates)]);
    t.resolve();
    assert_eq!(
        target_candidates(&t, P0, from),
        [vec![o(teammates), o(enemys)]]
    );
    t.resolve_all();
    // 4 damage each: to a 4/4 (the Aura's +0/+2) and to a 4/2.
    assert!(!t.on_battlefield(own) && !t.on_battlefield(teammates));
    assert!(t.on_battlefield(enemys));
}

#[test]
fn two_instances_of_lifelink_gain_the_damage_once() {
    cr!("702.15f", "702.15b");
    rulesguru!(2614);
    let mut t = game(&["Locke Cole", "Lifelink"]);
    let locke = t.battlefield(P0, "Locke Cole");
    attach_new(&mut t, P0, "Lifelink", locke);
    fight(&mut t, &[(locke, FOE)], P1, &[]);
    assert_eq!(dealt_to(&t, FOE), [2]);
    assert_eq!(t.life(P0), 22);
}

#[test]
fn a_deathtouching_trampler_assigns_one_to_each_blocker() {
    cr!("702.2c", "702.19b", "702.2b");
    rulesguru!(3195);
    let mut t = game(&[
        "Rune of Mortality",
        "Rootbreaker Wurm",
        "Hapatra, the Desert Fang",
        "Mirror Gallery",
    ]);
    // Two legendary Hapatras stay only without the legend rule.
    t.battlefield(P1, "Mirror Gallery");
    let wurm = t.battlefield(P0, "Rootbreaker Wurm");
    attach_new(&mut t, P0, "Rune of Mortality", wurm);
    let hapatras = [
        t.battlefield(P1, "Hapatra, the Desert Fang"),
        t.battlefield(P1, "Hapatra, the Desert Fang"),
    ];
    t.settle();
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 1, 4]));
    let blocks = hapatras.map(|h| (h, wurm));
    fight(&mut t, &[(wurm, FOE)], P1, &blocks);
    t.settle();
    assert_eq!(assignments(&t, P0, from), [(6, vec![1, 1])]);
    assert_eq!(dealt_to(&t, FOE), [4]);
    assert_eq!(t.life(P1), 16);
    for c in [wurm, hapatras[0], hapatras[1]] {
        assert!(!t.on_battlefield(c), "{}", t.obj_now(c).chars.name);
    }
}

#[test]
fn a_blowgun_lets_a_trampling_tanadon_assign_all_but_one_past_tajic() {
    cr!("702.2c", "702.19b", "702.12b");
    rulesguru!(5308);
    // The Tanadon is 6/5 with the Blowgun: 1 to Tajic, though that won't destroy him, and 5
    // to the player. (RulesGuru's number for these cards leaves out the Blowgun's +1/+1.)
    let mut t = game(&[
        "Thundering Tanadon",
        "Hunter's Blowgun",
        "Tajic, Blade of the Legion",
    ]);
    let tanadon = t.battlefield(P0, "Thundering Tanadon");
    attach_new(&mut t, P0, "Hunter's Blowgun", tanadon);
    let tajic = t.battlefield(P1, "Tajic, Blade of the Legion");
    assert_eq!(t.pt(tanadon), (6, 5));
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 5]));
    fight(&mut t, &[(tanadon, FOE)], P1, &[(tajic, tanadon)]);
    t.settle();
    assert_eq!(assignments(&t, P0, from), [(6, vec![1])]);
    assert_eq!(t.life(P1), 15);
    assert!(t.on_battlefield(tajic));
    assert_eq!(marked(&t, tajic), 1);
}

#[test]
fn archetype_of_courage_leaves_double_strike_alone() {
    cr!("702.4b", "113.11");
    rulesguru!(3357);
    let mut t = game(&["Blast-Furnace Hellkite", "Archetype of Courage"]);
    let hellkite = t.battlefield(P0, "Blast-Furnace Hellkite");
    let archers = t.battlefield(P0, "Elvish Archers");
    assert!(has(&mut t, archers, KeywordKind::FirstStrike));
    t.battlefield(P1, "Archetype of Courage");
    // First strike is what the opponents' creatures lose and can't gain.
    assert!(!has(&mut t, archers, KeywordKind::FirstStrike));
    respond(&mut t, P0, "Rise to the Challenge", "CR", &[o(archers)]);
    assert_eq!(t.pt(archers), (4, 1));
    assert!(!has(&mut t, archers, KeywordKind::FirstStrike));
    attack_with(&mut t, &[(hellkite, FOE)]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    assert_eq!(t.life(P1), 15);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(dealt_to(&t, FOE), [5, 5]);
    assert_eq!(t.life(P1), 10);
}

#[test]
fn a_minus_counter_doesnt_kill_a_damaged_indestructible_chieftain() {
    cr!("702.12b", "704.5f", "704.5g");
    rulesguru!(3613);
    let mut t = game(&["Stonehoof Chieftain", "Scar"]);
    let chieftain = t.battlefield(P0, "Stonehoof Chieftain");
    let source = t.battlefield(P1, "Golden Bear");
    t.g.deal_damage(source, o(chieftain), 8, false);
    t.settle();
    assert_eq!(marked(&t, chieftain), 8);
    respond(&mut t, P1, "Scar", "R", &[o(chieftain)]);
    assert!(t.on_battlefield(chieftain));
    assert_eq!(t.pt(chieftain), (7, 7));
    // With toughness 0 it isn't destroyed but put into the graveyard all the same.
    t.g.add_counters(o(chieftain), "-1/-1", 7, None);
    t.settle();
    assert!(t.in_graveyard(P0, "Stonehoof Chieftain"));
}

#[test]
fn a_named_ninja_or_vehicle_cant_be_ninjutsued_or_crewed() {
    cr!("702.49a", "702.122a", "602.5");
    rulesguru!(3714, 6838);
    for named in ["Yuffie, Materia Hunter", "The Lunar Whale"] {
        let mut t = game(&[
            "Voidstone Gargoyle",
            "Yuffie, Materia Hunter",
            "The Lunar Whale",
            "Beluna's Gatekeeper",
        ]);
        gargoyle_naming(&mut t, P1, named);
        let yuffie = t.hand(P0, "Yuffie, Materia Hunter");
        let whale = t.battlefield(P0, "The Lunar Whale");
        let keeper = t.battlefield(P0, "Beluna's Gatekeeper");
        let bear = t.battlefield(P0, "Golden Bear");
        // Each name stops the ability of its own card alone.
        let yuffie_named = named == "Yuffie, Materia Hunter";
        t.lands(P0, "Mountain", 2);
        to_blockers(&mut t, &[(keeper, FOE)], &[]);
        assert_eq!(can_activate(&mut t, P0, yuffie), !yuffie_named);
        assert_eq!(can_activate(&mut t, P0, whale), yuffie_named);
        assert_eq!(crew(&mut t, P0, whale, &[bear]), yuffie_named);
    }
}

#[test]
fn an_ogre_gaining_protection_after_being_blocked_stays_blocked_by_the_eidolon() {
    cr!("702.16e", "702.16f", "509.1h");
    rulesguru!(4172);
    let mut t = game(&["Incurable Ogre", "Eidolon of Obstruction", "Sejiri Shelter"]);
    let ogre = t.battlefield(P0, "Incurable Ogre");
    let eidolon = t.battlefield(P1, "Eidolon of Obstruction");
    to_blockers(&mut t, &[(ogre, FOE)], &[(eidolon, ogre)]);
    // White is the first of the colors.
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    respond(&mut t, P0, "Sejiri Shelter", "CW", &[o(ogre)]);
    assert!(has(&mut t, ogre, KeywordKind::Protection));
    t.advance_to(P0, Step::EndOfCombat);
    assert!(t.on_battlefield(ogre));
    assert_eq!(marked(&t, ogre), 0);
    assert!(!t.on_battlefield(eidolon));
    assert_eq!(t.life(P1), 20);
}

#[test]
fn ward_triggers_as_swerve_makes_its_creature_the_target() {
    cr!("702.21a", "115.7a");
    rulesguru!(4330);
    for pays in [false, true] {
        let mut t = game(&["Generous Gift", "Ogre Resister", "Swerve"]);
        let resister = t.battlefield(P1, "Ogre Resister");
        let slabhorn = enter_transformed(&mut t, P1, "Invasion of Pyrulea");
        assert_eq!(t.obj_now(slabhorn).chars.name, "Gargantuan Slabhorn");
        t.resolve_all();
        let gift = t.hand(P0, "Generous Gift");
        cast_for(&mut t, P0, gift, "WCC", &[o(resister)]);
        let swerve = t.hand(P1, "Swerve");
        cast_for(&mut t, P1, swerve, "UR", &[o(gift)]);
        t.settle();
        assert_eq!(waiting(&t), 0);
        t.answer_targets(P1, &[o(slabhorn)]);
        t.resolve();
        assert_eq!(waiting(&t), 1, "ward");
        add_mana(&mut t, P0, "CC");
        t.answer_yes(P0, pays);
        t.resolve_all();
        assert_eq!(t.on_battlefield(slabhorn), !pays);
        assert!(t.on_battlefield(resister));
        assert_eq!(tokens_of(&t, P1), usize::from(pays));
    }
}

fn tokens_of(t: &TestGame, p: PlayerId) -> usize {
    crate::r_s01_common::tokens(t, p).len()
}

#[test]
fn adrix_and_nev_double_each_survivor_of_a_cumulative_upkeep() {
    cr!("702.24a", "614.1a");
    rulesguru!(4331);
    let mut t = game(&["Varchild's War-Riders", "Adrix and Nev, Twincasters"]);
    let riders = t.battlefield(P0, "Varchild's War-Riders");
    t.g.add_counters(o(riders), "age", 1, None);
    t.battlefield(P1, "Adrix and Nev, Twincasters");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.counters(riders, "age"), 2);
    assert!(t.on_battlefield(riders));
    assert_eq!(token_names(&t, P1), ["Survivor Token"; 4]);
    assert_eq!(tokens_of(&t, P0), 0);
}

#[test]
fn a_dashed_berserker_taken_by_another_player_returns_to_its_owners_hand() {
    cr!("702.109a", "400.3", "603.7g");
    rulesguru!(4468);
    let mut t = game(&["Lightning Berserker", "Grab the Reins"]);
    let card = t.hand(P0, "Lightning Berserker");
    add_mana(&mut t, P0, "R");
    let dash = CastMethod::Keyword(KeywordKind::Dash);
    t.cast(P0, card).method(dash).go();
    t.resolve_all();
    let berserker = t.g.current(card);
    attack_with(&mut t, &[(berserker, FOE)]);
    let reins = t.hand(P1, "Grab the Reins");
    add_mana(&mut t, P1, "RCCC");
    t.cast(P1, reins).modes(&[0]).target(berserker).go();
    t.resolve();
    assert_eq!(controller(&mut t, berserker), P1);
    t.advance_to(P0, Step::End);
    t.settle();
    // The ability is P0's, who cast the spell for its dash cost.
    assert_eq!(waiting(&t), 1);
    assert_eq!(t.obj(*t.g.stack.last().unwrap()).controller, P0);
    assert_eq!(controller(&mut t, berserker), P1);
    t.resolve_all();
    assert_eq!(t.zone(berserker), Zone::Hand(P0));
}

#[test]
fn a_creature_with_protection_from_multicolored_dies_to_its_own_damage() {
    cr!("702.16e", "120.1");
    rulesguru!(4640);
    let mut t = game(&["Enemy of the Guildpact", "Solar Blaze"]);
    let enemy = t.battlefield(P0, "Enemy of the Guildpact");
    sorcery(&mut t, P1, "Solar Blaze", "RWCC", &[]);
    assert!(!t.on_battlefield(enemy));
    assert!(t.in_graveyard(P0, "Enemy of the Guildpact"));
}

#[test]
fn darkblast_is_dredged_with_three_cards_left_though_bruvac_doubles_the_mill() {
    cr!("702.52a", "702.52b", "701.17b");
    rulesguru!(4834);
    // Dredge needs the three cards it names in the library; Bruvac then makes it six, of
    // which she mills as many as she can. (RulesGuru has it need six.)
    for (cards, dredges) in [(3, true), (2, false)] {
        let mut t = game(&["Bruvac the Grandiloquent", "Darkblast"]);
        t.battlefield(P1, "Bruvac the Grandiloquent");
        let darkblast = t.graveyard(P0, "Darkblast");
        t.advance_to(P1, Step::Upkeep);
        let library = vec!["Forest"; cards];
        crate::r_p189_common::set_library(&mut t, P0, &library);
        t.advance_to(P0, Step::Upkeep);
        let hand = t.hand_size(P0);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::Draw);
        assert_eq!(yes_no_since(&t, P0, from), usize::from(dredges));
        assert_eq!(t.hand_size(P0), hand + 1);
        if dredges {
            assert_eq!(t.zone(darkblast), Zone::Hand(P0));
            assert_eq!(t.library_size(P0), 0);
            assert_eq!(graveyard_names(&t, P0), ["Forest"; 3]);
        } else {
            assert_eq!(t.zone(darkblast), Zone::Graveyard(P0));
            assert_eq!(t.library_size(P0), cards - 1);
        }
        assert!(!t.has_lost(P0));
    }
}

#[test]
fn vorinclex_doubles_the_poison_of_each_infecting_creature() {
    cr!("702.90b", "120.3b", "614.1a");
    rulesguru!(6360);
    let mut t = game(&["Vorinclex, Monstrous Raider", "Plague Stinger"]);
    t.battlefield(P0, "Vorinclex, Monstrous Raider");
    let stingers = [
        t.battlefield(P0, "Plague Stinger"),
        t.battlefield(P0, "Plague Stinger"),
    ];
    fight(&mut t, &stingers.map(|s| (s, FOE)), P1, &[]);
    assert_eq!(t.g.player(P1).poison(), 4);
    assert_eq!(t.life(P1), 20);
}
