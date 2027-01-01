//! Rulings item rulings-oct26-4, review — what the cards do beside other effects: copies made
//! with exceptions of flip cards, of double-faced tokens and of each other, creatures that
//! mutate onto them (Shore Leave Planet, Colossal Clone Master, Reg Barclay, Jurati), abilities
//! that are copied or whose source changed sides (Kes, Seven of Nine), discards and counters
//! that are replaced (Seven of Nine, Chief O'Brien, Optimization Annex), permanents of more
//! than one card (Temporal Tribulation, Spock), commanders and copies on the stack as the
//! combat phase ends (Merciful Mandate), and Two-Headed Giant.

use crate::r_oct26_1_common::e;
use crate::r_oct26_2_common::named_lands;
use crate::r_oct26_3_common::FOE;
use crate::r_oct26_4_common::{jurati_copies, reg_copies, shore_leave};
use crate::r_p023_common::{enter_copying, unsick};
use crate::r_p114_common::{commander_game_n, make_commander};
use crate::r_s01_common::{attack_with, block_and_finish, tokens, with_subtype};
use crate::r_s03_common::respond;
use crate::r_s04_common::add_mana;
use crate::r_s05_common::enter;
use crate::r_s06_common::{attach_new, attached_to, give_control};
use crate::r_s17_common::{token_copy, transform};
use crate::r_s25_common::{abilities_from, cast_new, lands_for_cost, legendary, name_now};
use crate::r_s29_common::{cast_and_resolve, put_counters};
use crate::rulesguru_common::mutate_onto;
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::flip::flip;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;
use KeywordKind::{Flying, Haste, Lifelink, Protection, Reach, Trample, Vigilance};

const PLANET: &str = "Shore Leave Planet";

/// The permanent's name, power and toughness, and those of these keywords it has.
fn looks(t: &TestGame, id: ObjectId) -> (String, (i32, i32), Vec<KeywordKind>) {
    let of_interest = [
        Flying, Haste, Lifelink, Protection, Reach, Trample, Vigilance,
    ];
    let has = |k: &KeywordKind| t.obj_now(id).has_keyword(*k);
    let keywords = of_interest.into_iter().filter(has).collect();
    (name_now(t, id), t.pt(id), keywords)
}

type LooksLike = (String, (i32, i32), Vec<KeywordKind>);

fn expect(name: &str, pt: (i32, i32), keywords: &[KeywordKind]) -> LooksLike {
    (name.to_string(), pt, keywords.to_vec())
}

/// Whether `id` is an artifact creature with the subtype `s` that isn't legendary: what the
/// exceptions of the Planet (a Robot) and of Reg Barclay (an Illusion) make of a copy.
fn has_exceptions(t: &TestGame, id: ObjectId, s: &str) -> bool {
    let o = t.obj_now(id);
    let artifact_creature = o.is(CardType::Artifact) && o.is(CardType::Creature);
    artifact_creature && o.chars.has_subtype(s) && !legendary(t, id)
}

fn ready(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    unsick(t, id);
    id
}

// --- Copies ----------------------------------------------------------------------------

/// The Planet copies both sides of a flip card and has the one its own status says (707.3); its
/// exceptions hold for both, and for the copies of it, which aren't flipped themselves
/// (110.5b). The status stays as it becomes a land again (110.5c), and what it copies next.
#[test]
fn a_planet_thats_a_flip_card() {
    cr!("707.3", "707.9b", "710.2", "110.5b", "110.5c");
    let akki_card = "Akki Lavarunner";
    let akki = expect(akki_card, (1, 1), &[Haste]);
    let tok_tok = expect("Tok-Tok, Volcano Born", (2, 2), &[Protection]);
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, PLANET);
    let original = t.battlefield(P0, akki_card);
    shore_leave(&mut t, planet, original);
    assert_eq!(looks(&t, planet), akki);
    assert!(has_exceptions(&t, planet, "Robot"));
    // "Whenever this creature deals damage to an opponent, flip it."
    attack_with(&mut t, &[(planet, FOE)]);
    block_and_finish(&mut t, P1, &[]);
    t.resolve_all();
    assert_eq!(looks(&t, planet), tok_tok);
    assert!(has_exceptions(&t, planet, "Robot") && has_exceptions(&t, planet, "Shaman"));
    let clone = enter_copying(&mut t, P0, "Clone", planet);
    let token = token_copy(&mut t, P0, planet)[0];
    for id in [clone, token] {
        assert_eq!(looks(&t, id), akki);
        assert!(has_exceptions(&t, id, "Robot") && has_exceptions(&t, id, "Warrior"));
        assert!(flip(&mut t.g, id));
        t.settle();
        assert_eq!(looks(&t, id), tok_tok);
        assert!(has_exceptions(&t, id, "Robot") && has_exceptions(&t, id, "Shaman"));
    }
    // (None of the three is legendary: 704.5j does nothing.)
    assert_eq!(t.named_on_battlefield("Tok-Tok, Volcano Born").len(), 3);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(name_now(&t, planet), PLANET);
    shore_leave(&mut t, planet, original);
    assert_eq!(looks(&t, planet), tok_tok);
    let giant = t.battlefield(P0, "Hill Giant");
    t.advance_to(P1, Step::PrecombatMain);
    shore_leave(&mut t, planet, giant);
    assert_eq!(looks(&t, planet), expect("Hill Giant", (3, 3), &[]));
}

