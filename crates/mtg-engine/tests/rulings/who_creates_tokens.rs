//! Three things about a token that Crafty Cutpurse and Gather Specimens tell apart: who
//! creates it, and so owns it (CR 111.2), under whose control it's created, and under whose
//! control it enters (register
//! `who-creates-a-token-that-enters-under-another-players-control`).

use crate::r_s02_common::create_token;
use crate::r_s06_common::attach_new;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg11a_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `p`'s Crafty Cutpurse has entered and its ability has resolved.
fn cutpurse(t: &mut TestGame, p: PlayerId) {
    t.enter(p, "Crafty Cutpurse");
    t.resolve_all();
}

/// `n` tokens named `name` that P0 created and owns, under P1's control.
fn taken(name: &str, n: usize) -> Vec<(String, PlayerId, PlayerId)> {
    vec![(format!("{name} Token"), P1, P0); n]
}

#[test]
fn the_player_told_to_create_tokens_creates_and_owns_those_crafty_cutpurse_takes() {
    cr!("111.2", "110.2", "616.1b");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    ruling!(
        "Magus of the Bridge",
        "A token's owner is the player who created it, which may be different from the player who controls it or, in some weird cases, different than the player under whose control it entered the battlefield."
    );
    ruling!(
        "Trostani Discordant",
        "The owner of a token is the player who created it."
    );
    // "Now, the owner of a token is the player who created it, no matter what Crafty
    // Cutpurse says." (Eli Shiffrin, Core Set 2019 Comprehensive Rules Changes, July 6,
    // 2018, on what is now 111.2.)
    for back in ["Trostani Discordant", "Homeward Path"] {
        let mut t = game(&[
            "Crafty Cutpurse",
            "Raise the Alarm",
            "Mirkwood Bats",
            "Idol of Oblivion",
            back,
        ]);
        let idols = [P0, P1].map(|p| {
            t.battlefield(p, "Mirkwood Bats");
            t.battlefield(p, "Idol of Oblivion")
        });
        cutpurse(&mut t, P1);
        cast_out(&mut t, P0, "Raise the Alarm", "WC", &[]);
        assert_eq!(all_tokens(&t), taken("Soldier", 2));
        // "Whenever you create ... a token, each opponent loses 1 life.": P0's Bats alone.
        assert_eq!((t.life(P0), t.life(P1)), (20, 18));
        // "Activate only if you created a token this turn.": P0 did.
        assert!(t.activate(P1, idols[1], 0, &[]).is_err());
        assert!(t.activate(P0, idols[0], 0, &[]).is_ok());
        t.resolve_all();
        // "Each player gains control of all creatures they own."
        let id = t.battlefield(P0, back);
        if back == "Homeward Path" {
            t.activate(P0, id, 1, &[]).unwrap();
        } else {
            t.advance_to(P0, Step::End);
        }
        t.resolve_all();
        let soldier = ("Soldier Token".to_string(), P0, P0);
        assert_eq!(all_tokens(&t), vec![soldier; 2], "{back}");
    }
}

#[test]
fn each_player_creates_and_owns_their_own_tokens_that_crafty_cutpurse_takes() {
    cr!("111.2", "101.4");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    // "Each player creates a 1/1 green Cat creature token for each untapped Forest they
    // control.": all of them under P1's control.
    let mut t = game(&["Waiting in the Weeds", "Crafty Cutpurse"]);
    t.battlefield(P0, "Forest");
    t.battlefield(P1, "Forest");
    cutpurse(&mut t, P1);
    cast_out(&mut t, P0, "Waiting in the Weeds", "GGC", &[]);
    let mut got = all_tokens(&t);
    got.sort();
    let cat = |owner| ("Cat Token".to_string(), P1, owner);
    assert_eq!(got, vec![cat(P0), cat(P1)]);
}

