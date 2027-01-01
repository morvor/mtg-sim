//! The effect a spell's controller chooses for it as it resolves, among its own (an
//! Adventure's or Omen's rule, rebound, buyback, Feather's) and two or more others that
//! would apply to its being put into a graveyard (CR 616.1): they choose once, and the
//! effect applied is the one chosen, also among effects worded alike that different players
//! control. Effects of players too far away aren't offered (CR 801.13).

use crate::r506_common::custom_card;
use crate::r614_audit_common::*;
use mtg_engine::decision::Action;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const LEYLINE: &str = "Leyline of the Void";
const VOIDWALKER: &str = "Dauthi Voidwalker";
const VALGAVOTH: &str = "Valgavoth, Terror Eater";

/// Whether `p` could cast `card` in their own main phase, with three Mountains more.
fn may_cast(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.set_step(p, Step::PrecombatMain);
    t.lands(p, "Mountain", 3);
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let card = t.g.current(card);
    t.g.legal_actions(p)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
}

/// P0 casts Stomp (Bonecrusher Giant's Adventure) in a game of three in which each opponent
/// controls Valgavoth, and P2 counters it if `countered`. P0 answers with `pick`.
fn stomp_with_two_valgavoths(countered: bool, pick: usize) -> (TestGame, ObjectId, Vec<String>) {
    for c in [VALGAVOTH, "Bonecrusher Giant // Stomp", "Counterspell"] {
        supported(c);
    }
    let mut t = TestGame::new(3);
    t.battlefield(P1, VALGAVOTH);
    t.battlefield(P2, VALGAVOTH);
    t.lands(P0, "Mountain", 2);
    t.lands(P2, "Island", 2);
    let card = t.hand(P0, "Bonecrusher Giant // Stomp");
    pick_replacements(&mut t, P0, &[pick]);
    let spell = t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go();
    if countered {
        let counterspell = t.hand(P2, "Counterspell");
        t.g.turn.priority = Some(P2);
        t.cast(P2, counterspell).target(spell).go();
    }
    t.resolve_all();
    let mut asked = replacement_choices(&t);
    assert_eq!(asked.len(), 1, "one choice: {asked:?}");
    let (who, options) = asked.remove(0);
    assert_eq!(who, P0);
    (t, spell, options)
}

/// "If a card you didn't control would be put into an opponent's graveyard from anywhere,
/// exile it instead. During your turn, you may play cards exiled with Valgavoth.": both
/// apply to the card, and only the one chosen lets its controller play it.
#[test]
fn of_two_opponents_effects_worded_alike_the_one_chosen_applies() {
    cr!("616.1", "616.1e", "616.1f", "608.2n", "701.6a", "716.3d");
    interp!("leaving-the-stack-exile-among-other-replacements");
    for countered in [false, true] {
        let (_, _, options) = stomp_with_two_valgavoths(countered, 0);
        // The Adventure's own rule is for a spell that resolves.
        assert_eq!(options.len(), if countered { 2 } else { 3 }, "{options:?}");
        for (i, option) in options.iter().enumerate() {
            let (mut t, card, _) = stomp_with_two_valgavoths(countered, i);
            assert_eq!(t.zone(card), Zone::Exile, "{option}");
            let may = [P0, P1, P2].map(|p| may_cast(&mut t, p, card));
            let expected = [
                option.contains("Adventure"),
                option.contains("controlled by P1"),
                option.contains("controlled by P2"),
            ];
            assert_eq!(may, expected, "countered {countered}: {option}");
            assert_eq!(may.iter().filter(|m| **m).count(), 1, "{option}");
        }
    }
}

/// What became of a spell P0 resolved (or P1 countered) with P1's Leyline of the Void and
/// P2's Dauthi Voidwalker on the battlefield: the options P0 had, the zone its card is in by
/// P0's next main phase, and whether it was exiled with a void counter at first.
fn among_two_opponents_effects(
    name: &str,
    setup: impl Fn(&mut TestGame) -> ObjectId,
    pick: usize,
) -> (Vec<String>, Zone, bool) {
    supported(name);
    supported(LEYLINE);
    supported(VOIDWALKER);
    let mut t = TestGame::new(3);
    t.battlefield(P1, LEYLINE);
    t.battlefield(P2, VOIDWALKER);
    for p in [P0, P1, P2] {
        for _ in 0..3 {
            t.library_top(p, "Wastes");
        }
    }
    pick_replacements(&mut t, P0, &[pick]);
    let spell = setup(&mut t);
    t.resolve_all();
    let mut asked = replacement_choices(&t);
    assert_eq!(asked.len(), 1, "{name}: one choice: {asked:?}");
    let (who, options) = asked.remove(0);
    assert_eq!(who, P0);
    let void = t.counters(spell, "void") == 1;
    for p in [P1, P2] {
        t.advance_to(p, Step::PrecombatMain);
    }
    t.answer_yes(P0, false); // (rebound: P0 won't cast it from exile)
    t.advance_to(P0, Step::PrecombatMain);
    (options, t.zone(spell), void)
}

