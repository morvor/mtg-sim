//! Target and group qualifiers of grants and pumps (`src/oracle/phrases.rs`,
//! `src/oracle/patterns/grant_grammar.rs`): "1/1 creature" (its current power and
//! toughness), "nonattacking, nonblocking", "that's attacking alone" (CR 506.5), "that
//! dealt damage this turn"; a player gaining shroud (CR 702.18a); and "~ deals ... and
//! gains ..." (one subject, two predicates).

use mtg_engine::eval::Ctx;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn assert_supported(names: &[&str]) {
    for n in names {
        let u = card(n).unsupported_text().join(" | ");
        assert!(u.is_empty(), "{n} has unsupported text: {u}");
    }
}

/// The legal choices for the first target of `source`'s `index`th activated ability.
fn ability_targets(t: &mut TestGame, source: ObjectId, index: usize) -> Vec<Entity> {
    t.g.recompute();
    let o = t.g.obj(source);
    let spec = o
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            ability::AbilityKind::Activated(x) => Some(x),
            _ => None,
        })
        .nth(index)
        .and_then(|a| a.body.targets.first().cloned())
        .expect("no targeted activated ability");
    let ctx = Ctx::new(Some(source), o.controller);
    t.g.legal_target_candidates(&spec, &ctx, source)
}

/// The legal choices for the first target of the spell `name` cast by `p`.
fn spell_targets(t: &mut TestGame, p: PlayerId, name: &str) -> Vec<Entity> {
    let spell = t.hand(p, name);
    t.g.recompute();
    let spec = t.g.spell_body(spell).targets[0].clone();
    let ctx = Ctx::new(Some(spell), p);
    t.g.legal_target_candidates(&spec, &ctx, spell)
}

#[test]
fn pendelhaven_targets_only_creatures_that_are_1_1_now() {
    cr!("115.1", "208.1");
    ruling!(
        "Pendelhaven",
        "The current power/toughness being 1/1 is a targeting requirement"
    );
    assert_supported(&["Pendelhaven", "Pendelhaven Elder"]);
    let mut t = TestGame::new(2);
    let ph = t.battlefield(P0, "Pendelhaven");
    let elf = t.battlefield(P0, "Llanowar Elves");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let pumped = t.battlefield(P1, "Llanowar Elves");
    t.g.add_counters(Entity::Object(pumped), "+1/+1", 1, None);
    let targets = ability_targets(&mut t, ph, 1);
    assert!(targets.contains(&Entity::Object(elf)));
    assert!(!targets.contains(&Entity::Object(bears)));
    assert!(!targets.contains(&Entity::Object(pumped)), "it's 2/2 now");
    // Pendelhaven Elder: each 1/1 creature you control.
    let elder = t.battlefield(P0, "Pendelhaven Elder");
    t.activate(P0, elder, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.pt(elder), (2, 3));
    assert_eq!(t.pt(elf), (2, 3));
    assert_eq!(t.pt(bears), (2, 2));
    assert_eq!(t.pt(pumped), (2, 2));
}

#[test]
fn viper_targets_a_creature_attacking_alone() {
    cr!("506.5");
    assert_supported(&["Viper, Cruel Conspirator", "Unlikely Alliance"]);
    let mut t = TestGame::new(2);
    let viper = t.battlefield(P0, "Viper, Cruel Conspirator");
    let ua = t.battlefield(P0, "Unlikely Alliance");
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Grizzly Bears");
    let idle = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.answer(
        P1,
        mtg_engine::testing::DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![(a, Entity::Player(P0))]),
    );
    let ok = t.g.run_until(10_000, |g| {
        g.turn.step == Step::DeclareAttackers && g.turn.stage == mtg_engine::turn::Stage::Priority
    });
    assert!(ok);
    let targets = ability_targets(&mut t, viper, 0);
    assert_eq!(targets, vec![Entity::Object(a)]);
    // Unlikely Alliance: nonattacking, nonblocking.
    let targets = ability_targets(&mut t, ua, 0);
    assert!(targets.contains(&Entity::Object(b)));
    assert!(targets.contains(&Entity::Object(idle)));
    assert!(!targets.contains(&Entity::Object(a)));
}

#[test]
fn executioners_swing_targets_only_creatures_that_dealt_damage() {
    cr!("115.1", "120.1");
    ruling!(
        "Executioner's Swing",
        "It doesn’t matter what the creature dealt damage to or if that damage was combat damage"
    );
    assert_supported(&["Executioner's Swing"]);
    let mut t = TestGame::new(2);
    let pinger = t.battlefield(P1, "Prodigal Pyromancer");
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert!(!spell_targets(&mut t, P0, "Executioner's Swing").contains(&Entity::Object(pinger)));
    // Noncombat damage to a player counts.
    t.activate(P1, pinger, 0, &[Entity::Player(P0)]).unwrap();
    t.resolve();
    let targets = spell_targets(&mut t, P0, "Executioner's Swing");
    assert!(targets.contains(&Entity::Object(pinger)));
    assert!(!targets.contains(&Entity::Object(bears)));
}

