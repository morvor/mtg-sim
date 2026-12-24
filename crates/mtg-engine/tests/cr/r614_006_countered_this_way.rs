//! CR 614.1a, 614.6, 701.6a: "Counter target spell. If that spell is countered this way,
//! put it [somewhere] instead of into its owner's graveyard." The modified event moves the
//! card to the whole destination the replacement names: with time counters (Delay), to
//! the position its controller chooses (Hinder), onto the battlefield under the counter
//! spell's controller's control (Desertion).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, subtype_lists, Color};
use mtg_engine::*;

fn assert_supported(name: &str) {
    let c = mtg_engine::card::card(name);
    assert!(
        c.unsupported_text().is_empty(),
        "{name}: {:?}",
        c.unsupported_text()
    );
}

/// P1 casts `name` (with enough `land`s); returns the spell.
fn opponent_casts(t: &mut TestGame, name: &str, land: &str, n: usize) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, land, n);
    let c = t.hand(P1, name);
    t.g.turn.priority = Some(P1);
    t.cast(P1, c).go()
}

/// P0 counters `spell` with `counter` (paying with Islands).
fn counter_with(t: &mut TestGame, counter: &str, islands: usize, spell: ObjectId) {
    t.lands(P0, "Island", islands);
    let c = t.hand(P0, counter);
    t.g.turn.priority = Some(P0);
    t.cast(P0, c).target(spell).go();
    t.resolve();
}

fn has_suspend(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).chars.has_keyword(KeywordKind::Suspend)
}

#[test]
fn delay_exiles_the_spell_with_time_counters_and_it_gains_suspend() {
    cr!("614.1a", "614.6", "701.6a", "702.62a", "702.62b");
    ruling!(
        "Delay",
        "When the last time counter is removed from the exiled card, it's cast as a completely new spell."
    );
    assert_supported("Delay");
    let mut t = TestGame::new(2);
    let bears = opponent_casts(&mut t, "Grizzly Bears", "Forest", 2);
    counter_with(&mut t, "Delay", 2, bears);
    let exiled = t.g.current(bears);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert!(!t.in_graveyard(P1, "Grizzly Bears"));
    assert_eq!(t.counters(exiled, counters::TIME), 3);
    // It gained suspend: it's suspended, and counts down at its owner's upkeeps.
    assert!(has_suspend(&t, exiled));
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(exiled, counters::TIME), 2);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(exiled, counters::TIME), 2);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(exiled, counters::TIME), 1);
    // The last counter: its owner may cast it without paying its mana cost, and the
    // creature has haste.
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P1, true);
    t.resolve_all();
    let now = t.g.current(bears);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert_eq!(t.obj_now(now).controller, P1);
    assert!(t.obj_now(now).chars.has_keyword(KeywordKind::Haste));
    // The permanent is a new object: it doesn't keep the suspend Delay gave the card.
    assert!(!has_suspend(&t, now));
}

#[test]
fn a_card_that_already_has_suspend_doesnt_gain_another() {
    cr!("614.6", "702.62a");
    let mut t = TestGame::new(2);
    // Rift Bolt: sorcery, {2}{R}, suspend 1—{R}.
    let bolt = opponent_casts(&mut t, "Rift Bolt", "Mountain", 3);
    counter_with(&mut t, "Delay", 2, bolt);
    let exiled = t.g.current(bolt);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert_eq!(t.counters(exiled, counters::TIME), 3);
    let suspends = t
        .obj_now(exiled)
        .chars
        .keywords()
        .filter(|k| k.kind == KeywordKind::Suspend)
        .count();
    assert_eq!(suspends, 1);
    // One counter removed per upkeep (two instances would remove two).
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(exiled, counters::TIME), 2);
}

