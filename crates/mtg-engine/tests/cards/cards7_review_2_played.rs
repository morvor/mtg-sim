//! Cards whose rendered text matches their Oracle text since work item cards7-review
//! (part 2), played: the abilities of theirs that no other test exercised.

use crate::combat2_common::{declare, legal_blocks};
use crate::structure_seed_common::subtype_ids;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, CardType, Supertype};
use mtg_engine::*;

fn set_counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
    t.g.recompute();
}

/// `name` on `p`'s battlefield with its back face up.
fn back_face(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    assert!(mtg_engine::dfc::transform(&mut t.g, id));
    t.g.recompute();
    assert_eq!(t.g.obj(id).face, FaceState::Back);
    id
}

/// The candidates `p` was last given for a target.
fn last_candidates(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .next_back()
        .expect("a target")
}

fn name_of(t: &TestGame, id: ObjectId) -> String {
    t.obj_now(id).chars.name.to_string()
}

/// The top card of `p`'s library.
fn top(t: &TestGame, p: PlayerId) -> String {
    name_of(t, *t.g.player(p).library.last().unwrap())
}

fn has(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).chars.has_keyword(k)
}

fn untapped_lands(t: &TestGame) -> usize {
    t.g.permanents()
        .filter(|o| o.is(CardType::Land) && !o.tapped)
        .count()
}

/// `p` kills `creature` with Doom Blade.
fn doom_blade(t: &mut TestGame, p: PlayerId, creature: ObjectId) {
    t.lands(p, "Swamp", 2);
    let blade = t.hand(p, "Doom Blade");
    t.cast(p, blade).target(creature).go();
    t.resolve_all();
}

// --- Double-faced cards -----------------------------------------------------------------

const TAMIYO: &str = "Tamiyo, Inquisitive Student // Tamiyo, Seasoned Scholar";

#[test]
fn tamiyo_investigates_only_when_she_attacks() {
    cr!("508.3a", "701.16a", "111.10f");
    for hers in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 2);
        let tamiyo = t.battlefield(P0, TAMIYO);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let attacker = if hers { tamiyo } else { bears };
        let made = declare(&mut t, P0, &[(attacker, Entity::Player(P1))]);
        assert_eq!(made.len(), 1);
        t.resolve_all();
        let clues = subtype_ids(&t, P0, "Clue");
        assert_eq!(clues.len(), hers as usize, "{}", t.dump_log());
        if let [clue] = clues[..] {
            assert!(t.g.obj(clue).is_token());
            let hand = t.hand_size(P0);
            t.activate(P0, clue, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            assert!(subtype_ids(&t, P0, "Clue").is_empty());
        }
    }
}

#[test]
fn tamiyos_plus_two_weakens_what_attacks_you_or_your_planeswalkers() {
    cr!("508.3a", "603.7b", "611.2a");
    let mut t = TestGame::new(3);
    let tamiyo = back_face(&mut t, P0, TAMIYO);
    set_counters(&mut t, tamiyo, counters::LOYALTY, 2);
    let [a, b, c] = [P1; 3].map(|p| t.battlefield(p, "Hill Giant"));
    let d = t.battlefield(P2, "Hill Giant");
    t.activate(P0, tamiyo, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.counters(tamiyo, counters::LOYALTY), 4);
    t.advance_to(P1, Step::BeginningOfCombat);
    let made = declare(
        &mut t,
        P1,
        &[
            (a, Entity::Player(P0)),
            (b, Entity::Object(tamiyo)),
            (c, Entity::Player(P2)),
        ],
    );
    assert_eq!(made.len(), 3);
    t.resolve_all();
    assert_eq!([a, b, c].map(|x| t.pt(x)), [(2, 3), (2, 3), (3, 3)]);
    // For every such attack, whoever's, until P0's next turn.
    t.advance_to(P2, Step::BeginningOfCombat);
    assert_eq!((t.life(P0), t.life(P2)), (18, 17));
    assert_eq!(t.counters(tamiyo, counters::LOYALTY), 2);
    assert_eq!(t.pt(a), (3, 3), "until end of turn");
    declare(&mut t, P2, &[(d, Entity::Player(P0))]);
    t.resolve_all();
    assert_eq!(t.pt(d), (2, 3));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::BeginningOfCombat);
    let made = declare(&mut t, P1, &[(a, Entity::Player(P0))]);
    assert_eq!(made.len(), 1);
    t.resolve_all();
    assert_eq!(t.pt(a), (3, 3));
}

