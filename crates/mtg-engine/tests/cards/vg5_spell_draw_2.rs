//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that draw a
//! number of cards that depends on the game, or draw cards with a rider or an
//! alternative ("If ..., draw ... instead", "unless"), each alone keeping a round-trip card
//! from being verified. Counts are checked against permanents that differ only in the
//! counted quality, conditions on both sides, and costs one mana short.

use super::vg5_common::*;
use super::vg5_spell_draw::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The names of the optional costs P0 has been asked to pay.
pub fn costs_offered(t: &TestGame) -> Vec<String> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::OptionalCost { name, .. } if p == P0 => Some(name),
            _ => None,
        })
        .collect()
}

/// The number of target choices asked of P0.
pub fn target_questions(t: &TestGame) -> usize {
    target_choices(t, P0).len()
}

/// Adds `lands` to P0's battlefield, casts `c` with `method`, and resolves the stack.
pub fn cast_by(t: &mut TestGame, c: ObjectId, method: CastMethod, lands: &[&str]) {
    for l in lands {
        t.battlefield(P0, l);
    }
    t.cast(P0, c).method(method).go();
    t.resolve_all();
}

/// Taps one of P0's untapped lands named `land`, checks that P0 then can't cast `c`, and
/// untaps it.
pub fn one_short(t: &mut TestGame, c: ObjectId, method: CastMethod, land: &str) {
    let l = *t
        .named_on_battlefield(land)
        .iter()
        .find(|l| t.obj_now(**l).controller == P0 && !tapped(t, **l))
        .expect("an untapped land");
    t.g.objects[l.0 as usize].tapped = true;
    let z = t.zone(c);
    let r = t.cast(P0, c).method(method).try_go();
    assert!(r.is_err(), "one mana short");
    assert_eq!(t.zone(c), z, "not cast");
    t.g.objects[l.0 as usize].tapped = false;
    t.clear_answers();
}

/// The second half of a split card, or an Adventure or Omen.
pub const SECOND: CastMethod = CastMethod::Half(1);
const AFTERMATH: CastMethod = CastMethod::Keyword(KeywordKind::Aftermath);
pub const FLASHBACK: CastMethod = CastMethod::Keyword(KeywordKind::Flashback);

