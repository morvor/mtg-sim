//! Structure-coverage tests (item `verified-gap-1`, half B), spells, part 2: counterspells,
//! removal and combat tricks whose structures alone kept two or more round-trip cards
//! from being verified. One card is tested per structure (its other cards share it); each
//! test names its card and checks what its text says.

use super::vg1b_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

/// Puts `name` in P1's hand and casts it during P1's main phase, paid with the lands
/// `pay` adds (and `extra` more Wastes); returns the spell. P0 then gets priority.
fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity], extra: usize) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let c = pay(t, P1, name);
    t.lands(P1, "Wastes", extra);
    for e in targets {
        t.answer_targets(P1, &[*e]);
    }
    t.cast(P1, c).go()
}

/// P1 attacks P0 with `attacker`, P0 blocks it with `blocker`; the game stops in P1's
/// declare blockers step, blocks declared, P0 about to act.
fn blocked(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    t.set_step(P1, Step::PrecombatMain);
    declare(t, &[(attacker, Entity::Player(P0))]);
    block(t, P0, &[(blocker, attacker)]);
    t.advance_to(P1, Step::DeclareBlockers);
    t.resolve_all();
}

// ---------------------------------------------------------------------------
// Counterspells
// ---------------------------------------------------------------------------

#[test]
fn counter_target_spell_of_a_kind() {
    cr!("701.6a", "115.1", "105.2b");
    // Neutralizing Blast: "Counter target multicolored spell." / Envelop: "Counter target
    // sorcery spell."
    rows(
        &[
            ("Neutralizing Blast", "Lightning Helix", "Lightning Bolt"),
            ("Envelop", "Divination", "Lightning Bolt"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            // A sorcery goes first (it needs an empty stack).
            let (spell, other) = if name == "Envelop" {
                let s = p1_casts(&mut t, right, &[], 0);
                (s, p1_casts(&mut t, wrong, &[Entity::Player(P0)], 0))
            } else {
                let o = p1_casts(&mut t, wrong, &[Entity::Player(P0)], 0);
                (p1_casts(&mut t, right, &[Entity::Player(P0)], 0), o)
            };
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(spell).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(spell)], "not the {wrong}");
            assert!(!ch.contains(&obj(other)));
            t.resolve();
            assert!(t.in_graveyard(P1, right), "countered");
            t.resolve_all();
            assert_eq!(t.life(P0), 17, "the {wrong} still resolved");
        },
    );
}

#[test]
fn counter_target_artifact_or_creature_spell_unless_its_controller_pays_four() {
    cr!("701.6a", "118.12a", "115.1");
    // Scatter Ray: "Counter target artifact or creature spell unless its controller pays
    // {4}."
    supported("Scatter Ray");
    // P1 can't pay: countered.
    let mut t = TestGame::new(2);
    let bears = p1_casts(&mut t, "Grizzly Bears", &[], 0);
    let c = pay(&mut t, P0, "Scatter Ray");
    t.cast(P0, c).target(bears).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    // P1 pays {4}: it resolves.
    let mut t = TestGame::new(2);
    let bears = p1_casts(&mut t, "Grizzly Bears", &[], 4);
    t.answer_yes(P1, true);
    let c = pay(&mut t, P0, "Scatter Ray");
    t.cast(P0, c).target(bears).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1, "paid");
    // An instant isn't a legal target.
    let mut t = TestGame::new(2);
    p1_casts(&mut t, "Lightning Bolt", &[Entity::Player(P0)], 0);
    let c = pay(&mut t, P0, "Scatter Ray");
    assert!(
        t.cast(P0, c).try_go().is_err(),
        "no artifact or creature spell"
    );
}

#[test]
fn counter_unless_pays_and_exile_it() {
    cr!("701.6a", "118.12a", "614.1a");
    // No More Lies: "Counter target spell unless its controller pays {3}. If that spell is
    // countered this way, exile it instead of putting it into its owner's graveyard."
    supported("No More Lies");
    let mut t = TestGame::new(2);
    let bolt = p1_casts(&mut t, "Lightning Bolt", &[Entity::Player(P0)], 0);
    let c = pay(&mut t, P0, "No More Lies");
    t.cast(P0, c).target(bolt).go();
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile, "exiled instead");
    assert!(!t.in_graveyard(P1, "Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
}

#[test]
fn counter_target_spell_then_loot() {
    cr!("701.6a", "121.1", "701.9a");
    // Refute: "Counter target spell. Draw a card, then discard a card."
    supported("Refute");
    let mut t = TestGame::new(2);
    let bolt = p1_casts(&mut t, "Lightning Bolt", &[Entity::Player(P0)], 0);
    let keep = t.hand(P0, "Grizzly Bears");
    let toss = t.hand(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(toss)]);
    let c = pay(&mut t, P0, "Refute");
    t.cast(P0, c).target(bolt).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.zone(toss), Zone::Graveyard(P0));
    assert_eq!(t.zone(keep), Zone::Hand(P0));
    assert_eq!(t.hand_size(P0), 2, "two + one drawn - one discarded");
}

