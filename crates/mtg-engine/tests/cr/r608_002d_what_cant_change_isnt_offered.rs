//! CR 608.2d: "you may transform it", "attach it", "have it fight", "gain control of it", "turn it
//! face down", "suspect it", "sacrifice it", "destroy it", "counter it", "copy it", "have that player
//! lose life", "exchange life totals", "exchange control of them", "flip it" and "manifest the top
//! card of your library" aren't offered for what is there but can't change that way, so "if you do"
//! is false: a copy that isn't itself double-faced (701.27d; but a merged permanent with a
//! double-faced card in it can, 731.2i), an Aura or Equipment that can't be attached to it (701.3a),
//! what is no creature any more (701.14b), what other players can't gain control of (701.12a), a
//! double-faced permanent (712.13), what "can't be sacrificed", "countered" or "copied", what has
//! indestructible (702.12b), a life total that can't change (119.7-8), what has flipped already
//! (710.4), an empty library; nor "exile it until this enchantment leaves the battlefield" once that
//! has left (610.3b). Found by the review of item rulings-notes-3.

use crate::r603_audit_common::supported;
use crate::r608_002d_what_is_gone_isnt_offered::{
    attacks, e, leave, questions, resolve_agreeing, to_upkeep,
};
use crate::r730_merging::mutate_with;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::merge;
use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's copy of `of`, which P1 controls and which then leaves: made with Clone or Altered Ego, or a
/// token (Stolen Identity).
fn copy_of(t: &mut TestGame, of: ObjectId, with: &str) -> ObjectId {
    let before = t.g.battlefield.clone();
    if with == "Stolen Identity" {
        t.lands(P0, "Island", 6);
        let identity = t.hand(P0, with);
        t.cast_with(P0, identity, &[e(of)]).expect("cast");
        t.resolve();
    } else {
        t.answer_choose(P0, &[e(of)]);
        t.enter(P0, with);
    }
    let new = |o: &ObjectId| !before.contains(o) && !t.g.obj(*o).chars.is_land();
    let copy = t.g.battlefield.iter().copied().find(new).expect("a copy");
    assert_eq!(t.obj(copy).chars.name, t.obj(of).chars.name);
    leave(t, of);
    copy
}

#[test]
fn a_copy_that_isnt_double_faced_isnt_offered_to_be_transformed_or_converted() {
    cr!("608.2d", "701.27a", "701.27d", "701.28d", "707.8a", "118.12");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Altered Ego",
        "Because Altered Ego is not a double-faced card, it won't be able to transform."
    );
    // A Clone isn't a double-faced card, so it "can't transform" (701.27d's example); a token that's
    // a copy of a double-faced permanent is double-faced ("Create a token that's a copy of target
    // artifact or creature", Stolen Identity).
    for (with, token) in [
        ("Clone", false),
        ("Altered Ego", false),
        ("Stolen Identity", true),
    ] {
        supported(with);
        // Aang, Master of Elements: "At the beginning of each upkeep, you may transform Aang, Master
        // of Elements. If you do, you gain 4 life, draw four cards, put four +1/+1 counters on him,
        // and he deals 4 damage to each opponent."
        let mut t = TestGame::new(2);
        let aang = t.battlefield(P1, "Avatar Aang");
        assert!(mtg_engine::dfc::transform(&mut t.g, aang));
        let copy = copy_of(&mut t, aang, with);
        to_upkeep(&mut t);
        let (life, hand) = (t.life(P0), t.hand_size(P0));
        let n = usize::from(token);
        assert_eq!(resolve_agreeing(&mut t), n);
        assert_eq!(t.life(P0), life + 4 * n as i32);
        assert_eq!(t.life(P1), 20 - 4 * n as i32);
        assert_eq!(t.hand_size(P0), hand + 4 * n);
        let face = if token {
            "Avatar Aang"
        } else {
            "Aang, Master of Elements"
        };
        assert_eq!(t.obj_now(copy).chars.name, face);
        // Megatron, Tyrant: "At the beginning of each of your postcombat main phases, you may convert
        // Megatron. If you do, add {C} for each 1 life your opponents have lost this turn."
        let mut t = TestGame::new(2);
        let megatron = t.battlefield(P1, "Megatron, Tyrant");
        let copy = copy_of(&mut t, megatron, with);
        t.g.lose_life(P1, 3);
        t.set_step(P0, Step::EndOfCombat);
        t.advance_to(P0, Step::PostcombatMain);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), n);
        assert_eq!(t.g.player(P0).mana_pool.total(), 3 * n);
        let face = ["Megatron, Tyrant", "Megatron, Destructive Force"][n];
        assert_eq!(t.obj_now(copy).chars.name, face);
        // Ratchet, Field Medic: "Whenever you gain life, you may convert Ratchet. When you do, return
        // target artifact card with mana value less than or equal to the amount of life you gained
        // this turn from your graveyard to the battlefield tapped."
        let mut t = TestGame::new(2);
        let ratchet = t.battlefield(P1, "Ratchet, Field Medic");
        copy_of(&mut t, ratchet, with);
        let ring = t.graveyard(P0, "Sol Ring");
        t.g.gain_life(P0, 1);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), n);
        t.resolve_all();
        assert_eq!(t.on_battlefield(ring), token);
    }
    // Vildin-Pack Alpha: "Whenever a Werewolf you control enters, you may transform it."
    for name in [
        "Geier Reach Bandit // Vildin-Pack Alpha",
        "Greater Werewolf",
    ] {
        supported(name);
    }
    for (entering, able) in [("Village Messenger", true), ("Greater Werewolf", false)] {
        let mut t = TestGame::new(2);
        let bandit = t.battlefield(P0, "Geier Reach Bandit");
        assert!(mtg_engine::dfc::transform(&mut t.g, bandit));
        t.g.recompute();
        let from = t.asked().len();
        t.answer_yes(P0, true);
        let wolf = t.enter(P0, entering);
        t.resolve_all();
        assert_eq!(questions(&t, from), usize::from(able), "{entering}");
        let changed = t.obj_now(wolf).face == FaceState::Back;
        assert_eq!(changed, able, "{entering}");
    }
}

