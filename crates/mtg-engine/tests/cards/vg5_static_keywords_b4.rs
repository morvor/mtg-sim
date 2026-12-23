//! Structure-coverage tests (item `verified-gap-5`): static abilities that grant keywords,
//! abilities or restrictions, part B4 — "during your turn" grants, abilities given to cards
//! and spells in other zones, "each creature ..." grants and Auras that restrict blocking —
//! each alone keeping a round-trip card from being verified. Each case checks the affected
//! objects, a decoy for every qualifier, what the granted ability does in play, and the end
//! of the effect.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_static_keywords_b::*;
use super::vg5_static_keywords_b2::{legal_attack, ward_1, ward_triggers};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

const FLASHBACK: CastMethod = CastMethod::Keyword(KeywordKind::Flashback);
const DISTURB: CastMethod = CastMethod::Keyword(KeywordKind::Disturb);

/// P1 attacks P0 with `a` in P1's next turn; P0's `b` blocks it. Runs the combat.
fn p1_attacks_into(t: &mut TestGame, a: ObjectId, b: ObjectId) {
    t.advance_to(P1, Step::Upkeep);
    t.g.untap(b);
    declare(t, &[(a, pl(P0))]);
    block(t, P0, &[(b, a)]);
    t.advance_to(P1, Step::DeclareBlockers);
    assert!(t.g.is_blocking(b));
    finish_combat(t);
}

