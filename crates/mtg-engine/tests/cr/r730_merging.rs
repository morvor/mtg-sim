//! CR 731: merging with permanents (see also keywords/k702_140_mutate.rs).

use super::r105_util::card_from_text;
use super::r609_common::{activated, permanent, target_creature};
use mtg_engine::ability::*;
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::facedown;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::bending::AIRBEND_METHOD;
use mtg_engine::mana::ManaType;
use mtg_engine::merge;
use mtg_engine::object::*;
use mtg_engine::replacement::TokenCreate;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use smol_str::SmolStr;
use std::sync::Arc;

const MUTATE: CastMethod = CastMethod::Keyword(KeywordKind::Mutate);

/// `p` casts Gemrazer ("Reach, trample; Mutate {1}{G}{G}; Whenever this creature mutates,
/// destroy target artifact or enchantment an opponent controls.") for its mutate cost
/// onto `target`, on top (`on_top`) or under, and it resolves.
fn mutate_gemrazer(t: &mut TestGame, p: PlayerId, target: ObjectId, on_top: bool) {
    mutate_with(t, p, "Gemrazer", target, on_top);
}

/// `p` casts a mutating creature card (Gemrazer, Auspicious Starrix or Dreamtail Heron:
/// "Flying; Mutate {3}{U}; Whenever this creature mutates, draw a card.") for its mutate cost
/// onto `target`, and it resolves.
pub fn mutate_with(t: &mut TestGame, p: PlayerId, name: &str, target: ObjectId, on_top: bool) {
    let gem = t.hand(p, name);
    let (colored, ty, generic) = match name {
        "Auspicious Starrix" => (1, ManaType::G, 5),
        "Dreamtail Heron" => (1, ManaType::U, 3),
        "Cloudpiercer" => (1, ManaType::R, 3),
        _ => (2, ManaType::G, 1),
    };
    t.g.players[p.idx()].mana_pool.add_type(ty, colored);
    t.g.players[p.idx()]
        .mana_pool
        .add_type(ManaType::C, generic);
    t.g.turn.priority = Some(p);
    t.cast(p, gem).method(MUTATE).target(target).go();
    t.answer(
        p,
        DecisionKind::Option,
        Answer::Index(if on_top { 0 } else { 1 }),
    );
    t.resolve();
    // (Its mutate trigger has no target.)
    t.resolve_all();
}

/// A 1/1 Soldier creature token for `p`.
pub fn soldier_token(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let chars = Characteristics {
        name: SmolStr::new("Soldier"),
        card_types: CardTypeSet::single(CardType::Creature),
        subtypes: std::iter::once(SmolStr::new("Soldier").into()).collect(),
        power: Some(1),
        toughness: Some(1),
        rules_text: Arc::from(""),
        ..Default::default()
    };
    let spec = TokenCreate {
        chars,
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let made = t.g.create_tokens(p, spec, 1, None);
    t.g.objects[made[0].0 as usize].summoning_sick = false;
    made[0]
}

fn component_faces_down(t: &TestGame, id: ObjectId) -> Vec<bool> {
    merge::physical_components(&t.g, id)
        .iter()
        .map(|c| t.g.obj(*c).face_down)
        .collect()
}

#[test]
fn mutate_merges_an_object_with_a_permanent() {
    cr!("731.1", "731.2");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mutate_gemrazer(&mut t, P0, bears, false);
    // One permanent, represented by both cards.
    assert_eq!(
        t.g.battlefield
            .iter()
            .filter(|x| t.g.obj(**x).is_creature())
            .count(),
        1
    );
    assert!(merge::is_merged(&t.g, bears));
    assert_eq!(merge::physical_components(&t.g, bears).len(), 2);
}

#[test]
fn a_merged_permanent_is_a_token_only_if_its_topmost_component_is() {
    cr!("731.2d");
    let mut t = TestGame::new(2);
    let under = soldier_token(&mut t, P0);
    mutate_gemrazer(&mut t, P0, under, true);
    assert!(!t.g.obj(under).is_token());
    assert_eq!(t.g.obj(under).chars.name, "Gemrazer");
    let over = soldier_token(&mut t, P0);
    mutate_gemrazer(&mut t, P0, over, false);
    assert!(t.g.obj(over).is_token());
    assert_eq!(t.g.obj(over).chars.name, "Soldier");
    // As it dies, the token component ceases to exist; the card is in the graveyard.
    t.g.move_object(over, Zone::Graveyard(P0), MoveCause::Destroy, None);
    t.settle();
    assert!(t.in_graveyard(P0, "Gemrazer"));
    assert_eq!(t.graveyard_size(P0), 1);
}

#[test]
fn a_mixed_merged_permanent_is_face_up_or_face_down_as_its_topmost_component() {
    cr!("731.2e");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(facedown::turn_face_down(&mut t.g, bears));
    let events = t.g.turn_events.len();
    // A face-up object merged on top: the permanent is face up, but it wasn't "turned
    // face up".
    mutate_gemrazer(&mut t, P0, bears, true);
    assert!(!t.g.obj(bears).face_down);
    assert_eq!(t.g.obj(bears).chars.name, "Gemrazer");
    assert_eq!(component_faces_down(&t, bears), vec![false, true]);
    assert!(!t.g.turn_events[events..]
        .iter()
        .any(|e| matches!(e, Event::TurnedFaceUp { .. })));
    // Merged under a face-down permanent, the permanent stays face down.
    let other = t.battlefield(P0, "Hill Giant");
    assert!(facedown::turn_face_down(&mut t.g, other));
    mutate_gemrazer(&mut t, P0, other, false);
    assert!(t.g.obj(other).face_down);
    assert_eq!(t.pt(other), (2, 2));
    assert_eq!(component_faces_down(&t, other), vec![true, false]);
}

#[test]
fn turning_a_merged_permanent_face_down_or_up_turns_each_component() {
    cr!("731.2f");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mutate_gemrazer(&mut t, P0, bears, true);
    assert!(facedown::turn_face_down(&mut t.g, bears));
    t.g.recompute();
    assert_eq!(component_faces_down(&t, bears), vec![true, true]);
    assert_eq!(t.pt(bears), (2, 2));
    assert!(t.g.obj(bears).chars.name.is_empty());
    assert!(facedown::turn_face_up(&mut t.g, bears, false));
    t.g.recompute();
    assert_eq!(component_faces_down(&t, bears), vec![false, false]);
    assert_eq!(t.g.obj(bears).chars.name, "Gemrazer");
    // A face-down permanent with a face-up component under it: turning it face up turns
    // the face-down component face up.
    let giant = t.battlefield(P0, "Hill Giant");
    facedown::turn_face_down(&mut t.g, giant);
    mutate_gemrazer(&mut t, P0, giant, false);
    assert_eq!(component_faces_down(&t, giant), vec![true, false]);
    assert!(facedown::turn_face_up(&mut t.g, giant, false));
    t.g.recompute();
    assert_eq!(component_faces_down(&t, giant), vec![false, false]);
    assert_eq!(t.g.obj(giant).chars.name, "Hill Giant");
}

#[test]
fn a_morph_card_under_another_component_gives_the_face_down_permanent_its_morph_cost() {
    cr!("702.140e", "731.2f", "708.7");
    // Face up it would have all abilities of its components: Icefeather Aven's morph {1}{G}{U}
    // too.
    let up = |g: &Game, id| {
        let turn = decision::SpecialAction::TurnFaceUp { obj: id };
        keyword_impls::special_actions(g, P0).contains(&decision::Action::Special(turn))
    };
    for morph in [true, false] {
        let mut t = TestGame::new(2);
        let name = if morph {
            "Icefeather Aven"
        } else {
            "Grizzly Bears"
        };
        let host = t.battlefield(P0, name);
        mutate_gemrazer(&mut t, P0, host, true);
        assert!(facedown::turn_face_down(&mut t.g, host));
        t.g.recompute();
        assert!(!up(&t.g, host), "nothing to pay with");
        t.lands(P0, "Island", 1);
        t.lands(P0, "Forest", 2);
        t.g.recompute();
        t.g.turn.priority = Some(P0);
        assert_eq!(up(&t.g, host), morph);
    }
}

#[test]
fn a_face_down_merged_permanent_with_an_instant_card_cant_be_turned_face_up() {
    cr!("731.2g");
    let mut t = TestGame::new(2);
    // A manifested Lightning Bolt: a face-down 2/2.
    let bolt = t.battlefield(P0, "Lightning Bolt");
    t.g.objects[bolt.0 as usize].face_down = true;
    t.g.objects[bolt.0 as usize].choices.text = Some("Manifest".into());
    t.g.recompute();
    assert!(t.g.obj(bolt).is_creature());
    mutate_gemrazer(&mut t, P0, bolt, false);
    assert!(t.g.obj(bolt).face_down);
    let events = t.g.turn_events.len();
    // It would turn face up: it's revealed and stays face down; nothing that triggers on
    // turning face up triggers.
    assert!(!facedown::turn_face_up(&mut t.g, bolt, false));
    t.g.flush_events();
    assert!(t.g.obj(bolt).face_down);
    assert_eq!(component_faces_down(&t, bolt), vec![true, false]);
    let after = &t.g.turn_events[events..];
    assert!(!after
        .iter()
        .any(|e| matches!(e, Event::TurnedFaceUp { .. })));
    assert!(after
        .iter()
        .any(|e| matches!(e, Event::Custom { name, .. } if name == facedown::REVEALED)));
}

#[test]
fn transforming_a_merged_permanent_turns_its_double_faced_components() {
    cr!("731.2i");
    let mut t = TestGame::new(2);
    // Thraben Gargoyle (Defender; "{6}: Transform this creature.") // Stonewing
    // Antagonizer (Flying).
    let gargoyle = t.battlefield(P0, "Thraben Gargoyle");
    mutate_gemrazer(&mut t, P0, gargoyle, true);
    assert!(t.g.obj(gargoyle).has_keyword(KeywordKind::Defender));
    assert!(!t.g.obj(gargoyle).has_keyword(KeywordKind::Flying));
    // The merged permanent isn't a transformed or double-faced permanent, but its
    // Gargoyle component transforms.
    t.lands(P0, "Forest", 6);
    let uid =
        t.g.obj(gargoyle)
            .chars
            .abilities
            .iter()
            .find(|a| {
                matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_))
                    && a.text.contains("Transform")
            })
            .map(|a| a.uid)
            .expect("the Gargoyle's transform ability");
    t.g.turn.priority = Some(P0);
    t.g.activate_ability(P0, gargoyle, uid).expect("activate");
    t.resolve_all();
    assert_eq!(t.g.obj(gargoyle).chars.name, "Gemrazer");
    assert!(t.g.obj(gargoyle).has_keyword(KeywordKind::Flying));
    assert!(!t.g.obj(gargoyle).has_keyword(KeywordKind::Defender));
    assert!(t.g.obj(gargoyle).has_keyword(KeywordKind::Reach));
    let comps = merge::physical_components(&t.g, gargoyle);
    assert_eq!(t.g.obj(comps[1]).face, FaceState::Back);
    assert_eq!(t.g.obj(gargoyle).face, FaceState::Front);
}