#[test]
fn tamiyos_minus_three_adds_mana_only_for_a_green_card() {
    // It has a target (and is a loyalty ability): no mana ability, though it adds mana.
    cr!("106.3", "605.1a", "606.4");
    for (card, mana) in [("Giant Growth", 1), ("Shock", 0)] {
        let mut t = TestGame::new(2);
        let tamiyo = back_face(&mut t, P0, TAMIYO);
        set_counters(&mut t, tamiyo, counters::LOYALTY, 4);
        let c = t.graveyard(P0, card);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let theirs = t.graveyard(P1, "Opt");
        t.activate(P0, tamiyo, 1, &[Entity::Object(c)]).unwrap();
        let offered = last_candidates(&t, P0);
        assert!(offered.contains(&Entity::Object(c)));
        for other in [bears, theirs] {
            assert!(!offered.contains(&Entity::Object(other)));
        }
        assert_eq!(t.stack_len(), 1);
        assert_eq!(t.counters(tamiyo, counters::LOYALTY), 1);
        t.answer(P0, DecisionKind::Option, Answer::Index(3));
        t.resolve_all();
        assert!(t.in_hand(P0, card));
        let pool = &t.g.player(P0).mana_pool;
        assert_eq!((pool.total(), pool.count(ManaType::R)), (mana, mana));
    }
}

#[test]
fn roars_last_chapter_is_for_the_dinosaurs_you_control_as_it_resolves() {
    cr!("715.2b", "715.4", "611.2c", "702.4b", "702.19b");
    let mut t = TestGame::new(2);
    let saga = back_face(
        &mut t,
        P0,
        "Huatli, Poet of Unity // Roar of the Fifth People",
    );
    set_counters(&mut t, saga, counters::LORE, 3);
    let raptor = t.battlefield(P0, "Raptor Companion");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Raptor Companion");
    let blocker = t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    assert!(t.on_battlefield(saga), "its ability is on the stack");
    t.resolve_all();
    assert!(!t.on_battlefield(saga));
    let later = t.battlefield(P0, "Raptor Companion");
    let both = |t: &TestGame, id: ObjectId| {
        let k = [KeywordKind::DoubleStrike, KeywordKind::Trample].map(|k| has(t, id, k));
        assert_eq!(k[0], k[1]);
        k[0]
    };
    assert_eq!(
        [raptor, bears, theirs, later].map(|id| both(&t, id)),
        [true, false, false, false]
    );
    // 3 first-strike damage: 2 to the Bears, 1 to P1; then 3 more to P1.
    declare(&mut t, P0, &[(raptor, Entity::Player(P1))]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(blocker, raptor)]),
    );
    t.advance_to(P0, Step::EndOfCombat);
    assert!(!t.on_battlefield(blocker), "{}", t.dump_log());
    assert!(t.on_battlefield(raptor));
    assert_eq!(t.life(P1), 16);
    t.advance_to(P1, Step::Upkeep);
    assert!(!both(&t, raptor), "until end of turn");
}

const RUNO: &str = "Runo Stromkirk // Krothuss, Lord of the Deep";

#[test]
fn runo_puts_a_creature_card_of_yours_on_top_of_your_library() {
    cr!("115.6", "603.3d");
    for wanted in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let shock = t.graveyard(P0, "Shock");
        let theirs = t.graveyard(P1, "Hill Giant");
        t.library_top(P0, "Opt");
        t.enter(P0, RUNO);
        let chosen = if wanted {
            vec![Entity::Object(bears)]
        } else {
            vec![]
        };
        t.answer_targets(P0, &chosen);
        t.resolve_all();
        let offered = last_candidates(&t, P0);
        assert!(offered.contains(&Entity::Object(bears)));
        for other in [shock, theirs] {
            assert!(!offered.contains(&Entity::Object(other)));
        }
        assert_eq!(top(&t, P0), if wanted { "Grizzly Bears" } else { "Opt" });
        assert_eq!(t.in_graveyard(P0, "Grizzly Bears"), !wanted);
    }
}

#[test]
fn runo_transforms_only_for_a_revealed_creature_card_of_mana_value_six() {
    cr!("701.20e", "701.20a", "701.27a");
    for (card, reveal, transforms) in [
        ("Ancient Brontodon", true, true),
        ("Ancient Brontodon", false, false),
        ("Hill Giant", true, false),
        ("Planar Bridge", true, false),
    ] {
        let mut t = TestGame::new(2);
        let runo = t.battlefield(P0, RUNO);
        t.advance_to(P1, Step::Upkeep);
        t.library_top(P0, card);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, reveal);
        t.resolve_all();
        let name = if transforms {
            "Krothuss, Lord of the Deep"
        } else {
            "Runo Stromkirk"
        };
        assert_eq!(name_of(&t, runo), name, "{card} {reveal}");
        assert_eq!(top(&t, P0), card, "it stays where it is");
    }
}

