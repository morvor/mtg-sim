//! Structure-coverage tests (item `verified-gap-5`): static abilities that change power and
//! toughness (often with a keyword or a quoted ability) — "gets ... as long as", "gets ...
//! for each", station symbols — each alone keeping a round-trip card from being verified.
//! Each case checks the condition false just short of its bound, true, and false again, with
//! a decoy for every qualifier ("you control", "your graveyard", "nonland", "this turn").
//! The helpers are shared with `vg5_static_pumps_2.rs` and `vg5_static_pumps_3.rs`.

use super::vg5_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, SpecialAction};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

use super::structure_activated_2::act;
use KeywordKind as K;

/// `id` has power and toughness `want` and each of `kws` exactly if `on`.
pub fn is(t: &mut TestGame, id: ObjectId, want: (i32, i32), kws: &[K], on: bool, why: &str) {
    assert_eq!(pt(t, id), want, "{why}");
    for k in kws {
        assert_eq!(kw(t, id, *k), on, "{k:?}: {why}");
    }
}

/// Exiles `id` from wherever it is.
pub fn gone(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    assert!(t.zone(id) == Zone::Exile);
    t.g.recompute();
}

pub fn yard(t: &mut TestGame, p: PlayerId, names: &[&str]) {
    for n in names {
        t.graveyard(p, n);
    }
}

/// The number of `id`'s activated abilities whose text contains `text`.
pub fn acts(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| {
            matches!(a.kind, AbilityKind::Activated(_))
                && a.text.to_lowercase().contains(&text.to_lowercase())
        })
        .count()
}

/// Whether `id` is every creature type (a sample of them); it's all of the sample or none.
pub fn every_creature_type(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    let n = ["Goblin", "Sliver", "Wizard", "Time Lord", "Zubera"]
        .iter()
        .filter(|s| t.obj_now(id).chars.has_subtype(s))
        .count();
    assert!(n == 0 || n == 5, "all creature types or none added");
    n == 5
}

/// Six cards in P0's graveyard and seven in P1's (`off`), a seventh in P0's (`on`), and six
/// again (`off`): `id` has `off` or `on` and `kws` with it, and they do what they say. If
/// it's P0's (the ability's source), no other creature changes.
pub fn threshold(t: &mut TestGame, id: ObjectId, off: (i32, i32), on: (i32, i32), kws: &[K]) {
    t.battlefield(P0, "Fugitive Wizard");
    yard(t, P0, &["Forest"; 6]);
    yard(t, P1, &["Forest"; 7]);
    is(t, id, off, kws, false, "six cards in your graveyard");
    let c = t.graveyard(P0, "Forest");
    is(t, id, on, kws, true, "seven cards in your graveyard");
    if t.obj_now(id).controller == P0 {
        alone(t, id);
    }
    works(t, id, kws);
    gone(t, c);
    is(t, id, off, kws, false, "six cards again");
}

/// Four cards of three card types in P0's graveyard and four card types in P1's.
pub fn three_types(t: &mut TestGame) {
    yard(t, P0, &["Grizzly Bears", "Forest", "Shock", "Shock"]);
    yard(t, P1, &["Grizzly Bears", "Forest", "Shock", "Divination"]);
}

/// P0 controls no `walker` (P1's, another planeswalker and `decoys` don't count), then one,
/// then none. Only `id` changes.
fn walker(
    t: &mut TestGame,
    id: ObjectId,
    walker: &str,
    decoys: &[&str],
    off: (i32, i32),
    on: (i32, i32),
    kws: &[K],
) {
    t.battlefield(P0, "Fugitive Wizard");
    is(t, id, off, kws, false, "none");
    t.battlefield(P1, walker);
    is(t, id, off, kws, false, "an opponent's");
    t.battlefield(P0, "Jace Beleren");
    is(t, id, off, kws, false, "another planeswalker");
    for d in decoys {
        t.battlefield(P0, d);
        is(t, id, off, kws, false, "not a planeswalker");
    }
    let w = t.battlefield(P0, walker);
    is(t, id, on, kws, true, "you control one");
    alone(t, id);
    works(t, id, kws);
    gone(t, w);
    is(t, id, off, kws, false, "it left");
}

