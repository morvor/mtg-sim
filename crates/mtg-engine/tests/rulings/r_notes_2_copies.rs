//! Release-note item rulings-notes-2 (Marvel Super Heroes) — copies (CR 707): the tokens of
//! Multiversal Incursion, Ultron and populate, and permanents that become a copy (Secret
//! Invasion, Shuri, Taskmaster).

use crate::r_notes_2_common::abilities_of;
use crate::r_notes_2_common::*;
use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_p021_common::{assert_printed, dress, dressed_giant, legendary, red};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s04_common::{add_mana, crew, is_creature};
use crate::r_s05_common::{colors, enter, move_to};
use crate::r_s06_common::{attach_new, attached_to, has_kw};
use crate::r_s08_common::mana_value;
use crate::r_s17_common::enter_transformed;
use crate::r_s24_common::{choose_creature_type, tapped};
use crate::r_s25_common::{cast_new, name_now};
use crate::r_s26_common::{fresh, new_tokens};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn color(c: Color) -> ColorSet {
    ColorSet::single(c)
}

/// The object has the copiable values `name`, `colors` and `pt` give, whatever is attached
/// to it.
fn is_now(t: &TestGame, id: ObjectId, name: &str, cs: ColorSet, pt: (i32, i32)) {
    assert_eq!(name_now(t, id), name, "{}", t.dump_log());
    assert_eq!(colors(t, id), cs, "{name}");
    assert_eq!(t.pt(id), pt, "{name}");
}

/// `p`'s Clone, which entered as a copy of `of`.
fn clone_of(t: &mut TestGame, p: PlayerId, of: ObjectId) -> ObjectId {
    t.answer_yes(p, true);
    t.answer_choose(p, &[e(of)]);
    let c = enter(t, p, "Clone");
    assert_eq!(name_now(t, c), name_now(t, of));
    c
}

/// A token `p` controls that's a copy of a Hill Giant "except it's a 1/1 green Frog"
/// (Croaking Counterpart); the Giant is gone.
fn frog(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let giant = t.battlefield(p, "Hill Giant");
    let before = t.g.battlefield.clone();
    let active = t.g.turn.active;
    t.set_step(p, Step::PrecombatMain);
    cast_resolve(t, p, "Croaking Counterpart", &[e(giant)]);
    t.set_step(active, Step::PrecombatMain);
    destroy(t, giant);
    new_tokens(t, p, &before)[0]
}

// ---------------------------------------------------------------------------------------
// Multiversal Incursion: "For each nontoken creature you control, create a token that's a
// copy of that creature, except it isn't legendary."
// ---------------------------------------------------------------------------------------

/// P0 casts Multiversal Incursion; returns the tokens, with their abilities on the stack.
fn incursion(t: &mut TestGame) -> Vec<ObjectId> {
    supported("Multiversal Incursion");
    let before = t.g.battlefield.clone();
    cast_new(t, P0, "Multiversal Incursion", &[]);
    t.resolve();
    new_tokens(t, P0, &before)
}

#[test]
fn multiversal_incursion_copies_only_what_was_printed() {
    cr!("707.2", "707.9b", "702.122a");
    release_note!("Multiversal Incursion", "857984a5");
    let mut t = TestGame::new(2);
    dressed_giant(&mut t, P0);
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let foreign = t.battlefield(P1, "Grizzly Bears");
    clone_of(&mut t, P0, foreign);
    let elves = t.battlefield(P0, "Llanowar Elves");
    let copter = t.battlefield(P0, "Smuggler's Copter");
    let idle = t.battlefield(P0, "Smuggler's Copter");
    assert!(crew(&mut t, P0, copter, &[elves]));
    t.resolve_all();
    assert!(is_creature(&t, copter) && !is_creature(&t, idle));
    crate::r_s02_common::create_token(&mut t, P0, "Soldier");
    let made = incursion(&mut t);
    // One for each nontoken creature: the Giant, the dog, the Clone, the Elves and the crewed
    // Vehicle; not the token, the other Vehicle or P1's creature.
    let mut names: Vec<String> = made.iter().map(|m| name_now(&t, *m)).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Grizzly Bears",
            "Hill Giant",
            "Isamaru, Hound of Konda",
            "Llanowar Elves",
            "Smuggler's Copter"
        ]
    );
    let of = |n: &str| *made.iter().find(|m| name_now(&t, **m) == n).unwrap();
    assert_printed(
        &t,
        of("Hill Giant"),
        "Hill Giant",
        red(),
        Some((3, 3)),
        true,
    );
    assert_printed(
        &t,
        of("Grizzly Bears"),
        "Grizzly Bears",
        color(Color::Green),
        Some((2, 2)),
        true,
    );
    assert!(!legendary(&t, of("Isamaru, Hound of Konda")) && legendary(&t, dog));
    // Not crewed: an artifact, not a creature.
    let new_copter = of("Smuggler's Copter");
    assert!(!is_creature(&t, new_copter) && fresh(&t, new_copter));
    // The "legend rule" has nothing to do.
    t.settle();
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda").len(), 2);
}