#[test]
fn a_merged_permanent_keeps_its_timestamp_as_it_transforms() {
    cr!("613.7g", "731.2i");
    // Only a double-faced permanent receives a new one, and a merged permanent isn't one.
    for merged in [false, true] {
        let mut t = TestGame::new(2);
        let gargoyle = t.battlefield(P0, "Thraben Gargoyle");
        if merged {
            mutate_gemrazer(&mut t, P0, gargoyle, false);
        }
        let before = t.g.obj(gargoyle).timestamp;
        assert!(mtg_engine::dfc::transform(&mut t.g, gargoyle));
        t.g.recompute();
        assert_eq!(t.obj_now(gargoyle).chars.name, "Stonewing Antagonizer");
        assert_eq!(t.g.obj(gargoyle).timestamp == before, merged);
    }
}

#[test]
fn a_face_up_merged_permanent_with_a_double_faced_component_cant_be_turned_face_down() {
    cr!("731.2j");
    let mut t = TestGame::new(2);
    let gargoyle = t.battlefield(P0, "Thraben Gargoyle");
    mutate_gemrazer(&mut t, P0, gargoyle, true);
    assert!(!facedown::turn_face_down(&mut t.g, gargoyle));
    assert!(!t.g.obj(gargoyle).face_down);
    assert_eq!(t.g.obj(gargoyle).chars.name, "Gemrazer");
    assert_eq!(component_faces_down(&t, gargoyle), vec![false, false]);
}

/// A token that's a copy of Thraben Gargoyle (Cackling Counterpart, "Create a token that's a
/// copy of target creature you control."): a double-faced token (CR 707.8a).
fn gargoyle_token(t: &mut TestGame) -> ObjectId {
    let gargoyle = t.battlefield(P0, "Thraben Gargoyle");
    t.lands(P0, "Island", 3);
    let counterpart = t.hand(P0, "Cackling Counterpart");
    t.cast(P0, counterpart).target(gargoyle).go();
    t.resolve();
    let token = t
        .named_on_battlefield("Thraben Gargoyle")
        .into_iter()
        .find(|o| t.g.obj(*o).kind == ObjKind::Token)
        .expect("the token");
    token
}

/// Whether the permanent has an ability with `text` in it now.
fn has_ability(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    t.g.recompute();
    let abilities = &t.g.obj(id).chars.abilities;
    abilities.iter().any(|a| a.text.contains(text))
}

/// P0 has Cytoshape ("Choose a nonlegendary creature on the battlefield. Target creature becomes a
/// copy of that creature until end of turn.") make `what` a copy of `of`.
fn cytoshape(t: &mut TestGame, what: ObjectId, of: ObjectId) {
    t.lands(P0, "Forest", 2);
    t.lands(P0, "Island", 1);
    let card = t.hand(P0, "Cytoshape");
    t.cast(P0, card).target(what).go();
    t.answer_choose(P0, &[Entity::Object(of)]);
    t.resolve();
}

/// Merging is a copiable effect whose timestamp is the time the objects merged (CR 731.2a), so what
/// made the permanent a copy before, or a creature of the kind chosen as it entered (CR 613.2a), has
/// made it what it is as something merges with it. (The release notes of Ikoria, on
/// mutate, say so of copies too: Apr 10, 2020,
/// https://magic.wizards.com/en/news/feature/ikoria-lair-behemoths-and-commander-2020-edition-release-notes-2020-04-10.)
#[test]
fn a_copy_something_mutates_onto_is_merged_as_the_copy_it_is() {
    cr!("613.2a", "731.2a", "731.2d", "702.140e", "707.2");
    for (kind, on_top) in ["token", "Clone", "Primal Clay"]
        .into_iter()
        .flat_map(|kind| [(kind, true), (kind, false)])
    {
        let mut t = TestGame::new(2);
        // "When this creature enters, draw a card."
        let visionary = t.battlefield(P0, "Elvish Visionary");
        t.lands(P0, "Island", 4);
        let creature = match kind {
            "token" => {
                let card = t.hand(P0, "Cackling Counterpart");
                t.cast(P0, card).target(visionary).go();
                t.resolve_all();
                *t.named_on_battlefield("Elvish Visionary").last().unwrap()
            }
            "Clone" => {
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[Entity::Object(visionary)]);
                t.enter(P0, "Clone")
            }
            _ => {
                // "... a 2/2 artifact creature with flying ..."
                t.answer(P0, DecisionKind::Option, Answer::Index(1));
                t.enter(P0, "Primal Clay")
            }
        };
        t.resolve_all();
        let (name, pt, text) = match kind {
            "Primal Clay" => ("Primal Clay", (2, 2), "flying"),
            _ => ("Elvish Visionary", (1, 1), "draw a card"),
        };
        let what = format!("{kind}, on top: {on_top}");
        t.g.recompute();
        assert_eq!(t.g.obj(creature).chars.name, name, "{what}");
        assert_eq!(t.pt(creature), pt, "{what}");
        mutate_gemrazer(&mut t, P0, creature, on_top);
        t.g.recompute();
        let o = t.g.obj(creature);
        assert_eq!(o.is_token(), kind == "token" && !on_top, "{what}");
        let (now, now_pt) = if on_top {
            ("Gemrazer", (4, 4))
        } else {
            (name, pt)
        };
        assert_eq!(
            (o.chars.name.as_str(), t.pt(creature)),
            (now, now_pt),
            "{what}"
        );
        assert!(o.has_keyword(KeywordKind::Reach), "{what}");
        assert!(has_ability(&mut t, creature, "mutates"), "{what}");
        match text {
            "flying" => assert!(t.g.obj(creature).has_keyword(KeywordKind::Flying), "{what}"),
            _ => assert!(has_ability(&mut t, creature, text), "{what}"),
        }
        // Not the Clone's own ability.
        assert!(!has_ability(&mut t, creature, "as a copy"), "{what}");
        // A copy of the merged permanent has all that (CR 707.2).
        let bears = t.battlefield(P0, "Grizzly Bears");
        cytoshape(&mut t, bears, creature);
        t.g.recompute();
        let o = t.g.obj(bears);
        assert_eq!(
            (o.chars.name.as_str(), t.pt(bears)),
            (now, now_pt),
            "{what}"
        );
        assert!(o.has_keyword(KeywordKind::Reach), "{what}");
    }
}

/// The name, power and toughness of the permanent, and whether it has Gemrazer's reach and Elvish
/// Visionary's ability.
fn merged_state(t: &mut TestGame, id: ObjectId) -> (String, (i32, i32), bool, bool) {
    let reach = has_ability(t, id, "Reach");
    let draws = has_ability(t, id, "draw a card");
    (t.g.obj(id).chars.name.to_string(), t.pt(id), reach, draws)
}

/// A copy effect from before the merge goes on applying to what the permanent was, until it ends
/// (CR 731.2c); one from after the merge applies to the merged permanent.
#[test]
fn copy_effects_apply_before_or_after_the_merge_as_they_began_before_or_after_it() {
    cr!("613.2a", "731.2a", "731.2c", "514.2");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let visionary = t.battlefield(P0, "Elvish Visionary");
    let giant = t.battlefield(P0, "Hill Giant");
    cytoshape(&mut t, bears, visionary);
    mutate_gemrazer(&mut t, P0, bears, false);
    let state = merged_state(&mut t, bears);
    assert_eq!(state, ("Elvish Visionary".into(), (1, 1), true, true));
    // The whole permanent becomes a copy of the Giant, which has no abilities.
    cytoshape(&mut t, bears, giant);
    let state = merged_state(&mut t, bears);
    assert_eq!(state, ("Hill Giant".into(), (3, 3), false, false));
    t.advance_to(P1, Step::Upkeep);
    let state = merged_state(&mut t, bears);
    assert_eq!(state, ("Grizzly Bears".into(), (2, 2), true, false));
    // On top of a copy until end of turn: what it copied ends, the merge doesn't.
    t.advance_to(P0, Step::PrecombatMain);
    let other = t.battlefield(P0, "Grizzly Bears");
    cytoshape(&mut t, other, visionary);
    mutate_gemrazer(&mut t, P0, other, true);
    let state = merged_state(&mut t, other);
    assert_eq!(state, ("Gemrazer".into(), (4, 4), true, true));
    t.advance_to(P1, Step::Upkeep);
    let state = merged_state(&mut t, other);
    assert_eq!(state, ("Gemrazer".into(), (4, 4), true, false));
}