#[test]
fn choose_one_or_both_counter_and_or_loot() {
    cr!("700.2a", "701.6a", "121.1");
    // Artistic Refusal: "Choose one or both — • Counter target spell. • Draw two cards,
    // then discard a card."
    supported("Artistic Refusal");
    let mut t = TestGame::new(2);
    let bolt = p1_casts(&mut t, "Lightning Bolt", &[Entity::Player(P0)], 0);
    let toss = t.hand(P0, "Hill Giant");
    t.answer_choose(P0, &[obj(toss)]);
    let c = pay(&mut t, P0, "Artistic Refusal");
    t.cast(P0, c).modes(&[0, 1]).target(bolt).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.zone(toss), Zone::Graveyard(P0));
    assert_eq!(t.hand_size(P0), 2, "one + two drawn - one");
    // Only the second mode: nothing to counter needed.
    let mut t = TestGame::new(2);
    let c = pay(&mut t, P0, "Artistic Refusal");
    t.cast(P0, c).modes(&[1]).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1);
    assert_eq!(t.graveyard_size(P0), 2, "the discarded card and the spell");
}

// ---------------------------------------------------------------------------
// Modal spells
// ---------------------------------------------------------------------------

#[test]
fn choose_one_gain_life_or_prevent_damage_to_a_creature() {
    cr!("700.2a", "119.3", "615.7");
    // Recuperate: "Choose one — • You gain 6 life. • Prevent the next 6 damage that would
    // be dealt to target creature this turn."
    supported("Recuperate");
    let mut t = TestGame::new(2);
    let c = pay(&mut t, P0, "Recuperate");
    t.cast(P0, c).modes(&[0]).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 26);
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let c = pay(&mut t, P0, "Recuperate");
    t.cast(P0, c).modes(&[1]).target(bears).go();
    t.resolve_all();
    cast_resolve(&mut t, P1, "Lightning Bolt", &[obj(bears)]);
    assert!(t.on_battlefield(bears));
    assert_eq!(damage(&t, bears), 0, "3 of the next 6 prevented");
    cast_resolve(&mut t, P1, "Lightning Bolt", &[obj(bears)]);
    assert_eq!(damage(&t, bears), 0, "the other 3");
    cast_resolve(&mut t, P1, "Lightning Bolt", &[obj(bears)]);
    assert!(!t.on_battlefield(bears), "the shield is used up");
}

#[test]
fn choose_one_damage_to_a_flyer_or_destroy_an_artifact() {
    cr!("700.2a", "115.1", "701.8a");
    // Tangletrap: "Choose one — • ~ deals 5 damage to target creature with flying.
    // • Destroy target artifact."
    supported("Tangletrap");
    let mut t = TestGame::new(2);
    let djinn = t.battlefield(P1, "Mahamoti Djinn");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let ring = t.battlefield(P1, "Sol Ring");
    let c = pay(&mut t, P0, "Tangletrap");
    t.cast(P0, c).modes(&[0]).target(djinn).go();
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(ch.contains(&obj(djinn)) && !ch.contains(&obj(bears)));
    t.resolve_all();
    assert_eq!(damage(&t, djinn), 5, "5 damage to a 5/6");
    let c = pay(&mut t, P0, "Tangletrap");
    t.cast(P0, c).modes(&[1]).target(ring).go();
    t.resolve_all();
    assert!(!t.on_battlefield(ring));
    assert!(t.on_battlefield(bears));
}

