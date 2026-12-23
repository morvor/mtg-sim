//! Structure-coverage tests (item `verified-gap-5`): spells that return cards from your
//! graveyard to your hand or to the battlefield (one or more slots, "up to", X targets),
//! and those that return themselves or put a card from a hand or a graveyard onto the
//! battlefield. Each case checks the exact set of targets or cards offered (with the least
//! and most that can be chosen), under whose control and how the cards entered, and every
//! rider; "may" and "up to" are also declined.

use super::vg5_common::*;
use super::vg5_return_b::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::dungeons;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::fateseal_clash::CLASHED;
use mtg_engine::kwa::suspect_detain::is_suspected;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Asserts that each of `ids` (cards) is now a permanent on the battlefield under `p`'s
/// control, tapped or not.
pub fn entered(t: &TestGame, ids: &[ObjectId], p: PlayerId, is_tapped: bool) {
    moved(t, ids, Zone::Battlefield);
    for id in ids {
        assert_eq!(t.obj_now(*id).controller, p, "under whose control");
        assert_eq!(tapped(t, *id), is_tapped, "tapped");
    }
}

/// The objects `ids` have become.
pub fn now(t: &TestGame, ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(t.g.current(*i))).collect()
}

/// How many yes/no questions ("you may ...") `p` was asked.
pub fn yes_nos(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The last "choose entities" decision asked of `p`.
pub fn last_choice(t: &TestGame, p: PlayerId) -> (Vec<Entity>, u32, u32) {
    choices(t, p, "").pop().expect("no choice was asked")
}

#[test]
fn return_from_your_graveyard_in_slots() {
    cr!("608.2c", "115.1a", "115.6", "400.7");
    cases(&[
        // "Return up to one target artifact card, up to one target enchantment card, up to
        // one target instant card, up to one target sorcery card, and up to one target
        // planeswalker card from your graveyard to your hand. / Exile ~."
        ("Reconstruct History", |t, n| {
            let kinds = [
                "Sol Ring",
                "Glorious Anthem",
                "Shock",
                "Divination",
                "Ajani Goldmane",
            ];
            let ids: Vec<_> = kinds.iter().map(|k| t.graveyard(P0, k)).collect();
            let two = t.graveyard(P0, "Shock");
            let bear = t.graveyard(P0, "Grizzly Bears");
            for k in kinds {
                t.graveyard(P1, k);
            }
            let c = pay(t, P0, n);
            let each: Vec<&[ObjectId]> = ids.iter().map(std::slice::from_ref).collect();
            cast_slots(t, c, &each);
            for (i, id) in ids.iter().enumerate() {
                if i == 2 {
                    slot(t, i, &[*id, two], (0, 1));
                } else {
                    slot(t, i, &[*id], (0, 1));
                }
            }
            moved(t, &ids, Zone::Hand(P0));
            stayed(t, &[two, bear]);
            assert_eq!(t.graveyard_size(P1), 5);
            assert_eq!(t.zone(c), Zone::Exile);
            // Only the sorcery card.
            let mut t2 = TestGame::new(2);
            let ids: Vec<_> = kinds.iter().map(|k| t2.graveyard(P0, k)).collect();
            let c = pay(&mut t2, P0, n);
            cast_slots(&mut t2, c, &[&[], &[], &[], &[ids[3]], &[]]);
            moved(&t2, &[ids[3]], Zone::Hand(P0));
            stayed(&t2, &[ids[0], ids[1], ids[2], ids[4]]);
        }),
        // "Return up to one target creature card from your graveyard to the battlefield.
        // Return up to one target permanent card from your graveyard to your hand."
        ("Badlands Revival", |t, n| {
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let l = t.graveyard(P0, "Forest");
            let siege = t.graveyard(P0, "Invasion of Segovia");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Craw Wurm");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[a], &[l]]);
            slot(t, 0, &[a, b], (0, 1));
            slot(t, 1, &[a, b, l, siege], (0, 1));
            entered(t, &[a], P0, false);
            moved(t, &[l], Zone::Hand(P0));
            stayed(t, &[b]);
            // Neither, then only the second.
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[], &[b]]);
            moved(t, &[b], Zone::Hand(P0));
        }),
        // "Return up to one target creature card from your graveyard to your hand. Venture
        // into the dungeon."
        ("Fates' Reversal", |t, n| {
            cr!("701.49a");
            let mine = "Lost Mine of Phandelver";
            t.custom(P0, (*card::card(mine)).clone(), Zone::Outside(P0));
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Craw Wurm");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[b]]);
            slot(t, 0, &[a, b], (0, 1));
            moved(t, &[b], Zone::Hand(P0));
            stayed(t, &[a]);
            let (d, room) = dungeons::marker(&t.g, P0).expect("in a dungeon");
            assert_eq!((t.obj_now(d).chars.name.as_str(), room), (mine, 0));
            // Cave Entrance: "Scry 1."
            assert_eq!(scries(t), vec![1]);
            assert!(dungeons::marker(&t.g, P1).is_none());
            // No target: ventures anyway, into Goblin Lair (room 1).
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[]]);
            stayed(t, &[a]);
            assert_eq!(dungeons::marker(&t.g, P0).unwrap().1, 1);
        }),
        // "Return up to one target creature card, up to one target Mount card, up to one
        // target Vehicle card, and up to one target creature card with no abilities from
        // your graveyard to your hand."
        ("Rise from the Wreck", |t, n| {
            let elves = t.graveyard(P0, "Llanowar Elves");
            let ox = t.graveyard(P0, "Bulwark Ox");
            let mech = t.graveyard(P0, "Mindlink Mech");
            let bear = t.graveyard(P0, "Grizzly Bears");
            let ring = t.graveyard(P0, "Sol Ring");
            for k in ["Bulwark Ox", "Mindlink Mech", "Grizzly Bears"] {
                t.graveyard(P1, k);
            }
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[elves], &[ox], &[mech], &[bear]]);
            slot(t, 0, &[elves, ox, bear], (0, 1));
            slot(t, 1, &[ox], (0, 1));
            slot(t, 2, &[mech], (0, 1));
            slot(t, 3, &[bear], (0, 1));
            moved(t, &[elves, ox, mech, bear], Zone::Hand(P0));
            stayed(t, &[ring]);
            let mut t2 = TestGame::new(2);
            let ox = t2.graveyard(P0, "Bulwark Ox");
            let mech = t2.graveyard(P0, "Mindlink Mech");
            let bear = t2.graveyard(P0, "Grizzly Bears");
            let c = pay(&mut t2, P0, n);
            cast_slots(&mut t2, c, &[&[], &[], &[mech], &[]]);
            moved(&t2, &[mech], Zone::Hand(P0));
            stayed(&t2, &[ox, bear]);
        }),
        // "Return up to two target nonland permanent cards from your graveyard to your
        // hand, then return up to two target land cards from your graveyard to the
        // battlefield tapped."
        ("Pull Through the Weft", |t, n| {
            let p = [
                "Grizzly Bears",
                "Sol Ring",
                "Glorious Anthem",
                "Invasion of Segovia",
            ]
            .map(|k| t.graveyard(P0, k));
            let l: Vec<_> = ["Forest", "Tropical Island", "Swamp"]
                .iter()
                .map(|k| t.graveyard(P0, k))
                .collect();
            let i = t.graveyard(P0, "Shock");
            t.graveyard(P1, "Grizzly Bears");
            t.graveyard(P1, "Forest");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&p[..2], &l[..2]]);
            slot(t, 0, &p, (0, 2));
            slot(t, 1, &l, (0, 2));
            moved(t, &p[..2], Zone::Hand(P0));
            entered(t, &l[..2], P0, true);
            stayed(t, &[p[2], p[3], l[2], i]);
        }),
        // "Return up to three target Hero creature cards from your graveyard to the
        // battlefield."
        ("Wondrous Revival", |t, n| {
            let h: Vec<_> = [
                "Black Widow, Natasha Romanoff",
                "Hulkling, Burgeoning Bruiser",
                "Spider-Punk",
                "War Machine, James Rhodes",
            ]
            .iter()
            .map(|k| t.graveyard(P0, k))
            .collect();
            let bear = t.graveyard(P0, "Grizzly Bears");
            // Every creature type, but not a creature card.
            let core = t.graveyard(P0, "Firdoch Core");
            t.graveyard(P1, "Spider-Punk");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&[h[0], h[1], h[3]]]);
            slot(t, 0, &h, (0, 3));
            entered(t, &[h[0], h[1], h[3]], P0, false);
            stayed(t, &[h[2], bear, core]);
        }),
        // "Return up to three target land cards from your graveyard to your hand."
        ("Life from the Loam", |t, n| {
            let l: Vec<_> = ["Forest", "Tropical Island", "Captivating Cave", "Swamp"]
                .iter()
                .map(|k| t.graveyard(P0, k))
                .collect();
            let bear = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Forest");
            let c = pay(t, P0, n);
            cast_slots(t, c, &[&l[..3]]);
            slot(t, 0, &l, (0, 3));
            moved(t, &l[..3], Zone::Hand(P0));
            stayed(t, &[l[3], bear]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
        // Faith & Grief (Adventure, {3}{W}{W}): "Return up to two target artifact and/or
        // enchantment cards from your graveyard to your hand."
        ("Ishgard, the Holy See // Faith & Grief", |t, n| {
            cr!("716.3d");
            let a = t.graveyard(P0, "Sol Ring");
            let e = t.graveyard(P0, "Glorious Anthem");
            let o = t.graveyard(P0, "Ornithopter");
            let bear = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Sol Ring");
            t.lands(P0, "Plains", 5);
            let c = t.hand(P0, n);
            t.cast(P0, c)
                .method(CastMethod::Half(1))
                .targets(&objs(&[a, e]))
                .go();
            t.resolve_all();
            slot(t, 0, &[a, e, o], (0, 2));
            moved(t, &[a, e], Zone::Hand(P0));
            stayed(t, &[o, bear]);
            assert_eq!(lands_left(t, P0), 0, "its own cost");
            ruling!(
                "Ishgard, the Holy See // Faith & Grief",
                "For as long as it remains exiled, that player may play it using its primary characteristics."
            );
            assert_eq!(t.zone(c), Zone::Exile);
            let c = t.g.current(c);
            t.play_land(P0, c).expect("the land is played from exile");
            entered(t, &[c], P0, true);
        }),
    ]);
}