/// The same with the copy effect of a static ability, Metamorphic Alteration's: "As this Aura
/// enters, choose a creature. Enchanted creature is a copy of the chosen creature."
#[test]
fn an_auras_copy_effect_applies_before_a_later_merge() {
    cr!("613.2a", "613.7a", "731.2a");
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let visionary = t.battlefield(P0, "Elvish Visionary");
        t.lands(P0, "Island", 2);
        let aura = t.hand(P0, "Metamorphic Alteration");
        t.answer_choose(P0, &[Entity::Object(visionary)]);
        let aura = t.cast(P0, aura).target(bears).go();
        t.resolve();
        let copy = merged_state(&mut t, bears);
        assert_eq!(copy, ("Elvish Visionary".into(), (1, 1), false, true));
        mutate_gemrazer(&mut t, P0, bears, on_top);
        let (merged, without) = if on_top {
            (("Gemrazer", (4, 4)), ("Gemrazer", (4, 4)))
        } else {
            (("Elvish Visionary", (1, 1)), ("Grizzly Bears", (2, 2)))
        };
        let state = merged_state(&mut t, bears);
        assert_eq!(state, (merged.0.into(), merged.1, true, true));
        let aura = t.g.current(aura);
        t.g.destroy(aura, None);
        let state = merged_state(&mut t, bears);
        assert_eq!(state, (without.0.into(), without.1, true, false));
    }
}

#[test]
fn a_double_faced_token_component_keeps_a_merged_permanent_face_up() {
    // Ixidron: "As this creature enters, turn all other nontoken creatures face down." With
    // Gemrazer on top the merged permanent isn't a token (731.2d), but its other component
    // is a double-faced token.
    cr!("731.2d", "731.2j", "712.13", "707.8a");
    let mut t = TestGame::new(2);
    let token = gargoyle_token(&mut t);
    mutate_gemrazer(&mut t, P0, token, true);
    assert_ne!(t.g.obj(token).kind, ObjKind::Token);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ixidron = t.hand(P0, "Ixidron");
    t.lands(P0, "Island", 5);
    t.cast(P0, ixidron).go();
    t.resolve();
    assert!(t.g.obj(bears).face_down);
    assert!(!t.g.obj(token).face_down, "{}", t.dump_log());
    assert_eq!(t.g.obj(token).chars.name, "Gemrazer");
    // Nor under Gemrazer.
    let token = gargoyle_token(&mut t);
    mutate_gemrazer(&mut t, P0, token, false);
    assert_eq!(t.g.obj(token).chars.name, "Thraben Gargoyle");
    assert!(!facedown::turn_face_down(&mut t.g, token));
    assert_eq!(component_faces_down(&t, token), vec![false, false]);
}

#[test]
fn a_double_faced_token_component_transforms_and_keeps_its_face() {
    cr!("731.2a", "731.2i", "707.8a");
    let mut t = TestGame::new(2);
    let token = gargoyle_token(&mut t);
    // Merged with its back face up, Stonewing Antagonizer (Flying).
    assert!(mtg_engine::dfc::transform(&mut t.g, token));
    mutate_gemrazer(&mut t, P0, token, true);
    t.g.recompute();
    let has = |t: &TestGame, k| t.g.obj(token).has_keyword(k);
    assert_eq!(t.g.obj(token).chars.name, "Gemrazer");
    assert!(has(&t, KeywordKind::Flying) && !has(&t, KeywordKind::Defender));
    // Transforming the merged permanent turns the token's front face up (Defender).
    assert!(mtg_engine::dfc::transform(&mut t.g, token));
    t.g.recompute();
    assert_eq!(t.g.obj(token).chars.name, "Gemrazer");
    assert!(!has(&t, KeywordKind::Flying) && has(&t, KeywordKind::Defender));
    // As the topmost component, the token's face that's up is what the permanent is.
    let token = gargoyle_token(&mut t);
    mutate_gemrazer(&mut t, P0, token, false);
    assert!(mtg_engine::dfc::transform(&mut t.g, token));
    t.g.recompute();
    assert_eq!(t.g.obj(token).chars.name, "Stonewing Antagonizer");
    assert_eq!(t.g.obj(token).kind, ObjKind::Token);
    // It leaves as both: the token ceases to exist, Gemrazer goes to its owner's graveyard.
    t.g.destroy(token, None);
    t.settle();
    let names: Vec<_> =
        t.g.player(P0)
            .graveyard
            .iter()
            .map(|c| t.g.obj(*c).chars.name.to_string())
            .collect();
    assert_eq!(names.iter().filter(|n| *n == "Gemrazer").count(), 1);
    assert!(!names
        .iter()
        .any(|n| n.contains("Gargoyle") || n.contains("Stonewing")));
}

#[test]
fn a_merged_permanent_with_a_meld_card_component_cant_be_turned_face_down() {
    // 713.7: "Meld cards on the battlefield can't be turned face down." A meld card under
    // the creature that mutated onto it is still on the battlefield, as part of the merged
    // permanent: nothing happens. Without one, the merged permanent turns face down.
    cr!("713.7", "731.2f");
    interp!("meld-component-of-a-merged-permanent-is-on-the-battlefield");
    let mut t = TestGame::new(2);
    let rats = t.battlefield(P0, "Graf Rats");
    mutate_gemrazer(&mut t, P0, rats, true);
    assert_eq!(t.g.obj(rats).chars.name, "Gemrazer");
    assert!(!facedown::turn_face_down(&mut t.g, rats));
    assert!(!t.g.obj(rats).face_down);
    assert_eq!(t.g.obj(rats).chars.name, "Gemrazer");
    assert_eq!(component_faces_down(&t, rats), vec![false, false]);
    // Under it too.
    let rats = t.battlefield(P0, "Graf Rats");
    mutate_gemrazer(&mut t, P0, rats, false);
    assert_eq!(t.g.obj(rats).chars.name, "Graf Rats");
    assert!(!facedown::turn_face_down(&mut t.g, rats));
    assert!(!t.g.obj(rats).face_down);
    // A merged permanent with no meld or double-faced component turns face down.
    let bears = t.battlefield(P0, "Grizzly Bears");
    mutate_gemrazer(&mut t, P0, bears, true);
    assert!(facedown::turn_face_down(&mut t.g, bears));
    assert!(t.g.obj(bears).face_down);
    assert_eq!(component_faces_down(&t, bears), vec![true, true]);
}

#[test]
fn its_owner_arranges_the_cards_of_a_merged_permanent_put_into_a_graveyard_or_library() {
    cr!("731.3a");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mutate_gemrazer(&mut t, P0, bears, true);
    // Gemrazer is on top; its owner puts the Bears into the graveyard first.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.g.move_object(bears, Zone::Graveyard(P0), MoveCause::Destroy, None);
    let yard: Vec<String> =
        t.g.player(P0)
            .graveyard
            .iter()
            .map(|c| t.g.obj(*c).chars.name.to_string())
            .collect();
    assert_eq!(yard, vec!["Grizzly Bears", "Gemrazer"]);
    // On top of the library: the owner arranges them there too.
    let giant = t.battlefield(P0, "Hill Giant");
    mutate_gemrazer(&mut t, P0, giant, false);
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1]));
    t.g.move_object(giant, Zone::Library(P0), MoveCause::Effect, None);
    let lib = &t.g.player(P0).library;
    let top2: Vec<String> = lib[lib.len() - 2..]
        .iter()
        .map(|c| t.g.obj(*c).chars.name.to_string())
        .collect();
    assert_eq!(top2, vec!["Hill Giant", "Gemrazer"]);
}

#[test]
fn the_player_exiling_a_merged_permanent_orders_the_cards_timestamps() {
    cr!("731.3b");
    ruling!(
        "Duplicant",
        "If a melded permanent or a merged permanent is exiled by Duplicant's triggered ability, that ability's controller chooses the relative timestamp of the exiled cards."
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    let bears = t.battlefield(P1, "Grizzly Bears");
    mutate_gemrazer(&mut t, P1, bears, true);
    // P0 exiles P1's merged permanent and chooses that Gemrazer gets the earlier
    // timestamp.
    t.lands(P0, "Plains", 1);
    let swords = t.hand(P0, "Swords to Plowshares");
    t.cast(P0, swords).target(bears).go();
    let asked_before = t.asked().len();
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.resolve_all();
    let order_asked: Vec<PlayerId> = t.asked()[asked_before..]
        .iter()
        .filter(|(_, d)| matches!(d, Decision::Order { .. }))
        .map(|(p, _)| *p)
        .collect();
    assert_eq!(order_asked, vec![P0]);
    let ts = |name: &str| t.g.obj(t.g.find_in_zone(Zone::Exile, name)[0]).timestamp;
    assert!(ts("Grizzly Bears") < ts("Gemrazer"));
    // The other order.
    let mut t2 = TestGame::new(2);
    t2.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    let bears = t2.battlefield(P1, "Grizzly Bears");
    mutate_gemrazer(&mut t2, P1, bears, true);
    t2.lands(P0, "Plains", 1);
    let swords = t2.hand(P0, "Swords to Plowshares");
    t2.cast(P0, swords).target(bears).go();
    t2.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1]));
    t2.resolve_all();
    let ts = |name: &str| t2.g.obj(t2.g.find_in_zone(Zone::Exile, name)[0]).timestamp;
    assert!(ts("Gemrazer") < ts("Grizzly Bears"));
}