#[test]
fn lightshield_array_rewards_what_attacked_this_turn() {
    cr!("603.2b", "608.2i");
    let mut t = TestGame::new(2);
    let array = back_face(&mut t, P0, "Invasion of Gobakhan // Lightshield Array");
    assert_eq!(name_of(&t, array), "Lightshield Array");
    let goblin = t.battlefield(P0, "Raging Goblin");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let plus = |t: &TestGame| [goblin, bears, giant].map(|x| t.counters(x, counters::PLUS1));
    declare(&mut t, P0, &[(goblin, Entity::Player(P1))]);
    t.advance_to(P0, Step::End);
    assert_eq!(plus(&t), [0, 0, 0]);
    t.resolve_all();
    assert_eq!(plus(&t), [1, 0, 0], "{}", t.dump_log());
    // "Your end step": not P1's, though the Giant attacked.
    t.advance_to(P1, Step::BeginningOfCombat);
    let made = declare(&mut t, P1, &[(giant, Entity::Player(P0))]);
    assert_eq!(made.len(), 1);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert_eq!(plus(&t), [1, 0, 0]);
}

const GRINDER: &str = "Brass's Tunnel-Grinder // Tecutlan, the Searing Rift";

#[test]
fn brasss_tunnel_grinder_transforms_at_the_third_bore_counter() {
    cr!("603.4", "700.11", "701.27a");
    ruling!(
        "Brass's Tunnel-Grinder // Tecutlan, the Searing Rift",
        "if you haven't descended this turn as your end step begins, the ability won't trigger at all"
    );
    for (before, descended, after) in [(0, true, 1), (2, true, 0), (2, false, 2)] {
        let mut t = TestGame::new(2);
        let g = t.battlefield(P0, GRINDER);
        set_counters(&mut t, g, "bore", before);
        // The Goblin's card goes to its owner's graveyard; Shock is no permanent card.
        let goblin = t.battlefield(if descended { P0 } else { P1 }, "Raging Goblin");
        t.lands(P0, "Mountain", 1);
        let shock = t.hand(P0, "Shock");
        t.cast(P0, shock).target(goblin).go();
        t.resolve_all();
        assert!(!t.on_battlefield(goblin));
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), descended as usize);
        t.resolve_all();
        let name = if before == 2 && descended {
            "Tecutlan, the Searing Rift"
        } else {
            "Brass's Tunnel-Grinder"
        };
        assert_eq!(name_of(&t, g), name);
        assert_eq!(t.counters(g, "bore"), after);
    }
}

const MIRROR: &str = "Heirloom Mirror // Inherited Fiend";

#[test]
fn heirloom_mirror_transforms_at_the_third_ritual_counter() {
    cr!("602.5d", "118.3", "701.27a");
    ruling!(
        "Heirloom Mirror // Inherited Fiend",
        "Heirloom Mirror will still be tapped after it transforms into Inherited Fiend unless some other effect has untapped it."
    );
    for before in [0, 2] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Swamp", 1);
        let m = t.battlefield(P0, MIRROR);
        set_counters(&mut t, m, "ritual", before);
        // Without a card to discard the cost can't be paid.
        assert!(t.activate(P0, m, 0, &[]).is_err());
        t.hand(P0, "Shock");
        t.set_step(P1, Step::PrecombatMain);
        assert!(t.activate(P0, m, 0, &[]).is_err(), "only as a sorcery");
        t.set_step(P0, Step::PrecombatMain);
        t.library_top(P0, "Forest");
        t.library_top(P0, "Opt");
        t.activate(P0, m, 0, &[]).unwrap();
        assert_eq!(t.life(P0), 19);
        assert!(t.in_graveyard(P0, "Shock"), "a cost");
        t.resolve_all();
        // The top card is drawn, the next one milled.
        assert!(t.in_hand(P0, "Opt") && t.in_graveyard(P0, "Forest"));
        let (name, ritual) = if before == 2 {
            ("Inherited Fiend", 0)
        } else {
            ("Heirloom Mirror", 1)
        };
        assert_eq!(name_of(&t, m), name);
        assert_eq!(t.counters(m, "ritual"), ritual);
        assert!(t.obj_now(m).tapped);
    }
}

