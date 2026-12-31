//! CR 602.5b–c, 603.2h: which ability "Activate only once each turn" and "This ability triggers
//! only once each turn" count for, when a permanent loses the ability and has it again in the
//! same turn (register `once-each-turn-the-same-ability-again`). The ability itself coming back
//! is the same one; one an effect makes anew (a copy effect, a resolved ability, a new object's
//! static ability) is another. Copying a card twice with Likeness Looter and Volrath, the
//! Shapestealer, and gaining an ability twice with Quicksilver Elemental, are tested with those
//! cards' rulings (`rulings/r_s26_this_ability.rs`, `rulings/r_p022_volrath.rs`,
//! `cr/r613_ability_grants.rs`). Also an ability the same static ability gives again (register
//! `once-each-turn-the-same-static-ability-grants-again`) and one with changed words (register
//! `ability-with-changed-text-is-the-same-ability`). What else is kept for an ability:
//! `r602_005_what_is_kept_for_an_ability.rs`.

use crate::r300_common::mana_for;
use crate::r603_audit_common::supported;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// Activates the ability of `id` whose text contains `text`; whether it could be.
pub fn uses(t: &mut TestGame, p: PlayerId, id: ObjectId, text: &str) -> bool {
    uses_nth(t, p, id, text, 0)
}

/// [`uses`] for the `n`th of the abilities with that text.
fn uses_nth(t: &mut TestGame, p: PlayerId, id: ObjectId, text: &str, n: usize) -> bool {
    t.g.recompute();
    let i =
        t.g.obj(id)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .enumerate()
            .filter(|(_, a)| a.text.contains(text))
            .map(|(i, _)| i)
            .nth(n)
            .unwrap_or_else(|| panic!("{} has no ability {text:?}", t.g.obj(id).chars.name));
    let done = t.activate(p, id, i, &[]).is_ok();
    t.resolve_all();
    done
}

/// How many abilities with that text `id` has.
pub fn has(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    let abilities = &t.g.obj(id).chars.abilities;
    abilities.iter().filter(|a| a.text.contains(text)).count()
}

fn destroy(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(id));
}

/// Does `action`, choosing `words` one after another from the lists of words it offers.
pub fn picking(t: &mut TestGame, words: &[&str], action: impl Fn(&mut TestGame)) {
    let mut answers: Vec<usize> = Vec::new();
    let answer = |t: &mut TestGame, answers: &[usize]| {
        for i in answers {
            t.answer(P0, DecisionKind::Option, Answer::Index(*i));
        }
    };
    for word in words {
        // The lists, seen by doing it and taking it back.
        let (before, asked) = (t.g.clone(), t.asked().len());
        answer(t, &answers);
        action(t);
        let mut lists = t
            .asked()
            .into_iter()
            .skip(asked)
            .filter_map(|(_, d)| match d {
                Decision::ChooseOption { options, .. } => Some(options),
                _ => None,
            });
        let list = lists.nth(answers.len()).expect("asked");
        answers.push(list.iter().position(|o| o == word).expect("offered"));
        t.g = before;
        t.clear_answers();
    }
    answer(t, &answers);
    action(t);
}

const PUMP: &str = "gets +2/+2";

#[test]
fn an_ability_humility_took_away_isnt_new_once_humility_leaves() {
    cr!("602.5b", "613.1f");
    interp!("once-each-turn-the-same-ability-again");
    supported("Basking Rootwalla");
    let mut t = TestGame::new(2);
    // Basking Rootwalla: "{1}{G}: This creature gets +2/+2 until end of turn. Activate only
    // once each turn." Humility: "All creatures lose all abilities and have base power and
    // toughness 1/1."
    let rootwalla = t.battlefield(P0, "Basking Rootwalla");
    let unused = t.battlefield(P0, "Basking Rootwalla");
    t.lands(P0, "Forest", 8);
    assert!(uses(&mut t, P0, rootwalla, PUMP));
    let humility = t.enter(P1, "Humility");
    assert_eq!(has(&mut t, rootwalla, PUMP), 0);
    destroy(&mut t, humility);
    assert_eq!(has(&mut t, rootwalla, PUMP), 1);
    assert!(!uses(&mut t, P0, rootwalla, PUMP), "used this turn");
    assert!(uses(&mut t, P0, unused, PUMP), "never used");
    assert_eq!((t.pt(rootwalla), t.pt(unused)), ((3, 3), (3, 3)));
    // Next turn it can be used again.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(uses(&mut t, P0, rootwalla, PUMP));
}

