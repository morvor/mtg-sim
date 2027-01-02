//! Rulings item rulings-oct26-1 — copies (CR 707): Face Yourself, Venser, Fervent Forger,
//! Hall of Echoes and the "legend rule", Ginger's Gingerbrute, and preparation cards
//! (CR 723).

use crate::r_oct26_1_common::*;
use crate::r_p021_common::{assert_printed, dressed_giant, legendary};
use crate::r_p030_common::copy_on_stack;
use crate::r_s01_common::{asked_since, creatures, supported, tokens, watch};
use crate::r_s02_common::destroy;
use crate::r_s04_common::add_mana;
use crate::r_s05_common::enter;
use crate::r_s07_common::has_kw;
use crate::r_s08_common::mana_value;
use crate::r_s24_common::choose_creature_type;
use crate::r_s25_common::{
    abilities_from, cast_new, change_copy_targets, keep_copy_targets, spell_copies, targets_of,
};
use crate::r_s26_common::{fresh, new_tokens};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn red() -> ColorSet {
    ColorSet::single(Color::Red)
}

/// P0 casts Face Yourself on `target` and it resolves (its tokens' abilities are left on
/// the stack). Returns P0's new tokens.
fn face(t: &mut TestGame, target: PlayerId) -> Vec<ObjectId> {
    supported("Face Yourself");
    let before = t.g.battlefield.clone();
    cast_new(t, P0, "Face Yourself", &[Entity::Player(target)]);
    t.resolve();
    new_tokens(t, P0, &before)
}

/// P0 puts Venser onto the battlefield copying the permanent `of` twice. Returns the tokens
/// (their abilities are left on the stack).
fn venser_permanent(t: &mut TestGame, of: ObjectId) -> Vec<ObjectId> {
    supported("Venser, Fervent Forger");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.answer_targets(P0, &[e(of)]);
    let venser = enter(t, P0, "Venser, Fervent Forger");
    assert_eq!(abilities_from(t, venser).len(), 1);
    let before = t.g.battlefield.clone();
    while !abilities_from(t, venser).is_empty() {
        t.resolve();
    }
    let new = new_tokens(t, P0, &before);
    assert_eq!(new.len(), 2);
    new
}

/// P0 puts Venser onto the battlefield copying the spell `spell` (P1's) twice; the copies
/// are on the stack. P0's answers for the copies' targets are queued before.
fn venser_spell(t: &mut TestGame, spell: ObjectId) -> Vec<ObjectId> {
    supported("Venser, Fervent Forger");
    // The trigger's mode and target are chosen before the copies' new targets.
    let queued = std::mem::take(&mut t.script.lock().unwrap().queues[0]);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.answer_targets(P0, &[e(spell)]);
    t.script.lock().unwrap().queues[0].extend(queued);
    enter(t, P0, "Venser, Fervent Forger");
    t.resolve();
    let copies = spell_copies(t);
    assert_eq!(copies.len(), 2);
    copies
}

// ---------------------------------------------------------------------------------------
// Token copies: Face Yourself and Venser.
// ---------------------------------------------------------------------------------------

#[test]
fn enters_abilities_of_the_copied_permanents_work_for_the_tokens() {
    cr!("707.2", "707.5", "603.6a");
    ruling!(
        "Face Yourself",
        "Any enters abilities of the copied creature will trigger when the token enters the battlefield."
    );
    ruling!(
        "Venser, Fervent Forger",
        "Any enters-the-battlefield abilities of the copied permanent will trigger when the tokens enter the battlefield."
    );
    // Elvish Visionary: "When this creature enters, draw a card." Graft Surgeon "enters with a
    // +1/+1 counter on it". Adaptive Automaton: "As this creature enters, choose a creature
    // type."
    for venser in [false, true] {
        let mut t = TestGame::new(2);
        let visionary = t.battlefield(P1, "Elvish Visionary");
        let made = if venser {
            venser_permanent(&mut t, visionary)
        } else {
            face(&mut t, P1)
        };
        let hand = t.hand_size(P0);
        assert_eq!(t.stack_len(), made.len());
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + made.len());

        let mut t = TestGame::new(2);
        let surgeon = t.battlefield(P1, "Graft Surgeon");
        assert_eq!(plus1(&t, surgeon), 0);
        let made = if venser {
            venser_permanent(&mut t, surgeon)
        } else {
            face(&mut t, P1)
        };
        for m in &made {
            assert_eq!(plus1(&t, *m), 1);
            assert_eq!(t.pt(*m), (3, 3));
        }

        let mut t = TestGame::new(2);
        let automaton = t.battlefield(P1, "Adaptive Automaton");
        for _ in 0..if venser { 2 } else { 1 } {
            choose_creature_type(&mut t, P0, "Elf");
        }
        let made = if venser {
            venser_permanent(&mut t, automaton)
        } else {
            face(&mut t, P1)
        };
        // "This creature is the chosen type in addition to its other types. Other creatures you
        // control of the chosen type get +1/+1."
        for m in &made {
            assert!(t.obj(*m).chars.has_subtype("Elf"));
            let others = made.len() as i32 - 1;
            assert_eq!(t.pt(*m), (2 + others, 2 + others));
        }
    }
}