#[test]
fn choose_one_return_a_creature_card_or_two_of_a_type() {
    cr!("700.2a", "115.1");
    // Ghoulcaller's Chant: "Choose one — • Return target creature card from your
    // graveyard to your hand. • Return two target Zombie cards from your graveyard to your
    // hand."
    supported("Ghoulcaller's Chant");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let land = t.graveyard(P0, "Forest");
    let c = pay(&mut t, P0, "Ghoulcaller's Chant");
    t.cast(P0, c).modes(&[0]).target(bears).go();
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(land)));
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Hand(P0));
    let mut t = TestGame::new(2);
    let z1 = t.graveyard(P0, "Walking Corpse");
    let z2 = t.graveyard(P0, "Walking Corpse");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let c = pay(&mut t, P0, "Ghoulcaller's Chant");
    t.cast(P0, c).modes(&[1]).target(z1).target(z2).go();
    let ch = target_choices(&t, P0).pop().unwrap();
    assert!(!ch.contains(&obj(bears)), "not a Zombie");
    t.resolve_all();
    assert_eq!(t.zone(z1), Zone::Hand(P0));
    assert_eq!(t.zone(z2), Zone::Hand(P0));
}

// ---------------------------------------------------------------------------
// Destroy / exile
// ---------------------------------------------------------------------------

#[test]
fn destroy_two_target_nonblack_creatures_you_lose_five() {
    cr!("701.8a", "115.1", "119.3");
    // Reckless Spite: "Destroy two target nonblack creatures. You lose 5 life."
    supported("Reckless Spite");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    let black = t.battlefield(P1, "Walking Corpse");
    let c = pay(&mut t, P0, "Reckless Spite");
    t.cast(P0, c).target(a).target(b).go();
    for ch in target_choices(&t, P0) {
        assert!(!ch.contains(&obj(black)), "black");
    }
    t.resolve_all();
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert!(t.on_battlefield(black));
    assert_eq!(t.life(P0), 15);
}

#[test]
fn destroy_all_nonartifact_creatures() {
    cr!("701.8a");
    // Organic Extinction: "Destroy all nonartifact creatures."
    supported("Organic Extinction");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    let thopter = t.battlefield(P1, "Ornithopter");
    cast_resolve(&mut t, P0, "Organic Extinction", &[]);
    assert!(!t.on_battlefield(a) && !t.on_battlefield(b));
    assert!(t.on_battlefield(thopter), "an artifact creature");
}

#[test]
fn destroy_target_permanent_of_some_types() {
    cr!("701.8a", "115.1");
    // Creeping Mold: "Destroy target artifact, enchantment, or land." / Lava Flow:
    // "Destroy target creature or land."
    rows(
        &[("Creeping Mold", false), ("Lava Flow", true)],
        |r| r.0,
        |&(name, creatures)| {
            supported(name);
            let mut t = TestGame::new(2);
            let land = t.battlefield(P1, "Forest");
            let ring = t.battlefield(P1, "Sol Ring");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(land).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(land)));
            assert_eq!(ch.contains(&obj(bears)), creatures);
            assert_eq!(ch.contains(&obj(ring)), !creatures);
            assert_eq!(ch.contains(&obj(anthem)), !creatures);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Forest"));
        },
    );
}

#[test]
fn destroy_target_enchantment_and_gain_life() {
    cr!("701.8a", "119.3");
    // Cursebreak: "Destroy target enchantment. You gain 2 life."
    supported("Cursebreak");
    let mut t = TestGame::new(2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let ring = t.battlefield(P1, "Sol Ring");
    let c = pay(&mut t, P0, "Cursebreak");
    t.cast(P0, c).target(anthem).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(ring)));
    t.resolve_all();
    assert!(!t.on_battlefield(anthem));
    assert_eq!(t.life(P0), 22);
}

#[test]
fn destroy_target_creature_of_a_color_it_cant_be_regenerated_draw() {
    cr!("701.8a", "701.19c", "121.1");
    // Execute: "Destroy target white creature. It can't be regenerated. Draw a card."
    supported("Execute");
    let mut t = TestGame::new(2);
    let lions = t.battlefield(P1, "Savannah Lions");
    let bears = t.battlefield(P1, "Grizzly Bears");
    // A regeneration shield doesn't save it.
    cast_resolve(&mut t, P1, "Regenerate", &[obj(lions)]);
    let c = pay(&mut t, P0, "Execute");
    t.cast(P0, c).target(lions).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(bears)));
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Savannah Lions"));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn destroy_target_land_its_controller_loses_two() {
    cr!("701.8a", "119.3");
    // Spreading Rot: "Destroy target land. Its controller loses 2 life."
    supported("Spreading Rot");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P1, "Forest");
    cast_resolve(&mut t, P0, "Spreading Rot", &[obj(land)]);
    assert!(t.in_graveyard(P1, "Forest"));
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));
}

