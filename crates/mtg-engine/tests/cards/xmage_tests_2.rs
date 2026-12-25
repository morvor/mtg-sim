//! Situations that XMage's own tests led to (docs/xmage-tests/README.md) and in which this
//! engine was wrong, played on our own from the rules, the Oracle texts and the rulings.

use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::kw::saddle::is_saddled;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

/// Activates the ability of `source` whose text starts with `prefix`.
fn activate(t: &mut TestGame, p: PlayerId, source: ObjectId, prefix: &str) {
    t.g.recompute();
    let source = t.g.current(source);
    let uid =
        t.g.obj(source)
            .chars
            .abilities
            .iter()
            .find(|a| matches!(a.kind, AbilityKind::Activated(_)) && a.text.starts_with(prefix))
            .map(|a| a.uid)
            .unwrap_or_else(|| panic!("no ability {prefix:?}"));
    t.g.turn.priority = Some(p);
    t.g.activate_ability(p, source, uid).expect(prefix);
    t.g.flush_events();
}

/// A token copy's linked abilities are linked to each other: its protection is from the
/// card its own ability exiled, whatever the copied permanent exiled.
#[test]
fn a_token_copy_of_mirror_golem_is_protected_by_its_own_imprinted_card() {
    cr!("607.2a", "607.5", "702.16e", "707.2");
    supported("Mirror Golem");
    let mut t = TestGame::new(2);
    let golem = t.battlefield(P0, "Mirror Golem");
    let card = t.graveyard(P1, "Divination");
    t.lands(P0, "Island", 4);
    let sketch = t.hand(P0, "Relm's Sketching");
    t.cast(P0, sketch).target(golem).go();
    t.answer_targets(P0, &[obj(card)]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_exile("Divination"));
    let token = *t
        .named_on_battlefield("Mirror Golem")
        .iter()
        .find(|o| **o != golem)
        .expect("a token");
    // Protection from sorceries, for the token alone.
    t.lands(P0, "Mountain", 4);
    let wrath = t.hand(P0, "Storm's Wrath");
    assert!(t.g.protected_from(token, wrath));
    assert!(!t.g.protected_from(golem, wrath));
    t.cast(P0, wrath).go();
    t.resolve_all();
    assert!(!t.on_battlefield(golem));
    assert!(t.on_battlefield(token), "{}", t.dump_log());
}

