//! CR 608.2h: an effect that lasts refers to what was chosen as it began, whatever is
//! chosen for the same object afterwards. A copy of the ability has the same source (CR
//! 707.10b) and makes its own choice, and an ability that resolves again chooses again.

use crate::r601_audit_common::{can_cast, supported};
use crate::r613_audit_common::activate_containing;
use mtg_engine::decision::Answer;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// The triggered ability on top of the stack, copied by Strionic Resonator.
fn copy_the_trigger(t: &mut TestGame) {
    let resonator = t.battlefield(P0, "Strionic Resonator");
    t.lands(P0, "Wastes", 2);
    let ability = *t.g.stack.last().unwrap();
    t.activate(P0, resonator, 0, &[obj(ability)])
        .expect("Strionic Resonator");
    t.resolve();
    assert_eq!(t.stack_len(), 2);
}

/// P0 attacks P1 with `attackers`; their abilities are on the stack.
fn attack(t: &mut TestGame, attackers: &[ObjectId]) {
    let attackers = attackers.iter().map(|a| (*a, Entity::Player(P1)));
    t.set_step(P0, Step::BeginningOfCombat);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(attackers.collect()),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.settle();
}

fn choose(t: &mut TestGame, kind: DecisionKind, answers: [Answer; 2]) {
    for a in answers {
        t.answer(P0, kind, a);
    }
}

/// The index of `c` among the colors offered.
fn color(c: Color) -> Answer {
    Answer::Index(Color::ALL.iter().position(|x| *x == c).unwrap())
}

/// The index of `kind` among the planeswalker types offered.
fn planeswalker(kind: &str) -> Answer {
    let types = planeswalker_types();
    Answer::Index(types.iter().position(|t| t == kind).unwrap())
}

/// "Choose a card name. Spells with the chosen name cost {1} less to cast this turn."
/// (Cheering Fanatic, whenever it attacks), and a copy of that ability, each with its own
/// answer. Then, in P0's second main phase, whether P0 can cast each card with that many
/// lands of that name alone.
fn cheering_fanatic(names: [Answer; 2], cards: &[(&str, &str, usize, bool)]) {
    supported("Cheering Fanatic");
    let mut t = TestGame::new(2);
    let fanatic = t.battlefield(P0, "Cheering Fanatic");
    attack(&mut t, &[fanatic]);
    copy_the_trigger(&mut t);
    choose(&mut t, DecisionKind::Name, names);
    t.resolve_all();
    t.advance_to(P0, Step::PostcombatMain);
    for (name, land, n, castable) in cards {
        let lands = t.lands(P0, land, *n);
        let card = t.hand(P0, name);
        let can = can_cast(&mut t, P0, card, CastMethod::Normal);
        assert_eq!(can, *castable, "{name}");
        for land in lands {
            t.g.objects[land.0 as usize].tapped = true;
        }
    }
}

