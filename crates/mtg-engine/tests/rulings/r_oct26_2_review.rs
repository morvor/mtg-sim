//! What the review of rulings-oct26-2 added to its tests: Holo-Engineer beside the other
//! effects that replace the creation of tokens, tokens that aren't created, copies of
//! creatures that aren't what their cards say, counters of a permanent that left and is back,
//! lands entering together by other routes, spells and abilities that are copied, countered or
//! change hands, Georgiou at negative life and in Two-Headed Giant, and total costs with
//! several changes. (The bugs it found are in reconfigure: `tests/keywords/`.)

use crate::r_oct26_1_common::{cast_resolve, e, named};
use crate::r_oct26_2_common::*;
use crate::r_p108_common::two_headed_giant;
use crate::r_s01_common::{attack_with, creatures, stack_library, supported, tokens};
use crate::r_s02_common::{can_activate, can_cast, destroy};
use crate::r_s04_common::{add_mana, next_upkeep, stack_items, top_of_stack};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use crate::r_s07_common::has_kw;
use crate::r_s08_common::{legal_cast_methods, mana_value};
use crate::r_s24_common::pool;
use crate::r_s25_common::{abilities_from, cast_new, spell_copies};
use crate::r_s29_common::{choose_modes, put_counters};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const NORMAL: CastMethod = CastMethod::Normal;

// --- Holo-Engineer --------------------------------------------------------------------------------

const HOLO: &str = "Holo-Engineer";

/// The creature types of the tokens `p` controls, sorted.
fn kinds(t: &TestGame, p: PlayerId) -> Vec<String> {
    let mut v: Vec<String> = tokens(t, p)
        .iter()
        .map(|id| t.obj(*id).chars.subtypes.join(" "))
        .collect();
    v.sort();
    v
}

/// "If one or more tokens would be created under your control, that many 3/3 colorless
/// Illusion artifact creature tokens are created instead." beside other effects of that kind.
/// Its controller chooses the order; each is applied once, to what the last one made of it.
#[test]
fn holo_engineer_beside_other_effects_that_replace_the_creation_of_tokens() {
    cr!("616.1e", "616.1f", "614.5", "614.6");
    supported(HOLO);
    for (other, spell, holo_first, other_first) in [
        // "... it creates twice that many of those tokens instead."
        (
            "Doubling Season",
            "Raise the Alarm",
            &["Illusion"; 4][..],
            &["Illusion"; 4][..],
        ),
        // "... those tokens plus that many 1/1 green Squirrel creature tokens ...": two
        // Illusions and two Squirrels, or that many as two Soldiers and two Squirrels.
        (
            "Chatterfang, Squirrel General",
            "Raise the Alarm",
            &["Illusion", "Illusion", "Squirrel", "Squirrel"],
            &["Illusion"; 4],
        ),
        // "If one or more creature tokens would be created under your control, that many 4/4
        // white Angel creature tokens with flying and vigilance are created instead."
        (
            "Divine Visitation",
            "Raise the Alarm",
            &["Angel", "Angel"],
            &["Illusion", "Illusion"],
        ),
        // A Treasure isn't a creature token until Holo-Engineer makes it one.
        (
            "Divine Visitation",
            "Strike It Rich",
            &["Angel"],
            &["Angel"],
        ),
        // "If you would create a Clue, Food, or Treasure token, instead create one of each."
        (
            "Academy Manufactor",
            "Strike It Rich",
            &["Illusion"],
            &["Illusion"; 3],
        ),
    ] {
        supported(other);
        for (first, expected) in [(0, holo_first), (1, other_first)] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, HOLO);
            t.battlefield(P0, other);
            t.answer(P0, DecisionKind::Replacement, Answer::Index(first));
            cast_resolve(&mut t, P0, spell, &[]);
            let case = format!("{other}, {spell}, {first} first");
            assert_eq!(kinds(&t, P0), expected, "{case}: {}", t.dump_log());
        }
    }
}