#[test]
fn return_x_cards_from_your_graveyard() {
    cr!("608.2c", "115.1a", "107.3a", "400.7");
    cases(&[
        // {X}{X}{U}: "Return up to X target instant and/or sorcery cards from your
        // graveyard to your hand. / Exile ~."
        ("Divergent Equation", |t, n| {
            let a = t.graveyard(P0, "Shock");
            let b = t.graveyard(P0, "Divination");
            let d = t.graveyard(P0, "Shock");
            let bear = t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Shock");
            t.battlefield(P0, "Island");
            t.lands(P0, "Wastes", 5);
            let c = t.hand(P0, n);
            t.cast(P0, c).x(2).targets(&objs(&[a, b])).go();
            t.resolve_all();
            slot(t, 0, &[a, b, d], (0, 2));
            assert_eq!(lands_left(t, P0), 1, "{{X}} twice");
            moved(t, &[a, b], Zone::Hand(P0));
            stayed(t, &[d, bear]);
            assert_eq!(t.zone(c), Zone::Exile);
        }),
        // {X}{X}{B}{B}{B}: "Return X target creature cards from your graveyard to the
        // battlefield."
        ("Entreat the Dead", |t, n| {
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let d = t.graveyard(P0, "Craw Wurm");
            let r = t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            t.lands(P0, "Swamp", 8);
            let c = t.hand(P0, n);
            t.cast(P0, c).x(2).targets(&objs(&[a, d])).go();
            t.resolve_all();
            slot(t, 0, &[a, b, d], (2, 2));
            assert_eq!(lands_left(t, P0), 1, "{{X}} twice");
            entered(t, &[a, d], P0, false);
            stayed(t, &[b, r]);
        }),
        // {X}{B}{B}: "Return X target creature cards from your graveyard to your hand. You
        // lose X life."
        ("Shattered Crypt", |t, n| {
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Hill Giant");
            let d = t.graveyard(P0, "Craw Wurm");
            let r = t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, n);
            t.cast(P0, c).x(2).targets(&objs(&[a, d])).go();
            t.resolve_all();
            slot(t, 0, &[a, b, d], (2, 2));
            assert_eq!(lands_left(t, P0), 1);
            moved(t, &[a, d], Zone::Hand(P0));
            stayed(t, &[b, r]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
        }),
        // {X}{W}{W}, convoke: "Return X target creature cards with mana value 2 or less
        // from your graveyard to the battlefield."
        ("Return to the Ranks", |t, n| {
            cr!("702.51a", "202.3");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Ornithopter");
            let d = t.graveyard(P0, "Llanowar Elves");
            let three = t.graveyard(P0, "Centaur Courser");
            let r = t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Grizzly Bears");
            let crew = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Goblin Piker"),
            ];
            t.lands(P0, "Plains", 2);
            let c = t.hand(P0, n);
            t.answer_choose(P0, &objs(&crew));
            t.cast(P0, c).x(2).targets(&objs(&[a, b])).go();
            t.resolve_all();
            slot(t, 0, &[a, b, d], (2, 2));
            assert!(crew.iter().all(|i| tapped(t, *i)), "convoked");
            assert_eq!(lands_left(t, P0), 0);
            entered(t, &[a, b], P0, false);
            stayed(t, &[d, three, r]);
        }),
        // {X}{2}{B}: "Return X target outlaw creature cards from your graveyard to the
        // battlefield." (Assassins, Mercenaries, Pirates, Rogues, and Warlocks.)
        ("Back in Town", |t, n| {
            cr!("700.12");
            ruling!(
                "Back in Town",
                "Those abilities refer to spells and cards with one or more of the specified creature types."
            );
            let o: Vec<_> = [
                "Ezio, Blade of Vengeance",
                "Misshapen Fiend",
                "Swab Goblin",
                "Bane Alley Blackguard",
                "Elder Auntie",
            ]
            .iter()
            .map(|k| t.graveyard(P0, k))
            .collect();
            let bear = t.graveyard(P0, "Grizzly Bears");
            // A Rogue card that isn't a creature card.
            let theft = t.graveyard(P0, "Morsel Theft");
            t.graveyard(P1, "Swab Goblin");
            t.lands(P0, "Swamp", 7);
            let c = t.hand(P0, n);
            t.cast(P0, c).x(3).targets(&objs(&o[..3])).go();
            t.resolve_all();
            slot(t, 0, &o, (3, 3));
            assert_eq!(lands_left(t, P0), 1);
            entered(t, &o[..3], P0, false);
            stayed(t, &[o[3], o[4], bear, theft]);
        }),
    ]);
}

