//! Many tokens created at once: they enter the battlefield in one event, whatever kinds of them
//! replacement effects made (CR 614.12, 701.7a), and tokens that are alike are worked out once
//! (`alike_tokens.rs`), which changes nothing.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::layers::computations;
use mtg_engine::properties::agent::full_text;
use mtg_engine::replace_log;
use mtg_engine::testing::*;
use mtg_engine::token_limit::MAX_TOKENS;
use mtg_engine::turn::Step;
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
    let boards: [Board; 13] = [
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
        // The Treasure enters as it's created, the Squirrel after it with a counter.
        (
            &[
                "Chatterfang, Squirrel General",
                "Renata, Called to the Hunt",
            ],
            &[],
            ("Mountain", 1),
            "Strike It Rich",
            &[],
            2,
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

/// Plays a situation with the tokens that are alike worked out together, and again with each on
/// its own: the two games are the same. Returns the first.
fn played_either_way(play: impl Fn() -> TestGame) -> TestGame {
    let t = play();
    let (u, _) = replace_log::capture("each on its own", &play);
    assert_eq!(full_text(&t.g), full_text(&u.g));
    t
}

/// Tokens with something of their own: what each attacks, Roles attached to one creature,
/// counters each enters with, planeswalkers, copies of several tokens.
#[test]
fn tokens_that_enter_with_more_are_worked_out_like_each_on_its_own() {
    cr!("614.12", "508.4", "122.6", "306.5b", "303.7a", "704.5z");
    ruling!(
        "Anointed Procession",
        "then apply those abilities individually for each one."
    );
    ruling!(
        "Doubling Season",
        "Doubling Season affects permanents that enter with counters."
    );
    for name in [
        "Dalkovan Packbeasts",
        "Monstrous Rage",
        "Eyes of Gitaxias",
        "Jace, Cunning Castaway",
        "Rhys the Redeemed",
        "Raise the Alarm",
    ] {
        supported(name);
    }
    // Mobilize 3 and as many again, sent at three things.
    let t = played_either_way(|| {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Anointed Procession");
        let ox = t.battlefield(P0, "Dalkovan Packbeasts");
        let jace = t.battlefield(P2, "Jace, Cunning Castaway");
        t.advance_to(P0, Step::BeginningOfCombat);
        let attack = Answer::Attackers(vec![(ox, Entity::Player(P1))]);
        t.answer(P0, DecisionKind::Attackers, attack);
        let there = [Entity::Object(jace), Entity::Player(P1), Entity::Player(P2)];
        for at in there.iter().chain(&there) {
            t.answer_choose(P0, &[*at]);
        }
        t.advance_to(P0, Step::DeclareBlockers);
        t
    });
    let combat = t.g.combat.as_ref().expect("combat");
    let mut attacked: Vec<_> = (t.named_on_battlefield("Warrior Token").iter())
        .map(|w| combat.attack_target(*w))
        .collect();
    assert_eq!(attacked.len(), 6);
    assert_eq!(attacked[..3], attacked[3..]);
    attacked.truncate(3);
    attacked.dedup();
    assert_eq!(attacked.len(), 3);
    // Two Monster Roles on one creature: the newer one stays.
    let rage = ("Mountain", 1);
    let t = played_either_way(|| {
        let mine = ["Anointed Procession", "Grizzly Bears"];
        let mut t = cast_among(&mine, &[], rage, "Monstrous Rage", &["Grizzly Bears"]);
        t.resolve_all();
        t
    });
    assert_eq!(t.g.history.tokens_created[&P0], 2);
    assert_eq!(t.named_on_battlefield("Monster").len(), 1);
    assert_eq!(t.pt(t.named_on_battlefield("Grizzly Bears")[0]), (5, 3));
    // Incubate 3: two Incubators, each with twice the counters.
    let t = played_either_way(|| {
        let mine = ["Doubling Season"];
        let mut t = cast_among(&mine, &[], ("Island", 3), "Eyes of Gitaxias", &[]);
        t.resolve_all();
        t
    });
    let incubators = t.named_on_battlefield("Incubator Token");
    assert_eq!(incubators.len(), 2);
    assert!(incubators.iter().all(|i| t.counters(*i, "+1/+1") == 6));
    // Two planeswalkers, and as many again, each with twice the loyalty of a Jace.
    let t = played_either_way(|| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Doubling Season");
        let jace = t.battlefield(P0, "Jace, Cunning Castaway");
        t.g.obj_mut(jace).counters.insert("loyalty".into(), 5);
        t.advance_to(P0, Step::PrecombatMain);
        t.activate(P0, jace, 2, &[]).expect("-5");
        t.resolve_all();
        t
    });
    let jaces = t.named_on_battlefield("Jace, Cunning Castaway");
    assert_eq!(jaces.len(), 4);
    assert!(jaces.iter().all(|j| t.counters(*j, "loyalty") == 6));
    // A copy of each of four tokens, and as many again.
    let t = played_either_way(|| {
        let mine = ["Anointed Procession", "Rhys the Redeemed"];
        let mut t = cast_among(&mine, &[], ("Plains", 8), "Raise the Alarm", &[]);
        t.resolve_all();
        t.advance_to(P0, Step::PrecombatMain);
        let rhys = t.named_on_battlefield("Rhys the Redeemed")[0];
        t.activate(P0, rhys, 1, &[]).expect("copies");
        t.resolve_all();
        t
    });
    assert_eq!(t.named_on_battlefield("Soldier Token").len(), 12);
}

/// Copies of a double-faced permanent, whose exceptions change both their faces (CR 707.8a,
/// 707.9b), are alike too: worked out together they are what each is on its own, for no more work
/// a token than copies of a card with one face take.
#[test]
fn double_faced_copies_with_exceptions_are_worked_out_together() {
    cr!("614.12", "707.8a", "707.9b");
    let rebuilt = |land: &str, processions: usize| {
        let mut mine = vec!["Anointed Procession"; processions];
        mine.push(land);
        let lands = ("Savage Lands", 6);
        let mut t = cast_among(&mine, &[], lands, "Rebuild the City", &[land]);
        let before = computations();
        t.resolve();
        let work = computations() - before;
        let copies = t.named_on_battlefield(land);
        assert_eq!(copies.len(), 1 + (3 << processions), "{land}");
        assert!(copies[1..].iter().all(|a| t.pt(*a) == (3, 3)), "{land}");
        (work, t)
    };
    // Six copies, and 24.
    let more = |land: &str| rebuilt(land, 3).0 - rebuilt(land, 1).0;
    assert_eq!(more("Westvale Abbey"), more("Wastes"));
    let (_, t) = rebuilt("Westvale Abbey", 3);
    let (each, _) = replace_log::capture("each on its own", || rebuilt("Westvale Abbey", 3).1);
    assert_eq!(full_text(&t.g), full_text(&each.g));
}

/// Tokens an opponent creates under a player's control ("each token that would be created under
/// an opponent's control this turn is created under your control instead"): the opponent's
/// Academy Manufactor applies, as they still create the token (and own what's made, CR 111.2),
/// and so does what doubles the player's tokens; all of them enter in one event.
#[test]
fn tokens_created_under_another_players_control_enter_together() {
    cr!("111.2", "614.12", "603.2c", "616.1");
    ruling!(
        "Crafty Cutpurse",
        "Crafty Cutpurse’s replacement effect is applied before any other replacement effects that would also modify how the token enters the battlefield."
    );
    for name in ["Crafty Cutpurse", "Cloakwood Swarmkeeper"] {
        supported(name);
    }
    let t = played_either_way(|| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Cloakwood Swarmkeeper");
        t.battlefield(P0, "Anointed Procession");
        t.battlefield(P1, "Academy Manufactor");
        t.lands(P1, "Mountain", 1);
        t.advance_to(P1, Step::PrecombatMain);
        t.enter(P0, "Crafty Cutpurse");
        t.resolve_all();
        let strike = t.hand(P1, "Strike It Rich");
        t.cast(P1, strike).go();
        t.resolve_all();
        t
    });
    for kind in ["Clue Token", "Food Token", "Treasure Token"] {
        let made = t.named_on_battlefield(kind);
        assert_eq!(made.len(), 2, "{kind}");
        for o in made {
            assert_eq!((t.obj_now(o).controller, t.obj_now(o).owner), (P0, P1));
        }
    }
    let keeper = t.named_on_battlefield("Cloakwood Swarmkeeper")[0];
    assert_eq!(t.counters(keeper, "+1/+1"), 1);
}

