//! verified-gap-5: spells that exile, part 1: modal spells with an exiling mode, and
//! counterspells that exile what they counter. The helpers here are shared with
//! `vg5_exile_2`, `vg5_exile_3`, `vg5_exile_statics` and `vg5_other_c`.

#![allow(dead_code)]

use super::vg5_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Puts the lands that make the mana `m` spells ("UCC": one blue, two colorless) onto `p`'s
/// battlefield.
pub fn mana(t: &mut TestGame, p: PlayerId, m: &str) -> Vec<ObjectId> {
    m.chars()
        .map(|c| {
            let l = match c {
                'W' => "Plains",
                'U' => "Island",
                'B' => "Swamp",
                'R' => "Mountain",
                'G' => "Forest",
                'C' => "Wastes",
                _ => panic!("no mana {c:?}"),
            };
            t.battlefield(p, l)
        })
        .collect()
}

/// The ways `p` could cast `card` now, with the mana available.
pub fn ways(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.recompute();
    t.g.turn.priority = Some(p);
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// Taps every land `p` controls.
pub fn tap_out(t: &mut TestGame, p: PlayerId) {
    for l in lands_of(t, p) {
        t.g.tap(l);
    }
    assert_eq!(t.g.max_mana_available(p), 0, "{p:?} has no mana");
}

/// The lands `p` controls.
pub fn lands_of(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.battlefield
        .iter()
        .copied()
        .filter(|l| t.obj_now(*l).controller == p && t.obj_now(*l).is(CardType::Land))
        .collect()
}

/// Makes `p` the owner of the permanent `id` (its controller doesn't change).
pub fn owned_by(t: &mut TestGame, id: ObjectId, p: PlayerId) -> ObjectId {
    t.g.objects[id.0 as usize].owner = p;
    id
}

/// `p` can cast any spell as though it had flash.
pub fn flash(t: &mut TestGame, p: PlayerId) {
    t.battlefield(p, "Vedalken Orrery");
}

/// `p` casts `name` from hand (paid with the lands `pay` adds), one target per slot, and it
/// stays on the stack.
pub fn casts(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    let c = pay(t, p, name);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    t.cast(p, c).go()
}

/// Whether `id` (followed through its zone changes) is in exile.
pub fn exiled(t: &TestGame, id: ObjectId) -> bool {
    t.zone(id) == Zone::Exile
}

/// Whether the permanent `id` was exiled and has left exile again ("exile ..., then return
/// it").
pub fn blinked(t: &TestGame, id: ObjectId) -> bool {
    let next = |o: ObjectId| t.g.obj(o).next;
    std::iter::successors(Some(id), |o| next(*o))
        .filter(|o| t.g.obj(*o).zone == Zone::Battlefield)
        .filter_map(next)
        .any(|o| t.g.obj(o).zone == Zone::Exile && next(o).is_some())
}

/// The least and most modes offered by P0's last mode choice.
pub fn mode_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseModes { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("no modes were asked")
}

/// The numbers of targets allowed by P0's last target choice (least, most).
pub fn target_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("no targets were asked")
}

/// Who made the last "choose entities" decision, and how many had to and could be chosen.
pub fn last_choice(t: &TestGame) -> (PlayerId, u32, u32) {
    t.offered()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((p, min, max)),
            _ => None,
        })
        .expect("no choice was asked")
}

/// The noncombat damage that spells and permanents named `name` dealt this turn, in order.
pub fn dealt(t: &TestGame, name: &str) -> Vec<(Entity, u32)> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::Damage {
                source,
                target,
                amount,
                combat: false,
            } if t.g.obj(*source).chars.name.as_str() == name => Some((*target, *amount)),
            _ => None,
        })
        .collect()
}