#[test]
fn exile_target_nonland_permanent_its_controller_gets_a_token() {
    cr!("701.13a", "111.1", "115.1");
    // Secure the Scene: "Exile target nonland permanent. Its controller creates a 1/1
    // white Soldier creature token."
    supported("Secure the Scene");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let land = t.battlefield(P1, "Forest");
    let c = pay(&mut t, P0, "Secure the Scene");
    t.cast(P0, c).target(giant).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(land)));
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile);
    let s = tokens(&t, P1, "Soldier");
    assert_eq!(s.len(), 1, "its controller's token");
    assert_eq!(t.pt(s[0]), (1, 1));
    assert_eq!(t.obj_now(s[0]).chars.colors, ColorSet::single(Color::White));
    assert!(tokens(&t, P0, "Soldier").is_empty());
}

// ---------------------------------------------------------------------------
// Tokens, cards, combat
// ---------------------------------------------------------------------------

#[test]
fn create_two_hasty_creature_tokens() {
    cr!("111.1", "702.10b");
    // Flurry of Horns: "Create two 2/3 red Minotaur creature tokens with haste."
    supported("Flurry of Horns");
    let mut t = TestGame::new(2);
    cast_resolve(&mut t, P0, "Flurry of Horns", &[]);
    let m = tokens(&t, P0, "Minotaur");
    assert_eq!(m.len(), 2);
    for x in &m {
        assert_eq!(t.pt(*x), (2, 3));
        assert!(t.obj_now(*x).has_keyword(KeywordKind::Haste));
        assert_eq!(t.obj_now(*x).chars.colors, ColorSet::single(Color::Red));
    }
    t.attack(
        &[(m[0], Entity::Player(P1)), (m[1], Entity::Player(P1))],
        &[],
    );
    assert_eq!(t.life(P1), 16, "haste: they attack this turn");
}

#[test]
fn draw_a_card_for_each_tapped_creature_target_opponent_controls() {
    cr!("121.1", "115.1");
    // Theft of Dreams: "Draw a card for each tapped creature target opponent controls."
    supported("Theft of Dreams");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Hill Giant");
    t.battlefield(P1, "Grizzly Bears");
    let mine = t.battlefield(P0, "Grizzly Bears");
    t.g.tap(a);
    t.g.tap(b);
    t.g.tap(mine);
    t.battlefield(P1, "Sol Ring");
    cast_resolve(&mut t, P0, "Theft of Dreams", &[Entity::Player(P1)]);
    assert_eq!(t.hand_size(P0), 2);
}

#[test]
fn blocking_creatures_get_a_bonus() {
    cr!("509.1a", "611.2c", "613.4c");
    // Rally: "Blocking creatures get +1/+1 until end of turn."
    supported("Rally");
    let mut t = TestGame::new(2);
    let attacker = t.battlefield(P1, "Grizzly Bears");
    let blocker = t.battlefield(P0, "Grizzly Bears");
    let home = t.battlefield(P0, "Hill Giant");
    blocked(&mut t, attacker, blocker);
    cast_resolve(&mut t, P0, "Rally", &[]);
    assert_eq!(t.pt(blocker), (3, 3));
    assert_eq!(t.pt(attacker), (2, 2), "attacking");
    assert_eq!(t.pt(home), (3, 3), "not blocking");
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    assert!(t.on_battlefield(blocker), "2 damage to a 3/3");
    assert!(!t.on_battlefield(attacker));
}

#[test]
fn tap_target_artifact_creature_or_land() {
    cr!("701.26a", "115.1");
    // Mind Games: "Buyback {2}{U}" / "Tap target artifact, creature, or land." (cast
    // without buyback).
    supported("Mind Games");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P1, "Forest");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let c = pay(&mut t, P0, "Mind Games");
    t.cast(P0, c).target(land).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(anthem)));
    t.resolve_all();
    assert!(t.obj_now(land).tapped);
    assert!(t.in_graveyard(P0, "Mind Games"), "no buyback paid");
}