#[test]
fn cheering_fanatics_two_names() {
    cr!("608.2h", "601.2f", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    ruling!(
        "Strionic Resonator",
        "Any such choices will be made separately when the copy resolves"
    );
    // {2}{U} for two mana, {3}{R} for three; {2}{R}, another card's cost, for no less.
    cheering_fanatic(
        ["Divination", "Hill Giant"].map(|n| Answer::Text(n.into())),
        &[
            ("Divination", "Island", 2, true),
            ("Hill Giant", "Mountain", 3, true),
            ("Gray Ogre", "Mountain", 2, false),
        ],
    );
}

#[test]
fn an_effect_that_began_with_no_name_chosen_never_gets_one() {
    cr!("608.2h", "601.2f");
    interp!(
        "lasting-effect-keeps-the-choice-it-began-with",
        "default-card-name"
    );
    // The copy names nothing, then the ability itself names Hill Giant: {3}{R} costs {1}
    // less, not {2}.
    cheering_fanatic(
        [Answer::Default, Answer::Text("Hill Giant".into())],
        &[
            ("Hill Giant", "Mountain", 2, false),
            ("Hill Giant", "Mountain", 3, true),
        ],
    );
}

#[test]
fn clone_sagas_two_names() {
    cr!("608.2h", "603.7a", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("The Clone Saga");
    // "III — Choose a card name. Whenever a creature with the chosen name deals combat damage
    // to a player this turn, draw a card."
    for (attacker, damage, drawn) in [
        ("Grizzly Bears", 2, 1),
        ("Hill Giant", 3, 1),
        ("Gray Ogre", 2, 0),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let saga = t.battlefield(P0, "The Clone Saga");
        let attacker_id = t.battlefield(P0, attacker);
        for lore in [2, 1] {
            t.resolve_all();
            t.g.add_counters(obj(saga), counters::LORE, lore, None);
            t.g.flush_events();
            t.settle();
        }
        assert_eq!(t.stack_len(), 1, "chapter III");
        copy_the_trigger(&mut t);
        let names = ["Grizzly Bears", "Hill Giant"].map(|n| Answer::Text(n.into()));
        choose(&mut t, DecisionKind::Name, names);
        t.resolve_all();
        let hand = t.hand_size(P0);
        attack(&mut t, &[attacker_id]);
        t.advance_to(P0, Step::PostcombatMain);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - damage);
        // One ability for each name, not two for the last one.
        assert_eq!(t.hand_size(P0), hand + drawn, "{attacker}");
    }
}

#[test]
fn sungold_sentinels_and_skrelvs_two_colors() {
    cr!("608.2h", "611.2c", "509.1b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    // "This creature gains hexproof from that color until end of turn and can't be blocked by
    // creatures of that color this turn."
    // "It can't be blocked by creatures of that color this turn."
    for name in ["Sungold Sentinel", "Skrelv, Defector Mite"] {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let source = t.battlefield(P0, name);
        let attacker = match name {
            "Sungold Sentinel" => source,
            _ => t.battlefield(P0, "Craw Wurm"),
        };
        // Coven: powers 3, 2 and 6 (or 1, 2 and 6).
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Craw Wurm");
        t.lands(P0, "Plains", 4);
        let blockers = ["Hill Giant", "Grizzly Bears", "Air Elemental"];
        let [red, green, blue] = blockers.map(|n| t.battlefield(P1, n));
        for c in [Color::Red, Color::Green] {
            let targets: &[Entity] = match name {
                "Sungold Sentinel" => &[],
                // {W/P}: white mana.
                _ => {
                    t.answer(P0, DecisionKind::Option, Answer::Index(0));
                    &[obj(attacker)]
                }
            };
            t.answer(P0, DecisionKind::Option, color(c));
            t.g.objects[source.0 as usize].tapped = false;
            t.g.objects[source.0 as usize].summoning_sick = false;
            activate_containing(&mut t, P0, source, "Choose a color", targets);
        }
        // One that enters after the effects began (CR 611.2c).
        let late = t.battlefield(P1, "Gray Ogre");
        attack(&mut t, &[attacker]);
        t.g.recompute();
        let can = [red, green, late, blue].map(|b| t.g.can_block(b, attacker));
        assert_eq!(can, [false, false, false, true], "{name}");
    }
}

#[test]
fn zombie_boas_two_colors() {
    cr!("608.2h", "603.7a");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Zombie Boa");
    // "Choose a color. Whenever this creature becomes blocked by a creature of that color this
    // turn, destroy that creature."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let boa = t.battlefield(P0, "Zombie Boa");
    t.lands(P0, "Swamp", 4);
    let [red, green, blue] =
        ["Hill Giant", "Craw Wurm", "Air Elemental"].map(|n| t.battlefield(P1, n));
    for c in [Color::Red, Color::Green] {
        t.answer(P0, DecisionKind::Option, color(c));
        activate_containing(&mut t, P0, boa, "Choose a color", &[]);
    }
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(red, boa), (green, boa), (blue, boa)]),
    );
    attack(&mut t, &[boa]);
    t.advance_to(P0, Step::DeclareBlockers);
    t.settle();
    t.resolve_all();
    let there = [red, green, blue].map(|b| t.on_battlefield(b));
    assert_eq!(there, [false, false, true]);
}