#[test]
fn a_copy_of_a_token_has_what_the_effect_that_made_it_said() {
    cr!("707.2", "111.3");
    ruling!(
        "Face Yourself",
        "If the copied creature is a token, the token created by Face Yourself copies the original characteristics of that token as stated by the effect that put that token onto the battlefield."
    );
    ruling!(
        "Venser, Fervent Forger",
        "If the copied permanent is a token, the tokens created by Venser's ability copy the original characteristics of that token as stated by the effect that put that token onto the battlefield."
    );
    for venser in [false, true] {
        // A Soldier token from Raise the Alarm (1/1 white), dressed up.
        let mut t = TestGame::new(2);
        cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
        let theirs = tokens(&t, P1);
        crate::r_p021_common::dress(&mut t, P1, theirs[0]);
        destroy(&mut t, theirs[1]);
        let made = if venser {
            venser_permanent(&mut t, theirs[0])
        } else {
            face(&mut t, P1)
        };
        assert_eq!(made.len(), if venser { 2 } else { 1 });
        for m in &made {
            assert_printed(
                &t,
                *m,
                "Soldier Token",
                ColorSet::single(Color::White),
                Some((1, 1)),
                true,
            );
            assert!(t.obj(*m).chars.has_subtype("Soldier"));
        }
        // A token Croaking Counterpart made: "a copy of target non-Frog creature, except it's a
        // 1/1 green Frog".
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Croaking Counterpart", &[e(giant)]);
        t.set_step(P0, Step::PrecombatMain);
        destroy(&mut t, giant);
        let frog = tokens(&t, P1)[0];
        let made = if venser {
            venser_permanent(&mut t, frog)
        } else {
            face(&mut t, P1)
        };
        for m in &made {
            assert_printed(
                &t,
                *m,
                "Hill Giant",
                ColorSet::single(Color::Green),
                Some((1, 1)),
                true,
            );
            assert_eq!(t.obj(*m).chars.subtypes.to_vec(), vec!["Frog"]);
        }
    }
}

#[test]
fn the_tokens_copy_only_what_was_printed() {
    cr!("707.2");
    ruling!(
        "Face Yourself",
        "The tokens copy exactly what was printed on the original creature, with the listed exceptions, and nothing else"
    );
    ruling!(
        "Venser, Fervent Forger",
        "The tokens copy exactly what was printed on the original permanent and nothing else (unless that permanent is copying something else or is a token; see below)."
    );
    // Hill Giant, tapped, equipped, with counters, +3/+3 and green-blue: the tokens are
    // untapped red 3/3 Hill Giants.
    let mut t = TestGame::new(2);
    dressed_giant(&mut t, P1);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let made = face(&mut t, P1);
    assert_eq!(made.len(), 2);
    let giant = named(&t, P0, "Hill Giant")[0];
    assert_printed(&t, giant, "Hill Giant", red(), Some((3, 3)), true);
    let copy = named(&t, P0, "Grizzly Bears")[0];
    assert_ne!(copy, bears);
    // The listed exceptions: haste, and "At the beginning of the end step, if you don't
    // control a planeswalker, sacrifice this token."
    for m in &made {
        assert!(has_kw(&t, *m, KeywordKind::Haste));
        assert_eq!(t.obj(*m).chars.abilities.len(), 2);
    }
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    assert!(made.iter().all(|m| !t.on_battlefield(*m)));
    // With a planeswalker, they stay.
    let mut t = TestGame::new(2);
    dressed_giant(&mut t, P1);
    t.battlefield(P0, "Ajani Resolute");
    let made = face(&mut t, P1);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(made[0]));
    // Venser's: the printed values only; the effect gives them haste until ... they're
    // sacrificed at the beginning of the next end step.
    let mut t = TestGame::new(2);
    let giant = dressed_giant(&mut t, P1);
    let made = venser_permanent(&mut t, giant);
    for m in &made {
        assert_printed(&t, *m, "Hill Giant", red(), Some((3, 3)), true);
        assert!(has_kw(&t, *m, KeywordKind::Haste));
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(made.iter().all(|m| !t.on_battlefield(*m)));
    assert_eq!(named(&t, P0, "Venser, Fervent Forger").len(), 1);
}