/// The yes/no questions `p` has been asked.
pub fn yes_nos(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// How many of `id`'s activated abilities there are.
pub fn activated(t: &TestGame, id: ObjectId) -> usize {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .count()
}

#[test]
fn vg5_modal_spells_that_exile() {
    cr!("700.2", "700.2a", "701.13a");
    cases(&[
        ("Consuming Sinkhole", |t, n| {
            // "Choose one — • Exile target land creature. • Consuming Sinkhole deals 4 damage
            // to target player or planeswalker."
            ruling!(
                "Consuming Sinkhole",
                "is a permanent that’s both a land and a creature"
            );
            let arbor = t.battlefield(P1, "Dryad Arbor");
            let mine = t.battlefield(P0, "Dryad Arbor");
            let giant = t.battlefield(P1, "Hill Giant");
            let forest = t.battlefield(P1, "Forest");
            cast_modes(t, n, &[0], &[obj(arbor)]);
            assert_eq!(mode_bounds(t), (1, 1), "choose one");
            offers(
                t,
                &[obj(arbor), obj(mine)],
                &[obj(giant), obj(forest), pl(P1)],
            );
            assert!(exiled(t, arbor));
            assert!(t.on_battlefield(mine));
            assert_eq!([t.life(P0), t.life(P1)], [20, 20], "one mode");
            let karn = t.battlefield(P1, "Karn Liberated");
            assert_eq!(t.counters(karn, "loyalty"), 6);
            cast_modes(t, n, &[1], &[obj(karn)]);
            offers(
                t,
                &[obj(karn), pl(P0), pl(P1)],
                &[obj(giant), obj(mine), obj(forest)],
            );
            assert_eq!(t.counters(karn, "loyalty"), 2, "4 damage");
            cast_modes(t, n, &[1], &[pl(P1)]);
            assert_eq!([t.life(P0), t.life(P1)], [20, 16]);
            assert!(t.on_battlefield(mine) && t.on_battlefield(giant));
        }),
        ("Gnashing of Teeth", |t, n| {
            // "Choose one — • Target creature gets -5/-5 until end of turn. If that creature
            // would die this turn, exile it instead. • Creatures target player controls get
            // -1/-1 until end of turn."
            cr!("614.1a", "611.2a", "611.2c");
            let small = t.battlefield(P1, "Hill Giant");
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            let mine = t.battlefield(P0, "Colossal Dreadmaw");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_modes(t, n, &[0], &[obj(small)]);
            assert_eq!(mode_bounds(t), (1, 1), "choose one");
            offers(t, &[obj(small), obj(big), obj(mine)], &[obj(axe), pl(P1)]);
            assert!(exiled(t, small), "-5/-5 kills a 3/3: exiled instead");
            cast_modes(t, n, &[0], &[obj(big)]);
            assert_eq!(pt(t, big), (1, 1));
            assert_eq!(pt(t, mine), (6, 6));
            // It dies later in the turn: exiled too. Another creature isn't.
            kill(t, big);
            assert!(exiled(t, big), "would die this turn");
            kill(t, mine);
            assert!(t.in_graveyard(P0, "Colossal Dreadmaw"), "not targeted");
            // Both parts last this turn only.
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            cast_modes(t, n, &[0], &[obj(big)]);
            after_turn(t);
            assert_eq!(pt(t, big), (6, 6));
            kill(t, big);
            assert_eq!(t.zone(big), Zone::Graveyard(P1), "a turn later");
            // The second mode.
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let one = t.battlefield(P1, "Raging Goblin");
            let train = t.battlefield(P1, "Aradara Express");
            cast_modes(&mut t, n, &[1], &[pl(P1)]);
            offers(&t, &[pl(P0), pl(P1)], &[obj(theirs)]);
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!((pt(&mut t, theirs), pt(&mut t, mine)), ((2, 2), (3, 3)));
            assert_eq!(pt(&mut t, late), (3, 3), "it came later");
            crewed_later(&mut t, train);
            assert!(!t.on_battlefield(one));
            assert_eq!(t.zone(one), Zone::Graveyard(P1), "this mode doesn't exile");
            after_turn(&mut t);
            assert_eq!(pt(&mut t, theirs), (3, 3));
        }),
        ("Murdock's Crusade", |t, n| {
            // "Teamwork 4. Choose one. If this spell was cast using teamwork, choose both
            // instead. • Street Justice — Exile target creature with toughness 4 or greater.
            // • Legal Justice — Exile target enchantment with mana value 4 or greater."
            cr!("702.194b");
            let board = |t: &mut TestGame| {
                [
                    // Toughness 4 and 3 (with power 4), mana value 4 and 3.
                    t.battlefield(P1, "Rumbling Baloth"),
                    t.battlefield(P1, "Lowland Giant"),
                    t.battlefield(P1, "Moat"),
                    t.battlefield(P1, "Propaganda"),
                ]
            };
            // Without teamwork, one mode.
            for (mode, i) in [(0, 0), (1, 2)] {
                let mut t = TestGame::new(2);
                let b = board(&mut t);
                let bears = [
                    t.battlefield(P0, "Grizzly Bears"),
                    t.battlefield(P0, "Grizzly Bears"),
                ];
                // An artifact of mana value 4 isn't an enchantment, and an 8/6 Vehicle isn't
                // a creature.
                let orrery = t.battlefield(P1, "Vedalken Orrery");
                let train = t.battlefield(P1, "Aradara Express");
                let c = pay(&mut t, P0, n);
                t.cast(P0, c).kicked(false).modes(&[mode]).target(b[i]).go();
                assert_eq!(mode_bounds(&t), (1, 1), "choose one");
                let no: Vec<_> = b
                    .iter()
                    .filter(|x| **x != b[i])
                    .chain([&bears[0], &orrery, &train])
                    .map(|x| obj(*x))
                    .collect();
                offers(&t, &[obj(b[i])], &no);
                t.resolve_all();
                for (j, x) in b.iter().enumerate() {
                    assert_eq!(exiled(&t, *x), i == j, "mode {mode}, permanent {j}");
                }
                assert!(!tapped(&t, bears[0]) && !tapped(&t, bears[1]));
            }
            // With teamwork (total power 4), both.
            let b = board(t);
            let bears = [
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P0, "Grizzly Bears"),
            ];
            let piker = t.battlefield(P0, "Goblin Piker");
            t.answer_choose(P0, &bears.map(obj));
            let c = pay(t, P0, n);
            t.cast(P0, c)
                .kicked(true)
                .modes(&[0, 1])
                .target(b[0])
                .target(b[2])
                .go();
            assert_eq!(mode_bounds(t), (2, 2), "choose both instead");
            assert_eq!(last_choice(t), (P0, 2, 3), "one of power 2 isn't enough");
            assert!(tapped(t, bears[0]) && tapped(t, bears[1]), "teamwork 4");
            assert!(!tapped(t, piker), "two are enough");
            t.resolve_all();
            assert!(exiled(t, b[0]) && exiled(t, b[2]));
            assert!(t.on_battlefield(b[1]) && t.on_battlefield(b[3]));
        }),
        ("Against All Odds", |t, n| {
            // "Choose one or both — • Exile target artifact or creature you control, then
            // return it to the battlefield under its owner's control. • Return target artifact
            // or creature card with mana value 3 or less from your graveyard to the
            // battlefield."
            cr!("400.7", "110.2");
            let giant = t.battlefield(P0, "Hill Giant");
            t.g.tap(giant);
            t.g.add_counters(obj(giant), "+1/+1", 2, None);
            let axe = t.battlefield(P0, "Bonesplitter");
            let ench = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Hill Giant");
            // Mana value 3, mana value 4, an enchantment card, P1's card.
            let three = t.graveyard(P0, "Trained Armodon");
            let art = t.graveyard(P0, "Bonesplitter");
            let four = t.graveyard(P0, "Rumbling Baloth");
            let encard = t.graveyard(P0, "Propaganda");
            let other = t.graveyard(P1, "Trained Armodon");
            cast_modes(t, n, &[0], &[obj(giant)]);
            assert_eq!(mode_bounds(t), (1, 2), "choose one or both");
            offers(
                t,
                &[obj(giant), obj(axe)],
                &[obj(ench), obj(theirs), obj(three)],
            );
            let new = t.g.current(giant);
            assert!(blinked(t, giant));
            assert!(t.on_battlefield(new) && !tapped(t, new));
            assert_eq!(t.counters(new, "+1/+1"), 0, "a new object");
            assert_eq!(t.obj_now(new).controller, P0);
            assert_eq!(t.zone(three), Zone::Graveyard(P0), "one mode");
            cast_modes(t, n, &[1], &[obj(three)]);
            offers(
                t,
                &[obj(three), obj(art)],
                &[obj(four), obj(encard), obj(other), obj(new)],
            );
            assert!(t.on_battlefield(three));
            assert_eq!(t.obj_now(three).controller, P0);
            assert_eq!(t.g.current(new), new, "one mode");
            // Both, with a creature P0 controls and P1 owns.
            let stolen = t.battlefield(P0, "Hill Giant");
            owned_by(t, stolen, P1);
            cast_modes(t, n, &[0, 1], &[obj(stolen), obj(art)]);
            assert!(blinked(t, stolen) && t.on_battlefield(stolen) && t.on_battlefield(art));
            assert_eq!(t.obj_now(stolen).controller, P1, "its owner's control");
            assert_eq!(t.obj_now(art).controller, P0);
        }),
    ]);
}