#[test]
fn an_ability_of_a_creature_turned_face_down_and_up_isnt_new() {
    cr!("602.5b", "708.8");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    let rootwalla = t.battlefield(P0, "Basking Rootwalla");
    t.lands(P0, "Forest", 4);
    assert!(uses(&mut t, P0, rootwalla, PUMP));
    // Ixidron: "As this creature enters, turn all other nontoken creatures face down."
    t.enter(P0, "Ixidron");
    assert_eq!(has(&mut t, rootwalla, PUMP), 0);
    // Ixidor, Reality Sculptor: "{2}{U}: Turn target face-down creature face up."
    let ixidor = t.battlefield(P0, "Ixidor, Reality Sculptor");
    mana_for(&mut t, P0, "{2}{U}");
    t.answer_targets(P0, &[Entity::Object(rootwalla)]);
    assert!(uses(&mut t, P0, ixidor, "face up"));
    assert_eq!(has(&mut t, rootwalla, PUMP), 1);
    assert!(!uses(&mut t, P0, rootwalla, PUMP));
}

#[test]
fn a_faces_ability_isnt_new_once_it_has_transformed_twice() {
    cr!("602.5b", "701.27c");
    interp!("once-each-turn-the-same-ability-again");
    ruling!(
        "Wolfbitten Captive // Krallenhorde Killer",
        "you won’t be able to activate that face’s ability again that turn"
    );
    let mut t = TestGame::new(2);
    let captive = t.battlefield(P0, "Wolfbitten Captive");
    t.lands(P0, "Forest", 12);
    assert!(uses(&mut t, P0, captive, PUMP));
    mtg_engine::dfc::transform(&mut t.g, captive);
    // The other face's ability is another one, with its own limit.
    assert!(uses(&mut t, P0, captive, "gets +4/+4"));
    assert!(!uses(&mut t, P0, captive, "gets +4/+4"));
    mtg_engine::dfc::transform(&mut t.g, captive);
    assert!(!uses(&mut t, P0, captive, PUMP));
}

#[test]
fn the_ability_of_a_creature_that_stopped_being_a_copy_isnt_new() {
    cr!("602.5b", "514.3a", "707.2");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PostcombatMain);
    let rootwalla = t.battlefield(P0, "Basking Rootwalla");
    let unused = t.battlefield(P0, "Basking Rootwalla");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 9);
    assert!(uses(&mut t, P0, rootwalla, PUMP));
    // Thawing Glaciers: "Return this land to its owner's hand at the beginning of the next
    // cleanup step.", which gives the players priority in it.
    let glaciers = t.battlefield(P0, "Thawing Glaciers");
    assert!(uses(&mut t, P0, glaciers, "Search your library"));
    // Mirrorweave: "Each other creature becomes a copy of target nonlegendary creature until
    // end of turn."
    mana_for(&mut t, P0, "{2}{W}{W}");
    let weave = t.hand(P0, "Mirrorweave");
    t.cast(P0, weave).target(bears).go();
    t.resolve_all();
    assert_eq!(has(&mut t, rootwalla, PUMP), 0);
    while t.g.turn.step != Step::Cleanup || t.stack_len() == 0 {
        assert_eq!(t.g.turn.active, P0, "no priority in the cleanup step");
        t.advance_to_step(Step::Cleanup);
    }
    assert_eq!(has(&mut t, rootwalla, PUMP), 1);
    assert!(!uses(&mut t, P0, rootwalla, PUMP));
    assert!(uses(&mut t, P0, unused, PUMP));
}

