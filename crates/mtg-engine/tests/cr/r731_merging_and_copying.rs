//! CR 731.2a, 613.2a: what merging makes of a permanent is "a copiable effect whose timestamp is
//! the time the objects merged", so it applies in order with the copy effects on the permanent:
//! copies that something merges with, merged permanents that become copies or are copied, and
//! what a component contributes that is a copy of a spell, face down, flipped, double-faced or
//! melded.

use crate::r730_merging::mutate_with;
use mtg_engine::ability::*;
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::facedown::{turn_face_down, turn_face_up};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, GameObject, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use KeywordKind::{Defender, Flying, Haste, Lifelink, Protection, Reach, Trample, Vigilance, Ward};

/// Runs `effect` as `p`'s, with `targets` in slots 0, 1, ....
fn run(t: &mut TestGame, p: PlayerId, effect: Effect, targets: &[ObjectId]) {
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    ctx.targets = targets.iter().map(|x| vec![Entity::Object(*x)]).collect();
    t.g.exec(&effect, &mut ctx);
    t.g.recompute();
    t.g.flush_events();
    t.settle();
}

/// The permanent's name, power and toughness, and those of these keywords it has.
fn looks(t: &TestGame, id: ObjectId) -> (String, (i32, i32), Vec<KeywordKind>) {
    let of_interest = [
        Defender, Flying, Haste, Lifelink, Protection, Reach, Trample, Vigilance, Ward,
    ];
    let has = |k: &KeywordKind| t.obj(id).has_keyword(*k);
    let name = t.obj(id).chars.name.to_string();
    (
        name,
        t.pt(id),
        of_interest.into_iter().filter(has).collect(),
    )
}

fn expect(name: &str, pt: (i32, i32), keywords: &[KeywordKind]) -> LooksLike {
    (name.to_string(), pt, keywords.to_vec())
}

type LooksLike = (String, (i32, i32), Vec<KeywordKind>);

/// P0's Clone, which entered as a copy of `what`.
fn clone_of(t: &mut TestGame, what: ObjectId) -> ObjectId {
    t.answer_choose(P0, &[Entity::Object(what)]);
    let id = t.enter(P0, "Clone");
    t.settle();
    id
}

/// `p`'s new token that's a copy of `of`.
fn token_copy(t: &mut TestGame, p: PlayerId, of: ObjectId) -> ObjectId {
    token_copy_except(t, p, of, vec![])
}

/// `p`'s new token that's a copy of `of`, except as `mods` say.
fn token_copy_except(
    t: &mut TestGame,
    p: PlayerId,
    of: ObjectId,
    mods: Vec<Modification>,
) -> ObjectId {
    let before = t.g.battlefield.clone();
    let copy = Effect::CreateTokenCopy {
        of: Sel::Target(0),
        count: Value::c(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
        mods,
    };
    run(t, p, copy, &[of]);
    let new = |id: &&ObjectId| !before.contains(id);
    t.g.battlefield.iter().find(new).copied().expect("a token")
}

/// "If a creature that's a copy of another creature mutates, the characteristics it gains from
/// mutating apply after applying the copy effect." (Release notes of Ikoria: Lair of Behemoths,
/// April 10, 2020.) So the creature on top is what it is, over the abilities of what was copied,
/// and a creature put under a copy adds its abilities to it.
#[test]
fn what_merges_with_a_copy_applies_after_the_copy_effect() {
    cr!("731.2a", "613.2a", "702.140e", "731.2d");
    interp!("merging-adds-to-what-an-earlier-copy-effect-made");
    for (token, on_top) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut t = TestGame::new(2);
        let angel = t.battlefield(P1, "Serra Angel");
        let copy = if token {
            token_copy(&mut t, P0, angel)
        } else {
            clone_of(&mut t, angel)
        };
        mutate_with(&mut t, P0, "Gemrazer", copy, on_top);
        let (name, color) = if on_top {
            ("Gemrazer", Color::Green)
        } else {
            ("Serra Angel", Color::White)
        };
        let expected = expect(name, (4, 4), &[Flying, Reach, Trample, Vigilance]);
        let again = clone_of(&mut t, copy);
        for id in [copy, again] {
            assert_eq!(looks(&t, id), expected, "token {token}");
            let o = t.obj(id);
            assert_eq!(o.chars.colors, ColorSet::single(color));
            assert_eq!(o.chars.has_subtype("Beast"), on_top);
            assert_eq!(o.chars.has_subtype("Angel"), !on_top);
            // The Angel's two and Gemrazer's four.
            assert_eq!(o.chars.abilities.len(), 6);
        }
        assert_eq!(t.obj(copy).is_token(), token && !on_top);
        // The Clone's card isn't an Angel any more in the graveyard.
        run(
            &mut t,
            P1,
            Effect::Destroy {
                what: Sel::Target(0),
                no_regen: false,
            },
            &[copy],
        );
        assert!(t.in_graveyard(P0, "Gemrazer"));
        assert_eq!(t.in_graveyard(P0, "Clone"), !token);
    }
}