#[test]
fn target_creature_gets_power_and_two_keywords() {
    cr!("611.2a", "613.4c", "613.1f");
    // Scales of Shale: "Target creature gets +2/+0 and gains lifelink and indestructible
    // until end of turn." / Rig for War: "... +3/+0 and gains reach and first strike ..."
    rows(
        &[
            (
                "Scales of Shale",
                2,
                [KeywordKind::Lifelink, KeywordKind::Indestructible],
            ),
            (
                "Rig for War",
                3,
                [KeywordKind::Reach, KeywordKind::FirstStrike],
            ),
        ],
        |r| r.0,
        |&(name, n, kws)| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t, P0, name, &[obj(bears)]);
            assert_eq!(t.pt(bears), (2 + n, 2));
            for k in kws {
                assert!(t.obj_now(bears).has_keyword(k), "{k:?}");
            }
            next_turn(&mut t);
            assert_eq!(t.pt(bears), (2, 2));
            assert!(!t.obj_now(bears).has_keyword(kws[0]));
        },
    );
}

#[test]
fn nonblack_creatures_get_minus_one_until_end_of_turn() {
    cr!("611.2c", "613.4c", "704.5f");
    // Festergloom: "Nonblack creatures get -1/-1 until end of turn."
    supported("Festergloom");
    let mut t = TestGame::new(2);
    let elves = t.battlefield(P1, "Llanowar Elves");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let black = t.battlefield(P1, "Walking Corpse");
    cast_resolve(&mut t, P0, "Festergloom", &[]);
    assert!(!t.on_battlefield(elves), "a 1/1 dies");
    assert_eq!(t.pt(bears), (1, 1), "its controller's too");
    assert_eq!(t.pt(black), (2, 2));
}

#[test]
fn put_a_counter_on_your_creature_then_it_fights() {
    cr!("701.14a", "122.1", "115.1");
    // Troll Negotiations: "Put two +1/+1 counters on target creature you control. Then it
    // fights target creature an opponent controls."
    supported("Troll Negotiations");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Troll Negotiations", &[obj(bears), obj(giant)]);
    assert_eq!(t.counters(bears, "+1/+1"), 2);
    assert!(!t.on_battlefield(giant), "4 damage to a 3/3");
    assert_eq!(damage(&t, bears), 3);
    assert!(t.on_battlefield(bears), "a 4/4 survives 3");
}

#[test]
fn put_a_counter_on_your_creature_and_it_gains_vigilance() {
    cr!("122.1", "611.2a", "702.20b");
    // Homestead Courage: "Put a +1/+1 counter on target creature you control. It gains
    // vigilance until end of turn."
    supported("Homestead Courage");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let c = pay(&mut t, P0, "Homestead Courage");
    t.cast(P0, c).target(bears).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(theirs)));
    t.resolve_all();
    assert_eq!(t.counters(bears, "+1/+1"), 1);
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Vigilance));
}

#[test]
fn prevent_damage_by_creatures_your_opponents_control() {
    cr!("615.1", "611.2a");
    // Thwart the Enemy: "Prevent all damage that would be dealt this turn by creatures
    // your opponents control."
    supported("Thwart the Enemy");
    let mut t = TestGame::new(2);
    let attacker = t.battlefield(P1, "Hill Giant");
    let blocker = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P1, "Grizzly Bears");
    blocked(&mut t, attacker, blocker);
    let _ = other;
    cast_resolve(&mut t, P0, "Thwart the Enemy", &[]);
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    assert!(t.on_battlefield(blocker), "the Giant's damage is prevented");
    assert_eq!(damage(&t, attacker), 2, "the Bears' damage isn't");
}

#[test]
fn prevent_combat_damage_by_target_attacking_creature() {
    cr!("615.1", "115.1", "510.1");
    // Warning: "Prevent all combat damage that would be dealt by target attacking creature
    // this turn."
    supported("Warning");
    let mut t = TestGame::new(2);
    let attacker = t.battlefield(P1, "Hill Giant");
    let blocker = t.battlefield(P0, "Grizzly Bears");
    blocked(&mut t, attacker, blocker);
    let c = pay(&mut t, P0, "Warning");
    t.cast(P0, c).target(attacker).go();
    assert!(!target_choices(&t, P0)
        .pop()
        .unwrap()
        .contains(&obj(blocker)));
    t.resolve_all();
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
    assert!(t.on_battlefield(blocker));
    assert_eq!(damage(&t, attacker), 2);
}