#[test]
fn putting_a_card_from_a_hand_or_graveyard_onto_the_battlefield() {
    cr!("608.2c", "608.2d", "110.2a", "400.7");
    cases(&[
        // "Scry 2, then draw a card. If this spell was kicked, you may put a land card
        // from your hand onto the battlefield." Kicker {G}.
        ("Joint Exploration", |t, n| {
            cr!("702.33a", "305.4", "701.22a");
            let top = lib(t, P0, &["Hill Giant", "Divination", "Forest", "Shock"]);
            let swamp = t.hand(P0, "Swamp");
            t.hand(P0, "Sol Ring");
            t.lands(P0, "Island", 2);
            t.battlefield(P0, "Forest");
            let c = t.hand(P0, n);
            let split = Answer::Split(vec![], top[..2].to_vec());
            t.answer(P0, DecisionKind::Scry, split);
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(top[2])]);
            t.cast(P0, c).kicked(true).go();
            assert_eq!(lands_left(t, P0), 0, "{{1}}{{U}} and {{G}}");
            t.resolve_all();
            assert_eq!(scries(t), vec![2]);
            // The scried cards went to the bottom, then the Forest was drawn.
            let (o, lo, hi) = last_choice(t, P0);
            assert_eq!((o.len(), lo, hi), (2, 1, 1), "the land cards in hand");
            assert_eq!(yes_nos(t, P0), 1, "you may");
            assert!(o.contains(&obj(swamp)));
            entered(t, &[top[2]], P0, false);
            stayed(t, &[swamp, top[3]]);
            // Not a land played: P0 can still play one.
            t.play_land(P0, swamp).expect("still has a land play");
            // Kicked and declined; not kicked.
            for kicked in [true, false] {
                let mut t2 = TestGame::new(2);
                let swamp = t2.hand(P0, "Swamp");
                t2.lands(P0, "Island", 2);
                t2.battlefield(P0, "Forest");
                let c = t2.hand(P0, n);
                t2.answer_yes(P0, !kicked);
                t2.cast(P0, c).kicked(kicked).go();
                assert_eq!(lands_left(&t2, P0), !kicked as usize);
                t2.resolve_all();
                assert_eq!(yes_nos(&t2, P0), kicked as usize, "if kicked");
                stayed(&t2, &[swamp]);
                assert_eq!(t2.hand_size(P0), 2, "drew a card");
            }
        }),
        // "Target opponent mills eight cards. You may put an artifact card from that
        // player's graveyard onto the battlefield under your control."
        ("Grasping Tentacles", |t, n| {
            cr!("701.17a");
            *t = TestGame::new(3);
            let mill = lib(
                t,
                P1,
                &[
                    "Forest",
                    "Sol Ring",
                    "Shock",
                    "Shock",
                    "Shock",
                    "Shock",
                    "Shock",
                    "Hill Giant",
                    "Mind Stone",
                ],
            );
            let old = t.graveyard(P1, "Welding Jar");
            t.graveyard(P0, "Welding Jar");
            t.graveyard(P2, "Welding Jar");
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(mill[1])]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            same_set(&slots(t, P0)[0].0, &[pl(P1), pl(P2)], "target opponent");
            stayed(t, &[mill[8], old]);
            moved(t, &[mill[0], mill[7]], Zone::Graveyard(P1));
            assert_eq!(t.graveyard_size(P1), 8, "nine cards, one of them taken");
            let (o, lo, hi) = last_choice(t, P0);
            assert_eq!((o.len(), lo, hi), (2, 1, 1), "its artifact cards");
            assert!(o.contains(&obj(old)));
            entered(t, &[mill[1]], P0, false);
            assert_eq!(t.obj_now(mill[1]).owner, P1);
            // Declined, though there's an artifact card.
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(yes_nos(t, P0), 2, "you may");
            stayed(t, &[old]);
            assert_eq!(t.zone(mill[8]), Zone::Graveyard(P1));
        }),
        // "Cast this spell only during combat. / You may put a nonwhite creature card from
        // your hand onto the battlefield. At the beginning of the next end step, return
        // that creature to your hand."
        ("Surprise Deployment", |t, n| {
            cr!("603.7a", "603.7c");
            let giant = t.hand(P0, "Hill Giant");
            let ship = t.hand(P0, "Ornithopter");
            let white = t.hand(P0, "Savannah Lions");
            let gold = t.hand(P0, "Watchwolf");
            let ring = t.hand(P0, "Sol Ring");
            t.hand(P1, "Hill Giant");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "only during combat");
            t.advance_to(P0, Step::BeginningOfCombat);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(giant)]);
            t.cast(P0, c).go();
            t.resolve_all();
            let (o, lo, hi) = last_choice(t, P0);
            same_set(&o, &objs(&[giant, ship]), "nonwhite creature cards");
            assert_eq!((lo, hi), (1, 1));
            entered(t, &[giant], P0, false);
            stayed(t, &[ship, white, gold, ring]);
            let there = t.g.current(giant);
            t.advance_to(P0, Step::End);
            assert!(t.g.is_live(there), "until the end step");
            t.resolve_all();
            moved(t, &[giant, there], Zone::Hand(P0));
            // It died: it isn't returned.
            let mut t2 = TestGame::new(2);
            let giant = t2.hand(P0, "Hill Giant");
            t2.advance_to(P0, Step::BeginningOfCombat);
            t2.answer_yes(P0, true);
            cast_resolve(&mut t2, P0, n, &[]);
            assert!(t2.on_battlefield(giant));
            kill(&mut t2, giant);
            p0_end(&mut t2);
            assert_eq!(t2.zone(giant), Zone::Graveyard(P0));
            ruling!(
                "Surprise Deployment",
                "Putting the card onto the battlefield is optional."
            );
            let mut t3 = TestGame::new(2);
            let giant = t3.hand(P0, "Hill Giant");
            t3.advance_to(P0, Step::BeginningOfCombat);
            t3.answer_yes(P0, false);
            cast_resolve(&mut t3, P0, n, &[]);
            assert_eq!(yes_nos(&t3, P0), 1);
            stayed(&t3, &[giant]);
        }),
    ]);
}