#[test]
fn as_long_as_you_control_a_planeswalker() {
    cr!("604.2", "611.3a", "613.4c", "205.3j");
    cases(&[
        // "This creature gets +2/+0 as long as you control an Angrath planeswalker."
        ("Angrath's Ambusher", |t, n| {
            let c = t.battlefield(P0, n);
            walker(t, c, "Angrath, the Flame-Chained", &[], (2, 3), (4, 3), &[]);
        }),
        // "As long as you control a Chandra planeswalker, this creature gets +1/+0 and has
        // first strike."
        ("Renegade Firebrand", |t, n| {
            let c = t.battlefield(P0, n);
            walker(
                t,
                c,
                "Chandra, Pyromaster",
                &["Chandra, Fire of Kaladesh // Chandra, Roaring Flame"],
                (3, 2),
                (4, 2),
                &[K::FirstStrike],
            );
        }),
        // "As long as you control a Nissa planeswalker, this creature gets +2/+0 and has
        // vigilance."
        ("Guardian of the Great Conduit", |t, n| {
            let c = t.battlefield(P0, n);
            walker(
                t,
                c,
                "Nissa, Vital Force",
                &["Nissa, Vastwood Seer // Nissa, Sage Animist"],
                (2, 4),
                (4, 4),
                &[K::Vigilance],
            );
        }),
        // "As long as you control a Rowan planeswalker, this creature gets +3/+0."
        ("Rowan's Battleguard", |t, n| {
            let c = t.battlefield(P0, n);
            walker(t, c, "Rowan Kenrith", &[], (3, 3), (6, 3), &[]);
        }),
        // "As long as you control a Teferi planeswalker, this creature gets +4/+0."
        ("Teferi's Sentinel", |t, n| {
            let c = t.battlefield(P0, n);
            walker(
                t,
                c,
                "Teferi, Temporal Archmage",
                &["Teferi, Mage of Zhalfir"],
                (2, 6),
                (6, 6),
                &[],
            );
        }),
    ]);
}