#[test]
fn an_effect_that_finds_the_new_object_finds_all_of_them() {
    cr!("731.3c");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    mutate_gemrazer(&mut t, P0, bears, true);
    // "Exile target creature you control, then return that card to the battlefield under
    // your control."
    t.lands(P0, "Plains", 1);
    let shift = t.hand(P0, "Cloudshift");
    t.cast(P0, shift).target(bears).go();
    t.resolve_all();
    // Both cards returned, as two permanents.
    assert_eq!(t.named_on_battlefield("Gemrazer").len(), 1);
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    assert!(t.g.exile.is_empty());
}

#[test]
fn a_replacement_effect_applied_to_a_merged_permanent_applies_to_all_its_components() {
    cr!("731.3d");
    let mut t = TestGame::new(2);
    // "If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel
    // Colossus and shuffle it into its owner's library instead."
    let colossus = t.battlefield(P0, "Darksteel Colossus");
    mutate_gemrazer(&mut t, P0, colossus, true);
    let lib = t.library_size(P0);
    t.g.sacrifice(colossus, P0);
    t.settle();
    assert_eq!(t.graveyard_size(P0), 0);
    assert_eq!(t.library_size(P0), lib + 2);
    assert!(t
        .g
        .battlefield
        .iter()
        .all(|x| t.g.obj(*x).owner != P0 || !t.g.obj(*x).is_creature()));
}

#[test]
fn each_card_a_merged_creature_becomes_has_the_counters_its_exiled_with() {
    cr!("731.3c", "731.3d");
    // "If a nontoken creature an opponent controls would die, exile that card with an ice
    // counter on it instead.", "If a card would be put into an opponent's graveyard from
    // anywhere, instead exile it with a void counter on it.", "If a creature an opponent
    // controls would die, instead exile it and put a hit counter on it."
    for (exiler, counter) in [
        ("Draugr Necromancer", "ice"),
        ("Dauthi Voidwalker", "void"),
        ("Ravenloft Adventurer", "hit"),
    ] {
        for on_top in [true, false] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            mutate_gemrazer(&mut t, P0, bears, on_top);
            t.battlefield(P1, exiler);
            t.g.destroy(bears, None);
            t.settle();
            for card in ["Gemrazer", "Grizzly Bears"] {
                let exiled = t.g.find_in_zone(Zone::Exile, card);
                assert_eq!(exiled.len(), 1, "{exiler}: {card}");
                assert_eq!(t.counters(exiled[0], counter), 1, "{exiler}: {card}");
            }
        }
    }
    // A token with a card among its components: the token is exiled with a hit counter, and
    // the card moves the same way.
    let mut t = TestGame::new(2);
    let token = soldier_token(&mut t, P0);
    mutate_with(&mut t, P0, "Dreamtail Heron", token, false);
    assert!(t.g.obj(token).is_token());
    t.battlefield(P1, "Ravenloft Adventurer");
    t.g.destroy(token, None);
    t.settle();
    let heron = t.g.find_in_zone(Zone::Exile, "Dreamtail Heron");
    assert_eq!(heron.len(), 1);
    assert_eq!(t.counters(heron[0], "hit"), 1);
}