/// Whether `id` was put into a graveyard this turn.
fn hit_graveyard(t: &TestGame, id: ObjectId) -> bool {
    t.g.turn_events.iter().any(|e| {
        matches!(e, Event::ZoneChange { old, to: Zone::Graveyard(_), .. }
            if t.g.current(*old) == t.g.current(id))
    })
}

/// Whether anyone clashed this turn.
fn clashed(t: &TestGame) -> bool {
    t.g.turn_events
        .iter()
        .any(|e| matches!(e, Event::Custom { name, .. } if name == CLASHED))
}

/// Casts Redeem the Lost on a new Grizzly Bears of P0's, choosing red, with `mine` and
/// `theirs` on top of the libraries; returns the game, the Bears and the spell's card.
fn redeem(mine: &str, theirs: &str) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P1, "Grizzly Bears");
    t.library_top(P0, mine);
    t.library_top(P1, theirs);
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    let c = pay(&mut t, P0, "Redeem the Lost");
    t.cast(P0, c).target(bear).go();
    t.resolve_all();
    slot(&t, 0, &[bear], (1, 1));
    let colors = last_options(&t);
    assert_eq!(colors.len(), 5);
    assert!(colors[3].to_lowercase().contains("red"), "{colors:?}");
    stayed(&t, &[other]);
    assert!(clashed(&t));
    (t, bear, c)
}