/// A copy effect later than a merge replaces what the merge had made of the permanent, and a
/// creature that merges after that adds to the copy; once the copy effect has ended, both merges
/// apply.
#[test]
fn merges_and_copy_effects_apply_in_the_order_they_happened() {
    cr!("731.2a", "613.2a", "702.140e", "707.4", "514.2");
    interp!("merging-adds-to-what-an-earlier-copy-effect-made");
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        mutate_with(&mut t, P0, "Gemrazer", bears, true);
        assert_eq!(
            looks(&t, bears),
            expect("Gemrazer", (4, 4), &[Reach, Trample])
        );
        let become_copy = Effect::BecomeCopy {
            what: Sel::Target(0),
            of: Sel::Target(1),
            duration: Duration::EndOfTurn,
        };
        run(&mut t, P0, become_copy, &[bears, giant]);
        assert_eq!(looks(&t, bears), expect("Hill Giant", (3, 3), &[]));
        assert!(t.obj(bears).chars.abilities.is_empty());
        // "Flying; Mutate {3}{U}; Whenever this creature mutates, draw a card." (3/4)
        let hand = t.hand_size(P0);
        mutate_with(&mut t, P0, "Dreamtail Heron", bears, on_top);
        assert_eq!(t.hand_size(P0), hand + 1);
        let (now, later) = if on_top {
            let heron = |keywords| expect("Dreamtail Heron", (3, 4), keywords);
            (heron(&[Flying]), heron(&[Flying, Reach, Trample]))
        } else {
            (
                expect("Hill Giant", (3, 3), &[Flying]),
                expect("Gemrazer", (4, 4), &[Flying, Reach, Trample]),
            )
        };
        assert_eq!(looks(&t, bears), now);
        assert_eq!(t.obj(bears).chars.abilities.len(), 3);
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(looks(&t, bears), later);
        assert_eq!(t.obj(bears).chars.abilities.len(), 7);
    }
}

/// What a permanent became "as it enters" is a copiable effect as well (613.2a), earlier than
/// anything that merges with it: Primal Clay, "it becomes your choice of a 3/3 artifact
/// creature, a 2/2 artifact creature with flying, or a 1/6 Wall artifact creature with defender
/// in addition to its other types."
#[test]
fn what_merges_with_a_primal_clay_applies_after_its_choice() {
    cr!("731.2a", "613.2a", "702.140e", "614.12");
    interp!("merging-adds-to-what-an-earlier-copy-effect-made");
    let choices: [((i32, i32), &[KeywordKind]); 3] =
        [((3, 3), &[]), ((2, 2), &[Flying]), ((1, 6), &[Defender])];
    for (choice, (pt, chosen)) in choices.into_iter().enumerate() {
        for on_top in [true, false] {
            let mut t = TestGame::new(2);
            t.answer(P0, DecisionKind::Option, Answer::Index(choice));
            let clay = t.enter(P0, "Primal Clay");
            t.settle();
            assert_eq!(looks(&t, clay), expect("Primal Clay", pt, chosen));
            mutate_with(&mut t, P0, "Gemrazer", clay, on_top);
            let mut keywords = chosen.to_vec();
            keywords.extend([Reach, Trample]);
            let expected = if on_top {
                expect("Gemrazer", (4, 4), &keywords)
            } else {
                expect("Primal Clay", pt, &keywords)
            };
            assert_eq!(looks(&t, clay), expected);
            let o = t.obj(clay);
            assert_eq!(o.is(CardType::Artifact), !on_top);
            assert_eq!(o.chars.has_subtype("Wall"), !on_top && choice == 2);
        }
    }
}

