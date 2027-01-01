//! Tokens that are turned face down. Every permanent is face up or face down (CR 110.5), whether
//! a card or a token represents it, and turned face up again a token has the characteristics it
//! was created with (CR 708.8).

use crate::r730_merging::mutate_with;
use mtg_engine::ability::*;
use mtg_engine::decision::{Action, Decision, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn turn_up(id: ObjectId) -> Action {
    Action::Special(SpecialAction::TurnFaceUp { obj: id })
}

fn can_turn_up(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    t.g.legal_actions(p).contains(&turn_up(id))
}

/// `p` casts `name`, an instant, at `target` if it has one, and it resolves.
fn cast(t: &mut TestGame, p: PlayerId, name: &str, lands: (&str, usize), target: Option<ObjectId>) {
    t.lands(p, lands.0, lands.1);
    let card = t.hand(p, name);
    t.g.turn.priority = Some(p);
    let c = t.cast(p, card);
    match target {
        Some(x) => c.target(x).go(),
        None => c.go(),
    };
    t.resolve_all();
}

/// The name, the power and toughness, and whether it's a token.
fn looks(t: &mut TestGame, id: ObjectId) -> (String, (i32, i32), bool) {
    t.g.recompute();
    let o = t.obj_now(id);
    (o.chars.name.to_string(), t.pt(id), o.is_token())
}

fn new_token(t: &TestGame, before: &[ObjectId]) -> ObjectId {
    let tokens = t.g.permanents().filter(|o| o.is_token());
    let mut new = tokens.map(|o| o.id).filter(|id| !before.contains(id));
    new.next().expect("a token")
}

/// A token that's a copy of a creature with morph has morph, so its controller may turn it face
/// up for that cost.
#[test]
fn a_token_copy_of_a_morph_creature_is_turned_face_up_for_its_morph_cost() {
    cr!("110.5", "702.37e", "708.2a", "708.8", "707.2");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // "First strike; Morph {1}{R}{R}", a 3/1.
    let craghorn = t.battlefield(P0, "Battering Craghorn");
    cast(
        &mut t,
        P0,
        "Cackling Counterpart",
        ("Island", 3),
        Some(craghorn),
    );
    let token = new_token(&t, &[]);
    let copy = ("Battering Craghorn".to_string(), (3, 1), true);
    assert_eq!(looks(&mut t, token), copy);
    // "Turn target creature with a morph ability face down."
    cast(&mut t, P1, "Backslide", ("Island", 2), Some(token));
    assert!(t.obj(token).face_down);
    assert_eq!(looks(&mut t, token), (String::new(), (2, 2), true));
    assert!(!can_turn_up(&mut t, P0, token), "no mana for it");
    t.lands(P0, "Mountain", 3);
    assert!(can_turn_up(&mut t, P0, token));
    assert!(!can_turn_up(&mut t, P1, token), "not P1's");
    t.g.turn.priority = Some(P0);
    t.g.perform_action(P0, turn_up(token)).expect("turned up");
    assert!(!t.obj(token).face_down);
    assert_eq!(looks(&mut t, token), copy);
    assert!(t.obj(token).has_keyword(KeywordKind::FirstStrike));
    let untapped = |o: &&object::GameObject| o.chars.name == "Mountain" && !o.tapped;
    assert_eq!(t.g.permanents().filter(untapped).count(), 0);
}

/// A token without such an ability, which only an effect can turn face up.
#[test]
fn an_effect_turns_a_face_down_token_face_up() {
    cr!("110.5", "708.2a", "708.8", "111.3");
    ruling!(
        "Cyber Conversion",
        "If, for any reason, the face-down creature is turned face up, the effect making it a Cyberman ends."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    // "Create two 1/1 white Soldier creature tokens."
    cast(&mut t, P1, "Raise the Alarm", ("Plains", 2), None);
    let soldier = new_token(&t, &[]);
    let (name, pt, token) = looks(&mut t, soldier);
    assert_eq!((pt, token), ((1, 1), true));
    // "Turn target creature face down. It's a 2/2 Cyberman artifact creature."
    cast(&mut t, P0, "Cyber Conversion", ("Island", 2), Some(soldier));
    assert_eq!(looks(&mut t, soldier), (String::new(), (2, 2), true));
    assert!(t.obj(soldier).chars.has_subtype("Cyberman"));
    t.lands(P1, "Plains", 9);
    assert!(!can_turn_up(&mut t, P1, soldier));
    // "Turn target face-down creature an opponent controls face up."
    cast(&mut t, P0, "Break Open", ("Mountain", 2), Some(soldier));
    assert!(!t.obj(soldier).face_down);
    assert_eq!(looks(&mut t, soldier), (name, (1, 1), true));
    assert!(t.obj(soldier).chars.has_subtype("Soldier"));
    assert!(!t.obj(soldier).chars.has_subtype("Cyberman"));
}

/// The topmost component of a merged permanent is a token: the permanent is one (731.2d), and
/// turned face down and up it's as it was (731.2f).
#[test]
fn a_merged_permanent_with_a_token_on_top_is_turned_face_down_and_up() {
    cr!("110.5", "731.2d", "731.2f", "708.8");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let craghorn = t.battlefield(P0, "Battering Craghorn");
    cast(
        &mut t,
        P0,
        "Cackling Counterpart",
        ("Island", 3),
        Some(craghorn),
    );
    let token = new_token(&t, &[]);
    mutate_with(&mut t, P0, "Gemrazer", token, false);
    let merged = ("Battering Craghorn".to_string(), (3, 1), true);
    assert_eq!(looks(&mut t, token), merged);
    cast(&mut t, P1, "Backslide", ("Island", 2), Some(token));
    assert_eq!(looks(&mut t, token), (String::new(), (2, 2), true));
    assert!(!t.obj(token).has_keyword(KeywordKind::Reach));
    t.lands(P0, "Mountain", 3);
    assert!(can_turn_up(&mut t, P0, token));
    t.g.perform_action(P0, turn_up(token)).expect("turned up");
    assert_eq!(looks(&mut t, token), merged);
    for k in [
        KeywordKind::FirstStrike,
        KeywordKind::Reach,
        KeywordKind::Trample,
    ] {
        assert!(t.obj(token).has_keyword(k), "{k:?}");
    }
    let components = merge::physical_components(&t.g, token);
    assert!(components.iter().all(|c| !t.g.obj(*c).face_down));
}

/// Hauntwoods Shrieker: "{1}{G}: Reveal target face-down permanent. If it's a creature card, you
/// may turn it face up." A token isn't a card, whatever it's a copy of.
#[test]
fn a_face_down_token_isnt_a_creature_card() {
    cr!("108.2b", "111.6", "708.12");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let shrieker = t.battlefield(P0, "Hauntwoods Shrieker");
    let craghorn = t.battlefield(P0, "Battering Craghorn");
    cast(
        &mut t,
        P0,
        "Cackling Counterpart",
        ("Island", 3),
        Some(craghorn),
    );
    let token = new_token(&t, &[]);
    for (permanent, is_card) in [(token, false), (craghorn, true)] {
        cast(&mut t, P1, "Backslide", ("Island", 2), Some(permanent));
        assert!(t.obj(permanent).face_down);
        t.lands(P0, "Forest", 2);
        if is_card {
            t.answer_yes(P0, true);
        }
        let from = t.asked().len();
        t.g.turn.priority = Some(P0);
        t.activate(P0, shrieker, 0, &[Entity::Object(permanent)])
            .expect("activate Hauntwoods Shrieker");
        t.resolve_all();
        let whether = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
        let asked = t.asked()[from..].iter().filter(whether).count();
        assert_eq!(asked, usize::from(is_card));
        assert_eq!(t.obj(permanent).face_down, !is_card);
    }
}

/// What a face-down token would be face up is what it was created as, not the card of what it's a
/// copy of: a copy of a Clone that's a copy of Battering Craghorn is a Craghorn.
#[test]
fn a_face_down_copy_of_a_clone_is_what_the_clone_was_a_copy_of() {
    cr!("707.3", "702.37e", "708.8", "708.12");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let craghorn = t.battlefield(P1, "Battering Craghorn");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(craghorn)]);
    let clone = t.enter(P0, "Clone");
    let copied = ("Battering Craghorn".to_string(), (3, 1));
    let (name, pt, is_token) = looks(&mut t, clone);
    assert_eq!(((name, pt), is_token), (copied.clone(), false));
    cast(
        &mut t,
        P0,
        "Cackling Counterpart",
        ("Island", 3),
        Some(clone),
    );
    let token = new_token(&t, &[]);
    for creature in [clone, craghorn] {
        cast(&mut t, P1, "Doom Blade", ("Swamp", 2), Some(creature));
        assert!(!t.on_battlefield(creature));
    }
    cast(&mut t, P1, "Backslide", ("Island", 2), Some(token));
    assert!(t.obj(token).face_down);
    let revealed = facedown::revealed_characteristics(&t.g, token);
    assert_eq!(revealed.name, "Battering Craghorn");
    t.lands(P0, "Mountain", 3);
    assert!(can_turn_up(&mut t, P0, token));
    t.g.perform_action(P0, turn_up(token)).expect("turned up");
    let (name, pt, is_token) = looks(&mut t, token);
    assert_eq!(((name, pt), is_token), (copied, true));
}