/// Whether P1's `spell` could target `id`.
fn p1_can_target(t: &mut TestGame, spell: &str, id: ObjectId) -> bool {
    let c = pay(t, P1, spell);
    t.cast(P1, c).target(P0).go();
    let ok = slots(t, P1).pop().unwrap().0.contains(&obj(id));
    t.resolve_all();
    ok
}

#[test]
fn spells_that_return_themselves() {
    cr!("608.2c", "400.7");
    cases(&[
        // "Target creature you control gains protection from the color of your choice until
        // end of turn. Clash with an opponent. If you win, return ~ to its owner's hand."
        ("Redeem the Lost", |t, n| {
            cr!("701.30b", "702.16b");
            let (mut w, bear, c) = redeem("Hill Giant", "Centaur Courser");
            assert_eq!(w.zone(c), Zone::Hand(P0), "won: 4 against 3");
            ruling!(
                "Redeem the Lost",
                "the spell moves from the stack to your hand as part of its resolution. It never hits the graveyard."
            );
            assert!(!hit_graveyard(&w, c));
            assert!(!p1_can_target(&mut w, "Shock", bear), "protection from red");
            assert!(
                p1_can_target(&mut w, "Psionic Blast", bear),
                "only from red"
            );
            after_turn(&mut w);
            assert!(p1_can_target(&mut w, "Shock", bear), "until end of turn");
            // A tie and a loss.
            for (mine, theirs) in [("Centaur Courser", "Centaur Courser"), ("Forest", "Shock")] {
                let (mut l, bear, c) = redeem(mine, theirs);
                assert_eq!(l.zone(c), Zone::Graveyard(P0), "not won");
                assert!(hit_graveyard(&l, c));
                assert!(!p1_can_target(&mut l, "Shock", bear));
            }
            ruling!(
                "Redeem the Lost",
                "There is no clash, and the spell card won't be returned to your hand."
            );
            let bear = t.battlefield(P0, "Grizzly Bears");
            t.library_top(P0, "Hill Giant");
            cast_losing_target(t, n, bear);
            assert!(!t.in_hand(P0, n) && !clashed(t));
        }),
        // "Target player reveals three cards from their hand and you choose one of them.
        // That player discards that card. Then if that player has more cards in hand than
        // you, return ~ to its owner's hand."
        ("Pulse of the Dross", |t, n| {
            cr!("701.20a", "701.9a");
            for mine in [2, 3] {
                *t = TestGame::new(2);
                let h: Vec<_> = ["Hill Giant", "Divination", "Forest", "Grizzly Bears"]
                    .iter()
                    .map(|k| t.hand(P1, k))
                    .collect();
                for _ in 0..mine {
                    t.hand(P0, "Swamp");
                }
                t.answer_choose(P1, &objs(&h[..3]));
                t.answer_choose(P0, &[obj(h[1])]);
                let c = pay(t, P0, n);
                t.answer_targets(P0, &[pl(P1)]);
                t.cast(P0, c).go();
                t.resolve_all();
                same_set(&slots(t, P0)[0].0, &[pl(P0), pl(P1)], "target player");
                let (o, lo, hi) = choices(t, P1, "").remove(0);
                same_set(&o, &objs(&h), "they choose what to reveal");
                assert_eq!((lo, hi), (3, 3));
                let (o, lo, hi) = last_choice(t, P0);
                same_set(&o, &objs(&h[..3]), "you choose among the revealed cards");
                assert_eq!((lo, hi), (1, 1));
                assert!(h[..3].iter().all(|i| was_revealed(t, *i)));
                assert!(!was_revealed(t, h[3]));
                moved(t, &[h[1]], Zone::Graveyard(P1));
                stayed(t, &[h[0], h[2], h[3]]);
                // Three cards in P1's hand, two or three in P0's.
                let back = if mine == 2 {
                    Zone::Hand(P0)
                } else {
                    Zone::Graveyard(P0)
                };
                assert_eq!(t.zone(c), back, "more cards than you");
            }
        }),
    ]);
}