#[test]
fn inherited_fiend_grows_only_if_the_card_is_still_there() {
    cr!("115.1c", "608.2b");
    let mut t = TestGame::new(2);
    let fiend = back_face(&mut t, P0, MIRROR);
    t.lands(P0, "Swamp", 6);
    let crypt = t.battlefield(P1, "Tormod's Crypt");
    let first = t.graveyard(P0, "Grizzly Bears");
    let second = t.graveyard(P1, "Hill Giant");
    let shock = t.graveyard(P1, "Shock");
    t.activate(P0, fiend, 0, &[Entity::Object(first)]).unwrap();
    let offered = last_candidates(&t, P0);
    assert!(offered.contains(&Entity::Object(second)), "a graveyard");
    assert!(!offered.contains(&Entity::Object(shock)));
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    assert_eq!(t.pt(fiend), (5, 5));
    // The Hill Giant card leaves in response: the ability doesn't resolve.
    t.activate(P0, fiend, 0, &[Entity::Object(second)]).unwrap();
    t.activate(P1, crypt, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"));
    assert_eq!(t.pt(fiend), (5, 5), "{}", t.dump_log());
}

const LILIANA: &str = "Liliana, Heretical Healer // Liliana, Defiant Necromancer";

#[test]
fn liliana_returns_a_nonlegendary_creature_card_of_mana_value_x() {
    cr!("107.3a", "202.3", "606.4");
    let mut t = TestGame::new(2);
    let l = back_face(&mut t, P0, LILIANA);
    set_counters(&mut t, l, counters::LOYALTY, 5);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let others = [
        t.graveyard(P0, "Thalia, Guardian of Thraben"),
        t.graveyard(P0, "Hill Giant"),
        t.graveyard(P0, "Mind Stone"),
        t.graveyard(P1, "Runeclaw Bear"),
    ];
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, l, 1, &[Entity::Object(bears)]).unwrap();
    let offered = last_candidates(&t, P0);
    assert!(offered.contains(&Entity::Object(bears)));
    for o in others {
        assert!(!offered.contains(&Entity::Object(o)), "{}", name_of(&t, o));
    }
    t.resolve_all();
    assert!(t.on_battlefield(bears));
    assert_eq!(t.obj_now(bears).controller, P0);
    assert_eq!(t.counters(l, counters::LOYALTY), 3);
}