#[test]
fn what_cant_be_attached_to_it_isnt_offered_to_be_attached() {
    cr!("608.2d", "701.3a", "301.5c", "118.12");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Ajani's Chosen",
        "You may attach the Aura to the token only if it can legally enchant that token."
    );
    // Ajani's Chosen: "Whenever an enchantment you control enters, create a 2/2 white Cat creature
    // token. If that enchantment is an Aura, you may attach it to the token."
    supported("Ajani's Chosen");
    for (aura, host, able) in [
        ("Pacifism", "Grizzly Bears", true),
        ("Wild Growth", "Forest", false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Ajani's Chosen");
        let host = t.battlefield(P0, host);
        t.lands(P0, "Plains", 2);
        t.lands(P0, "Forest", 1);
        let card = t.hand(P0, aura);
        t.cast_with(P0, card, &[e(host)]).expect("cast");
        t.resolve();
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{aura}");
        let cats = t.named_on_battlefield("Cat Token");
        assert_eq!(cats.len(), 1);
        let to = if able { cats[0] } else { host };
        assert_eq!(t.obj_now(card).attached_to, Some(e(to)), "{aura}");
    }
    // Magitek Scythe: "When this Equipment enters, you may attach it to target creature you control.
    // If you do, that creature gains first strike until end of turn and must be blocked this turn if
    // able." Goblin Brawler "can't be equipped".
    supported("Goblin Brawler");
    for (name, able) in [("Grizzly Bears", true), ("Goblin Brawler", false)] {
        let mut t = TestGame::new(2);
        let creature = t.battlefield(P0, name);
        t.answer_targets(P0, &[e(creature)]);
        let scythe = t.enter(P0, "Magitek Scythe");
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{name}");
        let to = able.then_some(e(creature));
        assert_eq!(t.obj_now(scythe).attached_to, to, "{name}");
    }
    // An Equipment that's also a creature can't equip one (301.5c): animated by Ensoul Artifact while
    // the ability waits ("Enchanted artifact is a creature with base power and toughness 5/5 in
    // addition to its other types.").
    supported("Ensoul Artifact");
    for animated in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        let scythe = t.enter(P0, "Magitek Scythe");
        t.settle();
        if animated {
            let soul = t.battlefield(P0, "Ensoul Artifact");
            t.g.attach(soul, e(scythe));
            t.g.recompute();
            assert!(t.obj(scythe).is_creature());
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!animated));
        t.g.recompute();
        let first_strike = t.obj_now(bears).chars.has_keyword(KeywordKind::FirstStrike);
        assert_eq!(first_strike, !animated);
    }
}