#[test]
fn tokens_created_together_see_each_other_enter() {
    cr!("603.6a", "603.2c");
    ruling!(
        "Face Yourself",
        "The tokens see each other enter the battlefield. If any of them have a triggered ability that triggers whenever a creature enters, they'll trigger for one another."
    );
    ruling!(
        "Venser, Fervent Forger",
        "The tokens see each other enter the battlefield. If any of them have a triggered ability that triggers whenever a creature enters, they'll trigger for one another."
    );
    // Soul Warden: "Whenever another creature enters, you gain 1 life."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Soul Warden");
    t.battlefield(P1, "Soul Warden");
    t.battlefield(P1, "Coral Merfolk");
    let made = face(&mut t, P1);
    assert_eq!(made.len(), 3);
    for m in &made {
        let n = if t.obj(*m).chars.name == "Soul Warden" {
            2
        } else {
            0
        };
        assert_eq!(abilities_from(&t, *m).len(), n);
    }
    t.resolve_all();
    assert_eq!(t.life(P0), 24);
    // P1's own Wardens saw all three.
    assert_eq!(t.life(P1), 26);

    let mut t = TestGame::new(2);
    let warden = t.battlefield(P1, "Soul Warden");
    let made = venser_permanent(&mut t, warden);
    for m in &made {
        assert_eq!(abilities_from(&t, *m).len(), 1);
    }
    t.resolve_all();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn vensers_tokens_are_what_the_copied_permanent_copied() {
    cr!("707.2", "707.3");
    ruling!(
        "Venser, Fervent Forger",
        "If the copied permanent is copying something else (for example, if the copied permanent is a Clone), then the tokens enter the battlefield as whatever that permanent copied."
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[e(giant)]);
    let clone = enter(&mut t, P1, "Clone");
    assert_eq!(t.obj_now(clone).chars.name, "Hill Giant");
    let from = t.asked().len();
    let made = venser_permanent(&mut t, clone);
    for m in &made {
        assert_printed(&t, *m, "Hill Giant", red(), Some((3, 3)), true);
    }
    // They don't enter as a Clone: nobody chooses anything to copy.
    assert!(asked_since(&t, from)
        .iter()
        .all(|(_, d)| !matches!(d, Decision::YesNo { .. } | Decision::ChooseEntities { .. })));
}

// ---------------------------------------------------------------------------------------
// Copies of a spell: Venser.
// ---------------------------------------------------------------------------------------

#[test]
fn vensers_copies_have_choices_of_their_own_as_they_resolve() {
    cr!("707.10", "608.2d");
    ruling!(
        "Venser, Fervent Forger",
        "Any choices made when the spell resolves won't have been made yet when it's copied. Any such choices will be made separately when the copies resolve."
    );
    // Distant Melody: "Choose a creature type. Draw a card for each permanent you control of
    // that type."
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, "Coral Merfolk");
    t.battlefield(P0, "Coral Merfolk");
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Grizzly Bears");
    let melody = cast_new(&mut t, P1, "Distant Melody", &[]);
    venser_spell(&mut t, melody);
    choose_creature_type(&mut t, P0, "Merfolk");
    let hand = t.hand_size(P0);
    t.resolve();
    assert_eq!(t.hand_size(P0), hand + 2);
    choose_creature_type(&mut t, P0, "Giant");
    t.resolve();
    assert_eq!(t.hand_size(P0), hand + 3);
    choose_creature_type(&mut t, P1, "Bear");
    let theirs = t.hand_size(P1);
    t.resolve();
    assert_eq!(t.hand_size(P1), theirs + 1);
    assert_eq!(t.hand_size(P0), hand + 3);
}

#[test]
fn vensers_copies_arent_cast() {
    cr!("707.10");
    ruling!(
        "Venser, Fervent Forger",
        "The copies of the target spell are created on the stack, so they're not \"cast.\" Abilities that trigger when a player casts a spell won't trigger."
    );
    // Guttersnipe: "Whenever you cast an instant or sorcery spell, this creature deals 2 damage
    // to each opponent."
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Guttersnipe");
    let theirs = t.battlefield(P1, "Guttersnipe");
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    t.settle();
    assert_eq!(abilities_from(&t, theirs).len(), 1);
    t.resolve();
    assert_eq!(t.life(P0), 18);
    keep_copy_targets(&mut t, P0);
    keep_copy_targets(&mut t, P0);
    venser_spell(&mut t, bolt);
    assert_eq!(t.stack_len(), 3);
    assert!(abilities_from(&t, mine).is_empty());
    assert!(abilities_from(&t, theirs).is_empty());
    assert!(copy_on_stack(&t));
    // A spell P0 casts does make it trigger.
    cast_new(&mut t, P0, "Giant Growth", &[e(mine)]);
    t.settle();
    assert_eq!(abilities_from(&t, mine).len(), 1);
}

