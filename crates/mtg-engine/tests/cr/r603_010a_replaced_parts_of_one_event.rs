//! When a replacement effect has instructions happen instead of one of several simultaneous
//! events ("instead exile that card and create a 2/2 black Zombie creature token", Kalitas,
//! Traitor of Ghet), they're part of the same event (CR 614.6; register
//! `replacing-instructions-run-as-the-effect-applies`): abilities that look back in time see
//! what left with their source (CR 603.10a), "one or more" abilities trigger once for it all
//! (CR 603.2c), and permanents entering together see each other (CR 603.6a). Found by the
//! review of research-settled-1, point 1: the engine made the instructions an event of their
//! own, before the others.

use crate::r614_audit_common::{cast_resolve, obj, supported};
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// "If a nontoken creature an opponent controls would die, instead exile ...".
const EXILERS: [&str; 2] = ["Kalitas, Traitor of Ghet", "The Darkness Crystal"];

/// P0's main phase, with `exiler` on P0's battlefield.
fn game(exiler: &str) -> TestGame {
    supported(exiler);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, exiler);
    t
}

#[test]
fn a_creature_exiled_instead_of_dying_sees_tokens_die_with_it() {
    cr!("603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    // Blood Artist: "Whenever this creature or another creature dies, target player loses 1
    // life and you gain 1 life." P0's effect has it exiled instead; two Soldier tokens die
    // at the same time: destroyed with it, or in one check of state-based actions (lethal
    // damage, 0 toughness).
    supported("Blood Artist");
    for exiler in EXILERS {
        for spell in ["Plague Wind", "Pyroclasm", "Infest"] {
            for artist_first in [true, false] {
                let mut t = game(exiler);
                let mut artist = None;
                if artist_first {
                    artist = Some(t.battlefield(P1, "Blood Artist"));
                }
                cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
                let artist = artist.unwrap_or_else(|| t.battlefield(P1, "Blood Artist"));
                t.answer_targets(P1, &[Entity::Player(P1)]);
                t.answer_targets(P1, &[Entity::Player(P0)]);
                t.set_step(P0, Step::PrecombatMain);
                cast_resolve(&mut t, P0, spell, &[]);
                assert_eq!(t.zone(artist), Zone::Exile, "{exiler}, {spell}");
                assert!(t.named_on_battlefield("Soldier Token").is_empty());
                // (One trigger's target is P1, the other's P0.)
                assert_eq!(t.life(P1), 21, "{exiler}, {spell}");
            }
        }
    }
}

#[test]
fn one_or_more_abilities_trigger_once_for_creatures_exiled_instead_of_dying() {
    cr!("603.2c", "603.10a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Dour Port-Mage",
        "leaves the battlefield at the same time one or more other creatures you control leave the battlefield without dying, its first ability will still trigger."
    );
    // Plague Wind: "Destroy all creatures you don't control. They can't be regenerated."
    let destroyed = ["Grizzly Bears", "Hill Giant", "Dour Port-Mage"];
    // Dour Port-Mage: "Whenever one or more other creatures you control leave the battlefield
    // without dying, draw a card." It's exiled with the two others.
    // Marneus Calgar: "Whenever one or more tokens you control enter, draw a card.": three
    // Zombies enter for Kalitas.
    // Ketramose, the New Dawn: "Whenever one or more cards are put into exile from graveyards
    // and/or the battlefield during your turn, you draw a card and lose 1 life."
    for (exiler, watcher) in [
        (EXILERS[0], "Marneus Calgar"),
        (EXILERS[0], "Ketramose, the New Dawn"),
        (EXILERS[1], "Ketramose, the New Dawn"),
    ] {
        let mut t = game(exiler);
        supported(watcher);
        t.battlefield(P0, watcher);
        for name in destroyed {
            supported(name);
            t.battlefield(P1, name);
        }
        let hands = [t.hand_size(P0), t.hand_size(P1)];
        cast_resolve(&mut t, P0, "Plague Wind", &[]);
        assert_eq!(t.g.exile.len(), 3, "{exiler}");
        let zombies = if exiler == EXILERS[0] { 3 } else { 0 };
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), zombies);
        assert_eq!(t.hand_size(P0), hands[0] + 1, "{exiler}, {watcher}");
        assert_eq!(t.hand_size(P1), hands[1] + 1, "{exiler}, Dour Port-Mage");
    }
}

#[test]
fn a_creature_entering_with_lotus_vale_sees_it_enter() {
    cr!("603.6a", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Genesis Wave",
        "All of the permanents put onto the battlefield this way enter at the same time. If any have triggered abilities that trigger on something else entering, they'll see each other."
    );
    // Lotus Vale: "If this land would enter, sacrifice two untapped lands instead. If you do,
    // put this land onto the battlefield. If you don't, put it into its owner's graveyard."
    // Tireless Tracker: "Landfall — Whenever a land you control enters, investigate."
    for name in ["Genesis Wave", "Lotus Vale", "Tireless Tracker"] {
        supported(name);
    }
    for vale_first in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        // (The third card revealed, a Mountain, isn't put onto the battlefield.)
        t.library_top(P0, "Mountain");
        let mut names = ["Lotus Vale", "Tireless Tracker"];
        if !vale_first {
            names.reverse();
        }
        let cards = names.map(|n| t.library_top(P0, n));
        t.lands(P0, "Forest", 6);
        t.lands(P0, "Swamp", 2);
        let wave = t.hand(P0, "Genesis Wave");
        t.answer_choose(P0, &cards.map(obj));
        t.cast(P0, wave).x(3).go();
        t.resolve_all();
        for c in cards {
            assert!(t.on_battlefield(c), "{}", t.dump_log());
        }
        assert_eq!(t.named_on_battlefield("Clue Token").len(), 1);
    }
}
