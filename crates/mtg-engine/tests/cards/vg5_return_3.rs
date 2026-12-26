//! Structure-coverage tests (item `verified-gap-5`): spells that return a target card from
//! a graveyard to a hand or put one onto the battlefield, with their riders, each alone
//! keeping a round-trip card from being verified. Each case checks the exact set of cards
//! that may be targeted (a near miss for each word of the description, and which
//! graveyards count), where the card went and under whose control, tapped or untapped, and
//! what else happened to it.

use super::vg5_common::*;
use super::vg5_return::*;
use super::vg5_return_2::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::{ring_bearer, the_ring};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Casts the half (or Adventure) `half` of `name` from P0's hand, paid with `lands` added
/// for it, choosing `slots` for its target choices, and resolves the stack.
pub fn play_half(
    t: &mut TestGame,
    name: &str,
    half: u8,
    lands: &[&str],
    slots: &[&[Entity]],
) -> ObjectId {
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    let s = t.cast(P0, c).method(CastMethod::Half(half)).go();
    t.resolve_all();
    s
}

/// Checks that the Adventure spell `spell` was exiled as it resolved and that P0 may then
/// cast it from exile, for its own mana cost, as the permanent card it is (CR 716.3d).
pub fn then_cast_from_exile(t: &mut TestGame, spell: ObjectId, name: &str) {
    assert_eq!(t.zone(spell), Zone::Exile, "on an adventure");
    let c = t.g.current(spell);
    assert!(t.cast(P0, c).try_go().is_err(), "it isn't free");
    for l in lands_for(name) {
        t.battlefield(P0, l);
    }
    t.cast(P0, c).go();
    t.resolve_all();
    entered(t, spell, P0, false);
}

