//! Many tokens created at once: they enter the battlefield in one event, whatever kinds of them
//! replacement effects made (CR 614.12, 701.7a), and tokens that are alike are worked out once
//! (`alike_tokens.rs`), which changes nothing.

use mtg_engine::layers::computations;
use mtg_engine::properties::agent::full_text;
use mtg_engine::replace_log;
use mtg_engine::testing::*;
use mtg_engine::token_limit::MAX_TOKENS;
use mtg_engine::*;

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name}");
}

/// Casts `spell` with `lands` lands of the type `land` on a board with `mine` and `theirs`.
fn cast_among(
    mine: &[&str],
    theirs: &[&str],
    (land, lands): (&str, usize),
    spell: &str,
    targets: &[&str],
) -> TestGame {
    for name in mine.iter().chain(theirs).chain([&spell]) {
        supported(name);
    }
    let mut t = TestGame::new(2);
    for name in mine {
        t.battlefield(P0, name);
    }
    for name in theirs {
        t.battlefield(P1, name);
    }
    t.lands(P0, land, lands);
    let s = t.hand(P0, spell);
    let targets: Vec<Entity> = targets
        .iter()
        .map(|n| Entity::Object(t.named_on_battlefield(n)[0]))
        .collect();
    t.cast(P0, s).kicked(true).targets(&targets).go();
    t
}

/// Every way tokens can enter: unchanged, tapped, with counters, as copies (of a creature that
/// changes the others, one with a choice to make as it enters, one with loyalty), of several
/// kinds, among abilities that trigger for each of them.
#[test]
fn tokens_worked_out_together_enter_as_they_do_each_on_its_own() {
    cr!("614.12", "613.7m", "701.7a", "707.2");
    let soldiers = ("Plains", 2);
    let rite = ("Island", 9);
    type Board = (
        &'static [&'static str],
        &'static [&'static str],
        (&'static str, usize),
        &'static str,
        &'static [&'static str],
        usize,
    );
    let boards: [Board; 12] = [
        (
            &[
                "Academy Manufactor",
                "Academy Manufactor",
                "Doubling Season",
            ],
            &[],
            ("Mountain", 1),
            "Strike It Rich",
            &[],
            18,
        ),
        (
            &[
                "Doubling Season",
                "Chatterfang, Squirrel General",
                "Soul Warden",
                "Impact Tremors",
            ],
            &[],
            soldiers,
            "Raise the Alarm",
            &[],
            8,
        ),
        (
            &["Anointed Procession", "Cathars' Crusade", "Glorious Anthem"],
            &["Soul Warden"],
            soldiers,
            "Raise the Alarm",
            &[],
            4,
        ),
        // Effects that change how each enters.
        (
            &["Anointed Procession"],
            &["Authority of the Consuls"],
            soldiers,
            "Raise the Alarm",
            &[],
            4,
        ),
        (
            &[
                "Anointed Procession",
                "Renata, Called to the Hunt",
                "Hardened Scales",
            ],
            &[],
            soldiers,
            "Raise the Alarm",
            &[],
            4,
        ),
        // No creature can enter.
        (
            &["Anointed Procession", "Peregrin Took"],
            &["Containment Priest"],
            soldiers,
            "Raise the Alarm",
            &[],
            5,
        ),
        // Copies.
        (
            &["Elvish Archdruid"],
            &["Soul Warden"],
            rite,
            "Rite of Replication",
            &["Elvish Archdruid"],
            5,
        ),
        (
            &["Grizzly Bears", "Doubling Season"],
            &[],
            rite,
            "Rite of Replication",
            &["Grizzly Bears"],
            10,
        ),
        (
            &["Voice of All"],
            &[],
            rite,
            "Rite of Replication",
            &["Voice of All"],
            5,
        ),
        (
            &["Clone", "Grizzly Bears"],
            &[],
            rite,
            "Rite of Replication",
            &["Grizzly Bears"],
            5,
        ),
        (
            &["Tarmogoyf"],
            &["Blood Artist"],
            rite,
            "Rite of Replication",
            &["Tarmogoyf"],
            5,
        ),
        (
            &["Master of Etherium"],
            &["Ghostly Prison"],
            rite,
            "Rite of Replication",
            &["Master of Etherium"],
            5,
        ),
    ];
    for (mine, theirs, lands, spell, targets, tokens) in boards {
        let play = || {
            let mut t = cast_among(mine, theirs, lands, spell, targets);
            let before = computations();
            t.resolve_all();
            (computations() - before, t)
        };
        let (shared, t) = play();
        let ((each, u), _) = replace_log::capture("each on its own", play);
        assert_eq!(
            full_text(&t.g),
            full_text(&u.g),
            "{spell} among {mine:?} and {theirs:?}"
        );
        assert_eq!(
            t.g.history.tokens_created.get(&P0),
            Some(&(tokens as u32)),
            "{mine:?}"
        );
        assert!(
            shared <= each,
            "{mine:?}: {shared} computations, {each} each on its own"
        );
    }
}