#[test]
fn what_is_no_creature_any_more_isnt_offered_to_fight() {
    cr!("608.2d", "701.14b");
    interp!("impossible-choice-options-not-offered");
    // Grothama, All-Devouring: "Other creatures have 'Whenever this creature attacks, you may have
    // it fight Grothama, All-Devouring.'" Imprisoned in the Moon: "Enchanted permanent is a
    // colorless land with "{T}: Add {C}" and loses all other card types and abilities."
    for name in ["Grothama, All-Devouring", "Imprisoned in the Moon"] {
        supported(name);
    }
    for imprisoned in [false, true] {
        let mut t = TestGame::new(2);
        let grothama = t.battlefield(P1, "Grothama, All-Devouring");
        let wurm = t.battlefield(P0, "Craw Wurm");
        attacks(&mut t, wurm, &[], Step::DeclareAttackers);
        if imprisoned {
            let moon = t.battlefield(P1, "Imprisoned in the Moon");
            t.g.attach(moon, e(grothama));
            t.g.recompute();
            assert!(!t.obj(grothama).is_creature());
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!imprisoned));
        let damage = if imprisoned { 0 } else { 6 };
        assert_eq!(t.obj_now(grothama).damage, damage);
        assert_eq!(t.on_battlefield(wurm), imprisoned);
    }
}

#[test]
fn control_that_cant_be_gained_isnt_offered() {
    cr!("608.2d", "101.2", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Kukemssa Pirates: "Whenever this creature attacks and isn't blocked, you may gain control of
    // target artifact defending player controls. If you do, this creature assigns no combat damage
    // this turn." Guardian Beast: "As long as this creature is untapped, noncreature artifacts you
    // control can't be enchanted, they have indestructible, and other players can't gain control of
    // them."
    for name in ["Kukemssa Pirates", "Guardian Beast"] {
        supported(name);
    }
    for beast in [None, Some(true), Some(false)] {
        let mut t = TestGame::new(2);
        let pirates = t.battlefield(P0, "Kukemssa Pirates");
        let ring = t.battlefield(P1, "Sol Ring");
        if let Some(tapped) = beast {
            let beast = t.battlefield(P1, "Guardian Beast");
            t.g.objects[beast.0 as usize].tapped = tapped;
        }
        t.answer_targets(P0, &[e(ring)]);
        attacks(&mut t, pirates, &[], Step::DeclareBlockers);
        let able = beast != Some(false);
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{beast:?}");
        t.g.recompute();
        let controller = if able { P0 } else { P1 };
        assert_eq!(t.obj_now(ring).controller, controller, "{beast:?}");
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), if able { 20 } else { 18 }, "{beast:?}");
    }
}