#[test]
fn return_a_card_from_your_graveyard_to_your_hand() {
    cr!("115.1a", "601.2c", "608.2c", "400.7");
    cases(&[
        // "Return target artifact, enchantment, or legendary card from your graveyard to
        // your hand." (Adventure)
        ("Crystal Dragon // Rob the Hoard", |t, n| {
            cr!("716.3a", "716.3d");
            let a = t.graveyard(P0, "Sol Ring");
            let e = t.graveyard(P0, "Glorious Anthem");
            let l = t.graveyard(P0, "Yargle, Goliath of Otaria");
            let ls = t.graveyard(P0, "Karn's Temporal Sundering");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Divination"),
                t.graveyard(P0, "Forest"),
                t.graveyard(P1, "Sol Ring"),
            ];
            let s = play_half(t, n, 1, &["Plains", "Wastes"], &[&[obj(l)]]);
            legal(t, &[a, e, l, ls]);
            went(t, &[l], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[a, e, ls]);
            ruling!(
                "Crystal Dragon // Rob the Hoard",
                "If a spell is cast as an Adventure, its controller exiles it instead of putting it into its owner’s graveyard as it resolves. For as long as it remains exiled, that player may cast it as a permanent spell."
            );
            then_cast_from_exile(t, s, n);
            assert_eq!(pt(t, s), (4, 4));
        }),
        // "Return target creature or land card from your graveyard to your hand."
        // (Adventure)
        ("Virtue of Strength // Garenbrig Growth", |t, n| {
            cr!("716.3a", "716.3d");
            let c = t.graveyard(P0, "Hill Giant");
            let l = t.graveyard(P0, "Tundra");
            let stay = [
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P0, "Glorious Anthem"),
                t.graveyard(P0, "Divination"),
                t.graveyard(P1, "Hill Giant"),
                t.graveyard(P1, "Forest"),
            ];
            let s = play_half(t, n, 1, &["Forest"], &[&[obj(l)]]);
            legal(t, &[c, l]);
            went(t, &[l], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[c]);
            then_cast_from_exile(t, s, n);
            assert!(is_a(t, s, CardType::Enchantment));
            play_half(t, n, 1, &["Forest"], &[&[obj(c)]]);
            went(t, &[c], Zone::Hand(P0));
        }),
        // "Return target artifact or enchantment card from your graveyard to your hand."
        ("Argivian Find", |t, n| {
            let a = t.graveyard(P0, "Sol Ring");
            let e = t.graveyard(P0, "Glorious Anthem");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Forest"),
                t.graveyard(P0, "Ajani Goldmane"),
                t.graveyard(P0, "Shock"),
                t.graveyard(P1, "Sol Ring"),
            ];
            play(t, n, &[&[obj(a)]]);
            legal(t, &[a, e]);
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &stay);
            play(t, n, &[&[obj(e)]]);
            went(t, &[e], Zone::Hand(P0));
        }),
        // "Return target multicolored card from your graveyard to your hand."
        ("Reborn Hope", |t, n| {
            cr!("105.2b", "709.4b");
            let c = t.graveyard(P0, "Watchwolf");
            let i = t.graveyard(P0, "Lightning Helix");
            // The colors of both halves.
            let split = t.graveyard(P0, "Assault // Battery");
            let stay = [
                t.graveyard(P0, "Grizzly Bears"),
                t.graveyard(P0, "Shock"),
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P0, "Tundra"),
                t.graveyard(P1, "Watchwolf"),
            ];
            play(t, n, &[&[obj(i)]]);
            legal(t, &[c, i, split]);
            went(t, &[i], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[c, split]);
        }),
        // "Return target black creature card from your graveyard to your hand. / Madness
        // {0}"
        ("Call to the Netherworld", |t, n| {
            cr!("105.2", "702.35a");
            let b = t.graveyard(P0, "Bog Imp");
            let ub = t.graveyard(P0, "Sivitri Scarzam");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Ornithopter"),
                t.graveyard(P0, "Zombie Infestation"),
                t.graveyard(P1, "Bog Imp"),
            ];
            play(t, n, &[&[obj(ub)]]);
            legal(t, &[b, ub]);
            went(t, &[ub], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[b]);
            // Discarded in an opponent's turn, it's cast for {0}.
            ruling!(
                "Call to the Netherworld",
                "For example, you can cast a sorcery with madness if you discard it during an opponent's turn."
            );
            t.set_step(P1, Step::PrecombatMain);
            let c = t.hand(P0, n);
            t.answer_yes(P0, true).answer_targets(P0, &[obj(b)]);
            t.g.discard(P0, c, None);
            assert_eq!(t.zone(c), Zone::Exile);
            t.g.flush_events();
            t.resolve_all();
            went(t, &[b], Zone::Hand(P0));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
        // "Return target creature card from your graveyard to your hand. The Ring tempts
        // you."
        ("Sam's Desperate Rescue", |t, n| {
            cr!("701.54a", "608.2b");
            let c = t.graveyard(P0, "Hill Giant");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(b)]);
            play(t, n, &[&[obj(c)]]);
            legal(t, &[c]);
            went(t, &[c], Zone::Hand(P0));
            unmoved(t, &stay);
            chose_among(t, P0, &[a, b], (1, 1));
            assert_eq!(ring_bearer(&t.g, P0), Some(b));
            assert!(the_ring(&t.g, P0).is_some() && the_ring(&t.g, P1).is_none());
            ruling!(
                "Sam's Desperate Rescue",
                "The Ring can tempt you even if you don't control a creature."
            );
            let mut t2 = TestGame::new(2);
            let c = t2.graveyard(P0, "Hill Giant");
            play(&mut t2, n, &[&[obj(c)]]);
            assert!(the_ring(&t2.g, P0).is_some());
            assert_eq!(ring_bearer(&t2.g, P0), None);
            ruling!(
                "Sam's Desperate Rescue",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Ring won't tempt you."
            );
            let mut t3 = TestGame::new(2);
            let c = t3.graveyard(P0, "Hill Giant");
            t3.battlefield(P0, "Grizzly Bears");
            cast_losing_target(&mut t3, n, c);
            assert!(the_ring(&t3.g, P0).is_none());
        }),
        // "Kicker {3} / Return target creature card from your graveyard to your hand. If
        // this spell was kicked, instead return two target creature cards from your
        // graveyard to your hand."
        ("Blood Beckoning", |t, n| {
            cr!("702.33a", "702.33d", "601.2b");
            let a = t.graveyard(P0, "Hill Giant");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            // Kicked, it needs two targets.
            no_kicker(t, c, a);
            let b = t.graveyard(P0, "Grizzly Bears");
            let d = t.graveyard(P0, "Craw Wurm");
            one_land_short(t, c, a);
            let k = asked_targets(t).len();
            t.cast(P0, c).kicked(true).targets(&ents(&[a, b])).go();
            legal_from_end(t, 0, &ents(&[a, b, d]), (2, 2));
            assert_eq!(asked_targets(t).len(), k + 1, "instead of the one target");
            assert_eq!(open_lands(t, P0), 0, "{{3}}{{B}}");
            t.resolve_all();
            went(t, &[a, b], Zone::Hand(P0));
            unmoved(t, &[d]);
            unmoved(t, &stay);
            // Not kicked: one, for {B}.
            let e = t.graveyard(P0, "Grizzly Bears");
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            t.cast(P0, c).kicked(false).target(d).go();
            legal(t, &[d, e]);
            assert_eq!(open_lands(t, P0), 3);
            t.resolve_all();
            went(t, &[d], Zone::Hand(P0));
            unmoved(t, &[e]);
        }),
        // "Return target card from your graveyard to your hand. Clash with an opponent. If
        // you win, untap all Forests you control. / Exile Woodland Guidance."
        ("Woodland Guidance", |t, n| {
            cr!("701.30b", "701.30d", "305.6");
            for (mine, theirs, won) in [
                ("Hill Giant", "Centaur Courser", true),
                ("Hill Giant", "Hill Giant", false),
                ("Centaur Courser", "Hill Giant", false),
            ] {
                *t = TestGame::new(2);
                let c = t.graveyard(P0, "Shock");
                let l = t.graveyard(P0, "Forest");
                let other = t.graveyard(P1, "Shock");
                let forests = [t.battlefield(P0, "Forest"), t.battlefield(P0, "Bayou")];
                let not = [t.battlefield(P0, "Swamp"), t.battlefield(P1, "Forest")];
                let elf = t.battlefield(P0, "Llanowar Elves");
                t.library_top(P0, mine);
                t.library_top(P1, theirs);
                let k = pay(t, P0, n);
                let paid: Vec<_> = subtype_ids(t, P0, "Forest")
                    .into_iter()
                    .filter(|f| !forests.contains(f))
                    .collect();
                for id in forests.iter().chain(&not).chain([&elf]) {
                    t.g.objects[id.0 as usize].tapped = true;
                }
                let s = t.cast(P0, k).target(c).go();
                assert!(tapped(t, paid[0]), "{{G}}");
                t.resolve_all();
                legal(t, &[c, l]);
                went(t, &[c], Zone::Hand(P0));
                unmoved(t, &[l, other]);
                for f in forests.iter().chain(&paid) {
                    assert_eq!(tapped(t, *f), !won, "{mine} against {theirs}");
                }
                assert!(not.iter().all(|x| tapped(t, *x)) && tapped(t, elf));
                assert_eq!(t.zone(s), Zone::Exile);
            }
        }),
    ]);
}