#[test]
fn replacement_effects_that_apply_only_to_cards_and_token_components() {
    cr!("731.3e");
    // A merged permanent that isn't a token: all its components, its token too, are
    // exiled by "If a card would be put into an opponent's graveyard from anywhere, exile
    // it instead."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of the Void");
    let token = soldier_token(&mut t, P0);
    mutate_with(&mut t, P0, "Dreamtail Heron", token, true);
    t.g.move_object(token, Zone::Graveyard(P0), MoveCause::Destroy, None);
    t.settle();
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(t.in_exile("Dreamtail Heron"));
    // A merged permanent that's a token: it and its token components go to the graveyard
    // (and cease to exist); its card components are exiled.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Leyline of the Void");
    let token = soldier_token(&mut t, P0);
    mutate_with(&mut t, P0, "Dreamtail Heron", token, false);
    assert!(t.g.obj(token).is_token());
    let entered_graveyard = t.g.turn_events.len();
    t.g.move_object(token, Zone::Graveyard(P0), MoveCause::Destroy, None);
    let to_graveyard: Vec<String> = t.g.turn_events[entered_graveyard..]
        .iter()
        .chain(t.g.events.iter())
        .filter_map(|e| match e {
            Event::ZoneChange {
                new,
                to: Zone::Graveyard(_),
                ..
            } => Some(t.g.obj(*new).chars.name.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(to_graveyard, vec!["Soldier"]);
    t.settle();
    assert!(t.in_exile("Dreamtail Heron"));
    assert_eq!(t.graveyard_size(P0), 0);
}

#[test]
fn a_card_under_a_token_goes_where_the_token_permanent_goes() {
    cr!("731.2d", "731.3", "111.7");
    for to in [Zone::Graveyard(P0), Zone::Library(P0), Zone::Hand(P0)] {
        let mut t = TestGame::new(2);
        let token = soldier_token(&mut t, P0);
        mutate_with(&mut t, P0, "Dreamtail Heron", token, false);
        assert!(t.g.obj(token).is_token());
        t.g.move_object(token, to, MoveCause::Effect, None);
        t.settle();
        assert_eq!(t.g.find_in_zone(to, "Dreamtail Heron").len(), 1, "{to:?}");
        assert!(t.g.find_in_zone(to, "Soldier").is_empty());
    }
}

#[test]
fn a_flipped_merged_permanent_uses_its_flip_components_alternative_characteristics() {
    cr!("731.2h");
    // Akki Lavarunner (Haste; "Whenever this creature deals damage to an opponent, flip
    // it.") // Tok-Tok, Volcano Born (2/2; protection from red).
    let mut t = TestGame::new(2);
    let lavarunner = t.battlefield(P0, "Akki Lavarunner");
    mutate_gemrazer(&mut t, P0, lavarunner, false);
    assert_eq!(t.g.obj(lavarunner).chars.name, "Akki Lavarunner");
    t.attack(&[(lavarunner, Entity::Player(P1))], &[]);
    // It dealt damage to P1 and flipped: the topmost component's alternative
    // characteristics, and Gemrazer's abilities.
    assert_eq!(t.g.obj(lavarunner).chars.name, "Tok-Tok, Volcano Born");
    assert_eq!(t.pt(lavarunner), (2, 2));
    assert!(t.g.obj(lavarunner).has_keyword(KeywordKind::Protection));
    assert!(!t.g.obj(lavarunner).has_keyword(KeywordKind::Haste));
    assert!(t.g.obj(lavarunner).has_keyword(KeywordKind::Reach));
    // The flip card under another component: its alternative abilities are used.
    let mut t = TestGame::new(2);
    let lavarunner = t.battlefield(P0, "Akki Lavarunner");
    mutate_gemrazer(&mut t, P0, lavarunner, true);
    assert!(t.g.obj(lavarunner).has_keyword(KeywordKind::Haste));
    t.attack(&[(lavarunner, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.g.obj(lavarunner).chars.name, "Gemrazer");
    assert_eq!(t.pt(lavarunner), (4, 4));
    assert!(t.g.obj(lavarunner).has_keyword(KeywordKind::Protection));
    assert!(!t.g.obj(lavarunner).has_keyword(KeywordKind::Haste));
}

#[test]
fn a_merged_creatures_power_as_it_leaves_is_the_merged_permanents() {
    cr!("731.3c", "731.2a", "608.2h");
    ruling!(
        "Ravenous Slime",
        "The exiled creature's last known existence on the battlefield is checked to determine its power."
    );
    // Ravenous Slime: "If a creature an opponent controls would die, instead exile it and put a
    // number of +1/+1 counters equal to that creature's power on this creature." Gemrazer (4/4)
    // merged with Grizzly Bears (2/2) is one creature: 4 counters with Gemrazer on top, 2 with
    // it under, and both cards are exiled.
    for (on_top, power) in [(true, 4), (false, 2)] {
        let mut t = TestGame::new(2);
        let slime = t.battlefield(P0, "Ravenous Slime");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
        mutate_gemrazer(&mut t, P1, bears, on_top);
        assert_eq!(t.obj_now(bears).power(), power);
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        t.lands(P0, "Swamp", 3);
        let murder = t.hand(P0, "Murder");
        let creature = t.g.current(bears);
        t.cast(P0, murder).target(creature).go();
        t.resolve_all();
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
        assert_eq!(t.counters(slime, "+1/+1"), power as u32, "{on_top}");
    }
}

/// P1's Grizzly Bears with Gemrazer merged with it, on top or under it, in a game where it's P0's
/// main phase.
fn opposing_gemrazer(on_top: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    mutate_gemrazer(&mut t, P1, bears, on_top);
    t.set_step(P0, Step::PrecombatMain);
    (t, bears)
}

/// P0 casts `name` with mana for it, at `targets`, and everything resolves.
fn play(t: &mut TestGame, name: &str, mana: &[(ManaType, u32)], targets: &[Entity]) {
    for (ty, n) in mana {
        t.g.players[0].mana_pool.add_type(*ty, *n);
    }
    let c = t.hand(P0, name);
    t.g.turn.priority = Some(P0);
    t.cast(P0, c).targets(targets).go();
    t.resolve_all();
}

#[test]
fn a_card_on_top_of_a_library_or_graveyard_is_that_card_alone() {
    cr!("731.3", "731.3c");
    let names = |t: &TestGame, cards: &[ObjectId]| -> Vec<String> {
        let name = |c: &ObjectId| t.g.obj(*c).chars.name.to_string();
        cards.iter().map(name).collect()
    };
    for on_top in [true, false] {
        // The first of the cards the permanent became, or the other one, on top.
        for order in [vec![0, 1], vec![1, 0]] {
            // Domri Rade: "+1: Look at the top card of your library. If it's a creature card, you
            // may reveal it and put it into your hand."
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P0, Step::PrecombatMain);
            mutate_gemrazer(&mut t, P0, bears, on_top);
            let domri = t.battlefield(P0, "Domri Rade");
            t.answer(P0, DecisionKind::Order, Answer::Indices(order.clone()));
            t.g.move_object(bears, Zone::Library(P0), MoveCause::Effect, None);
            t.settle();
            let library = t.g.player(P0).library.clone();
            let two = names(&t, &library[library.len() - 2..]);
            t.answer_yes(P0, true);
            t.g.turn.priority = Some(P0);
            t.activate(P0, domri, 0, &[]).unwrap();
            t.resolve_all();
            let (hand, library) = (t.g.player(P0).hand.clone(), t.g.player(P0).library.clone());
            assert_eq!(names(&t, &hand), [two[1].clone()], "{on_top} {order:?}");
            assert_eq!(names(&t, &library[library.len() - 1..]), [two[0].clone()]);
            // Guiding Spirit: "{T}: If the top card of target player's graveyard is a creature
            // card, put that card on top of that player's library."
            let (mut t, bears) = opposing_gemrazer(on_top);
            let spirit = t.battlefield(P0, "Guiding Spirit");
            t.answer(P1, DecisionKind::Order, Answer::Indices(order.clone()));
            t.g.destroy(bears, None);
            t.settle();
            let graveyard = t.g.player(P1).graveyard.clone();
            let two = names(&t, &graveyard);
            let before = t.g.player(P1).library.len();
            t.activate(P0, spirit, 0, &[P1.into()]).unwrap();
            t.resolve_all();
            let library = t.g.player(P1).library.clone();
            assert_eq!(library.len(), before + 1, "{on_top} {order:?}");
            assert_eq!(names(&t, &library[before..]), [two[1].clone()]);
            let graveyard = t.g.player(P1).graveyard.clone();
            assert_eq!(names(&t, &graveyard), [two[0].clone()]);
        }
    }
}

#[test]
fn each_card_of_a_merged_creature_sacrificed_is_returned() {
    cr!("731.3c", "400.7j");
    let (c, b) = (ManaType::C, ManaType::B);
    for on_top in [true, false] {
        // P0's `card` with Gemrazer merged with it, in P0's main phase.
        let merged = |card: &str| {
            let mut t = TestGame::new(2);
            let below = t.battlefield(P0, card);
            t.set_step(P0, Step::PrecombatMain);
            mutate_gemrazer(&mut t, P0, below, on_top);
            (t, below)
        };
        // To pay a cost. Rescue from the Underworld: "As an additional cost to cast this spell,
        // sacrifice a creature. Choose target creature card in your graveyard. Return that card
        // and the sacrificed card to the battlefield under your control at the beginning of your
        // next upkeep."
        let (mut t, bears) = merged("Grizzly Bears");
        let giant = t.graveyard(P0, "Hill Giant");
        t.answer_choose(P0, &[bears.into()]);
        let rescue = "Rescue from the Underworld";
        play(&mut t, rescue, &[(c, 4), (b, 1)], &[giant.into()]);
        assert_eq!(t.graveyard_size(P0), 3);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears", "Hill Giant"] {
            assert_eq!(t.named_on_battlefield(card).len(), 1, "{card}");
        }
        // The ability's source itself, to pay its cost. Plague Reaver: "Discard two cards,
        // Sacrifice this creature: Choose target opponent. Return this creature to the
        // battlefield under that player's control at the beginning of their next upkeep."
        let (mut t, reaver) = merged("Plague Reaver");
        for card in ["Forest", "Island"] {
            t.hand(P0, card);
        }
        t.g.turn.priority = Some(P0);
        t.activate(P0, reaver, 0, &[P1.into()]).unwrap();
        t.resolve_all();
        assert_eq!(t.graveyard_size(P0), 4);
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        for card in ["Gemrazer", "Plague Reaver"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert_eq!(t.obj_now(back[0]).controller, P1, "{card}");
        }
        // By the effect. Heart-Shaped Herb: "{2}, {T}, Sacrifice this artifact: You may sacrifice
        // a creature. If you do, return that card to the battlefield under its owner's control
        // with three +1/+1 counters on it and you become the monarch."
        let (mut t, bears) = merged("Grizzly Bears");
        let herb = t.battlefield(P0, "Heart-Shaped Herb");
        t.g.players[0].mana_pool.add_type(c, 2);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[bears.into()]);
        t.activate(P0, herb, 0, &[]).unwrap();
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert_eq!(t.counters(back[0], "+1/+1"), 3, "{card}");
        }
    }
}

#[test]
fn each_card_of_a_merged_creature_put_somewhere_this_way_is_found() {
    cr!("731.3", "731.3c", "400.7j");
    let back =
        " Return each card put into a graveyard this way to the battlefield under your control.";
    // P0's Grizzly Bears with Gemrazer merged with it, and P1's Hill Giant.
    let merged = |on_top: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.battlefield(P1, "Hill Giant");
        (t, bears)
    };
    let returned = |t: &TestGame, text: &str| {
        for card in ["Gemrazer", "Grizzly Bears"] {
            assert_eq!(t.named_on_battlefield(card).len(), 1, "{text}: {card}");
        }
    };
    for on_top in [true, false] {
        // Sorin, Lord of Innistrad's last ability, and sacrifices.
        for (text, targets) in [
            (
                "Destroy up to three target creatures and/or other planeswalkers.",
                true,
            ),
            ("Each player sacrifices a creature.", false),
            ("Sacrifice any number of creatures.", false),
            (
                "Each player sacrifices half the creatures they control, rounded up.",
                false,
            ),
        ] {
            let (mut t, bears) = merged(on_top);
            let text = format!("{text}{back}");
            let def = card_from_text("Test Return", "{B}", "Sorcery", None, &text);
            let spell = t.custom(P0, def, Zone::Hand(P0));
            t.g.players[0].mana_pool.add_type(ManaType::B, 1);
            let targets: &[Entity] = if targets { &[bears.into()] } else { &[] };
            t.answer_choose(P0, &[bears.into()]);
            t.cast(P0, spell).targets(targets).go();
            t.resolve_all();
            returned(&t, &text);
        }
        // As a cost.
        let (mut t, bears) = merged(on_top);
        let text = "{1}, Exile another creature you control: Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.";
        let def = card_from_text(
            "Test Guide",
            "{1}",
            "Artifact Creature — Golem",
            Some((1, 1)),
            text,
        );
        let guide = t.custom(P0, def, Zone::Battlefield);
        t.g.players[0].mana_pool.add_type(ManaType::C, 1);
        t.answer_choose(P0, &[bears.into()]);
        t.activate(P0, guide, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.g.exile.len(), 2);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        returned(&t, text);
        // What each player does to the creatures they control, at the same time.
        let creatures = || Sel::All(Filter::creature().you_control());
        let it = || Box::new(Sel::Var(vars::IT));
        let each_player = |e: Effect| Effect::ForEachPlayer {
            who: PlayerRef::EachPlayer,
            effect: Box::new(Effect::AsPlayer {
                who: PlayerRef::Iterated,
                effect: Box::new(e),
            }),
        };
        let gain = |n: Value| Effect::GainLife {
            who: PlayerRef::You,
            n,
        };
        let perform = |t: &mut TestGame, effects: Vec<Effect>| {
            let body = Body::simple(vec![], Effect::Seq(effects));
            let ability = activated(Cost::free(), body);
            let altar = permanent("Test Altar", &[CardType::Artifact], vec![ability]);
            let altar = t.custom(P0, altar, Zone::Battlefield);
            t.activate(P0, altar, 0, &[]).unwrap();
            t.resolve_all();
        };
        let (mut t, _) = merged(on_top);
        let destroy = Effect::Destroy {
            what: creatures(),
            no_regen: false,
        };
        let from_graveyards = Filter::and(vec![
            Filter::Card,
            Filter::InZone(ZoneKind::Graveyard),
            Filter::In(it()),
        ]);
        let put = Effect::Move {
            what: Sel::All(from_graveyards),
            to: Destination::battlefield(),
        };
        perform(&mut t, vec![each_player(destroy), put]);
        returned(&t, "destroy");
        // Two creatures were exiled.
        let (mut t, _) = merged(on_top);
        let exile = Effect::Exile {
            what: creatures(),
            face_down: false,
            link: false,
        };
        perform(
            &mut t,
            vec![each_player(exile), gain(Value::CountSel(it()))],
        );
        assert_eq!((t.g.exile.len(), t.life(P0)), (3, 22));
        // One creature was shuffled into the library, but two cards.
        for (filter, life) in [(Filter::creature(), 21), (Filter::Card, 22)] {
            let (mut t, _) = merged(on_top);
            let shuffle = Effect::ShuffleIntoLibrary {
                what: creatures(),
                library: PlayerRef::You,
            };
            let counted = Sel::Matching(Box::new(Sel::Before(it())), filter);
            let gain = gain(Value::CountSel(Box::new(counted)));
            perform(&mut t, vec![shuffle, gain]);
            assert_eq!(t.life(P0), life);
        }
    }
}