/// A Mount that left the battlefield after its saddle ability was activated and came back
/// is a new object, which the ability doesn't make saddled.
#[test]
fn a_mount_blinked_in_response_to_its_saddle_ability_isnt_saddled() {
    cr!("400.7", "702.171a", "702.171b");
    ruling!(
        "Fortune, Loyal Steed",
        "It won't stop being saddled until the turn ends or it leaves the battlefield."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let steed = t.battlefield(P0, "Fortune, Loyal Steed");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Plains", 1);
    let shift = t.hand(P0, "Cloudshift");
    t.answer_choose(P0, &[obj(bears)]);
    activate(&mut t, P0, steed, "Saddle");
    t.cast(P0, shift).target(steed).go();
    t.resolve_all();
    let back = t.g.current(steed);
    assert!(back != steed && t.on_battlefield(back));
    assert!(!is_saddled(&t.g, back));
}

/// "Choose up to three Doctors. You may exile all other creatures.": other than the chosen
/// ones.
#[test]
fn the_day_of_the_doctor_spares_the_chosen_doctors() {
    cr!("608.2c", "715.2b");
    ruling!(
        "The Day of the Doctor",
        "As the last chapter ability resolves, you may choose to exile all other creatures even if you didn't choose any Doctors."
    );
    supported("The Day of the Doctor");
    let mut t = TestGame::new(2);
    let saga = t.battlefield(P0, "The Day of the Doctor");
    t.g.objects[saga.0 as usize]
        .counters
        .insert(counters::LORE.into(), 3);
    let tenth = t.battlefield(P0, "The Tenth Doctor");
    let ninth = t.battlefield(P0, "The Ninth Doctor");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_choose(P0, &[obj(tenth)]);
    t.answer_yes(P0, true);
    t.g.add_counters(obj(saga), counters::LORE, 1, None);
    t.g.flush_events();
    t.resolve_all();
    assert!(t.on_battlefield(tenth), "{}", t.dump_log());
    for gone in [ninth, bears, giant] {
        assert_eq!(t.zone(gone), Zone::Exile);
    }
    assert_eq!(t.life(P0), 7);
}

/// With two cards exiled, a creature card and a sorcery card, putting the permanent card
/// onto the battlefield still puts the other one into its owner's hand.
#[test]
fn the_creation_of_avacyn_returns_what_cant_enter_to_hand() {
    cr!("304.4", "307.4", "608.2c");
    ruling!(
        "The Creation of Avacyn",
        "Regardless of what you choose, any remaining exiled cards will be put into their owners' hands."
    );
    for put in [true, false] {
        let mut t = TestGame::new(2);
        let res = t.battlefield(P0, "Strionic Resonator");
        let giant = t.library_top(P0, "Hill Giant");
        let divination = t.library_top(P0, "Divination");
        for _ in 0..3 {
            t.library_top(P0, "Forest");
        }
        t.enter(P0, "The Creation of Avacyn");
        t.settle();
        let top = *t.g.stack.last().unwrap();
        t.lands(P0, "Wastes", 2);
        t.answer_targets(P0, &[obj(top)]);
        activate(&mut t, P0, res, "{2}");
        t.answer_choose(P0, &[obj(giant)]);
        t.answer_choose(P0, &[obj(divination)]);
        t.resolve_all();
        for _ in 0..2 {
            t.advance_to(P1, Step::PrecombatMain);
            t.answer_yes(P0, put);
            t.advance_to(P0, Step::PrecombatMain);
            t.resolve_all();
        }
        assert!(t.in_hand(P0, "Divination"), "put: {put}\n{}", t.dump_log());
        assert_eq!(t.in_hand(P0, "Hill Giant"), !put, "put: {put}");
        assert_eq!(!t.named_on_battlefield("Hill Giant").is_empty(), put);
    }
}

/// "This Aura deals 1 damage to that player or a planeswalker that player controls.": with
/// no planeswalker there's nothing to choose.
#[test]
fn curse_of_the_pierced_heart_cant_choose_a_planeswalker_there_isnt() {
    cr!("608.2d");
    supported("Curse of the Pierced Heart");
    for walker in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 2);
        let curse = t.hand(P0, "Curse of the Pierced Heart");
        t.cast(P0, curse).target(P1).go();
        t.resolve_all();
        let pw = walker.then(|| t.battlefield(P1, "Jace Beleren"));
        if let Some(pw) = pw {
            t.g.objects[pw.0 as usize]
                .counters
                .insert(counters::LOYALTY.into(), 3);
        }
        // Whoever answers "the planeswalker" can only when there's one.
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.advance_to(P1, Step::Draw);
        let options = t
            .asked()
            .iter()
            .filter(|(p, d)| *p == P0 && matches!(d, Decision::ChooseOption { .. }))
            .count();
        assert_eq!(options, usize::from(walker));
        assert_eq!(t.life(P1), if walker { 20 } else { 19 });
        if let Some(pw) = pw {
            assert_eq!(t.counters(pw, counters::LOYALTY), 2);
        }
    }
}

/// {B/P} announced to be paid with {B} is a {B} in the cost, which K'rrik lets 2 life pay:
/// so Trinisphere counts it as a mana.
#[test]
fn a_phyrexian_symbol_announced_as_black_may_be_paid_with_krriks_life() {
    cr!("107.4f", "601.2b", "601.2f", "118.13a");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "If you choose to pay {B} this way, K'rrik's ability allows you to pay life rather than pay that mana."
    );
    // Dismember, {1}{B/P}{B/P}, with three Swamps under Trinisphere: with both symbols {B},
    // the cost has three mana already, and P0 may still pay 4 life rather than {B}{B}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    t.battlefield(P0, "Trinisphere");
    let giant = t.battlefield(P1, "Hill Giant");
    let swamps = t.lands(P0, "Swamp", 3);
    let dismember = t.hand(P0, "Dismember");
    // "How will you pay {B/P}?": either way, {B}, 2 life; then "How will you pay {B}?".
    for i in [1, 1, 2, 2] {
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
    }
    t.cast(P0, dismember).target(giant).go();
    assert_eq!(t.life(P0), 16);
    let tapped = swamps.iter().filter(|l| t.obj_now(**l).tapped).count();
    assert_eq!(tapped, 1);
    // Announced as 2 life each, it's {1} and 4 life, which Trinisphere makes {3} and 4 life.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "K'rrik, Son of Yawgmoth");
    t.battlefield(P0, "Trinisphere");
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Wastes", 1);
    let dismember = t.hand(P0, "Dismember");
    for _ in 0..2 {
        t.answer(P0, DecisionKind::Option, Answer::Index(2));
    }
    assert!(t.cast(P0, dismember).target(giant).try_go().is_err());
}