#[test]
fn pump_your_creatures_and_draw() {
    cr!("611.2a", "611.2c", "608.2c", "121.1");
    cases(&[
        // "Kicker {B} / Creatures you control get +2/+0 until end of turn. If this spell was
        // kicked, whenever a creature you control dies this turn, draw a card."
        ("Warhost's Frenzy", |t, n| {
            cr!("702.33d", "603.7a", "603.7b", "700.4");
            ruling!(
                "Warhost's Frenzy",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let train = t.battlefield(P0, "Aradara Express");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Swamp");
            t.cast(P0, c).kicked(true).go();
            assert_eq!(costs_offered(t).len(), 1);
            assert_eq!(open_lands(t, P0), 0, "{{2}}{{R}}{{B}}");
            t.resolve_all();
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, b)), ((4, 2), (5, 3)));
            assert_eq!((pt(t, theirs), pt(t, late)), ((2, 2), (2, 2)));
            crewed_later(t, train);
            kill(t, theirs);
            kill(t, ring);
            assert_eq!(hl(t, P0), (0, 30), "no creature P0 controls");
            kill(t, a);
            assert_eq!(hl(t, P0), (1, 29));
            kill(t, late);
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 28), (0, 30)));
            after_turn(t);
            assert_eq!(pt(t, b), (3, 3));
            kill(t, b);
            assert_eq!(hl(t, P0), (2, 28), "this turn only");
            // Not kicked.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Swamp");
            t.cast(P0, c).kicked(false).go();
            t.resolve_all();
            assert_eq!(open_lands(t, P0), 1);
            assert_eq!(pt(t, a), (4, 2));
            kill(t, a);
            assert_eq!(hl(t, P0), (0, 30));
            // Without {B}, the kicker isn't offered.
            *t = TestGame::new(2);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Forest");
            t.cast(P0, c).go();
            assert_eq!(costs_offered(t), Vec::<String>::new());
        }),
        // "Creatures you control get +1/+1 until end of turn. If you control a Kithkin, draw
        // a card."
        ("Surge of Thoughtweft", |t, n| {
            cr!("109.2");
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kithkin Shielddare");
            t.hand(P0, "Kithkin Shielddare");
            t.graveyard(P0, "Kithkin Shielddare");
            let train = t.battlefield(P0, "Aradara Express");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, late)), ((3, 3), (2, 2)));
            crewed_later(t, train);
            assert_eq!(pt(t, theirs), (1, 1));
            assert_eq!(hl(t, P0), (1, 30), "the Kithkin spell isn't a permanent");
            let k = [
                t.battlefield(P0, "Kithkin Shielddare"),
                t.battlefield(P0, "Woodland Changeling"),
            ];
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                (pt(t, a), pt(t, k[0]), pt(t, k[1])),
                ((4, 4), (2, 2), (3, 3))
            );
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 29), (0, 30)), "one card");
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, k[0])), ((2, 2), (1, 1)));
        }),
        // "Creatures you control get +2/+0 until end of turn. If you control a modified
        // creature, draw a card."
        ("Ambitious Assault", |t, n| {
            cr!("700.9");
            type Modify = fn(&mut TestGame, ObjectId);
            let ways: [Modify; 5] = [
                |_, _| {},
                |t, a| {
                    on(t, "Bonesplitter", a);
                },
                |t, a| {
                    on(t, "Holy Strength", a);
                },
                |t, a| {
                    t.g.add_counters(obj(a), "stun", 1, None);
                },
                // Equipped, though P1 controls the Equipment.
                |t, a| {
                    let e = t.battlefield(P1, "Bonesplitter");
                    assert!(t.g.attach(e, obj(a)));
                },
            ];
            for (i, modify) in ways.into_iter().enumerate() {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                // An opponent's Aura, a noncreature with a counter, and an opponent's
                // creature with one don't count.
                let aura = t.battlefield(P1, "Pacifism");
                assert!(t.g.attach(aura, obj(b)));
                let ring = t.battlefield(P0, "Sol Ring");
                t.g.add_counters(obj(ring), "charge", 1, None);
                let theirs = with_p1p1(t, P1, "Grizzly Bears", 1);
                let train = t.battlefield(P0, "Aradara Express");
                modify(t, a);
                let before = pt(t, a);
                cast_resolve(t, P0, n, &[]);
                assert_eq!(pt(t, a), (before.0 + 2, before.1));
                assert_eq!((pt(t, b), pt(t, theirs)), ((5, 3), (3, 3)));
                crewed_later(t, train);
                let drawn = usize::from(i > 0);
                assert_eq!(hl(t, P0), (drawn, 30 - drawn), "way {i}");
                assert_eq!(hl(t, P1), (0, 30));
                after_turn(t);
                assert_eq!(pt(t, a), before);
            }
        }),
    ]);
}