/// A copy of a mutating creature spell is one too, and merges as what it is: Double Major's copy
/// of Brokkos "isn't legendary" (707.9b). That made the component what it is; it isn't an effect
/// that modifies the mutated permanent (702.140f), which would otherwise be a Brokkos whatever
/// is on top.
#[test]
fn a_copy_of_a_mutating_spell_merges_as_what_it_is() {
    cr!("702.140c", "702.140e", "702.140f", "707.9b", "731.2d");
    const BROKKOS: &str = "Brokkos, Apex of Forever";
    for (copy_on_top, card_on_top) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let brokkos = t.hand(P0, BROKKOS);
        // Mutate {2}{U/B}{G}{G}; Double Major costs {G}{U}.
        for (ty, n) in [(ManaType::C, 2), (ManaType::U, 2), (ManaType::G, 3)] {
            t.g.players[0].mana_pool.add_type(ty, n);
        }
        let spell = t
            .cast(P0, brokkos)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(bears)
            .go();
        let major = t.hand(P0, "Double Major");
        t.cast(P0, major).target(spell).go();
        t.resolve();
        assert_eq!(t.stack_len(), 2);
        // The copy resolves first.
        for top in [copy_on_top, card_on_top] {
            t.answer(P0, DecisionKind::Option, Answer::Index(usize::from(!top)));
            t.resolve();
        }
        let (name, pt) = if copy_on_top || card_on_top {
            (BROKKOS, (6, 6))
        } else {
            ("Grizzly Bears", (2, 2))
        };
        let case = format!("copy on top {copy_on_top}, card on top {card_on_top}");
        assert_eq!(looks(&t, bears), expect(name, pt, &[Trample]), "{case}");
        let o = t.obj(bears);
        let legendary = o.chars.has_supertype(Supertype::Legendary);
        assert_eq!(legendary, card_on_top, "{case}");
        assert_eq!(o.is_token(), copy_on_top && !card_on_top, "{case}");
        // Mutate, trample and "You may cast this card from your graveyard using its mutate
        // ability.", twice.
        assert_eq!(o.chars.abilities.len(), 6, "{case}");
        assert_eq!(merge::times_merged(&t.g, bears), 2);
    }
}

/// A face-down component has no characteristics but those of a face-down 2/2 (708.2), so under a
/// face-up component it gives the permanent nothing. Its abilities are there once it has been
/// turned face up with the permanent (731.2f).
#[test]
fn a_face_down_component_under_a_face_up_one_contributes_no_abilities() {
    cr!("731.2e", "731.2f", "708.2", "702.140e");
    interp!("a-face-down-component-gives-a-face-up-permanent-no-abilities");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Serra Angel");
    assert!(turn_face_down(&mut t.g, angel));
    t.g.recompute();
    mutate_with(&mut t, P0, "Gemrazer", angel, true);
    let gemrazer = expect("Gemrazer", (4, 4), &[Reach, Trample]);
    assert!(!t.obj(angel).face_down);
    assert_eq!(looks(&t, angel), gemrazer);
    assert_eq!(t.obj(angel).chars.abilities.len(), 4);
    let copy = token_copy(&mut t, P0, angel);
    assert_eq!(looks(&t, copy), gemrazer);
    // The face-up components under the top one do.
    mutate_with(&mut t, P0, "Dreamtail Heron", angel, false);
    mutate_with(&mut t, P0, "Auspicious Starrix", angel, true);
    let starrix = |keywords| expect("Auspicious Starrix", (6, 6), keywords);
    assert_eq!(looks(&t, angel), starrix(&[Flying, Reach, Trample]));
    assert!(turn_face_down(&mut t.g, angel));
    t.g.recompute();
    assert_eq!(looks(&t, angel), expect("", (2, 2), &[]));
    assert!(turn_face_up(&mut t.g, angel, false));
    t.g.recompute();
    let all = starrix(&[Flying, Reach, Trample, Vigilance]);
    assert_eq!(looks(&t, angel), all);
    // Nor does a flip card, whose two sides a merged permanent can use.
    let mut t = TestGame::new(2);
    let akki = t.battlefield(P0, "Akki Lavarunner");
    assert!(turn_face_down(&mut t.g, akki));
    mutate_with(&mut t, P0, "Gemrazer", akki, true);
    assert_eq!(looks(&t, akki), gemrazer);
    assert_eq!(t.obj(akki).copiable.abilities.len(), 4);
    // A copy effect on the face-down creature isn't seen either.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let angel = t.battlefield(P1, "Serra Angel");
    assert!(turn_face_down(&mut t.g, bears));
    let become_copy = Effect::BecomeCopy {
        what: Sel::Target(0),
        of: Sel::Target(1),
        duration: Duration::Permanent,
    };
    run(&mut t, P0, become_copy, &[bears, angel]);
    assert_eq!(looks(&t, bears), expect("", (2, 2), &[]));
    mutate_with(&mut t, P0, "Gemrazer", bears, true);
    assert_eq!(looks(&t, bears), gemrazer);
    assert!(turn_face_down(&mut t.g, bears) && turn_face_up(&mut t.g, bears, false));
    t.g.recompute();
    let both = expect("Gemrazer", (4, 4), &[Flying, Reach, Trample, Vigilance]);
    assert_eq!(looks(&t, bears), both);
}