/// Reg Barclay's token copy of a double-faced creature is double-faced, with his exceptions on
/// both faces; so is Jurati's token copy of that token (707.8a: "as modified by any other copy
/// effects that apply to that object"), which enters with the same face up.
#[test]
fn a_token_copied_from_a_double_faced_token_keeps_its_exceptions() {
    cr!("707.8a", "707.3", "707.9a", "707.9b");
    for back in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Reg Barclay, Fidgety Fantasist");
        let hydra = t.battlefield(P0, "Polukranos Reborn");
        let first = reg_copies(&mut t, hydra);
        if back {
            transform(&mut t, first);
        }
        let second = jurati_copies(&mut t, first)[0];
        let third = token_copy(&mut t, P0, second)[0];
        for id in [first, second, third] {
            for now_back in [back, !back] {
                let expected = if now_back {
                    let keywords = [Haste, Lifelink, Reach];
                    expect("Polukranos, Engine of Ruin", (6, 6), &keywords)
                } else {
                    expect("Polukranos Reborn", (4, 5), &[Haste, Reach])
                };
                assert_eq!(looks(&t, id), expected);
                assert!(has_exceptions(&t, id, "Illusion") && has_exceptions(&t, id, "Hydra"));
                assert_eq!(t.obj_now(id).face == FaceState::Back, now_back);
                // The back face's one ability or the front face's, two keywords or one, haste.
                assert_eq!(
                    t.obj_now(id).chars.abilities.len(),
                    if now_back { 4 } else { 3 }
                );
                transform(&mut t, id);
            }
        }
    }
}