#[test]
fn an_exchange_that_cant_be_made_whole_isnt_offered() {
    cr!("608.2d", "608.2b", "701.12a", "701.12b", "101.2");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "The Trickster-God's Heist",
        "If one of the target permanents of the chapter I or chapter II ability is an illegal target as that ability resolves, the exchange won't happen."
    );
    ruling!(
        "The Trickster-God's Heist",
        "If the same player controls both target permanents as the chapter I or chapter II ability resolves, nothing happens."
    );
    // The Trickster-God's Heist: "I — You may exchange control of two target creatures." Of two that
    // one player controls by now it can still be chosen (Perplexing Chimera's ruling has a player
    // do so, for what else that does), but nothing happens.
    supported("The Trickster-God's Heist");
    for case in ["both there", "one gone", "one player's"] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_targets(P0, &[e(bears), e(giant)]);
        t.enter(P0, "The Trickster-God's Heist");
        t.settle();
        match case {
            "one gone" => leave(&mut t, giant),
            "one player's" => {
                let effect = mtg_engine::ability::Effect::GainControl {
                    what: mtg_engine::ability::Sel::Target(0),
                    who: mtg_engine::ability::PlayerRef::You,
                    duration: mtg_engine::ability::Duration::Permanent,
                };
                let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
                ctx.targets = vec![vec![e(giant)]];
                t.g.exec(&effect, &mut ctx);
                assert_eq!(t.obj_now(giant).controller, P0);
            }
            _ => {}
        }
        let asked = resolve_agreeing(&mut t);
        assert_eq!(asked, usize::from(case != "one gone"), "{case}");
        let exchanged = case == "both there";
        let with = if exchanged { P1 } else { P0 };
        assert_eq!(t.obj_now(bears).controller, with, "{case}");
        if case != "one gone" {
            assert_eq!(t.obj_now(giant).controller, P0, "{case}");
        }
    }
    // Guardian Beast: "As long as this creature is untapped, noncreature artifacts you control can't
    // be enchanted, they have indestructible, and other players can't gain control of them." On
    // either side of the exchange. Puca's Mischief: "At the beginning of your upkeep, you may
    // exchange control of target nonland permanent you control and target nonland permanent an
    // opponent controls with equal or lesser mana value."
    supported("Puca's Mischief");
    supported("Guardian Beast");
    for (keeper, tapped) in [(P0, false), (P0, true), (P1, false), (P1, true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Puca's Mischief");
        let ring = t.battlefield(P0, "Sol Ring");
        let sphere = t.battlefield(P1, "Chromatic Sphere");
        let beast = t.battlefield(keeper, "Guardian Beast");
        t.answer_targets(P0, &[e(ring)]);
        t.answer_targets(P0, &[e(sphere)]);
        to_upkeep(&mut t);
        t.g.objects[beast.0 as usize].tapped = tapped;
        t.g.dirty = true;
        t.g.recompute();
        let asked = resolve_agreeing(&mut t);
        assert_eq!(asked, usize::from(tapped), "{keeper:?} {tapped}");
        let now = [ring, sphere].map(|o| t.obj_now(o).controller);
        let want = if tapped { [P1, P0] } else { [P0, P1] };
        assert_eq!(now, want, "{keeper:?} {tapped}");
    }
}