/// P0's card, a face-down creature: cast for its disguise cost, cloaked or manifested.
fn face_down_by(t: &mut TestGame, way: &str, name: &str) -> ObjectId {
    let put = |t: &mut TestGame, action| {
        let card = t.library_top(P0, name);
        let (who, what, n) = (PlayerRef::You, Sel::None, Value::c(1));
        let effect = Effect::KeywordAction {
            action,
            who,
            what,
            n,
        };
        run(t, P0, effect, &[]);
        card
    };
    let card = match way {
        "disguise" => {
            let card = t.hand(P0, name);
            t.lands(P0, "Wastes", 3);
            let disguise = CastMethod::FaceDown(KeywordKind::Disguise);
            t.cast(P0, card).method(disguise).go();
            t.resolve_all();
            card
        }
        "cloak" => put(t, KeywordAction::Cloak),
        _ => put(t, KeywordAction::Manifest),
    };
    let id = t.g.current(card);
    assert!(t.obj(id).face_down && t.on_battlefield(id), "{way}");
    id
}

/// A card that was cast for its disguise cost or cloaked is a "2/2 face-down creature card with
/// ward {2}" while it's face down (702.168a, 701.58a), so the ward is the one ability it gives
/// the permanent from under a face-up component. A manifested one has none to give.
#[test]
fn a_disguised_or_cloaked_component_under_a_face_up_one_gives_its_ward() {
    cr!("702.140e", "731.2e", "708.2", "702.168a", "701.58a", "701.40a");
    interp!("a-disguised-or-cloaked-component-gives-ward");
    // "Vigilance; Disguise {R/W}{R/W}; When this creature is turned face up, create two tapped
    // 1/1 white Dog creature tokens."
    for (way, ward) in [("disguise", true), ("cloak", true), ("manifest", false)] {
        let mut t = TestGame::new(2);
        let walker = face_down_by(&mut t, way, "Dog Walker");
        assert_eq!(t.obj(walker).has_keyword(Ward), ward, "{way}");
        mutate_with(&mut t, P0, "Gemrazer", walker, true);
        // (`base` is what the comparison with the layer reference takes as printed.)
        assert_eq!(t.obj(walker).base.abilities.len(), 4 + ward as usize);
        let keywords: &[KeywordKind] = if ward {
            &[Reach, Trample, Ward]
        } else {
            &[Reach, Trample]
        };
        // A copiable value (708.2): a copy has it too.
        let copy = token_copy(&mut t, P0, walker);
        for id in [walker, copy] {
            assert_eq!(looks(&t, id), expect("Gemrazer", (4, 4), keywords), "{way}");
            let abilities = t.obj(id).copiable.abilities.len();
            assert_eq!(abilities, 4 + ward as usize, "{way}");
            // P1 can't pay {2} for their Lightning Bolt.
            let bolt = t.hand(P1, "Lightning Bolt");
            t.lands(P1, "Mountain", 1);
            t.cast(P1, bolt).target(id).go();
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.obj(id).damage, if ward { 0 } else { 3 }, "{way}");
        }
    }
}

/// A face-down creature that becomes a copy of another stays what it is (708.10), and so does
/// what it gives the permanent under a face-up component: the ward, and nothing of the copy.
#[test]
fn a_copy_effect_on_a_cloaked_creature_shows_only_its_ward_under_a_face_up_one() {
    cr!("708.10", "731.2e", "702.140e", "701.58a");
    interp!("a-disguised-or-cloaked-component-gives-ward");
    for (way, ward) in [("disguise", true), ("cloak", true), ("manifest", false)] {
        let mut t = TestGame::new(2);
        let walker = face_down_by(&mut t, way, "Dog Walker");
        let angel = t.battlefield(P1, "Serra Angel");
        let become_copy = Effect::BecomeCopy {
            what: Sel::Target(0),
            of: Sel::Target(1),
            duration: Duration::Permanent,
        };
        run(&mut t, P0, become_copy, &[walker, angel]);
        let own: &[KeywordKind] = if ward { &[Ward] } else { &[] };
        assert_eq!(looks(&t, walker), expect("", (2, 2), own), "{way}");
        mutate_with(&mut t, P0, "Gemrazer", walker, true);
        let keywords = [&[Reach, Trample], own].concat();
        let gemrazer = expect("Gemrazer", (4, 4), &keywords);
        assert_eq!(looks(&t, walker), gemrazer, "{way}");
        let abilities = t.obj(walker).copiable.abilities.len();
        assert_eq!(abilities, 4 + ward as usize, "{way}");
        // Turned face up with the permanent, the card is the copy.
        assert!(turn_face_down(&mut t.g, walker) && turn_face_up(&mut t.g, walker, false));
        t.g.recompute();
        let both = expect("Gemrazer", (4, 4), &[Flying, Reach, Trample, Vigilance]);
        assert_eq!(looks(&t, walker), both, "{way}");
    }
}