/// Whether `id` was revealed this turn (as the object it was then).
pub fn was_revealed(t: &TestGame, id: ObjectId) -> bool {
    t.g.turn_events.iter().any(|e| {
        matches!(e, Event::Custom { name, obj: Some(o), .. }
            if name == mtg_engine::reveal::REVEALED && *o == id)
    })
}

/// Casts Journey to the Oracle with `extra` lands on the battlefield beside the four that
/// pay for it, two land cards and a Sol Ring (if `ring`) in hand, putting both lands onto
/// the battlefield and discarding the Sol Ring if `discard`; returns the game, the card,
/// and the cards in hand.
fn journey(extra: usize, ring: bool, discard: bool) -> (TestGame, ObjectId, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 4);
    t.lands(P0, "Wastes", extra);
    t.lands(P1, "Wastes", 9);
    let mut h = vec![t.hand(P0, "Island"), t.hand(P0, "Captivating Cave")];
    if ring {
        h.push(t.hand(P0, "Sol Ring"));
    }
    let c = t.hand(P0, "Jadzi, Oracle of Arcavios");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &objs(&h[..2]));
    t.answer_yes(P0, discard);
    t.answer_choose(P0, &objs(&h[2..]));
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    t.resolve_all();
    let (o, lo, hi) = choices(&t, P0, "").remove(0);
    same_set(&o, &objs(&h[..2]), "the land cards in hand");
    assert_eq!((lo, hi), (0, 2), "any number");
    entered(&t, &h[..2], P0, false);
    (t, c, h)
}