/// How many copies of spells were made this turn.
fn copies(t: &TestGame) -> usize {
    let copied = |e: &&Event| matches!(e, Event::SpellCopied { .. });
    t.g.turn_events.iter().filter(copied).count()
}

/// Casts conspire spell `n` (a pair of `helper`s of its color tapped for it) at `a` with
/// its copy at `b`.
fn conspire(t: &mut TestGame, n: &str, helper: &str, a: ObjectId, b: ObjectId) {
    let h = [t.battlefield(P0, helper), t.battlefield(P0, helper)];
    // Of another color, or not P0's.
    let no = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P1, helper),
    ];
    let c = pay(t, P0, n);
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_choose(P0, &ents(&h));
    t.answer_targets(P0, &[obj(a)]);
    t.cast(P0, c).go();
    chose_among(t, P0, &h, (2, 2));
    assert!(h.iter().all(|x| tapped(t, *x)) && no.iter().all(|x| !tapped(t, *x)));
    assert_eq!(copies(t), 0, "not until the ability resolves");
    t.answer_yes(P0, true).answer_targets(P0, &[obj(b)]);
    t.resolve_all();
    assert_eq!(copies(t), 1);
}

#[test]
fn return_a_card_from_any_graveyard_to_its_owners_hand() {
    cr!("115.1a", "601.2c", "608.2c", "400.3", "400.7");
    cases(&[
        // "Return target artifact or enchantment card from a graveyard to its owner's
        // hand." Conspire.
        ("Mine Excavation", |t, n| {
            cr!("702.78a", "707.10c");
            let a = t.graveyard(P0, "Sol Ring");
            let e = t.graveyard(P1, "Glorious Anthem");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P1, "Forest"),
                t.graveyard(P1, "Shock"),
                t.battlefield(P1, "Sol Ring"),
            ];
            play(t, n, &[&[obj(e)]]);
            legal(t, &[a, e]);
            went(t, &[e], Zone::Hand(P1));
            unmoved(t, &stay);
            unmoved(t, &[a]);
            assert_eq!(copies(t), 0, "not conspired");
            let b = t.graveyard(P1, "Mind Stone");
            conspire(t, n, "Suntail Hawk", a, b);
            went(t, &[a], Zone::Hand(P0));
            went(t, &[b], Zone::Hand(P1));
        }),
        // "Return target creature card from a graveyard to its owner's hand." Conspire.
        ("Disturbing Plot", |t, n| {
            cr!("702.78a", "707.10c");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P1, "Ornithopter");
            let stay = [
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P1, "Forest"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            play(t, n, &[&[obj(b)]]);
            legal(t, &[a, b]);
            went(t, &[b], Zone::Hand(P1));
            unmoved(t, &stay);
            unmoved(t, &[a]);
            assert_eq!(copies(t), 0, "not conspired");
            let c = t.graveyard(P1, "Grizzly Bears");
            conspire(t, n, "Bog Imp", c, a);
            went(t, &[a], Zone::Hand(P0));
            went(t, &[c], Zone::Hand(P1));
        }),
        // "Return target creature card from a graveyard to its owner's hand. Clash with an
        // opponent. If you win, return Revive the Fallen to its owner's hand."
        ("Revive the Fallen", |t, n| {
            cr!("701.30b", "701.30d", "608.2b");
            for (mine, theirs, won) in [
                ("Hill Giant", "Centaur Courser", true),
                ("Hill Giant", "Hill Giant", false),
                ("Forest", "Centaur Courser", false),
            ] {
                *t = TestGame::new(2);
                let a = t.graveyard(P0, "Hill Giant");
                let b = t.graveyard(P1, "Grizzly Bears");
                let r = t.graveyard(P1, "Sol Ring");
                t.library_top(P0, mine);
                t.library_top(P1, theirs);
                let s = play(t, n, &[&[obj(b)]]);
                legal(t, &[a, b]);
                went(t, &[b], Zone::Hand(P1));
                unmoved(t, &[a, r]);
                ruling!(
                    "Revive the Fallen",
                    "If you don't win the clash, the spell is put into the graveyard from the stack as normal."
                );
                let z = if won {
                    Zone::Hand(P0)
                } else {
                    Zone::Graveyard(P0)
                };
                assert_eq!(t.zone(s), z, "{mine} against {theirs}");
            }
            ruling!(
                "Revive the Fallen",
                "There is no clash, and the spell card won't be returned to your hand."
            );
            let mut t2 = TestGame::new(2);
            let a = t2.graveyard(P0, "Hill Giant");
            t2.library_top(P0, "Craw Wurm");
            cast_losing_target(&mut t2, n, a);
            assert!(!t2
                .offered()
                .iter()
                .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
        }),
        // "Return target creature or land card from a graveyard to its owner's hand. You
        // gain 6 life."
        ("Pulse of Murasa", |t, n| {
            cr!("119.3", "608.2b");
            let c = t.graveyard(P0, "Hill Giant");
            let l = t.graveyard(P1, "Tundra");
            let stay = [
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P1, "Shock"),
                t.graveyard(P1, "Glorious Anthem"),
            ];
            play(t, n, &[&[obj(l)]]);
            legal(t, &[c, l]);
            went(t, &[l], Zone::Hand(P1));
            unmoved(t, &stay);
            unmoved(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 20));
            ruling!("Pulse of Murasa", "You won’t gain 6 life.");
            cast_losing_target(t, n, c);
            assert_eq!(t.life(P0), 26);
        }),
        // "Return target creature card from a graveyard and target creature on the
        // battlefield to their owners' hands."
        ("Rise // Fall", |t, n| {
            cr!("709.3a");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P1, "Grizzly Bears");
            let c = lent(t, P0, "Craw Wurm", P1);
            let d = t.battlefield(P0, "Llanowar Elves");
            let stay = [
                t.graveyard(P0, "Sol Ring"),
                t.battlefield(P1, "Sol Ring"),
                t.battlefield(P1, "Forest"),
            ];
            let s = play_half(t, n, 0, &["Island", "Swamp"], &[&[obj(b)], &[obj(c)]]);
            legal_from_end(t, 1, &ents(&[a, b]), (1, 1));
            legal_from_end(t, 0, &ents(&[c, d]), (1, 1));
            went(t, &[b], Zone::Hand(P1));
            went(t, &[c], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[a, d]);
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn return_a_card_from_your_graveyard_to_the_battlefield() {
    cr!("115.1a", "601.2c", "608.2c", "400.7", "110.2a");
    cases(&[
        // "Return target artifact card from your graveyard to the battlefield. If it's a
        // Vehicle, it becomes an artifact creature."
        ("Tune Up", |t, n| {
            cr!("301.7");
            let v = t.graveyard(P0, "Smuggler's Copter");
            let a = t.graveyard(P0, "Sol Ring");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Glorious Anthem"),
                t.graveyard(P1, "Sol Ring"),
            ];
            let other = t.battlefield(P0, "Smuggler's Copter");
            play(t, n, &[&[obj(v)]]);
            legal(t, &[v, a]);
            let v = entered(t, v, P0, false);
            unmoved(t, &stay);
            assert!(is_a(t, v, CardType::Creature) && is_a(t, v, CardType::Artifact));
            assert!(t.obj_now(v).chars.has_subtype("Vehicle"));
            assert_eq!(pt(t, v), (3, 3));
            assert!(!is_a(t, other, CardType::Creature));
            play(t, n, &[&[obj(a)]]);
            let a = entered(t, a, P0, false);
            assert!(!is_a(t, a, CardType::Creature), "not a Vehicle");
            // No duration.
            after_turn(t);
            assert!(is_a(t, v, CardType::Creature));
        }),
        // "Return target creature card from your graveyard to the battlefield. Sacrifice
        // that creature at the beginning of the next end step."
        ("Footsteps of the Goryo", |t, n| {
            cr!("603.7", "603.7c", "701.21a");
            let a = t.graveyard(P0, "Hill Giant");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            let b = t.graveyard(P0, "Grizzly Bears");
            let c = t.graveyard(P0, "Craw Wurm");
            let mine = t.battlefield(P0, "Grizzly Bears");
            play(t, n, &[&[obj(a)]]);
            legal(t, &[a, b, c]);
            unmoved(t, &stay);
            play(t, n, &[&[obj(b)]]);
            play(t, n, &[&[obj(c)]]);
            let [a, b, c] = [a, b, c].map(|x| entered(t, x, P0, false));
            // One has left and returned as a new object; one is another player's now.
            t.g.move_object(b, Zone::Hand(P0), MoveCause::Effect, None);
            let b = t.g.current(b);
            t.g.move_object(b, Zone::Battlefield, MoveCause::Effect, Some(P0));
            let b = t.g.current(b);
            assert!(t.on_battlefield(b));
            t.g.objects[c.0 as usize].base_controller = P1;
            t.g.dirty = true;
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            unmoved(t, &[a, b, c]);
            assert_eq!(t.obj_now(c).controller, P1);
            p0_end(t);
            went(t, &[a], Zone::Graveyard(P0));
            unmoved(t, &[b, c, mine]);
        }),
        // "Return target creature card from your graveyard to the battlefield. Suspect it."
        ("It Doesn't Add Up", |t, n| {
            cr!("701.60a", "701.60c", "702.111b");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            let mine = t.battlefield(P0, "Hill Giant");
            play(t, n, &[&[obj(a)]]);
            legal(t, &[a, b]);
            let a = entered(t, a, P0, false);
            unmoved(t, &stay);
            assert!(t.obj_now(a).suspected && !t.obj_now(mine).suspected);
            works(t, a, &[KeywordKind::Menace]);
            assert!(!kw(t, mine, KeywordKind::Menace));
            ruling!(
                "It Doesn't Add Up",
                "It gains menace and \"This creature can't block\" for as long as it's suspected."
            );
            // P1 attacks: only the other Giant may block.
            let x = t.battlefield(P1, "Grizzly Bears");
            declare_p1_attack(t, x);
            let blockers = t.asked().into_iter().rev().find_map(|(p, d)| match d {
                Decision::DeclareBlockers { options } if p == P0 => Some(options),
                _ => None,
            });
            let blockers: Vec<_> = blockers.unwrap().into_iter().map(|(b, _)| b).collect();
            assert_eq!(blockers, vec![mine]);
            // One creature can't block it alone.
            t.advance_to(P0, Step::PrecombatMain);
            let l = t.life(P1);
            let y = t.battlefield(P1, "Craw Wurm");
            t.attack(&[(a, pl(P1))], &[(y, a)]);
            assert_eq!(t.life(P1), l - 3, "unblocked");
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
            let z = t.battlefield(P1, "Craw Wurm");
            t.attack(&[(a, pl(P1))], &[(y, a), (z, a)]);
            assert_eq!(t.life(P1), l - 3, "blocked by two");
            went(t, &[a], Zone::Graveyard(P0));
        }),
        // "Return target creature card from your graveyard to the battlefield. That
        // creature explores, then it explores again."
        ("Defossilize", |t, n| {
            cr!("701.44a");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            let lib = stack_library(t, P0, &["Swamp", "Shock", "Divination"]);
            t.answer_yes(P0, true);
            play(t, n, &[&[obj(a)]]);
            legal(t, &[a, b]);
            let a = entered(t, a, P0, false);
            unmoved(t, &stay);
            went(t, &lib[..1], Zone::Hand(P0));
            went(t, &lib[1..2], Zone::Graveyard(P0));
            unmoved(t, &lib[2..]);
            assert_eq!(t.counters(a, "+1/+1"), 1);
            ruling!(
                "Defossilize",
                "If you reveal a nonland card when a creature explores and leave it on top of your library, then the creature explores again immediately afterwards, you'll reveal the same card again."
            );
            t.answer_yes(P0, false).answer_yes(P0, true);
            play(t, n, &[&[obj(b)]]);
            let b = entered(t, b, P0, false);
            assert_eq!((t.counters(b, "+1/+1"), t.counters(a, "+1/+1")), (2, 1));
            went(t, &lib[2..], Zone::Graveyard(P0));
            ruling!(
                "Defossilize",
                "If no card is revealed, most likely because that player's library is empty, the exploring creature receives a +1/+1 counter."
            );
            let mut t2 = TestGame::new(2);
            t2.g.players[0].library.clear();
            let a = t2.graveyard(P0, "Hill Giant");
            play(&mut t2, n, &[&[obj(a)]]);
            assert_eq!(t2.counters(a, "+1/+1"), 2);
        }),
        // "Kicker {4} / Return target creature card from your graveyard to your hand. If
        // this spell was kicked, instead put that card onto the battlefield tapped."
        ("Zuko's Conviction", |t, n| {
            cr!("702.33a", "702.33d", "110.5b");
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let stay = [t.graveyard(P0, "Sol Ring"), t.graveyard(P1, "Hill Giant")];
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 4);
            let c = t.hand(P0, n);
            t.cast(P0, c).kicked(false).target(a).go();
            legal(t, &[a, b]);
            assert_eq!(open_lands(t, P0), 4);
            t.resolve_all();
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &stay);
            t.battlefield(P0, "Swamp");
            let c = t.hand(P0, n);
            one_land_short(t, c, b);
            t.cast(P0, c).kicked(true).target(b).go();
            assert_eq!(open_lands(t, P0), 0, "{{4}}{{B}}");
            t.resolve_all();
            entered(t, b, P0, true);
            assert_eq!(t.hand_size(P0), 1, "only the Giant");
        }),
        // "Return target creature card with mana value 3 or less from your graveyard to
        // the battlefield tapped."
        ("Helping Hand", |t, n| {
            cr!("202.3", "110.5b");
            let three = t.graveyard(P0, "Centaur Courser");
            let one = t.graveyard(P0, "Llanowar Elves");
            ruling!(
                "Helping Hand",
                "If a card in a graveyard has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            let x = t.graveyard(P0, "Endless One");
            let stay = [
                t.graveyard(P0, "Hill Giant"),
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P1, "Grizzly Bears"),
            ];
            play(t, n, &[&[obj(three)]]);
            legal(t, &[three, one, x]);
            entered(t, three, P0, true);
            unmoved(t, &stay);
            unmoved(t, &[one, x]);
        }),
        // "Return target creature or planeswalker card with mana value 6 or less from your
        // graveyard to the battlefield. / Empower Jace 2."
        ("Rewrite Regrets", |t, n| {
            cr!("202.3", "701.71a");
            let c = t.graveyard(P0, "Craw Wurm");
            let pw = t.graveyard(P0, "Jace, Arcane Strategist");
            let stay = [
                t.graveyard(P0, "Serra Avatar"),
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P0, "Glorious Anthem"),
                t.graveyard(P0, "Forest"),
                t.graveyard(P1, "Grizzly Bears"),
            ];
            play(t, n, &[&[obj(pw)]]);
            legal(t, &[c, pw]);
            let j = entered(t, pw, P0, false);
            unmoved(t, &stay);
            unmoved(t, &[c]);
            // That Jace isn't a token: one is created, and it gets the counters.
            assert_eq!(t.counters(j, "loyalty"), 4);
            assert_jace(t, 2);
            play(t, n, &[&[obj(c)]]);
            entered(t, c, P0, false);
            assert_jace_token(t, 3);
        }),
        // "Return target nonland permanent card from your graveyard to the battlefield. /
        // Paradigm"
        ("Restoration Seminar", |t, n| {
            cr!("110.4a", "702.192a");
            let c = t.graveyard(P0, "Hill Giant");
            let e = t.graveyard(P0, "Glorious Anthem");
            let pw = t.graveyard(P0, "Ajani Goldmane");
            let siege = t.graveyard(P0, "Invasion of Segovia");
            let stay = [
                t.graveyard(P0, "Forest"),
                t.graveyard(P0, "Dryad Arbor"),
                t.graveyard(P0, "Shock"),
                t.graveyard(P0, "Divination"),
                t.graveyard(P1, "Sol Ring"),
            ];
            let s = play(t, n, &[&[obj(pw)]]);
            legal(t, &[c, e, pw, siege]);
            entered(t, pw, P0, false);
            assert_eq!(t.counters(pw, "loyalty"), 4);
            unmoved(t, &stay);
            assert_eq!(t.zone(s), Zone::Exile);
            // A copy is cast for free in P0's next first main phase, but not in P1's.
            t.advance_to(P1, Step::PrecombatMain);
            t.resolve_all();
            unmoved(t, &[c, e, siege]);
            t.answer_yes(P0, true).answer_targets(P0, &[obj(e)]);
            t.advance_to(P0, Step::PrecombatMain);
            t.resolve_all();
            legal(t, &[c, e, siege]);
            entered(t, e, P0, false);
            unmoved(t, &[c, siege]);
            unmoved(t, &stay);
        }),
    ]);
}

