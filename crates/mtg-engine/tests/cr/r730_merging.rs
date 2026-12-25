//! CR 731: merging with permanents (see also keywords/k702_140_mutate.rs).

use mtg_engine::events::{Event, MoveCause};
use mtg_engine::facedown;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::merge;
use mtg_engine::object::*;
use mtg_engine::replacement::TokenCreate;
use mtg_engine::testing::*;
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

/// `p` casts a mutating creature card (Gemrazer or Dreamtail Heron: "Flying; Mutate
/// {3}{U}; Whenever this creature mutates, draw a card.") for its mutate cost onto
/// `target`, and it resolves.
pub fn mutate_with(t: &mut TestGame, p: PlayerId, name: &str, target: ObjectId, on_top: bool) {
    let gem = t.hand(p, name);
    let (colored, ty, generic) = match name {
        "Dreamtail Heron" => (1, ManaType::U, 3),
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