/// "If a creature that's a copy of another creature mutates, the characteristics it gains from
/// mutating apply after applying the copy effect." (Release notes of Ikoria: Lair of Behemoths,
/// April 10, 2020; CR 731.2a, 613.2a.)
#[test]
fn a_creature_mutates_onto_these_copies() {
    cr!("731.2a", "613.2a", "702.140e", "707.9a", "707.9b");
    for on_top in [true, false] {
        // The Planet, a Serra Angel until end of turn.
        let mut t = TestGame::new(2);
        let planet = t.battlefield(P0, PLANET);
        let angel = t.battlefield(P1, "Serra Angel");
        give_control(&mut t, angel, P0);
        shore_leave(&mut t, planet, angel);
        mutate_onto(&mut t, P0, "Gemrazer", "GGG", planet, on_top);
        let all = [Flying, Reach, Trample, Vigilance];
        let gemrazer = |keywords| expect("Gemrazer", (4, 4), keywords);
        let merged = if on_top {
            gemrazer(&all)
        } else {
            expect("Serra Angel", (4, 4), &all)
        };
        assert_eq!(looks(&t, planet), merged);
        assert_eq!(has_exceptions(&t, planet, "Robot"), !on_top);
        t.advance_to(P1, Step::Upkeep);
        // The Planet's three abilities and Gemrazer's four.
        assert_eq!(t.obj_now(planet).chars.abilities.len(), 7);
        let o = t.obj_now(planet);
        assert_eq!(
            (o.is(CardType::Creature), o.is(CardType::Land)),
            (on_top, !on_top)
        );
        if on_top {
            assert_eq!(looks(&t, planet), gemrazer(&[Reach, Trample]));
        } else {
            assert_eq!(name_now(&t, planet), PLANET);
        }
        // Reg Barclay's token: with a card on top it isn't a token, but it's still what "that
        // token" is, which is exiled at the beginning of the end step.
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Reg Barclay, Fidgety Fantasist");
        let angel = t.battlefield(P0, "Serra Angel");
        let token = reg_copies(&mut t, angel);
        mutate_onto(&mut t, P0, "Gemrazer", "GGG", token, on_top);
        let all = [Flying, Haste, Reach, Trample, Vigilance];
        let merged = if on_top {
            gemrazer(&all)
        } else {
            expect("Serra Angel", (4, 4), &all)
        };
        assert_eq!(looks(&t, token), merged);
        assert_eq!(has_exceptions(&t, token, "Illusion"), !on_top);
        assert_eq!(t.obj_now(token).is_token(), !on_top);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(!t.on_battlefield(token) && t.in_exile("Gemrazer"));
        // The Clone Master: "If a merged permanent has characteristic-defining abilities, they
        // overwrite the characteristics from the topmost object." (The same release notes.)
        let mut t = TestGame::new(2);
        named_lands(&mut t, P0, 6);
        let angel = t.battlefield(P1, "Serra Angel");
        let copy = enter_copying(&mut t, P0, "Colossal Clone Master", angel);
        mutate_onto(&mut t, P0, "Gemrazer", "GGG", copy, on_top);
        let name = if on_top { "Gemrazer" } else { "Serra Angel" };
        let merged = expect(name, (6, 6), &[Flying, Reach, Trample, Vigilance]);
        assert_eq!(looks(&t, copy), merged);
        // P1's Clone of it counts P1's lands.
        named_lands(&mut t, P1, 3);
        let clone = enter_copying(&mut t, P1, "Clone", copy);
        let merged = expect(name, (3, 3), &[Flying, Reach, Trample, Vigilance]);
        assert_eq!(looks(&t, clone), merged);
    }
}

// --- Abilities that are copied, or whose source has changed sides -----------------------

/// "At the beginning of your end step, put a time counter on Kes, then draw X cards, where X is
/// the number of time counters on her. Then if she has nine or more time counters on her,
/// sacrifice her." A copy does all of it again, for the counters she had if she's gone (608.2h);
/// a player who doesn't control her can't sacrifice her (701.21a).
#[test]
fn kess_ability_copied_and_after_another_player_took_her() {
    cr!("707.10", "608.2h", "608.2c", "701.21a");
    let cases: [(u32, bool, &[usize], bool); 4] = [
        (3, false, &[4, 5], true),
        (7, false, &[8, 9], false),
        (8, false, &[9, 9], false),
        (8, true, &[9], true),
    ];
    for (had, taken, draws, stays) in cases {
        let mut t = TestGame::new(2);
        let kes = t.battlefield(P0, "Kes, Evolving Telepath");
        let resonator = t.battlefield(P0, "Strionic Resonator");
        put_counters(&mut t, kes, counters::TIME, had);
        t.advance_to(P0, Step::End);
        t.settle();
        let ability = abilities_from(&t, kes)[0];
        if taken {
            give_control(&mut t, kes, P1);
        } else {
            add_mana(&mut t, P0, ManaType::C, 2);
            t.activate(P0, resonator, 0, &[e(ability)]).unwrap();
            t.resolve();
        }
        assert_eq!(abilities_from(&t, kes).len(), draws.len());
        for n in draws {
            let hand = t.hand_size(P0);
            t.resolve();
            assert_eq!(t.hand_size(P0) - hand, *n, "{had} {taken}");
        }
        assert_eq!(t.on_battlefield(kes), stays, "{had} {taken}");
        assert_eq!(t.hand_size(P1), 0);
    }
}