#[test]
fn discard_or_count_then_draw() {
    cr!("608.2c", "608.2h", "121.2");
    cases(&[
        // "Discard a card. If you do, draw two cards." (Omen)
        ("Stormshriek Feral // Flush Out", |t, n| {
            cr!("118.12", "701.9b", "721.3", "721.3d");
            ruling!(
                "Stormshriek Feral // Flush Out",
                "If a spell is cast as an Omen, its controller shuffles it into its owner’s library instead of putting it into its owner’s graveyard as it resolves."
            );
            let h = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
            let c = t.hand(P0, n);
            t.answer_choose(P0, &[obj(h[0])]);
            cast_by(t, c, SECOND, &["Mountain", "Wastes"]);
            assert_eq!(open_lands(t, P0), 0, "{{1}}{{R}}");
            chose_among(t, P0, &h, (1, 1));
            assert_eq!(questions(t, P0), Vec::<String>::new(), "no \"may\"");
            assert_eq!(t.zone(h[0]), Zone::Graveyard(P0));
            assert_eq!(t.zone(h[1]), Zone::Hand(P0));
            assert_eq!(hl(t, P0), (3, 29), "two drawn, the Omen shuffled in");
            assert_eq!(t.zone(c), Zone::Library(P0));
            assert!(shuffled(t, P0));
            // Nothing to discard: nothing is drawn.
            *t = TestGame::new(2);
            let c = t.hand(P0, n);
            cast_by(t, c, SECOND, &["Mountain", "Wastes"]);
            assert_eq!(hl(t, P0), (0, 31));
            assert_eq!(t.zone(c), Zone::Library(P0));
        }),
        // "Aftermath / Discard any number of cards, then draw that many cards."
        ("Leave // Chance", |t, n| {
            cr!("702.127a", "608.2d");
            ruling!(
                "Leave // Chance",
                "A spell with aftermath cast from a graveyard will always be exiled afterward"
            );
            let lands = ["Mountain", "Wastes", "Wastes", "Wastes"];
            let h = ["Shock", "Forest", "Divination"].map(|c| t.hand(P0, c));
            let c = t.graveyard(P0, n);
            for l in lands {
                t.battlefield(P0, l);
            }
            one_short(t, c, AFTERMATH, "Wastes");
            t.answer_choose(P0, &[obj(h[0]), obj(h[2])]);
            cast_by(t, c, AFTERMATH, &[]);
            // Once P0 has chosen the cards, there's nothing left to choose.
            interp!("questions-only-for-a-choice");
            assert_eq!(choices_of(t, P0).len(), 1);
            chose_among(t, P0, &h, (0, 3));
            assert_eq!(t.zone(h[0]), Zone::Graveyard(P0));
            assert_eq!(t.zone(h[1]), Zone::Hand(P0));
            assert_eq!(t.zone(h[2]), Zone::Graveyard(P0));
            assert_eq!((hl(t, P0), hl(t, P1)), ((3, 28), (0, 30)));
            assert_eq!(t.zone(c), Zone::Exile);
            // Any number includes none.
            let c = t.graveyard(P0, n);
            t.answer_choose(P0, &[]);
            cast_by(t, c, AFTERMATH, &lands);
            assert_eq!(choices_of(t, P0).last().unwrap().0.len(), 3);
            assert_eq!(hl(t, P0), (3, 28));
            // Not from the hand.
            let c = t.hand(P0, n);
            t.lands(P0, "Mountain", 4);
            assert!(t.cast(P0, c).method(AFTERMATH).try_go().is_err());
        }),
        // "Aftermath / Draw a card for each creature you control with power 3 or greater."
        ("Mouth // Feed", |t, n| {
            cr!("702.127a", "111.1");
            let c = t.hand(P0, n);
            cast_by(t, c, CastMethod::Half(0), &["Forest", "Wastes", "Wastes"]);
            let hippo = tokens(t, P0, "Hippo");
            assert_eq!(hippo.len(), 1);
            assert_eq!(pt(t, hippo[0]), (3, 3));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Kithkin Billyrider");
            // An 8/6 Vehicle isn't a creature until it's crewed.
            t.battlefield(P0, "Aradara Express");
            t.battlefield(P1, "Hill Giant");
            let c = t.g.current(c);
            let lands = ["Forest", "Wastes", "Wastes", "Wastes"];
            cast_by(t, c, AFTERMATH, &lands);
            assert_eq!(open_lands(t, P0), 0, "{{3}}{{G}}");
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 28), (0, 30)));
            assert_eq!(t.zone(c), Zone::Exile);
        }),
        // "Draw a card for each creature you control with power 4 or greater. Then creatures
        // you control get +X/+X until end of turn, where X is the number of cards in your
        // hand."
        ("Become the Avalanche", |t, n| {
            cr!("611.2a", "611.2c");
            let a = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Leatherback Baloth");
            let s = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let train = t.battlefield(P0, "Aradara Express");
            let card = t.hand(P0, "Forest");
            t.hand(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((3, 28), (1, 30)));
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!((pt(t, a), pt(t, b)), ((9, 7), (7, 8)));
            assert_eq!((pt(t, s), pt(t, late)), ((6, 6), (3, 3)));
            assert_eq!(pt(t, theirs), (6, 4));
            crewed_later(t, train);
            t.g.discard(P0, card, None);
            assert_eq!(pt(t, s), (6, 6), "X is determined once");
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, s)), ((6, 4), (3, 3)));
        }),
        // "Draw a card for each Island you control, then discard two cards."
        ("Flow of Knowledge", |t, n| {
            cr!("205.3i", "701.9b");
            // With the Island that pays for it, three Islands.
            t.battlefield(P0, "Snow-Covered Island");
            t.battlefield(P0, "Tropical Island");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Island");
            let mut h = vec![t.hand(P0, "Shock")];
            let top3 = ["Forest", "Divination", "Hill Giant"].map(|c| t.library_top(P0, c));
            t.answer_choose_moved(P0, &[obj(h[0]), obj(top3[1])]);
            cast_resolve(t, P0, n, &[]);
            h.extend(top3);
            let (c, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((c.len(), lo, hi), (4, 2, 2));
            for (i, id) in h.iter().enumerate() {
                let z = if i == 0 || i == 2 {
                    Zone::Graveyard(P0)
                } else {
                    Zone::Hand(P0)
                };
                assert_eq!(t.zone(*id), z);
            }
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 30), (0, 30)));
        }),
        // "Draw a card. If this spell was cast from a graveyard, draw two cards instead. /
        // Flashback {3}{U}"
        ("Plunder the Trollshaws", |t, n| {
            cr!("702.34a", "614.1a");
            ruling!(
                "Plunder the Trollshaws",
                "A spell cast using flashback will always be exiled afterward"
            );
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!((hl(t, P0), t.zone(c)), ((1, 29), Zone::Graveyard(P0)));
            let c = t.g.current(c);
            for l in ["Island", "Wastes", "Wastes", "Wastes"] {
                t.battlefield(P0, l);
            }
            one_short(t, c, FLASHBACK, "Wastes");
            cast_by(t, c, FLASHBACK, &[]);
            assert_eq!((hl(t, P0), t.zone(c)), ((3, 27), Zone::Exile));
            assert_eq!(hl(t, P1), (0, 30));
        }),
        // "Draw a card, then you gain life equal to the number of cards in your hand."
        ("Union of the Third Path", |t, n| {
            cr!("119.3");
            t.hand(P1, "Shock");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), t.life(P0)), ((1, 29), 21));
            t.hand(P0, "Shock");
            t.hand(P0, "Shock");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), t.life(P0)), ((4, 28), 25), "the drawn card too");
            assert_eq!((hl(t, P1), t.life(P1)), ((1, 30), 20));
        }),
        // "Draw a card. You get {E}{E}."
        ("Tune the Narrative", |t, n| {
            cr!("107.14", "122.1");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (0, 30)));
            assert_eq!(t.g.player(P0).counter("energy"), 2);
            assert_eq!(t.g.player(P1).counter("energy"), 0);
        }),
        // "Draw cards equal to the greatest mana value among artifacts you control."
        ("One with the Machine", |t, n| {
            cr!("202.3e");
            ruling!(
                "One with the Machine",
                "If a permanent has {X} in its mana cost, X is considered to be 0."
            );
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P1, "Dragon Engine");
            with_p1p1(t, P0, "Walking Ballista", 5);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (0, 30));
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Arcane Signet");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 28), (0, 30)));
            t.battlefield(P0, "Dragon Engine");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (5, 25), "an artifact creature");
        }),
        // "Draw cards equal to the greatest mana value among permanents you control."
        ("Rush of Knowledge", |t, n| {
            cr!("202.3e");
            ruling!(
                "Rush of Knowledge",
                "If a permanent on the battlefield has {X} in its mana cost, X is considered to be 0."
            );
            t.battlefield(P1, "Craw Wurm");
            with_p1p1(t, P0, "Walking Ballista", 5);
            t.hand(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (1, 30), "lands and the Ballista: 0");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "Arcane Signet");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (4, 27), "the greatest, not the total");
            t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((8, 23), (0, 30)));
        }),
        // "Draw cards equal to the number of cards in target opponent's hand. / Rebound"
        ("Recurring Insight", |t, n| {
            cr!("115.1a", "702.88a");
            ruling!(
                "Recurring Insight",
                "If you cast a card from exile this way, it will go to your graveyard when it resolves"
            );
            *t = TestGame::new(3);
            for _ in 0..3 {
                t.hand(P1, "Shock");
            }
            t.hand(P2, "Shock");
            t.hand(P0, "Forest");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(pl(P1)).go();
            targets_were(t, 0, &[pl(P1), pl(P2)], (1, 1));
            t.resolve_all();
            assert_eq!(hl(t, P0), (4, 27));
            assert_eq!((hl(t, P1), hl(t, P2)), ((3, 30), (1, 30)));
            assert_eq!(t.zone(c), Zone::Exile);
            // P0's next upkeep: P1 and P2 have drawn a card each since.
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(hl(t, P0), (4, 27));
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P2)]);
            t.resolve_all();
            assert_eq!(hl(t, P0), (6, 25));
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn additional_costs_and_unless() {
    cr!("608.2c", "121.2");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice a creature. / Draw cards equal
        // to the sacrificed creature's power."
        ("Life's Legacy", |t, n| {
            cr!("601.2h", "701.21a", "608.2h");
            ruling!(
                "Life's Legacy",
                "you can't cast it without sacrificing a creature, and you can't sacrifice additional creatures."
            );
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no creature");
            t.clear_answers();
            let a = with_p1p1(t, P0, "Grizzly Bears", 2);
            let b = t.battlefield(P0, "Craw Wurm");
            t.answer_choose(P0, &[obj(a)]);
            t.cast(P0, c).go();
            chose_among(t, P0, &[a, b], (1, 1));
            assert_eq!(t.zone(a), Zone::Graveyard(P0), "sacrificed as a cost");
            assert_eq!(hl(t, P0), (0, 30));
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((4, 26), (0, 30)));
            for id in [b, theirs, ring] {
                assert!(t.on_battlefield(id));
            }
        }),
        // "Draw three cards. Then discard a card unless you waterbend {2}."
        ("Waterbending Lesson", |t, n| {
            cr!("118.12a", "701.67a", "701.9b");
            // Nothing to pay with but one more land: a card is discarded.
            let old = t.hand(P0, "Forest");
            t.answer_choose(P0, &[obj(old)]);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 1);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(
                questions(t, P0),
                Vec::<String>::new(),
                "{{2}} can't be paid"
            );
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (4, 1, 1), "the drawn cards too");
            assert_eq!(t.zone(old), Zone::Graveyard(P0));
            assert_eq!((hl(t, P0), open_lands(t, P0)), ((3, 27), 1));
            // Declined with the mana, then paid.
            for pays in [false, true] {
                *t = TestGame::new(2);
                let c = pay(t, P0, n);
                t.cast(P0, c).go();
                t.lands(P0, "Wastes", 2);
                t.answer_yes(P0, pays);
                t.resolve_all();
                assert_eq!(questions(t, P0).len(), 1);
                let want = if pays { ((3, 27), 0) } else { ((2, 27), 2) };
                assert_eq!((hl(t, P0), open_lands(t, P0)), want);
            }
            // An artifact and a creature that isn't one tap to pay for it.
            ruling!(
                "Waterbending Lesson",
                "For each generic mana in that cost, you may tap an untapped artifact or creature you control rather than pay that mana."
            );
            *t = TestGame::new(2);
            let ring = t.battlefield(P0, "Bonesplitter");
            let bears = t.battlefield_sick(P0, "Grizzly Bears");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            cast_resolve(t, P0, n, &[]);
            assert!(tapped(t, ring) && tapped(t, bears));
            assert!(!tapped(t, anthem) && !tapped(t, theirs));
            assert_eq!(hl(t, P0), (3, 27));
        }),
        // "Draw three cards, then discard two cards. Add {U}{U}{R}{R}{R}."
        ("Rapturous Moment", |t, n| {
            cr!("106.4", "701.9b");
            let old = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
            t.answer_choose(P0, &objs(&old));
            cast_resolve(t, P0, n, &[]);
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (5, 2, 2));
            assert!(old.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert_eq!((hl(t, P0), hl(t, P1)), ((3, 27), (0, 30)));
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!(pool.count(ManaType::U), 2);
            assert_eq!(pool.count(ManaType::R), 3);
            assert_eq!(pool.total(), 5);
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
        }),
        // "Kicker {1}{B} / Draw three cards, then discard two cards. If this spell was kicked,
        // target player discards two cards."
        ("Probe", |t, n| {
            cr!("702.33d", "601.2c", "701.9b");
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let theirs = ["Shock", "Forest", "Divination"].map(|c| t.hand(P1, c));
                let old = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
                let c = pay(t, P0, n);
                t.battlefield(P0, "Swamp");
                t.battlefield(P0, "Wastes");
                t.answer_choose(P0, &objs(&old));
                if kicked {
                    t.answer_choose(P1, &[obj(theirs[0]), obj(theirs[2])]);
                    t.answer_targets(P0, &[pl(P1)]);
                }
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(target_questions(t), usize::from(kicked));
                assert_eq!(open_lands(t, P0), if kicked { 0 } else { 2 });
                t.resolve_all();
                assert_eq!(hl(t, P0), (3, 27));
                assert!(old.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
                assert_eq!(t.hand_size(P1), if kicked { 1 } else { 3 });
                if kicked {
                    targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
                    chose_among(t, P1, &theirs, (2, 2));
                    assert_eq!(t.zone(theirs[1]), Zone::Hand(P1));
                }
            }
        }),
        // "Draw three cards. Then discard two cards unless you discard a basic land card."
        ("Thirst for Discovery", |t, n| {
            cr!("118.12a", "701.9b", "205.4c");
            // Only a nonbasic land: two cards.
            let old = [t.hand(P0, "Tropical Island"), t.hand(P0, "Shock")];
            t.answer_choose(P0, &objs(&old));
            cast_resolve(t, P0, n, &[]);
            assert_eq!(questions(t, P0), Vec::<String>::new(), "no basic land card");
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (5, 2, 2));
            assert!(old.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert_eq!(hl(t, P0), (3, 27));
            for basic in [true, false] {
                *t = TestGame::new(2);
                let shocks = [t.hand(P0, "Shock"), t.hand(P0, "Tropical Island")];
                let f = t.hand(P0, "Forest");
                // A basic land card drawn by the spell will do.
                let g = t.library_top(P0, "Snow-Covered Forest");
                t.answer_yes(P0, basic);
                if basic {
                    t.answer_choose_moved(P0, &[obj(g)]);
                } else {
                    t.answer_choose(P0, &objs(&shocks));
                }
                cast_resolve(t, P0, n, &[]);
                assert_eq!(questions(t, P0).len(), 1);
                let discarded = t.graveyard_size(P0) - 1;
                if basic {
                    let (ch, _, hi) = choices_of(t, P0).pop().unwrap();
                    assert_eq!((ch.len(), hi), (2, 1), "the basic land cards");
                    assert_eq!((discarded, t.zone(g)), (1, Zone::Graveyard(P0)));
                } else {
                    assert_eq!(discarded, 2);
                    assert!(shocks.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
                }
                assert_eq!(t.zone(f), Zone::Hand(P0));
                assert_eq!(hl(t, P0), (6 - discarded, 28));
            }
        }),
        // "Kicker {1}{B} / Draw two cards. If this spell was kicked, each opponent discards a
        // card."
        ("Phyrexian Espionage", |t, n| {
            cr!("702.33d", "701.9b");
            for kicked in [false, true] {
                *t = TestGame::new(3);
                let a = [t.hand(P1, "Shock"), t.hand(P1, "Forest")];
                let b = [t.hand(P2, "Shock"), t.hand(P2, "Forest")];
                let mine = t.hand(P0, "Shock");
                let c = pay(t, P0, n);
                t.battlefield(P0, "Swamp");
                t.battlefield(P0, "Wastes");
                if kicked {
                    t.answer_choose(P1, &[obj(a[1])]);
                    t.answer_choose(P2, &[obj(b[0])]);
                }
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(open_lands(t, P0), if kicked { 0 } else { 2 });
                t.resolve_all();
                assert_eq!((hl(t, P0), t.zone(mine)), ((3, 28), Zone::Hand(P0)));
                if kicked {
                    chose_among(t, P1, &a, (1, 1));
                    chose_among(t, P2, &b, (1, 1));
                    assert_eq!(t.zone(a[1]), Zone::Graveyard(P1));
                    assert_eq!(t.zone(b[0]), Zone::Graveyard(P2));
                }
                let left = if kicked { (1, 30) } else { (2, 30) };
                assert_eq!((hl(t, P1), hl(t, P2)), (left, left));
            }
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. / Draw two cards.
        // If the sacrificed creature was legendary, draw three cards instead."
        ("Nasty End", |t, n| {
            cr!("601.2h", "205.4a", "608.2h");
            let relic = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Yargle, Goliath of Otaria");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no creature");
            t.clear_answers();
            let bears = t.battlefield(P0, "Grizzly Bears");
            let yargle = t.battlefield(P0, "Yargle, Goliath of Otaria");
            t.answer_choose(P0, &[obj(bears)]);
            t.cast(P0, c).go();
            chose_among(t, P0, &[bears, yargle], (1, 1));
            t.resolve_all();
            assert_eq!(t.zone(bears), Zone::Graveyard(P0));
            assert_eq!(
                hl(t, P0),
                (2, 28),
                "though P0 controls a legendary creature"
            );
            t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(yargle)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(yargle), Zone::Graveyard(P0));
            assert_eq!((hl(t, P0), hl(t, P1)), ((5, 25), (0, 30)));
            assert!(t.on_battlefield(relic));
        }),
        // "Draw two cards. Then discard a card at random unless you pay {E}{E}."
        ("Rush of Inspiration // Crackling Falls", |t, _| {
            cr!("118.12a", "107.14", "701.9b", "712.8b");
            for (energy, pays) in [(1, false), (3, false), (3, true)] {
                *t = TestGame::new(2);
                t.g.add_counters(Entity::Player(P0), "energy", energy, None);
                t.hand(P0, "Shock");
                let c = t.hand(P0, "Rush of Inspiration // Crackling Falls");
                for l in ["Island", "Mountain", "Wastes"] {
                    t.battlefield(P0, l);
                }
                if energy == 3 {
                    t.answer_yes(P0, pays);
                }
                t.cast(P0, c).go();
                assert_eq!(open_lands(t, P0), 0, "{{1}}{{U/R}}{{U/R}}");
                t.resolve_all();
                assert_eq!(questions(t, P0).len(), usize::from(energy == 3));
                assert!(choices_of(t, P0).is_empty(), "at random, not chosen");
                let kept = if pays { 3 } else { 2 };
                assert_eq!(hl(t, P0), (kept, 28));
                assert_eq!(t.graveyard_size(P0), 4 - kept);
                let left = if pays { 1 } else { energy };
                assert_eq!(t.g.player(P0).counter("energy"), left);
            }
        }),
    ]);
}

