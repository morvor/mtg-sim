//! CR 601.3: an effect's permission to cast "creature spells with power or toughness 1 or less"
//! from a graveyard is judged as the player begins to cast the card, by the card where it is
//! (register `permission-judges-defined-power-on-the-stack`): a Tarmogoyf there counts itself.
//! What CR 601.3a-f has considered is judged as the spell would be: the other set of
//! characteristics it would be cast with, and what effects on spells would make of it. Once the
//! spell is proposed, it must be one the permission allows too (CR 601.2e, 601.6).

use mtg_engine::card::Layout;
use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The ways `p` is offered to cast `card` now.
fn offered(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .collect()
}

/// P0's precombat main phase, with `permanents` and six lands of each basic type.
fn game(permanents: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(P0, land, 6);
    }
    for p in permanents {
        t.battlefield(P0, p);
    }
    t
}

/// Casts `card` normally, checking that it's offered exactly if it can be cast: the spell's
/// power and toughness.
fn cast(t: &mut TestGame, card: ObjectId, what: &str) -> Option<(i32, i32)> {
    let listed = offered(t, P0, card).contains(&CastMethod::Normal);
    let spell = t.cast(P0, card).try_go().ok();
    assert_eq!(listed, spell.is_some(), "{what}: offered and cast");
    assert_eq!(spell.is_none(), t.g.is_live(card), "{what}: the card");
    spell.map(|s| t.pt(s))
}

/// "In Alex's graveyard, Lhurgoyf is a 2/3 creature, so Alex does not have permission to begin
/// casting it." (Rules quiz of The Name of the Rule, Mar 4, 2026, question 19.)
#[test]
fn a_permission_by_power_counts_the_card_among_those_in_the_graveyard() {
    cr!("601.3", "604.3");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Boneyard Wurm",
        "If Boneyard Wurm is in your graveyard, it will count itself."
    );
    for (card, others, spell) in [
        // 1/2 in the graveyard, then 0/1.
        ("Lhurgoyf", vec![], Some((0, 1))),
        ("Lhurgoyf", vec!["Island"], Some((0, 1))),
        // 2/3 in the graveyard: 1/2 on the stack doesn't matter.
        ("Lhurgoyf", vec!["Grizzly Bears"], None),
        ("Boneyard Wurm", vec![], Some((0, 0))),
        ("Boneyard Wurm", vec!["Grizzly Bears"], None),
        ("Tarmogoyf", vec!["Grizzly Bears"], Some((1, 2))),
        ("Tarmogoyf", vec!["Island"], None),
        // "Other creature cards": 1/1 in the graveyard as on the stack, and 2/2.
        ("Boneyard Mycodrax", vec!["Grizzly Bears"], Some((1, 1))),
        (
            "Boneyard Mycodrax",
            vec!["Grizzly Bears", "Hill Giant"],
            None,
        ),
        // "Leonardo gets +1/+0 for each other creature you control." isn't
        // characteristic-defining: 1/3 but on the battlefield (CR 113.6).
        ("Leonardo, Big Brother", vec!["Grizzly Bears"], Some((1, 3))),
        ("Hill Giant", vec![], None),
    ] {
        let what = format!("{card} with {others:?}");
        let mut t = game(&["Leonardo, Sewer Samurai"]);
        let c = t.graveyard(P0, card);
        for o in &others {
            t.graveyard(P0, o);
        }
        assert_eq!(cast(&mut t, c, &what), spell, "{what}");
    }
}