/// `p` casts `name` face down for its `kind` cost of {3}.
fn cast_face_down(t: &mut TestGame, p: PlayerId, name: &str, kind: KeywordKind) -> ObjectId {
    t.lands(p, "Plains", 3);
    let card = t.hand(p, name);
    t.g.turn.priority = Some(p);
    t.cast(p, card).method(CastMethod::FaceDown(kind)).go()
}

/// P0 copies the spell with Lithoform Engine: "{4}, {T}: Copy target permanent spell you
/// control." Returns the copy.
fn copy_it(t: &mut TestGame, spell: ObjectId) -> ObjectId {
    let engine = t.battlefield(P0, "Lithoform Engine");
    t.lands(P0, "Plains", 4);
    t.g.turn.priority = Some(P0);
    t.activate(P0, engine, 2, &[Entity::Object(spell)])
        .expect("activate Lithoform Engine");
    t.resolve();
    let copy = *t.g.stack.last().unwrap();
    assert_ne!(copy, spell);
    copy
}

/// A copy of a face-down creature spell has what's listed for that spell, a 2/2 without a name
/// or creature types (and with ward {2} if it was cast for a disguise cost), but it's face up, and
/// so is the token it becomes. So is a copy of the copy.
#[test]
fn a_copy_of_a_face_down_spell_is_a_face_up_2_2() {
    cr!("707.2", "707.10f", "708.2", "702.37c", "702.168a");
    interp!("a-copy-of-a-face-down-spell-is-face-up");
    for (name, kind) in [
        ("Battering Craghorn", KeywordKind::Morph),
        ("Dog Walker", KeywordKind::Disguise),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let spell = cast_face_down(&mut t, P0, name, kind);
        let first = copy_it(&mut t, spell);
        let second = copy::copy_spell(&mut t.g, first, P0, false).expect("a copy of the copy");
        let texts = |o: &object::GameObject| -> Vec<_> {
            o.chars.abilities.iter().map(|a| a.text.clone()).collect()
        };
        // None, or ward {2}.
        let abilities = texts(t.obj(spell));
        let ward = usize::from(kind == KeywordKind::Disguise);
        assert_eq!(abilities.is_empty(), ward == 0);
        let listed = |o: &object::GameObject, face_down: bool| {
            let c = &o.chars;
            assert_eq!(o.face_down, face_down, "{name}");
            assert_eq!(
                (c.name.as_str(), c.power, c.toughness),
                ("", Some(2), Some(2))
            );
            assert!(c.is_creature() && c.subtypes.is_empty());
            assert_eq!(c.colors, types::ColorSet::NONE);
            assert!(c.mana_cost.is_none());
            assert_eq!(texts(o), abilities);
            assert_eq!(c.keywords().count(), ward);
            assert_eq!(c.keywords_of(KeywordKind::Ward).count(), ward);
        };
        listed(t.obj(spell), true);
        for copy in [first, second] {
            listed(t.obj(copy), false);
        }
        t.resolve_all();
        let permanents = [spell, first, second].map(|s| t.g.current(s));
        for (id, is_card) in permanents.into_iter().zip([true, false, false]) {
            assert!(t.on_battlefield(id));
            assert_eq!(t.obj(id).is_token(), !is_card);
            listed(t.obj(id), is_card);
        }
    }
}