#[test]
fn a_merged_permanent_is_offered_to_be_converted_while_a_card_of_it_can_be() {
    cr!("608.2d", "731.2i", "701.28a", "701.28d", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Megatron, Tyrant: "At the beginning of each of your postcombat main phases, you may convert
    // Megatron. If you do, add {C} for each 1 life your opponents have lost this turn." Gemrazer
    // has mutated over or under it, or over or under a Clone of it, which isn't double-faced.
    supported("Megatron, Tyrant");
    supported("Gemrazer");
    for over in [false, true] {
        for clone in [false, true] {
            let mut t = TestGame::new(2);
            let megatron = t.battlefield(if clone { P1 } else { P0 }, "Megatron, Tyrant");
            let id = match clone {
                true => copy_of(&mut t, megatron, "Clone"),
                false => megatron,
            };
            mutate_with(&mut t, P0, "Gemrazer", id, over);
            t.g.lose_life(P1, 3);
            t.set_step(P0, Step::EndOfCombat);
            t.advance_to(P0, Step::PostcombatMain);
            t.settle();
            let asked = resolve_agreeing(&mut t);
            assert_eq!(asked, usize::from(!clone), "{over} {clone}");
            assert_eq!(t.g.player(P0).mana_pool.total(), 3 * asked);
            let backs = merge::physical_components(&t.g, id)
                .into_iter()
                .filter(|c| t.g.obj(*c).face == FaceState::Back);
            assert_eq!(backs.count(), asked);
        }
    }
}

#[test]
fn what_cant_flip_isnt_offered_to_be_flipped() {
    cr!("608.2d", "710.2", "710.4", "731.2h", "400.7", "702.26b");
    interp!("impossible-choice-options-not-offered");
    // Callow Jushi: "At the beginning of the end step, if there are two or more ki counters on this
    // creature, you may flip it." It's a permanent, whatever card it is, that flips: a Clone of it
    // can, and so can one with Gemrazer on top, even once that has become a copy of something else
    // (Amoeboid Changeling has "{T}: Target creature loses all creature types until end of turn.",
    // without which Gemrazer couldn't mutate onto a Human).
    const JUSHI: &str = "Callow Jushi // Jaraku the Interloper";
    for name in [JUSHI, "Gemrazer", "Cytoshape", "Amoeboid Changeling"] {
        supported(name);
    }
    for (case, able) in [
        ("there", true),
        ("a Clone", true),
        ("merged", true),
        ("merged and a copy", true),
        ("gone", false),
        ("phased out", false),
        ("flipped", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let changeling = t.battlefield(P0, "Amoeboid Changeling");
        let of_clone = case == "a Clone";
        let jushi = t.battlefield(if of_clone { P1 } else { P0 }, JUSHI);
        let id = match of_clone {
            true => copy_of(&mut t, jushi, "Clone"),
            false => jushi,
        };
        t.g.add_counters(e(id), "ki", 2, None);
        if case.starts_with("merged") {
            t.g.turn.priority = Some(P0);
            t.activate(P0, changeling, 1, &[e(id)]).expect("activated");
            t.resolve();
            mutate_with(&mut t, P0, "Gemrazer", id, true);
        }
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1, "{case}");
        match case {
            "merged and a copy" => {
                t.lands(P0, "Breeding Pool", 3);
                let cytoshape = t.hand(P0, "Cytoshape");
                t.cast_with(P0, cytoshape, &[e(id)]).expect("cast");
                t.answer_choose(P0, &[e(changeling)]);
                t.resolve();
                assert_eq!(t.obj_now(id).chars.name, "Amoeboid Changeling");
            }
            "gone" => leave(&mut t, id),
            "phased out" => mtg_engine::kw::phasing::phase_out(&mut t.g, vec![id]),
            "flipped" => assert!(mtg_engine::flip::flip(&mut t.g, id)),
            _ => {}
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{case}");
        let flipped = able || case == "flipped";
        assert_eq!(t.obj_now(id).flipped, flipped, "{case}");
    }
}

#[test]
fn a_double_faced_permanent_isnt_offered_to_be_turned_face_down() {
    cr!("608.2d", "712.13");
    interp!("impossible-choice-options-not-offered");
    // Vesuvan Shapeshifter: "... it becomes a copy of that creature, except it has 'At the beginning
    // of your upkeep, you may turn this creature face down.'" Infinite Reflection: "When this Aura
    // enters attached to a creature, each other nontoken creature you control becomes a copy of that
    // creature." So Delver of Secrets, a double-faced card, has that ability too.
    for name in ["Vesuvan Shapeshifter", "Infinite Reflection"] {
        supported(name);
    }
    for other in ["Delver of Secrets", "Grizzly Bears"] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        let other = t.battlefield(P0, other);
        t.answer_choose(P0, &[e(giant)]);
        let shifter = t.enter(P0, "Vesuvan Shapeshifter");
        t.settle();
        let reflection = t.hand(P0, "Infinite Reflection");
        t.lands(P0, "Island", 6);
        t.cast_with(P0, reflection, &[e(shifter)]).expect("cast");
        t.resolve_all();
        t.g.recompute();
        assert_eq!(t.obj_now(other).chars.name, "Hill Giant");
        to_upkeep(&mut t);
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.resolve_all();
        let single = !t
            .obj_now(other)
            .card
            .as_ref()
            .expect("a card")
            .layout
            .is_double_faced();
        assert_eq!(questions(&t, from), 1 + usize::from(single));
        assert!(t.obj_now(shifter).face_down);
        assert_eq!(t.obj_now(other).face_down, single);
    }
}

#[test]
fn what_cant_be_sacrificed_isnt_offered_to_be_sacrificed() {
    cr!("608.2d", "101.2");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Assault Suit",
        "The equipped creature can't be sacrificed for any reason."
    );
    // Star Athlete: "Whenever this creature attacks, choose up to one target nonland permanent. Its
    // controller may sacrifice it. If they don't, this creature deals 5 damage to that player."
    // Assault Suit: "Equipped creature ... can't be sacrificed."
    for name in ["Star Athlete", "Assault Suit"] {
        supported(name);
    }
    for suited in [false, true] {
        let mut t = TestGame::new(2);
        let athlete = t.battlefield(P0, "Star Athlete");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if suited {
            let suit = t.battlefield(P1, "Assault Suit");
            t.g.attach(suit, e(bears));
            t.g.recompute();
        }
        t.answer_targets(P0, &[e(bears)]);
        attacks(&mut t, athlete, &[], Step::DeclareAttackers);
        let from = t.asked().len();
        t.answer_yes(P1, true);
        t.resolve();
        let asked = (t.asked()[from..].iter())
            .filter(|(p, d)| *p == P1 && matches!(d, Decision::YesNo { .. }))
            .count();
        assert_eq!(asked, usize::from(!suited));
        assert_eq!(t.on_battlefield(bears), suited);
        assert_eq!(t.life(P1), if suited { 15 } else { 20 });
    }
}