/// Yixlid Jailer: "Cards in graveyards lose all abilities." Tarmogoyf is 0/1 in the graveyard,
/// so Leonardo lets a player begin to cast it, but the spell counts the cards left there: if
/// it's a 2/3, the player is "no longer allowed to cast" it once it's proposed.
#[test]
fn a_spell_too_big_for_the_permission_cant_be_cast_however_small_the_card() {
    cr!("601.2e", "601.6", "604.3");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Yixlid Jailer",
        "For example, Tarmogoyf is a 0/1 creature card in your graveyard while you control Yixlid Jailer."
    );
    for (jailer, others, spell) in [
        (true, vec![], Some((0, 1))),
        (true, vec!["Island"], Some((1, 2))),
        (true, vec!["Island", "Divination"], None),
        (
            true,
            vec!["Island", "Hill Giant", "Lightning Bolt", "Divination"],
            None,
        ),
        // Without the Jailer the card counts itself: 1/2, 2/3.
        (false, vec![], Some((0, 1))),
        (false, vec!["Island"], None),
    ] {
        let mut t = game(&["Leonardo, Sewer Samurai"]);
        if jailer {
            t.battlefield(P0, "Yixlid Jailer");
        }
        let goyf = t.graveyard(P0, "Tarmogoyf");
        for o in &others {
            t.graveyard(P0, o);
        }
        t.g.recompute();
        assert_eq!(t.pt(goyf) == (0, 1), jailer);
        let what = format!("Tarmogoyf with {others:?}, Yixlid Jailer {jailer}");
        assert_eq!(cast(&mut t, goyf, &what), spell, "{what}");
        if let Some((power, toughness)) = spell.filter(|(p, _)| *p > 0) {
            t.resolve_all();
            let goyf = t.named_on_battlefield("Tarmogoyf")[0];
            assert_eq!(t.pt(goyf), (power, toughness));
            assert_eq!(t.counters(goyf, "finality"), 1);
        }
    }
}

/// CR 601.3e: the characteristics of the way it's cast take the place of the card's: a
/// prototyped spell's, a face-down spell's, an Adventure's, a bestowed Aura's.
#[test]
fn another_set_of_characteristics_is_judged_in_place_of_the_cards() {
    cr!("601.3e");
    interp!("permission-judges-defined-power-on-the-stack");
    ruling!(
        "Assemble the Players",
        "you can cast it face down from the top of your library, even if it doesn't normally have power 2 or less"
    );
    let prototype = CastMethod::Keyword(KeywordKind::Prototype);
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    let bestow = CastMethod::Keyword(KeywordKind::Bestow);
    for (card, yes, no) in [
        // A 3/3, 1/1 prototyped.
        ("Combat Thresher", vec![prototype], vec![CastMethod::Normal]),
        // A 2/2 face down, which Leonardo doesn't permit.
        (
            "Abzan Guide",
            vec![],
            vec![CastMethod::Normal, morph.clone()],
        ),
        // A 1/1 with a sorcery as its Adventure.
        (
            "Cheeky House-Mouse // Squeak By",
            vec![CastMethod::Normal],
            vec![CastMethod::Half(1)],
        ),
        // A 2/2, a 2/1 and a 1/1 as creature spells; bestowed they're none.
        (
            "Leafcrown Dryad",
            vec![],
            vec![CastMethod::Normal, bestow.clone()],
        ),
        (
            "Nyxborn Eidolon",
            vec![CastMethod::Normal],
            vec![bestow.clone()],
        ),
        ("Hopeful Eidolon", vec![CastMethod::Normal], vec![bestow]),
    ] {
        let mut t = game(&["Leonardo, Sewer Samurai", "Grizzly Bears"]);
        let c = t.graveyard(P0, card);
        let ways = offered(&mut t, P0, c);
        for m in yes {
            assert!(ways.contains(&m), "{card} {m:?}: {ways:?}");
        }
        for m in no {
            assert!(!ways.contains(&m), "{card} {m:?}: {ways:?}");
        }
    }
    // "cast a creature spell with power 2 or less from the top of your library"
    let mut t = game(&["Assemble the Players"]);
    let guide = t.library_top(P0, "Abzan Guide");
    assert_eq!(offered(&mut t, P0, guide), vec![morph.clone()]);
    let spell = t.cast(P0, guide).method(morph).go();
    assert_eq!(t.pt(spell), (2, 2));
}