/// What the effect says of the tokens besides what they are goes for the Illusions: tapped,
/// tapped and attacking, haste, gone at the end step. They can't be attached.
#[test]
fn holo_engineers_illusions_are_as_the_effect_says_the_tokens_are() {
    cr!("614.6", "608.2c", "701.3b");
    const INFILTRATION: &str = "Dominion Infiltration";
    const GRAY: &str = "Gray and Adira, Forever Joined";
    // The Illusion tokens P0 has, after making sure that it has no others.
    fn only_illusions(t: &TestGame, n: usize) -> Vec<ObjectId> {
        assert_eq!(kinds(t, P0), vec!["Illusion"; n], "{}", t.dump_log());
        tokens(t, P0)
    }
    let new = || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, HOLO);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let theirs = t.battlefield(P1, "Grizzly Bears");
        (t, bears, theirs)
    };
    // "Create a tapped Planet land token named New Planet".
    let (mut t, _, theirs) = new();
    let forest = t.battlefield(P0, "Forest");
    cast_resolve(&mut t, P0, "Genesis Effect", &[e(theirs), e(forest)]);
    let token = only_illusions(&t, 1)[0];
    assert!(t.obj(token).tapped && !t.obj(token).is(CardType::Land));
    // Hero of Bladehold: "create two 1/1 white Soldier creature tokens that are tapped and
    // attacking."
    let (mut t, _, _) = new();
    let hero = t.battlefield(P0, "Hero of Bladehold");
    attack_with(&mut t, &[(hero, P1.into())]);
    t.resolve_all();
    for token in only_illusions(&t, 2) {
        assert!(t.obj(token).tapped);
        assert!(t.g.combat.as_ref().unwrap().attacker(token).is_some());
    }
    // Copies with haste, exiled or sacrificed at the beginning of the next end step:
    // Dominion Infiltration, Gray and Adira, Blastoneuron.
    for card in [INFILTRATION, GRAY, "Blastoneuron"] {
        supported(card);
        let (mut t, bears, theirs) = new();
        if card == INFILTRATION {
            add_mana(&mut t, P0, ManaType::R, 4);
            let s = t.hand(P0, card);
            t.cast(P0, s).x(1).target(theirs).go();
        } else if card == GRAY {
            t.battlefield(P0, card);
            cast_resolve(&mut t, P0, "Opt", &[]);
            t.answer_targets(P0, &[e(bears)]);
            t.advance_to(P0, Step::BeginningOfCombat);
        } else {
            let dead = t.graveyard(P0, "Elvish Visionary");
            t.answer_targets(P0, &[e(dead)]);
            enter(&mut t, P0, card);
        }
        t.resolve_all();
        let token = only_illusions(&t, 1)[0];
        assert!(has_kw(&t, token, KeywordKind::Haste), "{card}");
        assert!(!has_kw(&t, token, KeywordKind::Changeling), "{card}");
        t.advance_to(P0, Step::End);
        t.resolve_all();
        only_illusions(&t, 0);
    }
    // Gwyndala: "Attach it to Gwyndala": nothing to attach.
    let (mut t, _, _) = new();
    let gwyndala = enter(&mut t, P0, "Gwyndala, the Progeny");
    t.resolve_all();
    let token = only_illusions(&t, 1)[0];
    assert_eq!(t.obj(token).attached_to, None);
    assert_eq!(t.pt(gwyndala), (1, 1));
}

/// A copy of a permanent spell becomes a token without being created: nothing that replaces
/// the creation of tokens touches Combadge's copy.
#[test]
fn the_token_combadges_copy_becomes_isnt_created() {
    cr!("111.13", "608.3f");
    supported("Combadge");
    for with in [
        HOLO,
        "Doubling Season",
        "Anointed Procession",
        "Chatterfang, Squirrel General",
    ] {
        supported(with);
        let mut t = TestGame::new(2);
        t.battlefield(P0, with);
        cast_resolve(&mut t, P0, "Combadge", &[]);
        let badges = named(&t, P0, "Combadge");
        assert_eq!(badges.len(), 2, "{with}");
        assert_eq!(tokens(&t, P0).len(), 1, "{with}");
        assert!(badges.contains(&tokens(&t, P0)[0]), "{with}");
    }
    // Countering the copy leaves the spell, which resolves.
    let mut t = TestGame::new(2);
    cast_new(&mut t, P0, "Combadge", &[]);
    t.settle();
    t.resolve();
    let copy = spell_copies(&t)[0];
    cast_new(&mut t, P1, "Counterspell", &[e(copy)]);
    t.resolve_all();
    assert_eq!(named(&t, P0, "Combadge").len(), 1);
    assert!(tokens(&t, P0).is_empty());
}

// --- Copies ---------------------------------------------------------------------------------------

/// The token Dominion Infiltration ("create a token that's a copy of that creature, except it
/// has changeling. Those tokens gain haste.") makes of `creature` for P0.
fn infiltrate(t: &mut TestGame, creature: ObjectId) -> ObjectId {
    t.set_step(P0, Step::PrecombatMain);
    add_mana(t, P0, ManaType::R, 4);
    let s = t.hand(P0, "Dominion Infiltration");
    t.cast(P0, s).x(1).target(creature).go();
    t.resolve_all();
    let made = tokens(t, P0);
    assert_eq!(made.len(), 1, "{}", t.dump_log());
    assert!(has_kw(t, made[0], KeywordKind::Haste));
    made[0]
}

/// (name, power and toughness, mana value, colors) of a permanent.
fn looks(t: &TestGame, id: ObjectId) -> (String, (i32, i32), i64, ColorSet) {
    let c = &t.obj(id).chars;
    (c.name.to_string(), t.pt(id), mana_value(t, id), c.colors)
}