#[test]
fn lilianas_emblem_gives_you_each_creature_that_died() {
    cr!("114.2", "114.4", "603.7c", "704.5i");
    let mut t = TestGame::new(2);
    let l = back_face(&mut t, P0, LILIANA);
    set_counters(&mut t, l, counters::LOYALTY, 8);
    let gone = t.battlefield(P1, "Raptor Companion");
    let mine = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    let crypt = t.battlefield(P0, "Tormod's Crypt");
    t.activate(P0, l, 2, &[]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(l), "no loyalty");
    // A creature card that has left the graveyard isn't returned.
    doom_blade(&mut t, P0, gone);
    t.activate(P0, crypt, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.in_exile("Raptor Companion"));
    for c in [mine, theirs] {
        doom_blade(&mut t, P0, c);
        assert!(!t.on_battlefield(c), "not before the end step");
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    for n in ["Grizzly Bears", "Hill Giant"] {
        let now = t.named_on_battlefield(n);
        assert_eq!(now.len(), 1, "{n}: {}", t.dump_log());
        assert_eq!(t.g.obj(now[0]).controller, P0, "{n}");
    }
    assert!(t.in_exile("Raptor Companion"));
}

// --- Other permanents -------------------------------------------------------------------

#[test]
fn saheeli_gets_energy_for_artificer_and_artifact_spells() {
    cr!("107.14", "603.2c");
    ruling!(
        "Saheeli, Radiant Creator",
        "If an effect says you get one or more {E}, you get that many energy counters."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Saheeli, Radiant Creator");
    t.lands(P0, "Mountain", 3);
    t.lands(P0, "Island", 2);
    let energy = |t: &TestGame| t.g.player(P0).counter("energy");
    // An artifact spell; an Artificer spell; neither; both, which is one spell.
    for (name, n) in [
        ("Memnite", 1),
        ("Reckless Fireweaver", 2),
        ("Raging Goblin", 2),
        ("Etherium Sculptor", 3),
    ] {
        let c = t.hand(P0, name);
        t.cast(P0, c).go();
        t.resolve_all();
        assert_eq!(energy(&t), n, "{name}");
    }
    t.set_step(P1, Step::PrecombatMain);
    let c = t.hand(P1, "Memnite");
    t.cast(P1, c).go();
    t.resolve_all();
    assert_eq!(energy(&t), 3, "an opponent's spell");
}

#[test]
fn perrie_counts_the_kinds_of_counters_among_your_permanents() {
    cr!("122.1", "122.1c", "508.3a", "608.2h");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let perrie = t.enter(P0, "Perrie, the Pulverizer");
    t.g.objects[perrie.0 as usize].summoning_sick = false;
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.resolve_all();
    assert_eq!(t.counters(bears, "shield"), 1);
    // Shield, loyalty, charge and +1/+1, however many of each; not P1's oil.
    t.battlefield(P0, "Ajani, Caller of the Pride");
    let rod = t.battlefield(P0, "Rod of Ruin");
    set_counters(&mut t, rod, counters::CHARGE, 3);
    for id in [perrie, bears] {
        set_counters(&mut t, id, counters::PLUS1, 1);
    }
    let theirs = t.battlefield(P1, "Hill Giant");
    set_counters(&mut t, theirs, "oil", 1);
    declare(&mut t, P0, &[(perrie, Entity::Player(P1))]);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.resolve_all();
    let offered = last_candidates(&t, P0);
    assert!(offered.contains(&Entity::Object(perrie)));
    assert!(!offered.contains(&Entity::Object(theirs)));
    assert_eq!(t.pt(bears), (7, 7));
    assert!(has(&t, bears, KeywordKind::Trample));
    // X doesn't change afterwards.
    set_counters(&mut t, rod, "age", 1);
    assert_eq!(t.pt(bears), (7, 7));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(bears), (3, 3));
    assert!(!has(&t, bears, KeywordKind::Trample));
    // The shield counter goes instead of the Bears.
    doom_blade(&mut t, P1, bears);
    assert!(t.on_battlefield(bears));
    assert_eq!(t.counters(bears, "shield"), 0);
}

const HELLCAT: &str = "Hellcat, Undying Vigilante";

#[test]
fn hellcat_comes_back_once_to_her_owner_with_only_haste() {
    cr!("603.10a", "400.7", "613.1f", "611.2a");
    let mut t = TestGame::new(2);
    let hellcat = t.battlefield(P0, HELLCAT);
    let control = t.battlefield(P1, "Control Magic");
    t.g.attach(control, Entity::Object(hellcat));
    t.g.recompute();
    assert_eq!(t.g.obj(hellcat).controller, P1);
    doom_blade(&mut t, P1, hellcat);
    let back = t.named_on_battlefield(HELLCAT);
    assert_eq!(back.len(), 1, "{}", t.dump_log());
    let o = t.g.obj(back[0]);
    assert_eq!(o.controller, P0, "her owner's");
    assert!(o
        .chars
        .abilities
        .iter()
        .all(|a| !matches!(a.kind, AbilityKind::Triggered(_))));
    assert!(has(&t, back[0], KeywordKind::Haste));
    assert_eq!(t.counters(back[0], counters::PLUS1), 1);
    assert_eq!(t.pt(back[0]), (3, 3));
    // She has lost the ability that brought her back.
    doom_blade(&mut t, P1, back[0]);
    assert!(t.named_on_battlefield(HELLCAT).is_empty());
    assert!(t.in_graveyard(P0, HELLCAT));
}

#[test]
fn shilgengar_returns_your_creature_cards_as_vampires_with_finality_counters() {
    cr!("118.3", "122.1h", "205.1b");
    ruling!(
        "Shilgengar, Sire of Famine",
        "If a permanent with a finality counter on it would go to a graveyard from the battlefield, exile it instead."
    );
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Shilgengar, Sire of Famine");
    t.lands(P0, "Swamp", 3);
    let angel = t.battlefield(P0, "Baneslayer Angel");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.graveyard(P0, "Shock");
    t.graveyard(P1, "Hill Giant");
    // The Angel is worth five Blood tokens, the Bears one; five aren't enough.
    for (creature, blood) in [(angel, 5), (bears, 6)] {
        t.answer_choose(P0, &[Entity::Object(creature)]);
        t.activate(P0, s, 0, &[]).unwrap();
        t.resolve_all();
        assert!(!t.on_battlefield(creature));
        assert_eq!(subtype_ids(&t, P0, "Blood").len(), blood);
        if blood == 5 {
            assert!(t.activate(P0, s, 1, &[]).is_err());
        }
    }
    t.activate(P0, s, 1, &[]).unwrap();
    t.resolve_all();
    assert!(subtype_ids(&t, P0, "Blood").is_empty());
    assert!(t.in_graveyard(P0, "Shock") && t.in_graveyard(P1, "Hill Giant"));
    for (name, sub) in [("Baneslayer Angel", "Angel"), ("Grizzly Bears", "Bear")] {
        let now = t.named_on_battlefield(name);
        assert_eq!(now.len(), 1, "{name}: {}", t.dump_log());
        assert_eq!(t.counters(now[0], "finality"), 1);
        let chars = &t.g.obj(now[0]).chars;
        assert!(chars.has_subtype("Vampire") && chars.has_subtype(sub));
    }
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    doom_blade(&mut t, P1, bears);
    assert!(t.in_exile("Grizzly Bears"));
    assert!(!t.in_graveyard(P0, "Grizzly Bears"));
}

#[test]
fn thrun_cant_be_the_target_of_opponents_nongreen_spells_and_sources() {
    cr!("115.1a", "115.1c", "105.2");
    let mut t = TestGame::new(2);
    let thrun = t.battlefield(P0, "Thrun, Breaker of Silence");
    let big = t.battlefield(P1, "Ancient Brontodon");
    t.lands(P1, "Mountain", 3);
    t.lands(P1, "Forest", 6);
    // A red spell; a green one; a red and green one is green.
    for (name, can) in [
        ("Shock", false),
        ("Giant Growth", true),
        ("Colossal Might", true),
    ] {
        let c = t.hand(P1, name);
        t.cast(P1, c).target(big).go();
        let offered = last_candidates(&t, P1);
        assert!(offered.contains(&Entity::Object(big)));
        assert_eq!(offered.contains(&Entity::Object(thrun)), can, "{name}");
        t.resolve_all();
    }
    // An ability from a colorless source, and one from a green source.
    let rod = t.battlefield(P1, "Rod of Ruin");
    t.activate(P1, rod, 0, &[Entity::Object(big)]).unwrap();
    let offered = last_candidates(&t, P1);
    assert!(offered.contains(&Entity::Object(big)));
    assert!(!offered.contains(&Entity::Object(thrun)));
    let tracker = t.battlefield(P1, "Ulvenwald Tracker");
    t.activate(
        P1,
        tracker,
        0,
        &[Entity::Object(big), Entity::Object(thrun)],
    )
    .unwrap();
    assert!(last_candidates(&t, P1).contains(&Entity::Object(thrun)));
    t.clear_answers();
    // Thrun's controller isn't an opponent.
    t.lands(P0, "Mountain", 4);
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(thrun).go();
    let rod = t.battlefield(P0, "Rod of Ruin");
    t.activate(P0, rod, 0, &[Entity::Object(thrun)]).unwrap();
}

#[test]
fn stature_cant_be_blocked_while_her_power_is_one() {
    cr!("509.1b");
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Stature, Size Shifter");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let made = declare(&mut t, P0, &[(s, Entity::Player(P1))]);
    assert_eq!(made.len(), 1);
    assert!(!legal_blocks(&mut t, &[(bears, s)]));
    set_counters(&mut t, s, counters::PLUS1, 1);
    assert!(legal_blocks(&mut t, &[(bears, s)]));
}

#[test]
fn statures_power_up_costs_her_mana_cost_less_the_turn_she_enters() {
    cr!("702.193a", "702.193b", "107.3a");
    for (now, spent) in [(true, 3), (false, 4)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 6);
        let s = t.enter(P0, "Stature, Size Shifter");
        if !now {
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
        }
        let before = untapped_lands(&t);
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        t.activate(P0, s, 0, &[]).unwrap();
        assert_eq!(before - untapped_lands(&t), spent);
        t.resolve_all();
        assert_eq!(t.counters(s, counters::PLUS1), 2);
        assert_eq!(t.pt(s), (3, 3));
        assert!(t.activate(P0, s, 0, &[]).is_err(), "only once");
    }
}