/// Creatures entering together see each other enter: of five copies of Soul Warden and the five
/// Squirrels Chatterfang adds, each copy triggers for the nine others, and the Warden there
/// before for all ten.
#[test]
fn tokens_created_together_see_each_other_enter() {
    cr!("603.6a", "603.2c", "707.2");
    ruling!(
        "Soul Warden",
        "If this creature enters at the same time as one or more other creatures, its ability will trigger for each of those other creatures."
    );
    let t = played_either_way(|| {
        let mut t = cast_among(
            &["Soul Warden", "Chatterfang, Squirrel General"],
            &[],
            ("Island", 9),
            "Rite of Replication",
            &["Soul Warden"],
        );
        t.resolve_all();
        t
    });
    assert_eq!(t.named_on_battlefield("Soul Warden").len(), 6);
    assert_eq!(t.named_on_battlefield("Squirrel Token").len(), 5);
    assert_eq!(t.life(P0), 20 + 10 + 5 * 9);
}

/// "At the beginning of your end step, each player creates a 1/1 green Plant creature token."
/// (Grismold, the Dreadsower): the players create them at the same time, so the Imposing
/// Sovereign ("Creatures your opponents control enter tapped.") that the first player creates
/// instead, by Mirrormind Crown, isn't there yet as the second player's Plant enters.
#[test]
fn the_tokens_each_player_creates_enter_at_the_same_time() {
    cr!("101.4", "614.12");
    for name in [
        "Grismold, the Dreadsower",
        "Mirrormind Crown",
        "Imposing Sovereign",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grismold, the Dreadsower");
    let theirs = t.battlefield(P1, "Imposing Sovereign");
    let crown = t.battlefield(P0, "Mirrormind Crown");
    assert!(t.g.attach(crown, Entity::Object(theirs)));
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let sovereigns = t.named_on_battlefield("Imposing Sovereign");
    let [_, mine] = sovereigns[..] else {
        panic!("{sovereigns:?}");
    };
    assert_eq!(t.g.obj(mine).controller, P0);
    assert!(t.obj_now(mine).tapped);
    let plants = t.named_on_battlefield("Plant Token");
    let [plant] = plants[..] else {
        panic!("{plants:?}");
    };
    assert_eq!(t.g.obj(plant).controller, P1);
    assert!(!t.obj_now(plant).tapped, "{}", t.dump_log());
}

/// "Each player who controls the most creatures investigates." (No Witnesses): they too do so at
/// the same time, so the Manglehorn ("Artifacts your opponents control enter tapped.") that the
/// first player creates instead of a Clue isn't there yet as the second player's enters.
#[test]
fn the_clues_of_players_investigating_together_enter_at_the_same_time() {
    cr!("101.4", "614.12", "701.16a");
    interp!("sequential-investigations-are-separate-events");
    for name in ["No Witnesses", "Mirrormind Crown", "Manglehorn"] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Manglehorn");
    let crown = t.battlefield(P0, "Mirrormind Crown");
    assert!(t.g.attach(crown, Entity::Object(theirs)));
    t.lands(P0, "Plains", 4);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "No Witnesses");
    t.cast(P0, spell).go();
    t.answer_yes(P0, true);
    t.resolve();
    // (The Manglehorns have been destroyed with every other creature.)
    assert!(t.named_on_battlefield("Manglehorn").is_empty());
    let clues = t.named_on_battlefield("Clue Token");
    let [clue] = clues[..] else {
        panic!("{clues:?}: {}", t.dump_log());
    };
    assert_eq!(t.g.obj(clue).controller, P1);
    assert!(!t.obj_now(clue).tapped, "{}", t.dump_log());
}