/// The disguise or cloak effect works while the card is face down and ends as it's turned face up
/// (702.168a, 701.58a). A component that is turned face down with the permanent later has no
/// listed characteristics (708.2a), while one that was face down already keeps its own: only the
/// face-up components are turned face down (731.2f).
#[test]
fn a_disguised_components_ward_ends_as_its_turned_face_up() {
    cr!("731.2f", "708.2a", "701.58a", "702.168a");
    interp!("a-disguised-or-cloaked-component-gives-ward");
    let heron = |keywords| expect("Dreamtail Heron", (3, 4), keywords);
    for way in ["disguise", "cloak"] {
        // Gemrazer goes under the face-down creature, which is then turned face up (every
        // component with it) and down again.
        let mut t = TestGame::new(2);
        let walker = face_down_by(&mut t, way, "Dog Walker");
        mutate_with(&mut t, P0, "Gemrazer", walker, false);
        assert_eq!(looks(&t, walker), expect("", (2, 2), &[Ward]), "{way}");
        assert!(turn_face_up(&mut t.g, walker, false));
        t.g.recompute();
        let up = expect("Dog Walker", (3, 1), &[Reach, Trample, Vigilance]);
        assert_eq!(looks(&t, walker), up, "{way}");
        assert!(turn_face_down(&mut t.g, walker));
        t.g.recompute();
        assert_eq!(looks(&t, walker), expect("", (2, 2), &[]), "{way}");
        mutate_with(&mut t, P0, "Dreamtail Heron", walker, true);
        assert_eq!(looks(&t, walker), heron(&[Flying]), "{way}");

        // Gemrazer goes on top of it, and the permanent is turned face down: the card that was
        // face down already still has its ward, which shows under the next face-up component.
        let mut t = TestGame::new(2);
        let walker = face_down_by(&mut t, way, "Dog Walker");
        mutate_with(&mut t, P0, "Gemrazer", walker, true);
        assert!(turn_face_down(&mut t.g, walker));
        t.g.recompute();
        assert_eq!(looks(&t, walker), expect("", (2, 2), &[]), "{way}");
        mutate_with(&mut t, P0, "Dreamtail Heron", walker, true);
        assert_eq!(looks(&t, walker), heron(&[Flying, Ward]), "{way}");
    }
}

/// A face-down component's own "whenever this creature mutates" doesn't trigger, and it isn't
/// turned face up as a face-up one goes on top of it (731.2e). It is as the whole permanent is
/// (731.2f). Leaving the battlefield face down, it's revealed (708.9).
#[test]
fn a_face_down_component_stays_what_it_is_until_the_permanent_turns_or_leaves() {
    cr!("731.2e", "731.2f", "702.140d", "708.2", "708.9", "731.3");
    use mtg_engine::events::Event;
    for leaves in [true, false] {
        let mut t = TestGame::new(2);
        // "Whenever a permanent you control is turned face up, draw a card."
        t.battlefield(P0, "Secret Plans");
        t.library_top(P0, "Island");
        let forest = t.graveyard(P0, "Forest");
        // "Whenever this creature mutates, return target permanent card from your graveyard to
        // your hand."
        let lurker = face_down_by(&mut t, "manifest", "Boneyard Lurker");
        mutate_with(&mut t, P0, "Gemrazer", lurker, true);
        assert_eq!(looks(&t, lurker).0, "Gemrazer");
        assert_eq!(t.hand_size(P0), 0, "no draw and nothing returned");
        if leaves {
            t.g.destroy(lurker, None);
            t.settle();
            for card in ["Gemrazer", "Boneyard Lurker"] {
                assert!(t.in_graveyard(P0, card), "{card}");
            }
            let revealed = t
                .turn_events
                .iter()
                .filter(|e| matches!(e, Event::Custom { name, .. } if name == facedown::REVEALED));
            assert_eq!(revealed.count(), 1);
            continue;
        }
        assert!(turn_face_down(&mut t.g, lurker) && turn_face_up(&mut t.g, lurker, false));
        t.g.recompute();
        t.g.flush_events();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 1, "the Island");
        t.answer_targets(P0, &[Entity::Object(forest)]);
        mutate_with(&mut t, P0, "Auspicious Starrix", lurker, true);
        assert!(!t.in_graveyard(P0, "Forest"));
    }
}