#[test]
fn multiversal_incursions_tokens_enter_as_the_creatures_would() {
    cr!("603.6a", "614.1c", "614.12", "707.5");
    release_note!("Multiversal Incursion", "73be18dd");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Elvish Visionary");
    t.battlefield(P0, "Graft Surgeon");
    let old = t.battlefield(P0, "Adaptive Automaton");
    choose_creature_type(&mut t, P0, "Elf");
    let hand = t.hand_size(P0);
    let made = incursion(&mut t);
    assert_eq!(made.len(), 3);
    let of = |n: &str| *made.iter().find(|m| name_now(&t, **m) == n).unwrap();
    let (visionary, surgeon, automaton) = (
        of("Elvish Visionary"),
        of("Graft Surgeon"),
        of("Adaptive Automaton"),
    );
    assert_eq!(abilities_of(&t, visionary).len(), 1);
    assert_eq!(plus1(&t, surgeon), 1);
    assert_eq!(t.pt(surgeon), (3, 3));
    assert!(t.obj(automaton).chars.has_subtype("Elf"));
    assert!(!t.obj(old).chars.has_subtype("Elf"));
    // +1/+1 from the token Automaton.
    assert_eq!(t.pt(visionary), (2, 2));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
}

// ---------------------------------------------------------------------------------------
// Secret Invasion: "exile up to one target creature other than enchanted creature until this
// Aura leaves the battlefield. Enchanted creature becomes a copy of that creature until this
// Aura leaves the battlefield."
// ---------------------------------------------------------------------------------------

/// P0 casts Secret Invasion on `on`; its ability is on the stack, targeting `victim`.
fn invade(t: &mut TestGame, on: ObjectId, victim: Option<ObjectId>) -> ObjectId {
    supported("Secret Invasion");
    let aura = cast_new(t, P0, "Secret Invasion", &[e(on)]);
    let v: Vec<Entity> = victim.into_iter().map(e).collect();
    t.answer_targets(P0, &v);
    t.resolve();
    let aura = t.g.current(aura);
    assert_eq!(attached_to(t, aura), Some(e(on)));
    assert_eq!(abilities_of(t, aura).len(), 1);
    aura
}

#[test]
fn secret_invasion_gone_first_does_nothing() {
    cr!("611.2b", "610.3b", "603.6a");
    release_note!("Secret Invasion", "b31aa0e8");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = invade(&mut t, bears, Some(giant));
    destroy(&mut t, aura);
    t.resolve_all();
    assert!(t.is_live(giant) && t.on_battlefield(giant));
    is_now(&t, bears, "Grizzly Bears", color(Color::Green), (2, 2));

    // The same if the enchanted creature leaves, which takes the Aura with it.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    invade(&mut t, bears, Some(giant));
    destroy(&mut t, bears);
    t.resolve_all();
    assert!(t.is_live(giant) && t.on_battlefield(giant));

    // Gone later: the creature comes back and the copy effect ends.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = invade(&mut t, bears, Some(giant));
    t.resolve_all();
    assert_eq!(t.zone(giant), Zone::Exile);
    is_now(&t, bears, "Hill Giant", red(), (3, 3));
    destroy(&mut t, aura);
    t.resolve_all();
    assert!(t.on_battlefield(giant) && !t.is_live(giant));
    assert_eq!(t.obj_now(giant).controller, P1);
    is_now(&t, bears, "Grizzly Bears", color(Color::Green), (2, 2));

    // No target, or a target that's gone: the enchanted creature stays what it is.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        invade(&mut t, bears, gone.then_some(giant));
        if gone {
            move_to(&mut t, giant, Zone::Hand(P1));
        }
        t.resolve_all();
        is_now(&t, bears, "Grizzly Bears", color(Color::Green), (2, 2));
        assert_eq!(t.on_battlefield(giant), !gone);
    }
}