/// "{T}: Draw a card, then discard a card. When you discard a nonland card this way, put two
/// charge counters on up to one target artifact." The ability and its reflexive trigger can each
/// be copied. A card put on top of the library instead (Library of Leng) without being revealed
/// has undefined characteristics (701.9c), so no nonland card was discarded.
#[test]
fn seven_of_nines_abilities_copied_and_a_discard_put_on_the_library() {
    cr!("603.12", "707.10", "701.9c");
    let setup = |with: &str| {
        let mut t = TestGame::new(2);
        let seven = t.battlefield(P0, "Seven of Nine, Tertiary Adjunct");
        let other = t.battlefield(P0, with);
        let ring = t.battlefield(P0, "Sol Ring");
        let cards = [t.hand(P0, "Shock"), t.hand(P0, "Opt")];
        (t, seven, other, ring, cards)
    };
    // "Whenever you activate an ability, if it isn't a mana ability, you may pay {2}. If you do,
    // copy that ability. ..."
    let (mut t, seven, _, ring, cards) = setup("Rings of Brighthearth");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.answer_yes(P0, true);
    t.activate(P0, seven, 0, &[]).unwrap();
    for id in cards {
        t.answer_choose(P0, &[e(id)]);
        t.answer_targets(P0, &[e(ring)]);
    }
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 2);
    assert_eq!(t.counters(ring, counters::CHARGE), 4);
    // The reflexive trigger, with Strionic Resonator.
    let (mut t, seven, resonator, ring, cards) = setup("Strionic Resonator");
    t.activate(P0, seven, 0, &[]).unwrap();
    t.answer_choose(P0, &[e(cards[0])]);
    t.answer_targets(P0, &[e(ring)]);
    t.resolve();
    let reflexive = abilities_from(&t, seven);
    assert_eq!(reflexive.len(), 1);
    add_mana(&mut t, P0, ManaType::C, 2);
    let target = [e(reflexive[0])];
    t.activate(P0, resonator, 0, &target).unwrap();
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 1);
    assert_eq!(t.counters(ring, counters::CHARGE), 4);
    // "If an effect causes you to discard a card, discard it, but you may put it on top of your
    // library instead of into your graveyard."
    for on_library in [true, false] {
        let (mut t, seven, _, ring, cards) = setup("Library of Leng");
        t.activate(P0, seven, 0, &[]).unwrap();
        t.answer_choose(P0, &[e(cards[0])]);
        t.answer_yes(P0, on_library);
        t.answer_targets(P0, &[e(ring)]);
        t.resolve();
        assert_eq!(matches!(t.zone(cards[0]), Zone::Library(_)), on_library);
        assert_eq!(abilities_from(&t, seven).len(), usize::from(!on_library));
        t.resolve_all();
        let put = if on_library { 0 } else { 2 };
        assert_eq!(t.counters(ring, counters::CHARGE), put);
    }
}

// --- Counters that are replaced ----------------------------------------------------------

/// Doubling gives a permanent as many more of each kind of counter as it has (701.10e): each
/// kind is put on it as an event of its own that replacement effects modify.
#[test]
fn chief_obrien_beside_effects_that_change_how_many_counters_are_put() {
    cr!("701.10e", "614.1a", "616.1", "614.16");
    let doubled = |mine: Option<&str>, theirs: Option<&str>, on: &str, had: &[(&str, u32)]| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Chief Miles O'Brien");
        let id = t.battlefield(P0, on);
        for (kind, n) in had {
            put_counters(&mut t, id, kind, *n);
        }
        for (p, name) in [(P0, mine), (P1, theirs)] {
            if let Some(name) = name {
                t.battlefield(p, name);
            }
        }
        t.answer_targets(P0, &[e(id)]);
        t.g.draw_cards(P0, 2);
        t.g.flush_events();
        t.resolve_all();
        let now: Vec<u32> = had.iter().map(|(kind, _)| t.counters(id, kind)).collect();
        now
    };
    let kinds = [("+1/+1", 3), ("flying", 1), ("stun", 2)];
    assert_eq!(doubled(None, None, "Craw Wurm", &kinds), [6, 2, 4]);
    // "If an opponent would put one or more counters on a permanent or player, they put half
    // that many of each of those kinds of counters ... instead, rounded down."
    let vorinclex = Some("Vorinclex, Monstrous Raider");
    assert_eq!(doubled(None, vorinclex, "Craw Wurm", &kinds), [4, 1, 3]);
    let season = Some("Doubling Season");
    assert_eq!(doubled(season, None, "Craw Wurm", &kinds), [9, 3, 6]);
    // Only charge counters: "that many plus one".
    let annex = Some("Optimization Annex");
    let kinds = [("charge", 3), ("oil", 1)];
    assert_eq!(doubled(annex, None, "Sol Ring", &kinds), [7, 2]);
}