#[test]
fn gets_a_bonus_as_long_as() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "Threshold — This creature gets +1/+0 and has flying as long as there are seven or
        // more cards in your graveyard."
        ("Theorix Metamage // Omit Variables", |t, n| {
            let c = t.battlefield(P0, n);
            threshold(t, c, (2, 3), (3, 3), &[K::Flying]);
        }),
        // "Celebration — This creature gets +1/+0 and has lifelink as long as two or more
        // nonland permanents entered the battlefield under your control this turn."
        ("Tuinvale Guide", |t, n| {
            ruling!(
                "Tuinvale Guide",
                "They won't get more powerful if more than two permanents entered the battlefield under your control in a turn."
            );
            ruling!(
                "Tuinvale Guide",
                "The permanents that entered the battlefield don't need to remain on the battlefield or under your control."
            );
            let c = t.battlefield(P0, n);
            etb(t, P0, "Memnite");
            after_turn(t);
            let l = &[K::Lifelink];
            let a = etb(t, P0, "Memnite");
            is(t, c, (2, 3), l, false, "one this turn, one last turn");
            etb(t, P0, "Forest");
            is(t, c, (2, 3), l, false, "a land");
            etb(t, P1, "Memnite");
            etb(t, P1, "Memnite");
            is(t, c, (2, 3), l, false, "an opponent's");
            let b = etb(t, P0, "Darksteel Relic");
            is(t, c, (3, 3), l, true, "two of yours");
            alone(t, c);
            works(t, c, l);
            let d = etb(t, P0, "Memnite");
            is(t, c, (3, 3), l, true, "no more for three");
            for x in [a, b, d] {
                gone(t, x);
            }
            is(t, c, (3, 3), l, true, "they needn't remain");
            t.advance_to(P0, Step::Upkeep);
            is(t, c, (2, 3), l, false, "another turn");
        }),
        // "Celebration — This creature gets +1/+1 and has trample as long as two or more
        // nonland permanents entered the battlefield under your control this turn."
        ("Grand Ball Guest", |t, n| {
            after_turn(t);
            let c = etb(t, P0, n);
            let k = &[K::Trample];
            is(t, c, (2, 2), k, false, "only itself");
            etb(t, P0, "Forest");
            etb(t, P1, "Memnite");
            etb(t, P1, "Memnite");
            is(t, c, (2, 2), k, false, "a land; an opponent's");
            etb(t, P0, "Darksteel Relic");
            is(t, c, (3, 3), k, true, "itself and an artifact");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            works(t, c, k);
            t.advance_to(P0, Step::Upkeep);
            is(t, c, (2, 2), k, false, "another turn");
        }),
        // "This creature gets +1/+0 and has trample as long as you control a land creature or
        // a land entered the battlefield under your control this turn."
        ("Earth Rumble Wrestlers", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P0, "Forest");
            let k = &[K::Trample];
            is(t, c, (4, 4), k, true, "a land entered this turn");
            after_turn(t);
            is(t, c, (3, 4), k, false, "another turn");
            etb(t, P1, "Forest");
            is(t, c, (3, 4), k, false, "an opponent's land entered");
            etb(t, P0, "Grizzly Bears");
            is(t, c, (3, 4), k, false, "a nonland creature entered");
            let l = etb(t, P0, "Forest");
            is(t, c, (4, 4), k, true, "a land entered under your control");
            alone(t, c);
            works(t, c, k);
            gone(t, l);
            is(t, c, (4, 4), k, true, "it did enter");
            etb(t, P0, "Dryad Arbor");
            etb(t, P1, "Dryad Arbor");
            t.advance_to(P0, Step::Upkeep);
            is(t, c, (4, 4), k, true, "no land entered; a land creature");
            let arbor = t
                .named_on_battlefield("Dryad Arbor")
                .into_iter()
                .find(|a| t.obj_now(*a).controller == P0)
                .unwrap();
            gone(t, arbor);
            is(t, c, (3, 4), k, false, "an opponent's land creature");
        }),
        // "Delirium — This creature gets +1/+2 and has vigilance as long as there are four or
        // more card types among cards in your graveyard."
        ("Spineseeker Centipede", |t, n| {
            let c = t.battlefield(P0, n);
            three_types(t);
            let k = &[K::Vigilance];
            is(t, c, (2, 1), k, false, "four cards, three card types");
            let s = t.graveyard(P0, "Divination");
            is(t, c, (3, 3), k, true, "four card types");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            works(t, c, k);
            gone(t, s);
            is(t, c, (2, 1), k, false, "three again");
            t.graveyard(P0, "Memnite");
            is(t, c, (3, 3), k, true, "an artifact creature: the fourth");
        }),
        // "This creature gets +2/+0 as long as an opponent controls a Human."
        ("Innocent Traveler // Malicious Invader", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            assert!(dfc::transform(&mut t.g, c));
            t.battlefield(P0, "Elite Vanguard");
            t.battlefield(P1, "Grizzly Bears");
            t.graveyard(P2, "Elite Vanguard");
            assert_eq!(pt(t, c), (3, 3), "your own Human");
            let h = t.battlefield(P2, "Elite Vanguard");
            assert_eq!(pt(t, c), (5, 3), "one of the opponents'");
            alone(t, c);
            t.battlefield(P1, "Elite Vanguard");
            assert_eq!(pt(t, c), (5, 3), "a second doesn't matter");
            gone(t, h);
            assert_eq!(pt(t, c), (5, 3), "the other opponent's");
        }),
        // "This creature gets +3/+0 as long as there are two or more unlocked doors among
        // Rooms you control."
        ("Rampaging Soulrager", |t, n| {
            cr!("709.5c", "709.5f", "709.5g");
            const ROOM: &str = "Bottomless Pool // Locker Room";
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, ROOM);
            let b = t.battlefield(P0, ROOM);
            let theirs = t.battlefield(P1, ROOM);
            assert_eq!(pt(t, c), (1, 4), "four locked doors");
            for h in [0, 1] {
                assert!(rooms::unlock(&mut t.g, theirs, h, P1));
            }
            assert_eq!(pt(t, c), (1, 4), "an opponent's");
            assert!(rooms::unlock(&mut t.g, a, 0, P0));
            assert_eq!(pt(t, c), (1, 4), "one unlocked door");
            assert!(rooms::unlock(&mut t.g, a, 1, P0));
            assert_eq!(pt(t, c), (4, 4), "two doors of one Room");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            assert!(rooms::lock(&mut t.g, a, 0));
            assert_eq!(pt(t, c), (1, 4), "one of them locked");
            assert!(rooms::unlock(&mut t.g, b, 0, P0));
            assert_eq!(pt(t, c), (4, 4), "a door of each of two Rooms");
        }),
        // "This creature gets +1/+1 as long as there's a Lesson card in your graveyard."
        ("First-Time Flyer", |t, n| {
            let c = t.battlefield(P0, n);
            t.graveyard(P1, "Environmental Sciences");
            t.graveyard(P0, "Divination");
            assert_eq!(pt(t, c), (1, 2), "an opponent's Lesson; another sorcery");
            let l = t.graveyard(P0, "Environmental Sciences");
            assert_eq!(pt(t, c), (2, 3));
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            t.graveyard(P0, "Environmental Sciences");
            assert_eq!(pt(t, c), (2, 3), "a second doesn't matter");
            gone(t, l);
            assert_eq!(pt(t, c), (2, 3));
            let l =
                t.g.find_in_zone(Zone::Graveyard(P0), "Environmental Sciences")[0];
            gone(t, l);
            assert_eq!(pt(t, c), (1, 2), "none left");
        }),
    ]);
}