/// Salinae, the Ocean Mother: "Whenever you cast an artifact or creature spell, copy it, except
/// the copy is a 1/1 Fish creature in addition to its other types."
#[test]
fn a_copy_of_a_face_down_spell_has_the_exceptions_of_the_copy_effect() {
    cr!("707.9b", "707.10f", "708.2");
    interp!("a-copy-of-a-face-down-spell-is-face-up");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Salinae, the Ocean Mother");
    let spell = cast_face_down(&mut t, P0, "Battering Craghorn", KeywordKind::Morph);
    t.resolve_all();
    let craghorn = t.g.current(spell);
    assert!(t.obj(craghorn).face_down);
    assert_eq!(looks(&mut t, craghorn), (String::new(), (2, 2), false));
    let token = new_token(&t, &[]);
    assert!(!t.obj(token).face_down);
    assert_eq!(looks(&mut t, token), (String::new(), (1, 1), true));
    assert!(t.obj(token).chars.has_subtype("Fish"));
}

/// Turned face down later, the token the copy became has no morph cost it would have face up,
/// unlike the card whose spell was copied.
#[test]
fn a_token_from_a_copied_face_down_spell_has_no_morph_cost() {
    cr!("707.2", "702.37e", "708.8");
    interp!("a-copy-of-a-face-down-spell-is-face-up");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let spell = cast_face_down(&mut t, P0, "Battering Craghorn", KeywordKind::Morph);
    let copy = copy_it(&mut t, spell);
    t.resolve_all();
    let (craghorn, token) = (t.g.current(spell), t.g.current(copy));
    cast(&mut t, P1, "Cyber Conversion", ("Island", 2), Some(token));
    assert!(t.obj(token).face_down && t.obj(craghorn).face_down);
    let revealed = facedown::revealed_characteristics(&t.g, token);
    assert_eq!(revealed.name, "");
    t.lands(P0, "Mountain", 3);
    assert!(can_turn_up(&mut t, P0, craghorn));
    assert!(!can_turn_up(&mut t, P0, token));
    // "Turn target face-down creature an opponent controls face up."
    cast(&mut t, P1, "Break Open", ("Mountain", 2), Some(token));
    assert!(!t.obj(token).face_down);
    assert_eq!(looks(&mut t, token), (String::new(), (2, 2), true));
}