/// "If one or more charge counters would be put on an artifact you control, that many plus one
/// charge counters are put on it instead.": before or after Doubling Season's effect, as the
/// artifact's controller chooses (616.1), and for a land that enters as an artifact with charge
/// counters on it (614.12).
#[test]
fn optimization_annex_beside_doubling_season_and_a_land_thats_an_artifact() {
    cr!("616.1", "614.1a", "614.12");
    for (first, expected) in [("Annex", 6), ("Doubling", 5)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Optimization Annex");
        t.battlefield(P0, "Doubling Season");
        let ring = t.battlefield(P0, "Sol Ring");
        let tube = t.battlefield(P0, "Jefferies Tube");
        add_mana(&mut t, P0, ManaType::C, 2);
        fn choosing(d: &Decision, name: &str) -> Option<Answer> {
            let Decision::ChooseReplacement { options } = d else {
                return None;
            };
            let found = options.iter().position(|o| o.contains(name));
            assert!(found.is_some(), "{options:?}");
            found.map(Answer::Index)
        }
        match first {
            "Annex" => respond(&mut t, P0, |_, d| choosing(d, "Annex")),
            _ => respond(&mut t, P0, |_, d| choosing(d, "Doubling")),
        }
        // "{2}, {T}: Put two charge counters on target artifact."
        t.activate(P0, tube, 0, &[e(ring)]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(ring, counters::CHARGE), expected, "{first}");
    }
    // Vivid Creek: "This land enters tapped with two charge counters on it."
    for (lattice, expected) in [(false, 2), (true, 3)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Optimization Annex");
        if lattice {
            t.battlefield(P1, "Mycosynth Lattice");
        }
        let creek = t.hand(P0, "Vivid Creek");
        t.play_land(P0, creek).unwrap();
        assert_eq!(t.counters(creek, counters::CHARGE), expected);
    }
}

// --- Permanents of more than one card ------------------------------------------------------