#[test]
fn put_target_creature_card_from_a_graveyard_onto_the_battlefield_under_your_control() {
    cr!("115.1", "110.2");
    // Hymn of Rebirth: "Put target creature card from a graveyard onto the battlefield
    // under your control."
    supported("Hymn of Rebirth");
    let mut t = TestGame::new(2);
    let giant = t.graveyard(P1, "Hill Giant");
    let land = t.graveyard(P1, "Forest");
    let c = pay(&mut t, P0, "Hymn of Rebirth");
    t.cast(P0, c).target(giant).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(land)));
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.obj_now(giant).controller, P0);
    assert_eq!(t.obj_now(giant).owner, P1);
}

#[test]
fn put_target_permanent_on_top_of_its_owners_library() {
    cr!("115.1");
    // Temporal Spring: "Put target permanent on top of its owner's library."
    supported("Temporal Spring");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P1, "Forest");
    cast_resolve(&mut t, P0, "Temporal Spring", &[obj(land)]);
    assert_eq!(t.zone(land), Zone::Library(P1));
    assert_eq!(
        mtg_engine::library::top_cards(&t.g, P1, 1),
        vec![t.g.current(land)]
    );
}

#[test]
fn return_target_cards_from_your_graveyard_and_exile_this() {
    cr!("115.1", "608.2n");
    // Restock: "Return two target cards from your graveyard to your hand. Exile ~."
    supported("Restock");
    let mut t = TestGame::new(2);
    let a = t.graveyard(P0, "Forest");
    let b = t.graveyard(P0, "Lightning Bolt");
    let theirs = t.graveyard(P1, "Grizzly Bears");
    let c = pay(&mut t, P0, "Restock");
    t.cast(P0, c).target(a).target(b).go();
    for ch in target_choices(&t, P0) {
        assert!(!ch.contains(&obj(theirs)));
    }
    t.resolve_all();
    assert_eq!(t.zone(a), Zone::Hand(P0));
    assert_eq!(t.zone(b), Zone::Hand(P0));
    assert!(t.in_exile("Restock"), "exiled, not put into the graveyard");
    assert!(!t.in_graveyard(P0, "Restock"));
}

#[test]
fn return_x_target_nonland_permanents() {
    cr!("107.3a", "115.1");
    // Distorting Wake: "Return X target nonland permanents to their owners' hands."
    supported("Distorting Wake");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Sol Ring");
    let land = t.battlefield(P1, "Forest");
    let other = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Island", 2);
    let c = pay(&mut t, P0, "Distorting Wake");
    t.cast(P0, c).x(2).targets(&[obj(a), obj(b)]).go();
    for ch in target_choices(&t, P0) {
        assert!(!ch.contains(&obj(land)));
    }
    t.resolve_all();
    assert_eq!(t.zone(a), Zone::Hand(P1));
    assert_eq!(t.zone(b), Zone::Hand(P1));
    assert!(t.on_battlefield(other) && t.on_battlefield(land));
}

#[test]
fn return_target_card_of_a_type_from_your_graveyard() {
    cr!("115.1");
    // Reconstruction: "Return target artifact card from your graveyard to your hand." /
    // Déjà Vu: "Return target sorcery card ..."
    rows(
        &[("Reconstruction", "Sol Ring"), ("Déjà Vu", "Divination")],
        |r| r.0,
        |&(name, right)| {
            supported(name);
            let mut t = TestGame::new(2);
            let r = t.graveyard(P0, right);
            let wrong = t.graveyard(P0, "Lightning Bolt");
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(r).go();
            assert_eq!(target_choices(&t, P0).pop().unwrap(), vec![obj(r)]);
            t.resolve_all();
            assert_eq!(t.zone(r), Zone::Hand(P0));
            assert_eq!(t.zone(wrong), Zone::Graveyard(P0));
        },
    );
}

#[test]
fn return_target_permanent_you_control_to_hand() {
    cr!("115.1");
    // Rescue: "Return target permanent you control to its owner's hand."
    supported("Rescue");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Sol Ring");
    let theirs = t.battlefield(P1, "Sol Ring");
    let c = pay(&mut t, P0, "Rescue");
    t.cast(P0, c).target(mine).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(theirs)));
    t.resolve_all();
    assert_eq!(t.zone(mine), Zone::Hand(P0));
}