/// Each of them has investigated, and nobody else: "Whenever you investigate for the first time
/// each turn" (Erdwal Illuminator) triggers for the one who isn't No Witnesses' controller, before
/// the Illuminator is destroyed with the rest.
#[test]
fn each_of_the_players_investigating_together_has_investigated() {
    cr!("101.4", "603.2", "701.16a");
    supported("No Witnesses");
    supported("Erdwal Illuminator");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P1, "Erdwal Illuminator");
    t.lands(P0, "Plains", 4);
    t.set_step(P0, Step::PrecombatMain);
    let spell = t.hand(P0, "No Witnesses");
    t.cast(P0, spell).go();
    t.resolve_all();
    let clues = |p| {
        let named = t.named_on_battlefield("Clue Token");
        named
            .iter()
            .filter(|c| t.g.obj(**c).controller == p)
            .count()
    };
    assert_eq!(
        [clues(P0), clues(P1), clues(P2)],
        [1, 2, 0],
        "{}",
        t.dump_log()
    );
}

/// The tokens of every kind a creation became get their timestamps in one order, which their
/// controller chooses (CR 613.7m): here the Treasure is the oldest, then the Food.
#[test]
fn the_tokens_of_a_creation_are_put_in_one_order() {
    cr!("613.7m", "614.1a");
    let mut t = cast_among(
        &["Academy Manufactor"],
        &[],
        ("Mountain", 1),
        "Strike It Rich",
        &[],
    );
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![2, 1, 0]));
    let from = t.asked().len();
    t.resolve();
    let orders: Vec<usize> = (t.asked()[from..].iter())
        .filter_map(|(_, d)| match d {
            Decision::Order { items, .. } => Some(items.len()),
            _ => None,
        })
        .collect();
    assert_eq!(orders, [3]);
    let since = |kind: &str| t.obj_now(t.named_on_battlefield(kind)[0]).timestamp;
    assert!(since("Treasure Token") < since("Food Token"));
    assert!(since("Food Token") < since("Clue Token"));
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
    replace_log::off(|| {
        let few = work(2);
        assert_eq!(work(4), few);
        assert_eq!(work(7), few);
        assert!(few < 60, "{few}");
    });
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
    replace_log::off(|| {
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
    });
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
    let made = replace_log::off(|| t.g.create_tokens(P0, spec, u32::MAX, None));
    assert_eq!(made.len(), MAX_TOKENS as usize);
}