#[test]
fn a_triggered_ability_that_comes_back_has_triggered_this_turn() {
    cr!("603.2", "613.1f");
    interp!("once-each-turn-the-same-ability-again");
    supported("Tataru Taru");
    let mut t = TestGame::new(2);
    // Tataru Taru: "Whenever an opponent draws a card, if it isn't that player's turn, create a
    // tapped Treasure token. This ability triggers only once each turn."
    t.battlefield(P0, "Tataru Taru");
    let treasures = |t: &TestGame| {
        let all = t.g.battlefield.iter().filter(|o| t.g.is_live(**o));
        all.filter(|o| t.g.obj(**o).chars.name.starts_with("Treasure"))
            .count()
    };
    let draw = |t: &mut TestGame| {
        t.g.draw_cards(P1, 1);
        t.settle();
        t.resolve_all();
    };
    draw(&mut t);
    assert_eq!(treasures(&t), 1);
    // Dress Down: "Creatures lose all abilities."
    let dress = t.battlefield(P0, "Dress Down");
    draw(&mut t);
    destroy(&mut t, dress);
    draw(&mut t);
    assert_eq!(treasures(&t), 1, "it triggered this turn");
    // Next turn that isn't P1's: once more.
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    draw(&mut t);
    draw(&mut t);
    assert_eq!(treasures(&t), 2);
}

/// Lazav becomes a copy of `card`, a creature card with mana value `x` in P0's graveyard.
pub fn lazav_copies(t: &mut TestGame, lazav: ObjectId, card: ObjectId, x: i64) {
    t.answer(P0, DecisionKind::X, Answer::Number(x));
    t.answer_targets(P0, &[Entity::Object(card)]);
    assert!(uses(t, P0, lazav, "becomes a copy"));
}

#[test]
fn a_triggered_ability_copied_again_can_trigger_again() {
    cr!("707.2", "113.2c");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    let lazav = t.battlefield(P0, "Lazav, the Multifarious");
    // Elvish Warmaster: "Whenever one or more other Elves you control enter, create a 1/1 green
    // Elf Warrior creature token. This ability triggers only once each turn."
    let warmaster = t.graveyard(P0, "Elvish Warmaster");
    t.lands(P0, "Forest", 6);
    let tokens = |t: &TestGame| {
        t.named_on_battlefield("Elf Warrior Token").len()
            + t.named_on_battlefield("Elf Warrior").len()
    };
    for copies in 1..=2 {
        lazav_copies(&mut t, lazav, warmaster, 2);
        t.enter(P0, "Llanowar Elves");
        t.resolve_all();
        t.enter(P0, "Llanowar Elves");
        t.resolve_all();
        assert_eq!(tokens(&t), copies, "one for each copy");
    }
}

#[test]
fn a_boast_ability_copied_again_can_be_activated_again() {
    cr!("702.142a", "707.2", "113.2c");
    interp!("once-each-turn-the-same-ability-again");
    ruling!(
        "Lazav, the Multifarious",
        "copying that card a second time will allow you to activate the new instance of that ability"
    );
    let mut t = TestGame::new(2);
    let lazav = t.battlefield(P0, "Lazav, the Multifarious");
    // Fearless Liberator: "Boast — {2}{R}: Create a 2/1 red Dwarf Berserker creature token.
    // (Activate only if this creature attacked this turn and only once each turn.)"
    let liberator = t.graveyard(P0, "Fearless Liberator");
    t.lands(P0, "Mountain", 13);
    t.attack(&[(lazav, Entity::Player(P1))], &[]);
    for copy in 1..=2 {
        lazav_copies(&mut t, lazav, liberator, 2);
        assert!(uses(&mut t, P0, lazav, "Dwarf Berserker"), "copy {copy}");
        assert!(!uses(&mut t, P0, lazav, "Dwarf Berserker"));
    }
}

pub fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.tap(id);
    t.settle();
    t.resolve_all();
}