/// A copy has either side of a flip card as its own status says (707.3), with the abilities of
/// what was under the card it copies; and a permanent that's a copy of a flip card flips with
/// something merged under it as it does alone.
#[test]
fn copies_of_flip_cards_and_merged_permanents() {
    cr!("731.2h", "707.3", "710.2", "110.5c", "613.2a");
    let akki = expect("Akki Lavarunner", (1, 1), &[Haste, Reach, Trample]);
    let tok_tok = expect(
        "Tok-Tok, Volcano Born",
        (2, 2),
        &[Protection, Reach, Trample],
    );
    // P1's Clone of the merged permanent.
    let mut t = TestGame::new(2);
    let goblin = t.battlefield(P0, "Akki Lavarunner");
    mutate_with(&mut t, P0, "Gemrazer", goblin, false);
    assert_eq!(looks(&t, goblin), akki);
    for flipped in [false, true] {
        if flipped {
            assert!(mtg_engine::flip::flip(&mut t.g, goblin));
            t.g.recompute();
            assert_eq!(looks(&t, goblin), tok_tok);
        }
        let clone = token_copy(&mut t, P1, goblin);
        assert_eq!(looks(&t, clone), akki);
        assert!(mtg_engine::flip::flip(&mut t.g, clone));
        t.g.recompute();
        assert_eq!(looks(&t, clone), tok_tok);
    }
    // P0's Clone of the card, with Gemrazer merged under it.
    let mut t = TestGame::new(2);
    let goblin = t.battlefield(P1, "Akki Lavarunner");
    let clone = clone_of(&mut t, goblin);
    mutate_with(&mut t, P0, "Gemrazer", clone, false);
    assert_eq!(looks(&t, clone), akki);
    assert!(mtg_engine::flip::flip(&mut t.g, clone));
    t.g.recompute();
    assert_eq!(looks(&t, clone), tok_tok);
    assert!(
        !mtg_engine::flip::flip(&mut t.g, clone),
        "a one-way process"
    );
}

/// A merged permanent uses one side of a flip card under its topmost component or the other as
/// it's flipped or not (731.2h), and a copy of it does by its own status (707.3). Likewise if the
/// component is a token or a Clone that's a copy of the flip card.
#[test]
fn a_flip_card_under_the_topmost_component() {
    cr!("731.2h", "702.140e", "707.3", "710.2", "710.4", "110.5c", "702.26b");
    let akki = expect("Gemrazer", (4, 4), &[Haste, Reach, Trample]);
    let tok_tok = expect("Gemrazer", (4, 4), &[Protection, Reach, Trample]);
    for under in ["card", "token", "Clone"] {
        let mut t = TestGame::new(2);
        let goblin = if under == "card" {
            t.battlefield(P0, "Akki Lavarunner")
        } else {
            let original = t.battlefield(P1, "Akki Lavarunner");
            if under == "token" {
                token_copy(&mut t, P0, original)
            } else {
                clone_of(&mut t, original)
            }
        };
        mutate_with(&mut t, P0, "Gemrazer", goblin, true);
        assert_eq!(looks(&t, goblin), akki, "{under}");
        for flipped in [false, true] {
            if flipped {
                // "Whenever this creature deals damage to an opponent, flip it."
                t.set_step(P0, Step::PrecombatMain);
                t.attack(&[(goblin, Entity::Player(P1))], &[]);
                t.resolve_all();
                assert_eq!(looks(&t, goblin), tok_tok, "{under}");
            }
            let copy = token_copy(&mut t, P1, goblin);
            assert_eq!(looks(&t, copy), akki, "{under}, flipped: {flipped}");
            assert!(mtg_engine::flip::flip(&mut t.g, copy));
            t.g.recompute();
            assert_eq!(looks(&t, copy), tok_tok, "{under}, flipped: {flipped}");
            assert!(!mtg_engine::flip::flip(&mut t.g, copy), "one way");
        }
    }
    // A phased-out permanent isn't affected.
    let mut t = TestGame::new(2);
    let goblin = t.battlefield(P0, "Akki Lavarunner");
    mutate_with(&mut t, P0, "Gemrazer", goblin, true);
    mtg_engine::keyword_impls::phase_out(&mut t.g, vec![goblin]);
    assert!(!mtg_engine::flip::flip(&mut t.g, goblin));
}