#[test]
fn secret_invasions_creature_is_what_the_exiled_creature_was_as_printed() {
    cr!("707.2", "111.3", "608.2h", "712.6d");
    release_note!("Secret Invasion", "dc818cc2");
    release_note!("Secret Invasion", "ef3e1873");
    release_note!("Secret Invasion", "8530d05e");
    supported("Delver of Secrets // Insectile Aberration");
    type Make = fn(&mut TestGame) -> ObjectId;
    let cases: [(Make, &str, ColorSet, (i32, i32)); 6] = [
        // Tapped, with counters, Equipment and +3/+3, green and blue.
        (|t| dressed_giant(t, P1), "Hill Giant", red(), (3, 3)),
        // Tokens, which cease to exist in exile: what the effect that made them said.
        (
            |t| {
                cast_resolve(t, P1, "Raise the Alarm", &[]);
                let s = tokens(t, P1)[0];
                dress(t, P1, s);
                s
            },
            "Soldier Token",
            color(Color::White),
            (1, 1),
        ),
        (|t| frog(t, P1), "Hill Giant", color(Color::Green), (1, 1)),
        // A Clone, a copy of something else until it's exiled.
        (
            |t| {
                let giant = t.battlefield(P0, "Hill Giant");
                clone_of(t, P1, giant)
            },
            "Hill Giant",
            red(),
            (3, 3),
        ),
        // A double-faced permanent with its back face up, which is exiled with its front
        // face up.
        (
            |t| enter_transformed(t, P1, "Delver of Secrets // Insectile Aberration"),
            "Insectile Aberration",
            color(Color::Blue),
            (3, 2),
        ),
        // A land creature.
        (
            |t| {
                let f = t.battlefield(P1, "Dryad Arbor");
                dress(t, P1, f);
                f
            },
            "Dryad Arbor",
            color(Color::Green),
            (1, 1),
        ),
    ];
    for (make, name, cs, pt) in cases {
        let mut t = TestGame::new(2);
        let knight = t.battlefield(P0, "Silver Knight");
        t.g.objects[knight.0 as usize]
            .counters
            .insert("+1/+1".into(), 1);
        t.g.recompute();
        let victim = make(&mut t);
        invade(&mut t, knight, Some(victim));
        t.resolve_all();
        assert!(!t.is_live(victim), "{name}");
        // Its own counter is still there.
        is_now(&t, knight, name, cs, (pt.0 + 1, pt.1 + 1));
        assert!(t.is_live(knight) && !tapped(&t, knight));
        assert_eq!(plus1(&t, knight), 1);
        assert!(!has_kw(&t, knight, KeywordKind::FirstStrike));
        assert_eq!(
            has_kw(&t, knight, KeywordKind::Flying),
            name == "Insectile Aberration"
        );
        // Ward {2} comes from the Aura.
        assert!(has_kw(&t, knight, KeywordKind::Ward), "{name}");
    }
}

#[test]
fn becoming_a_copy_isnt_entering_or_leaving() {
    cr!("603.6a", "603.6c", "707.4");
    release_note!("Secret Invasion", "6d023ef1");
    // A Thragtusk ("enters ... gain 5 life", "leaves ... create a 3/3") becomes an Elvish
    // Visionary ("enters ... draw a card"), and the other way around.
    for (mine, theirs) in [
        ("Thragtusk", "Elvish Visionary"),
        ("Elvish Visionary", "Thragtusk"),
    ] {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, mine);
        let v = t.battlefield(P1, theirs);
        let aura = invade(&mut t, c, Some(v));
        t.resolve_all();
        assert_eq!(name_now(&t, c), theirs);
        assert!(t.is_live(c));
        assert_eq!((t.life(P0), t.library_size(P0)), (20, 30), "{mine}");
        assert!(tokens(&t, P0).is_empty());
        // The exiled creature did leave.
        assert_eq!(tokens(&t, P1).len(), usize::from(theirs == "Thragtusk"));
        // Nor is becoming itself again.
        destroy(&mut t, aura);
        t.resolve_all();
        assert_eq!(name_now(&t, c), mine);
        assert_eq!((t.life(P0), t.library_size(P0)), (20, 30), "{mine}");
        assert!(tokens(&t, P0).is_empty());
    }

    release_note!("Shuri, Wakandan Inventor", "c9889bb5");
    // Ichor Wellspring: "enters or is put into a graveyard from the battlefield, draw".
    for (first, second) in [
        ("Ichor Wellspring", "Darksteel Ingot"),
        ("Darksteel Ingot", "Ichor Wellspring"),
    ] {
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, first);
        let b = t.battlefield(P0, second);
        shuri(&mut t, a, b);
        t.resolve_all();
        assert_eq!(name_now(&t, a), second);
        assert!(t.is_live(a));
        assert_eq!(t.library_size(P0), 30);
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        assert_eq!(name_now(&t, a), first);
        assert_eq!(t.library_size(P0), 30);
    }

    release_note!("Taskmaster, Mercenary Mimic", "22004072");
    for in_graveyard in [false, true] {
        let mut t = TestGame::new(2);
        let v = if in_graveyard {
            t.graveyard(P1, "Thragtusk")
        } else {
            t.battlefield(P1, "Thragtusk")
        };
        let task = mimic(&mut t, v);
        assert_eq!(t.pt(task), (5, 3));
        assert!(t.is_live(task));
        assert_eq!(t.life(P0), 20);
        // Until P0's next turn, when he stops being a copy without leaving.
        t.advance_to(P1, Step::End);
        assert_eq!(t.pt(task), (5, 3));
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.pt(task), (3, 5));
        assert!(tokens(&t, P0).is_empty());
        assert_eq!(t.life(P0), 20);
    }
}