#[test]
fn a_merged_permanent_exiled_to_pay_its_own_cost_is_each_of_its_cards() {
    cr!("731.3c", "400.7j");
    // The Book of Vile Darkness: "{T}, Exile The Book of Vile Darkness and artifacts you control
    // named Eye of Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God
    // creature token with indestructible and all triggered abilities of the exiled cards."
    // Gemrazer, merged with the Book, is one of those cards: "Whenever this creature mutates,
    // destroy target artifact or enchantment an opponent controls."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let book = t.battlefield(P0, "The Book of Vile Darkness");
        for card in ["Eye of Vecna", "Hand of Vecna"] {
            t.battlefield(P0, card);
        }
        t.set_step(P0, Step::PrecombatMain);
        // "Enchanted artifact is a creature with base power and toughness 5/5 in addition to its
        // other types."
        let mana = [(ManaType::C, 1), (ManaType::U, 1)];
        play(&mut t, "Ensoul Artifact", &mana, &[book.into()]);
        mutate_gemrazer(&mut t, P0, book, on_top);
        t.activate(P0, book, 0, &[]).unwrap();
        t.resolve_all();
        let vecna = t.named_on_battlefield("Vecna")[0];
        let abilities = &t.obj_now(vecna).chars.abilities;
        let mutates = abilities.iter().filter(|a| a.text.contains("mutates"));
        assert_eq!(mutates.count(), 1, "{on_top}");
        // The Book's, the Eye's two and the Hand's, too.
        let triggered = |a: &&Ability| matches!(a.kind, AbilityKind::Triggered(_));
        assert_eq!(abilities.iter().filter(triggered).count(), 5, "{on_top}");
    }
}

#[test]
fn a_merged_creature_among_those_that_made_an_ability_trigger_is_each_of_its_cards() {
    cr!("731.3c");
    // P0's Grizzly Bears with Gemrazer merged with it, and `name`.
    let merged = |name: &str, on_top: bool| {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.set_step(P0, Step::PrecombatMain);
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.battlefield(P0, name);
        (t, bears)
    };
    for on_top in [true, false] {
        // Rinoa, Angel Wing: "Whenever one or more attacking creatures you control die, you may
        // return one of them to the battlefield tapped under its owner's control with a flying
        // counter on it."
        let (mut t, bears) = merged("Rinoa, Angel Wing", on_top);
        t.set_step(P0, Step::BeginningOfCombat);
        let attack = vec![(bears, P1.into())];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
        t.advance_to(P0, Step::DeclareAttackers);
        t.resolve_all();
        t.answer_yes(P0, true);
        t.g.destroy(bears, None);
        t.settle();
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert_eq!(t.counters(back[0], "flying"), 1, "{card}");
        }
        // Kaya, Spirits' Justice: "Whenever one or more creatures you control and/or creature
        // cards in your graveyard are put into exile, you may choose a creature card from among
        // them. Until end of turn, target token you control becomes a copy of it, except it has
        // flying."
        for (card, power) in [("Gemrazer", 4), ("Grizzly Bears", 2)] {
            let (mut t, bears) = merged("Kaya, Spirits' Justice", on_top);
            let token = soldier_token(&mut t, P0);
            t.g.move_object(bears, Zone::Exile, MoveCause::Exile, None);
            let chosen = t.g.find_in_zone(Zone::Exile, card)[0];
            t.answer_targets(P0, &[token.into()]);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[chosen.into()]);
            t.settle();
            t.resolve_all();
            assert_eq!(t.obj_now(token).chars.name, card);
            assert_eq!(t.obj_now(token).chars.power, Some(power));
            // (The card chosen is that card alone.)
            let among = Filter::In(Box::new(Sel::TriggerObjects));
            let filter = Filter::and(vec![Filter::Card, among]);
            let found = merge::found_chosen(&t.g, &filter, vec![chosen.into()]);
            assert_eq!(found, [chosen.into()]);
        }
        // The Skullspore Nexus: "Whenever one or more nontoken creatures you control die, create
        // a green Fungus Dinosaur creature token with base power and toughness each equal to the
        // total power of those creatures": one creature died.
        let (mut t, bears) = merged("The Skullspore Nexus", on_top);
        t.g.destroy(bears, None);
        t.settle();
        t.resolve_all();
        let fungus = t.named_on_battlefield("Fungus Dinosaur Token")[0];
        let power = if on_top { 4 } else { 2 };
        assert_eq!(t.obj_now(fungus).chars.power, Some(power));
    }
}

#[test]
fn cards_that_were_one_merged_permanent_are_counted_one_by_one_where_they_are() {
    cr!("731.3");
    // A merged permanent is one of the objects that changed zones when an effect counts those.
    // Its cards are two objects in the zone it went to.
    let g = ManaType::G;
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        t.set_step(P0, Step::PrecombatMain);
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.g.move_object(bears, Zone::Hand(P0), MoveCause::Effect, None);
        let card = |t: &TestGame, name| t.g.find_in_zone(Zone::Hand(P0), name)[0].into();
        let both = [card(&t, "Gemrazer"), card(&t, "Grizzly Bears")];
        // Scent of Ivy: "Reveal any number of green cards in your hand. Target creature gets
        // +X/+X until end of turn, where X is the number of cards revealed this way."
        t.answer_choose(P0, &both);
        play(&mut t, "Scent of Ivy", &[(g, 1)], &[giant.into()]);
        assert_eq!(t.pt(giant), (5, 5));
    }
}

#[test]
fn a_card_chosen_among_those_a_merged_permanent_became_is_that_card_alone() {
    cr!("731.3", "731.3c");
    // 731.3c is about an effect that finds what the permanent became. Both cards are separate
    // objects after that: choosing one of them doesn't choose the other.
    let (c, b) = (ManaType::C, ManaType::B);
    for on_top in [true, false] {
        for (chosen, other) in [("Gemrazer", "Grizzly Bears"), ("Grizzly Bears", "Gemrazer")] {
            // Breach the Multiverse: "For each player, choose a creature or planeswalker card in
            // that player's graveyard. Put those cards onto the battlefield under your control."
            let (mut t, bears) = opposing_gemrazer(on_top);
            t.g.destroy(bears, None);
            t.settle();
            let card = t.g.find_in_zone(Zone::Graveyard(P1), chosen)[0];
            t.answer_choose(P0, &[card.into()]);
            play(&mut t, "Breach the Multiverse", &[(c, 5), (b, 2)], &[]);
            assert_eq!(t.named_on_battlefield(chosen).len(), 1, "{chosen}");
            assert!(t.in_graveyard(P1, other), "{chosen}");
            // Dauthi Voidwalker: "Choose an exiled card an opponent owns with a void counter on
            // it. You may play it this turn without paying its mana cost."
            let (mut t, bears) = opposing_gemrazer(on_top);
            let walker = t.battlefield(P0, "Dauthi Voidwalker");
            t.g.destroy(bears, None);
            t.settle();
            let card = t.g.find_in_zone(Zone::Exile, chosen)[0];
            t.answer_choose(P0, &[card.into()]);
            t.activate(P0, walker, 0, &[]).unwrap();
            t.resolve_all();
            t.g.turn.priority = Some(P0);
            let casts: Vec<(ObjectId, CastMethod)> =
                t.g.legal_actions(P0)
                    .into_iter()
                    .filter_map(|a| match a {
                        Action::Cast { card, method } => Some((card, method)),
                        _ => None,
                    })
                    .collect();
            assert_eq!(casts, [(card, CastMethod::Free)], "{chosen}, not {other}");
            t.cast(P0, card).method(CastMethod::Free).go();
            t.resolve_all();
            assert_eq!(t.named_on_battlefield(chosen).len(), 1, "{chosen}");
        }
    }
}

#[test]
fn each_card_of_a_merged_permanent_returns_when_an_until_effect_ends() {
    cr!("731.3c", "610.3");
    let (c, u, b, w) = (ManaType::C, ManaType::U, ManaType::B, ManaType::W);
    for on_top in [true, false] {
        // "When ~ enters, exile target nonland permanent an opponent controls until this
        // enchantment leaves the battlefield." / Hostage Taker.
        for (name, mana) in [
            ("Banishing Light", vec![(c, 2), (w, 1)]),
            ("Hostage Taker", vec![(c, 2), (u, 1), (b, 1)]),
        ] {
            let (mut t, bears) = opposing_gemrazer(on_top);
            t.answer_targets(P0, &[bears.into()]);
            play(&mut t, name, &mana, &[]);
            assert!(t.in_exile("Gemrazer") && t.in_exile("Grizzly Bears"));
            if name == "Hostage Taker" {
                // "You may cast that card for as long as it remains exiled": each of them.
                t.g.players[0].mana_pool.add_type(ManaType::G, 6);
                t.g.turn.priority = Some(P0);
                for card in ["Gemrazer", "Grizzly Bears"] {
                    let exiled = t.g.find_in_zone(Zone::Exile, card)[0];
                    let cast = Action::Cast {
                        card: exiled,
                        method: CastMethod::Normal,
                    };
                    assert!(t.g.legal_actions(P0).contains(&cast), "{card}");
                }
            }
            let source = t.named_on_battlefield(name)[0];
            t.g.destroy(source, None);
            t.resolve_all();
            for card in ["Gemrazer", "Grizzly Bears"] {
                let back = t.named_on_battlefield(card);
                assert_eq!(back.len(), 1, "{name}: {card}");
                assert_eq!(t.obj_now(back[0]).controller, P1);
            }
        }
    }
}