/// The static abilities of a Room's shared type line come along with its others as something
/// merges on top of it, so the permanent is without the rules text of a door that isn't unlocked
/// (709.5); and a copy of it, which has no unlocked door, is without that of both.
#[test]
fn a_room_under_the_topmost_component() {
    cr!("709.5", "709.5b", "709.5c", "702.140e", "707.2");
    for both_doors in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Memnite");
        // "Whenever one or more non-Toy creatures you control attack a player, create a 1/1 white
        // Toy artifact creature token.", and "Creatures you control have base power and toughness
        // each equal to the number of creatures you control."
        let room = t.battlefield(P0, "Dollmaker's Shop // Porcelain Gallery");
        assert!(mtg_engine::rooms::unlock(&mut t.g, room, 0, P0));
        if both_doors {
            assert!(mtg_engine::rooms::unlock(&mut t.g, room, 1, P0));
        }
        // "Each other non-Aura enchantment is a creature in addition to its other types ..."
        t.battlefield(P0, "Opalescence");
        mutate_with(&mut t, P0, "Gemrazer", room, true);
        assert_eq!(t.obj(room).chars.name, "Gemrazer");
        let pt = if both_doors { (3, 3) } else { (2, 2) };
        assert_eq!(t.pt(bears), pt, "both doors: {both_doors}");
        // Neither ability with P1's copy of it.
        let giant = t.battlefield(P1, "Hill Giant");
        let copy = token_copy(&mut t, P1, room);
        assert_eq!(t.obj(copy).chars.name, "Gemrazer");
        assert_eq!((t.pt(copy), t.pt(giant)), ((4, 4), (3, 3)));
        for (p, attacker, defender, toys) in [(P1, giant, P0, 0), (P0, bears, P1, 1)] {
            t.set_step(p, Step::PrecombatMain);
            t.attack(&[(attacker, Entity::Player(defender))], &[]);
            t.resolve_all();
            let is_toy = |o: &&GameObject| o.chars.has_subtype("Toy");
            assert_eq!(t.g.permanents().filter(is_toy).count(), toys);
        }
    }
}

/// A merged permanent isn't a double-faced one, so a token that copies it has one face only,
/// while the merged permanent turns its component over as it transforms.
#[test]
fn a_copy_of_a_merged_permanent_isnt_double_faced() {
    cr!("731.2i", "707.8a", "701.27d");
    let transform = Effect::Transform {
        what: Sel::Target(0),
    };
    let mut t = TestGame::new(2);
    let hydra = t.battlefield(P0, "Polukranos Reborn");
    mutate_with(&mut t, P0, "Gemrazer", hydra, false);
    let front = expect("Polukranos Reborn", (4, 5), &[Reach, Trample]);
    assert_eq!(looks(&t, hydra), front);
    let token = token_copy(&mut t, P1, hydra);
    for id in [token, hydra] {
        run(&mut t, P0, transform.clone(), &[id]);
    }
    assert_eq!(looks(&t, token), front);
    let back = expect(
        "Polukranos, Engine of Ruin",
        (6, 6),
        &[Lifelink, Reach, Trample],
    );
    assert_eq!(looks(&t, hydra), back);
    // A token copy of the double-faced permanent alone has both faces.
    let alone = t.battlefield(P1, "Delver of Secrets");
    let token = token_copy(&mut t, P1, alone);
    run(&mut t, P1, transform, &[token]);
    let aberration = expect("Insectile Aberration", (3, 2), &[Flying]);
    assert_eq!(looks(&t, token), aberration);
}

/// A melded permanent's two cards are one component. On top, it gives the permanent its
/// characteristics, and with them its mana value, that of the two front faces together
/// (202.3c); and they aren't something it mutated with.
#[test]
fn a_melded_permanent_on_top_of_mutating_cards() {
    cr!("202.3c", "713.5c", "731.2a", "702.140d");
    for on_top in [false, true] {
        let mut t = TestGame::new(2);
        let rats = t.exile(P0, "Graf Rats");
        let scavengers = t.exile(P0, "Midnight Scavengers");
        let host = card("Chittering Host");
        let host = merge::meld(&mut t.g, rats, scavengers, host, P0).unwrap();
        t.settle();
        t.resolve_all();
        assert_eq!(t.g.mana_value_of(host), 7);
        mutate_with(&mut t, P0, "Gemrazer", host, on_top);
        // {1}{B} and {4}{B}, or {3}{G}.
        assert_eq!(t.g.mana_value_of(host), if on_top { 4 } else { 7 });
        assert_eq!(t.obj(host).chars.abilities.len(), 7);
        // "Whenever this creature mutates, exile cards from the top of your library until you
        // exile X permanent cards, where X is the number of times this creature has mutated.
        // Put those permanent cards onto the battlefield."
        for name in ["Hill Giant", "Memnite", "Shock", "Forest"] {
            t.library_top(P0, name);
        }
        let starrix = t.hand(P0, "Auspicious Starrix");
        t.g.players[0].mana_pool.add_type(ManaType::G, 6);
        t.cast(P0, starrix)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(host)
            .go();
        t.answer(
            P0,
            DecisionKind::Option,
            Answer::Index(usize::from(!on_top)),
        );
        t.resolve();
        t.resolve_all();
        assert_eq!(t.g.mana_value_of(host), if on_top { 5 } else { 7 });
        for (name, there) in [("Forest", true), ("Memnite", true), ("Hill Giant", false)] {
            assert_eq!(!t.named_on_battlefield(name).is_empty(), there, "{name}");
        }
        assert!(t.in_exile("Shock"));
        // It leaves as four cards.
        run(
            &mut t,
            P1,
            Effect::Destroy {
                what: Sel::Target(0),
                no_regen: false,
            },
            &[host],
        );
        for name in [
            "Graf Rats",
            "Midnight Scavengers",
            "Gemrazer",
            "Auspicious Starrix",
        ] {
            assert!(t.in_graveyard(P0, name), "{name}");
        }
        assert_eq!(t.zone(host), Zone::Graveyard(P0));
    }
}