#[test]
fn tutor_a_card_of_a_type_to_hand() {
    cr!("701.23a", "701.20a", "701.24a");
    // Idyllic Tutor: "Search your library for an enchantment card, reveal it, put it into
    // your hand, then shuffle." / Call the Gatewatch: "... a planeswalker card ..."
    rows(
        &[
            ("Idyllic Tutor", "Glorious Anthem"),
            ("Call the Gatewatch", "Ajani Goldmane"),
        ],
        |r| r.0,
        |&(name, right)| {
            supported(name);
            let mut t = TestGame::new(2);
            let r = t.library_top(P0, right);
            t.library_top(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(&mut t, P0, name, &[]);
            assert_eq!(
                last_offered(&t),
                vec![obj(r)],
                "only the {right} can be found"
            );
            assert!(t.in_hand(P0, right));
            assert_eq!(t.hand_size(P0), 1);
            assert!(shuffled(&t, P0));
        },
    );
}

#[test]
fn search_for_three_cards_and_exile_them() {
    cr!("701.23a", "701.24a");
    // Manipulate Fate: "Search your library for three cards, exile them, then shuffle.
    // Draw a card."
    supported("Manipulate Fate");
    let mut t = TestGame::new(2);
    let a = t.library_top(P0, "Grizzly Bears");
    let b = t.library_top(P0, "Hill Giant");
    let c3 = t.library_top(P0, "Forest");
    t.answer_choose(P0, &[obj(a), obj(b), obj(c3)]);
    let lib = t.library_size(P0);
    cast_resolve(&mut t, P0, "Manipulate Fate", &[]);
    for x in [a, b, c3] {
        assert_eq!(t.zone(x), Zone::Exile);
    }
    assert_eq!(t.library_size(P0), lib - 4, "three exiled, one drawn");
    assert_eq!(t.hand_size(P0), 1);
    assert!(shuffled(&t, P0));
}

#[test]
fn x_target_player_discards_at_random_or_gains_life() {
    cr!("107.3a", "701.9b", "119.3");
    // Mind Twist: "Target player discards X cards at random."
    supported("Mind Twist");
    let mut t = TestGame::new(2);
    for _ in 0..4 {
        t.hand(P1, "Grizzly Bears");
    }
    t.lands(P0, "Swamp", 3);
    let c = pay(&mut t, P0, "Mind Twist");
    t.cast(P0, c).x(3).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 1);
    assert_eq!(t.graveyard_size(P1), 3);
    // Stream of Life: "Target player gains X life."
    supported("Stream of Life");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 5);
    let c = pay(&mut t, P0, "Stream of Life");
    t.cast(P0, c).x(5).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 25));
}

#[test]
fn gain_two_life_for_each_card_in_hand() {
    cr!("119.3");
    // Gerrard's Wisdom: "You gain 2 life for each card in your hand."
    supported("Gerrard's Wisdom");
    let mut t = TestGame::new(2);
    for _ in 0..3 {
        t.hand(P0, "Grizzly Bears");
    }
    t.hand(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Gerrard's Wisdom", &[]);
    assert_eq!(t.life(P0), 26);
}

#[test]
fn gain_two_then_you_may_discard_to_draw() {
    cr!("119.3", "701.9a", "121.1", "608.2c");
    // Pursue the Past: "You gain 2 life. You may discard a card. If you do, draw two
    // cards."
    supported("Pursue the Past");
    let mut t = TestGame::new(2);
    let toss = t.hand(P0, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(toss)]);
    cast_resolve(&mut t, P0, "Pursue the Past", &[]);
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.zone(toss), Zone::Graveyard(P0));
    assert_eq!(t.hand_size(P0), 2);
    let mut t = TestGame::new(2);
    t.hand(P0, "Hill Giant");
    t.answer_yes(P0, false);
    cast_resolve(&mut t, P0, "Pursue the Past", &[]);
    assert_eq!(t.hand_size(P0), 1, "declined: no draw");
}

#[test]
fn you_may_tap_or_untap_target_creature() {
    cr!("701.26a", "701.26b", "115.1");
    // Tidal Bore: "You may tap or untap target creature."
    supported("Tidal Bore");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    cast_resolve(&mut t, P0, "Tidal Bore", &[obj(bears)]);
    let tapped_once = t.obj_now(bears).tapped;
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.g.tap(bears);
    cast_resolve(&mut t, P0, "Tidal Bore", &[obj(bears)]);
    let untapped = !t.obj_now(bears).tapped;
    assert!(tapped_once || untapped, "tapped or untapped as chosen");
    assert!(tapped_once && untapped, "option 0 taps, option 1 untaps");
}