#[test]
fn gilded_light_you_gain_shroud() {
    cr!("702.18a");
    assert_supported(&["Gilded Light"]);
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 2);
    let s = t.hand(P0, "Gilded Light");
    t.cast(P0, s).go();
    t.resolve();
    // Neither an opponent nor you can target you.
    assert!(!spell_targets(&mut t, P1, "Lightning Bolt").contains(&Entity::Player(P0)));
    assert!(!spell_targets(&mut t, P0, "Lightning Bolt").contains(&Entity::Player(P0)));
    assert!(spell_targets(&mut t, P1, "Lightning Bolt").contains(&Entity::Player(P1)));
}

#[test]
fn ellie_deals_damage_and_gains_indestructible() {
    cr!("608.2c");
    assert_supported(&["Ellie, Vengeful Hunter"]);
    let mut t = TestGame::new(2);
    let ellie = t.battlefield(P0, "Ellie, Vengeful Hunter");
    t.battlefield(P0, "Grizzly Bears");
    t.activate(P0, ellie, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve();
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.life(P0), 18);
    assert!(t.obj_now(ellie).has_keyword(KeywordKind::Indestructible));
    assert!(!t.in_graveyard(P0, "Ellie, Vengeful Hunter"));
}

#[test]
fn browbeat_any_player_may_take_the_damage() {
    cr!("101.4", "608.2c");
    assert_supported(&["Browbeat", "Breaking Point", "Book Burning"]);
    // Nobody takes it: target player draws three cards.
    let mut t = TestGame::new(2);
    for _ in 0..5 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Browbeat");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, false);
    t.answer_yes(P1, false);
    t.cast(P0, s).target(P0).go();
    t.resolve();
    assert_eq!(t.hand_size(P0), hand - 1 + 3);
    assert_eq!(t.life(P1), 20);
    // The opponent takes 5: no cards.
    let mut t = TestGame::new(2);
    for _ in 0..5 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Browbeat");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, false);
    t.answer_yes(P1, true);
    t.cast(P0, s).target(P0).go();
    t.resolve();
    assert_eq!(t.life(P1), 15);
    assert_eq!(t.hand_size(P0), hand - 1);
}

#[test]
fn vexing_devil_is_sacrificed_if_an_opponent_takes_the_damage() {
    cr!("101.4", "603.3");
    ruling!(
        "Vexing Devil",
        "chooses whether to be dealt 4 damage, then each other opponent in turn order does the same"
    );
    assert_supported(&["Vexing Devil"]);
    for take in [true, false] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 1);
        let d = t.hand(P0, "Vexing Devil");
        t.answer_yes(P1, take);
        t.cast(P0, d).go();
        t.resolve_all();
        let on = !t.named_on_battlefield("Vexing Devil").is_empty();
        assert_eq!(on, !take);
        assert_eq!(t.life(P1), if take { 16 } else { 20 });
    }
}

#[test]
fn kitesail_skirmisher_targets_a_creature_attacking_the_same_player() {
    cr!("506.2", "508.1b");
    assert_supported(&["Kitesail Skirmisher"]);
    let mut t = TestGame::new(3);
    let k = t.battlefield(P0, "Kitesail Skirmisher");
    // Created first, so the first candidate if the target weren't restricted.
    let home = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Grizzly Bears");
    let same = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        mtg_engine::testing::DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![
            (k, Entity::Player(P1)),
            (other, Entity::Player(P2)),
            (same, Entity::Player(P1)),
        ]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
    assert!(t.obj_now(same).has_keyword(KeywordKind::Flying));
    assert!(!t.obj_now(other).has_keyword(KeywordKind::Flying));
    assert!(!t.obj_now(home).has_keyword(KeywordKind::Flying));
}

#[test]
fn ordruun_mentor_targets_a_creature_attacking_that_player() {
    cr!("506.2", "603.2");
    assert_supported(&["Ordruun Mentor"]);
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Ordruun Mentor");
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        mtg_engine::testing::DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![
            (a, Entity::Player(P1)),
            (b, Entity::Player(P2)),
        ]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
    // One trigger for each player attacked, each targeting a creature attacking them.
    assert!(t.obj_now(a).has_keyword(KeywordKind::FirstStrike));
    assert!(t.obj_now(b).has_keyword(KeywordKind::FirstStrike));
}