#[test]
fn a_merged_creature_destroyed_or_sacrificed_is_one_creature() {
    cr!("731.3");
    let (c, b, r, w) = (ManaType::C, ManaType::B, ManaType::R, ManaType::W);
    for on_top in [true, false] {
        // "Destroy all creatures. You gain 1 life for each creature destroyed this way."
        let (mut t, _) = opposing_gemrazer(on_top);
        play(&mut t, "Fumigate", &[(c, 3), (w, 2)], &[]);
        assert_eq!(t.life(P0), 21);
        // "Destroy all nonblack creatures. Hellfire deals X plus 3 damage to you, where X is the
        // number of creatures that died this way."
        let (mut t, _) = opposing_gemrazer(on_top);
        play(&mut t, "Hellfire", &[(c, 2), (b, 3)], &[]);
        assert_eq!(t.life(P0), 16);
        // "Destroy all creatures target player controls. For each creature that died this way,
        // that player creates two 1/1 red Goblin creature tokens."
        let (mut t, _) = opposing_gemrazer(on_top);
        play(&mut t, "Mogg Infestation", &[(c, 3), (r, 2)], &[P1.into()]);
        assert_eq!(t.g.battlefield.len(), 2);
        assert_eq!(t.graveyard_size(P1), 2);
        // God-Eternal Bontu: "When God-Eternal Bontu enters, sacrifice any number of other
        // permanents, then draw that many cards."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        let hand = t.hand_size(P0);
        t.answer_choose(P0, &[bears.into()]);
        play(&mut t, "God-Eternal Bontu", &[(c, 3), (b, 2)], &[]);
        assert_eq!(t.graveyard_size(P0), 2);
        assert_eq!(t.hand_size(P0), hand + 1);
    }
}

#[test]
fn a_merged_creature_exiled_or_returned_is_one_creature_and_two_cards() {
    cr!("731.3", "731.3c");
    let (c, u, w) = (ManaType::C, ManaType::U, ManaType::W);
    // Gemrazer merged with P0's Grizzly Bears, with four Hill Giants on top of P0's library.
    let merged = |on_top: bool| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        for _ in 0..4 {
            t.library_top(P0, "Hill Giant");
        }
        (t, bears)
    };
    for on_top in [true, false] {
        // "When this enchantment enters, exile all creatures you control. Then create that many
        // 5/5 red Dragon creature tokens with flying. When this enchantment leaves the
        // battlefield, ... return the exiled cards to the battlefield under your control."
        let (mut t, _) = merged(on_top);
        play(&mut t, "Day of the Dragons", &[(c, 4), (u, 3)], &[]);
        assert_eq!(t.named_on_battlefield("Dragon Token").len(), 1);
        let dragons = t.named_on_battlefield("Day of the Dragons")[0];
        t.g.destroy(dragons, None);
        t.resolve_all();
        assert_eq!(t.g.battlefield.len(), 2);
        // "Exile all creatures you control, then reveal cards from the top of your library until
        // you reveal that many creature cards. Put all creature cards revealed this way onto the
        // battlefield ..."
        let (mut t, _) = merged(on_top);
        play(&mut t, "Mass Polymorph", &[(c, 5), (u, 1)], &[]);
        assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
        // The same at the beginning of the next end step.
        let (mut t, _) = merged(on_top);
        play(&mut t, "Synthetic Destiny", &[(c, 4), (u, 2)], &[]);
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
        // For each player at once: P1 has a Hill Giant and a Llanowar Elves.
        let (mut t, _) = merged(on_top);
        t.battlefield(P1, "Hill Giant");
        t.battlefield(P1, "Llanowar Elves");
        let text = "Each player exiles all creatures they control, then creates that many 1/1 white Soldier creature tokens.";
        let def = card_from_text("Test Muster", "{W}", "Sorcery", None, text);
        let muster = t.custom(P0, def, Zone::Hand(P0));
        t.g.players[0].mana_pool.add_type(w, 1);
        t.cast(P0, muster).go();
        t.resolve_all();
        let soldiers = t.named_on_battlefield("Soldier Token");
        assert_eq!((soldiers.len(), t.g.battlefield.len()), (3, 3));
        // Returned to its owner's hand.
        let (mut t, _) = merged(on_top);
        let text = "Return all creatures you control to their owner's hand. Create that many 1/1 white Soldier creature tokens.";
        let def = card_from_text("Test Recall", "{W}", "Sorcery", None, text);
        let recall = t.custom(P0, def, Zone::Hand(P0));
        t.g.players[0].mana_pool.add_type(w, 1);
        t.cast(P0, recall).go();
        t.resolve_all();
        assert_eq!(t.g.battlefield.len(), 1);
        // Exiled until an artifact leaves the battlefield: "you gain that much life".
        let (mut t, bears) = merged(on_top);
        let until = Effect::ExileUntil {
            what: Sel::Target(0),
            until: UntilEvent::SourceLeavesBattlefield,
        };
        let gain = Effect::GainLife {
            who: PlayerRef::You,
            n: Value::CountSel(Box::new(Sel::Var(vars::IT))),
        };
        let body = Body::simple(vec![target_creature()], Effect::Seq(vec![until, gain]));
        let ability = activated(Cost::free(), body);
        let prison = permanent("Test Prison", &[CardType::Artifact], vec![ability]);
        let prison = t.custom(P0, prison, Zone::Battlefield);
        t.activate(P0, prison, 0, &[bears.into()]).unwrap();
        t.resolve_all();
        assert_eq!((t.g.exile.len(), t.life(P0)), (2, 21));
        // "Exile all creatures. Incubate X, where X is the number of creatures exiled this way."
        let (mut t, _) = merged(on_top);
        play(&mut t, "Sunfall", &[(c, 3), (w, 2)], &[]);
        let incubator = t.g.battlefield[0];
        assert!(t.obj(incubator).chars.has_subtype("Incubator"));
        assert_eq!(t.counters(incubator, "+1/+1"), 1);
        // "Return any number of target nonland, nontoken permanents you control to their owners'
        // hands. Draw a card for each card returned to your hand this way."
        let (mut t, bears) = merged(on_top);
        let hand = t.hand_size(P0);
        play(
            &mut t,
            "Paradoxical Outcome",
            &[(c, 3), (u, 1)],
            &[bears.into()],
        );
        assert_eq!(t.hand_size(P0), hand + 2 + 2);
    }
}

#[test]
fn each_card_a_destroyed_merged_creature_became_is_returned() {
    cr!("731.3c");
    // Come Back Wrong: "Destroy target creature. If a creature card is put into a graveyard this
    // way, return it to the battlefield under your control. Sacrifice it at the beginning of your
    // next end step."
    for on_top in [true, false] {
        let (mut t, bears) = opposing_gemrazer(on_top);
        let mana = [(ManaType::C, 2), (ManaType::B, 1)];
        play(&mut t, "Come Back Wrong", &mana, &[bears.into()]);
        for card in ["Gemrazer", "Grizzly Bears"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert_eq!(t.obj_now(back[0]).controller, P0);
        }
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!((t.g.battlefield.len(), t.graveyard_size(P1)), (0, 2));
    }
}

#[test]
fn each_card_a_destroyed_merged_creature_became_is_moved_by_a_later_instruction() {
    cr!("731.3c", "400.7j");
    // The target, moved by the first instruction, is moved again by the second one: alone, for
    // each player and for each target.
    for (text, zone) in [
        ("Destroy target creature. Exile it.", Zone::Exile),
        (
            "Destroy target creature. Each player exiles that card.",
            Zone::Exile,
        ),
        (
            "Destroy up to two target creatures. For each of them, exile it.",
            Zone::Exile,
        ),
        (
            "Destroy target creature. Return it to its owner's hand.",
            Zone::Hand(P1),
        ),
        (
            "Destroy up to two target creatures. For each of them, return it to its owner's hand.",
            Zone::Hand(P1),
        ),
    ] {
        for on_top in [true, false] {
            let (mut t, bears) = opposing_gemrazer(on_top);
            let def = card_from_text("Test Grave Robbery", "{B}", "Sorcery", None, text);
            let robbery = t.custom(P0, def, Zone::Hand(P0));
            t.g.players[0].mana_pool.add_type(ManaType::B, 1);
            t.cast(P0, robbery).target(bears).go();
            t.resolve_all();
            for card in ["Gemrazer", "Grizzly Bears"] {
                assert_eq!(t.g.find_in_zone(zone, card).len(), 1, "{text}: {card}");
            }
        }
    }
}

#[test]
fn no_card_a_merged_permanent_became_is_another_card() {
    cr!("731.3c");
    // Deadwood Treefolk: "When this creature enters or leaves the battlefield, return another
    // target creature card from your graveyard to your hand." Myr Retriever: "When this creature
    // dies, return another target artifact card from your graveyard to your hand." Deadly Brew:
    // "Each player sacrifices a creature or planeswalker of their choice. If you sacrificed a
    // permanent this way, you may return another permanent card from your graveyard to your hand."
    let murder = [(ManaType::B, 3)];
    let brew = [(ManaType::B, 1), (ManaType::G, 1)];
    for on_top in [true, false] {
        for name in ["Deadwood Treefolk", "Myr Retriever", "Grizzly Bears"] {
            for other in [false, true] {
                let mut t = TestGame::new(2);
                t.set_step(P0, Step::PrecombatMain);
                let c = t.battlefield(P0, name);
                mutate_gemrazer(&mut t, P0, c, on_top);
                if other {
                    t.graveyard(P0, "Ornithopter");
                }
                if name == "Grizzly Bears" {
                    play(&mut t, "Deadly Brew", &brew, &[]);
                } else {
                    play(&mut t, "Murder", &murder, &[c.into()]);
                }
                assert!(t.in_graveyard(P0, name) && t.in_graveyard(P0, "Gemrazer"));
                assert_eq!(t.in_hand(P0, "Ornithopter"), other, "{name}");
                assert_eq!(t.hand_size(P0), usize::from(other), "{name}");
            }
        }
    }
}