#[test]
fn x_and_colors_of_mana() {
    cr!("107.3a", "121.2", "608.2c");
    cases(&[
        // "Draw X cards. If X is 10 or more, instead shuffle your graveyard into your
        // library, draw X cards, untap up to five lands, and you have no maximum hand size
        // for the rest of the game. / Exile Finale of Revelation."
        ("Finale of Revelation", |t, n| {
            cr!("614.1a", "701.24a", "701.26b", "402.2", "514.1");
            // X = 9: nothing but the cards.
            let g = [t.graveyard(P0, "Shock"), t.graveyard(P0, "Forest")];
            cast_x(t, n, 9, &[]);
            assert_eq!(hl(t, P0), (9, 21));
            assert!(g.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert_eq!((open_lands(t, P0), shuffled(t, P0)), (0, false));
            assert!(t.in_exile(n) && !t.in_graveyard(P0, n));
            after_turn(t);
            assert_eq!(t.hand_size(P0), 7, "the maximum hand size");
            // X = 10.
            *t = TestGame::new(2);
            let g = [t.graveyard(P0, "Shock"), t.graveyard(P0, "Forest")];
            let theirs = t.graveyard(P1, "Shock");
            let f = t.battlefield(P1, "Forest");
            t.g.tap(f);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(bears);
            let c = pay(t, P0, n);
            let w = t.lands(P0, "Wastes", 10);
            t.answer_choose(P0, &objs(&w[..5]));
            t.cast(P0, c).x(10).go();
            assert_eq!(open_lands(t, P0), 0);
            t.resolve_all();
            assert_eq!(hl(t, P0), (10, 22), "two cards shuffled in, ten drawn");
            assert!(g.iter().all(|c| t.zone(*c) != Zone::Graveyard(P0)));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert!(shuffled(t, P0) && !shuffled(t, P1));
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("lands to untap");
            assert_eq!((lo, hi), (0, 5));
            assert!(ch.contains(&obj(f)), "any lands");
            assert!(!ch.contains(&obj(bears)));
            assert_eq!(open_lands(t, P0), 5);
            assert!(w[..5].iter().all(|l| !tapped(t, *l)));
            assert!(t.in_exile(n));
            after_turn(t);
            assert_eq!(t.hand_size(P0), 10, "no maximum hand size");
            t.advance_to(P0, Step::Upkeep);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.hand_size(P0), 11, "for the rest of the game");
        }),
        // "Draw X cards. If X is 5 or more, you may cast a Hero spell from your hand without
        // paying its mana cost."
        ("West Coast Expansion", |t, n| {
            cr!("118.9", "608.2g");
            for (x, casts) in [(4, false), (5, false), (5, true)] {
                *t = TestGame::new(2);
                let hero = "Black Widow, Natasha Romanoff";
                let wurm = t.hand(P0, "Craw Wurm");
                let theirs = t.hand(P1, hero);
                let a = t.hand(P0, hero);
                // A Hero card drawn this way can be cast.
                let b = t.library_top(P0, hero);
                let gy = t.graveyard(P0, hero);
                let c = pay(t, P0, n);
                t.lands(P0, "Wastes", x as usize);
                if casts {
                    t.answer_choose_moved(P0, &[obj(b)]);
                } else if x == 5 {
                    t.answer_choose(P0, &[]);
                }
                t.cast(P0, c).x(x).go();
                t.resolve_all();
                assert_eq!(questions(t, P0).len(), 0);
                if x < 5 {
                    assert_eq!(choices_of(t, P0).len(), 0, "X isn't 5 or more");
                } else if !casts {
                    chose_among(t, P0, &[a, t.g.current(b)], (0, 1));
                }
                assert_eq!(t.on_battlefield(b), casts);
                assert_eq!(t.zone(a), Zone::Hand(P0));
                assert_eq!(t.zone(wurm), Zone::Hand(P0));
                assert_eq!(t.zone(theirs), Zone::Hand(P1));
                assert_eq!(t.zone(gy), Zone::Graveyard(P0));
                let hand = 2 + x as usize - usize::from(casts);
                assert_eq!(hl(t, P0), (hand, 31 - x as usize));
                if casts {
                    assert_eq!(open_lands(t, P0), 0, "for free");
                }
            }
            // No Hero card in hand: nothing to offer.
            *t = TestGame::new(2);
            t.hand(P0, "Craw Wurm");
            cast_x(t, n, 5, &[]);
            assert_eq!(hl(t, P0), (6, 25));
            assert_eq!(questions(t, P0).len() + choices_of(t, P0).len(), 0);
        }),
        // "Converge — Draw X cards, where X is the number of colors of mana spent to cast
        // this spell. Then discard two cards."
        ("Brilliant Spectrum", |t, n| {
            cr!("106.1a", "701.9b", "707.10");
            ruling!("Brilliant Spectrum", "Colorless is not a color.");
            for (lands, x) in [
                (["Island", "Wastes", "Wastes", "Wastes"], 1),
                (["Island", "Mountain", "Forest", "Forest"], 3),
            ] {
                *t = TestGame::new(2);
                let old = ["Shock", "Forest", "Divination"].map(|c| t.hand(P0, c));
                for l in lands {
                    t.battlefield(P0, l);
                }
                let c = t.hand(P0, n);
                t.answer_choose(P0, &[obj(old[0]), obj(old[2])]);
                t.cast(P0, c).go();
                t.resolve_all();
                assert_eq!(hl(t, P0), (1 + x, 30 - x));
                let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
                assert_eq!((ch.len(), lo, hi), (3 + x, 2, 2));
                assert_eq!(t.zone(old[0]), Zone::Graveyard(P0));
                assert_eq!(t.zone(old[2]), Zone::Graveyard(P0));
                assert_eq!(t.zone(old[1]), Zone::Hand(P0));
            }
            // A copy: no mana was spent to cast it.
            ruling!(
                "Brilliant Spectrum",
                "no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero"
            );
            *t = TestGame::new(2);
            for _ in 0..4 {
                t.hand(P0, "Shock");
            }
            for l in ["Island", "Mountain", "Forest", "Forest"] {
                t.battlefield(P0, l);
            }
            let c = t.hand(P0, n);
            let s = t.cast(P0, c).go();
            let tc = pay(t, P0, "Twincast");
            t.cast(P0, tc).target(s).go();
            t.resolve();
            t.resolve();
            assert_eq!(hl(t, P0), (2, 30), "the copy draws nothing");
            t.resolve();
            assert_eq!(hl(t, P0), (3, 27), "the original draws three");
        }),
    ]);
}