/// Each kind of effect of the spell's own, with Leyline of the Void's and Dauthi
/// Voidwalker's: one choice among the three, and only the effect chosen does anything. (What
/// would follow from the spell's own effect doesn't if another was chosen: Feather's card
/// isn't returned.)
#[test]
fn each_kind_of_own_effect_is_chosen_among_two_opponents_effects_at_once() {
    cr!("616.1", "616.1e", "616.1f", "608.2n");
    cr!("702.27a", "702.88a", "716.3d", "721.3d");
    type Setup = fn(&mut TestGame) -> ObjectId;
    let cases: [(&str, &str, Setup, Zone); 5] = [
        (
            "Bonecrusher Giant // Stomp",
            "Adventure",
            |t| {
                t.lands(P0, "Mountain", 2);
                let card = t.hand(P0, "Bonecrusher Giant // Stomp");
                t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go()
            },
            Zone::Exile,
        ),
        (
            "Dirgur Island Dragon // Skimming Strike",
            "Omen",
            |t| {
                t.lands(P0, "Island", 2);
                let card = t.hand(P0, "Dirgur Island Dragon // Skimming Strike");
                t.cast(P0, card).method(CastMethod::Half(1)).go()
            },
            Zone::Library(P0),
        ),
        (
            "Shock",
            "Rebound",
            |t| {
                supported("Cast Through Time");
                t.battlefield(P0, "Cast Through Time");
                t.lands(P0, "Mountain", 1);
                let card = t.hand(P0, "Shock");
                t.cast(P0, card).target(P1).go()
            },
            Zone::Exile,
        ),
        (
            "Whispers of the Muse",
            "Buyback",
            |t| {
                t.lands(P0, "Island", 6);
                let card = t.hand(P0, "Whispers of the Muse");
                t.cast(P0, card).kicked(true).go()
            },
            Zone::Hand(P0),
        ),
        (
            "Gods Willing",
            "return it to your hand at the beginning of the next end step", // (Feather's)
            |t| {
                supported("Feather, the Redeemed");
                let feather = t.battlefield(P0, "Feather, the Redeemed");
                t.lands(P0, "Plains", 1);
                let card = t.hand(P0, "Gods Willing");
                t.cast(P0, card).target(feather).go()
            },
            Zone::Hand(P0),
        ),
    ];
    for (name, own, setup, zone) in cases {
        let (options, ..) = among_two_opponents_effects(name, setup, 0);
        assert_eq!(options.len(), 3, "{name}: {options:?}");
        for (effect, expected) in [
            (own, (zone, false)),
            (LEYLINE, (Zone::Exile, false)),
            (VOIDWALKER, (Zone::Exile, true)),
        ] {
            let pick = option_index(&options, effect);
            let (_, zone, void) = among_two_opponents_effects(name, setup, pick);
            assert_eq!((zone, void), expected, "{name}: {effect}");
        }
    }
}

/// Five players, each with a range of influence of 1 (CR 801.2): P2's Leyline of the Void
/// can't affect P0's spell, so it isn't among the effects P0 chooses from, and choosing it
/// can't keep the Adventure's own rule from applying. P1's is within range.
#[test]
fn an_effect_out_of_range_isnt_offered_for_a_resolving_spell() {
    cr!("801.13", "801.13a", "616.1", "716.3d");
    supported(LEYLINE);
    supported("Bonecrusher Giant // Stomp");
    for (leylines, offered) in [(vec![P2], 0), (vec![P1], 2), (vec![P1, P2], 2)] {
        let config = GameConfig {
            range_of_influence: Some(1),
            ..GameConfig::default()
        };
        let mut t = TestGame::with_config(5, config);
        for p in &leylines {
            t.battlefield(*p, LEYLINE);
        }
        t.lands(P0, "Mountain", 2);
        let card = t.hand(P0, "Bonecrusher Giant // Stomp");
        // (The last option, if there are any.)
        pick_replacements(&mut t, P0, &[1]);
        let spell = t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go();
        t.resolve_all();
        let asked = replacement_choices(&t);
        let options = asked.first().map_or(0, |(_, o)| o.len());
        assert_eq!((asked.len() <= 1, options), (true, offered), "{asked:?}");
        assert_eq!(t.zone(spell), Zone::Exile);
        // On an Adventure unless P1's Leyline was there to be chosen.
        let on_an_adventure = may_cast(&mut t, P0, spell);
        assert_eq!(on_an_adventure, offered == 0, "{leylines:?}");
    }
}