#[test]
fn delay_exiles_a_flashback_spell_with_counters_not_the_flashback_effect() {
    cr!("614.6", "616.1a", "702.34a");
    ruling!(
        "Delay",
        "If the target spell was cast with flashback, Delay's effect will exile it, not the flashback effect."
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let think = t.graveyard(P1, "Think Twice");
    t.lands(P1, "Island", 3);
    t.g.turn.priority = Some(P1);
    let spell = t
        .cast(P1, think)
        .method(CastMethod::Keyword(KeywordKind::Flashback))
        .go();
    counter_with(&mut t, "Delay", 2, spell);
    let exiled = t.g.current(think);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert_eq!(t.counters(exiled, counters::TIME), 3);
    assert!(has_suspend(&t, exiled));
}

#[test]
fn delay_exiles_a_face_down_spell_face_up() {
    cr!("614.6", "708.9");
    ruling!(
        "Delay",
        "If the target spell is face down, it'll be exiled face up."
    );
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 3);
    let angel = t.hand(P1, "Exalted Angel");
    t.g.turn.priority = Some(P1);
    let spell = t
        .cast(P1, angel)
        .method(CastMethod::FaceDown(KeywordKind::Morph))
        .go();
    assert!(t.obj_now(spell).face_down);
    counter_with(&mut t, "Delay", 2, spell);
    let exiled = t.g.current(angel);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert!(!t.obj_now(exiled).face_down);
    assert_eq!(t.counters(exiled, counters::TIME), 3);
    assert!(has_suspend(&t, exiled));
    // "It can't be cast face down when casting it without paying its mana cost": with the
    // last counter it's cast face up, and resolves as a face-up Exalted Angel.
    for _ in 0..3 {
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        t.advance_to(P0, Step::Upkeep);
    }
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P1, true);
    t.resolve_all();
    let now = t.g.current(angel);
    assert!(t.on_battlefield(now), "{}", t.dump_log());
    assert!(!t.obj_now(now).face_down);
    assert_eq!(t.obj_now(now).chars.name.as_str(), "Exalted Angel");
    assert_eq!(t.pt(now), (4, 5));
}

#[test]
fn hinders_controller_chooses_top_or_bottom() {
    cr!("614.6", "701.6a");
    ruling!(
        "Hinder",
        "Hinder's controller, not necessarily the controller of the countered spell, chooses where the countered spell goes."
    );
    assert_supported("Hinder");
    for (choice, bottom) in [(0, false), (1, true)] {
        let mut t = TestGame::new(2);
        for _ in 0..3 {
            t.library_top(P1, "Forest");
        }
        let bears = opponent_casts(&mut t, "Grizzly Bears", "Forest", 2);
        t.answer(P0, DecisionKind::Option, Answer::Index(choice));
        counter_with(&mut t, "Hinder", 3, bears);
        let now = t.g.current(bears);
        assert_eq!(t.zone(now), Zone::Library(P1));
        let lib = &t.g.player(P1).library;
        // The top of a library is its last card.
        let at = if bottom { lib[0] } else { *lib.last().unwrap() };
        assert_eq!(at, now);
        // P0 chose; P1 wasn't asked.
        let asked: Vec<PlayerId> = t
            .asked()
            .iter()
            .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
            .map(|(p, _)| *p)
            .collect();
        assert_eq!(asked, vec![P0]);
    }
}

#[test]
fn desertion_puts_a_creature_spell_onto_the_battlefield_under_your_control() {
    cr!("614.6", "701.6a", "110.2a");
    ruling!(
        "Desertion",
        "This spell includes a replacement effect. If the target is an artifact or creature spell, it never goes to the graveyard."
    );
    ruling!(
        "Desertion",
        "any effects that check if the original card was \"cast from your hand\" will not trigger"
    );
    assert_supported("Desertion");
    assert_supported("Coal Stoker");
    let mut t = TestGame::new(2);
    // Coal Stoker: "When ~ enters, if you cast it from your hand, add {R}{R}{R}."
    let stoker = opponent_casts(&mut t, "Coal Stoker", "Mountain", 4);
    counter_with(&mut t, "Desertion", 5, stoker);
    let now = t.g.current(stoker);
    assert!(t.on_battlefield(now));
    assert_eq!(t.obj_now(now).controller, P0);
    assert_eq!(t.obj_now(now).owner, P1);
    assert_eq!(t.graveyard_size(P1), 0);
    t.resolve_all();
    // Its enters ability didn't add mana: it wasn't cast from P0's hand.
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert_eq!(t.g.player(P1).mana_pool.total(), 0);
}