// ---------------------------------------------------------------------------
// "During your turn"
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_during_your_turn() {
    cr!(
        "611.3a", "613.1f", "702.4b", "702.7b", "702.12b", "702.15b", "702.19b", "702.20b",
        "702.34a"
    );
    cases(&[
        // "During your turn, Allies you control have double strike and lifelink."
        ("Sokka's Charge", |t, n| {
            let e = t.battlefield(P0, n);
            let ally = t.battlefield(P0, "Expedition Envoy");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Expedition Envoy");
            assert!(!kw(t, theirs, K::DoubleStrike) && !kw(t, bear, K::DoubleStrike));
            attack_p1(t, &[ally, bear]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 14), "2 twice, and 2");
            // In P1's turn neither player's Allies have it.
            t.advance_to(P1, Step::Upkeep);
            for c in [ally, theirs] {
                assert!(!kw(t, c, K::DoubleStrike) && !kw(t, c, K::Lifelink));
            }
            p1_attacks_into(t, theirs, ally);
            assert!(
                !t.on_battlefield(theirs) && !t.on_battlefield(ally),
                "a trade"
            );
            assert_eq!(t.life(P0), 24, "no lifelink");
            p0_next_turn(t);
            let late = t.battlefield(P0, "Expedition Envoy");
            assert!(kw(t, late, K::DoubleStrike) && kw(t, late, K::Lifelink));
            leaves(t, e);
            assert!(!kw(t, late, K::DoubleStrike) && !kw(t, late, K::Lifelink));
        }),
        // "Equipped creature gets +2/+0. During your turn, creatures you control that are
        // equipped have first strike and vigilance."
        ("Long-Lost Lances", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            let bare = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let e = on(t, n, b);
            on(t, "Bonesplitter", c);
            on(t, "Holy Strength", bare);
            let axe = t.battlefield(P1, "Bonesplitter");
            assert!(t.g.attach(axe, obj(theirs)));
            assert_eq!((pt(t, b), pt(t, c)), ((4, 2), (4, 2)));
            assert!(!kw(t, theirs, K::FirstStrike), "an opponent's");
            let w = t.battlefield(P1, "Hill Giant");
            to_blocks(t, &[b, c, bare], &[(w, c)]);
            assert!(!tapped(t, b) && !tapped(t, c), "vigilance: any Equipment");
            assert!(tapped(t, bare), "enchanted, not equipped");
            assert!(!kw(t, bare, K::FirstStrike));
            finish_combat(t);
            assert!(!t.on_battlefield(w) && t.on_battlefield(c), "first strike");
            assert_eq!(t.life(P1), 20 - 4 - 3);
            // In P1's turn they strike with the rest.
            let x = t.battlefield(P1, "Hill Giant");
            p1_attacks_into(t, x, b);
            assert!(!t.on_battlefield(x) && !t.on_battlefield(b));
            // The Lances needn't be attached to anything.
            p0_next_turn(t);
            assert_eq!(t.obj_now(e).attached_to, None);
            assert!(kw(t, c, K::FirstStrike) && kw(t, c, K::Vigilance));
            leaves(t, e);
            assert!(!kw(t, c, K::FirstStrike) && !kw(t, c, K::Vigilance));
        }),
        // "During your turn, each Lesson card in your graveyard has flashback {1}."
        ("Iroh, Grand Lotus", |t, n| {
            let i = t.battlefield(P0, n);
            // Firebending Lesson {R} (an instant), Environmental Sciences {2} (a sorcery).
            let fire = t.graveyard(P0, "Firebending Lesson");
            let env = t.graveyard(P0, "Environmental Sciences");
            let shock = t.graveyard(P0, "Shock");
            let in_hand = t.hand(P0, "Firebending Lesson");
            let theirs = t.graveyard(P1, "Firebending Lesson");
            let giant = t.battlefield(P1, "Hill Giant");
            t.g.recompute();
            let each = [fire, env, shock].map(|c| {
                let o = t.obj_now(c);
                o.chars.keywords_of(K::Flashback).count()
            });
            assert_eq!(each, [1; 3], "a Lesson just the one for {{1}}");
            assert!(t.cast(P0, env).method(FLASHBACK).try_go().is_err(), "{{1}}");
            t.battlefield(P0, "Wastes");
            assert!(!can_cast_by(t, P0, in_hand, FLASHBACK), "in the hand");
            t.battlefield(P1, "Wastes");
            assert!(!can_cast_by(t, P1, theirs, FLASHBACK), "P1's graveyard");
            // A non-Lesson card costs its own mana cost, {R}, instead.
            assert!(t
                .cast(P0, shock)
                .method(FLASHBACK)
                .target(giant)
                .try_go()
                .is_err());
            t.clear_answers();
            t.cast(P0, fire).method(FLASHBACK).target(giant).go();
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{1}} was paid");
            t.resolve_all();
            assert_eq!(damage(t, giant), 2);
            assert_eq!(t.zone(fire), Zone::Exile);
            t.battlefield(P0, "Wastes");
            t.cast(P0, env).method(FLASHBACK).go();
            t.resolve_all();
            assert_eq!((t.life(P0), t.zone(env)), (22, Zone::Exile));
            t.battlefield(P0, "Mountain");
            t.cast(P0, shock).method(FLASHBACK).target(giant).go();
            t.resolve_all();
            assert_eq!(t.zone(shock), Zone::Exile, "for {{R}}");
            // Not during P1's turn, though it's an instant.
            let again = t.graveyard(P0, "Firebending Lesson");
            t.battlefield(P0, "Wastes");
            assert!(can_cast_by(t, P0, again, FLASHBACK));
            t.advance_to(P1, Step::PrecombatMain);
            assert!(!can_cast_by(t, P0, again, FLASHBACK), "P1's turn");
            p0_next_turn(t);
            assert!(can_cast_by(t, P0, again, FLASHBACK));
            leaves(t, i);
            assert!(!can_cast_by(t, P0, again, FLASHBACK), "Iroh left");
        }),
        // "Equipped creature gets +2/+0. During your turn, equipped creature has first
        // strike."
        ("Jousting Lance", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            on(t, "Bonesplitter", other);
            let e = on(t, n, b);
            assert_eq!(pt(t, b), (4, 2));
            assert!(
                !kw(t, other, K::FirstStrike),
                "equipped with something else"
            );
            let x = t.battlefield(P1, "Hill Giant");
            to_blocks(t, &[b], &[(x, b)]);
            finish_combat(t);
            assert!(!t.on_battlefield(x) && t.on_battlefield(b), "first strike");
            let y = t.battlefield(P1, "Hill Giant");
            p1_attacks_into(t, y, b);
            assert!(!t.on_battlefield(y) && !t.on_battlefield(b), "P1's turn");
            p0_next_turn(t);
            assert!(t.g.attach(e, obj(other)));
            assert!(kw(t, other, K::FirstStrike));
            t.g.unattach(e);
            assert!(!kw(t, other, K::FirstStrike));
        }),
        // "For Mirrodin! During your turn, equipped creature has first strike and trample."
        ("Hexgold Halberd", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let r = tokens(t, P0, "Rebel")[0];
            let e = t.named_on_battlefield(n)[0];
            assert_eq!(t.obj_now(e).attached_to, Some(obj(r)));
            assert_eq!(pt(t, r), (2, 2), "no bonus");
            let bear = t.battlefield(P0, "Grizzly Bears");
            p0_next_turn(t);
            assert!(!kw(t, bear, K::FirstStrike) && !kw(t, bear, K::Trample));
            let x = t.battlefield(P1, "Goblin Piker");
            to_blocks(t, &[r], &[(x, r)]);
            finish_combat(t);
            assert!(!t.on_battlefield(x) && t.on_battlefield(r), "first strike");
            assert_eq!(t.life(P1), 19, "trample: 1 of the 2 damage");
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, r, K::Trample) && !kw(t, r, K::FirstStrike));
            let y = t.battlefield(P1, "Goblin Piker");
            p1_attacks_into(t, y, r);
            assert!(!t.on_battlefield(y) && !t.on_battlefield(r), "P1's turn");
            assert!(t.on_battlefield(e));
        }),
        // "During your turn, equipped creatures you control have indestructible."
        ("Zamriel, Seraph of Steel", |t, n| {
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let bare = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            on(t, "Bonesplitter", b);
            on(t, "Holy Strength", bare);
            let axe = t.battlefield(P1, "Bonesplitter");
            assert!(t.g.attach(axe, obj(theirs)));
            assert!(!kw(t, z, K::Indestructible), "Zamriel isn't equipped");
            for c in [b, bare, theirs] {
                t.g.destroy(c, None);
            }
            t.g.deal_damage(z, obj(b), 3, false);
            t.settle();
            assert!(t.on_battlefield(b), "indestructible");
            assert!(!t.on_battlefield(bare), "enchanted, not equipped");
            assert!(!t.on_battlefield(theirs), "an opponent's");
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, b, K::Indestructible));
            kill(t, b);
            assert!(!t.on_battlefield(b), "P1's turn");
            p0_next_turn(t);
            on(t, "Bonesplitter", z);
            assert!(kw(t, z, K::Indestructible), "itself, once equipped");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Cards in other zones and spells