/// A static ability a new copy effect gives is a new ability, and so is what it grants.
#[test]
fn an_ability_a_new_copys_static_ability_grants_is_new() {
    cr!("113.2c", "707.2");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    let lazav = t.battlefield(P0, "Lazav, the Multifarious");
    // Dionus, Elvish Archdruid: "Elves you control have "Whenever this creature becomes tapped
    // during your turn, untap it and put a +1/+1 counter on it. This ability triggers only once
    // each turn.""
    let dionus = t.graveyard(P0, "Dionus, Elvish Archdruid");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.lands(P0, "Forest", 8);
    for copies in 1..=2 {
        lazav_copies(&mut t, lazav, dionus, 4);
        // Lazav, now an Elf, has the ability too.
        for id in [elves, lazav] {
            tap(&mut t, id);
            assert!(!t.obj_now(id).tapped);
            assert_eq!(t.counters(id, counters::PLUS1), copies);
            tap(&mut t, id);
            assert!(t.obj_now(id).tapped, "once for each copy");
            t.g.untap(id);
        }
    }
}

/// Koh has the abilities of the card chosen last. (Matt Tabak, for Wizards, Nov 18, 2025:
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wbgvfgkk2z.)
#[test]
fn koh_choosing_the_same_card_again_has_the_same_abilities_again() {
    cr!("602.5c", "607.2d", "613.1f");
    interp!("once-each-turn-the-same-ability-again");
    supported("Koh, the Face Stealer");
    let mut t = TestGame::new(2);
    let koh = t.battlefield(P0, "Koh, the Face Stealer");
    t.lands(P0, "Forest", 10);
    // Two cards worded alike, exiled with Koh.
    for _ in 0..2 {
        let r = t.battlefield(P1, "Basking Rootwalla");
        t.g.destroy(r, None);
        t.answer_yes(P0, true);
        t.resolve_all();
    }
    let exiled = t.g.find_in_zone(Zone::Exile, "Basking Rootwalla");
    let [a, b] = exiled[..] else {
        panic!("two cards exiled")
    };
    let choose = |t: &mut TestGame, c: ObjectId| {
        t.answer_choose(P0, &[Entity::Object(c)]);
        assert!(uses(t, P0, koh, "Choose a creature card"));
    };
    choose(&mut t, a);
    assert!(uses(&mut t, P0, koh, PUMP));
    assert!(!uses(&mut t, P0, koh, PUMP));
    choose(&mut t, b);
    assert!(uses(&mut t, P0, koh, PUMP), "another card's ability");
    choose(&mut t, a);
    assert!(!uses(&mut t, P0, koh, PUMP), "the first card's again");
    choose(&mut t, b);
    assert!(!uses(&mut t, P0, koh, PUMP));
    assert_eq!(t.pt(koh), (10, 10));
}

/// So it is with an ability that can be activated only once at all. Mimeoplasm, Revered One: "As
/// Mimeoplasm enters, exile up to X creature cards from your graveyard. It enters with three +1/+1
/// counters on it for each creature card exiled this way." and "{2}: Mimeoplasm becomes a copy of
/// target creature card exiled with it, except it's 0/0 and has this ability." (Matt Tabak, for
/// Wizards, Jan 30, 2025: https://bsky.app/profile/wotcmatt.bsky.social/post/3lgygpv72kk2y.)
#[test]
fn an_exhaust_ability_copied_again_can_be_activated_again() {
    cr!("702.177a", "707.2", "113.2c");
    interp!("once-each-turn-the-same-ability-again");
    supported("Mimeoplasm, Revered One");
    supported("Skystreak Engineer");
    let mut t = TestGame::new(2);
    let engineer = t.graveyard(P0, "Skystreak Engineer");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Swamp", 1);
    t.lands(P0, "Island", 21);
    let card = t.hand(P0, "Mimeoplasm, Revered One");
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.answer_choose(P0, &[Entity::Object(engineer), Entity::Object(bears)]);
    t.cast(P0, card).go();
    t.resolve_all();
    let mimeoplasm = t.named_on_battlefield("Mimeoplasm, Revered One")[0];
    assert_eq!(t.counters(mimeoplasm, counters::PLUS1), 6);
    let copies = |t: &mut TestGame, name: &str| {
        let card = t.g.find_in_zone(Zone::Exile, name)[0];
        t.answer_targets(P0, &[Entity::Object(card)]);
        assert!(uses(t, P0, mimeoplasm, "becomes a copy"));
    };
    // Skystreak Engineer: "Exhaust — {4}{U}: Put two +1/+1 counters on this creature."
    for activated in 1..=2 {
        copies(&mut t, "Skystreak Engineer");
        assert!(uses(&mut t, P0, mimeoplasm, "Exhaust"));
        assert!(!uses(&mut t, P0, mimeoplasm, "Exhaust"));
        assert_eq!(t.counters(mimeoplasm, counters::PLUS1), 6 + 2 * activated);
        copies(&mut t, "Grizzly Bears");
        assert_eq!(has(&mut t, mimeoplasm, "Exhaust"), 0);
    }
}