/// A judge's answers (a tournament report of June 6, 2025,
/// https://blogs.magicjudges.org/tobireports/2025/06/06/2025-05-10-face-to-face-tour-stop-winnipeg/)
/// on Cloudpiercer ("Reach; Whenever this creature mutates, you may discard a card. If you do,
/// draw a card.") put under a Shifting Woodland that its delirium ability has made a copy of
/// Storm Crow until end of turn: the Crow gets reach and the discard ability; the land has them
/// too once the copy effect has ended; and a later copy effect overwrites them.
#[test]
fn a_creature_under_a_land_that_is_a_creature_as_a_copy() {
    cr!("731.2a", "613.2a", "702.140a", "702.140e", "731.2c", "514.2");
    interp!("merging-adds-to-what-an-earlier-copy-effect-made");
    let mut t = TestGame::new(2);
    let woodland = t.battlefield(P0, "Shifting Woodland");
    let crow = t.graveyard(P0, "Storm Crow");
    for name in ["Shock", "Divination", "Memnite"] {
        t.graveyard(P0, name);
    }
    // Its only activated ability that has a target: "{2}{G}{G}: This land becomes a copy of
    // target permanent card in your graveyard until end of turn."
    let becomes_a_crow = |t: &mut TestGame| {
        t.g.players[0].mana_pool.add_type(ManaType::G, 4);
        t.activate(P0, woodland, 1, &[Entity::Object(crow)])
            .unwrap();
        t.resolve_all();
        assert_eq!(looks(t, woodland), expect("Storm Crow", (1, 2), &[Flying]));
        assert_eq!(t.obj(woodland).chars.abilities.len(), 1);
    };
    becomes_a_crow(&mut t);
    let discarded = t.hand(P0, "Hill Giant");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    mutate_with(&mut t, P0, "Cloudpiercer", woodland, false);
    let crow_with_reach = expect("Storm Crow", (1, 2), &[Flying, Reach]);
    assert_eq!(looks(&t, woodland), crow_with_reach);
    assert_eq!(t.obj(woodland).chars.abilities.len(), 4);
    assert_eq!(t.zone(discarded), Zone::Graveyard(P0));
    assert_eq!(t.hand_size(P0), hand);
    t.advance_to(P1, Step::Upkeep);
    let o = t.obj(woodland);
    assert_eq!(o.chars.name.as_str(), "Shifting Woodland");
    assert!(o.is(CardType::Land) && !o.is(CardType::Creature));
    assert!(o.has_keyword(Reach) && !o.has_keyword(Flying));
    // The land's three and Cloudpiercer's.
    assert_eq!(o.chars.abilities.len(), 6);
    becomes_a_crow(&mut t);
}

/// The exceptions a double-faced token was made with belong to each of its faces (707.8a,
/// 707.9b), so to the component it is once something has merged with it: Gemrazer on top of a
/// 1/1 copy of Screeching Bat is 4/4, and under it the token is 1/1 with either face up.
#[test]
fn a_token_made_with_exceptions_keeps_them_to_itself_as_a_component() {
    cr!("731.2a", "731.2i", "613.2a", "707.8a", "707.9b", "707.9d");
    interp!("merging-adds-to-what-an-earlier-copy-effect-made");
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let bat = t.battlefield(P0, "Screeching Bat");
        let one = || Some(Value::c(1));
        let token = token_copy_except(&mut t, P0, bat, vec![Modification::SetPT(one(), one())]);
        assert_eq!(
            looks(&t, token),
            expect("Screeching Bat", (1, 1), &[Flying])
        );
        mutate_with(&mut t, P0, "Gemrazer", token, on_top);
        let sides = [
            ("Screeching Bat", &[Flying, Reach, Trample][..]),
            ("Stalking Vampire", &[Reach, Trample][..]),
        ];
        for (n, (name, keywords)) in sides.into_iter().enumerate() {
            if n == 1 {
                let what = Sel::Target(0);
                run(&mut t, P0, Effect::Transform { what }, &[token]);
            }
            let (name, pt) = if on_top {
                ("Gemrazer", (4, 4))
            } else {
                (name, (1, 1))
            };
            let copy = token_copy(&mut t, P1, token);
            for id in [token, copy] {
                assert_eq!(looks(&t, id), expect(name, pt, keywords), "{on_top}");
            }
        }
    }
}