// ---------------------------------------------------------------------------

/// How many times `p` was asked whether to pay an optional cost so far.
fn optional_costs(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::OptionalCost { .. }))
        .count()
}

#[test]
fn static_keywords_cards_in_hand_and_graveyard_and_spells() {
    cr!("604.2", "702.29a", "702.56a", "702.141a", "608.3f", "715.3a", "202.3", "707.2");
    cases(&[
        // "Each creature card in your hand has cycling {1}{U}."
        ("Rhet-Tomb Mystic", |t, n| {
            let m = t.battlefield(P0, n);
            let bears = t.hand(P0, "Grizzly Bears");
            let orni = t.hand(P0, "Ornithopter");
            let sorcery = t.hand(P0, "Divination");
            let theirs = t.hand(P1, "Grizzly Bears");
            let buried = t.graveyard(P0, "Grizzly Bears");
            for c in [sorcery, theirs, buried] {
                assert!(!has_act(t, c, "cycling"), "a creature card in P0's hand");
            }
            assert!(has_act(t, orni, "cycling"));
            t.lands(P0, "Wastes", 2);
            assert!(act(t, P0, bears, "cycling", &[]).is_err(), "{{U}}");
            t.battlefield(P0, "Island");
            t.library_top(P0, "Hill Giant");
            act(t, P0, bears, "cycling", &[]).unwrap();
            assert_eq!(t.zone(bears), Zone::Graveyard(P0), "discarded");
            assert_eq!(untapped(t, P0, "Island"), 0);
            assert_eq!(untapped(t, P0, "Wastes"), 1, "{{1}}{{U}}");
            assert!(!t.in_hand(P0, "Hill Giant"));
            let hand = t.hand_size(P0);
            t.resolve_all();
            assert!(t.in_hand(P0, "Hill Giant"), "draw a card");
            assert_eq!(t.hand_size(P0), hand + 1, "one");
            // At instant speed too.
            t.advance_to(P1, Step::Upkeep);
            t.lands(P0, "Island", 2);
            act(t, P0, orni, "cycling", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.zone(orni), Zone::Graveyard(P0));
            let late = t.hand(P0, "Grizzly Bears");
            assert!(has_act(t, late, "cycling"));
            leaves(t, m);
            assert!(!has_act(t, late, "cycling"), "the Mystic left");
        }),
        // "Science Teacher — Each Saga spell you cast has replicate. The replicate cost is
        // equal to its mana cost."
        ("Ian Chesterton", |t, n| {
            let i = t.battlefield(P0, n);
            // Not another enchantment spell, and not an opponent's Saga.
            cast_resolve(t, P0, "Glorious Anthem", &[]);
            assert_eq!(optional_costs(t, P0), 0, "an Anthem isn't a Saga");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "History of Benalia", &[]);
            assert_eq!(optional_costs(t, P1), 0, "P1's Saga");
            t.set_step(P0, Step::PrecombatMain);
            // {1}{W}{W} and twice {1}{W}{W}.
            t.lands(P0, "Plains", 6);
            t.lands(P0, "Wastes", 3);
            let h = t.hand(P0, "History of Benalia");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(2));
            t.cast(P0, h).go();
            assert_eq!(optional_costs(t, P0), 1);
            assert_eq!(untapped(t, P0, "Plains") + untapped(t, P0, "Wastes"), 0);
            t.settle();
            assert_eq!(t.stack_len(), 2, "the Saga and its replicate trigger");
            t.resolve_all();
            let sagas: Vec<_> = t
                .named_on_battlefield("History of Benalia")
                .into_iter()
                .filter(|s| t.obj_now(*s).controller == P0)
                .collect();
            assert_eq!(sagas.len(), 3, "two copies");
            let toks = sagas.iter().filter(|s| t.obj_now(**s).is_token()).count();
            assert_eq!(toks, 2, "the copies become tokens");
            for s in &sagas {
                assert_eq!(t.counters(*s, "lore"), 1);
            }
            assert_eq!(tokens(t, P0, "Knight").len(), 3, "chapter I of each");
            // Declined, or without Ian: one Saga.
            let count = |t: &TestGame| count_named(t, P0, "History of Benalia");
            t.answer(P0, DecisionKind::OptionalCost, Answer::Number(0));
            t.lands(P0, "Plains", 3);
            cast_resolve(t, P0, "History of Benalia", &[]);
            assert_eq!((optional_costs(t, P0), count(t)), (2, 4));
            leaves(t, i);
            t.lands(P0, "Plains", 3);
            cast_resolve(t, P0, "History of Benalia", &[]);
            assert_eq!((optional_costs(t, P0), count(t)), (2, 5), "not asked");
        }),
        // "Each Sliver creature card in your graveyard has encore {X}, where X is its mana
        // value."
        ("Sliver Gravemother", |t, n| {
            *t = TestGame::new(3);
            let g = t.battlefield(P0, n);
            let muscle = t.graveyard(P0, "Muscle Sliver");
            let metal = t.graveyard(P0, "Metallic Sliver");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Metallic Sliver");
            let in_hand = t.hand(P0, "Metallic Sliver");
            // An instant card with changeling is a Sliver card, but no creature card.
            let swap = t.graveyard(P0, "Crib Swap");
            assert!(t.obj_now(swap).chars.has_subtype("Sliver"));
            for c in [bears, theirs, in_hand, swap] {
                assert!(!has_act(t, c, "encore"), "a Sliver card in P0's graveyard");
            }
            // Mana value 2: {2}, any mana.
            t.lands(P0, "Wastes", 1);
            assert!(act(t, P0, muscle, "encore", &[]).is_err());
            t.lands(P0, "Wastes", 1);
            t.set_step(P0, Step::Upkeep);
            assert!(act(t, P0, muscle, "encore", &[]).is_err(), "as a sorcery");
            t.set_step(P0, Step::PrecombatMain);
            act(t, P0, muscle, "encore", &[]).unwrap();
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{2}}");
            assert_eq!(t.zone(muscle), Zone::Exile, "part of the cost");
            t.resolve_all();
            let toks = all_tokens(t, P0);
            assert_eq!(toks.len(), 2, "one for each opponent");
            for x in &toks {
                assert_eq!(t.obj_now(*x).chars.name.as_str(), "Muscle Sliver");
                assert!(kw(t, *x, K::Haste));
            }
            // Mana value 1: {1}.
            t.lands(P0, "Wastes", 1);
            assert!(has_act(t, metal, "encore"));
            ruling!(
                "Sliver Gravemother",
                "Each token must attack the appropriate player if able."
            );
            t.advance_to(P0, Step::BeginningOfCombat);
            let (a, b) = (toks[0], toks[1]);
            assert!(!legal_attack(t, &[]));
            assert!(!legal_attack(t, &[(a, pl(P1)), (b, pl(P1))]));
            let split = [(a, pl(P1)), (b, pl(P2))];
            let swapped = [(a, pl(P2)), (b, pl(P1))];
            let one = legal_attack(t, &split);
            assert!(one != legal_attack(t, &swapped), "one token for each");
            t.attack(if one { &split } else { &swapped }, &[]);
            t.resolve_all();
            // Muscle Slivers: 1/1, +1/+1 from each of the two.
            assert_eq!((t.life(P1), t.life(P2)), (17, 17));
            t.advance_to(P0, Step::PostcombatMain);
            act(t, P0, metal, "encore", &[]).unwrap();
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{1}}");
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 4);
            p0_end(t);
            assert_eq!(all_tokens(t, P0).len(), 0, "sacrificed at the end step");
            let late = t.graveyard(P0, "Metallic Sliver");
            assert!(has_act(t, late, "encore"));
            leaves(t, g);
            assert!(!has_act(t, late, "encore"), "the Gravemother left");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// "Each creature ..."
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_each_creature() {
    cr!(
        "604.2", "611.3a", "613.1d", "613.1f", "205.1b", "509.1b", "702.19b", "702.21a",
        "702.111b", "702.146b", "603.2", "701.21a"
    );
    cases(&[
        // "Each creature that's attacking one of your opponents has trample."
        ("Oviya, Automech Artisan", |t, n| {
            *t = TestGame::new(3);
            let o = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            let jace = t.battlefield(P1, "Jace Beleren");
            let w: Vec<_> = (0..2)
                .map(|_| t.battlefield(P1, "Fugitive Wizard"))
                .collect();
            declare(t, &[(a, pl(P1)), (b, obj(jace))]);
            t.advance_to(P0, Step::DeclareAttackers);
            assert!(kw(t, a, K::Trample) && !kw(t, home, K::Trample));
            assert!(!kw(t, b, K::Trample), "it attacks a planeswalker");
            block(t, P1, &[(w[0], a), (w[1], b)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 18, "3 damage, 1 of it to the Wizard");
            assert_eq!(t.counters(jace, "loyalty"), 3);
            // Whoever controls the attacker: P1's, attacking P2 or P0.
            t.advance_to(P1, Step::Upkeep);
            let c = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Hill Giant");
            let wz = t.battlefield(P0, "Fugitive Wizard");
            let wy = t.battlefield(P2, "Fugitive Wizard");
            declare(t, &[(c, pl(P2)), (d, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(kw(t, c, K::Trample), "P2 is P0's opponent");
            assert!(!kw(t, d, K::Trample), "P0 isn't");
            block(t, P0, &[(wz, d)]);
            block(t, P2, &[(wy, c)]);
            finish_combat(t);
            assert_eq!((t.life(P0), t.life(P2)), (20, 18));
            assert!(!t.on_battlefield(wz) && !t.on_battlefield(wy));
            p0_next_turn(t);
            declared(t, &[a]);
            assert!(kw(t, a, K::Trample));
            leaves(t, o);
            assert!(!kw(t, a, K::Trample), "Oviya left");
        }),
        // "Each creature you control can't be blocked as long as defending player controls an
        // artifact land."
        ("Tanglewalker", |t, n| {
            let s = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Hill Giant");
            // P1 has an artifact and a land; P0 has an artifact land.
            t.battlefield(P0, "Ancient Den");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Forest");
            let x = t.battlefield(P1, "Craw Wurm");
            declared(t, &[s, a]);
            for c in [s, a] {
                assert!(legal_blocks(t, P1, &[(x, c)]), "P1 has no artifact land");
            }
            let seat = t.battlefield(P1, "Seat of the Synod");
            for c in [s, a] {
                assert!(!legal_blocks(t, P1, &[(x, c)]), "each creature of P0's");
            }
            block(t, P1, &[(x, a)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 20 - 2 - 3, "neither was blocked");
            // Not a creature of P1's, though P0 has an artifact land.
            t.advance_to(P1, Step::Upkeep);
            let theirs = t.battlefield(P1, "Hill Giant");
            t.g.untap(a);
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(legal_blocks(t, P0, &[(a, theirs)]));
            finish_combat(t);
            p0_next_turn(t);
            declared(t, &[a]);
            assert!(!legal_blocks(t, P1, &[(x, a)]), "it needn't attack itself");
            leaves(t, s);
            assert!(legal_blocks(t, P1, &[(x, a)]), "Tanglewalker left");
            t.battlefield(P0, n);
            leaves(t, seat);
            assert!(legal_blocks(t, P1, &[(x, a)]), "no artifact land any more");
        }),
        // "Disturb {3}{W}" // "Each creature you control has ward {1}. If Chapel Shieldgeist
        // would be put into a graveyard from anywhere, exile it instead."
        ("Chaplain of Alms // Chapel Shieldgeist", |t, n| {
            let wurm = t.battlefield(P0, "Craw Wurm");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let front = t.battlefield(P0, n);
            assert!(kw(t, front, K::Ward) && !kw(t, wurm, K::Ward), "front face");
            leaves(t, front);
            let c = t.graveyard(P0, n);
            t.lands(P0, "Plains", 4);
            t.cast(P0, c).method(DISTURB).go();
            t.resolve_all();
            let s = t.g.current(c);
            assert_eq!(t.obj_now(s).chars.name.as_str(), "Chapel Shieldgeist");
            assert_eq!(t.obj_now(s).face, FaceState::Back);
            for (c, x) in [(wurm, 1), (s, 1), (ring, 0), (theirs, 0)] {
                assert_eq!(ward_triggers(t, c), x);
            }
            assert!(!kw(t, theirs, K::Ward), "you control");
            ward_1(t, wurm);
            kill(t, s);
            assert_eq!(t.zone(s), Zone::Exile);
            assert!(!kw(t, wurm, K::Ward), "the Shieldgeist left");
        }),
        // "Menace. Each creature you control with menace can't be blocked except by three or
        // more creatures."
        ("Sonorous Howlbonder", |t, n| {
            let h = t.battlefield(P0, n);
            let brute = t.battlefield(P0, "Boggart Brute");
            let giant = t.battlefield(P0, "Hill Giant");
            let w: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            declared(t, &[h, brute, giant]);
            for a in [h, brute] {
                assert!(!legal_blocks(t, P1, &[(w[0], a)]));
                assert!(!legal_blocks(t, P1, &[(w[0], a), (w[1], a)]), "two");
                let three = [(w[0], a), (w[1], a), (w[2], a)];
                assert!(legal_blocks(t, P1, &three), "three");
            }
            assert!(legal_blocks(t, P1, &[(w[0], giant)]), "no menace");
            let drums = t.battlefield(P0, "Goblin War Drums");
            assert!(!legal_blocks(t, P1, &[(w[0], giant), (w[1], giant)]));
            leaves(t, drums);
            block(t, P1, &[(w[0], brute), (w[1], brute), (w[2], brute)]);
            finish_combat(t);
            assert!(!t.on_battlefield(brute));
            assert_eq!(t.life(P1), 20 - 2 - 3);
            // An opponent's creature with menace: two are enough.
            t.advance_to(P1, Step::Upkeep);
            t.g.untap(giant);
            let theirs = t.battlefield(P1, "Boggart Brute");
            let b = t.battlefield(P0, "Craw Wurm");
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!legal_blocks(t, P0, &[(giant, theirs)]));
            assert!(legal_blocks(t, P0, &[(giant, theirs), (b, theirs)]));
        }),
        // "Each creature your opponents control is an Illusion in addition to its other types
        // and has 'When this creature becomes the target of a spell or ability, sacrifice
        // it.'"
        ("Dismiss into Dream", |t, n| {
            let d = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Hill Giant");
            t.g.recompute();
            for x in [a, b] {
                let ch = &t.obj_now(x).chars;
                assert!(ch.has_subtype("Illusion") && ch.has_subtype("Giant"));
            }
            assert!(!t.obj_now(mine).chars.has_subtype("Illusion"));
            let ring = t.battlefield(P1, "Sol Ring");
            t.g.recompute();
            assert!(!t.obj_now(ring).chars.has_subtype("Illusion"), "creatures");
            // A spell of P0's: the creature is sacrificed before the spell resolves.
            let g = pay(t, P0, "Giant Growth");
            let g = t.cast(P0, g).target(a).go();
            t.settle();
            assert_eq!(t.stack_len(), 2, "the spell and the trigger");
            t.resolve();
            assert_eq!(t.zone(a), Zone::Graveyard(P1), "sacrificed");
            assert!(t.on_battlefield(b) && t.on_battlefield(c), "only it");
            assert!(t.g.stack.contains(&g));
            t.resolve_all();
            // An ability; and a spell of its controller's own.
            let icy = t.battlefield(P0, "Icy Manipulator");
            t.battlefield(P0, "Wastes");
            act(t, P0, icy, "tap target", &[obj(b)]).unwrap();
            t.resolve_all();
            assert_eq!(t.zone(b), Zone::Graveyard(P1), "an ability");
            t.g.untap(icy);
            t.battlefield(P0, "Wastes");
            act(t, P0, icy, "tap target", &[obj(ring)]).unwrap();
            t.resolve_all();
            assert!(t.on_battlefield(ring) && tapped(t, ring), "no creature");
            cast_resolve(t, P1, "Giant Growth", &[obj(mine)]);
            assert!(t.on_battlefield(mine), "P0's own creature");
            assert_eq!(pt(t, mine), (6, 6));
            cast_resolve(t, P1, "Giant Growth", &[obj(c)]);
            assert_eq!(t.zone(c), Zone::Graveyard(P1), "P1's own spell");
            let e = t.battlefield(P1, "Hill Giant");
            leaves(t, d);
            assert!(!t.obj_now(e).chars.has_subtype("Illusion"));
            cast_resolve(t, P0, "Giant Growth", &[obj(e)]);
            assert_eq!(pt(t, e), (6, 6), "the enchantment left");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Enchanted creature
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_enchanted_creature_restrictions() {
    cr!(
        "303.4b", "303.4e", "109.5", "611.3a", "613.1f", "506.5", "509.1b", "509.1h", "603.2",
        "118.12a"
    );
    cases(&[
        // "Disturb {3}{U}" // "Enchanted creature can't be blocked as long as it's attacking
        // alone."
        ("Gutter Skulker // Gutter Shortcut", |t, n| {
            let b = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Craw Wurm");
            t.lands(P0, "Island", 4);
            let c = t.graveyard(P0, n);
            t.cast(P0, c).method(DISTURB).target(b).go();
            t.resolve_all();
            let aura = t.g.current(c);
            assert_eq!(t.obj_now(aura).attached_to, Some(obj(b)));
            to_blocks(t, &[b], &[(x, b)]);
            assert!(!t.g.is_blocking(x), "attacking alone");
            finish_combat(t);
            assert_eq!(t.life(P1), 17);
            p0_next_turn(t);
            declared(t, &[other]);
            assert!(legal_blocks(t, P1, &[(x, other)]), "not enchanted");
            finish_combat(t);
            assert_eq!(t.life(P1), 14);
            // With another attacker it can be blocked, until it's the only one left.
            p0_next_turn(t);
            declared(t, &[b, other]);
            assert!(legal_blocks(t, P1, &[(x, b)]));
            mtg_engine::combat::remove_from_combat(&mut t.g, other);
            assert!(!legal_blocks(t, P1, &[(x, b)]), "attacking alone now");
            finish_combat(t);
            assert_eq!(t.life(P1), 11);
            ruling!(
                "Gutter Skulker // Gutter Shortcut",
                "removing the other creature from combat doesn't cause it to become unblocked."
            );
            p0_next_turn(t);
            to_blocks(t, &[b, other], &[(x, b)]);
            assert!(t.g.is_blocking(x));
            mtg_engine::combat::remove_from_combat(&mut t.g, other);
            t.g.recompute();
            finish_combat(t);
            assert_eq!(t.life(P1), 11, "still blocked");
            assert!(!t.on_battlefield(b));
        }),
        // "Enchanted creature gets +2/+2. Enchanted creature can't be blocked as long as you
        // control a Gate."
        ("Way of the Thief", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            on(t, n, b);
            let x = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Azorius Guildgate");
            t.battlefield(P0, "Hallowed Fountain");
            assert_eq!([pt(t, b), pt(t, other)], [(4, 4), (2, 2)]);
            declared(t, &[b, other]);
            assert!(legal_blocks(t, P1, &[(x, b)]), "only P1 has a Gate");
            let gate = t.battlefield(P0, "Azorius Guildgate");
            assert!(!legal_blocks(t, P1, &[(x, b)]), "P0 has a Gate");
            assert!(legal_blocks(t, P1, &[(x, other)]), "not enchanted");
            leaves(t, gate);
            assert!(legal_blocks(t, P1, &[(x, b)]));
            t.battlefield(P0, "Izzet Guildgate");
            block(t, P1, &[(x, other)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 16);
            // "You" is the Aura's controller, not the creature's.
            let theirs = t.battlefield(P1, "Grizzly Bears");
            on(t, n, theirs);
            let y = t.battlefield(P0, "Craw Wurm");
            t.advance_to(P1, Step::Upkeep);
            declare(t, &[(theirs, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!legal_blocks(t, P0, &[(y, theirs)]));
            for g in t.named_on_battlefield("Izzet Guildgate") {
                leaves(t, g);
            }
            assert!(
                legal_blocks(t, P0, &[(y, theirs)]),
                "P1's Gate doesn't count"
            );
        }),
        // "Enchanted creature can't be blocked except by artifact creatures and/or white
        // creatures."
        ("Seeker", |t, n| {
            let b = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let s = on(t, n, b);
            let green = t.battlefield(P1, "Grizzly Bears");
            let white = t.battlefield(P1, "Pearled Unicorn");
            let artifact = t.battlefield(P1, "Bronze Sable");
            declared(t, &[b, other]);
            assert!(!legal_blocks(t, P1, &[(green, b)]), "neither");
            assert!(legal_blocks(t, P1, &[(green, other)]), "not enchanted");
            assert!(legal_blocks(t, P1, &[(white, b)]), "white");
            assert!(legal_blocks(t, P1, &[(artifact, b)]), "artifact");
            assert!(legal_blocks(t, P1, &[(white, b), (artifact, b)]), "and/or");
            assert!(
                !legal_blocks(t, P1, &[(white, b), (green, b)]),
                "each blocker"
            );
            block(t, P1, &[(white, b), (artifact, b), (green, other)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 20);
            assert!(!t.on_battlefield(b), "2 + 2 damage");
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
        }),
        // "Enchanted creature can't attack. Threshold — Enchanted creature can't block as long
        // as there are seven or more cards in your graveyard."
        ("Kirtar's Desire", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let free = t.battlefield(P1, "Craw Wurm");
            on(t, n, theirs);
            // It can't attack, without threshold too.
            t.set_step(P1, Step::BeginningOfCombat);
            assert!(!legal_attack(t, &[(theirs, pl(P0))]));
            assert!(legal_attack(t, &[(free, pl(P0))]));
            t.set_step(P0, Step::PrecombatMain);
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
            }
            for _ in 0..8 {
                t.graveyard(P1, "Forest");
            }
            declared(t, &[a]);
            assert!(legal_blocks(t, P1, &[(theirs, a)]), "six, P1's don't count");
            let last = t.graveyard(P0, "Shock");
            assert!(!legal_blocks(t, P1, &[(theirs, a)]), "threshold");
            assert!(legal_blocks(t, P1, &[(free, a)]), "not enchanted");
            leaves(t, last);
            block(t, P1, &[(theirs, a)]);
            finish_combat(t);
            assert!(!t.on_battlefield(a), "it blocked with six");
            let a = t.battlefield(P0, "Hill Giant");
            t.graveyard(P0, "Shock");
            p0_next_turn(t);
            to_blocks(t, &[a], &[(theirs, a)]);
            assert!(!t.g.is_blocking(theirs));
            finish_combat(t);
            assert_eq!(t.life(P1), 17);
        }),
        // "Enchanted creature has 'At the beginning of your upkeep, target opponent gains
        // control of this creature unless you sacrifice a land.'"
        ("Custody Battle", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Hill Giant");
            let aura = on(t, n, c);
            let forest = t.battlefield(P1, "Forest");
            let ring = t.battlefield(P1, "Sol Ring");
            // P1 sacrifices a land.
            t.advance_to(P1, Step::Upkeep);
            t.answer_targets(P1, &[pl(P0)]);
            t.settle();
            assert_eq!(waiting(t), 1, "the enchanted Giant only");
            let o = target_choices(t, P1).pop().unwrap();
            assert_eq!(o, vec![pl(P0), pl(P2)], "an opponent of P1's");
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[obj(forest)]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.zone(forest), Zone::Graveyard(P1), "sacrificed");
            assert_eq!(t.obj_now(c).controller, P1);
            // P1 could, but doesn't. Not in another player's upkeep.
            t.battlefield(P1, "Forest");
            t.advance_to(P2, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(t), 0, "P2's upkeep");
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(t), 0, "the Aura's controller's upkeep");
            t.advance_to(P1, Step::Upkeep);
            t.answer_targets(P1, &[pl(P0)]);
            t.answer_yes(P1, false);
            t.answer_choose(P1, &[]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.obj_now(c).controller, P0, "the target gains control");
            assert_eq!(t.obj_now(other).controller, P1);
            assert_eq!(untapped(t, P1, "Forest"), 1, "no land sacrificed");
            assert!(t.on_battlefield(ring));
            // Now "you" is P0, who has no land to sacrifice.
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_yes(P0, true);
            t.settle();
            let o = target_choices(t, P0).pop().unwrap();
            assert_eq!(o, vec![pl(P1), pl(P2)]);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.obj_now(c).controller, P2);
            // The control change has no duration; the ability goes with the Aura.
            leaves(t, aura);
            assert_eq!(t.obj_now(c).controller, P2);
            t.advance_to(P2, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(t), 0);
        }),
    ]);
}

/// "Each creature you control can't be blocked as long as defending player controls an
/// artifact land." With several defending players, the one meant is determined for each
/// attacking creature: the player it's attacking (CR 508.5a, 802.2a).
#[test]
fn the_defending_player_is_determined_for_each_attacking_creature() {
    cr!("508.5", "508.5a", "802.2a", "509.1b");
    supported("Tanglewalker");
    for (with, own) in [(P1, P1), (P1, P2), (P2, P1), (P2, P2)] {
        // One player has an artifact land, the other an artifact and a land. Tanglewalker
        // itself attacks either of them.
        let mut t = TestGame::new(3);
        let s = t.battlefield(P0, "Tanglewalker");
        let a = t.battlefield(P0, "Hill Giant");
        let b = t.battlefield(P0, "Hill Giant");
        let without = if with == P1 { P2 } else { P1 };
        t.battlefield(with, "Seat of the Synod");
        t.battlefield(without, "Sol Ring");
        t.battlefield(without, "Forest");
        let x = t.battlefield(P1, "Craw Wurm");
        let y = t.battlefield(P2, "Craw Wurm");
        declare(&mut t, &[(s, pl(own)), (a, pl(P1)), (b, pl(P2))]);
        t.advance_to(P0, Step::DeclareAttackers);
        assert_eq!(t.g.attackers().len(), 3);
        let got = [
            legal_blocks(&mut t, P1, &[(x, a)]),
            legal_blocks(&mut t, P2, &[(y, b)]),
            legal_blocks(&mut t, own, &[(if own == P1 { x } else { y }, s)]),
        ];
        assert_eq!(
            got,
            [with != P1, with != P2, with != own],
            "{with:?} has the artifact land; Tanglewalker attacks {own:?}"
        );
    }
}
