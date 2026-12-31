//! cards7-history: the renderer (`oracle/render/history_7.rs`) says each card's words for its
//! compiled form, and not for a form that does something else.

use mtg_engine::ability::*;
use mtg_engine::oracle::render::compare::check_card;
use mtg_engine::*;

/// Whether the renderer says the card's text for its compiled abilities with `from` changed to
/// `to` in their JSON (once; `from` is somewhere in it). `line`: only that line of the card.
#[track_caller]
fn says(name: &str, line: Option<&str>, from: &str, to: &str) -> bool {
    let mut def = (*card(name)).clone();
    let chars = &mut def.faces[0].chars;
    let mut abilities: Vec<Ability> = chars.abilities.iter().cloned().collect();
    if let Some(start) = line {
        let text = chars.rules_text.to_string();
        let mut lines = text.lines().filter(|l| l.starts_with(start));
        chars.rules_text = lines.next().expect(start).into();
        assert!(
            lines.next().is_none(),
            "{start}: more than one line of {name}"
        );
        abilities.retain(|a| a.text.starts_with(start));
        assert!(!abilities.is_empty(), "{start}: no ability of {name}");
    }
    let json = serde_json::to_value(&abilities).unwrap().to_string();
    assert!(json.contains(from), "{from} in {json}");
    let json = json.replacen(from, to, 1);
    let abilities: Vec<Ability> =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}: {json}"));
    chars.abilities = abilities.into_iter().collect();
    let c = check_card(&def);
    if !c.pass && from.is_empty() {
        println!(
            "{:?}\n{:?}\n{:?}",
            c.unmatched_oracle, c.unmatched_rendered, c.gaps
        );
    }
    c.pass
}

/// The card's own form is said in its words, and none of the changed ones is.
#[track_caller]
fn only_its_own(name: &str, line: Option<&str>, changes: &[(&str, &str)]) {
    assert!(
        says(name, line, "", ""),
        "{name}: its own form isn't said in its words"
    );
    let wrong: Vec<_> = changes
        .iter()
        .filter(|(from, to)| says(name, line, from, to))
        .collect();
    assert!(
        wrong.is_empty(),
        "{name}: said in the card's words: {wrong:#?}"
    );
}