/// "copies exactly what was printed on the original creature and nothing else" is about
/// its copiable values, which aren't those of its card for a creature that's face down, on
/// its back face, merged, prototyped, or that entered as something else.
#[test]
fn infiltrating_creatures_that_arent_what_their_cards_say() {
    cr!("707.2", "707.9a", "708.2a", "712.6d", "707.8a", "731.2a", "702.140e", "719.3d");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let blue = ColorSet::single(Color::Blue);
    let black = ColorSet::single(Color::Black);
    let green = ColorSet::single(Color::Green);
    let changeling = |t: &TestGame, id| has_kw(t, id, KeywordKind::Changeling);
    // Exalted Angel cast face down: a nameless colorless 2/2, face up.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P1, ManaType::C, 3);
    let angel = t.hand(P1, "Exalted Angel");
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    let angel = t.cast(P1, angel).method(morph).go();
    t.resolve_all();
    let angel = t.g.current(angel);
    let token = infiltrate(&mut t, angel);
    assert_eq!(looks(&t, token), (String::new(), (2, 2), 0, ColorSet::NONE));
    assert!(changeling(&t, token) && !t.obj(token).face_down);
    assert!(!has_kw(&t, token, KeywordKind::Flying));
    // Insectile Aberration: a double-faced token with its back face up, whose mana value is
    // its front face's (the register entry).
    // Moonmist ("Transform all Humans.") turns both to Delver of Secrets, a changeling still.
    let mut t = TestGame::new(2);
    let delver = t.battlefield(P1, "Delver of Secrets");
    mtg_engine::dfc::transform(&mut t.g, delver);
    t.settle();
    let token = infiltrate(&mut t, delver);
    let aberration = "Insectile Aberration".to_string();
    assert_eq!(looks(&t, token), (aberration, (3, 2), 1, blue));
    assert!(changeling(&t, token) && has_kw(&t, token, KeywordKind::Flying));
    cast_resolve(&mut t, P0, "Moonmist", &[]);
    let front = ("Delver of Secrets".to_string(), (1, 1), 1, blue);
    assert_eq!(looks(&t, token), front);
    assert_eq!(looks(&t, delver), front);
    assert!(changeling(&t, token) && !changeling(&t, delver));
    // Gemrazer mutated onto Serra Angel: Gemrazer with the Angel's abilities.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let serra = t.battlefield(P1, "Serra Angel");
    let gemrazer = t.hand(P1, "Gemrazer");
    add_mana(&mut t, P1, ManaType::G, 3);
    let mutate = CastMethod::Keyword(KeywordKind::Mutate);
    t.cast(P1, gemrazer).method(mutate).target(serra).go();
    t.resolve_all();
    let merged = creatures(&t, P1)[0];
    let token = infiltrate(&mut t, merged);
    assert_eq!(looks(&t, token), ("Gemrazer".to_string(), (4, 4), 4, green));
    for k in [
        KeywordKind::Trample,
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::Changeling,
    ] {
        assert!(has_kw(&t, token, k), "{k:?}");
    }
    // Phyrexian Fleshgorger cast prototyped, {1}{B}{B} for a 3/3 (its ward costs 3 life).
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let gorger = t.hand(P1, "Phyrexian Fleshgorger");
    add_mana(&mut t, P1, ManaType::B, 3);
    let prototype = CastMethod::Keyword(KeywordKind::Prototype);
    let gorger = t.cast(P1, gorger).method(prototype).go();
    t.resolve_all();
    let gorger = t.g.current(gorger);
    t.answer_yes(P0, true);
    let token = infiltrate(&mut t, gorger);
    let name = "Phyrexian Fleshgorger".to_string();
    assert_eq!(looks(&t, token), (name, (3, 3), 3, black));
    assert_eq!(t.life(P0), 17);
    // Under Essence of the Wild ("Creatures you control enter as a copy of this creature.") the
    // token enters as the Essence: the exception is gone, what it gains afterwards isn't.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Essence of the Wild");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let token = infiltrate(&mut t, bears);
    let essence = ("Essence of the Wild".to_string(), (6, 6), 6, green);
    assert_eq!(looks(&t, token), essence);
    assert!(!changeling(&t, token));
}