/// An effect that one permanent generates twice (as if it had been granted the ability it
/// already has) is one option, as in every other choice among replacement effects, and
/// choosing it is the only choice.
#[test]
fn an_ability_a_permanent_has_twice_is_one_option_for_a_resolving_spell() {
    cr!("616.1", "716.3d");
    let exile = "If a card would be put into a graveyard from anywhere, exile it instead.";
    for pick in [0, 1] {
        let mut t = TestGame::new(2);
        let text = format!("{exile}\n{exile}");
        let twice = custom_card("Rest Twice", "Enchantment", None, &text);
        let twice = t.custom(P1, twice, Zone::Battlefield);
        assert_eq!(t.obj_now(twice).chars.abilities.len(), 2);
        t.lands(P0, "Mountain", 2);
        let card = t.hand(P0, "Bonecrusher Giant // Stomp");
        pick_replacements(&mut t, P0, &[pick]);
        let spell = t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go();
        t.resolve_all();
        let asked = replacement_choices(&t);
        assert_eq!(asked.len(), 1, "one choice: {asked:?}");
        assert_eq!(asked[0].1.len(), 2, "{asked:?}");
        assert_eq!(t.zone(spell), Zone::Exile);
        assert_eq!(may_cast(&mut t, P0, spell), pick == 0);
    }
}

/// A commander cast as an Omen: shuffled into the library by its own rule, its owner may put
/// it into the command zone instead (CR 903.9b); exiled by an opponent's effect, they may
/// put it there from exile (CR 903.9a).
#[test]
fn a_commander_cast_as_an_omen_goes_where_the_chosen_effect_or_its_owner_puts_it() {
    cr!("616.1", "616.1f", "721.3d", "903.9a", "903.9b");
    let dragon = "Dirgur Island Dragon // Skimming Strike";
    for command in [false, true] {
        let setup = |t: &mut TestGame| {
            t.lands(P0, "Island", 2);
            let card = t.hand(P0, dragon);
            t.g.config.variant = Variant::Commander;
            t.g.obj_mut(card).is_commander = true;
            t.answer_yes(P0, command);
            t.cast(P0, card).method(CastMethod::Half(1)).go()
        };
        let (options, ..) = among_two_opponents_effects(dragon, setup, 0);
        assert_eq!(options.len(), 3, "{options:?}");
        for (effect, zone) in [
            ("Omen", Zone::Library(P0)),
            (LEYLINE, Zone::Exile),
            (VOIDWALKER, Zone::Exile),
        ] {
            let pick = option_index(&options, effect);
            let (_, now, _) = among_two_opponents_effects(dragon, setup, pick);
            let expected = if command { Zone::Command } else { zone };
            assert_eq!(now, expected, "{effect}, to the command zone: {command}");
        }
    }
}

/// A copy of a spell isn't a card (CR 108.2), which the opponents' effects are about, so
/// there's nothing to choose as it resolves.
#[test]
fn nothing_is_chosen_for_a_resolving_copy_of_a_spell() {
    cr!("108.2", "112.1a", "707.10");
    for c in [LEYLINE, VOIDWALKER, "Reverberate"] {
        supported(c);
    }
    let mut t = TestGame::new(3);
    t.battlefield(P1, LEYLINE);
    t.battlefield(P2, VOIDWALKER);
    t.lands(P0, "Mountain", 4);
    let card = t.hand(P0, "Bonecrusher Giant // Stomp");
    let stomp = t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go();
    let reverberate = t.hand(P0, "Reverberate");
    t.cast(P0, reverberate).target(stomp).go();
    pick_replacements(&mut t, P0, &[1]); // (for Reverberate itself)
    t.resolve();
    let asked = replacement_choices(&t).len();
    t.resolve(); // the copy
    assert_eq!((t.life(P1), t.stack_len()), (18, 1));
    assert_eq!(replacement_choices(&t).len(), asked);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    assert_eq!(replacement_choices(&t).len(), asked + 1);
}