#[test]
fn journey_to_the_oracle_puts_lands_and_may_return() {
    cr!("608.2c", "608.2d", "118.12", "305.4");
    supported("Jadzi, Oracle of Arcavios");
    // "You may put any number of land cards from your hand onto the battlefield. Then if
    // you control eight or more lands, you may discard a card. If you do, return ~ to its
    // owner's hand."
    let (t, c, h) = journey(2, true, true);
    assert_eq!(yes_nos(&t, P0), 2, "eight lands");
    moved(&t, &[h[2]], Zone::Graveyard(P0));
    assert_eq!(t.zone(c), Zone::Hand(P0));
    // Declined.
    let (t, c, h) = journey(2, true, false);
    assert_eq!(yes_nos(&t, P0), 2);
    stayed(&t, &[h[2]]);
    assert_eq!(t.zone(c), Zone::Graveyard(P0));
    // Seven lands (and an opponent's nine).
    let (t, c, h) = journey(1, true, true);
    assert_eq!(yes_nos(&t, P0), 1, "seven lands");
    stayed(&t, &[h[2]]);
    assert_eq!(t.zone(c), Zone::Graveyard(P0));
    // No card to discard.
    let (t, c, _) = journey(2, false, true);
    assert_eq!(t.zone(c), Zone::Graveyard(P0), "nothing discarded");
}