/// Taskmaster, Mercenary Mimic: "At the beginning of your first main phase, until your next turn,
/// Taskmaster becomes a copy of up to one target creature on the battlefield or creature card in a
/// graveyard, except ..." Nick Fury's power-up ability, "{W}{U}{B}{R}{G}: Put two +1/+1 counters on
/// Nick Fury, then ..." (Tabak, June 22, 2026:
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3movfyabirk2e.)
#[test]
fn a_power_up_ability_copied_again_can_be_activated_again() {
    cr!("702.193a", "707.2", "113.2c");
    interp!("once-each-turn-the-same-ability-again");
    supported("Taskmaster, Mercenary Mimic");
    supported("Nick Fury, Agent of S.H.I.E.L.D.");
    let mut t = TestGame::new(2);
    let taskmaster = t.battlefield(P0, "Taskmaster, Mercenary Mimic");
    let fury = t.battlefield(P0, "Nick Fury, Agent of S.H.I.E.L.D.");
    for land in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        t.lands(P0, land, 2);
    }
    // The original's own is activated first; it says nothing about the copies'.
    assert!(uses(&mut t, P0, fury, "Power-up"));
    for turn in 1..=2 {
        t.advance_to(P1, Step::PrecombatMain);
        t.answer_targets(P0, &[Entity::Object(fury)]);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(has(&mut t, taskmaster, "Power-up"), 1);
        assert!(uses(&mut t, P0, taskmaster, "Power-up"), "turn {turn}");
        assert!(!uses(&mut t, P0, taskmaster, "Power-up"));
        assert_eq!(t.counters(taskmaster, counters::PLUS1), 2 * turn);
        assert!(!uses(&mut t, P0, fury, "Power-up"));
    }
}

/// Koh, on the other hand, has the abilities of a card it had before: an exhaust ability that was
/// activated, and one that has triggered this turn. (Tabak, Nov 7, 2025:
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m52pxwboc22z and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m52mek5tt22z.)
#[test]
fn koh_choosing_a_card_again_resets_neither_exhaust_nor_a_limited_trigger() {
    cr!("702.177a", "602.5c", "613.1f");
    interp!("once-each-turn-the-same-ability-again");
    supported("Baron Bertram Graywater");
    let mut t = TestGame::new(2);
    let koh = t.battlefield(P0, "Koh, the Face Stealer");
    t.lands(P0, "Island", 5);
    t.lands(P0, "Plains", 4);
    let mut exiled = |name: &str| {
        let creature = t.battlefield(P1, name);
        t.g.destroy(creature, None);
        t.answer_yes(P0, true);
        t.resolve_all();
        t.g.find_in_zone(Zone::Exile, name)[0]
    };
    let engineer = exiled("Skystreak Engineer");
    // Baron Bertram Graywater: "Whenever one or more tokens you control enter, create a 1/1 black
    // Vampire Rogue creature token with lifelink. This ability triggers only once each turn."
    let baron = exiled("Baron Bertram Graywater");
    let choose = |t: &mut TestGame, c: ObjectId| {
        t.answer_choose(P0, &[Entity::Object(c)]);
        assert!(uses(t, P0, koh, "Choose a creature card"));
    };
    let tokens = |t: &TestGame, name: &str| {
        let on = |name: &str| t.named_on_battlefield(name).len();
        on(name) + on(&format!("{name} Token"))
    };
    choose(&mut t, engineer);
    assert!(uses(&mut t, P0, koh, "Exhaust"));
    choose(&mut t, engineer);
    assert!(!uses(&mut t, P0, koh, "Exhaust"));
    for _ in 0..2 {
        choose(&mut t, baron);
        // Raise the Alarm: "Create two 1/1 white Soldier creature tokens."
        let alarm = t.hand(P0, "Raise the Alarm");
        t.cast(P0, alarm).go();
        t.resolve_all();
        assert_eq!(tokens(&t, "Vampire Rogue"), 1);
        choose(&mut t, engineer);
        assert!(!uses(&mut t, P0, koh, "Exhaust"), "another card in between");
    }
    assert_eq!(tokens(&t, "Soldier"), 4);
}