/// The permanent that's Graf Rats and Midnight Scavengers melded.
fn chittering_host(t: &mut TestGame) -> ObjectId {
    let [rats, scavengers] = ["Graf Rats", "Midnight Scavengers"].map(|c| t.exile(P0, c));
    let host = card("Chittering Host");
    let id = mtg_engine::merge::meld(&mut t.g, rats, scavengers, host, P0).expect("a meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    id
}

/// "Return those cards": each card the exiled permanents were (713.8, 731.3), and no token. An
/// Aura comes back attached to what the player putting it there chooses (303.4f), and a card
/// that belongs to someone else under its owner's control.
#[test]
fn temporal_tribulation_and_what_the_permanents_were() {
    cr!("713.8", "731.3", "303.4f", "111.7", "603.7c");
    let gemrazer = |t: &mut TestGame, id, on_top| {
        mutate_onto(t, P0, "Gemrazer", "GGG", id, on_top);
    };
    for case in ["merged", "token on top", "melded", "Aura", "borrowed"] {
        let mut t = TestGame::new(2);
        let ring = t.battlefield(P0, "Sol Ring");
        let wurm = t.battlefield(P1, "Craw Wurm");
        let (id, back): (ObjectId, &[&str]) = match case {
            "merged" => {
                let bears = t.battlefield(P0, "Grizzly Bears");
                gemrazer(&mut t, bears, true);
                (bears, &["Gemrazer", "Grizzly Bears"])
            }
            "token on top" => {
                let bears = t.battlefield(P1, "Grizzly Bears");
                let token = token_copy(&mut t, P0, bears)[0];
                gemrazer(&mut t, token, false);
                (token, &["Gemrazer"])
            }
            "melded" => (
                chittering_host(&mut t),
                &["Graf Rats", "Midnight Scavengers"],
            ),
            "Aura" => {
                let bears = t.battlefield(P1, "Grizzly Bears");
                (attach_new(&mut t, P0, "Pacifism", e(bears)), &["Pacifism"])
            }
            _ => {
                let bears = t.battlefield(P1, "Grizzly Bears");
                give_control(&mut t, bears, P0);
                (bears, &["Grizzly Bears"])
            }
        };
        let owner = t.obj(id).owner;
        t.set_step(P0, Step::PrecombatMain);
        lands_for_cost(&mut t, P0, "Temporal Tribulation");
        let spell = t.hand(P0, "Temporal Tribulation");
        t.cast(P0, spell).targets(&[e(id), e(ring)]).go();
        t.resolve_all();
        assert!(!t.on_battlefield(id) && !t.on_battlefield(ring), "{case}");
        if case == "Aura" {
            t.answer_choose(P0, &[e(wurm)]);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert!(t.on_battlefield(ring), "{case}");
        for name in back {
            let found = t.named_on_battlefield(name);
            let mine = |x: &&ObjectId| t.obj(**x).controller == owner && !t.obj(**x).is_token();
            assert_eq!(found.iter().filter(mine).count(), 1, "{case}: {name}");
        }
        assert!(tokens(&t, P0).is_empty(), "{case}");
        if case == "Aura" {
            assert_eq!(attached_to(&t, id), Some(e(wurm)));
        }
    }
}

/// "Draw a card for each nontoken permanent you control that entered this turn." A melded
/// permanent is one. A creature that something merged with hasn't entered again (731.2b), and is
/// a token only if the topmost component is (731.2d). A copy of a permanent spell is a token
/// (111.13).
#[test]
fn spock_and_permanents_of_more_than_one_card() {
    cr!("731.2b", "731.2d", "111.13", "713.1a");
    for (case, drawn) in [
        ("melded", 1),
        ("merged, here before", 0),
        ("merged, entered", 1),
        ("token under", 1),
        ("token on top", 0),
        ("copy of a spell", 1),
    ] {
        let mut t = TestGame::new(2);
        let spock = t.battlefield(P0, "Spock, Voice of Reason");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Forest", 2);
        t.lands(P0, "Island", 1);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        match case {
            "melded" => {
                chittering_host(&mut t);
            }
            "merged, here before" => mutate_onto(&mut t, P0, "Gemrazer", "GGG", bears, true),
            "merged, entered" => {
                let new = enter(&mut t, P0, "Grizzly Bears");
                mutate_onto(&mut t, P0, "Gemrazer", "GGG", new, true);
            }
            "copy of a spell" => {
                let memnite = t.hand(P0, "Memnite");
                let spell = t.cast(P0, memnite).go();
                let major = t.hand(P0, "Double Major");
                t.cast(P0, major).target(spell).go();
                t.resolve_all();
                assert_eq!(t.named_on_battlefield("Memnite").len(), 2);
            }
            _ => {
                let token = token_copy(&mut t, P0, bears)[0];
                mutate_onto(&mut t, P0, "Gemrazer", "GGG", token, case == "token under");
            }
        }
        add_mana(&mut t, P0, ManaType::C, 2);
        t.activate(P0, spock, 0, &[]).unwrap();
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, drawn, "{case}");
    }
}

// --- Merciful Mandate ------------------------------------------------------------------------

/// "Untap all creatures you control. If it's a combat phase, you may end the combat phase."
/// (Everything on the stack is exiled, this spell included.)
const MANDATE: &str = "Merciful Mandate";

/// Both players pass, so that the top object of the stack resolves, and the game goes on until
/// a player has priority again.
fn both_pass(t: &mut TestGame) {
    t.g.turn.passes = 0;
    t.g.turn.priority = Some(P0);
    t.g.pass_priority(P0);
    t.g.pass_priority(P1);
    assert!(t.g.run_until(100, |g| g.turn.stage == Stage::Priority));
}

/// A commander spell exiled as the phase ends can go to the command zone as state-based actions
/// are checked (725.2c, 903.9a). A copy of the Mandate exiles the original with everything else;
/// the copy ceases to exist.
#[test]
fn merciful_mandate_exiles_a_commander_and_the_mandate_it_copies() {
    cr!("725.2b", "725.2c", "903.9a", "707.10a");
    for to_command in [true, false] {
        let mut t = commander_game_n(2);
        let wurm = ready(&mut t, P0, "Craw Wurm");
        attack_with(&mut t, &[(wurm, FOE)]);
        let venser = t.hand(P1, "Venser, Shaper Savant");
        make_commander(&mut t, venser);
        lands_for_cost(&mut t, P1, "Venser, Shaper Savant");
        let venser = t.cast(P1, venser).go();
        t.lands(P1, "Plains", 2);
        let mandate = t.hand(P1, MANDATE);
        t.cast(P1, mandate).go();
        t.answer_yes(P1, true);
        t.answer_yes(P1, to_command);
        both_pass(&mut t);
        let expected = if to_command {
            Zone::Command
        } else {
            Zone::Exile
        };
        assert_eq!(t.zone(venser), expected);
        assert_eq!(t.zone(mandate), Zone::Exile);
        assert_eq!(t.g.turn.step, Step::PostcombatMain);
    }
    let mut t = TestGame::new(2);
    let wurm = ready(&mut t, P0, "Craw Wurm");
    attack_with(&mut t, &[(wurm, FOE)]);
    t.lands(P1, "Plains", 2);
    let mandate = t.hand(P1, MANDATE);
    let mandate = t.cast(P1, mandate).go();
    let twincast = cast_new(&mut t, P0, "Twincast", &[e(mandate)]);
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    t.answer_yes(P0, true);
    both_pass(&mut t);
    assert_eq!((t.stack_len(), t.g.turn.step), (0, Step::PostcombatMain));
    assert_eq!(t.zone(mandate), Zone::Exile);
    assert!(matches!(t.zone(twincast), Zone::Graveyard(_)));
    assert_eq!(t.g.exile.len(), 1);
    // The copy is P0's: P0's creature untapped.
    assert!(!t.obj_now(wurm).tapped);
}

// --- Two-Headed Giant --------------------------------------------------------------------------

/// P0 and P1 are a team, against P2 and P3. Each player is attacked, dealt damage and counted on
/// their own (810.9, 508.6); a team attacks together (805.10a).
#[test]
fn two_headed_giant() {
    cr!("810.9", "805.10a", "508.5", "508.6", "603.2c");
    let game = || TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    let (p2, p3) = (PlayerId(2), PlayerId(3));
    let at = Entity::Player;
    // "Whenever one or more Officers you control deal combat damage to a player, you draw a card
    // and create a 1/1 red Officer creature token.": for each player dealt damage, and not for
    // the teammate's Officers.
    let mut t = game();
    let janeway = ready(&mut t, P0, "Captain Janeway, Endgame");
    let sisko = ready(&mut t, P0, "Benjamin Sisko, Besieged");
    let theirs = ready(&mut t, P1, "Benjamin Sisko, Besieged");
    attack_with(
        &mut t,
        &[(janeway, at(p2)), (sisko, at(p3)), (theirs, at(p2))],
    );
    block_and_finish(&mut t, p2, &[]);
    t.resolve_all();
    assert_eq!((tokens(&t, P0).len(), t.hand_size(P0)), (2, 2));
    assert_eq!(tokens(&t, P1).len(), 0);
    // Right of Vengeance, P2's: "whenever a creature deals combat damage to you".
    for (to, triggers) in [(p2, true), (p3, false)] {
        let mut t = game();
        t.set_step(P0, Step::BeginningOfCombat);
        cast_new(&mut t, p2, "Right of Vengeance", &[]);
        t.resolve_all();
        let giant = ready(&mut t, P0, "Hill Giant");
        attack_with(&mut t, &[(giant, at(to))]);
        block_and_finish(&mut t, p2, &[]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(giant), !triggers);
        assert_eq!(tokens(&t, p2).len(), usize::from(triggers));
    }
    // Giant Space Amoeba: "target creature defending player controls" is one of the player it
    // attacks.
    for of in [p2, p3] {
        let mut t = game();
        let amoeba = ready(&mut t, P0, "Giant Space Amoeba");
        t.battlefield(of, "Hill Giant");
        attack_with(&mut t, &[(amoeba, at(p2))]);
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), usize::from(of == p2));
    }
    // Worf: "the number of opponents you attacked this turn", not those a teammate attacked.
    for (second, exiled) in [
        (Some((P0, p3)), 2),
        (Some((P0, p2)), 1),
        (Some((P1, p3)), 1),
    ] {
        let mut t = game();
        let worf = ready(&mut t, P0, "Worf, Defiant Commander");
        let mut attacks = vec![(worf, at(p2))];
        if let Some((p, to)) = second {
            attacks.push((ready(&mut t, p, "Grizzly Bears"), at(to)));
        }
        let library = t.library_size(P0);
        attack_with(&mut t, &attacks);
        t.resolve_all();
        assert_eq!(library - t.library_size(P0), exiled, "{second:?}");
    }
    // Collective Override: "for each attacking creature", of both attacking players.
    let mut t = game();
    let bears = [P0, P1].map(|p| ready(&mut t, p, "Grizzly Bears"));
    attack_with(&mut t, &[(bears[0], at(p2)), (bears[1], at(p3))]);
    t.answer(p2, DecisionKind::Modes, Answer::Indices(vec![0]));
    cast_and_resolve(&mut t, p2, "Collective Override", &[]);
    assert_eq!(with_subtype(&t, p2, "Borg").len(), 2);
}