// ---------------------------------------------------------------------------------------
// Shuri: "Target artifact you control becomes a copy of a second target artifact you
// control until end of turn, except it isn't legendary."
// ---------------------------------------------------------------------------------------

/// P0 activates a Shuri's ability on the two artifacts; it's on the stack.
fn shuri(t: &mut TestGame, first: ObjectId, second: ObjectId) -> ObjectId {
    supported("Shuri, Wakandan Inventor");
    let shuri = t.battlefield(P0, "Shuri, Wakandan Inventor");
    add_mana(t, P0, ManaType::C, 1);
    t.activate(P0, shuri, 0, &[e(first), e(second)]).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    shuri
}

#[test]
fn shuris_artifact_copies_what_was_printed_on_the_second() {
    cr!("707.2", "707.9b", "111.3");
    release_note!("Shuri, Wakandan Inventor", "05d386ae");
    release_note!("Shuri, Wakandan Inventor", "f36951f7");
    release_note!("Shuri, Wakandan Inventor", "7cb61b10");
    type Make = fn(&mut TestGame) -> ObjectId;
    // (the second artifact, what the first becomes, its power and toughness)
    let cases: [(Make, &str, Option<(i32, i32)>, ColorSet); 6] = [
        // A legendary artifact creature, tapped, with counters and an Equipment, green and
        // blue.
        (
            |t| {
                let v = t.battlefield(P0, "Ultron, Artificial Malevolence");
                dress(t, P0, v);
                v
            },
            "Ultron, Artificial Malevolence",
            Some((2, 4)),
            ColorSet::NONE,
        ),
        // A crewed legendary Vehicle: an artifact that isn't a creature.
        (
            |t| {
                let v = t.battlefield(P0, "Heart of Kiran");
                let g = t.battlefield(P0, "Hill Giant");
                assert!(crew(t, P0, v, &[g]));
                t.resolve_all();
                assert!(is_creature(t, v));
                v
            },
            "Heart of Kiran",
            None,
            ColorSet::NONE,
        ),
        // Tokens.
        (
            |t| crate::r_s02_common::create_token(t, P0, "Treasure"),
            "Treasure Token",
            None,
            ColorSet::NONE,
        ),
        (
            |t| {
                // Ultron's token, which became a 2/2 creature after it entered: the effect
                // that made it said only "a copy".
                let ultron = t.battlefield(P0, "Ultron, Artificial Malevolence");
                let made = ultron_copies(t, "Darksteel Ingot");
                move_to(t, ultron, Zone::Hand(P0));
                assert_eq!(t.pt(made), (2, 2));
                made
            },
            "Darksteel Ingot",
            None,
            ColorSet::NONE,
        ),
        // A copy of something else.
        (
            |t| {
                let v = t.battlefield(P1, "Ornithopter");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[e(v)]);
                let m = enter(t, P0, "Phyrexian Metamorph");
                assert_eq!(name_now(t, m), "Ornithopter");
                m
            },
            "Ornithopter",
            Some((0, 2)),
            ColorSet::NONE,
        ),
        // An artifact only because of a noncopy effect: the first is just a Hill Giant.
        (
            |t| {
                let g = t.battlefield(P0, "Hill Giant");
                crate::r_p021_common::modify(
                    t,
                    g,
                    vec![mtg_engine::ability::Modification::AddTypes(vec![
                        CardType::Artifact,
                    ])],
                );
                g
            },
            "Hill Giant",
            Some((3, 3)),
            red(),
        ),
    ];
    for (make, name, pt, cs) in cases {
        let mut t = TestGame::new(2);
        let wellspring = t.battlefield(P0, "Darksteel Citadel");
        let second = make(&mut t);
        let second_legendary = legendary(&t, second);
        shuri(&mut t, wellspring, second);
        t.resolve_all();
        assert_printed(&t, wellspring, name, cs, pt, true);
        assert_eq!(is_creature(&t, wellspring), pt.is_some(), "{name}");
        assert!(!legendary(&t, wellspring));
        assert_eq!(legendary(&t, second), second_legendary);
        assert!(!t.obj(wellspring).is(CardType::Land));
        assert_eq!(
            t.obj(wellspring).is(CardType::Artifact),
            name != "Hill Giant"
        );
        // Both are still there: no "legend rule".
        assert!(t.on_battlefield(second));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(name_now(&t, wellspring), "Darksteel Citadel");
    }
}