/// A green and white creature becomes blocking for both colors chosen, so it's destroyed twice:
/// one regeneration shield doesn't save it, two do.
#[test]
fn zombie_boas_two_colors_destroy_a_watchwolf_twice() {
    cr!("608.2h", "603.7b", "701.19a");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Zombie Boa");
    supported("Mending Touch");
    for (shields, survives) in [(1, false), (2, true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let boa = t.battlefield(P0, "Zombie Boa");
        t.lands(P0, "Swamp", 4);
        let wolf = t.battlefield(P1, "Watchwolf");
        for c in [Color::Green, Color::White] {
            t.answer(P0, DecisionKind::Option, color(c));
            activate_containing(&mut t, P0, boa, "Choose a color", &[]);
        }
        t.lands(P1, "Forest", shields);
        for _ in 0..shields {
            let touch = t.hand(P1, "Mending Touch");
            t.g.turn.priority = Some(P1);
            t.cast(P1, touch).target(wolf).go();
            t.resolve();
        }
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wolf, boa)]),
        );
        attack(&mut t, &[boa]);
        t.advance_to(P0, Step::DeclareBlockers);
        t.settle();
        assert_eq!(t.stack_len(), 2, "one trigger for each color");
        t.resolve_all();
        assert_eq!(t.on_battlefield(wolf), survives, "{shields}");
    }
}

#[test]
fn giant_slugs_own_choices() {
    cr!("608.2h", "603.7a", "702.14c");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Giant Slug");
    // "{5}: At the beginning of your next upkeep, choose a basic land type. This creature gains
    // landwalk of the chosen type until the end of that turn."
    let mut t = TestGame::new(2);
    let slug = t.battlefield(P0, "Giant Slug");
    t.lands(P0, "Wastes", 5);
    t.battlefield(P1, "Swamp");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.set_step(P0, Step::PostcombatMain);
    // Island, then Swamp. The second delayed ability is created when Island is the type chosen,
    // and goes by the one P0 chooses as it resolves.
    for (index, blockable) in [(1, true), (2, false)] {
        activate_containing(&mut t, P0, slug, "choose a basic land type", &[]);
        t.advance_to(P1, Step::Upkeep);
        t.answer(P0, DecisionKind::Option, Answer::Index(index));
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.resolve_all();
        attack(&mut t, &[slug]);
        t.g.recompute();
        assert_eq!(t.g.can_block(wall, slug), blockable, "{index}");
        t.advance_to(P0, Step::PostcombatMain);
    }
}