/// Resolves the top object of the stack, P0 agreeing to what it offers; how many questions.
fn resolve_top_agreeing(t: &mut TestGame) -> usize {
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    questions(t, from)
}

#[test]
fn what_has_indestructible_isnt_offered_to_be_destroyed() {
    cr!("608.2d", "702.12b", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Floral Spuzzem: "Whenever this creature attacks and isn't blocked, you may destroy target
    // artifact defending player controls. If you do, this creature assigns no combat damage this
    // turn." Darksteel Ingot has indestructible.
    supported("Floral Spuzzem");
    for (artifact, able) in [("Sol Ring", true), ("Darksteel Ingot", false)] {
        let mut t = TestGame::new(2);
        let spuzzem = t.battlefield(P0, "Floral Spuzzem");
        let target = t.battlefield(P1, artifact);
        t.answer_targets(P0, &[e(target)]);
        attacks(&mut t, spuzzem, &[], Step::DeclareBlockers);
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{artifact}");
        assert_eq!(t.on_battlefield(target), !able, "{artifact}");
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), if able { 20 } else { 18 }, "{artifact}");
    }
    // Terastodon: "When this creature enters, you may destroy up to three target noncreature
    // permanents. For each permanent put into a graveyard this way, its controller creates a 3/3
    // green Elephant creature token." One of them that can be destroyed is enough.
    supported("Terastodon");
    for ring in [false, true] {
        let mut t = TestGame::new(2);
        let ingot = t.battlefield(P1, "Darksteel Ingot");
        let mut targets = vec![e(ingot)];
        if ring {
            targets.push(e(t.battlefield(P1, "Sol Ring")));
        }
        t.answer_targets(P0, &targets);
        t.enter(P0, "Terastodon");
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(ring));
        assert!(t.on_battlefield(ingot));
        assert_eq!(t.named_on_battlefield("Sol Ring").len(), 0);
        let elephants = t.named_on_battlefield("Elephant Token").len();
        assert_eq!(elephants, usize::from(ring));
    }
}