#[test]
fn shuris_ability_needs_both_artifacts() {
    cr!("608.2b");
    release_note!("Shuri, Wakandan Inventor", "8b78f229");
    // Which targets have become illegal: under another player's control, or gone.
    for (a_lost, b_lost) in [(true, false), (false, true), (true, true)] {
        for by_control in [false, true] {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Darksteel Ingot");
            let b = t.battlefield(P0, "Ornithopter");
            shuri(&mut t, a, b);
            for (lost, c) in [(a_lost, a), (b_lost, b)] {
                if lost && by_control {
                    crate::r_s06_common::give_control(&mut t, c, P1);
                } else if lost {
                    move_to(&mut t, c, Zone::Hand(P0));
                }
            }
            t.resolve_all();
            assert_eq!(name_now(&t, a), "Darksteel Ingot");
            assert_eq!(name_now(&t, b), "Ornithopter");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Taskmaster: "until your next turn, Taskmaster becomes a copy of up to one target creature
// on the battlefield or creature card in a graveyard, except his name is Taskmaster,
// Mercenary Mimic and he's a legendary Human Mercenary Villain creature."
// ---------------------------------------------------------------------------------------

const TASKMASTER: &str = "Taskmaster, Mercenary Mimic";

/// P0's Taskmaster, with his ability on the stack in P0's first main phase, targeting `of`.
fn mimic_pending(t: &mut TestGame, of: ObjectId) -> ObjectId {
    supported(TASKMASTER);
    let task = t.battlefield(P0, TASKMASTER);
    t.set_step(P0, Step::Draw);
    t.answer_targets(P0, &[e(of)]);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(abilities_of(t, task).len(), 1);
    task
}

/// The same, and his ability has resolved.
fn mimic(t: &mut TestGame, of: ObjectId) -> ObjectId {
    let task = mimic_pending(t, of);
    t.resolve_all();
    task
}

#[test]
fn taskmaster_copies_what_was_printed_with_his_exceptions() {
    cr!("707.2", "707.9b", "111.3", "400.7", "202.3b");
    release_note!("Taskmaster, Mercenary Mimic", "9bdc4b5f");
    release_note!("Taskmaster, Mercenary Mimic", "1c782dc0");
    release_note!("Taskmaster, Mercenary Mimic", "da0d3ebe");
    type Make = fn(&mut TestGame) -> ObjectId;
    // (what he copies, his colors, power and toughness, mana value, flying)
    let cases: [(Make, ColorSet, (i32, i32), u32, bool); 7] = [
        (|t| dressed_giant(t, P1), red(), (3, 3), 4, false),
        (
            |t| {
                cast_resolve(t, P1, "Raise the Alarm", &[]);
                let s = tokens(t, P1)[0];
                dress(t, P1, s);
                s
            },
            color(Color::White),
            (1, 1),
            0,
            false,
        ),
        (|t| frog(t, P1), color(Color::Green), (1, 1), 4, false),
        (
            |t| {
                let air = t.battlefield(P1, "Air Elemental");
                clone_of(t, P1, air)
            },
            color(Color::Blue),
            (4, 4),
            5,
            true,
        ),
        // A card in a graveyard: a creature that died with counters, an Equipment and more.
        (
            |t| {
                let g = dressed_giant(t, P1);
                destroy(t, g);
                t.g.current(g)
            },
            red(),
            (3, 3),
            4,
            false,
        ),
        // A double-faced card that died with its back face up: its front face.
        (
            |t| {
                let d = enter_transformed(t, P1, "Delver of Secrets // Insectile Aberration");
                assert_eq!(t.pt(d), (3, 2));
                destroy(t, d);
                t.g.current(d)
            },
            color(Color::Blue),
            (1, 1),
            1,
            false,
        ),
        // On the battlefield: the face that's up; a copy of a back face has mana value 0.
        (
            |t| enter_transformed(t, P1, "Delver of Secrets // Insectile Aberration"),
            color(Color::Blue),
            (3, 2),
            0,
            true,
        ),
    ];
    for (i, (make, cs, pt, mv, flying)) in cases.into_iter().enumerate() {
        let mut t = TestGame::new(2);
        let of = make(&mut t);
        let task = mimic(&mut t, of);
        assert_printed(&t, task, TASKMASTER, cs, Some(pt), true);
        assert_eq!(has_kw(&t, task, KeywordKind::Flying), flying, "case {i}");
        assert!(legendary(&t, task));
        let mut types: Vec<String> = t
            .obj(task)
            .chars
            .subtypes
            .iter()
            .map(|s| s.to_string())
            .collect();
        types.sort();
        assert_eq!(types, ["Human", "Mercenary", "Villain"], "case {i}");
        assert_eq!(mana_value(&t, task), mv as i64, "case {i}");
    }
}

#[test]
fn a_clone_card_in_a_graveyard_is_only_a_clone() {
    cr!("707.2", "400.7", "704.5f");
    release_note!("Taskmaster, Mercenary Mimic", "9bdc4b5f");
    // The Clone died as a Hill Giant. The card in the graveyard is a 0/0 Shapeshifter, and
    // so is Taskmaster, who isn't entering and copies nothing in turn.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let clone = clone_of(&mut t, P1, giant);
    destroy(&mut t, clone);
    let card = t.g.current(clone);
    let task = mimic(&mut t, card);
    assert!(!t.on_battlefield(task), "{}", t.dump_log());
    assert!(t.in_graveyard(P0, TASKMASTER));
}

#[test]
fn taskmaster_stays_himself_without_a_legal_target() {
    cr!("608.2b", "115.6");
    release_note!("Taskmaster, Mercenary Mimic", "2911f2b5");
    let himself = color(Color::Blue).union(color(Color::Black));
    for in_graveyard in [false, true] {
        let mut t = TestGame::new(2);
        let v = if in_graveyard {
            t.graveyard(P1, "Hill Giant")
        } else {
            t.battlefield(P1, "Hill Giant")
        };
        let task = mimic_pending(&mut t, v);
        move_to(
            &mut t,
            v,
            if in_graveyard {
                Zone::Exile
            } else {
                Zone::Graveyard(P1)
            },
        );
        t.resolve_all();
        is_now(&t, task, TASKMASTER, himself, (3, 5));
    }
    // With no target chosen ("up to one"), his ability isn't targeted: it resolves, and there is
    // nothing for him to copy.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Hill Giant");
    let task = t.battlefield(P0, TASKMASTER);
    t.set_step(P0, Step::Draw);
    t.answer_targets(P0, &[]);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    let ability = abilities_of(&t, task)[0];
    assert!(crate::r_s25_common::targets_of(&t, ability).is_empty());
    t.resolve_all();
    is_now(&t, task, TASKMASTER, himself, (3, 5));
}

// ---------------------------------------------------------------------------------------
// Ultron: "Whenever another nontoken artifact you control enters, you may pay {2}. If you
// do, create a token that's a copy of it. If the token isn't a creature, it becomes a 2/2
// Robot Villain creature in addition to its other types."
// ---------------------------------------------------------------------------------------

/// `card` enters under P0's control and P0 pays {2}; the ability resolves. Returns the
/// token (whose abilities may be on the stack).
fn ultron_copies(t: &mut TestGame, card: &str) -> ObjectId {
    let before = t.g.battlefield.clone();
    enter(t, P0, card);
    pay_for_ultron(t, &before)
}

fn pay_for_ultron(t: &mut TestGame, before: &[ObjectId]) -> ObjectId {
    add_mana(t, P0, ManaType::C, 2);
    t.answer_yes(P0, true);
    while new_tokens(t, P0, before).is_empty() {
        assert!(t.stack_len() > 0, "{}", t.dump_log());
        t.resolve();
    }
    new_tokens(t, P0, before)[0]
}

fn ultron_game() -> TestGame {
    supported("Ultron, Artificial Malevolence");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ultron, Artificial Malevolence");
    t
}

#[test]
fn ultrons_token_copies_what_was_printed_on_the_artifact() {
    cr!("707.2", "608.2c", "702.122a", "301.5b", "110.5b");
    release_note!("Ultron, Artificial Malevolence", "255cc51f");
    // The artifact is dressed up before the ability resolves: tapped, two +1/+1 counters,
    // an Equipment, and other colors.
    for (card, pt) in [("Ornithopter", (0, 2)), ("Darksteel Ingot", (2, 2))] {
        let mut t = ultron_game();
        let before = t.g.battlefield.clone();
        let original = enter(&mut t, P0, card);
        if card == "Ornithopter" {
            dress(&mut t, P0, original);
        } else {
            t.g.tap(original);
            crate::r_s29_common::put_counters(&mut t, original, "charge", 2);
        }
        let token = pay_for_ultron(&mut t, &before);
        assert_printed(&t, token, card, ColorSet::NONE, Some(pt), true);
        // A creature already: not a Robot Villain.
        assert_eq!(
            t.obj(token).chars.has_subtype("Villain"),
            card == "Darksteel Ingot"
        );
    }
    // A Vehicle that has been crewed: the token isn't, so it becomes a 2/2 creature, for
    // good.
    let mut t = ultron_game();
    let before = t.g.battlefield.clone();
    let original = enter(&mut t, P0, "Smuggler's Copter");
    let giant = t.battlefield(P0, "Hill Giant");
    assert!(crew(&mut t, P0, original, &[giant]));
    t.resolve();
    assert_eq!(t.pt(original), (3, 3));
    let token = pay_for_ultron(&mut t, &before);
    let robot = |t: &TestGame| {
        let o = t.obj(token);
        assert_eq!(t.pt(token), (2, 2));
        assert!(o.is(CardType::Artifact) && o.is(CardType::Creature));
        ["Vehicle", "Robot", "Villain"]
            .iter()
            .all(|s| o.chars.has_subtype(s))
    };
    assert!(robot(&t));
    t.advance_to(P1, Step::PrecombatMain);
    assert!(robot(&t));
    assert!(!is_creature(&t, original));
    // An Equipment attached by then: the token isn't attached.
    let mut t = ultron_game();
    let before = t.g.battlefield.clone();
    let giant = t.battlefield(P0, "Hill Giant");
    let original = enter(&mut t, P0, "Bonesplitter");
    assert!(t.g.attach(original, e(giant)));
    let token = pay_for_ultron(&mut t, &before);
    assert_eq!(attached_to(&t, original), Some(e(giant)));
    assert_eq!(attached_to(&t, token), None);
    assert!(t.obj(token).chars.has_subtype("Equipment") && is_creature(&t, token));
    assert_eq!(t.pt(giant), (5, 3));
}

#[test]
fn ultrons_token_of_a_copy_is_what_was_copied() {
    cr!("707.2", "707.3");
    release_note!("Ultron, Artificial Malevolence", "5d2c8fed");
    supported("Sculpting Steel");
    let mut t = ultron_game();
    let ingot = t.battlefield(P1, "Darksteel Ingot");
    let before = t.g.battlefield.clone();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(ingot)]);
    let steel = enter(&mut t, P0, "Sculpting Steel");
    assert_eq!(name_now(&t, steel), "Darksteel Ingot");
    let from = t.asked().len();
    let token = pay_for_ultron(&mut t, &before);
    is_now(&t, token, "Darksteel Ingot", ColorSet::NONE, (2, 2));
    // Not a Sculpting Steel with a choice of its own.
    assert!(crate::r_p154_common::entity_candidates(&t, P0, from).is_empty());
}

#[test]
fn ultrons_token_enters_as_the_artifact_would() {
    cr!("603.6a", "614.1c", "614.12", "707.5");
    release_note!("Ultron, Artificial Malevolence", "6eab78f4");
    // "When this artifact enters, draw a card": for the card, and for the token.
    let mut t = ultron_game();
    ultron_copies(&mut t, "Prophetic Prism");
    t.resolve_all();
    assert_eq!(t.library_size(P0), 28);
    // "As this creature enters, choose a creature type": the token's own choice.
    let mut t = ultron_game();
    choose_creature_type(&mut t, P0, "Elf");
    choose_creature_type(&mut t, P0, "Goblin");
    let token = ultron_copies(&mut t, "Adaptive Automaton");
    assert!(t.obj(token).chars.has_subtype("Goblin"));
    assert!(!t.obj(token).chars.has_subtype("Elf"));
    // Fading 4: "enters with four fade counters on it".
    supported("Tangle Wire");
    let mut t = ultron_game();
    let token = ultron_copies(&mut t, "Tangle Wire");
    assert_eq!(t.counters(token, "fade"), 4);
    assert_eq!(t.pt(token), (2, 2));
}

#[test]
fn ultrons_noncreature_token_becomes_a_creature_after_entering() {
    cr!("603.6a", "608.2c", "614.12");
    release_note!("Ultron, Artificial Malevolence", "25994a9e");
    // Soul Warden: "Whenever another creature enters, you gain 1 life." An effect on how
    // creatures enter doesn't apply to it either; Imposing Sovereign: "Creatures your
    // opponents control enter tapped."
    supported("Soul Warden");
    supported("Imposing Sovereign");
    for (card, creature) in [("Darksteel Ingot", false), ("Ornithopter", true)] {
        let mut t = ultron_game();
        t.battlefield(P0, "Soul Warden");
        t.battlefield(P1, "Imposing Sovereign");
        let token = ultron_copies(&mut t, card);
        t.resolve_all();
        assert!(is_creature(&t, token));
        assert_eq!(t.life(P0), 20 + 2 * i32::from(creature), "{card}");
        assert_eq!(tapped(&t, token), creature, "{card}");
    }
}

// ---------------------------------------------------------------------------------------
// Populate, and the mana value of tokens.
// ---------------------------------------------------------------------------------------

#[test]
fn sundering_growth_creates_a_token_that_enters_as_the_copied_one_would() {
    cr!("701.36a", "707.2", "603.6a", "614.1c", "707.5");
    release_note!("Sundering Growth", "7f4c3d1a");
    release_note!("Sundering Growth", "61ad2bb9");
    supported("Sundering Growth");
    for card in [
        "Elvish Visionary",
        "Graft Surgeon",
        "Adaptive Automaton",
        "Hill Giant",
    ] {
        let mut t = TestGame::new(2);
        // P0's token copies of `card` and a Soldier; P1's token can't be chosen.
        t.battlefield(P0, card);
        if card == "Adaptive Automaton" {
            choose_creature_type(&mut t, P0, "Elf");
        }
        let token = incursion(&mut t)[0];
        t.resolve_all();
        dress(&mut t, P0, token);
        let soldier = crate::r_s02_common::create_token(&mut t, P0, "Soldier");
        let foreign = crate::r_s02_common::create_token(&mut t, P1, "Soldier");
        let relic = t.battlefield(P1, "Darksteel Citadel");
        let before = t.g.battlefield.clone();
        let library = t.library_size(P0);
        let from = t.asked().len();
        t.answer_choose(P0, &[e(token)]);
        cast_new(&mut t, P0, "Sundering Growth", &[e(relic)]);
        if card == "Adaptive Automaton" {
            choose_creature_type(&mut t, P0, "Goblin");
        }
        t.resolve();
        let offered = &crate::r_p154_common::entity_candidates(&t, P0, from)[0];
        assert!(offered.contains(&e(token)) && offered.contains(&e(soldier)));
        assert!(!offered.contains(&e(foreign)));
        let new = new_tokens(&t, P0, &before);
        assert_eq!(new.len(), 1, "{card}");
        assert_eq!(name_now(&t, new[0]), card);
        assert!(!tapped(&t, new[0]) && attached_to(&t, new[0]).is_none());
        assert_eq!(plus1(&t, new[0]), u32::from(card == "Graft Surgeon"));
        assert_eq!(
            t.obj(new[0]).chars.has_subtype("Goblin"),
            card == "Adaptive Automaton",
            "{:?} {}",
            t.offered_since(from),
            t.dump_log()
        );
        t.resolve_all();
        let drawn = library - t.library_size(P0);
        assert_eq!(drawn, usize::from(card == "Elvish Visionary"));
    }
}

#[test]
fn extinction_event_and_the_mana_value_of_tokens() {
    cr!("202.3", "202.3a", "707.2", "111.3");
    release_note!("Extinction Event", "df193941");
    supported("Extinction Event");
    // "Zero is even": a Soldier token's 0. A copy of Hill Giant ({3}{R}) is 4, also as a
    // 1/1 green Frog; a copy of Air Elemental ({3}{U}{U}) is 5.
    for odd in [false, true] {
        let mut t = TestGame::new(2);
        let soldier = crate::r_s02_common::create_token(&mut t, P1, "Soldier");
        let green = frog(&mut t, P1);
        t.battlefield(P0, "Air Elemental");
        let air = incursion(&mut t)[0];
        assert_eq!([soldier, green, air].map(|c| mana_value(&t, c)), [0, 4, 5]);
        choose_parity(&mut t, P0, odd);
        cast_resolve(&mut t, P0, "Extinction Event", &[]);
        for (c, is_odd) in [(soldier, false), (green, false), (air, true)] {
            assert_eq!(t.is_live(c) && t.on_battlefield(c), is_odd != odd, "{odd}");
        }
    }
}

#[test]
fn an_attached_aura_doesnt_follow_the_copy() {
    // Taskmaster copies a creature an Aura is attached to: the Aura stays where it is, and
    // what it does isn't copied.
    cr!("707.2");
    release_note!("Taskmaster, Mercenary Mimic", "9bdc4b5f");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let aura = attach_new(&mut t, P1, "Rancor", bears);
    let task = mimic(&mut t, bears);
    assert_eq!(t.pt(task), (2, 2));
    assert!(!has_kw(&t, task, KeywordKind::Trample));
    assert_eq!(attached_to(&t, aura), Some(e(bears)));
}