#[test]
fn vensers_copies_keep_the_targets_that_arent_changed() {
    cr!("707.10c", "115.7d");
    ruling!(
        "Venser, Fervent Forger",
        "The copies will have the same targets as the spell they're copying unless you choose new ones. You may change any number of the targets, including all of them or none of them. If, for one of the targets, you can't choose a new legal target, then it remains unchanged (even if the current target is illegal)."
    );
    // Jagged Lightning: "3 damage to each of two target creatures".
    let run =
        |answers: &dyn Fn(&mut TestGame, [ObjectId; 4]), first: [usize; 2], second: [usize; 2]| {
            let mut t = TestGame::new(2);
            let c = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Hill Giant"),
            ];
            let spell = {
                crate::r_s25_common::lands_for_cost(&mut t, P1, "Jagged Lightning");
                t.set_step(P1, Step::PrecombatMain);
                let card = t.hand(P1, "Jagged Lightning");
                t.cast(P1, card).targets(&[e(c[0]), e(c[1])]).go()
            };
            answers(&mut t, c);
            let copies = venser_spell(&mut t, spell);
            let want = |w: [usize; 2]| vec![e(c[w[0]]), e(c[w[1]])];
            assert_eq!(targets_of(&t, copies[0]), want(first));
            assert_eq!(targets_of(&t, copies[1]), want(second));
            assert_eq!(targets_of(&t, spell), want([0, 1]));
        };
    // None; then one of them, and all of them.
    run(
        &|t, _| {
            keep_copy_targets(t, P0);
            keep_copy_targets(t, P0);
        },
        [0, 1],
        [0, 1],
    );
    run(
        &|t, c| {
            change_copy_targets(t, P0, &[None, Some(e(c[2]))]);
            change_copy_targets(t, P0, &[Some(e(c[2])), Some(e(c[3]))]);
        },
        [0, 2],
        [2, 3],
    );
    // P1 casts Shatter on their own Survey Mechan, an artifact with hexproof, the only
    // artifact there is: it's an illegal target for P0's copies, and there's no other to
    // choose, so it stays their target and they do nothing.
    supported("Survey Mechan");
    let mut t = TestGame::new(2);
    let mechan = t.battlefield(P1, "Survey Mechan");
    let shatter = cast_new(&mut t, P1, "Shatter", &[e(mechan)]);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    let copies = venser_spell(&mut t, shatter);
    for c in &copies {
        assert_eq!(targets_of(&t, *c), vec![e(mechan)]);
    }
    t.resolve();
    t.resolve();
    assert!(t.on_battlefield(mechan));
    t.resolve();
    assert!(!t.on_battlefield(mechan));
}

// ---------------------------------------------------------------------------------------
// Hall of Echoes and the "legend rule".
// ---------------------------------------------------------------------------------------

/// P0's new Hall of Echoes becomes a copy of `of` until end of turn.
fn echo_of(t: &mut TestGame, of: ObjectId) -> ObjectId {
    supported("Hall of Echoes");
    let hall = t.battlefield(P0, "Hall of Echoes");
    add_mana(t, P0, ManaType::C, 5);
    t.answer_targets(P0, &[e(of)]);
    crate::r_s06_common::activate_containing(t, P0, hall, "becomes a copy").unwrap();
    t.resolve_all();
    hall
}

#[test]
fn hall_of_echoes_doesnt_enter_as_it_becomes_a_copy() {
    cr!("603.6a", "614.12");
    ruling!(
        "Hall of Echoes",
        "Because Hall of Echoes isn't entering the battlefield when it becomes a copy of the creature, any \"When [this creature] enters\" or \"[This creature] enters with\" abilities of the copied creature won't apply."
    );
    let mut t = TestGame::new(2);
    let visionary = t.battlefield(P0, "Elvish Visionary");
    let hand = t.hand_size(P0);
    let hall = echo_of(&mut t, visionary);
    assert_eq!(t.obj(hall).chars.name, "Elvish Visionary");
    assert_eq!(t.hand_size(P0), hand);
    let mut t = TestGame::new(2);
    let surgeon = t.battlefield(P0, "Graft Surgeon");
    let hall = echo_of(&mut t, surgeon);
    assert_eq!(t.obj(hall).chars.name, "Graft Surgeon");
    assert_eq!(plus1(&t, hall), 0);
    assert_eq!(t.pt(hall), (2, 2));
}