#[test]
fn damage_to_each_flyer_and_each_player() {
    cr!("120.3a", "120.3e", "608.2");
    // Howling Gale: "~ deals 1 damage to each creature with flying and each player."
    supported("Howling Gale");
    let mut t = TestGame::new(2);
    let bird = t.battlefield(P1, "Ornithopter");
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Howling Gale", &[]);
    assert_eq!(damage(&t, bird), 1);
    assert_eq!(damage(&t, bears), 0);
    assert_eq!((t.life(P0), t.life(P1)), (19, 19));
}

#[test]
fn damage_to_target_creature_with_a_restriction() {
    cr!("120.3e", "115.1");
    // Roast: "~ deals 5 damage to target creature without flying." / Electrickery: "~
    // deals 1 damage to target creature you don't control." / Sunlance: "~ deals 3 damage
    // to target nonwhite creature."
    rows(
        &[("Roast", 5), ("Electrickery", 1), ("Sunlance", 3)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let angel = t.battlefield(P1, "Serra Angel");
            let mine = t.battlefield(P0, "Hill Giant");
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(wurm).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(wurm)));
            match name {
                "Roast" => assert!(!ch.contains(&obj(angel)), "flying"),
                "Electrickery" => assert!(!ch.contains(&obj(mine)), "you control it"),
                _ => assert!(!ch.contains(&obj(angel)), "white"),
            }
            t.resolve_all();
            if n >= 4 {
                assert!(!t.on_battlefield(wurm));
            } else {
                assert_eq!(damage(&t, wurm), n);
            }
        },
    );
}

#[test]
fn tumble_deals_six_damage_to_each_flyer() {
    cr!("709.3", "120.3e");
    // Rough // Tumble: Tumble: "~ deals 6 damage to each creature with flying."
    supported("Rough // Tumble");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P1, "Serra Angel");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 6);
    let c = t.hand(P0, "Rough // Tumble");
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert!(!t.on_battlefield(angel));
    assert_eq!(damage(&t, bears), 0);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn target_creature_gets_more_if_you_control_three_creatures() {
    cr!("608.2c", "613.4c", "611.2a");
    // You're Not Alone: "Target creature gets +2/+2 until end of turn. If you control
    // three or more creatures, it gets +4/+4 until end of turn instead."
    supported("You're Not Alone");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "You're Not Alone", &[obj(bears)]);
    assert_eq!(t.pt(bears), (4, 4), "two creatures");
    t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "You're Not Alone", &[obj(bears)]);
    assert_eq!(t.pt(bears), (8, 8), "+4/+4 with three");
}

#[test]
fn target_creature_gets_minus_then_proliferate() {
    cr!("613.4c", "701.34a");
    // Whisper of the Dross: "Target creature gets -1/-1 until end of turn. Proliferate."
    supported("Whisper of the Dross");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    t.answer_choose(P0, &[obj(mine)]);
    cast_resolve(&mut t, P0, "Whisper of the Dross", &[obj(giant)]);
    assert_eq!(t.pt(giant), (2, 2));
    assert_eq!(t.counters(mine, "+1/+1"), 2);
}

#[test]
fn target_land_becomes_the_basic_land_type_of_your_choice() {
    cr!("305.7", "611.2a", "613.1d", "121.1");
    // Shimmering Mirage: "Target land becomes the basic land type of your choice until end
    // of turn. Draw a card."
    supported("Shimmering Mirage");
    let mut t = TestGame::new(2);
    let land = t.battlefield(P1, "Forest");
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    cast_resolve(&mut t, P0, "Shimmering Mirage", &[obj(land)]);
    assert_eq!(last_options(&t)[1], "Island", "P0 chose Island");
    let o = t.obj_now(land);
    assert!(o.chars.has_subtype("Island"), "the chosen type");
    assert!(
        !o.chars.has_subtype("Forest"),
        "instead of its old land type (CR 305.7)"
    );
    assert!(o.is(CardType::Land));
    // CR 305.7: it has the chosen type's mana ability instead of its own.
    t.activate(P1, land, 0, &[]).unwrap();
    assert_eq!(t.g.player(P1).mana_pool.count(ManaType::U), 1);
    assert_eq!(t.g.player(P1).mana_pool.count(ManaType::G), 0);
    assert_eq!(t.hand_size(P0), 1, "P0 drew a card");
    next_turn(&mut t);
    assert!(
        t.obj_now(land).chars.has_subtype("Forest"),
        "until end of turn"
    );
    assert!(!t.obj_now(land).chars.has_subtype("Island"));
}