/// P1 attacks P0 with `x` in P1's next turn, and P0 is asked to block.
fn declare_p1_attack(t: &mut TestGame, x: ObjectId) {
    t.advance_to(P1, Step::PrecombatMain);
    declare(t, &[(x, pl(P0))]);
    t.advance_to(P1, Step::EndOfCombat);
    assert_eq!(t.life(P0), 18, "unblocked");
}

/// Asserts that P0 controls exactly one token, a Jace with `loyalty` loyalty counters.
fn assert_jace_token(t: &TestGame, loyalty: u32) {
    let ts = all_tokens(t, P0);
    assert_eq!(ts.len(), 1);
    assert!(t.obj_now(ts[0]).chars.has_subtype("Jace"));
    assert_eq!(t.counters(ts[0], "loyalty"), loyalty);
}

/// {4}{B/R}{B/R}
const PULL_LANDS: [&str; 6] = ["Swamp", "Mountain", "Wastes", "Wastes", "Wastes", "Wastes"];

/// P0 casts Pull on a Hill Giant and a Craw Wurm in P1's graveyard; returns them.
fn pulled(t: &mut TestGame) -> [ObjectId; 2] {
    let ids = [t.graveyard(P1, "Hill Giant"), t.graveyard(P1, "Craw Wurm")];
    play_half(t, "Push // Pull", 1, &PULL_LANDS, &[&ents(&ids)]);
    ids.map(|x| entered(t, x, P0, false))
}