#[test]
fn hall_of_echoes_copies_only_what_was_printed() {
    cr!("707.2");
    ruling!(
        "Hall of Echoes",
        "Hall of Echoes copies exactly what was printed on the original creature and nothing else (unless that permanent is copying something else; see below). It doesn't copy whether that creature is tapped or untapped"
    );
    let mut t = TestGame::new(2);
    let giant = dressed_giant(&mut t, P0);
    let hall = echo_of(&mut t, giant);
    assert_printed(&t, hall, "Hill Giant", red(), Some((3, 3)), true);
    assert!(fresh(&t, hall));
    assert!(!t.obj(hall).is(CardType::Land));
    assert_eq!(mana_value(&t, hall), 4);
    // Until end of turn.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj(hall).chars.name, "Hall of Echoes");
}

#[test]
fn hall_of_echoes_copies_what_a_clone_copied() {
    cr!("707.2", "707.3");
    ruling!(
        "Hall of Echoes",
        "If the copied creature is copying something else, then Hall of Echoes becomes a copy of whatever that creature copied."
    );
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(giant)]);
    let clone = enter(&mut t, P0, "Clone");
    let hall = echo_of(&mut t, clone);
    assert_printed(&t, hall, "Hill Giant", red(), Some((3, 3)), true);
}

#[test]
fn hall_of_echoes_and_the_legend_it_copies_both_stay() {
    cr!("704.5j", "514.2", "704.3");
    ruling!(
        "Hall of Echoes",
        "It doesn't happen during the resolution of a spell or ability. If Hall of Echoes becomes a copy of a legendary creature, both permanents will remain on the battlefield."
    );
    ruling!(
        "Hall of Echoes",
        "Both effects of Hall of Echoes's last ability have the same duration, and they'll wear off at exactly the same time. As such, there's no moment at which Hall of Echoes is still a copy of the target creature after the \"legend rule\" begins to apply again."
    );
    let mut t = TestGame::new(2);
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let hall = echo_of(&mut t, dog);
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda").len(), 2);
    assert!(legendary(&t, hall));
    // It lasts the turn, whatever else resolves.
    cast_resolve(&mut t, P0, "Lightning Bolt", &[Entity::Player(P1)]);
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda").len(), 2);
    // In P1's turn, both permanents are still there, one of them a land again; the turn had
    // a single cleanup step, with no state-based action performed in it (after one, players
    // would have received priority there, CR 514.3a).
    let in_cleanup = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::Priority { .. }),
        |g| g.turn.step,
    );
    let from = t.asked().len();
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj(hall).chars.name, "Hall of Echoes");
    assert!(t.is_live(hall) && t.on_battlefield(hall));
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda"), vec![dog]);
    assert_eq!(t.graveyard_size(P0), 1); // Lightning Bolt
    assert!(!asked_since(&t, from)
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseEntities { .. })));
    assert!(!in_cleanup.lock().unwrap().contains(&Step::Cleanup));
}

#[test]
fn the_legend_rule_is_checked_after_a_spell_has_resolved() {
    cr!("704.5j", "704.3", "704.4");
    // Fated Infatuation: "Create a token that's a copy of target creature you control. If
    // it's your turn, scry 2." While its controller scries, there are two Isamarus.
    let mut t = TestGame::new(2);
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::Scry { .. }),
        |g| {
            g.permanents()
                .filter(|o| o.chars.name == "Isamaru, Hound of Konda")
                .count()
        },
    );
    cast_new(&mut t, P0, "Fated Infatuation", &[e(dog)]);
    t.g.resolve_top();
    assert_eq!(*seen.lock().unwrap(), vec![2]);
    // Then P0 chooses the one to keep: here the token.
    let token = tokens(&t, P0)[0];
    t.answer_choose(P0, &[e(token)]);
    t.settle();
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda"), vec![token]);
    assert!(t.in_graveyard(P0, "Isamaru, Hound of Konda"));
    // Each player's are counted apart.
    let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
    t.settle();
    assert!(t.on_battlefield(theirs) && t.on_battlefield(token));
}