#[test]
fn roar_of_resistance_pumps_creatures_attacking_opponents() {
    cr!("506.2", "603.2c");
    assert_supported(&["Roar of Resistance"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Roar of Resistance");
    let a = t.battlefield(P0, "Grizzly Bears");
    let idle = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Mountain", 2);
    t.answer_yes(P0, true);
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        mtg_engine::testing::DecisionKind::Attackers,
        mtg_engine::decision::Answer::Attackers(vec![(a, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    t.resolve_all();
    assert_eq!(t.pt(a), (4, 2));
    assert_eq!(t.pt(idle), (2, 2));
}

#[test]
fn cephalid_snitch_removes_only_protection_from_black() {
    cr!("702.16a", "613.1f");
    assert_supported(&["Cephalid Snitch"]);
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Cephalid Snitch");
    // First strike, protection from black.
    let k = t.battlefield(P1, "White Knight");
    // Protection from white: a different protection ability stays.
    let b = t.battlefield(P1, "Black Knight");
    assert!(!spell_targets(&mut t, P0, "Doom Blade").contains(&Entity::Object(k)));
    t.activate(P0, s, 0, &[Entity::Object(k)]).unwrap();
    t.resolve();
    assert!(!t.obj_now(k).has_keyword(KeywordKind::Protection));
    assert!(t.obj_now(k).has_keyword(KeywordKind::FirstStrike));
    assert!(spell_targets(&mut t, P0, "Doom Blade").contains(&Entity::Object(k)));
    assert!(t.obj_now(b).has_keyword(KeywordKind::Protection));
}

#[test]
fn public_execution_weakens_the_other_creatures_of_that_player() {
    cr!("608.2c", "608.2h");
    assert_supported(&["Public Execution"]);
    let mut t = TestGame::new(3);
    let target = t.battlefield(P1, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Hill Giant");
    let other_player = t.battlefield(P2, "Hill Giant");
    let mine = t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Swamp", 6);
    let s = t.hand(P0, "Public Execution");
    t.cast(P0, s).target(target).go();
    t.resolve();
    assert!(!t.on_battlefield(target));
    assert_eq!(t.pt(theirs), (1, 3));
    assert_eq!(t.pt(other_player), (3, 3));
    assert_eq!(t.pt(mine), (3, 3));
}

#[test]
fn any_player_may_have_damage_an_earlier_players_choice_counts() {
    cr!("101.4", "608.2e");
    ruling!(
        "Vexing Devil",
        "If any of them do, you sacrifice Vexing Devil."
    );
    assert_supported(&["Browbeat", "Vexing Devil"]);
    // Browbeat: P0 (first in turn order) takes the 5 damage, P1 declines: someone did, so
    // the target doesn't draw.
    let mut t = TestGame::new(2);
    for _ in 0..5 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Browbeat");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_yes(P1, false);
    t.cast(P0, s).target(P0).go();
    t.resolve();
    assert_eq!(t.life(P0), 15);
    assert_eq!(t.hand_size(P0), hand - 1);
    // Vexing Devil with two opponents: P1 takes the 4 damage, P2 declines.
    let mut t = TestGame::new(3);
    t.lands(P0, "Mountain", 1);
    let d = t.hand(P0, "Vexing Devil");
    t.answer_yes(P1, true);
    t.answer_yes(P2, false);
    t.cast(P0, d).go();
    t.resolve_all();
    assert!(t.named_on_battlefield("Vexing Devil").is_empty());
    assert!(t.in_graveyard(P0, "Vexing Devil"));
    assert_eq!((t.life(P1), t.life(P2)), (16, 20));
}

#[test]
fn browbeat_damage_to_every_player_who_takes_it_is_one_event() {
    cr!("101.4", "603.2c", "608.2f");
    assert_supported(&["Browbeat", "Master of Barbs"]);
    // "Any player may have Browbeat deal 5 damage to them." Two opponents take it: the
    // damage is dealt to both at once (CR 101.4), one event, so Master of Barbs ("Whenever
    // one or more opponents are dealt noncombat damage, creatures you control get +1/+0
    // until end of turn.") triggers once.
    let mut t = TestGame::new(3);
    let master = t.battlefield(P0, "Master of Barbs");
    for _ in 0..5 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Mountain", 3);
    let s = t.hand(P0, "Browbeat");
    t.answer_yes(P0, false);
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.cast(P0, s).target(P0).go();
    t.resolve();
    t.settle();
    assert_eq!((t.life(P1), t.life(P2)), (15, 15));
    assert_eq!(t.stack_len(), 1, "one trigger for both opponents' damage");
    t.resolve_all();
    assert_eq!(t.pt(master), (3, 1));
}

#[test]
fn vexing_devil_with_lifelink_dealing_damage_to_two_opponents_is_one_life_gain() {
    cr!("101.4", "120.3f", "608.2f", "603.2c");
    ruling!(
        "Ajani's Pridemate",
        "The ability of Ajani's Pridemate triggers just once for each life-gaining event"
    );
    assert_supported(&["Vexing Devil", "Whip of Erebos", "Ajani's Pridemate"]);
    // Whip of Erebos gives Vexing Devil lifelink. Both opponents take the 4 damage: it's
    // dealt to them at once, so P0 gains 8 life in one event and Ajani's Pridemate ("Whenever
    // you gain life, put a +1/+1 counter on this creature.") triggers once.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Whip of Erebos");
    let pridemate = t.battlefield(P0, "Ajani's Pridemate");
    t.answer_yes(P1, true);
    t.answer_yes(P2, true);
    t.enter(P0, "Vexing Devil");
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (16, 16));
    assert_eq!(t.life(P0), 28);
    assert_eq!(t.counters(pridemate, mtg_engine::types::counters::PLUS1), 1);
}