#[test]
fn a_card_put_into_a_graveyard_from_anywhere_is_that_card_alone() {
    cr!("201.5", "603.6c");
    ruling!("Dread", "The ability will trigger from the graveyard.");
    ruling!(
        "Lorcan, Warlock Collector",
        "looks only at the type the card has in the graveyard, not the type it had in any other zone"
    );
    let murder = [(ManaType::B, 3)];
    for on_top in [true, false] {
        // "When Dread is put into a graveyard from anywhere, shuffle it into its owner's
        // library." Worldspine Wurm and Serra Avatar have the same ability.
        for name in ["Dread", "Worldspine Wurm", "Serra Avatar"] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let c = t.battlefield(P0, name);
            mutate_gemrazer(&mut t, P0, c, on_top);
            play(&mut t, "Murder", &murder, &[c.into()]);
            let library = Zone::Library(P0);
            assert_eq!(t.g.find_in_zone(library, name).len(), 1, "{name}");
            assert!(t.in_graveyard(P0, "Gemrazer"), "{name}");
        }
        // Lorcan: "Whenever a creature card is put into an opponent's graveyard from anywhere,
        // you may pay life equal to its mana value. If you do, put it onto the battlefield under
        // your control." It triggers for each card; P0 pays for one of them.
        let mut stolen = vec![];
        for pay in [[true, false], [false, true]] {
            let (mut t, c) = opposing_gemrazer(on_top);
            t.battlefield(P0, "Lorcan, Warlock Collector");
            t.answer_yes(P0, pay[0]).answer_yes(P0, pay[1]);
            play(&mut t, "Murder", &murder, &[c.into()]);
            let cards = [("Gemrazer", 4), ("Grizzly Bears", 2)];
            let back = cards.map(|(n, _)| t.named_on_battlefield(n).len());
            assert_eq!(back[0] + back[1], 1, "{}", t.dump_log());
            let (name, mana_value) = cards[usize::from(back[1] == 1)];
            assert_eq!(t.life(P0), 20 - mana_value, "{name}");
            assert_eq!(t.obj_now(t.named_on_battlefield(name)[0]).controller, P0);
            stolen.push(name);
        }
        stolen.sort();
        assert_eq!(stolen, ["Gemrazer", "Grizzly Bears"]);
    }
}

#[test]
fn this_card_in_a_graveyard_is_each_card_a_merged_creature_became() {
    cr!("400.7e", "731.3c");
    let murder = [(ManaType::B, 3)];
    for on_top in [true, false] {
        // Skyfisher Spider: "When this creature dies, you may gain 1 life for each creature card
        // in your graveyard. If you do, exile this card from your graveyard."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let spider = t.battlefield(P0, "Skyfisher Spider");
        mutate_gemrazer(&mut t, P0, spider, on_top);
        t.answer_yes(P0, true);
        play(&mut t, "Murder", &murder, &[spider.into()]);
        assert_eq!(t.life(P0), 22);
        assert!(t.in_exile("Skyfisher Spider") && t.in_exile("Gemrazer"));
        // Endless Whispers: "Each creature has 'When this creature dies, choose target opponent.
        // That player puts this card from its owner's graveyard onto the battlefield under their
        // control at the beginning of the next end step.'"
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Endless Whispers");
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        play(&mut t, "Murder", &murder, &[bears.into()]);
        assert!(t.in_graveyard(P0, "Gemrazer") && t.in_graveyard(P0, "Grizzly Bears"));
        t.advance_to_step(Step::End);
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert_eq!(t.obj_now(back[0]).controller, P1, "{card}");
        }
    }
}

#[test]
fn each_card_of_a_merged_creature_returns_with_the_noted_counters() {
    cr!("731.3c");
    // Tawnos's Coffin: "Exile target creature and all Auras attached to it. Note the number and
    // kind of counters that were on that creature. When this artifact leaves the battlefield or
    // becomes untapped, return that exiled card to the battlefield under its owner's control
    // tapped with the noted number and kind of counters on it."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.g.add_counters(Entity::Object(bears), "+1/+1", 2, None);
        let coffin = t.battlefield(P0, "Tawnos's Coffin");
        t.lands(P0, "Swamp", 3);
        t.activate(P0, coffin, 0, &[bears.into()]).unwrap();
        t.resolve_all();
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
        t.g.untap(coffin);
        t.settle();
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears"] {
            let back = t.named_on_battlefield(card);
            assert_eq!(back.len(), 1, "{card}");
            assert!(t.obj_now(back[0]).tapped, "{card}");
            assert_eq!(t.counters(back[0], "+1/+1"), 2, "{card}");
        }
    }
}

#[test]
fn each_card_of_a_merged_permanent_a_replacement_effect_moved_is_followed() {
    cr!("731.3c");
    for on_top in [true, false] {
        // Cosmic Intervention: "If a permanent you control would be put into a graveyard from
        // the battlefield this turn, exile it instead. Return it to the battlefield under its
        // owner's control at the beginning of the next end step."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        play(&mut t, "Cosmic Intervention", &[(ManaType::W, 4)], &[]);
        t.g.destroy(bears, None);
        t.settle();
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        for card in ["Gemrazer", "Grizzly Bears"] {
            assert_eq!(t.named_on_battlefield(card).len(), 1, "{card}");
        }

        // Firestorm Phoenix: "If this creature would die, return it to its owner's hand
        // instead. Until that player's next turn, that player plays with that card revealed in
        // their hand and can't play it."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let phoenix = t.battlefield(P0, "Firestorm Phoenix");
        mutate_gemrazer(&mut t, P0, phoenix, on_top);
        t.g.destroy(phoenix, None);
        t.settle();
        assert_eq!(t.hand_size(P0), 2);
        t.lands(P0, "Taiga", 7);
        for card in t.g.player(P0).hand.clone() {
            let name = t.obj(card).chars.name.clone();
            assert!(reveal::is_revealed(&t.g, card), "{name}");
            assert!(t.cast(P0, card).try_go().is_err(), "{name}");
        }
        t.advance_to(P1, Step::End);
        t.advance_to(P0, Step::PrecombatMain);
        for card in t.g.player(P0).hand.clone() {
            assert!(!reveal::is_revealed(&t.g, card));
        }
    }
}

#[test]
fn each_card_of_a_merged_creature_exiled_to_cast_a_permanent_is_exiled_with_it() {
    cr!("607.2q", "731.3c");
    // Fear of Abduction: "As an additional cost to cast this spell, exile a creature you
    // control." / "When this creature leaves the battlefield, put each card exiled with it into
    // its owner's hand."
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.answer_choose(P0, &[bears.into()]);
        play(&mut t, "Fear of Abduction", &[(ManaType::W, 6)], &[]);
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
        let fear = t.named_on_battlefield("Fear of Abduction")[0];
        t.g.destroy(fear, None);
        t.settle();
        t.resolve_all();
        assert!(t.in_hand(P0, "Grizzly Bears") && t.in_hand(P0, "Gemrazer"));
    }
}

#[test]
fn a_card_of_a_merged_permanent_taken_at_random_is_that_card_alone() {
    cr!("731.3");
    for on_top in [true, false] {
        // Kefka, Dancing Mad: "At the beginning of your end step, exile a card at random from
        // each opponent's graveyard."
        let (mut t, bears) = opposing_gemrazer(on_top);
        t.battlefield(P0, "Kefka, Dancing Mad");
        t.g.destroy(bears, None);
        t.settle();
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.g.exile.len(), 1);
        assert_eq!(t.graveyard_size(P1), 1);
        // Search for Survivors: "An opponent chooses a card at random in your graveyard. If it's
        // a creature card, put it onto the battlefield."
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        t.g.destroy(bears, None);
        t.settle();
        play(
            &mut t,
            "Search for Survivors",
            &[(ManaType::C, 2), (ManaType::R, 1)],
            &[],
        );
        assert_eq!(t.g.battlefield.len(), 1);
        // The other card and Search for Survivors.
        assert_eq!(t.graveyard_size(P0), 2);
    }
}

#[test]
fn each_card_of_an_airbent_merged_creature_may_be_cast() {
    cr!("701.65a", "731.3c");
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        mutate_gemrazer(&mut t, P0, bears, on_top);
        let mana = [(ManaType::C, 2), (ManaType::W, 1)];
        play(&mut t, "Airbending Lesson", &mana, &[bears.into()]);
        for card in ["Gemrazer", "Grizzly Bears"] {
            let exiled = t.g.find_in_zone(Zone::Exile, card)[0];
            t.g.players[0].mana_pool.add_type(ManaType::C, 2);
            t.g.turn.priority = Some(P0);
            t.cast(P0, exiled)
                .method(CastMethod::Alternative(AIRBEND_METHOD))
                .go();
            t.resolve_all();
            assert_eq!(t.named_on_battlefield(card).len(), 1, "{card}");
        }
    }
}