#[test]
fn hall_of_echoes_cant_answer_the_legend_rule() {
    cr!("704.3", "704.5j", "117.5");
    ruling!(
        "Hall of Echoes",
        "The \"legend rule\" is the rule that states that if a player controls two or more legendary permanents with the same name, that player chooses one of them, and the rest are put into their owners' graveyards. Notably, this is a state-based action that's checked whenever a player would get priority."
    );
    ruling!(
        "Hall of Echoes",
        "The \"legend rule\" doesn't use the stack and can't be responded to. Notably, this means that if you have two legendary permanents with the same name on the battlefield before you have resolved the last ability of Hall of Echoes, there is no time to activate the ability before having to put one in the graveyard."
    );
    // P0 could pay for the ability all along; the second Isamaru resolves.
    let mut t = TestGame::new(2);
    let first = t.battlefield(P0, "Isamaru, Hound of Konda");
    let hall = t.battlefield(P0, "Hall of Echoes");
    t.lands(P0, "Wastes", 5);
    let second = cast_new(&mut t, P0, "Isamaru, Hound of Konda", &[]);
    assert!(crate::r_s02_common::can_activate(&mut t, P0, hall));
    t.g.resolve_top();
    let second = t.g.current(second);
    assert_eq!(t.zone(second), Zone::Battlefield);
    // The next time P0 receives priority, one of them is gone already.
    let seen = watch(
        &mut t,
        P0,
        |d| matches!(d, Decision::Priority { .. }),
        |g| {
            g.permanents()
                .filter(|o| o.chars.name == "Isamaru, Hound of Konda")
                .count()
        },
    );
    t.answer_choose(P0, &[e(second)]);
    t.g.turn.priority = Some(P0);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(seen.lock().unwrap().first(), Some(&1));
    assert!(!t.on_battlefield(first) && t.on_battlefield(second));
    assert_eq!(t.stack_len(), 0);
    // With the ability activated first, both stay.
    let mut t = TestGame::new(2);
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    echo_of(&mut t, bears);
    cast_resolve(&mut t, P0, "Isamaru, Hound of Konda", &[]);
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda").len(), 2);
    assert!(t.on_battlefield(dog));
}

#[test]
fn the_legend_rule_catches_up_in_the_cleanup_step() {
    cr!("514.2", "514.3a", "704.5j");
    ruling!(
        "Hall of Echoes",
        "If this happens due to the effect expiring at end of turn, this will happen during the cleanup step, then each player will get priority and a new cleanup step will happen."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Isamaru, Hound of Konda");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let hall = echo_of(&mut t, bears);
    cast_resolve(&mut t, P0, "Isamaru, Hound of Konda", &[]);
    cast_resolve(&mut t, P0, "Isamaru, Hound of Konda", &[]);
    let dogs = named(&t, P0, "Isamaru, Hound of Konda");
    assert_eq!(dogs.len(), 3);
    t.advance_to(P0, Step::End);
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda").len(), 3);
    t.answer_choose(P0, &[e(dogs[1])]);
    // The cleanup step: the effects have ended, all but one are in the graveyard, and
    // players receive priority.
    let priority_in_cleanup = |t: &mut TestGame, p: PlayerId| {
        watch(
            t,
            p,
            |d| matches!(d, Decision::Priority { .. }),
            |g| {
                (
                    g.turn.step == Step::Cleanup,
                    g.permanents()
                        .filter(|o| o.chars.name == "Isamaru, Hound of Konda")
                        .count(),
                )
            },
        )
    };
    let p0 = priority_in_cleanup(&mut t, P0);
    let p1 = priority_in_cleanup(&mut t, P1);
    // Damage is removed and "until end of turn" effects end again in the next cleanup step:
    // P0 casts Giant Growth on the Bears with that priority.
    t.advance_to(P0, Step::Cleanup);
    assert_eq!(t.obj(hall).chars.name, "Hall of Echoes");
    t.settle();
    assert_eq!(named(&t, P0, "Isamaru, Hound of Konda"), vec![dogs[1]]);
    cast_resolve(&mut t, P0, "Giant Growth", &[e(bears)]);
    assert_eq!(t.pt(bears), (5, 5));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(bears), (2, 2));
    let in_cleanup = |s: &[(bool, usize)]| -> Vec<usize> {
        s.iter().filter(|(c, _)| *c).map(|(_, n)| *n).collect()
    };
    // Each received priority in the first cleanup step, and nobody in the new one.
    assert_eq!(in_cleanup(&p0.lock().unwrap()), vec![1]);
    assert_eq!(in_cleanup(&p1.lock().unwrap()), vec![1]);
}

// ---------------------------------------------------------------------------------------
// Ginger's token.
// ---------------------------------------------------------------------------------------