/// A spell P1 casts: its name and what it targets, if anything.
type Spell = (&'static str, Option<Entity>);

/// P1 casts each of `legal` and `illegal` (as though they had flash), and P0 the
/// counterspell `n` targeting each legal one in turn: only the legal ones are offered, the
/// countered spell is exiled rather than put into its owner's graveyard and has no effect,
/// and the counterspell itself is put into its owner's graveyard.
fn counter_and_exile(n: &str, legal: &[Spell], illegal: &[Spell]) {
    for i in 0..legal.len() {
        let mut t = TestGame::new(2);
        flash(&mut t, P1);
        let mut cast = |s: &Spell| casts(&mut t, P1, s.0, s.1.as_slice());
        let yes: Vec<_> = legal.iter().map(&mut cast).collect();
        let no: Vec<_> = illegal.iter().map(&mut cast).collect();
        let c = casts(&mut t, P0, n, &[obj(yes[i])]);
        let e = |v: &[ObjectId]| v.iter().map(|x| obj(*x)).collect::<Vec<_>>();
        offers(&t, &e(&yes), &e(&no));
        let depth = t.stack_len();
        t.resolve();
        let name = legal[i].0;
        assert!(exiled(&t, yes[i]), "{name} is exiled");
        assert_eq!(t.graveyard_size(P1), 0, "{name} isn't in the graveyard");
        assert_eq!(t.stack_len(), depth - 2, "only {name} is countered");
        assert_eq!(t.zone(c), Zone::Graveyard(P0), "{n} itself");
        t.resolve_all();
        assert!(exiled(&t, yes[i]), "{name} never resolves");
    }
}

/// P1 casts `spell`, which can't be countered, and P0 counters it with `n`: it isn't
/// countered this way, so it resolves and isn't exiled.
fn uncounterable_isnt_exiled(n: &str, spell: &str, after: Zone) {
    let mut t = TestGame::new(2);
    flash(&mut t, P1);
    let s = casts(&mut t, P1, spell, &[]);
    casts(&mut t, P0, n, &[obj(s)]);
    offers(&t, &[obj(s)], &[]);
    t.resolve();
    assert_eq!(t.stack_len(), 1, "{spell} is still on the stack");
    t.resolve_all();
    assert_eq!(t.zone(s), after, "{spell} resolves");
}

#[test]
fn vg5_counterspells_that_exile() {
    cr!("701.6a", "614.1a", "115.1");
    cases(&[
        ("Deny the Divine", |_, n| {
            // "Counter target creature or enchantment spell. If that spell is countered this
            // way, exile it instead of putting it into its owner's graveyard."
            counter_and_exile(
                n,
                &[("Hill Giant", None), ("Glorious Anthem", None)],
                &[("Opt", None), ("Bonesplitter", None)],
            );
            uncounterable_isnt_exiled(n, "Carnage Tyrant", Zone::Battlefield);
        }),
        ("Reject", |t, n| {
            // "Counter target creature or planeswalker spell unless its controller pays {3}.
            // If that spell is countered this way, exile it instead of putting it into its
            // owner's graveyard."
            cr!("118.12a");
            counter_and_exile(
                n,
                &[("Hill Giant", None), ("Jace Beleren", None)],
                &[("Glorious Anthem", None), ("Opt", None)],
            );
            uncounterable_isnt_exiled(n, "Carnage Tyrant", Zone::Battlefield);
            // P1 pays {3}: the spell resolves.
            let s = casts_main(t, P1, "Hill Giant");
            let l = mana(t, P1, "CCC");
            casts(t, P0, n, &[obj(s)]);
            t.answer_yes(P1, true);
            t.resolve();
            assert!(l.iter().all(|x| tapped(t, *x)), "{{3}} is paid");
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert!(t.on_battlefield(s));
            // P1 could pay and doesn't.
            let mut t = TestGame::new(2);
            let s = casts_main(&mut t, P1, "Hill Giant");
            let l = mana(&mut t, P1, "CCC");
            casts(&mut t, P0, n, &[obj(s)]);
            t.answer_yes(P1, false);
            t.resolve();
            assert_eq!((yes_nos(&t, P1), yes_nos(&t, P0)), (1, 0), "P1 is asked");
            assert!(l.iter().all(|x| !tapped(&t, *x)));
            assert!(exiled(&t, s));
            // With two mana, P1 can't pay.
            let mut t = TestGame::new(2);
            let s = casts_main(&mut t, P1, "Hill Giant");
            let l = mana(&mut t, P1, "CC");
            casts(&mut t, P0, n, &[obj(s)]);
            t.resolve();
            assert_eq!(yes_nos(&t, P1), 0, "P1 isn't asked");
            assert!(l.iter().all(|x| !tapped(&t, *x)));
            assert!(exiled(&t, s));
        }),
        ("Deny Existence", |_, n| {
            // "Counter target creature spell. If that spell is countered this way, exile it
            // instead of putting it into its owner's graveyard."
            counter_and_exile(
                n,
                &[("Hill Giant", None), ("Darksteel Myr", None)],
                &[
                    ("Glorious Anthem", None),
                    ("Bonesplitter", None),
                    ("Opt", None),
                ],
            );
            uncounterable_isnt_exiled(n, "Carnage Tyrant", Zone::Battlefield);
        }),
        ("Force of Negation", |t, n| {
            // "If it's not your turn, you may exile a blue card from your hand rather than pay
            // this spell's mana cost. Counter target noncreature spell. If that spell is
            // countered this way, exile it instead of putting it into its owner's graveyard."
            cr!("118.9");
            counter_and_exile(
                n,
                &[
                    ("Opt", None),
                    ("Glorious Anthem", None),
                    ("Bonesplitter", None),
                ],
                &[("Hill Giant", None), ("Darksteel Myr", None)],
            );
            uncounterable_isnt_exiled(n, "Supreme Verdict", Zone::Graveyard(P1));
            // Its alternative cost, on P1's turn only.
            let force = t.hand(P0, n);
            let blue = t.hand(P0, "Air Elemental");
            let red = t.hand(P0, "Hill Giant");
            mana(t, P1, "UU");
            let c = t.hand(P1, "Opt");
            let s = t.cast(P1, c).go();
            assert_eq!(ways(t, P0, force), vec![], "it's P0's turn");
            t.resolve_all();
            assert_eq!(t.zone(s), Zone::Graveyard(P1));
            t.set_step(P1, Step::PrecombatMain);
            let c = t.hand(P1, "Opt");
            let s = t.cast(P1, c).go();
            let w = ways(t, P0, force);
            assert_eq!(w.len(), 1, "without mana: {w:?}");
            t.answer_choose(P0, &[obj(blue)]);
            t.cast(P0, force).method(w[0].clone()).target(s).go();
            assert_eq!(last_offered(t), [obj(blue)], "a blue card");
            assert!(exiled(t, blue), "the cost");
            assert_eq!(t.zone(red), Zone::Hand(P0));
            t.resolve_all();
            assert!(exiled(t, s));
        }),
        ("Faerie Trickery", |_, n| {
            // "Counter target non-Faerie spell. If that spell is countered this way, exile it
            // instead of putting it into its owner's graveyard."
            ruling!(
                "Faerie Trickery",
                "Kindred is a card type that allows noncreature cards to have creature types"
            );
            // Another Faerie Trickery is a Faerie spell that isn't a creature spell.
            let mut t = TestGame::new(2);
            flash(&mut t, P1);
            let opt = casts(&mut t, P1, "Opt", &[]);
            let giant = casts(&mut t, P1, "Hill Giant", &[]);
            let sprite = casts(&mut t, P1, "Cloud Sprite", &[]);
            let trick = casts(&mut t, P1, n, &[obj(opt)]);
            casts(&mut t, P0, n, &[obj(giant)]);
            offers(&t, &[obj(opt), obj(giant)], &[obj(sprite), obj(trick)]);
            t.resolve();
            assert!(exiled(&t, giant));
            t.resolve();
            assert!(exiled(&t, opt), "P1's");
            t.resolve_all();
            assert!(t.on_battlefield(sprite));
            assert_eq!(t.zone(trick), Zone::Graveyard(P1));
            uncounterable_isnt_exiled(n, "Carnage Tyrant", Zone::Battlefield);
        }),
        ("Liquify", |t, n| {
            // "Counter target spell with mana value 3 or less. If that spell is countered this
            // way, exile it instead of putting it into its owner's graveyard."
            cr!("202.3e");
            counter_and_exile(
                n,
                &[("Trained Armodon", None), ("Opt", None)],
                &[("Hill Giant", None), ("Moat", None)],
            );
            uncounterable_isnt_exiled(n, "Isao, Enlightened Bushi", Zone::Battlefield);
            // Blaze ({X}{R}) with X = 2 has mana value 3, with X = 3 mana value 4.
            t.set_step(P1, Step::PrecombatMain);
            flash(t, P1);
            let mut blaze = |x: i64| {
                mana(t, P1, "RCCC");
                let c = t.hand(P1, "Blaze");
                let s = t.cast(P1, c).x(x).target(P0).go();
                tap_out(t, P1);
                s
            };
            let two = blaze(2);
            let three = blaze(3);
            casts(t, P0, n, &[obj(two)]);
            offers(t, &[obj(two)], &[obj(three)]);
            t.resolve();
            assert!(exiled(t, two));
            t.resolve_all();
            assert_eq!(t.life(P0), 17, "only the X = 3 Blaze resolved");
        }),
    ]);
}

/// It becomes `p`'s main phase, and `p` casts `name` (paid with the lands `pay` adds).
pub fn casts_main(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    t.set_step(p, Step::PrecombatMain);
    casts(t, p, name, &[])
}