/// Lurrus of the Dream-Den: "Once during each of your turns, you may cast a permanent spell with
/// mana value 2 or less from your graveyard." Branch of Vitu-Ghazi is a land card, which can't
/// be cast, with disguise: face down, "It's a permanent spell with mana value 2 or less." (Matt
/// Tabak, Feb 3, 2025, https://bsky.app/profile/wotcmatt.bsky.social/post/3lhcajlwl4c2j.)
#[test]
fn a_land_card_with_disguise_is_cast_face_down_as_a_permanent_spell_is() {
    cr!("601.3e", "702.168b", "708.4");
    interp!("permission-judges-defined-power-on-the-stack");
    let mut t = game(&["Lurrus of the Dream-Den"]);
    let branch = t.graveyard(P0, "Branch of Vitu-Ghazi");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let disguise = CastMethod::FaceDown(KeywordKind::Disguise);
    assert_eq!(offered(&mut t, P0, branch), vec![disguise.clone()]);
    assert_eq!(offered(&mut t, P0, bears), vec![CastMethod::Normal]);
    let spell = t.cast(P0, branch).method(disguise).go();
    assert_eq!(t.pt(spell), (2, 2));
    assert_eq!(t.g.mana_value_of(spell), 0);
    t.resolve_all();
    let branch = t.g.current(branch);
    assert!(t.on_battlefield(branch) && t.obj(branch).face_down);
    // That was the turn's one spell.
    assert_eq!(offered(&mut t, P0, bears), vec![]);
}

/// Maro in a library counts the cards in its owner's hand, which its leaving doesn't change.
#[test]
fn a_permission_by_power_from_the_top_of_a_library() {
    cr!("601.3", "604.3");
    for (hand, spell) in [(3, None), (4, Some((4, 4)))] {
        let mut t = game(&["Thundermane Dragon"]);
        for _ in 0..hand {
            t.hand(P0, "Island");
        }
        let maro = t.library_top(P0, "Maro");
        assert_eq!(cast(&mut t, maro, "Maro"), spell, "{hand} cards in hand");
    }
}

/// An effect that applies to spells is considered too (CR 601.3e), and doesn't change where the
/// card's own power is counted: with Encroaching Mycosynth, Boneyard Wurm is an artifact
/// creature card and would be an artifact creature spell.
#[test]
fn effects_on_spells_are_considered_with_the_power_the_card_has_where_it_is() {
    cr!("601.3", "601.3e");
    interp!("permission-judges-defined-power-on-the-stack");
    for (others, spell) in [(vec![], Some((0, 0))), (vec!["Grizzly Bears"], None)] {
        let mut t = game(&["Leonardo, Sewer Samurai", "Encroaching Mycosynth"]);
        let wurm = t.graveyard(P0, "Boneyard Wurm");
        for o in &others {
            t.graveyard(P0, o);
        }
        assert_eq!(cast(&mut t, wurm, "Boneyard Wurm"), spell, "{others:?}");
    }
}

/// They're judged where the card is as well: a power that they define counts the cards in the
/// graveyard, that card among them. (No printed card has such a face besides its front: a modal
/// double-faced card made for this test has Hill Giant and Boneyard Wurm on its faces.)
#[test]
fn a_power_another_face_defines_is_counted_where_the_card_is() {
    cr!("601.3e", "604.3", "712.8c");
    interp!("permission-judges-defined-power-on-the-stack");
    for (others, castable) in [(vec![], true), (vec!["Grizzly Bears"], false)] {
        let mut t = game(&["Leonardo, Sewer Samurai"]);
        let mut def = (*card("Hill Giant")).clone();
        def.layout = Layout::ModalDfc;
        def.faces.extend(card("Boneyard Wurm").faces.clone());
        let both = t.custom(P0, def, Zone::Graveyard(P0));
        for o in &others {
            t.graveyard(P0, o);
        }
        let wurm = CastMethod::Half(1);
        let ways = offered(&mut t, P0, both);
        assert_eq!(ways.contains(&wurm), castable, "{others:?}: {ways:?}");
        assert!(!ways.contains(&CastMethod::Normal), "a 3/3 on its front");
        let spell = t.cast(P0, both).method(wurm).try_go();
        assert_eq!(spell.is_ok(), castable, "{others:?}");
    }
}