#[test]
fn gingers_token_is_a_copy_of_the_card_gingerbrute() {
    cr!("111.11", "707.2");
    ruling!(
        "Ginger, Queen of Sweets",
        "Ginger's last ability creates a token that's a copy of the card Gingerbrute in the Oracle card reference."
    );
    supported("Ginger, Queen of Sweets");
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Ginger, Queen of Sweets");
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let token = named(&t, P0, "Gingerbrute")[0];
    let card = t.battlefield(P0, "Gingerbrute");
    let (a, b) = (t.obj(token), t.obj(card));
    assert!(a.is_token() && !b.is_token());
    assert_eq!(a.chars.mana_cost, b.chars.mana_cost);
    assert_eq!(mana_value(&t, token), 1);
    assert_eq!(a.chars.colors, b.chars.colors);
    assert_eq!(a.chars.card_types, b.chars.card_types);
    assert_eq!(a.chars.subtypes, b.chars.subtypes);
    assert_eq!(t.pt(token), t.pt(card));
    assert_eq!(a.chars.abilities.len(), b.chars.abilities.len());
    assert!(has_kw(&t, token, KeywordKind::Haste));
    // "{1}: This creature can't be blocked this turn except by creatures with haste."
    let wall = t.battlefield(P1, "Hill Giant");
    let hasty = t.battlefield(P1, "Raging Goblin");
    t.set_step(P0, Step::PrecombatMain);
    let legal = |t: &mut TestGame, b| crate::r_s21_common::legal_blocks(t, P1, &[(b, token)]);
    add_mana(&mut t, P0, ManaType::C, 1);
    t.activate(P0, token, 0, &[]).unwrap();
    t.resolve_all();
    crate::r_s01_common::attack_with(&mut t, &[(token, Entity::Player(P1))]);
    assert!(!legal(&mut t, wall));
    assert!(legal(&mut t, hasty));
    // "{2}, {T}, Sacrifice this creature: You gain 3 life."
    let mut t = TestGame::new(2);
    enter(&mut t, P0, "Ginger, Queen of Sweets");
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    let token = named(&t, P0, "Gingerbrute")[0];
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, token, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
    assert!(!t.on_battlefield(token));
}

// ---------------------------------------------------------------------------------------
// Preparation cards.
// ---------------------------------------------------------------------------------------

/// The copies of prepare spells in exile.
fn prepared_copies(t: &TestGame) -> Vec<ObjectId> {
    t.g.exile
        .iter()
        .copied()
        .filter(|o| mtg_engine::designations::is_prepared_copy(&t.g, *o))
        .collect()
}

#[test]
fn a_preparation_card_in_a_graveyard_is_a_creature_card() {
    cr!("723.4");
    ruling!(
        "Diviner of Victory",
        "A preparation card is a creature card in every zone. For example, while it's in your graveyard, Diviner of Victory is a blue creature card whose mana value is 1. It can't be the target of Stingcaster Mage's triggered ability"
    );
    let mut t = TestGame::new(2);
    for zone in [
        Zone::Graveyard(P0),
        Zone::Hand(P0),
        Zone::Library(P0),
        Zone::Exile,
    ] {
        let card = crate::r_s01_common::place(&mut t, P0, "Diviner of Victory", zone);
        let o = t.obj(card);
        assert!(o.is(CardType::Creature) && !o.is(CardType::Sorcery));
        assert_eq!(o.chars.colors, ColorSet::single(Color::Blue));
        assert_eq!(mana_value(&t, card), 1);
        assert_eq!(o.chars.name, "Diviner of Victory");
    }
    let diviner = named_in_graveyard(&t, "Diviner of Victory");
    let bolt = t.graveyard(P0, "Lightning Bolt");
    let from = t.asked().len();
    enter(&mut t, P0, "Stingcaster Mage");
    let offered = crate::r_s02_common::target_candidates(&t, P0, from);
    assert_eq!(offered, vec![vec![e(bolt)]]);
    assert!(!offered[0].contains(&e(diviner)));
    t.resolve_all();
    // Rewrite Regrets ("target creature or planeswalker card with mana value 6 or less") can.
    let back = cast_new(&mut t, P0, "Rewrite Regrets", &[e(diviner)]);
    assert_eq!(targets_of(&t, back), vec![e(diviner)]);
}

fn named_in_graveyard(t: &TestGame, name: &str) -> ObjectId {
    t.g.find_in_zone(Zone::Graveyard(P0), name)[0]
}