#[test]
fn what_cant_be_countered_or_copied_isnt_offered_to_be() {
    cr!("608.2d", "101.2", "701.6a", "707.10");
    interp!("impossible-choice-options-not-offered");
    // Frilled Mystic: "When this creature enters, you may counter target spell." Abrupt Decay "can't
    // be countered"; with Autumn's Veil, P1's spells "can't be countered by blue or black spells this
    // turn", but the Mystic's ability is no spell.
    for name in ["Frilled Mystic", "Abrupt Decay", "Autumn's Veil"] {
        supported(name);
    }
    for (name, veil, able) in [
        ("Disenchant", false, true),
        ("Disenchant", true, true),
        ("Abrupt Decay", false, false),
    ] {
        let mut t = TestGame::new(2);
        let ring = t.battlefield(P0, "Sol Ring");
        t.lands(P1, "Savannah", 3);
        t.lands(P1, "Swamp", 1);
        if veil {
            let veil = t.hand(P1, "Autumn's Veil");
            t.cast(P1, veil).go();
            t.resolve();
        }
        let spell = t.hand(P1, name);
        t.cast_with(P1, spell, &[e(ring)]).expect("cast");
        let spell = t.g.stack[0];
        t.answer_targets(P0, &[e(spell)]);
        t.enter(P0, "Frilled Mystic");
        t.settle();
        assert_eq!(t.stack_len(), 2);
        assert_eq!(resolve_top_agreeing(&mut t), usize::from(able), "{name}");
        t.resolve_all();
        assert_eq!(t.on_battlefield(ring), able, "{name}");
    }
    // Swarm Intelligence: "Whenever you cast an instant or sorcery spell, you may copy that spell.
    // You may choose new targets for the copy." Display of Power "can't be copied".
    for name in ["Swarm Intelligence", "Display of Power"] {
        supported(name);
    }
    for (name, able) in [("Lightning Bolt", true), ("Display of Power", false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Swarm Intelligence");
        t.lands(P0, "Mountain", 3);
        let spell = t.hand(P0, name);
        let mut cast = t.cast(P0, spell);
        if able {
            cast = cast.target(P1);
        }
        cast.go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let asked = (t.asked()[from..].iter())
            .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
            .count();
        assert_eq!(asked > 0, able, "{name}");
        assert_eq!(t.stack_len(), 1 + usize::from(able), "{name}");
    }
}

#[test]
fn life_that_cant_be_lost_or_gained_isnt_offered_to_be() {
    cr!("608.2d", "101.2", "119.5", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Platinum Emperion: "Your life total can't change." Choice of Damnations: "Target opponent
    // chooses a number. You may have that player lose that much life. If you don't, that player
    // sacrifices all but that many permanents of their choice."
    for name in ["Choice of Damnations", "Platinum Emperion"] {
        supported(name);
    }
    for (keeper, able) in [("Hill Giant", true), ("Platinum Emperion", false)] {
        let mut t = TestGame::new(2);
        let keeper = t.battlefield(P1, keeper);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.lands(P0, "Swamp", 6);
        let choice = t.hand(P0, "Choice of Damnations");
        t.cast(P0, choice).target(P1).go();
        t.answer(P1, DecisionKind::Number, Answer::Number(1));
        t.answer_choose(P1, &[e(keeper)]);
        assert_eq!(resolve_agreeing(&mut t), usize::from(able));
        assert_eq!(t.life(P1), if able { 19 } else { 20 });
        assert!(t.on_battlefield(keeper));
        assert_eq!(t.on_battlefield(bears), able);
    }
    // Disciple of the Vault: "Whenever an artifact is put into a graveyard from the battlefield, you
    // may have target opponent lose 1 life."
    for emperion in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Disciple of the Vault");
        let ring = t.battlefield(P0, "Sol Ring");
        if emperion {
            t.battlefield(P1, "Platinum Emperion");
        }
        t.g.destroy(ring, None);
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(!emperion));
        assert_eq!(t.life(P1), if emperion { 20 } else { 19 });
    }
    // Eternity Vessel, with 20 charge counters: "Whenever a land you control enters, you may have
    // your life total become the number of charge counters on this artifact." Leyline of Punishment:
    // "Players can't gain life."
    for name in ["Eternity Vessel", "Leyline of Punishment"] {
        supported(name);
    }
    for (life, static_, able) in [
        (5, None, true),
        (5, Some("Leyline of Punishment"), false),
        (30, Some("Leyline of Punishment"), true),
        (5, Some("Platinum Emperion"), false),
        (30, Some("Platinum Emperion"), false),
    ] {
        let mut t = TestGame::new(2);
        t.enter(P0, "Eternity Vessel");
        if let Some(name) = static_ {
            t.battlefield(P0, name);
        }
        t.g.player_mut(P0).life = life;
        t.enter(P0, "Forest");
        t.settle();
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{static_:?}");
        assert_eq!(t.life(P0), if able { 20 } else { life }, "{static_:?}");
    }
}

#[test]
fn life_totals_that_cant_be_exchanged_arent_offered_to_be() {
    cr!("608.2d", "119.7", "119.8", "701.12a", "810.9e");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Mister Negative",
        "If a player can't gain life, that player can't exchange life totals with a player with a higher life total."
    );
    ruling!(
        "Platinum Emperion",
        "If an effect would cause you to exchange life totals with another player, the exchange won’t happen."
    );
    ruling!(
        "Axis of Mortality",
        "If the two targeted players are teammates, they can’t exchange life totals."
    );
    // Mister Negative: "When Mister Negative enters, you may exchange life totals with target
    // opponent. If you lost life this way, draw that many cards." Erebos, God of the Dead: "Your
    // opponents can't gain life."
    for name in ["Mister Negative", "Erebos, God of the Dead"] {
        supported(name);
    }
    for (mine, theirs, other, able) in [
        (12, 9, None, true),
        (12, 9, Some((P0, "Erebos, God of the Dead")), false),
        (9, 12, Some((P0, "Erebos, God of the Dead")), true),
        (12, 9, Some((P1, "Platinum Emperion")), false),
        (9, 12, Some((P1, "Platinum Emperion")), false),
    ] {
        let mut t = TestGame::new(2);
        if let Some((p, name)) = other {
            t.battlefield(p, name);
        }
        t.g.player_mut(P0).life = mine;
        t.g.player_mut(P1).life = theirs;
        let hand = t.hand_size(P0);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.enter(P0, "Mister Negative");
        t.settle();
        let asked = resolve_agreeing(&mut t);
        assert_eq!(asked, usize::from(able), "{mine} {theirs} {other:?}");
        let (now, drawn) = match able {
            true => ((theirs, mine), (mine - theirs).max(0)),
            false => ((mine, theirs), 0),
        };
        assert_eq!((t.life(P0), t.life(P1)), now, "{mine} {theirs} {other:?}");
        assert_eq!(t.hand_size(P0) as i32, hand as i32 + drawn);
    }
    // Axis of Mortality: "At the beginning of your upkeep, you may have two target players exchange
    // life totals."
    supported("Axis of Mortality");
    for (with, able) in [(P1, false), (P2, true)] {
        let teams = GameConfig::two_headed_giant(vec![0, 0, 1, 1]);
        let mut t = TestGame::with_config(4, teams);
        t.battlefield(P0, "Axis of Mortality");
        t.answer_targets(P0, &[Entity::Player(P0)]);
        t.answer_targets(P0, &[Entity::Player(with)]);
        t.g.lose_life(P2, 7);
        let life = t.life(P0);
        to_upkeep(&mut t);
        assert_eq!(resolve_agreeing(&mut t), usize::from(able), "{with:?}");
        assert_eq!(t.life(P0), if able { life - 7 } else { life });
    }
}