/// Secret Arcade: "Nonland permanents you control and permanent spells you control are
/// enchantments in addition to their other types.", but not cards in a graveyard. Hill Giant
/// would be an enchantment spell, so with Muldrotha, the Gravetide it can be cast as the turn's
/// enchantment spell once Grizzly Bears has been its creature spell.
#[test]
fn an_effect_on_spells_alone_gives_the_quality_a_permission_asks_for() {
    cr!("601.3", "601.3e");
    ruling!(
        "Muldrotha, the Gravetide",
        "Use the type of the card as it's played or cast to determine which permanent type to count it as."
    );
    interp!("permission-judges-defined-power-on-the-stack");
    for arcade in [false, true] {
        let mut t = game(&["Muldrotha, the Gravetide"]);
        let room = t.battlefield(P0, "Secret Arcade // Dusty Parlor");
        if arcade {
            assert!(mtg_engine::rooms::unlock(&mut t.g, room, 0, P0));
            // Grizzly Bears may be either: P0 announces the creature spell.
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
        }
        let bears = t.graveyard(P0, "Grizzly Bears");
        let giant = t.graveyard(P0, "Hill Giant");
        assert_eq!(cast(&mut t, bears, "Grizzly Bears"), Some((2, 2)));
        t.resolve_all();
        let what = format!("Hill Giant, Secret Arcade unlocked: {arcade}");
        assert_eq!(cast(&mut t, giant, &what), arcade.then_some((3, 3)));
        let used = &t.g.history.once_permissions_used;
        let used: Vec<&str> = used.iter().map(|(_, slot)| slot.as_str()).collect();
        let expected: &[&str] = if arcade {
            &["creature spell", "enchantment spell"]
        } else {
            &["creature spell"]
        };
        assert_eq!(used, expected, "{what}");
    }
}

/// Puts `card` onto the battlefield under P0's control with the creature type `ty` chosen.
fn enter_naming(t: &mut TestGame, card: &str, ty: &str) {
    let types = &mtg_engine::types::subtype_lists().creature;
    let i = types.iter().position(|s| s == ty).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    t.enter(P0, card);
}

/// Gisa and Geralf: "Once during each of your turns, you may cast a Zombie creature spell from
/// your graveyard." With Ashes of the Fallen ("Each creature card in your graveyard has the
/// chosen creature type in addition to its other types.") Hill Giant is a Zombie card there, but
/// not a Zombie spell. "The check to see if you're allowed to cast the spell happens in 601.2e.
/// [...] At that point, if it's not a zombie spell, the game sees the spell was not legally cast
/// and the announcement is rewound." (Nathan Long, NetRep, Aug 5, 2016, on Gisa and Geralf.)
/// Arcane Adaptation says "the same is true for creature spells you control".
#[test]
fn a_card_that_is_a_zombie_only_in_the_graveyard_isnt_a_zombie_spell() {
    cr!("601.2e", "601.6");
    interp!("permission-judges-defined-power-on-the-stack");
    for (types, others, zombie) in [
        (vec![], vec![], false),
        (vec!["Ashes of the Fallen"], vec![], false),
        // (An effect on spells: the engine works the spell out on a copy of the game.)
        (
            vec!["Ashes of the Fallen"],
            vec!["Encroaching Mycosynth"],
            false,
        ),
        (vec!["Arcane Adaptation"], vec![], true),
        (
            vec!["Ashes of the Fallen", "Arcane Adaptation"],
            vec![],
            true,
        ),
    ] {
        let mut t = game(&["Gisa and Geralf"]);
        for c in &others {
            t.battlefield(P0, c);
        }
        for c in &types {
            enter_naming(&mut t, c, "Zombie");
        }
        let giant = t.graveyard(P0, "Hill Giant");
        t.g.recompute();
        assert_eq!(
            t.g.obj(giant).chars.has_subtype("Zombie"),
            !types.is_empty()
        );
        let what = format!("Hill Giant with {types:?} and {others:?}");
        let spell = cast(&mut t, giant, &what);
        assert_eq!(spell, zombie.then_some((3, 3)), "{what}");
        if zombie {
            let spell = *t.g.stack.last().unwrap();
            assert!(t.g.obj(spell).chars.has_subtype("Zombie"));
        }
    }
}