/// A Cathedral Membrane that died and came back is a new object: what the one it was blocked
/// in the turn's first combat isn't what it blocked in the second.
#[test]
fn cathedral_membrane_damages_only_what_it_blocked_as_this_object_this_combat() {
    cr!("400.7", "506.1", "509.1g", "603.10a");
    supported("Cathedral Membrane");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Moraug, Fury of Akoum");
    let wurm = t.battlefield(P0, "Autochthon Wurm");
    let giant = t.battlefield(P0, "Gigantosaurus");
    let wall = t.battlefield(P1, "Cathedral Membrane");
    let mountain = t.hand(P0, "Mountain");
    t.lands(P1, "Plains", 5);
    let recovery = t.hand(P1, "Miraculous Recovery");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wurm, Entity::Player(P1))], &[(wall, wurm)]);
    t.advance_to(P0, Step::PostcombatMain);
    t.resolve_all();
    assert_eq!(t.obj_now(wurm).damage, 6, "{}", t.dump_log());
    // Landfall: another combat, for which the wall is back.
    t.play_land(P0, mountain).expect("a land to play");
    let dead = t.g.current(wall);
    t.cast(P1, recovery).target(dead).go();
    t.resolve_all();
    let wall = t.g.current(dead);
    assert!(t.on_battlefield(wall));
    t.advance_to(P0, Step::BeginningOfCombat);
    let at = Entity::Player(P1);
    t.attack(&[(wurm, at), (giant, at)], &[(wall, giant)]);
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Cathedral Membrane"), "{}", t.dump_log());
    // (It has the +1/+1 counter Miraculous Recovery put on it.)
    assert_eq!(t.obj_now(giant).damage, 7, "{}", t.dump_log());
    assert_eq!(t.obj_now(wurm).damage, 6, "{}", t.dump_log());
}

/// Treetop Village's own mana doesn't pay for making it a creature while two Forests will.
#[test]
fn an_animated_land_isnt_tapped_for_its_own_ability_if_others_pay() {
    cr!("601.2g", "602.2b");
    interp!("automatic-mana-payment");
    for forests in [2, 1] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let village = t.battlefield(P0, "Treetop Village");
        t.lands(P0, "Forest", forests);
        activate(&mut t, P0, village, "{1}{G}");
        assert_eq!(t.obj_now(village).tapped, forests == 1);
    }
}

/// "If no spells were cast last turn" isn't true in the first turn of a game, restarted or
/// not: there was no last turn.
#[test]
fn a_werewolf_doesnt_transform_in_a_games_first_upkeep() {
    cr!("603.4", "728.1");
    interp!("no-spells-cast-last-turn-without-a-last-turn");
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    let logger = t.battlefield(P0, "Hinterland Logger // Timber Shredder");
    (t.g.turn.number, t.g.players[0].turns_taken) = (0, 0);
    t.g.begin_turn(P0, false);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.g.turn.number, 1);
    assert_eq!(t.obj_now(logger).chars.name.as_str(), "Hinterland Logger");
    // No spell was cast in the first turn: it transforms in the second one's upkeep.
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.obj_now(logger).chars.name.as_str(), "Timber Shredder");
    // Karn exiles it, no spell is cast, and the game restarts.
    t.advance_to(P0, Step::PrecombatMain);
    let karn = t.battlefield(P0, "Karn Liberated");
    let karn_now = &mut t.g.objects[karn.0 as usize];
    karn_now.counters.insert("loyalty".into(), 30);
    t.activate(P0, karn, 1, &[Entity::Object(logger)]).unwrap();
    t.resolve();
    t.g.objects[karn.0 as usize].activations_this_turn.clear();
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    assert_eq!(t.g.turn.number, 1);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.named_on_battlefield("Hinterland Logger").len(), 1);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.named_on_battlefield("Timber Shredder").len(), 1);
}