#[test]
fn ice_magic_has_three_tiers() {
    cr!("702.183a", "601.2f", "400.3", "701.24a");
    let n = "Ice Magic";
    supported(n);
    ruling!(
        "Ice Magic",
        "You must choose exactly one of the listed modes and pay its associated additional cost in order to cast a spell with tiered."
    );
    // "Blizzard — {0} — Return target creature to its owner's hand. / Blizzara — {2} —
    // Target creature's owner puts it on their choice of the top or bottom of their
    // library. / Blizzaga — {5}{U} — Target creature's owner shuffles it into their
    // library." Mana cost {1}{U}.
    for (mode, cost) in [(0, 2), (1, 4), (2, 8)] {
        for bottom in [false, true] {
            let mut t = TestGame::new(2);
            let a = stolen(&mut t, P1, "Hill Giant", P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.lands(P0, "Island", cost - 1);
            let c = t.hand(P0, n);
            if mode > 0 {
                assert!(t.cast(P0, c).modes(&[mode]).target(a).try_go().is_err());
                t.clear_answers();
            }
            t.lands(P0, "Island", 1);
            let k = slots(&t, P0).len();
            if mode == 1 {
                t.answer(P1, DecisionKind::Option, Answer::Index(bottom as usize));
            }
            t.cast(P0, c).modes(&[mode]).target(a).go();
            slot(&t, k, &[a, b], (1, 1));
            assert_eq!(lands_left(&t, P0), 0);
            t.resolve_all();
            stayed(&t, &[b, r]);
            let library = t.g.player(P1).library.clone();
            match mode {
                0 => moved(&t, &[a], Zone::Hand(P1)),
                1 => {
                    moved(&t, &[a], Zone::Library(P1));
                    assert_eq!(library.len(), 31);
                    let i = if bottom { 0 } else { 30 };
                    assert_eq!(library[i], t.g.current(a), "bottom: {bottom}");
                }
                _ => {
                    moved(&t, &[a], Zone::Library(P1));
                    assert_eq!(library.len(), 31);
                }
            }
            assert_eq!(shuffled(&t, P1), mode == 2);
            assert!(!shuffled(&t, P0));
        }
    }
}

#[test]
fn creatures_that_return_when_they_die_this_turn() {
    cr!("611.2c", "603.6c", "603.10a", "400.7");
    cases(&[
        // "Until end of turn, target creature gains 'When this creature dies, return it to
        // its owner's hand.' / Draw a card."
        ("Verdant Rebirth", |t, n| {
            let a = stolen(t, P1, "Hill Giant", P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            assert_eq!(t.hand_size(P0), 1, "draws a card");
            kill(t, b);
            assert_eq!(t.zone(b), Zone::Graveyard(P1), "only the target");
            kill(t, a);
            moved(t, &[a], Zone::Hand(P1));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Hill Giant");
            cast_resolve(&mut t2, P0, n, &[obj(a)]);
            after_turn(&mut t2);
            kill(&mut t2, a);
            assert_eq!(t2.zone(a), Zone::Graveyard(P0), "until end of turn");
            ruling!("Verdant Rebirth", "You won’t draw a card.");
            let mut t3 = TestGame::new(2);
            let a = t3.battlefield(P0, "Hill Giant");
            cast_losing_target(&mut t3, n, a);
            assert_eq!(t3.hand_size(P0), 0);
        }),
        // "Until end of turn, target creature gets +1/+0 and gains lifelink and 'When this
        // creature dies, return it to the battlefield tapped under its owner's control.'"
        ("Return to Action", |t, n| {
            let a = stolen(t, P1, "Hill Giant", P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            assert_eq!((pt(t, a), pt(t, b)), ((4, 3), (2, 2)));
            works(t, a, &[KeywordKind::Lifelink]);
            assert!(!kw(t, b, KeywordKind::Lifelink));
            kill(t, a);
            entered(t, &[a], P1, true);
            // A new object: nothing of the effect is left.
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, KeywordKind::Lifelink));
            kill(t, a);
            assert_eq!(t.zone(a), Zone::Graveyard(P1), "it returns once");
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Hill Giant");
            cast_resolve(&mut t2, P0, n, &[obj(a)]);
            after_turn(&mut t2);
            assert_eq!(pt(&mut t2, a), (3, 3));
            assert!(!kw(&mut t2, a, KeywordKind::Lifelink));
            kill(&mut t2, a);
            assert_eq!(t2.zone(a), Zone::Graveyard(P0), "until end of turn");
        }),
        // "Until end of turn, target creature gets +2/+0 and gains 'When this creature
        // dies, return it to the battlefield under its owner's control and suspect it.'"
        ("Presumed Dead", |t, n| {
            cr!("701.60a", "701.60c");
            let a = stolen(t, P1, "Hill Giant", P0);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            slot(t, 0, &[a, b], (1, 1));
            assert_eq!((pt(t, a), pt(t, b)), ((5, 3), (2, 2)));
            assert!(!is_suspected(&t.g, a), "not yet suspected");
            kill(t, a);
            entered(t, &[a], P1, false);
            assert_eq!(pt(t, a), (3, 3));
            let back = t.g.current(a);
            assert!(is_suspected(&t.g, back));
            works(t, back, &[KeywordKind::Menace]);
            assert!(!t.g.can_block_at_all(back) && t.g.can_block_at_all(b));
            ruling!(
                "Presumed Dead",
                "It stays suspected until it leaves the battlefield or another effect causes it to no longer be suspected."
            );
            after_turn(t);
            assert!(is_suspected(&t.g, back));
            kill(t, back);
            assert_eq!(t.zone(a), Zone::Graveyard(P1), "it returns once");
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Hill Giant");
            cast_resolve(&mut t2, P0, n, &[obj(a)]);
            after_turn(&mut t2);
            assert_eq!(pt(&mut t2, a), (3, 3));
            kill(&mut t2, a);
            assert_eq!(t2.zone(a), Zone::Graveyard(P0), "until end of turn");
        }),
    ]);
}