/// Karador, Ghost Chieftain ("Once during each of your turns, you may cast a creature spell from
/// your graveyard.") lets Hill Giant be cast from the graveyard too. If it's a Zombie spell, P0
/// announces which of the two permissions they use; if it's a Zombie only in the graveyard, Gisa
/// and Geralf's isn't one they could use, so there is nothing to announce.
#[test]
fn a_permission_that_doesnt_allow_the_proposed_spell_isnt_offered() {
    cr!("601.2e", "601.6");
    ruling!(
        "Gisa and Geralf",
        "If multiple effects allow you to cast a Zombie creature spell from your graveyard, such as those of Gisa and Geralf and Karador, Ghost Chieftain, you must announce which permission you’re using as you begin to cast the spell."
    );
    interp!("permission-judges-defined-power-on-the-stack");
    for (types, both) in [("Ashes of the Fallen", false), ("Arcane Adaptation", true)] {
        let mut t = game(&["Gisa and Geralf"]);
        let karador = t.battlefield(P0, "Karador, Ghost Chieftain");
        enter_naming(&mut t, types, "Zombie");
        let giant = t.graveyard(P0, "Hill Giant");
        if both {
            t.answer_choose(P0, &[Entity::Object(karador)]);
        }
        let from = t.asked().len();
        t.cast(P0, giant).go();
        let asked = t.asked()[from..].iter().any(|(_, d)| match d {
            Decision::ChooseOption { prompt, .. } | Decision::ChooseEntities { prompt, .. } => {
                prompt.starts_with("Choose the permission")
            }
            _ => false,
        });
        assert_eq!(asked, both, "{types}: asked for the permission");
        let used = &t.g.history.once_permissions_used;
        let used: Vec<ObjectId> = used.iter().map(|(source, _)| *source).collect();
        assert_eq!(used, [karador], "{types}: the permission used");
    }
}

/// The same for a Zombie card with morph: cast face down, it's no Zombie spell unless an effect
/// makes creature spells Zombies (CR 601.3e: "Continuous effects that would apply to that object
/// once it has those characteristics are also considered.").
#[test]
fn a_zombie_card_cast_face_down_isnt_a_zombie_spell() {
    cr!("601.2e", "601.3e", "708.2");
    interp!("permission-judges-defined-power-on-the-stack");
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    for (types, face_down) in [
        (None, false),
        (Some("Ashes of the Fallen"), false),
        (Some("Arcane Adaptation"), true),
    ] {
        let mut t = game(&["Gisa and Geralf"]);
        if let Some(c) = types {
            enter_naming(&mut t, c, "Zombie");
        }
        let card = t.graveyard(P0, "Skinthinner");
        let ways = offered(&mut t, P0, card);
        assert!(ways.contains(&CastMethod::Normal), "{types:?}: {ways:?}");
        assert_eq!(ways.contains(&morph), face_down, "{types:?}: {ways:?}");
        let spell = t.cast(P0, card).method(morph.clone()).try_go();
        assert_eq!(spell.is_ok(), face_down, "{types:?}");
    }
}

/// Rattlechains: "You may cast Spirit spells as though they had flash." Karador lets Hill Giant
/// be cast from the graveyard, but as the Giant spell it is, not as though it had flash, if it's
/// a Spirit only there.
#[test]
fn a_flash_permission_asks_for_the_quality_of_the_proposed_spell_too() {
    cr!("601.2e", "601.3b", "601.6");
    interp!("flash-permission-conditions-judged-as-casting-begins");
    for (types, spirit) in [
        (None, false),
        (Some("Ashes of the Fallen"), false),
        (Some("Arcane Adaptation"), true),
    ] {
        for step in [Step::PrecombatMain, Step::BeginningOfCombat] {
            let mut t = game(&["Karador, Ghost Chieftain", "Rattlechains"]);
            if let Some(c) = types {
                enter_naming(&mut t, c, "Spirit");
            }
            let giant = t.graveyard(P0, "Hill Giant");
            t.set_step(P0, step);
            let what = format!("{types:?} in {step:?}");
            let castable = spirit || step == Step::PrecombatMain;
            assert_eq!(
                cast(&mut t, giant, &what),
                castable.then_some((3, 3)),
                "{what}"
            );
        }
    }
}