#[test]
fn viv_vision_draws_if_her_power_is_four_as_the_ability_resolves() {
    // "Whenever Viv Vision attacks, draw a card if ...": no intervening "if".
    cr!("508.3a", "603.4");
    for grows in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 1);
        let viv = t.battlefield(P0, "Viv Vision, Teen Synthezoid");
        let growth = t.hand(P0, "Giant Growth");
        declare(&mut t, P0, &[(viv, Entity::Player(P1))]);
        t.settle();
        assert_eq!(t.stack_len(), 1, "it triggers with power 2");
        if grows {
            t.cast(P0, growth).target(viv).go();
            t.resolve();
            assert_eq!(t.pt(viv), (5, 5));
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + grows as usize);
    }
}

#[test]
fn patient_naturalist_takes_a_milled_land_or_makes_a_treasure() {
    cr!("701.17a", "111.10a", "608.2c");
    for land in [true, false] {
        let mut t = TestGame::new(2);
        // A land card that was there already isn't "among the milled cards".
        let old = t.graveyard(P0, "Island");
        let second = if land { "Forest" } else { "Grizzly Bears" };
        for n in ["Shock", second, "Opt"] {
            t.library_top(P0, n);
        }
        t.enter(P0, "Patient Naturalist");
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Forest"), land, "{}", t.dump_log());
        assert_eq!(t.zone(old), Zone::Graveyard(P0));
        assert_eq!(t.graveyard_size(P0), 4 - land as usize);
        let treasures = subtype_ids(&t, P0, "Treasure");
        assert_eq!(treasures.len(), !land as usize);
        if let [treasure] = treasures[..] {
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            t.activate(P0, treasure, 0, &[]).unwrap();
            assert!(!t.on_battlefield(treasure));
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
        }
    }
}

#[test]
fn gemstone_caverns_adds_colorless_or_with_a_luck_counter_any_color() {
    cr!("605.3b", "614.15");
    for luck in [false, true] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, "Gemstone Caverns");
        if luck {
            set_counters(&mut t, c, "luck", 1);
        }
        t.answer(P0, DecisionKind::Option, Answer::Index(3));
        t.activate(P0, c, 0, &[]).unwrap();
        assert_eq!(t.stack_len(), 0);
        let pool = &t.g.player(P0).mana_pool;
        let n = [ManaType::C, ManaType::R].map(|m| pool.count(m));
        assert_eq!(n, if luck { [0, 1] } else { [1, 0] });
        assert_eq!(pool.total(), 1, "instead");
    }
}