#[test]
fn a_preparation_card_is_cast_as_the_creature_only() {
    cr!("723.3", "723.4");
    ruling!(
        "Diviner of Victory",
        "Preparation cards can be cast only with their base characteristics."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grizzly Bears");
    let card = t.hand(P0, "Diviner of Victory");
    t.lands(P0, "Island", 4);
    let methods = crate::r_s08_common::legal_cast_methods(&mut t, P0, card);
    assert_eq!(methods, vec![CastMethod::Normal]);
    assert!(t
        .cast(P0, card)
        .method(CastMethod::Half(1))
        .try_go()
        .is_err());
    let spell = t.cast(P0, card).go();
    let o = t.obj(spell);
    assert_eq!(o.chars.name, "Diviner of Victory");
    assert!(o.is(CardType::Creature) && !o.is(CardType::Sorcery));
    assert_eq!(crate::r_s01_common::tapped_lands(&t, P0), 1);
    // Nor can Bloodline Recollector be cast at instant speed, though its prepare spell is an
    // instant.
    let mut t = TestGame::new(2);
    let card = t.hand(P0, "Bloodline Recollector");
    t.lands(P0, "Swamp", 4);
    t.set_step(P1, Step::Upkeep);
    assert!(crate::r_s08_common::legal_cast_methods(&mut t, P0, card).is_empty());
}

#[test]
fn a_prepared_creature_isnt_prepared_again() {
    cr!("723.3a", "723.3c");
    ruling!(
        "Bloodline Recollector",
        "A creature with a prepare spell can't become prepared more than once at the same time. For example, say Bloodline Recollector is on the battlefield and is prepared. During the current turn, three creatures die."
    );
    supported("Bloodline Recollector");
    let mut t = TestGame::new(2);
    let recollector = t.battlefield(P0, "Bloodline Recollector");
    let three_die = |t: &mut TestGame| {
        for _ in 0..3 {
            let b = t.battlefield(P1, "Grizzly Bears");
            destroy(t, b);
        }
    };
    three_die(&mut t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let first = prepared_copies(&t);
    assert_eq!(first.len(), 1);
    assert_eq!(t.obj(first[0]).chars.name, "Ancestral Craving");
    // The next turn, three more: the ability triggers and does nothing.
    t.advance_to(P1, Step::PrecombatMain);
    three_die(&mut t);
    t.advance_to(P1, Step::End);
    t.settle();
    assert_eq!(abilities_from(&t, recollector).len(), 1);
    t.resolve_all();
    assert_eq!(prepared_copies(&t), first);
    assert_eq!(t.g.exile.len(), 1);
    // Casting the copy makes it unprepared; then it can become prepared again.
    add_mana(&mut t, P0, ManaType::B, 1);
    t.answer_targets(P0, &[Entity::Player(P0)]);
    let hand = t.hand_size(P0);
    t.cast(P0, first[0]).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
    assert!(prepared_copies(&t).is_empty());
    t.advance_to(P0, Step::PrecombatMain);
    three_die(&mut t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(prepared_copies(&t).len(), 1);
}

#[test]
fn a_frog_copy_of_a_preparation_card_has_an_ordinary_prepare_spell() {
    cr!("723.3c", "707.9b");
    ruling!(
        "Diviner of Victory",
        "Creating a copy of a creature's prepare spell in exile ignores copy exceptions applied to that creature that would affect the copiable values of that spell."
    );
    supported("Diviner of Victory");
    supported("Croaking Counterpart");
    let mut t = TestGame::new(2);
    let diviner = t.battlefield(P0, "Diviner of Victory");
    cast_resolve(&mut t, P0, "Croaking Counterpart", &[e(diviner)]);
    let frog = tokens(&t, P0)[0];
    assert_eq!(t.obj(frog).chars.colors, ColorSet::single(Color::Green));
    assert_eq!(t.obj(frog).chars.subtypes.to_vec(), vec!["Frog"]);
    assert_eq!(t.pt(frog), (1, 1));
    // The token entered prepared (the Diviner put there by the test isn't).
    let copies = prepared_copies(&t);
    assert_eq!(copies.len(), 1);
    let o = t.obj(copies[0]);
    assert_eq!(o.chars.name, "Unwind History");
    assert_eq!(o.chars.colors, ColorSet::single(Color::Blue));
    assert!(o.is(CardType::Sorcery) && !o.is(CardType::Creature));
    assert!(o.chars.subtypes.is_empty());
    assert_eq!((o.chars.power, o.chars.toughness), (None, None));
    // It's cast as that sorcery.
    let bears = t.battlefield(P1, "Grizzly Bears");
    add_mana(&mut t, P0, ManaType::U, 2);
    t.answer_targets(P0, &[e(bears)]);
    let spell = t.cast(P0, copies[0]).go();
    let o = t.obj(spell);
    assert_eq!(o.chars.colors, ColorSet::single(Color::Blue));
    assert!(o.is(CardType::Sorcery) && !o.is(CardType::Creature));
    t.resolve_all();
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert_eq!(creatures(&t, P0).len(), 2);
}

#[test]
fn vensers_copies_are_his_controllers() {
    cr!("707.10");
    let mut t = TestGame::new(2);
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    change_copy_targets(&mut t, P0, &[Some(Entity::Player(P1))]);
    change_copy_targets(&mut t, P0, &[Some(Entity::Player(P1))]);
    for c in venser_spell(&mut t, bolt) {
        assert_eq!(t.obj(c).controller, P0);
    }
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (17, 14));
}