#[test]
fn what_cant_become_suspected_isnt_offered_to_be() {
    cr!("608.2d", "701.60d", "101.2", "118.12");
    interp!("impossible-choice-options-not-offered");
    // Frantic Scapegoat: "Whenever one or more other creatures you control enter, if this creature is
    // suspected, you may suspect one of the other creatures. If you do, this creature is no longer
    // suspected." Airtight Alibi: "Enchanted creature gets +2/+2 and can't become suspected."
    for name in ["Frantic Scapegoat", "Airtight Alibi"] {
        supported(name);
    }
    use mtg_engine::kwa::suspect_detain::{is_suspected, suspect};
    for alibi in [false, true] {
        let mut t = TestGame::new(2);
        let goat = t.battlefield(P0, "Frantic Scapegoat");
        assert!(suspect(&mut t.g, goat));
        let bears = t.enter(P0, "Grizzly Bears");
        t.settle();
        if alibi {
            let aura = t.battlefield(P0, "Airtight Alibi");
            t.g.attach(aura, e(bears));
            t.g.recompute();
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!alibi));
        assert_eq!(is_suspected(&t.g, bears), !alibi);
        assert_eq!(is_suspected(&t.g, goat), alibi);
    }
}

#[test]
fn the_top_card_of_an_empty_library_isnt_offered_to_be_manifested_or_cloaked() {
    cr!("608.2d", "701.40a", "701.58a");
    interp!("impossible-choice-options-not-offered");
    // Primordial Mist: "At the beginning of your end step, you may manifest the top card of your
    // library." Veiled Ascension: "At the beginning of your upkeep, you may cloak the top card of
    // your library."
    for (name, step) in [
        ("Primordial Mist", Step::End),
        ("Veiled Ascension", Step::Upkeep),
    ] {
        supported(name);
        for empty in [false, true] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            match step {
                Step::Upkeep => to_upkeep(&mut t),
                _ => {
                    t.set_step(P0, Step::PostcombatMain);
                    t.advance_to(P0, step);
                    t.settle();
                }
            }
            if empty {
                t.g.player_mut(P0).library.clear();
            }
            let before = t.g.battlefield.len();
            assert_eq!(resolve_agreeing(&mut t), usize::from(!empty), "{name}");
            let now = before + usize::from(!empty);
            assert_eq!(t.g.battlefield.len(), now, "{name}");
        }
    }
}

#[test]
fn exiling_until_something_leaves_isnt_offered_once_it_has_left() {
    cr!("608.2d", "610.3b");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Suspension Field",
        "If Suspension Field leaves the battlefield before its enters-the-battlefield ability resolves, the target creature won’t be exiled."
    );
    // Suspension Field: "When this enchantment enters, you may exile target creature with toughness
    // 3 or greater until this enchantment leaves the battlefield."
    supported("Suspension Field");
    for left in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_targets(P0, &[e(giant)]);
        let field = t.enter(P0, "Suspension Field");
        t.settle();
        if left {
            leave(&mut t, field);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!left));
        assert_eq!(t.on_battlefield(giant), left);
    }
}
