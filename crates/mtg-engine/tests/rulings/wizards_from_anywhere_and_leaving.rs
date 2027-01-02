//! An ability that triggers when a card is put into a graveyard, or into exile, "from anywhere"
//! isn't caused to trigger by the permanent leaving the battlefield (CR 603.6c), so Gandalf the
//! White doesn't make it trigger an additional time; a creature dying does cause it to trigger
//! (Teysa Karlov, Drivnod). Matt Tabak, Mar 19, 2026
//! (https://bsky.app/profile/wotcmatt.bsky.social/post/3mhgnfzosps2c), of Profane Memento: "It
//! also left the battlefield, but that event was not what caused PM to trigger."

use crate::r_s01_common::*;
use crate::r_s02_common::destroy;
use mtg_engine::testing::*;
use mtg_engine::types::counters::MINUS1;
use mtg_engine::*;

/// P0 has `mine`; the permanent `name` of `whose` is destroyed. How often abilities triggered.
fn triggered(mine: &[&str], whose: PlayerId, name: &str) -> (TestGame, Vec<ObjectId>, usize) {
    let mut t = TestGame::new(2);
    let mine: Vec<ObjectId> = (mine.iter())
        .map(|n| {
            supported(n);
            t.battlefield(P0, n)
        })
        .collect();
    if mine.len() > 1 && t.obj_now(mine[1]).chars.name == "Moonshadow" {
        t.g.add_counters(Entity::Object(mine[1]), MINUS1, 6, None);
    }
    let dying = t.battlefield(whose, name);
    destroy(&mut t, dying);
    let n = t.stack_len();
    t.resolve_all();
    (t, mine, n)
}

#[test]
fn gandalf_doesnt_double_a_from_anywhere_ability() {
    cr!("603.2d", "603.6c");
    interp!("from-anywhere-isnt-caused-by-leaving-the-battlefield");
    // Profane Memento: "Whenever a creature card is put into an opponent's graveyard from
    // anywhere, you gain 1 life." P1's legendary creature dies.
    let (t, _, n) = triggered(
        &["Gandalf the White", "Profane Memento"],
        P1,
        "Isamaru, Hound of Konda",
    );
    assert_eq!((n, t.life(P0)), (1, 21), "{}", t.dump_log());
    // Moonshadow (six -1/-1 counters): "Whenever one or more permanent cards are put into your
    // graveyard from anywhere while this creature has a -1/-1 counter on it, remove a -1/-1
    // counter from this creature." P0's artifact is put into the graveyard.
    let (t, mine, n) = triggered(&["Gandalf the White", "Moonshadow"], P0, "Ornithopter");
    assert_eq!((n, t.counters(mine[1], MINUS1)), (1, 5), "{}", t.dump_log());
    // The War Doctor: "Whenever one or more other permanents phase out and whenever one or more
    // other cards are put into exile from anywhere, put a time counter on The War Doctor." P1's
    // legendary creature is exiled.
    supported("The War Doctor");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Gandalf the White");
    let doctor = t.battlefield(P0, "The War Doctor");
    let dog = t.battlefield(P1, "Isamaru, Hound of Konda");
    t.g.exile_object(dog, None).unwrap();
    t.g.flush_events();
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(doctor, "time"), 1);
}

#[test]
fn gandalf_doubles_abilities_about_leaving_the_battlefield() {
    cr!("603.2d", "603.6c", "700.4");
    interp!("from-anywhere-isnt-caused-by-leaving-the-battlefield");
    ruling!(
        "Gandalf the White",
        "an ability that triggers \"whenever a creature dies\" would trigger twice if a legendary creature or an artifact creature dies while Gandalf the White is on the battlefield"
    );
    // Blood Artist: "Whenever this creature or another creature dies, ..."; Disciple of the Vault:
    // "Whenever an artifact is put into a graveyard from the battlefield, ..."
    for (watcher, whose, name) in [
        ("Blood Artist", P1, "Isamaru, Hound of Konda"),
        ("Disciple of the Vault", P1, "Mind Stone"),
    ] {
        let mut t = TestGame::new(2);
        supported(watcher);
        t.battlefield(P0, "Gandalf the White");
        t.battlefield(P0, watcher);
        let dying = t.battlefield(whose, name);
        destroy(&mut t, dying);
        assert_eq!(t.stack_len(), 2, "{watcher}: {}", t.dump_log());
    }
}

#[test]
fn teysa_and_drivnod_double_a_from_anywhere_ability_a_dying_creature_triggers() {
    cr!("603.2d", "603.10a", "700.4");
    interp!("from-anywhere-isnt-caused-by-leaving-the-battlefield");
    release_note!("Drivnod, Carnage Dominus", "ec522f7d");
    ruling!(
        "Teysa Karlov",
        "If a creature dying at the same time as Teysa (including Teysa itself dying) causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time."
    );
    ruling!(
        "Drivnod, Carnage Dominus",
        "If a creature dying at the same time as Drivnod (including Drivnod itself dying) causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time."
    );
    for doubler in ["Teysa Karlov", "Drivnod, Carnage Dominus"] {
        let (t, _, n) = triggered(&[doubler, "Profane Memento"], P1, "Grizzly Bears");
        assert_eq!((n, t.life(P0)), (2, 22), "{doubler}: {}", t.dump_log());
        // It dies with the Bears. Blood Artist's ability looks back at the board before that and
        // is doubled for both creatures; the Memento's doesn't, and by then the doubler is gone.
        for (watcher, triggers) in [("Blood Artist", 4), ("Profane Memento", 1)] {
            let mut t = TestGame::new(2);
            let dying = [
                t.battlefield(P0, doubler),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            t.battlefield(P0, watcher);
            t.g.destroy_all(dying.to_vec(), None, false);
            t.g.flush_events();
            t.settle();
            assert_eq!(t.stack_len(), triggers, "{doubler}, {watcher}");
        }
    }
}