#[test]
fn djinns_and_the_most_common_color() {
    cr!("604.2", "611.3a", "613.4c", "105.2");
    cases(&[
        // "This creature gets -2/-2 as long as black is the most common color among all
        // permanents or is tied for most common."
        ("Goham Djinn", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (3, 3), "black is the most common");
            t.battlefield(P0, "Memnite");
            alone(t, c);
            t.battlefield(P1, "Grizzly Bears");
            assert_eq!(pt(t, c), (3, 3), "tied with green");
            t.battlefield(P0, "Exploration");
            assert_eq!(pt(t, c), (5, 5), "green is, counting a noncreature");
            t.lands(P0, "Swamp", 3);
            t.graveyard(P0, "Walking Corpse");
            assert_eq!(
                pt(t, c),
                (5, 5),
                "lands are colorless; a card in a graveyard"
            );
            t.battlefield(P1, "Phyrexian Arena");
            assert_eq!(pt(t, c), (3, 3), "tied, an opponent's counting");
        }),
        // "This creature gets -2/-2 as long as green is the most common color among all
        // permanents or is tied for most common."
        ("Sulam Djinn", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (4, 4), "green is the most common");
            t.battlefield(P1, "Telepathy");
            t.battlefield(P0, "Elite Vanguard");
            assert_eq!(pt(t, c), (4, 4), "a three-way tie");
            alone(t, c);
            t.battlefield(P1, "Telepathy");
            assert_eq!(pt(t, c), (6, 6), "blue is");
            t.lands(P0, "Forest", 3);
            assert_eq!(pt(t, c), (6, 6), "lands are colorless");
            t.battlefield(P1, "Sterling Grove");
            assert_eq!(pt(t, c), (4, 4), "a green and white one is green: tied");
        }),
        // "This creature gets -2/-2 as long as red is the most common color among all
        // permanents or is tied for most common."
        ("Halam Djinn", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (4, 3), "red is the most common");
            t.battlefield(P0, "Walking Corpse");
            assert_eq!(pt(t, c), (4, 3), "tied with black");
            alone(t, c);
            let z = t.battlefield(P1, "Walking Corpse");
            assert_eq!(pt(t, c), (6, 5), "black is");
            t.lands(P0, "Mountain", 3);
            assert_eq!(pt(t, c), (6, 5), "lands are colorless");
            t.battlefield(P1, "Fervor");
            assert_eq!(pt(t, c), (4, 3), "tied, an opponent's enchantment counting");
            t.battlefield(P1, "Walking Corpse");
            assert_eq!(pt(t, c), (6, 5), "black again");
            gone(t, z);
            assert_eq!(pt(t, c), (4, 3), "tied again");
        }),
    ]);
}