#[test]
fn what_applied_to_the_spell_doesnt_apply_to_the_card_desertion_puts_there() {
    cr!("400.7", "400.7a", "701.6a");
    // Thoughtlace: "Target spell or permanent becomes blue." It goes on applying to the
    // permanent a spell becomes as it resolves, but a countered spell becomes none: the card
    // is a new object.
    for desertion in [false, true] {
        let mut t = TestGame::new(2);
        let bears = opponent_casts(&mut t, "Grizzly Bears", "Forest", 2);
        counter_with(&mut t, "Thoughtlace", 1, bears);
        assert!(t.obj_now(bears).chars.colors.contains(Color::Blue));
        if desertion {
            counter_with(&mut t, "Desertion", 5, bears);
        }
        t.resolve_all();
        assert!(t.on_battlefield(bears));
        let colors = t.obj_now(bears).chars.colors;
        assert_eq!(colors.contains(Color::Blue), !desertion);
        assert_eq!(colors.contains(Color::Green), desertion);
    }
    // Leonardo, Sewer Samurai: "During your turn, you may cast creature spells with power or
    // toughness 1 or less from your graveyard. If you cast a spell this way, that creature
    // enters with a finality counter on it."
    for desertion in [false, true] {
        let mut t = TestGame::new(2);
        assert_supported("Leonardo, Sewer Samurai");
        t.battlefield(P1, "Leonardo, Sewer Samurai");
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Forest", 1);
        let elves = t.graveyard(P1, "Llanowar Elves");
        t.g.turn.priority = Some(P1);
        let spell = t.cast(P1, elves).go();
        if desertion {
            counter_with(&mut t, "Desertion", 5, spell);
        }
        t.resolve_all();
        assert!(t.on_battlefield(elves));
        let now = t.g.current(elves);
        assert_eq!(t.counters(now, "finality"), u32::from(!desertion));
    }
}

/// P1 casts `name` from `from` with `method`, answering yes to `optional` optional costs,
/// with `with` on P1's side of the battlefield. It resolves, or P0's Desertion counters it.
/// Returns the game with everything resolved, and the card.
fn cast_and_maybe_deserted(
    name: &str,
    from: Zone,
    method: CastMethod,
    optional: usize,
    with: &[&str],
    desertion: bool,
) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    for c in with {
        assert_supported(c);
        t.battlefield(P1, c);
    }
    assert_supported(name);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Forest", 8);
    let card = match from {
        Zone::Graveyard(_) => {
            // (Cards to exile for an escape cost.)
            for _ in 0..4 {
                t.graveyard(P1, "Forest");
            }
            t.graveyard(P1, name)
        }
        _ => t.hand(P1, name),
    };
    for _ in 0..optional {
        t.answer(P1, DecisionKind::OptionalCost, Answer::Bool(true));
    }
    t.g.turn.priority = Some(P1);
    let spell = t.cast(P1, card).method(method).go();
    if desertion {
        counter_with(&mut t, "Desertion", 5, spell);
    }
    t.resolve_all();
    (t, card)
}