#[test]
fn leoris_two_planeswalker_types() {
    cr!("608.2h", "603.7a", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Leori, Sparktouched Hunter");
    // "Choose a planeswalker type. Until end of turn, whenever you activate an ability of a
    // planeswalker of that type, copy that ability."
    let mut t = TestGame::new(2);
    let leori = t.battlefield(P0, "Leori, Sparktouched Hunter");
    let jace = t.battlefield(P0, "Jace Beleren");
    let chandra = t.battlefield(P0, "Chandra Nalaar");
    attack(&mut t, &[leori]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!((t.life(P1), t.stack_len()), (17, 1));
    copy_the_trigger(&mut t);
    let types = ["Jace", "Chandra"].map(planeswalker);
    choose(&mut t, DecisionKind::Option, types);
    t.resolve_all();
    t.advance_to(P0, Step::PostcombatMain);
    let hand = t.hand_size(P1);
    t.activate(P0, jace, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand + 2, "each player draws a card, twice");
    t.activate(P0, chandra, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 15, "1 damage, twice");
}

#[test]
fn twins_of_discords_odd_and_even() {
    cr!("608.2h", "611.2c", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Twins of Discord");
    // "Choose odd or even. Creatures with mana value of that quality can't block this turn."
    let mut t = TestGame::new(2);
    let twins = t.battlefield(P0, "Twins of Discord");
    let [odd, even] = ["Gray Ogre", "Hill Giant"].map(|n| t.battlefield(P1, n));
    attack(&mut t, &[twins]);
    copy_the_trigger(&mut t);
    choose(
        &mut t,
        DecisionKind::Option,
        [Answer::Index(0), Answer::Index(1)],
    );
    t.resolve_all();
    // One that enters after the effects began (CR 611.2c).
    let late = t.battlefield(P1, "Grizzly Bears");
    t.g.recompute();
    assert!([odd, even, late].iter().all(|c| !t.g.can_block_at_all(*c)));
}

#[test]
fn sehts_tigers_two_colors() {
    cr!("608.2h", "702.16e", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Seht's Tiger");
    // "When this creature enters, you gain protection from the color of your choice until end
    // of turn."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.enter(P0, "Seht's Tiger");
    t.settle();
    copy_the_trigger(&mut t);
    choose(
        &mut t,
        DecisionKind::Option,
        [Color::Red, Color::Green].map(color),
    );
    t.resolve_all();
    let sources = ["Hill Giant", "Grizzly Bears", "Air Elemental"].map(|n| t.battlefield(P1, n));
    let life = sources.map(|s| {
        t.g.deal_damage(s, Entity::Player(P0), 1, false);
        t.life(P0)
    });
    assert_eq!(life, [20, 20, 19]);
}

#[test]
fn avacyns_two_colors() {
    cr!("608.2h", "609.7b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    ruling!(
        "Avacyn, Guardian Angel",
        "For each activated ability, you choose the color as the ability resolves."
    );
    supported("Avacyn, Guardian Angel");
    // "Prevent all damage that would be dealt to another target creature this turn by sources
    // of the color of your choice."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let avacyn = t.battlefield(P0, "Avacyn, Guardian Angel");
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.lands(P0, "Plains", 4);
    for c in [Color::Red, Color::Green] {
        t.answer(P0, DecisionKind::Option, color(c));
        activate_containing(&mut t, P0, avacyn, "another target creature", &[obj(wurm)]);
    }
    let marked = ["Hill Giant", "Grizzly Bears", "Air Elemental"].map(|n| {
        let source = t.battlefield(P1, n);
        t.g.deal_damage(source, obj(wurm), 1, false);
        t.obj_now(wurm).damage
    });
    assert_eq!(marked, [0, 0, 1]);
}

#[test]
fn faramirs_two_opponents() {
    cr!("608.2h", "603.7a", "707.10b");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    supported("Faramir, Prince of Ithilien");
    // "Choose an opponent. At the beginning of that player's next end step, you draw a card if
    // they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier
    // creature tokens."
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Faramir, Prince of Ithilien");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P0, Step::PostcombatMain);
    t.advance_to(P0, Step::End);
    t.settle();
    copy_the_trigger(&mut t);
    let players = [P1, P2].map(|p| Answer::Entities(vec![Entity::Player(p)]));
    choose(&mut t, DecisionKind::Entities, players);
    t.resolve_all();
    // P1 attacks P0 in their turn, P2 doesn't in theirs.
    t.answer(
        P1,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, Entity::Player(P0))]),
    );
    for (p, drawn, soldiers) in [(P1, 0, 3), (P2, 1, 3)] {
        t.advance_to(p, Step::PostcombatMain);
        let hand = t.hand_size(P0);
        t.advance_to(p, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + drawn, "{p}'s end step");
        let tokens = t.g.permanents().filter(|o| o.is_token());
        assert_eq!(tokens.count(), soldiers, "{p}'s end step");
    }
    assert_eq!(t.life(P0), 20 - 2);
}