/// A flipped creature's copy isn't flipped, and an animated land's isn't animated.
#[test]
fn copies_of_a_flipped_creature_and_of_an_animated_land() {
    cr!("707.2", "707.3", "710.2", "702.73a", "205.3d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    let mut t = TestGame::new(2);
    let akki = t.battlefield(P1, "Akki Lavarunner");
    mtg_engine::flip::flip(&mut t.g, akki);
    t.settle();
    assert_eq!(t.obj(akki).chars.name, "Tok-Tok, Volcano Born");
    // "Create a token that's a copy of target creature an opponent controls, except it has
    // menace."
    supported("Mirror Universe Intrusion");
    cast_resolve(&mut t, P0, "Mirror Universe Intrusion", &[e(akki)]);
    let token = tokens(&t, P0)[0];
    let red = ColorSet::single(Color::Red);
    let expected = ("Akki Lavarunner".to_string(), (1, 1), 4, red);
    assert_eq!(looks(&t, token), expected);
    assert!(has_kw(&t, token, KeywordKind::Menace));
    assert!(!t.obj(token).chars.supertypes.contains(Supertype::Legendary));
    // Treetop Village, a 3/3 Ape until end of turn: a land with changeling, of every creature
    // type only once it's a creature.
    let mut t = TestGame::new(2);
    let village = t.battlefield(P1, "Treetop Village");
    let animate = |t: &mut TestGame, p, id| {
        add_mana(t, p, ManaType::G, 2);
        activate_containing(t, p, id, "3/3").unwrap();
        t.resolve_all();
    };
    animate(&mut t, P1, village);
    assert!(t.obj(village).is_creature());
    let token = infiltrate(&mut t, village);
    assert!(!t.obj(token).is_creature() && t.obj(token).tapped);
    assert!(!t.obj(token).chars.has_subtype("Goblin"));
    t.g.untap(token);
    animate(&mut t, P0, token);
    assert_eq!(t.pt(token), (3, 3));
    assert!(t.obj(token).chars.has_subtype("Goblin"));
}

/// In a game of three, Dominion Infiltration's targets may be different opponents', the legal
/// ones are copied without the other, and all of its tokens are exiled at the end step.
/// Mirror Universe Intrusion kicked copies the creatures of the opponent it targets only.
#[test]
fn copies_of_the_creatures_of_two_opponents() {
    cr!("601.2c", "608.2b", "702.33d", "603.7b");
    let new = || {
        let mut t = TestGame::new(3);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P2, "Hill Giant");
        let lions = t.battlefield(P2, "Savannah Lions");
        (t, [bears, giant, lions])
    };
    let made = |t: &TestGame| {
        let made = tokens(t, P0).into_iter();
        let mut made: Vec<_> = made.map(|id| t.obj(id).chars.name.to_string()).collect();
        made.sort();
        made
    };
    let (mut t, creatures) = new();
    add_mana(&mut t, P0, ManaType::R, 6);
    let s = t.hand(P0, "Dominion Infiltration");
    t.answer_targets(P0, &creatures.map(e));
    t.cast(P0, s).x(3).go();
    destroy(&mut t, creatures[1]);
    t.resolve_all();
    assert_eq!(made(&t), ["Grizzly Bears", "Savannah Lions"]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(made(&t).is_empty());
    let (mut t, _) = new();
    add_mana(&mut t, P0, ManaType::U, 7);
    add_mana(&mut t, P0, ManaType::B, 2);
    let s = t.hand(P0, "Mirror Universe Intrusion");
    t.cast(P0, s).kicked(true).target(P2).go();
    t.resolve_all();
    assert_eq!(made(&t), ["Hill Giant", "Savannah Lions"]);
}

/// Twincast copies whether Highly Illogical was kicked, and with it what the copy may target.
#[test]
fn a_copy_of_a_kicked_highly_illogical_counters_any_spell() {
    cr!("707.10", "707.10c", "702.33d");
    ruling!(
        "Highly Illogical",
        "If Highly Illogical is kicked, it can target any spell, not just a spell with mana value 2 or less."
    );
    for kicked in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let wurm = cast_new(&mut t, P1, "Craw Wurm", &[]);
        let opt = cast_new(&mut t, P0, "Opt", &[]);
        add_mana(&mut t, P0, ManaType::U, if kicked { 4 } else { 2 });
        let illogical = t.hand(P0, "Highly Illogical");
        let illogical = t.cast(P0, illogical).kicked(kicked).target(opt).go();
        cast_new(&mut t, P0, "Twincast", &[e(illogical)]);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[e(wurm)]);
        t.resolve();
        let offered = t.offered_since(from).iter().find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates.contains(&e(wurm))),
            _ => None,
        });
        assert_eq!(offered, Some(kicked));
        t.resolve();
        let countered = |id| t.zone(id) != Zone::Stack;
        assert_eq!((countered(wurm), countered(opt)), (kicked, !kicked));
    }
}

// --- Counters of a permanent that isn't there any more ----------------------------------------------

/// The card is back as a new permanent before the ability resolves, with other counters, or
/// has left a second time: the ability is about the permanent it came from.
#[test]
fn the_counters_of_the_permanent_that_left_count_even_once_its_card_is_back() {
    cr!("608.2h", "113.7a", "400.7");
    ruling!(
        "Exploratory Mission",
        "If Exploratory Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield to determine whether or not you add {R}{R}"
    );
    ruling!(
        "Anthropological Mission",
        "If Anthropological Mission isn't on the battlefield as its ability resolves, use the number of quest counters it had on it before it left the battlefield"
    );
    ruling!(
        "Jadzia Dax, Living Legacy",
        "If Jadzia Dax isn't on the battlefield as her first ability resolves, use the number of counters she had before she left the battlefield to determine how much {G} to add."
    );
    for left_again in [false, true] {
        // `n` counters as it leaves, `m` on the new permanent.
        let away_and_back = |t: &mut TestGame, id, kind: &str, m| {
            let card = move_to(t, id, Zone::Exile).unwrap();
            let back = move_to(t, card, Zone::Battlefield).unwrap();
            put_counters(t, back, kind, m);
            if left_again {
                move_to(t, back, Zone::Hand(P0)).unwrap();
            }
            back
        };
        for (n, m, red) in [(5, 1, 2), (4, 7, 0)] {
            let mut t = TestGame::new(2);
            let mission = t.battlefield(P0, "Exploratory Mission");
            put_counters(&mut t, mission, "quest", n);
            stack_library(&mut t, P0, &["Shock"]);
            enter(&mut t, P0, "Island");
            let back = away_and_back(&mut t, mission, "quest", m);
            t.resolve();
            assert_eq!(pool(&t, P0, ManaType::R), red, "{n}, then {m}");
            // The new one gets no counter from it.
            assert_eq!(t.obj(back).counters.get("quest"), Some(&m));
        }
        for (n, m, kept) in [(3, 1, 1), (2, 7, 0)] {
            let mut t = TestGame::new(2);
            let mission = t.battlefield(P0, "Anthropological Mission");
            put_counters(&mut t, mission, "quest", n);
            cast_new(&mut t, P0, "Lightning Bolt", &[P1.into()]);
            t.settle();
            away_and_back(&mut t, mission, "quest", m);
            let graveyard = t.graveyard_size(P0);
            t.resolve();
            assert_eq!(t.graveyard_size(P0), graveyard + 1 - kept, "{n}, then {m}");
        }
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::Upkeep);
        let jadzia = t.battlefield(P0, "Jadzia Dax, Living Legacy");
        put_counters(&mut t, jadzia, counters::PLUS1, 3);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        let back = away_and_back(&mut t, jadzia, counters::PLUS1, 1);
        t.resolve();
        assert_eq!(pool(&t, P0, ManaType::G), 3);
        assert_eq!(t.obj(back).counters.get(counters::PLUS1), Some(&1));
    }
}