#[test]
fn if_you_would_create_asks_who_creates_the_tokens() {
    cr!("614.1a", "616.1b", "111.2");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    ruling!(
        "Worldwalker Helm",
        "You don't need to control the spell or ability that creates the tokens, but you do have to be the one creating the tokens for Worldwaker Helm's first ability to apply."
    );
    ruling!(
        "Chatterfang, Squirrel General",
        "You don't need to control the spell or ability that creates the tokens, nor do you have to be the one creating the tokens for Chatterfang's ability to apply. As long as the tokens are being created under your control, Chatterang's replacement effect will apply."
    );
    let names = |t: &TestGame| {
        let mut v: Vec<String> = all_tokens(t)
            .into_iter()
            .map(|(n, controller, _)| {
                assert_eq!(controller, P1, "{n}");
                n.trim_end_matches(" Token").to_string()
            })
            .collect();
        v.sort();
        v.join(", ")
    };
    // P0 creates a token that P1's Crafty Cutpurse has created under P1's control.
    // `by_creator`: the card asks who would create it, so P0's applies and P1's doesn't;
    // the others ask under whose control it would be created: P1's applies.
    for (name, by_creator, token, then) in [
        ("Worldwalker Helm", true, "Treasure", "Map, Treasure"),
        ("Xorn", true, "Treasure", "Treasure, Treasure"),
        (
            "Jolene, the Plunder Queen",
            true,
            "Treasure",
            "Treasure, Treasure",
        ),
        (
            "Tippy-Toe, Terrific Partner",
            true,
            "Treasure",
            "Food, Treasure",
        ),
        ("Bilbo, Fellow Conspirator", true, "Food", "Food, Treasure"),
        ("Academy Manufactor", true, "Food", "Clue, Food, Treasure"),
        ("Peregrin Took", false, "Treasure", "Food, Treasure"),
        (
            "Chatterfang, Squirrel General",
            false,
            "Treasure",
            "Squirrel, Treasure",
        ),
        ("Parallel Lives", false, "Treasure", "Treasure, Treasure"),
    ] {
        for p in [P0, P1] {
            let mut t = game(&[name, "Crafty Cutpurse"]);
            t.battlefield(p, name);
            cutpurse(&mut t, P1);
            create_token(&mut t, P0, token);
            let applies = by_creator == (p == P0);
            let want = if applies { then } else { token };
            assert_eq!(names(&t), want, "{name}, {p:?}'s");
        }
    }
    // "If an opponent would create one or more tokens, they create half that many ...": P0
    // is P1's opponent, and still the one who creates them.
    for (p, n) in [(P1, 1), (P0, 2)] {
        let mut t = game(&["Halving Season", "Raise the Alarm"]);
        t.battlefield(p, "Halving Season");
        cutpurse(&mut t, P1);
        cast_out(&mut t, P0, "Raise the Alarm", "WC", &[]);
        assert_eq!(all_tokens(&t), taken("Soldier", n), "{p:?}'s");
    }
}

#[test]
fn tokens_you_create_under_another_players_control_are_the_first_you_create() {
    cr!("614.1a", "111.2");
    interp!("who-creates-a-token-that-enters-under-another-players-control");
    // P0's Saproling enters under P1's control. Then each player has a Moonlit Meditation
    // on a Gray Ogre ("The first time you would create one or more tokens each turn, you may
    // instead create that many tokens that are copies of enchanted permanent."): only P1
    // hasn't created a token yet this turn.
    let mut t = game(&["Moonlit Meditation", "Sprout", "Crafty Cutpurse"]);
    cutpurse(&mut t, P1);
    cast_out(&mut t, P0, "Sprout", "G", &[]);
    assert_eq!(all_tokens(&t), taken("Saproling", 1));
    for p in [P0, P1] {
        let ogre = t.battlefield(p, "Gray Ogre");
        attach_new(&mut t, p, "Moonlit Meditation", ogre);
        t.answer_yes(p, true);
        let from = t.asked().len();
        create_token(&mut t, p, "Treasure");
        let asked = asked_of(&t, p, from, |d| matches!(d, Decision::YesNo { .. }));
        assert_eq!(asked, usize::from(p == P1), "{p:?}");
        t.clear_answers();
    }
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 3);
}

#[test]
fn crafty_cutpurse_doesnt_return_a_token_gather_specimens_takes() {
    cr!("616.1b", "616.1g", "614.12");
    interp!("crafty-cutpurse-doesnt-return-a-token-gather-specimens-takes");
    // The token P0 creates for themselves enters under P1's control. P0's Crafty Cutpurse
    // is about the tokens created under an opponent's control, which this one wasn't.
    for specimens_first in [false, true] {
        let mut t = game(&["Crafty Cutpurse", "Gather Specimens", "Sprout"]);
        if specimens_first {
            respond(&mut t, P1, "Gather Specimens", "UUUCCC", &[]);
        }
        cutpurse(&mut t, P0);
        if !specimens_first {
            respond(&mut t, P1, "Gather Specimens", "UUUCCC", &[]);
        }
        cast_out(&mut t, P0, "Sprout", "G", &[]);
        assert_eq!(all_tokens(&t), taken("Saproling", 1), "{specimens_first}");
    }
    // Whoever creates the Saproling, P1's Crafty Cutpurse sees to it that it's created under
    // P1's control, and P0's Gather Specimens then has it enter under P0's.
    for creator in [P0, P1] {
        let mut t = game(&["Crafty Cutpurse", "Gather Specimens"]);
        cutpurse(&mut t, P1);
        respond(&mut t, P0, "Gather Specimens", "UUUCCC", &[]);
        create_token(&mut t, creator, "Saproling");
        let saproling = ("Saproling".to_string(), P0, creator);
        assert_eq!(all_tokens(&t), vec![saproling], "{creator:?} creates it");
    }
}