#[test]
fn counters_and_their_history() {
    cr!("122.6");
    only_its_own(
        "Guinan, Ancient Advisor",
        None,
        &[
            // The number of counters, their kind, and what they were put on.
            (r#""Ge",{"Const":2}"#, r#""Ge",{"Const":3}"#),
            (r#""Ge",{"Const":2}"#, r#""Eq",{"Const":2}"#),
            (r#"{"Var":14541}"#, r#"{"Var":14542}"#),
            (r#""kind":"+1/+1""#, r#""kind":"-1/-1""#),
            (r#"{"Type":"Creature"}"#, r#"{"Type":"Artifact"}"#),
        ],
    );
    only_its_own(
        "La Forge, Thoughtful as Ever",
        None,
        &[
            (r#""who":"You"}},"Events""#, r#""who":"Any"}},"Events""#),
            (
                r#""who":"You"}},"Events""#,
                r#""who":"Opponent"}},"Events""#,
            ),
            (r#""who":"You"}},"Events""#, r#""who":"You"}},"Amount""#),
            (r#""Ge",{"Const":1}"#, r#""Ge",{"Const":2}"#),
            (r#""kind":null"#, r#""kind":"+1/+1""#),
            (r#""each":false"#, r#""each":true"#),
        ],
    );
}

#[test]
fn what_happened_this_game_and_this_turn() {
    cr!("608.2c");
    let whales = "turn: you've begun an extra turn this game";
    only_its_own(
        "H.M.S. Bounty, Unlikely Timeship",
        None,
        &[
            (
                &format!(r#"{{"Not":{{"Custom":"{whales}"}}}}"#),
                &format!(r#"{{"Custom":"{whales}"}}"#),
            ),
            (
                r#"{"Subtype":"Whale"},{"ControlledBy":"You"}"#,
                r#"{"Subtype":"Whale"}"#,
            ),
        ],
    );
    only_its_own(
        "First Contact",
        None,
        &[(
            r#""GainLife":{"n":{"Const":2}"#,
            r#""GainLife":{"n":{"Const":3}"#,
        )],
    );
    only_its_own("All Good Things...", None, &[]);
    let library = "put into its graveyard this turn from:library";
    only_its_own(
        "The Weaver King",
        None,
        &[
            (library, "put into its graveyard this turn from:battlefield"),
            (library, "put into its graveyard this turn from:"),
            (r#"{"OwnedBy":"Iterated"}"#, r#"{"OwnedBy":"You"}"#),
            (r#""EachOpponent""#, r#""EachPlayer""#),
            (r#""chooser":"You""#, r#""chooser":"Iterated""#),
            (r#""up_to":false"#, r#""up_to":true"#),
        ],
    );
}

#[test]
fn events_with_their_amount_and_cause() {
    cr!("603.2");
    let you = "event cause:a spell or ability you control";
    only_its_own(
        "Sahir, Visitor in Darkness",
        Some("Whenever a source"),
        &[
            (you, "event cause:a spell or ability an opponent controls"),
            (r#""Eq",{"Const":1}"#, r#""Eq",{"Const":2}"#),
            (r#""Eq",{"Const":1}"#, r#""Ge",{"Const":1}"#),
            (
                r#""LosesLife":{"who":"You"}"#,
                r#""LosesLife":{"who":"Any"}"#,
            ),
            (r#""to":{"Player":"You"}"#, r#""to":{"Player":"Any"}"#),
            (r#""Eq",{"Const":2}"#, r#""Eq",{"Const":3}"#),
        ],
    );
    only_its_own(
        "The Madcap Jester",
        None,
        &[
            (you, "event cause:a spell or ability an opponent controls"),
            (r#"{"OwnedBy":"Opponent"}"#, r#"{"OwnedBy":"You"}"#),
            (r#""from":"Library""#, r#""from":"Hand""#),
            (r#""to":"Exile""#, r#""to":"Graveyard""#),
            (r#""UntilEndOfYourNextTurn""#, r#""EndOfTurn""#),
            (r#""free":false"#, r#""free":true"#),
            (r#""spells_only":false"#, r#""spells_only":true"#),
            (r#"{"InZone":"Exile"}"#, r#"{"InZone":"Graveyard"}"#),
        ],
    );
    only_its_own(
        "Matoc, Lavamancer",
        None,
        &[(r#""per":"Other""#, r#""per":"Batch""#)],
    );
    only_its_own(
        "Chira, All In",
        None,
        &[
            (
                "random: a player discarded cards at random",
                "random: a player chose targets at random",
            ),
            (r#""FlipCoin":"You""#, r#""FlipCoin":"Any""#),
            (
                r#"{"Batched":{"per":"Batch","trigger":{"FlipCoin":"You"}}}"#,
                r#"{"FlipCoin":"You"}"#,
            ),
        ],
    );
}

#[test]
fn spells_and_abilities_put_on_the_stack() {
    cr!("608.2c");
    only_its_own(
        "Kai Winn, Faithless Leader",
        None,
        &[
            (
                r#""source":"ChosenName""#,
                r#""source":{"And":["Permanent","ChosenName"]}"#,
            ),
            (r#""include_mana":true"#, r#""include_mana":false"#),
            (r#"["Spell","ChosenName"]"#, r#"["Card","ChosenName"]"#),
        ],
    );
    only_its_own(
        "Glava, Five-Advents Mage",
        None,
        &[
            (r#""include_mana":false"#, r#""include_mana":true"#),
            ("becomes:5", "becomes:6"),
            (r#""do_once_per_turn":true"#, r#""do_once_per_turn":false"#),
            (r#""PermanentCard","Spell","HasX""#, r#""Spell","HasX""#),
        ],
    );
    only_its_own(
        "Yume, Chronicler of Valor",
        None,
        &[
            (r#""condition":"YourTurn""#, r#""condition":null"#),
            (r#""n":1,"who":"You""#, r#""n":2,"who":"You""#),
            (
                r#""intervening_if":{"Custom":"cast: another player spent mana to cast that spell"}"#,
                r#""intervening_if":null"#,
            ),
            (r#""kind":"Assist""#, r#""kind":"Convoke""#),
            // Not something else of yours than a spell.
            (r#"{"And":["Spell",{"Con"#, r#"{"And":["Card",{"Con"#),
            (r#"{"And":["Spell",{"Con"#, r#"{"And":[{"Con"#),
        ],
    );
    only_its_own(
        "Võx, Child of the Collective",
        None,
        &[
            // Two separate effects aren't one for both spells.
            (
                r#","Spell",{"Custom":"next spell:with the one before"}"#,
                r#","Spell""#,
            ),
            (r#"{"Type":"Artifact"},"#, ""),
        ],
    );
    only_its_own("The Unluckiest Planeswalker", None, &[]);
    only_its_own(
        "The Unluckiest Planeswalker",
        Some("+1"),
        &[
            (r#",{"Custom":"mana spent: this turn"}"#, ""),
            (r#"{"Subtype":"Aura"}"#, r#"{"Subtype":"Saga"}"#),
        ],
    );
}

#[test]
fn a_trigger_for_as_long_as_a_player_has_a_counter() {
    cr!("611.2b", "603.7a");
    only_its_own(
        "Miss Highwater",
        None,
        &[
            (r#""contract","Lt""#, r#""contract","Ge""#),
            (r#""contract","Ge""#, r#""poison","Ge""#),
            (r#"{\"Type\":\"Artifact"#, r#"{\"Type\":\"Enchantment"#),
            (r#""of":"TriggerObjects""#, r#""of":"This""#),
            (r#""controller":"You""#, r#""controller":"TriggerPlayer""#),
            (r#"{"Ref":{"Var":63120}}"#, r#""Any""#),
            (r#""once":true"#, r#""once":false"#),
        ],
    );
}