/// Feather, Radiant Arbiter blinked in response to its ability is another creature as the
/// ability resolves: a copy of the spell may target it.
#[test]
fn a_feather_that_came_back_is_another_creature_for_its_old_ability() {
    cr!("400.7", "707.10e", "608.2b");
    supported("Feather, Radiant Arbiter");
    let mut t = TestGame::new(2);
    let feather = t.battlefield(P0, "Feather, Radiant Arbiter");
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Plains", 1);
    let growth = t.hand(P0, "Giant Growth");
    let cloudshift = t.hand(P0, "Cloudshift");
    t.cast(P0, growth).target(feather).go();
    t.settle();
    t.cast(P0, cloudshift).target(feather).go();
    t.answer_yes(P0, false);
    while t.stack_len() > 2 {
        t.resolve();
    }
    let back = t.named_on_battlefield("Feather, Radiant Arbiter")[0];
    assert_ne!(back, feather);
    for _ in 0..2 {
        t.answer_yes(P0, true);
    }
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(vec![obj(back)]),
    );
    t.resolve_all();
    assert_eq!(t.pt(back), (7, 6), "{}", t.dump_log());
}

/// "Destroy up to one target artifact. Put a +1/+1 counter on up to one target creature",
/// targeting only Ink-Treader Nephilim, is copied for each other creature, artifact or not:
/// each copy has as many targets as the spell, one.
#[test]
fn a_spell_with_an_unused_target_is_copied_for_each_creature_its_target_could_be() {
    cr!("707.10d", "707.10c");
    ruling!(
        "Zevlor, Elturel Exile",
        "targeting only a creature, the copies can each legally target a single creature."
    );
    supported("Explosive Entry");
    let mut t = TestGame::new(2);
    let nephilim = t.battlefield(P0, "Ink-Treader Nephilim");
    let lion = t.battlefield(P0, "Silvercoat Lion");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let thopter = t.battlefield(P1, "Ornithopter");
    t.lands(P0, "Mountain", 2);
    let entry = t.hand(P0, "Explosive Entry");
    t.answer(P0, DecisionKind::Targets, Answer::Entities(vec![]));
    let at = Answer::Entities(vec![obj(nephilim)]);
    t.answer(P0, DecisionKind::Targets, at);
    t.cast(P0, entry).go();
    t.resolve_all();
    let pts = [nephilim, lion, bears, thopter].map(|o| t.pt(o));
    assert_eq!(pts, [(4, 4), (3, 3), (3, 3), (1, 3)], "{}", t.dump_log());
}

/// A blocker Kusari-Gama's creature damaged that came back is another creature (CR 400.7):
/// it's dealt damage as one.
#[test]
fn kusari_gama_damages_a_blocker_that_came_back() {
    cr!("400.7");
    supported("Kusari-Gama");
    let mut t = TestGame::new(2);
    let gama = t.battlefield(P0, "Kusari-Gama");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(gama, obj(bears));
    let spider = t.battlefield(P1, "Giant Spider");
    let courser = t.battlefield(P1, "Centaur Courser");
    t.lands(P1, "Plains", 1);
    let shift = t.hand(P1, "Cloudshift");
    t.advance_to(P0, Step::BeginningOfCombat);
    let attack = vec![(bears, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    let block = Answer::Blockers(vec![(spider, bears)]);
    t.answer(P1, DecisionKind::Blockers, block);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.cast(P1, shift).target(spider).go();
    t.resolve_all();
    let back = t.g.current(spider);
    assert!(back != spider && t.on_battlefield(back));
    assert_eq!(t.obj_now(courser).damage, 2, "{}", t.dump_log());
    assert_eq!(t.obj_now(back).damage, 2, "{}", t.dump_log());
}

/// With no nonland card to exile, its mana value can't be determined: the difference is
/// counted with 0 (CR 107.2).
#[test]
fn lady_loki_counts_a_card_that_isnt_there_as_0() {
    cr!("107.2");
    interp!("comparison-with-a-missing-object-is-false");
    supported("Lady Loki, Agent of Chaos");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lady Loki, Agent of Chaos");
    t.g.players[0].library.clear();
    t.library_top(P0, "Mountain");
    t.library_top(P0, "Mountain");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.resolve_all();
    assert!(t.g.players[0].library.is_empty());
    // The Bolt itself was exiled.
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

/// Sauron, Dino Devotee attacks alone: with no other creature to target, its second mode
/// can't be chosen (CR 603.3c).
#[test]
fn a_triggered_abilitys_mode_without_a_legal_target_cant_be_chosen() {
    cr!("603.3c", "700.2b");
    supported("Sauron, Dino Devotee");
    let mut t = TestGame::new(2);
    let sauron = t.battlefield(P0, "Sauron, Dino Devotee");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.attack(&[(sauron, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(t.obj_now(sauron).counters.is_empty());
    assert_eq!((t.life(P0), t.life(P1)), (23, 16), "{}", t.dump_log());
}