#[test]
fn the_card_desertion_puts_there_wasnt_cast() {
    cr!("400.7", "400.7d", "614.12", "701.6a");
    ruling!(
        "Desertion",
        "any effects that check if the original card was \"cast from your hand\" will not trigger or otherwise consider the card to have been cast from your hand"
    );
    ruling!(
        "Epochrasite",
        "or if an effect let you put it directly onto the battlefield"
    );
    let hand = Zone::Hand(P1);
    let normal = CastMethod::Normal;
    for desertion in [false, true] {
        // "This creature enters with three +1/+1 counters on it if you didn't cast it from
        // your hand."
        let (t, card) =
            cast_and_maybe_deserted("Epochrasite", hand, normal.clone(), 0, &[], desertion);
        assert!(t.on_battlefield(card));
        let now = t.g.current(card);
        assert_eq!(t.counters(now, "+1/+1"), if desertion { 3 } else { 0 });
        // Containment Priest: "If a nontoken creature would enter and it wasn't cast, exile
        // it instead."
        let priest = &["Containment Priest"];
        let (t, card) =
            cast_and_maybe_deserted("Grizzly Bears", hand, normal.clone(), 0, priest, desertion);
        let zone = if desertion {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(t.zone(card), zone);
    }
}

#[test]
fn what_was_paid_and_chosen_for_the_spell_isnt_known_of_the_card_desertion_puts_there() {
    cr!("400.7d", "607.2d", "614.12", "701.6a", "702.33e", "702.138b", "702.138c");
    let hand = Zone::Hand(P1);
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let normal = CastMethod::Normal;
    // "This artifact enters with a charge counter on it for each time it was kicked." "If this
    // creature was kicked, it enters with three +1/+1 counters on it and with trample." "This
    // creature escapes with three +1/+1 counters on it."
    for (name, from, method, kind, n) in [
        ("Everflowing Chalice", hand, normal.clone(), "charge", 1),
        ("Kavu Titan", hand, normal.clone(), "+1/+1", 3),
        ("Voracious Typhon", Zone::Graveyard(P1), escape, "+1/+1", 3),
    ] {
        for desertion in [false, true] {
            let kicked = usize::from(from == hand);
            let (t, card) =
                cast_and_maybe_deserted(name, from, method.clone(), kicked, &[], desertion);
            assert!(t.on_battlefield(card), "{name}");
            let now = t.g.current(card);
            assert_eq!(
                t.counters(now, kind),
                if desertion { 0 } else { n },
                "{name}"
            );
            if name == "Kavu Titan" {
                let trample = t.obj_now(card).chars.has_keyword(KeywordKind::Trample);
                assert_eq!(trample, !desertion);
            }
        }
    }
    // Caller of the Hunt: "As an additional cost to cast this spell, choose a creature type."
    // Its power and toughness are the number of creatures of the chosen type: with none
    // chosen, it's 0/0.
    for desertion in [false, true] {
        let mut t = TestGame::new(2);
        assert_supported("Caller of the Hunt");
        t.battlefield(P0, "Grizzly Bears");
        let types = &subtype_lists().creature;
        let bear = types.iter().position(|x| x == "Bear").unwrap();
        t.answer(P1, DecisionKind::Option, Answer::Index(bear));
        let caller = opponent_casts(&mut t, "Caller of the Hunt", "Forest", 3);
        if desertion {
            counter_with(&mut t, "Desertion", 5, caller);
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(caller), !desertion);
    }
}

#[test]
fn a_double_faced_card_desertion_puts_there_has_its_front_face_up() {
    cr!("400.7", "701.6a", "712.10");
    ruling!(
        "Halvar, God of Battle // Sword of the Realms",
        "If an effect puts a double-faced card onto the battlefield, it enters with its front face up."
    );
    // Halvar, God of Battle // Sword of the Realms, cast as the Equipment that's its back
    // face. (The spell that resolves keeps the face it has.)
    let back = CastMethod::Half(1);
    for desertion in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Plains", 2);
        let card = t.hand(P1, "Halvar, God of Battle");
        t.g.turn.priority = Some(P1);
        let sword = t.cast(P1, card).method(back.clone()).go();
        assert_eq!(t.obj_now(sword).chars.name, "Sword of the Realms");
        if desertion {
            counter_with(&mut t, "Desertion", 5, sword);
        }
        t.resolve_all();
        assert!(t.on_battlefield(card));
        let face = if desertion {
            "Halvar, God of Battle"
        } else {
            "Sword of the Realms"
        };
        assert_eq!(t.obj_now(card).chars.name, face);
    }
}

#[test]
fn a_spell_chosen_as_a_source_isnt_the_creature_desertion_puts_there() {
    cr!("400.7", "400.7c", "609.7a", "701.6a");
    // Circle of Protection: Red: "{1}: The next time a red source of your choice would deal
    // damage to you this turn, prevent that damage." P1 chooses their Keldon Marauders spell
    // ("When this creature enters or leaves the battlefield, it deals 1 damage to target
    // player or planeswalker."). That's also the creature it becomes, but not the one P0's
    // Desertion puts onto the battlefield.
    for desertion in [false, true] {
        let mut t = TestGame::new(2);
        assert_supported("Circle of Protection: Red");
        assert_supported("Keldon Marauders");
        let circle = t.battlefield(P1, "Circle of Protection: Red");
        let marauders = opponent_casts(&mut t, "Keldon Marauders", "Mountain", 3);
        t.answer_choose(P1, &[Entity::Object(marauders)]);
        t.activate(P1, circle, 0, &[]).unwrap();
        t.resolve();
        let controller = if desertion { P0 } else { P1 };
        if desertion {
            t.lands(P0, "Island", 5);
            let c = t.hand(P0, "Desertion");
            t.g.turn.priority = Some(P0);
            t.cast(P0, c).target(marauders).go();
        }
        t.answer_targets(controller, &[Entity::Player(P1)]);
        t.resolve_all();
        assert!(t.on_battlefield(marauders));
        assert_eq!(t.obj_now(marauders).controller, controller);
        assert_eq!(t.life(P1), if desertion { 19 } else { 20 });
    }
}