/// Exploratory Mission changes hands with its ability on the stack: the ability is still that
/// of the player who controlled it as it triggered, about the Mission wherever it is.
#[test]
fn exploratory_mission_taken_by_an_opponent_with_its_ability_on_the_stack() {
    cr!("113.8", "603.3a", "608.2h");
    let mut t = TestGame::new(2);
    let mission = t.battlefield(P0, "Exploratory Mission");
    put_counters(&mut t, mission, "quest", 4);
    let mine = stack_library(&mut t, P0, &["Shock"]);
    let theirs = stack_library(&mut t, P1, &["Opt"]);
    enter(&mut t, P0, "Island");
    give_control(&mut t, mission, P1);
    t.resolve();
    assert_eq!(t.counters(mission, "quest"), 5);
    let red = |p| pool(&t, p, ManaType::R);
    assert_eq!((red(P0), red(P1)), (2, 0));
    assert_eq!(
        (t.zone(mine[0]), t.zone(theirs[0])),
        (Zone::Exile, Zone::Library(P1))
    );
    add_mana(&mut t, P0, ManaType::R, 1);
    let shock = t.g.current(mine[0]);
    assert!(can_cast(&mut t, P0, shock, NORMAL));
}

// --- Lands entering together ------------------------------------------------------------------------

/// Lands returned, or shuffled away and put back, by one instruction enter together and
/// don't count each other for Federation Outpost; lands put onto the battlefield one after
/// the other do.
#[test]
fn federation_outpost_entering_with_other_lands_by_other_routes() {
    cr!("614.12", "608.2c", "608.2f");
    ruling!(
        "Federation Outpost",
        "If this land enters the battlefield at the same time as any number of other lands, those other lands are not counted when determining if this land enters tapped or untapped."
    );
    const OUTPOST: &str = "Federation Outpost";
    let tapped = |t: &TestGame| {
        let outposts = named(t, P0, OUTPOST);
        assert_eq!(outposts.len(), 1, "{}", t.dump_log());
        t.obj(outposts[0]).tapped
    };
    for others in [1, 2] {
        let new = || {
            let mut t = TestGame::new(2);
            t.lands(P0, "Wastes", others);
            let outpost = t.battlefield(P0, OUTPOST);
            let forest = t.battlefield(P0, "Forest");
            (t, outpost, forest)
        };
        // "Exile two target artifacts, creatures, and/or lands you control, then return those
        // cards to the battlefield under your control."
        let (mut t, outpost, forest) = new();
        add_mana(&mut t, P0, ManaType::U, 3);
        let flicker = t.hand(P0, "Ghostly Flicker");
        t.answer_targets(P0, &[e(outpost), e(forest)]);
        t.cast(P0, flicker).go();
        t.resolve();
        assert_eq!(tapped(&t), others < 2);
        // "Return to the battlefield all permanent cards in your graveyard that were put there
        // from the battlefield this turn."
        let (mut t, outpost, forest) = new();
        for land in [outpost, forest] {
            destroy(&mut t, land);
        }
        add_mana(&mut t, P0, ManaType::W, 4);
        let reward = t.hand(P0, "Faith's Reward");
        t.cast(P0, reward).go();
        t.resolve();
        assert_eq!(tapped(&t), others < 2);
    }
    // Warp World: every land P0 has goes into the library and is put back at once.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    t.battlefield(P0, OUTPOST);
    t.g.players[0].library.clear();
    add_mana(&mut t, P0, ManaType::R, 8);
    let warp = t.hand(P0, "Warp World");
    t.cast(P0, warp).go();
    t.resolve();
    assert_eq!(named(&t, P0, "Forest").len(), 3);
    assert!(tapped(&t));
    // Primal Surge: "Exile the top card of your library. If it's a permanent card, you may put
    // it onto the battlefield. If you do, repeat this process."
    let mut t = TestGame::new(2);
    stack_library(&mut t, P0, &["Forest", "Island", OUTPOST, "Shock"]);
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    add_mana(&mut t, P0, ManaType::G, 10);
    let surge = t.hand(P0, "Primal Surge");
    t.cast(P0, surge).go();
    t.resolve();
    assert!(!tapped(&t));
}

// --- Kobayashi Maru Scenario ------------------------------------------------------------------------

const MARU: &str = "Kobayashi Maru Scenario";

/// `p`'s next upkeep with the Scenario's ability triggering, `p` choosing `modes`, one for each
/// time. The modes offered each time.
fn maru_modes(t: &mut TestGame, p: PlayerId, modes: &[usize]) -> Vec<Vec<usize>> {
    let from = t.asked().len();
    for m in modes {
        choose_modes(t, p, &[*m]);
    }
    next_upkeep(t, p);
    t.clear_answers();
    modes_offered(t, p, from)
}