#[test]
fn a_static_ability_granting_an_ability_again_grants_the_same_one() {
    cr!("611.3a", "613.1f");
    interp!("once-each-turn-the-same-static-ability-grants-again");
    ruling!(
        "Dionus, Elvish Archdruid",
        "the ability granted by the old one is different from the ability granted by the new one"
    );
    supported("Dionus, Elvish Archdruid");
    let mut t = TestGame::new(2);
    let dionus = t.battlefield(P0, "Dionus, Elvish Archdruid");
    let elves = t.battlefield(P0, "Llanowar Elves");
    tap(&mut t, elves);
    assert_eq!(t.counters(elves, counters::PLUS1), 1);
    // Unnatural Selection: "{1}: Choose a creature type other than Wall. Target creature
    // becomes that type until end of turn."
    let selection = t.battlefield(P0, "Unnatural Selection");
    t.lands(P0, "Island", 2);
    for (ty, granted) in [("Goblin", 0), ("Elf", 1)] {
        picking(&mut t, &[ty], |t| {
            t.answer_targets(P0, &[Entity::Object(elves)]);
            assert!(uses(t, P0, selection, "Choose a creature type"));
        });
        assert_eq!(has(&mut t, elves, "becomes tapped"), granted, "{ty}");
    }
    tap(&mut t, elves);
    assert!(t.obj_now(elves).tapped, "it has triggered this turn");
    assert_eq!(t.counters(elves, counters::PLUS1), 1);
    // Another Dionus's ability is another one (the first one gone, by the legend rule).
    destroy(&mut t, dionus);
    t.battlefield(P0, "Dionus, Elvish Archdruid");
    t.g.untap(elves);
    tap(&mut t, elves);
    assert!(!t.obj_now(elves).tapped);
    assert_eq!(t.counters(elves, counters::PLUS1), 2);
}

/// Abilities acquired from several objects keep their own counts, whatever their places in the
/// list.
#[test]
fn abilities_from_two_objects_keep_their_own_counts_when_one_of_them_is_lost() {
    cr!("602.5c", "613.1f");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    // Experiment Kraj: "Experiment Kraj has all activated abilities of each other creature with
    // a +1/+1 counter on it."
    let kraj = t.battlefield(P0, "Experiment Kraj");
    let first = t.battlefield(P0, "Basking Rootwalla");
    let second = t.battlefield(P0, "Basking Rootwalla");
    t.lands(P0, "Forest", 10);
    t.g.add_counters(Entity::Object(first), counters::PLUS1, 1, None);
    t.g.add_counters(Entity::Object(second), counters::PLUS1, 1, None);
    assert_eq!(has(&mut t, kraj, PUMP), 2);
    // The first creature's ability is used; its counter goes: only the second's is left, in
    // the first's place, unused.
    assert!(uses_nth(&mut t, P0, kraj, PUMP, 0));
    assert!(!uses_nth(&mut t, P0, kraj, PUMP, 0));
    t.g.remove_counters(Entity::Object(first), counters::PLUS1, 1);
    assert_eq!(has(&mut t, kraj, PUMP), 1);
    assert!(uses(&mut t, P0, kraj, PUMP));
    assert!(!uses(&mut t, P0, kraj, PUMP));
    // The first one's comes back: used.
    t.g.add_counters(Entity::Object(first), counters::PLUS1, 1, None);
    assert_eq!(has(&mut t, kraj, PUMP), 2);
    assert!(!uses_nth(&mut t, P0, kraj, PUMP, 0));
    assert!(!uses_nth(&mut t, P0, kraj, PUMP, 1));
    // Neither creature's own ability is used by that.
    assert!(uses(&mut t, P0, first, PUMP));
    assert!(uses(&mut t, P0, second, PUMP));
}