#[test]
fn sarkhans_minus_three_is_for_players_and_planeswalkers() {
    cr!("115.1c", "120.3a", "120.3c");
    for player in [true, false] {
        let mut t = TestGame::new(2);
        let sarkhan = t.battlefield(P0, "Sarkhan, Dragonsoul");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let ajani = t.battlefield(P1, "Ajani, Caller of the Pride");
        set_counters(&mut t, ajani, counters::LOYALTY, 6);
        let target = if player {
            Entity::Player(P1)
        } else {
            Entity::Object(ajani)
        };
        t.activate(P0, sarkhan, 1, &[target]).unwrap();
        let offered = last_candidates(&t, P0);
        assert!(offered.contains(&Entity::Player(P1)));
        assert!(offered.contains(&Entity::Object(ajani)));
        assert!(!offered.contains(&Entity::Object(bears)));
        t.resolve_all();
        assert_eq!(t.counters(sarkhan, counters::LOYALTY), 2);
        let after = (t.life(P1), t.counters(ajani, counters::LOYALTY));
        assert_eq!(after, if player { (16, 6) } else { (20, 2) });
    }
}

const BRAIDS: &str = "Braids's Frightful Return";

/// P0 casts Braids's Frightful Return and starts with `chapter`, whose ability is on the
/// stack now.
fn braids(t: &mut TestGame, chapter: u32) -> ObjectId {
    t.lands(P0, "Swamp", 3);
    let c = t.hand(P0, BRAIDS);
    t.cast(P0, c).go();
    t.answer(P0, DecisionKind::Number, Answer::Number(chapter.into()));
    t.resolve();
    assert_eq!(t.counters(c, counters::LORE), chapter);
    assert_eq!(t.stack_len(), 1);
    t.g.current(c)
}

#[test]
fn braidss_first_chapter_makes_opponents_discard_only_for_a_sacrifice() {
    cr!("702.155b", "608.2d", "701.21a");
    for (creature, yes, discarded) in [(true, true, 1), (true, false, 0), (false, true, 0)] {
        let mut t = TestGame::new(3);
        let bears = creature.then(|| t.battlefield(P0, "Grizzly Bears"));
        for p in [P0, P1, P2] {
            t.hand(p, "Shock");
            t.hand(p, "Opt");
        }
        braids(&mut t, 1);
        t.answer_yes(P0, yes);
        t.resolve_all();
        let hands = [P0, P1, P2].map(|p| t.hand_size(p));
        assert_eq!(hands, [2, 2 - discarded, 2 - discarded], "{creature} {yes}");
        if let Some(b) = bears {
            assert_eq!(t.on_battlefield(b), !yes);
        }
    }
}

#[test]
fn braidss_second_chapter_alone_returns_a_creature_card() {
    cr!("702.155a", "115.1d");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    let card = t.graveyard(P0, "Grizzly Bears");
    let shock = t.graveyard(P0, "Shock");
    let theirs = t.graveyard(P1, "Runeclaw Bear");
    t.hand(P1, "Opt");
    t.answer_targets(P0, &[Entity::Object(card)]);
    let saga = braids(&mut t, 2);
    let offered = last_candidates(&t, P0);
    assert!(offered.contains(&Entity::Object(card)));
    for other in [shock, theirs, giant] {
        assert!(!offered.contains(&Entity::Object(other)));
    }
    t.resolve_all();
    assert!(t.in_hand(P0, "Grizzly Bears"));
    // Chapter I was skipped.
    assert!(t.on_battlefield(giant));
    assert_eq!(t.hand_size(P1), 1);
    assert!(t.on_battlefield(saga));
}

#[test]
fn braidss_third_chapter_costs_the_opponent_a_card_permanent_or_two_life() {
    cr!("608.2d", "701.21a", "715.4");
    for (rod, yes, sacrificed) in [
        (true, true, true),
        (true, false, false),
        (false, true, false),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P1, "Plains", 2);
        let alarm = t.hand(P1, "Raise the Alarm");
        t.cast(P1, alarm).go();
        t.resolve_all();
        let rod = rod.then(|| t.battlefield(P1, "Rod of Ruin"));
        t.answer_targets(P0, &[Entity::Player(P1)]);
        let saga = braids(&mut t, 3);
        t.answer_yes(P1, yes);
        let hand = t.hand_size(P0);
        t.resolve_all();
        // Lands and tokens can't be sacrificed for it.
        assert_eq!(subtype_ids(&t, P1, "Soldier").len(), 2);
        assert_eq!(t.named_on_battlefield("Plains").len(), 2);
        if let Some(r) = rod {
            assert_eq!(t.on_battlefield(r), !sacrificed);
        }
        assert_eq!(t.life(P1), if sacrificed { 20 } else { 18 });
        assert_eq!(t.hand_size(P0), hand + !sacrificed as usize);
        assert!(!t.on_battlefield(saga), "its last chapter");
    }
}

// --- Sorceries --------------------------------------------------------------------------