/// The mode has been chosen once the ability is on the stack, so countering it changes
/// nothing for later. A copy of the ability has the mode chosen for it and chooses none; a
/// copy of the enchantment is another one, whose modes haven't been chosen.
#[test]
fn kobayashi_marus_modes_when_its_ability_or_itself_is_copied_or_countered() {
    cr!("700.2b", "700.2g", "707.10", "707.2", "701.6a");
    supported(MARU);
    let new = || {
        let mut t = TestGame::new(2);
        let maru = t.battlefield(P0, MARU);
        stack_library(&mut t, P0, &["Wastes"; 12]);
        // "Sensors — Draw two cards."
        assert_eq!(maru_modes(&mut t, P0, &[1]), [[0, 1, 2, 3]]);
        let ability = top_of_stack(&t);
        (t, maru, ability)
    };
    // Stifle: "Counter target activated or triggered ability."
    let (mut t, _, ability) = new();
    let hand = t.hand_size(P0);
    cast_new(&mut t, P1, "Stifle", &[e(ability)]);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(maru_modes(&mut t, P0, &[2]), [[0, 2, 3]]);
    // Strionic Resonator: "{2}, {T}: Copy target triggered ability you control."
    let (mut t, maru, ability) = new();
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let hand = t.hand_size(P0);
    let from = t.asked().len();
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, resonator, 0, &[e(ability)]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 4);
    assert!(modes_offered(&t, P0, from).is_empty());
    // Copy Enchantment: "You may have this enchantment enter as a copy of any enchantment on
    // the battlefield."
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(maru)]);
    enter(&mut t, P0, "Copy Enchantment");
    assert_eq!(named(&t, P0, MARU).len(), 2);
    let mut offered = maru_modes(&mut t, P0, &[2, 2]);
    offered.sort();
    assert_eq!(offered, [vec![0, 1, 2, 3], vec![0, 2, 3]]);
    // The Scenario leaves with "Abandon Ship — You lose the game." on the stack.
    let mut t = TestGame::new(2);
    let maru = t.battlefield(P0, MARU);
    maru_modes(&mut t, P0, &[3]);
    destroy(&mut t, maru);
    assert!(!t.has_lost(P0));
    t.resolve_all();
    assert!(t.has_lost(P0));
}

/// Two upkeeps in one turn (Paradox Haze: "At the beginning of enchanted player's first upkeep
/// each turn, that player gets an additional upkeep step after this step."): the ability
/// triggers in each, and what was chosen in the first isn't offered in the second.
#[test]
fn kobayashi_maru_in_two_upkeeps_of_one_turn() {
    cr!("603.2b", "700.2b", "500.9");
    let mut t = TestGame::new(2);
    t.battlefield(P0, MARU);
    attach_new(&mut t, P0, "Paradox Haze", P0);
    stack_library(&mut t, P0, &["Wastes"; 12]);
    let from = t.asked().len();
    choose_modes(&mut t, P0, &[2]);
    choose_modes(&mut t, P0, &[1]);
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Draw);
    assert_eq!(
        modes_offered(&t, P0, from),
        [vec![0, 1, 2, 3], vec![0, 1, 3]]
    );
    assert_eq!(officers(&t, P0), 2);
}

// --- Khaaaaaaaaaaaannn! -----------------------------------------------------------------------------

/// "If that creature would die this turn, exile it instead." beside other effects of that kind
/// (its controller chooses), beside regeneration (it doesn't die), under another player's
/// control, and as no creature at all any more.
#[test]
fn khaan_beside_other_effects_and_after_changes_to_the_creature() {
    cr!("614.6", "616.1e", "701.19a", "608.2b", "700.4");
    const KHAAN: &str = "Khaaaaaaaaaaaannn!";
    ruling!(
        "Khaaaaaaaaaaaannn!",
        "Khaaaaaaaaaaaannn!'s replacement effect will exile the target creature if it would die this turn for any reason, not just due to lethal damage."
    );
    let khaan = |t: &mut TestGame, x: u32, target| {
        add_mana(t, P0, ManaType::R, 1 + x);
        let s = t.hand(P0, KHAAN);
        t.cast(P0, s).x(x.into()).target(target).go();
    };
    // Drudge Skeletons regenerates once, and is exiled the next time.
    let mut t = TestGame::new(2);
    let skeletons = t.battlefield(P1, "Drudge Skeletons");
    add_mana(&mut t, P1, ManaType::B, 1);
    t.activate(P1, skeletons, 0, &[]).unwrap();
    t.resolve_all();
    khaan(&mut t, 1, skeletons);
    t.resolve_all();
    assert!(t.on_battlefield(skeletons) && t.obj(skeletons).tapped);
    destroy(&mut t, skeletons);
    assert_eq!(t.zone(skeletons), Zone::Exile);
    // Kalitas: "If a nontoken creature an opponent controls would die, instead exile that card
    // and create a 2/2 black Zombie creature token." P1 chooses which of the two applies.
    for (choice, zombies) in [(0, 1), (1, 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer(P1, DecisionKind::Replacement, Answer::Index(choice));
        khaan(&mut t, 1, bears);
        t.resolve_all();
        assert_eq!(t.zone(bears), Zone::Exile);
        assert_eq!(tokens(&t, P0).len(), zombies);
    }
    // It has changed hands, or is an artifact and no creature (Swift Reconfiguration:
    // "Enchanted permanent is a Vehicle artifact with crew 5 and it loses all other card
    // types."), as it's put into the graveyard.
    supported("Swift Reconfiguration");
    for reconfigured in [false, true] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        khaan(&mut t, 0, wurm);
        t.resolve_all();
        if reconfigured {
            attach_new(&mut t, P0, "Swift Reconfiguration", wurm);
            assert!(!t.obj(wurm).is_creature());
        } else {
            give_control(&mut t, wurm, P0);
        }
        destroy(&mut t, wurm);
        assert_eq!(t.zone(wurm), Zone::Exile, "{reconfigured}");
    }
    // An illegal target (Alpha Authority: "Enchanted creature has hexproof ..."): no effect.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    khaan(&mut t, 1, wurm);
    attach_new(&mut t, P1, "Alpha Authority", wurm);
    t.resolve_all();
    assert_eq!(t.obj(wurm).damage, 0);
    destroy(&mut t, wurm);
    assert_eq!(t.zone(wurm), Zone::Graveyard(P1));
}