/// P0 or P1 casts Scornful Egotist face down (paying {3}).
fn cast_egotist_face_down(t: &mut TestGame, p: PlayerId) -> ObjectId {
    t.lands(p, "Wastes", 3);
    let e = t.hand(p, "Scornful Egotist");
    t.cast(p, e).method(CastMethod::FaceDown(K::Morph)).go();
    t.resolve_all();
    let id = t.g.current(e);
    assert!(t.g.obj(id).face_down && t.on_battlefield(id));
    id
}

fn turn_up(t: &mut TestGame, id: ObjectId) {
    t.g.turn.priority = Some(P0);
    let obj = t.g.current(id);
    t.g.perform_action(P0, Action::Special(SpecialAction::TurnFaceUp { obj }))
        .expect("turned face up");
    t.g.recompute();
}

#[test]
fn gets_a_bonus_for_each() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        // "Threshold — This creature gets +1/+1 for each black permanent your opponents
        // control as long as there are seven or more cards in your graveyard."
        ("Nantuko Blightcutter", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Walking Corpse");
            t.battlefield(P1, "Walking Corpse");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Swamp");
            t.battlefield(P2, "Phyrexian Arena");
            t.battlefield(P2, "Walking Corpse");
            // Three black permanents, one of them no creature.
            threshold(t, c, (2, 2), (5, 5), &[]);
            t.graveyard(P0, "Forest");
            let z = t.battlefield(P1, "Walking Corpse");
            assert_eq!(pt(t, c), (6, 6));
            gone(t, z);
            assert_eq!(pt(t, c), (5, 5));
        }),
        // "This creature gets +2/+2 for each face-down creature on the battlefield. Morph
        // {3}{G}"
        ("Primal Whisperer", |t, n| {
            cr!("708.2a", "702.37e");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, c), (2, 2));
            let e = cast_egotist_face_down(t, P0);
            assert_eq!(pt(t, c), (4, 4));
            t.set_step(P1, Step::PrecombatMain);
            cast_egotist_face_down(t, P1);
            assert_eq!(pt(t, c), (6, 6), "an opponent's counts");
            alone(t, c);
            t.battlefield(P0, "Island");
            turn_up(t, e);
            assert_eq!(pt(t, c), (4, 4), "face up again");
            // Face down it has no ability; it doesn't count itself face up.
            t.set_step(P0, Step::PrecombatMain);
            t.lands(P0, "Forest", 4);
            assert!(facedown::turn_face_down(&mut t.g, c));
            assert_eq!(pt(t, c), (2, 2), "no abilities");
            turn_up(t, c);
            assert_eq!(pt(t, c), (4, 4), "the opponent's face-down creature");
        }),
        // "Multani gets +1/+1 for each land you control and each land card in your
        // graveyard."
        ("Multani, Yavimaya's Avatar", |t, n| {
            ruling!(
                "Multani, Yavimaya's Avatar",
                "In all other zones, it's a 0/0 creature card."
            );
            t.lands(P0, "Forest", 3);
            t.lands(P1, "Forest", 4);
            t.battlefield(P0, "Darksteel Relic");
            yard(t, P0, &["Island", "Forest", "Shock", "Grizzly Bears"]);
            yard(t, P1, &["Forest"]);
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (5, 5), "three lands and two land cards");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            let l = t.battlefield(P0, "Azorius Guildgate");
            assert_eq!(pt(t, c), (6, 6));
            kill(t, l);
            assert_eq!(pt(t, c), (6, 6), "in the graveyard instead");
            let h = t.hand(P0, n);
            let g = t.graveyard(P0, n);
            assert_eq!(pt(t, h), (0, 0), "in the hand");
            assert_eq!(pt(t, g), (0, 0), "in the graveyard");
        }),
        // "Xande gets +1/+1 for each noncreature, nonland card in your graveyard."
        ("Xande, Dark Mage", |t, n| {
            let c = t.battlefield(P0, n);
            yard(
                t,
                P0,
                &["Grizzly Bears", "Forest", "Memnite", "Dryad Arbor"],
            );
            yard(t, P1, &["Shock"]);
            assert_eq!(pt(t, c), (3, 3), "creature and land cards; an opponent's");
            yard(t, P0, &["Shock", "Divination", "Darksteel Relic"]);
            assert_eq!(pt(t, c), (6, 6));
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            let e = t.graveyard(P0, "Telepathy");
            assert_eq!(pt(t, c), (7, 7));
            gone(t, e);
            assert_eq!(pt(t, c), (6, 6));
        }),
    ]);
}