#[test]
fn pull_sacrifices_the_ones_still_controlled() {
    cr!("603.7c", "609.3", "701.21a");
    // "... Sacrifice them at the beginning of the next end step." P1 controls one of the
    // two by then: P0 can't sacrifice that one, but still sacrifices the other.
    supported("Push // Pull");
    for lost in [0, 1] {
        let mut t = TestGame::new(2);
        let ids = pulled(&mut t);
        t.g.objects[ids[lost].0 as usize].base_controller = P1;
        t.g.dirty = true;
        p0_end(&mut t);
        unmoved(&t, &ids[lost..=lost]);
        went(&t, &[ids[1 - lost]], Zone::Graveyard(P1));
    }
}

#[test]
fn put_a_card_from_a_graveyard_onto_the_battlefield_under_your_control() {
    cr!("115.1a", "601.2c", "608.2c", "400.7", "110.2a");
    cases(&[
        // "Put target creature card from a graveyard onto the battlefield under your
        // control. It gains haste."
        ("Grave Upheaval", |t, n| {
            cr!("702.10b", "611.2a");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P1, "Hill Giant");
            let stay = [t.graveyard(P1, "Sol Ring"), t.battlefield(P1, "Craw Wurm")];
            let mine = t.battlefield(P0, "Llanowar Elves");
            play(t, n, &[&[obj(b)]]);
            legal(t, &[a, b]);
            let b = entered(t, b, P0, false);
            assert_eq!(t.obj_now(b).owner, P1);
            unmoved(t, &stay);
            unmoved(t, &[a]);
            assert!(kw(t, b, KeywordKind::Haste) && !kw(t, mine, KeywordKind::Haste));
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 17);
            after_turn(t);
            assert!(kw(t, b, KeywordKind::Haste), "it has no duration");
        }),
        // "Put target creature card from a graveyard onto the battlefield under your
        // control. Proliferate."
        ("Vat Emergence", |t, n| {
            cr!("701.34a");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P1, "Hill Giant");
            let r = t.graveyard(P1, "Sol Ring");
            let x = t.battlefield(P0, "Grizzly Bears");
            let y = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P0, "Ajani Goldmane");
            t.battlefield(P1, "Llanowar Elves");
            t.g.add_counters(obj(x), "+1/+1", 1, None);
            t.g.add_counters(obj(y), "-1/-1", 1, None);
            t.g.add_counters(pl(P1), "poison", 2, None);
            t.answer_choose(P0, &[obj(y), obj(pw), pl(P1)]);
            play(t, n, &[&[obj(b)]]);
            legal(t, &[a, b]);
            entered(t, b, P0, false);
            unmoved(t, &[a, r]);
            let (offer, min, max) = choices_of(t, P0).pop().unwrap();
            same(
                &offer,
                &[obj(x), obj(y), obj(pw), pl(P1)],
                "what has a counter",
            );
            assert_eq!((min, max), (0, 4));
            assert_eq!((t.counters(y, "-1/-1"), t.counters(pw, "loyalty")), (2, 5));
            assert_eq!((t.g.player(P1).poison(), t.counters(x, "+1/+1")), (3, 1));
        }),
        // "Put target creature card from an opponent's graveyard onto the battlefield under
        // your control."
        ("Ashen Powder", |t, n| {
            *t = TestGame::new(3);
            let mine = t.graveyard(P0, "Grizzly Bears");
            let a = t.graveyard(P1, "Hill Giant");
            let b = t.graveyard(P2, "Grizzly Bears");
            let r = t.graveyard(P2, "Sol Ring");
            play(t, n, &[&[obj(b)]]);
            legal(t, &[a, b]);
            let b = entered(t, b, P0, false);
            assert_eq!(t.obj_now(b).owner, P2);
            unmoved(t, &[mine, a, r]);
            kill(t, b);
            assert_eq!(t.zone(b), Zone::Graveyard(P2));
        }),
        // "Put target land card from a graveyard onto the battlefield under your control."
        ("Restore", |t, n| {
            let a = t.graveyard(P0, "Forest");
            let b = t.graveyard(P1, "Tundra");
            let stay = [
                t.graveyard(P1, "Grizzly Bears"),
                t.graveyard(P0, "Sol Ring"),
            ];
            play(t, n, &[&[obj(b)]]);
            legal(t, &[a, b]);
            let b = entered(t, b, P0, false);
            assert_eq!(t.obj_now(b).owner, P1);
            unmoved(t, &stay);
            unmoved(t, &[a]);
            // It isn't the turn's land play.
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).unwrap();
        }),
        // "Put up to two target creature cards from a single graveyard onto the battlefield
        // under your control. They gain haste until end of turn. Sacrifice them at the
        // beginning of the next end step."
        ("Push // Pull", |t, n| {
            cr!("709.3a", "603.7", "701.21a", "702.10b", "611.2a");
            let mine = t.graveyard(P0, "Grizzly Bears");
            let a = t.graveyard(P1, "Hill Giant");
            let b = t.graveyard(P1, "Craw Wurm");
            let c = t.graveyard(P1, "Grizzly Bears");
            let r = t.graveyard(P1, "Sol Ring");
            let other = t.battlefield(P0, "Hill Giant");
            let lands = PULL_LANDS;
            play_half(t, n, 1, &lands, &[&ents(&[a, b])]);
            legal_up_to(t, &[mine, a, b, c], 2);
            let [a, b] = [a, b].map(|x| entered(t, x, P0, false));
            unmoved(t, &[mine, c, r]);
            assert!(kw(t, a, KeywordKind::Haste) && kw(t, b, KeywordKind::Haste));
            assert!(!kw(t, other, KeywordKind::Haste));
            attack_p1(t, &[a, b]);
            assert_eq!(t.life(P1), 11);
            assert!(kw(t, b, KeywordKind::Haste));
            p0_end(t);
            went(t, &[a, b], Zone::Graveyard(P1));
            unmoved(t, &[mine, c, other]);
            // One has died before: the other is still sacrificed.
            let mut t1 = TestGame::new(2);
            let [a, b] = pulled(&mut t1);
            kill(&mut t1, b);
            p0_end(&mut t1);
            went(&t1, &[a, b], Zone::Graveyard(P1));
            // P0 can't sacrifice creatures another player controls; their haste ends.
            let mut t1 = TestGame::new(2);
            let ids = pulled(&mut t1);
            for id in ids {
                t1.g.objects[id.0 as usize].base_controller = P1;
            }
            t1.g.dirty = true;
            p0_end(&mut t1);
            unmoved(&t1, &ids);
            assert!(kw(&mut t1, ids[0], KeywordKind::Haste), "until end of turn");
            after_turn(&mut t1);
            unmoved(&t1, &ids);
            for id in ids {
                assert!(!kw(&mut t1, id, KeywordKind::Haste));
            }
            // Not from two graveyards.
            let mut t2 = TestGame::new(2);
            let x = t2.graveyard(P0, "Grizzly Bears");
            let y = t2.graveyard(P1, "Hill Giant");
            play_half(&mut t2, n, 1, &lands, &[&ents(&[x, y])]);
            assert!(!(t2.on_battlefield(x) && t2.on_battlefield(y)));
            // "Up to two": none.
            let mut t3 = TestGame::new(2);
            let x = t3.graveyard(P0, "Grizzly Bears");
            play_half(&mut t3, n, 1, &lands, &[&[]]);
            unmoved(&t3, &[x]);
        }),
    ]);
}