// --- Georgiou, Terran Emperor -----------------------------------------------------------------------

const GEORGIOU: &str = "Georgiou, Terran Emperor";

/// At -3 life under "You don't lose the game for having 0 or less life.": effects that set or
/// double the life total, and losing her.
#[test]
fn georgiou_at_negative_life() {
    cr!("119.5", "119.6", "107.1b", "701.10d", "704.5a");
    let new = || {
        supported(GEORGIOU);
        let mut t = TestGame::new(2);
        let georgiou = t.battlefield(P0, GEORGIOU);
        t.g.player_mut(P0).life = -3;
        t.settle();
        assert!(!t.has_lost(P0));
        (t, georgiou)
    };
    // "Each player's life total becomes the lowest life total among all players."
    let (mut t, _) = new();
    cast_resolve(&mut t, P0, "Repay in Kind", &[]);
    assert_eq!((t.life(P0), t.life(P1)), (-3, -3));
    assert!(t.has_lost(P1) && !t.has_lost(P0));
    // "Double target player's life total."
    let (mut t, _) = new();
    cast_resolve(&mut t, P0, "Beacon of Immortality", &[P0.into()]);
    assert_eq!(t.life(P0), -6);
    // "{T}: Exchange target opponent's life total with this creature's toughness.": a 0/-3.
    let (mut t, _) = new();
    let tree = t.battlefield(P1, "Tree of Perdition");
    t.activate(P1, tree, 0, &[P0.into()]).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.on_battlefield(tree)), (13, false));
    // An opponent takes her.
    let (mut t, georgiou) = new();
    give_control(&mut t, georgiou, P1);
    assert!(t.has_lost(P0) && !t.has_lost(P1));
}

/// The team's life total is each member's: her controller doesn't lose the game for it, so
/// the team doesn't, and neither of them can pay life.
#[test]
fn georgiou_in_two_headed_giant() {
    cr!("704.6a", "810.8a", "810.9a", "119.4");
    ruling!(
        "Georgiou, Terran Emperor",
        "If you're at 0 or less life, you can't pay any amount of life except 0."
    );
    let mut t = two_headed_giant();
    t.battlefield(P0, GEORGIOU);
    t.g.lose_life(P1, 35);
    t.settle();
    let players = [P0, P1, P2, PlayerId(3)];
    assert_eq!(players.map(|p| t.life(p)), [-5, -5, 30, 30]);
    assert!(players.iter().all(|p| !t.has_lost(*p)));
    for p in players {
        // "Pay 1 life: This creature gets +1/+1 until end of turn."
        let wall = t.battlefield(p, "Wall of Blood");
        let ok = p == P2 || p == PlayerId(3);
        assert_eq!(can_activate(&mut t, p, wall), ok, "{p}");
    }
}

// --- Total costs --------------------------------------------------------------------------------------

/// The least mana with which P0 can cast `card` at `target`, for blue mana only.
fn least_mana(t: &TestGame, card: ObjectId, target: Option<ObjectId>) -> Option<u32> {
    (0..12).find(|n| {
        let mut g = TestGame::new(2);
        g.g = t.g.clone();
        g.g.players[0].mana_pool.empty();
        add_mana(&mut g, P0, ManaType::U, *n);
        let mut spell = g.cast(P0, card);
        if let Some(x) = target {
            spell = spell.target(x);
        }
        spell.try_go().is_ok()
    })
}

/// Several increases and reductions at once: all the increases, then all the reductions, which
/// take only generic mana, then Trinisphere ("each spell that would cost less than three
/// mana to cast costs three mana to cast").
#[test]
fn total_costs_with_several_increases_and_reductions() {
    cr!("601.2f", "118.7a");
    ruling!(
        "Cloak and Phaser",
        "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions."
    );
    ruling!(
        "Guidance Failure",
        "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions (such as that of Guidance Failure's first ability)."
    );
    const SPHERE: &str = "Sphere of Resistance";
    const THALIA: &str = "Thalia, Guardian of Thraben";
    const MAGE: &str = "Goblin Electromancer";
    const TRINISPHERE: &str = "Trinisphere";
    // Guidance Failure, {3}{U}, {1} less at an attacking creature.
    for (with, attacking, expected) in [
        (&[THALIA][..], true, 4),
        (&[THALIA], false, 5),
        (&[MAGE, SPHERE, SPHERE], true, 4),
        (&[MAGE, MAGE], true, 1),
        (&[MAGE, MAGE, MAGE, SPHERE], true, 1),
        (&[MAGE, MAGE, MAGE, TRINISPHERE], true, 3),
    ] {
        let mut t = TestGame::new(2);
        for w in with {
            supported(w);
            t.battlefield(P0, w);
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P1, Step::PrecombatMain);
        if attacking {
            attack_with(&mut t, &[(bears, P0.into())]);
        }
        let card = t.hand(P0, "Guidance Failure");
        let least = least_mana(&t, card, Some(bears));
        assert_eq!(least, Some(expected), "{with:?}, attacking: {attacking}");
    }
    // Cloak and Phaser, {8}{U}, {1} less for each differently named land.
    for (lands, with, expected) in [
        (5, &[SPHERE, THALIA][..], 6),
        (5, &[SPHERE, THALIA, MAGE], 5),
        (12, &[SPHERE], 1),
        (12, &[SPHERE, TRINISPHERE], 3),
        (5, &[TRINISPHERE], 4),
    ] {
        let mut t = TestGame::new(2);
        for w in with {
            t.battlefield(P0, w);
        }
        named_lands(&mut t, P0, lands);
        let card = t.hand(P0, "Cloak and Phaser");
        let least = least_mana(&t, card, None);
        assert_eq!(least, Some(expected), "{lands} lands, {with:?}");
    }
}