fn set_charge(t: &mut TestGame, id: ObjectId, n: u32) {
    let have = t.counters(id, "charge");
    if n > have {
        t.g.add_counters(obj(id), "charge", n - have, None);
    } else {
        t.g.objects[id.0 as usize]
            .counters
            .insert("charge".into(), n);
        t.g.dirty = true;
    }
    assert_eq!(t.counters(id, "charge"), n);
    t.g.recompute();
}

#[test]
fn station_symbols_with_pumps() {
    cr!("722.2b", "611.3a", "613.4b", "613.4c", "514.2");
    cases(&[
        // "12+ | Flying / This Spacecraft gets +1/+0 for each artifact you control." (0/8)
        ("Uthros Research Craft", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Darksteel Relic");
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Darksteel Relic");
            set_charge(t, c, 11);
            assert!(!is_a(t, c, CardType::Creature), "11 counters");
            assert!(!kw(t, c, K::Flying));
            set_charge(t, c, 12);
            assert!(is_a(t, c, CardType::Creature) && is_a(t, c, CardType::Artifact));
            is(t, c, (3, 8), &[K::Flying], true, "itself and two artifacts");
            alone(t, c);
            works(t, c, &[K::Flying]);
            let r = t.battlefield(P0, "Darksteel Relic");
            assert_eq!(pt(t, c), (4, 8));
            gone(t, r);
            assert_eq!(pt(t, c), (3, 8));
            set_charge(t, c, 11);
            assert!(!is_a(t, c, CardType::Creature) && !kw(t, c, K::Flying));
        }),
        // "8+ | Flying / {1}{R}: This Spacecraft gets +2/+0 until end of turn." (1/5)
        ("Debris Field Crusher", |t, n| {
            let c = t.battlefield(P0, n);
            set_charge(t, c, 7);
            assert!(!is_a(t, c, CardType::Creature), "7 counters");
            assert!(!kw(t, c, K::Flying));
            assert_eq!(acts(t, c, "+2/+0"), 0, "no pump yet");
            set_charge(t, c, 8);
            assert!(is_a(t, c, CardType::Creature) && is_a(t, c, CardType::Artifact));
            is(t, c, (1, 5), &[K::Flying], true, "8 counters");
            t.battlefield(P0, "Fugitive Wizard");
            alone(t, c);
            works(t, c, &[K::Flying]);
            assert_eq!(acts(t, c, "+2/+0"), 1);
            t.battlefield(P0, "Mountain");
            assert!(act(t, P0, c, "+2/+0", &[]).is_err(), "{{1}}{{R}}");
            t.battlefield(P0, "Wastes");
            act(t, P0, c, "+2/+0", &[]).expect("the pump");
            t.resolve_all();
            assert_eq!(pt(t, c), (3, 5));
            t.lands(P0, "Wastes", 2);
            assert!(act(t, P0, c, "+2/+0", &[]).is_err(), "red mana");
            after_turn(t);
            assert_eq!(pt(t, c), (1, 5));
            set_charge(t, c, 7);
            assert_eq!(acts(t, c, "+2/+0"), 0);
            assert!(!is_a(t, c, CardType::Creature) && !kw(t, c, K::Flying));
        }),
    ]);
}