/// Of the tokens one creation makes, none affects how another enters: a creature entering at
/// the same time as Renata gets no counter from it, whichever effect made each of them.
#[test]
fn additional_tokens_enter_with_the_tokens_they_are_added_to() {
    cr!("614.12", "614.1a", "608.2f");
    ruling!(
        "Renata, Called to the Hunt",
        "A creature entering the battlefield at the same time as Renata won't get an additional +1/+1 counter."
    );
    let mut t = cast_among(
        &["Chatterfang, Squirrel General"],
        &["Renata, Called to the Hunt"],
        ("Island", 6),
        "Stolen Identity",
        &["Renata, Called to the Hunt"],
    );
    let theirs = t.named_on_battlefield("Renata, Called to the Hunt")[0];
    t.resolve();
    let copies = t.named_on_battlefield("Renata, Called to the Hunt");
    assert_eq!(copies.iter().filter(|r| **r != theirs).count(), 1);
    let squirrel = t.named_on_battlefield("Squirrel Token");
    assert_eq!(squirrel.len(), 1);
    assert_eq!(t.counters(squirrel[0], "+1/+1"), 0);
    // One made once it's there does.
    t.lands(P0, "Plains", 2);
    let alarm = t.hand(P0, "Raise the Alarm");
    t.cast(P0, alarm).go();
    t.resolve_all();
    let counters: Vec<u32> = (t.named_on_battlefield("Squirrel Token").iter())
        .chain(&t.named_on_battlefield("Soldier Token"))
        .map(|o| t.counters(*o, "+1/+1"))
        .collect();
    assert_eq!(counters, [0, 1, 1, 1, 1]);
}

/// "Whenever one or more tokens you control enter" triggers once for a creation that became
/// tokens of several kinds.
#[test]
fn tokens_of_several_kinds_enter_in_one_event() {
    cr!("603.2c", "614.1a", "701.7a");
    for (with, land, spell, tokens) in [
        (
            "Chatterfang, Squirrel General",
            "Plains",
            "Raise the Alarm",
            4,
        ),
        ("Academy Manufactor", "Mountain", "Strike It Rich", 3),
        ("Peregrin Took", "Plains", "Raise the Alarm", 3),
    ] {
        let mine = ["Cloakwood Swarmkeeper", with];
        let mut t = cast_among(&mine, &[], (land, 2), spell, &[]);
        t.resolve_all();
        assert_eq!(t.g.history.tokens_created[&P0], tokens, "{with}");
        let keeper = t.named_on_battlefield("Cloakwood Swarmkeeper")[0];
        assert_eq!(t.counters(keeper, "+1/+1"), 1, "{with}");
    }
}

/// The work done for tokens alike doesn't grow with how many there are: the characteristics of
/// the whole board aren't computed again for each (they were five times for each token, which
/// for the 2,187 of seven Academy Manufactors took a minute).
#[test]
fn a_creation_of_thousands_of_tokens_ends_soon() {
    cr!("701.7a", "614.12", "614.5");
    ruling!(
        "Academy Manufactor",
        "If you control two Academy Manufactors and would create some number of Clue, Food, or Treasure tokens, you will instead create three times that many Clue tokens"
    );
    let work = |makers: usize| {
        let mut t = cast_among(
            &vec!["Academy Manufactor"; makers],
            &[],
            ("Mountain", 1),
            "Strike It Rich",
            &[],
        );
        let before = computations();
        t.resolve();
        for kind in ["Clue Token", "Food Token", "Treasure Token"] {
            let n = t.named_on_battlefield(kind).len();
            assert_eq!(
                n,
                3usize.pow(makers as u32 - 1),
                "{makers} Manufactors: {kind}"
            );
        }
        computations() - before
    };
    let few = work(2);
    assert_eq!(work(4), few);
    assert_eq!(work(7), few);
    assert!(few < 60, "{few}");
}

/// What one creation makes is limited by the engine, with every effect applied: seventy Doubling
/// Seasons (2⁷¹ Soldiers) and eighteen Academy Manufactors (3¹⁸) end.
#[test]
fn a_creation_makes_at_most_so_many_tokens() {
    cr!("701.7a", "614.1a");
    ruling!(
        "Doubling Season",
        "If there are three on the battlefield, then the number of tokens or counters is eight times the original number, and so on."
    );
    interp!("tokens-made-at-once-capped");
    let most = MAX_TOKENS as usize;
    let made = |with: &str, n: usize, land: &str, spell: &str| {
        let mut t = cast_among(&vec![with; n], &[], (land, 2), spell, &[]);
        t.resolve();
        t
    };
    // Raise the Alarm's two Soldiers: 2, 2¹¹ and all there can be.
    for (n, tokens) in [(0, 2), (10, 2_048)] {
        let t = made("Doubling Season", n, "Plains", "Raise the Alarm");
        assert_eq!(t.named_on_battlefield("Soldier Token").len(), tokens, "{n}");
        assert_eq!(t.g.history.tokens_created[&P0] as usize, tokens, "{n}");
    }
    let mut t = made("Doubling Season", 70, "Plains", "Raise the Alarm");
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), most);
    assert_eq!(t.g.history.tokens_created[&P0] as usize, most);
    // Each creation has its own limit.
    t.lands(P0, "Plains", 2);
    let alarm = t.hand(P0, "Raise the Alarm");
    t.cast(P0, alarm).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), 2 * most);
    let t = made("Academy Manufactor", 18, "Mountain", "Strike It Rich");
    let kinds = ["Clue Token", "Food Token", "Treasure Token"];
    let tokens = kinds.map(|k| t.named_on_battlefield(k).len());
    assert_eq!(tokens.iter().sum::<usize>(), most, "{tokens:?}");
}

/// A number of tokens beyond any type of number is no error either.
#[test]
fn a_creation_of_an_enormous_number_of_tokens_is_limited() {
    cr!("701.7a");
    interp!("tokens-made-at-once-capped");
    supported("Doubling Season");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    let spec = replacement::TokenCreate {
        chars: card("Grizzly Bears").characteristics(object::FaceState::Front),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let made = t.g.create_tokens(P0, spec, u32::MAX, None);
    assert_eq!(made.len(), MAX_TOKENS as usize);
}