// --- Blastoneuron -------------------------------------------------------------------------------------

/// "Whenever one or more cards leave your graveyard, each opponent loses 1 life and you gain 1
/// life.": once for each time cards leave it, whatever takes them and however many.
#[test]
fn blastoneuron_and_the_ways_cards_leave_a_graveyard() {
    cr!("603.2c", "603.10a", "702.66a", "702.138a", "702.34a", "111.7");
    ruling!(
        "Blastoneuron",
        "If multiple cards leave your graveyard at the same time, Blastoneuron's last ability will trigger only once."
    );
    let new = |cards: usize| {
        let mut t = TestGame::new(3);
        let jellyfish = t.battlefield(P0, "Blastoneuron");
        for _ in 0..cards {
            t.graveyard(P0, "Shock");
        }
        (t, jellyfish)
    };
    // Delve: "Each card you exile from your graveyard while casting this spell pays for {1}."
    let (mut t, jellyfish) = new(7);
    add_mana(&mut t, P0, ManaType::U, 1);
    let all: Vec<Entity> = t.g.players[0].graveyard.iter().map(|c| e(*c)).collect();
    let cruise = t.hand(P0, "Treasure Cruise");
    t.answer_choose(P0, &all);
    t.cast(P0, cruise).go();
    t.settle();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(abilities_from(&t, jellyfish).len(), 1);
    // Each opponent, in a game of three.
    t.resolve();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [21, 19, 19]);
    // Escape: Uro as the spell is cast, then the five other cards as its cost is paid.
    let (mut t, jellyfish) = new(5);
    let uro = t.graveyard(P0, "Uro, Titan of Nature's Wrath");
    add_mana(&mut t, P0, ManaType::G, 2);
    add_mana(&mut t, P0, ManaType::U, 2);
    let escape = legal_cast_methods(&mut t, P0, uro).remove(0);
    t.cast(P0, uro).method(escape).go();
    t.settle();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(abilities_from(&t, jellyfish).len(), 2);
    // Flashback: the spell itself.
    let (mut t, jellyfish) = new(1);
    let twice = t.graveyard(P0, "Think Twice");
    add_mana(&mut t, P0, ManaType::U, 3);
    let flashback = legal_cast_methods(&mut t, P0, twice).remove(0);
    t.cast(P0, twice).method(flashback).go();
    t.settle();
    assert_eq!(abilities_from(&t, jellyfish).len(), 1);
    // Living Death: "Each player exiles all creature cards from their graveyard, then
    // sacrifices all creatures they control, then puts all cards they exiled this way onto
    // the battlefield." Blastoneuron is sacrificed after it saw the two cards leave.
    let (mut t, jellyfish) = new(0);
    for card in ["Grizzly Bears", "Hill Giant"] {
        t.graveyard(P0, card);
    }
    add_mana(&mut t, P0, ManaType::B, 5);
    let death = t.hand(P0, "Living Death");
    t.cast(P0, death).go();
    t.resolve();
    assert_eq!(t.zone(jellyfish), Zone::Graveyard(P0));
    assert_eq!(stack_items(&t).len(), 1, "{}", t.dump_log());
    // A token isn't a card: nothing for its ceasing to exist.
    let (mut t, _) = new(0);
    let soldier = crate::r_s02_common::create_token(&mut t, P0, "Soldier");
    destroy(&mut t, soldier);
    t.resolve_all();
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 20, 20]);
    // An opponent's effect: Bojuka Bog, "When this land enters, exile target player's
    // graveyard." P1's own graveyard doesn't count.
    let (mut t, _) = new(2);
    for whose in [P1, P0] {
        t.graveyard(P1, "Forest");
        t.answer_targets(P1, &[whose.into()]);
        enter(&mut t, P1, "Bojuka Bog");
        t.resolve_all();
        let drained = i32::from(whose == P0);
        let lives = [20 + drained, 20 - drained, 20 - drained];
        assert_eq!([P0, P1, P2].map(|p| t.life(p)), lives);
    }
}

/// "Sacrifice it at the beginning of the next end step.": only its controller can, and the
/// delayed ability is over even if they don't.
#[test]
fn blastoneurons_token_under_another_players_control_isnt_sacrificed() {
    cr!("701.21a", "603.7b");
    let mut t = TestGame::new(2);
    let visionary = t.graveyard(P0, "Elvish Visionary");
    t.answer_targets(P0, &[e(visionary)]);
    enter(&mut t, P0, "Blastoneuron");
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    give_control(&mut t, token, P1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(token));
    give_control(&mut t, token, P0);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(token));
}