#[test]
fn mill_then_take_a_card_from_among_them() {
    cr!("701.17a", "701.17c", "608.2c", "608.2d");
    cases(&[
        // "Mill four cards, then you may return a permanent card from among them to your
        // hand."
        ("Midnight Tilling", |t, n| {
            cr!("110.4a");
            let old = t.graveyard(P0, "Hill Giant");
            let names = [
                "Shock",
                "Forest",
                "Glorious Anthem",
                "Divination",
                "Hill Giant",
            ];
            for take in [true, false] {
                let lib = stack_library(t, P0, &names);
                t.answer_yes(P0, take);
                let want: Vec<_> = if take { vec![obj(lib[2])] } else { vec![] };
                t.answer_choose_moved(P0, &want);
                let before = t.graveyard_size(P0);
                let asked = t.asked().len();
                play(t, n, &[]);
                t.clear_answers();
                unmoved(t, &lib[4..]);
                unmoved(t, &[old]);
                let may = t.asked()[asked..].iter().any(|(p, d)| {
                    *p == P0
                        && matches!(d, Decision::YesNo { .. } | Decision::ChooseEntities { .. })
                });
                assert!(may, "P0 may return a card");
                if take {
                    // The milled permanent cards were offered, and only they.
                    let (offer, _, max) = choices_of(t, P0).pop().unwrap();
                    assert_eq!((offer.len(), max), (2, 1));
                    assert!(offer.contains(&obj(t.g.current(lib[1]))));
                    went(t, &[lib[2]], Zone::Hand(P0));
                    assert_eq!(t.graveyard_size(P0), before + 4, "three, and the spell");
                } else {
                    went(t, &lib[..4], Zone::Graveyard(P0));
                    assert_eq!(t.hand_size(P0), 1);
                }
            }
        }),
        // "Mill seven cards. Then put a creature card from among them onto the
        // battlefield." (the prepare spell of a creature that enters prepared)
        ("Vastlands Scavenger // Bind to Life", |t, n| {
            cr!("723.3c");
            let old = t.graveyard(P0, "Craw Wurm");
            let lib = stack_library(
                t,
                P0,
                &[
                    "Hill Giant",
                    "Shock",
                    "Sol Ring",
                    "Grizzly Bears",
                    "Forest",
                    "Swamp",
                    "Divination",
                    "Serra Angel",
                ],
            );
            let s = etb(t, P0, n);
            assert_eq!(pt(t, s), (4, 4));
            works(t, s, &[KeywordKind::Deathtouch]);
            let copy = t.obj_now(s).prepared.expect("enters prepared");
            t.lands(P0, "Forest", 4);
            assert!(t.cast(P0, copy).try_go().is_err(), "{{4}}{{G}}");
            t.battlefield(P0, "Forest");
            t.answer_choose_moved(P0, &[obj(lib[3])]);
            t.cast(P0, copy).go();
            assert!(t.obj_now(s).prepared.is_none(), "no longer prepared");
            t.resolve_all();
            entered(t, lib[3], P0, false);
            let milled = [lib[0], lib[1], lib[2], lib[4], lib[5], lib[6]];
            went(t, &milled, Zone::Graveyard(P0));
            unmoved(t, &[lib[7], old, s]);
            let (offer, min, max) = choices_of(t, P0).pop().unwrap();
            assert_eq!((offer.len(), min, max), (2, 1, 1), "it isn't optional");
            assert!(offer.contains(&obj(t.g.current(lib[0]))));
            // No creature card among them: nothing, even with one in the graveyard.
            let mut t2 = TestGame::new(2);
            let old = t2.graveyard(P0, "Craw Wurm");
            let s = etb(&mut t2, P0, n);
            let copy = t2.obj_now(s).prepared.unwrap();
            t2.lands(P0, "Forest", 5);
            t2.cast(P0, copy).go();
            t2.resolve_all();
            unmoved(&t2, &[old]);
            assert_eq!(t2.library_size(P0), 23);
        }),
    ]);
}