/// Goreclaw, Terror of Qal Sisma: "Creature spells you cast with power 4 or greater cost {2}
/// less to cast." is about the spell, whose cost is determined on the stack (CR 601.2f): there
/// Lhurgoyf ({2}{G}{G}) no longer counts itself. (Karador, Ghost Chieftain lets it be cast from
/// the graveyard whatever its power.)
#[test]
fn a_cost_reduction_by_power_looks_at_the_spell() {
    cr!("601.2a", "601.2f", "604.3");
    for (others, lands) in [(3, 4), (4, 2)] {
        for have in [lands - 1, lands] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            t.battlefield(P0, "Goreclaw, Terror of Qal Sisma");
            t.battlefield(P0, "Karador, Ghost Chieftain");
            t.lands(P0, "Forest", have);
            let c = t.graveyard(P0, "Lhurgoyf");
            for _ in 0..others {
                t.graveyard(P0, "Hill Giant");
            }
            let what = format!("{others} others, {have} lands");
            let spell = cast(&mut t, c, &what);
            let pt = (have == lands).then_some((others, others + 1));
            assert_eq!(spell, pt, "{what}");
        }
    }
}

/// The value of X in the spell on top of the stack.
fn x_of_top(t: &TestGame) -> Option<i32> {
    t.g.obj(*t.g.stack.last()?).stack.as_ref()?.x
}

/// Lurrus of the Dream-Den: "... you may cast a permanent spell with mana value 2 or less from
/// your graveyard." The greatest X offered, which is the default, is one that leaves the spell
/// permitted, not the greatest its caster could pay for.
#[test]
fn the_greatest_x_offered_is_one_the_permission_allows() {
    cr!("202.3e", "601.2b", "601.2e", "601.6");
    ruling!(
        "Lurrus of the Dream-Den",
        "For spells with {X} in their mana costs, use the value chosen for X to determine the spell's mana value."
    );
    for (card, x) in [
        // {X}{X} and {X}.
        ("Walking Ballista", 1),
        ("Endless One", 2),
    ] {
        let mut t = game(&["Lurrus of the Dream-Den"]);
        let c = t.graveyard(P0, card);
        assert!(cast(&mut t, c, card).is_some(), "{card}");
        assert_eq!(x_of_top(&t), Some(x), "{card}");
        let offered = t.asked().iter().rev().find_map(|(_, d)| match d {
            Decision::ChooseX { max, .. } => Some(*max),
            _ => None,
        });
        assert_eq!(offered, Some(x.into()), "{card}");
    }
}

/// Glarb, Calamity's Augur: "... cast spells with mana value 4 or greater from the top of your
/// library." Endless One ({X}) can't be cast with less than four mana.
#[test]
fn a_spell_is_offered_only_if_an_x_the_permission_allows_could_be_paid_for() {
    cr!("202.3e", "601.2b", "601.2e", "601.6");
    ruling!(
        "Glarb, Calamity's Augur",
        "If the top card of your library has {X} in its mana cost, you must choose a value of X that makes that spell's mana value 4 or greater in order to cast it."
    );
    for lands in [3, 4] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Glarb, Calamity's Augur");
        t.lands(P0, "Wastes", lands);
        let c = t.library_top(P0, "Endless One");
        let spell = cast(&mut t, c, &format!("{lands} lands"));
        assert_eq!(spell.is_some(), lands == 4);
        assert_eq!(x_of_top(&t), (lands == 4).then_some(4));
    }
}

/// Silver Scrutiny ({X}{U}{U}, a sorcery): "You may cast this spell as though it had flash if X
/// is 3 or less." With six lands X can be 4 in the main phase, 3 in the upkeep.
#[test]
fn the_greatest_x_offered_keeps_the_spell_one_with_flash() {
    cr!("601.2b", "601.2e", "601.3b", "601.6");
    for (step, x) in [(Step::Upkeep, 3), (Step::PrecombatMain, 4)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 6);
        let card = t.hand(P0, "Silver Scrutiny");
        t.set_step(P0, step);
        assert!(offered(&mut t, P0, card).contains(&CastMethod::Normal));
        t.cast(P0, card).go();
        assert_eq!(x_of_top(&t), Some(x), "{step:?}");
    }
}