#[test]
fn two_abilities_with_the_limit_have_a_count_each() {
    cr!("603.2", "113.2c");
    interp!("once-each-turn-the-same-ability-again");
    supported("Elvish Archivist");
    let mut t = TestGame::new(2);
    // Elvish Archivist: "Whenever one or more artifacts you control enter, put two +1/+1
    // counters on this creature. This ability triggers only once each turn." and "Whenever one
    // or more enchantments you control enter, draw a card. This ability triggers only once each
    // turn."
    let archivist = t.battlefield(P0, "Elvish Archivist");
    let hand = t.hand_size(P0);
    for _ in 0..2 {
        t.enter(P0, "Ornithopter");
        t.resolve_all();
        t.enter(P0, "Intangible Virtue");
        t.resolve_all();
        assert_eq!(t.counters(archivist, counters::PLUS1), 2);
        assert_eq!(t.hand_size(P0), hand + 1);
    }
}

fn moves(t: &mut TestGame, card: ObjectId, to: Zone) {
    let now = t.g.current(card);
    t.g.move_object(now, to, MoveCause::Effect, Some(P0));
    t.settle();
}

pub fn exile(t: &mut TestGame, card: ObjectId) {
    moves(t, card, Zone::Exile);
}

/// (Tabak on the same card, Jan 1, 2026: https://bsky.app/profile/wotcmatt.bsky.social/post/3mbfggeq37c2s;
/// Jess Dunks, also for Wizards, on another one or a new object, Feb 4, 2026:
/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2xekzf6c2i.)
#[test]
fn volraths_shapeshifter_with_the_same_card_on_top_again() {
    cr!("602.5c", "612.6");
    interp!("once-each-turn-the-same-static-ability-grants-again");
    let mut t = TestGame::new(2);
    // Volrath's Shapeshifter: "As long as the top card of your graveyard is a creature card,
    // this creature has the full text of that card ..."
    let s = t.battlefield(P0, "Volrath's Shapeshifter");
    t.lands(P0, "Forest", 10);
    let first = t.graveyard(P0, "Basking Rootwalla");
    assert!(uses(&mut t, P0, s, PUMP));
    assert!(!uses(&mut t, P0, s, PUMP));
    // Another card with the same name on top: other abilities.
    let second = t.graveyard(P0, "Basking Rootwalla");
    assert!(uses(&mut t, P0, s, PUMP), "another card's ability");
    assert!(!uses(&mut t, P0, s, PUMP));
    // The first one on top again: its ability, already used.
    exile(&mut t, second);
    assert_eq!(has(&mut t, s, PUMP), 1);
    assert!(!uses(&mut t, P0, s, PUMP), "the same card's ability");
    // The first card leaves and returns: a new object.
    exile(&mut t, first);
    assert_eq!(has(&mut t, s, PUMP), 0);
    moves(&mut t, first, Zone::Graveyard(P0));
    assert!(uses(&mut t, P0, s, PUMP), "a new object's ability");
}

/// So it is with a boast ability: Fearless Liberator's "Boast — {2}{R}: Create a 2/1 red Dwarf
/// Berserker creature token. (...)"
#[test]
fn volraths_shapeshifter_has_the_boast_ability_of_each_card() {
    cr!("602.5c", "612.6", "702.142a");
    interp!("once-each-turn-the-same-static-ability-grants-again");
    let mut t = TestGame::new(2);
    let s = t.battlefield(P0, "Volrath's Shapeshifter");
    t.lands(P0, "Mountain", 12);
    t.graveyard(P0, "Fearless Liberator");
    t.attack(&[(s, Entity::Player(P1))], &[]);
    assert!(uses(&mut t, P0, s, "Dwarf Berserker"));
    assert!(!uses(&mut t, P0, s, "Dwarf Berserker"));
    let second = t.graveyard(P0, "Fearless Liberator");
    assert!(uses(&mut t, P0, s, "Dwarf Berserker"), "another card's");
    assert!(!uses(&mut t, P0, s, "Dwarf Berserker"));
    exile(&mut t, second);
    assert_eq!(has(&mut t, s, "Dwarf Berserker"), 1);
    assert!(!uses(&mut t, P0, s, "Dwarf Berserker"), "the first card's");
}