#[test]
fn a_spell_desertion_countered_is_still_known_as_it_was_cast() {
    cr!("608.2h", "701.6a", "702.33d", "702.160a", "719.3b");
    // Rumbling Aftershocks: "Whenever you cast a kicked spell, you may have this enchantment
    // deal damage to any target equal to the number of times that spell was kicked." The
    // ability resolves after Desertion has countered the spell: it uses the spell as it last
    // existed on the stack.
    let mut t = TestGame::new(2);
    assert_supported("Rumbling Aftershocks");
    t.battlefield(P1, "Rumbling Aftershocks");
    t.answer(P1, DecisionKind::OptionalCost, Answer::Bool(true));
    t.answer_yes(P1, true);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    let titan = opponent_casts(&mut t, "Kavu Titan", "Forest", 5);
    t.settle();
    let life = t.life(P0);
    counter_with(&mut t, "Desertion", 5, titan);
    assert!(t.on_battlefield(titan));
    assert_eq!(t.life(P0), life, "the ability is still on the stack");
    t.resolve_all();
    assert_eq!(t.life(P0), life - 1);

    // Kaervek the Merciless: "Whenever an opponent casts a spell, Kaervek deals damage equal
    // to that spell's mana value to any target." A prototyped Blitz Automaton spell's is 3;
    // its card enters with its normal characteristics, 6/4 with mana value 7.
    ruling!(
        "Kaervek the Merciless",
        "It resolves even if that spell is countered."
    );
    let mut t = TestGame::new(2);
    assert_supported("Kaervek the Merciless");
    assert_supported("Blitz Automaton");
    t.battlefield(P0, "Kaervek the Merciless");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 3);
    let card = t.hand(P1, "Blitz Automaton");
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.g.turn.priority = Some(P1);
    let prototype = CastMethod::Keyword(KeywordKind::Prototype);
    let automaton = t.cast(P1, card).method(prototype).go();
    t.settle();
    let life = t.life(P1);
    counter_with(&mut t, "Desertion", 5, automaton);
    assert_eq!(t.pt(t.g.current(card)), (6, 4));
    assert_eq!(t.life(P1), life, "the ability is still on the stack");
    t.resolve_all();
    assert_eq!(t.life(P1), life - 3);
}

#[test]
fn desertion_puts_a_noncreature_nonartifact_spell_into_the_graveyard() {
    cr!("614.6", "701.6a");
    let mut t = TestGame::new(2);
    let bolt = opponent_casts(&mut t, "Divination", "Island", 3);
    counter_with(&mut t, "Desertion", 5, bolt);
    assert!(t.in_graveyard(P1, "Divination"));
}

#[test]
fn desertion_does_nothing_to_a_spell_that_cant_be_countered() {
    cr!("701.6a", "614.6");
    ruling!(
        "Desertion",
        "If the spell is not countered (because the spell it targets can't be countered), then this card's ability does not put the card onto the battlefield."
    );
    let mut t = TestGame::new(2);
    let tyrant = opponent_casts(&mut t, "Carnage Tyrant", "Forest", 6);
    counter_with(&mut t, "Desertion", 5, tyrant);
    assert_eq!(t.zone(tyrant), Zone::Stack);
    t.resolve();
    let now = t.g.current(tyrant);
    assert!(t.on_battlefield(now));
    assert_eq!(t.obj_now(now).controller, P1);
}

#[test]
fn a_flashback_spell_hindered_is_still_exiled() {
    cr!("614.6", "616.1a", "616.1e", "702.34a");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let think = t.graveyard(P1, "Think Twice");
    t.lands(P1, "Island", 3);
    t.g.turn.priority = Some(P1);
    let spell = t
        .cast(P1, think)
        .method(CastMethod::Keyword(KeywordKind::Flashback))
        .go();
    // Hinder's self-replacement effect puts it into the library instead of the graveyard;
    // flashback's "exile it instead of putting it anywhere else" then applies.
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    counter_with(&mut t, "Hinder", 3, spell);
    let now = t.g.current(think);
    assert_eq!(t.zone(now), Zone::Exile);
}