#[test]
fn the_ring_goes_south_counts_legendary_creatures_after_the_ring_tempts_you() {
    cr!("701.54a", "701.54c", "608.2c", "701.20a");
    ruling!(
        "The Ring Goes South",
        "Then your emblem gains its next ability and you choose a creature you control to become (or remain) your Ring-bearer."
    );
    // The Ring-bearer is legendary: with the Bears chosen there are two.
    for (bearer, lands) in [
        (Some("Isamaru, Hound of Konda"), 1),
        (Some("Grizzly Bears"), 2),
        (None, 0),
    ] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 4);
        t.battlefield(P0, "Planar Bridge");
        t.battlefield(P1, "Isamaru, Hound of Konda");
        if let Some(b) = bearer {
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let chosen = if b == "Grizzly Bears" { bears } else { dog };
            t.answer_choose(P0, &[Entity::Object(chosen)]);
        }
        for n in ["Swamp", "Island", "Opt", "Plains", "Shock"] {
            t.library_top(P0, n);
        }
        let size = t.library_size(P0);
        let c = t.hand(P0, "The Ring Goes South");
        t.cast(P0, c).go();
        t.resolve_all();
        let onto = ["Plains", "Island", "Swamp"].map(|n| {
            let l = t.named_on_battlefield(n);
            assert!(l.iter().all(|l| t.g.obj(*l).tapped));
            l.len()
        });
        let n = |b: bool| b as usize;
        assert_eq!(onto, [n(lands > 0), n(lands > 1), 0], "{}", t.dump_log());
        assert_eq!(t.library_size(P0), size - lands);
        // Revealed: Shock and Plains; and Opt and Island.
        assert_eq!(top(&t, P0), ["Shock", "Opt", "Swamp"][lands]);
        let mut bottom: Vec<String> = t.g.player(P0).library[..lands]
            .iter()
            .map(|id| name_of(&t, *id))
            .collect();
        bottom.sort();
        let rest: [&[&str]; 3] = [&[], &["Shock"], &["Opt", "Shock"]];
        assert_eq!(bottom, rest[lands]);
    }
}

#[test]
fn head_games_and_jesters_mask_replace_a_hand_with_cards_you_choose() {
    cr!("701.23d", "608.2c");
    for mask in [false, true] {
        let mut t = TestGame::new(2);
        t.hand(P1, "Shock");
        t.hand(P1, "Opt");
        let wanted = [
            t.library_top(P1, "Grizzly Bears"),
            t.library_top(P1, "Forest"),
        ];
        let size = t.library_size(P1);
        if mask {
            t.lands(P0, "Swamp", 1);
            let m = t.enter(P0, "Jester's Mask");
            assert!(t.g.obj(m).tapped);
            t.g.objects[m.0 as usize].tapped = false;
            t.activate(P0, m, 0, &[Entity::Player(P1)]).unwrap();
            assert!(!t.on_battlefield(m), "a cost");
        } else {
            t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, "Head Games");
            t.cast(P0, c).target(P1).go();
        }
        t.answer_choose(P0, &wanted.map(Entity::Object));
        t.resolve_all();
        // "That many cards": as many as there were in the hand, no fewer.
        let search = t
            .asked()
            .into_iter()
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { min, max, .. } if p == P0 => Some((min, max)),
                _ => None,
            })
            .next_back();
        assert_eq!(search, Some((2, 2)), "{}", t.dump_log());
        assert!(t.in_hand(P1, "Grizzly Bears") && t.in_hand(P1, "Forest"));
        assert_eq!((t.hand_size(P1), t.library_size(P1)), (2, size));
        for n in ["Shock", "Opt"] {
            assert_eq!(t.g.find_in_zone(Zone::Library(P1), n).len(), 1, "{n}");
        }
    }
}

#[test]
fn multiversal_incursion_copies_each_nontoken_creature_of_yours() {
    cr!("707.2", "707.9b", "704.5j");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 2);
    let alarm = t.hand(P0, "Raise the Alarm");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Rod of Ruin");
    t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Island", 7);
    let c = t.hand(P0, "Multiversal Incursion");
    t.cast(P0, c).go();
    t.resolve_all();
    for (name, n) in [
        ("Isamaru, Hound of Konda", 2),
        ("Grizzly Bears", 2),
        ("Rod of Ruin", 1),
        ("Hill Giant", 1),
    ] {
        let all = t.named_on_battlefield(name);
        assert_eq!(all.len(), n, "{name}: {}", t.dump_log());
        let tokens = all.iter().filter(|id| t.g.obj(**id).is_token());
        assert_eq!(tokens.count(), n - 1, "{name}");
    }
    assert_eq!(subtype_ids(&t, P0, "Soldier").len(), 2, "tokens");
    // Only the card is legendary, so both stay.
    for id in t.named_on_battlefield("Isamaru, Hound of Konda") {
        let legendary = t.g.obj(id).chars.supertypes.contains(Supertype::Legendary);
        assert_eq!(legendary, id == dog);
        assert_eq!(t.g.obj(id).controller, P0);
    }
}