/// Skill Borrower: "As long as the top card of your library is an artifact or creature card, this
/// creature has all activated abilities of that card."
#[test]
fn skill_borrower_has_other_abilities_once_the_card_is_revealed_again() {
    cr!("401.6", "602.5c");
    interp!("once-each-turn-the-same-ability-again");
    let mut t = TestGame::new(2);
    let borrower = t.battlefield(P0, "Skill Borrower");
    t.lands(P0, "Forest", 8);
    t.library_top(P0, "Basking Rootwalla");
    assert!(uses(&mut t, P0, borrower, PUMP));
    assert!(!uses(&mut t, P0, borrower, PUMP));
    // Another card is put on top and leaves: the first stopped being revealed, so it's a new
    // object now.
    let island = t.hand(P0, "Island");
    moves(&mut t, island, Zone::Library(P0));
    assert_eq!(has(&mut t, borrower, PUMP), 0);
    exile(&mut t, island);
    assert_eq!(has(&mut t, borrower, PUMP), 1);
    assert!(uses(&mut t, P0, borrower, PUMP), "a new object's ability");
}

/// Changing an ability's text doesn't make it another ability.
#[test]
fn an_ability_whose_text_is_changed_is_the_same_ability() {
    cr!("602.5b", "612.1");
    interp!("ability-with-changed-text-is-the-same-ability");
    let mut t = TestGame::new(2);
    // Quirion Ranger: "Return a Forest you control to its owner's hand: Untap target creature.
    // Activate only once each turn."
    let ranger = t.battlefield(P0, "Quirion Ranger");
    let other = t.battlefield(P0, "Quirion Ranger");
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 4);
    let untap = |t: &mut TestGame, id: ObjectId| {
        t.answer_targets(P0, &[Entity::Object(id)]);
        let done = uses(t, P0, id, "Untap target creature");
        t.clear_answers();
        done
    };
    assert!(untap(&mut t, ranger));
    // Magical Hack: "Change the text of target spell or permanent by replacing all instances of
    // one basic land type with another."
    for id in [ranger, other] {
        let hack = t.hand(P0, "Magical Hack");
        picking(&mut t, &["Forest", "Island"], |t| {
            t.cast(P0, hack).target(id).go();
            t.resolve_all();
        });
        assert_eq!(has(&mut t, id, "Return a Island you control"), 1);
    }
    assert!(!untap(&mut t, ranger), "used before its text was changed");
    assert!(untap(&mut t, other), "not used yet");
    assert!(!untap(&mut t, other));
}

#[test]
fn a_triggered_ability_whose_text_is_changed_is_the_same_ability() {
    cr!("603.2", "612.1");
    interp!("ability-with-changed-text-is-the-same-ability");
    let mut t = TestGame::new(2);
    let warmaster = t.battlefield(P0, "Elvish Warmaster");
    let creatures = |t: &TestGame| {
        let all = t.g.battlefield.iter().filter(|o| t.g.is_live(**o));
        all.filter(|o| t.g.obj(**o).chars.is_creature()).count()
    };
    t.enter(P0, "Llanowar Elves");
    t.resolve_all();
    assert_eq!(creatures(&t), 3, "the token");
    // Artificial Evolution: "Change the text of target spell or permanent by replacing all
    // instances of one creature type with another."
    t.lands(P0, "Island", 1);
    let evolution = t.hand(P0, "Artificial Evolution");
    picking(&mut t, &["Elf", "Goblin"], |t| {
        t.cast(P0, evolution).target(warmaster).go();
        t.resolve_all();
    });
    t.enter(P0, "Raging Goblin");
    t.resolve_all();
    assert_eq!(creatures(&t), 4, "it has triggered this turn");
    t.advance_to(P1, Step::PrecombatMain);
    t.enter(P0, "Raging Goblin");
    t.resolve_all();
    assert_eq!(creatures(&t), 6);
}
