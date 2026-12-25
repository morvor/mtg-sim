//! cards7-libraries, review: texts no card has, close to the wordings of
//! `oracle/patterns/libraries_7.rs`. Each is read as CR 608.2c says (the whole text, by the
//! rules of English) or refused; and the renderer doesn't say a card's words for a compiled
//! form that isn't the card's.

use mtg_engine::ability::*;
use mtg_engine::mana::ManaCost;
use mtg_engine::oracle::render::compare::check_card;
use mtg_engine::oracle::render::{render_abilities, FaceInfo};
use mtg_engine::oracle::{compile, CompileContext};
use mtg_engine::types::TypeLine;
use mtg_engine::*;

/// The abilities of a card with this text; `None` if part of it isn't understood.
fn compiled(type_line: &str, text: &str) -> Option<Vec<Ability>> {
    let tl = TypeLine::parse(type_line);
    let creature = type_line == "Creature";
    let ctx = CompileContext {
        card_name: "Probe",
        full_name: "Probe",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: creature.then_some("1"),
        toughness: creature.then_some("1"),
    };
    let c = compile(text, &ctx);
    c.unsupported.is_empty().then_some(c.abilities)
}

/// Every text of `read` is understood, and none of `refused` is.
#[track_caller]
fn only(type_line: &str, read: &[String], refused: &[String]) {
    let wrong = |texts: &[String], understood: bool| -> Vec<String> {
        texts
            .iter()
            .filter(|t| compiled(type_line, t).is_some() != understood)
            .map(|t| format!("should be understood: {understood}: {t}"))
            .collect()
    };
    let all = [wrong(read, true), wrong(refused, false)].concat();
    assert!(all.is_empty(), "\n{}", all.join("\n"));
}

/// Each text after the same beginning.
fn after<const N: usize>(start: &str, texts: [&str; N]) -> Vec<String> {
    texts.iter().map(|t| format!("{start}{t}")).collect()
}

/// Each text before the same end.
fn before<const N: usize>(texts: [&str; N], end: &str) -> Vec<String> {
    texts.iter().map(|t| format!("{t}{end}")).collect()
}

const ENTERS: &str = "When this creature enters, ";
const UPKEEP: &str = "At the beginning of your upkeep, ";

#[test]
fn the_owner_of_a_target_is_an_objects_owner_who_shuffles_that_object_in() {
    cr!("608.2c");
    only(
        "Instant",
        &after(
            "The owner of ",
            [
                "target creature draws two cards, then shuffles that creature into their library.",
                "up to one target creature draws two cards, then shuffles that creature into their library.",
            ],
        ),
        &after(
            "The owner of ",
            [
                "target player draws two cards, then shuffles that player into their library.",
                "up to two target creatures draws two cards, then shuffles that creature into their library.",
                "target creature draws two cards, then shuffles that creature into your library.",
                "target creature draws two cards, then shuffles their graveyard into their library.",
            ],
        ),
    );
}

#[test]
fn that_much_life_to_pay_is_the_life_or_damage_of_the_trigger_event() {
    cr!("608.2c");
    only(
        "Creature",
        &before(
            [
                "Whenever you gain life",
                "Whenever an opponent loses life",
                "Whenever this creature is dealt damage",
                "Whenever this creature deals combat damage to a player",
            ],
            ", you may pay that much life. If you do, draw a card.",
        ),
        // No life or damage in the event, or an instruction before that could give another
        // amount.
        &before(
            [
                "When this creature enters, ",
                "Whenever this creature attacks, ",
                "Whenever one or more creatures you control attack, ",
                "Whenever a creature dies, ",
                "Whenever you draw a card, ",
                "At the beginning of your upkeep, ",
                "Whenever you gain life, draw a card, then ",
                "Whenever you gain life, target opponent loses 1 life. ",
                "When this creature enters, each opponent loses 3 life. ",
                "",
            ],
            "you may pay that much life. If you do, draw a card.",
        ),
    );
}

#[test]
fn that_player_is_who_controls_the_one_target_spell() {
    cr!("608.2c");
    only(
        "Instant",
        &before(
            [
                "Choose target spell an opponent controls.",
                "Choose target noncreature spell an opponent controls.",
            ],
            " That player may exile it. If they don't, draw a card.",
        ),
        // More than one player is named, or none.
        &before(
            [
                "Choose target spell an opponent controls that targets a player.",
                "Choose target opponent and target spell an opponent controls.",
                "Choose two target spells an opponent controls.",
                "Choose target noncreature spell.",
                "Choose target spell you control.",
            ],
            " That player may exile it. If they don't, draw a card.",
        ),
    );
}

#[test]
fn a_card_makes_a_copy_of_itself_only_where_it_is_said_to_be() {
    cr!("608.2c", "113.6b");
    let copy = |cost: &str, end: &str| {
        format!("{cost}: Create a copy of ~. You may cast the copy.{end}").replace('~', "Probe")
    };
    only(
        "Creature",
        &[
            copy("{1}", " Activate only if ~ is exiled."),
            copy(
                "Exile a card from your hand",
                " Activate only during your turn and only if ~ is exiled.",
            ),
        ],
        // A permanent isn't a card to copy and cast; and the ability functions on the
        // battlefield.
        &[
            copy("{1}", ""),
            copy("{T}", " Activate only during your turn."),
            "When this creature dies, create a copy of Probe. You may cast the copy.".into(),
            "Whenever this creature attacks, create a copy of Probe.".into(),
        ],
    );
}

#[test]
fn a_cost_a_card_in_exile_cant_pay_is_no_cost_of_its_ability() {
    cr!("608.2c", "113.6b");
    let end = ": Draw a card. Activate only if Probe is exiled.";
    only(
        "Creature",
        &before(
            [
                "{2}",
                "{2}, Pay 2 life",
                "Discard a card",
                "Exile a card from your hand",
                "Sacrifice a creature",
            ],
            end,
        ),
        &before(
            [
                "{T}",
                "Sacrifice this creature",
                "Discard this card",
                "{2}, Exile this card from your graveyard",
                "Remove a +1/+1 counter from this creature",
            ],
            end,
        ),
    );
}

#[test]
fn that_nonland_card_is_the_one_your_cards_were_exiled_until() {
    cr!("608.2c");
    let gains =
        " That nonland card gains \"{2}: Draw a card. Activate only if this card is exiled.\"";
    only(
        "Creature",
        &before(
            ["{T}: Exile cards from the top of your library until you exile a nonland card."],
            gains,
        ),
        &before(
            [
                "{T}: Exile cards from the top of your library until you exile a creature card.",
                "{T}: Exile the top card of your library.",
                "{T}: Exile the top three cards of your library.",
                "{T}: Exile target card from a graveyard.",
                "{T}: Mill three cards.",
                "{T}: Reveal cards from the top of your library until you reveal a nonland card.",
                "{T}: Reveal cards from the top of your library until you reveal a nonland card. Put that card into your hand and the rest on the bottom of your library in a random order.",
            ],
            gains,
        ),
    );
}

#[test]
fn cards_two_players_exiled_are_each_players_only_by_who_exiled_them() {
    cr!("608.2c");
    let theirs = "Target opponent looks at the top card of your library, then exiles it face down.";
    let yours = "You look at the top two cards of their library, then exile them face down.";
    let plays = "For each card exiled this way, the player who exiled it may play it for as long as it remains exiled.";
    only(
        "Sorcery",
        &[format!("{theirs} {yours} {plays}")],
        &[
            format!("{theirs} {yours}"),
            format!("{theirs} {plays}"),
            format!("{theirs} Draw a card. {yours} {plays}"),
            format!("{theirs} Target opponent loses 1 life. {yours} {plays}"),
            format!(
                "{theirs} {yours} For each card exiled this way, its owner may play it for as long as it remains exiled."
            ),
            format!("{theirs} {yours} You may play those cards for as long as they remain exiled."),
            format!(
                "{theirs} {yours} {}",
                plays.replace("for as long as it remains exiled", "until end of turn")
            ),
        ],
    );
}

#[test]
fn those_permanents_are_what_was_just_put_onto_the_battlefield() {
    cr!("608.2c");
    let opponents = "For each of those permanents, choose a different opponent. Each opponent gains control of the permanent for which they were chosen.";
    let texts = |v: &[&str]| -> Vec<String> {
        v.iter()
            .map(|t| format!("{ENTERS}{t} {opponents}"))
            .collect()
    };
    only(
        "Creature",
        &texts(&[
            "return all creature cards from your graveyard to the battlefield.",
            "return all creature cards from your graveyard to the battlefield. They're goaded for the rest of the game.",
        ]),
        &texts(&[
            "return all creature cards from your graveyard to your hand.",
            "exile the top two cards of your library.",
            "destroy all creatures.",
            "tap all creatures.",
            "untap all creatures you control. They're goaded for the rest of the game.",
            "return all creature cards from your graveyard to the battlefield. Draw a card.",
            "return all creature cards from your graveyard to the battlefield. Exile all creatures.",
        ]),
    );
}

#[test]
fn target_players_libraries_are_of_a_number_of_players() {
    cr!("608.2c");
    only(
        "Creature",
        &after(
            ENTERS,
            [
                "exile the top card of two target players' libraries.",
                "exile the top three cards of up to two target opponents' libraries.",
            ],
        ),
        &after(
            ENTERS,
            [
                "exile the top card of target players' libraries.",
                "exile the top card of two target creatures' libraries.",
                // Which of the two?
                "exile the top card of two target players' libraries. That player loses 2 life.",
            ],
        ),
    );
}

#[test]
fn you_search_for_each_player_who_controlled_what_one_instruction_destroyed() {
    cr!("608.2c");
    let destroy = "destroy all artifacts and enchantments. ";
    let each = "For each player who controlled a permanent destroyed this way, ";
    let put = " Put those cards onto the battlefield tapped, then shuffle.";
    let texts = |v: &[(&str, &str, &str)]| -> Vec<String> {
        v.iter()
            .map(|(before, search, after)| format!("{ENTERS}{before}{each}{search}{after}"))
            .collect()
    };
    let land = "search your library for a basic land card.";
    only(
        "Creature",
        &texts(&[
            (destroy, land, put),
            (
                destroy,
                land,
                " Put those cards into your hand, then shuffle.",
            ),
        ]),
        &texts(&[
            // Not all of what was destroyed this way, or nothing was.
            (
                "destroy all artifacts. Destroy all enchantments. ",
                land,
                put,
            ),
            (
                "destroy all artifacts, then destroy all enchantments. ",
                land,
                put,
            ),
            ("exile all artifacts and enchantments. ", land, put),
            // Another number of cards, ones that have to be found (CR 701.23d), another
            // library, or more to do for each player.
            (
                destroy,
                "search your library for two basic land cards.",
                put,
            ),
            (destroy, "search your library for a card.", put),
            (
                destroy,
                "search that player's library for a basic land card.",
                put,
            ),
            (
                destroy,
                "search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
                "",
            ),
        ]),
    );
    // The players may be opponents only.
    let for_opponents = |before: &str, verb: &str| {
        let each = format!("For each opponent who controlled a permanent {verb} this way");
        let search = "search your library for a basic land card or a Desert card.";
        format!("{ENTERS}{before}{each}, {search}{put}")
    };
    let read = for_opponents(destroy, "destroyed");
    only(
        "Creature",
        &[read.clone()],
        &[for_opponents(
            "exile all artifacts and enchantments. ",
            "exiled",
        )],
    );
    let (words, gaps) = rendered(&compiled("Creature", &read).unwrap());
    let counted = "for each opponent who controlled a permanent destroyed this way";
    assert!(!gaps && words.contains(counted), "{words}");
}

#[test]
fn those_cards_to_cast_from_are_the_last_ones_the_text_is_about() {
    cr!("608.2c");
    let start = format!(
        "{UPKEEP}exile the top three cards of your library. Each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with the highest number. "
    );
    let texts = |first: &[&str]| -> Vec<String> {
        first
            .iter()
            .map(|first| {
                format!("{start}{first}, then they may cast a spell from among those cards without paying its mana cost. You put a card from among them that wasn't cast this way into your hand.")
            })
            .collect()
    };
    only(
        "Creature",
        &texts(&[
            "This creature deals that much damage to them",
            "They lose 2 life",
        ]),
        &texts(&[
            "They mill three cards",
            "They draw three cards",
            "They discard two cards",
        ]),
    );
}

#[test]
fn the_highest_number_is_one_the_players_chose() {
    cr!("608.2c");
    let numbers =
        "each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. ";
    let highest = "choose an opponent with the highest number. This creature deals ";
    let texts = |v: &[(&str, &str)]| -> Vec<String> {
        v.iter()
            .map(|(numbers, amount)| format!("{UPKEEP}{numbers}{highest}{amount}"))
            .collect()
    };
    only(
        "Creature",
        &texts(&[
            (numbers, "that much damage to them."),
            (numbers, "3 damage to them."),
        ]),
        &texts(&[
            ("", "that much damage to them."),
            ("", "3 damage to them."),
            ("draw a card. ", "3 damage to them."),
            // "That much" is read as the number only for the chosen player.
            (numbers, "that much damage to each opponent."),
        ]),
    );
    // The beginning of a step has no amount for "that much" to be.
    only(
        "Creature",
        &[],
        &after(
            UPKEEP,
            [
                "you gain that much life.",
                "choose an opponent. This creature deals that much damage to them.",
                "each opponent secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with the highest number. They lose that much life.",
            ],
        ),
    );
}

/// The rendered lines of the abilities, and whether something in them has no words.
fn rendered(abilities: &[Ability]) -> (String, bool) {
    let r = render_abilities(
        abilities,
        &FaceInfo {
            name: "Probe".into(),
            ..Default::default()
        },
    );
    (r.lines.join("\n"), !r.gaps.is_empty())
}

/// The abilities of `text`, with `from` in their JSON changed to `to`.
fn changed(type_line: &str, text: &str, from: &str, to: &str) -> Vec<Ability> {
    let abilities = compiled(type_line, text).expect(text);
    let json = serde_json::to_value(&abilities).unwrap().to_string();
    assert_eq!(json.matches(from).count(), 1, "{from} in {json}");
    serde_json::from_str(&json.replace(from, to)).unwrap()
}

#[test]
fn another_instructions_objects_arent_worded_as_the_cards_are() {
    cr!("608.2c");
    // "Those permanents" and "a card that player milled this way" are what the instruction
    // before was about, not something remembered elsewhere.
    for (text, what) in [
        (
            "When this creature enters, return all creature cards from your graveyard to the battlefield. For each of those permanents, choose a different opponent. Each opponent gains control of the permanent for which they were chosen.",
            r#""OpponentForEach":{"gain_control":true,"what":{"Var":0}}"#,
        ),
        (
            "Whenever this creature attacks, each player mills three cards. For each player, you may cast a card that player milled this way without paying its mana cost.",
            r#""CastOneOfEachPlayers":{"from":{"Var":0}}"#,
        ),
    ] {
        let (words, gap) = rendered(&compiled("Creature", text).unwrap());
        assert!(!gap, "{words}");
        let other = changed("Creature", text, what, &what.replace(r#""Var":0"#, r#""Var":7"#));
        assert!(rendered(&other).1, "{text}");
    }
}

#[test]
fn an_ability_that_works_in_exile_says_so() {
    cr!("113.6b");
    let text = "{2}: Draw a card. Activate only if Probe is exiled.";
    let (words, gap) = rendered(&compiled("Creature", text).unwrap());
    assert!(words.contains("only if ~ is exiled") && !gap, "{words}");
    // The same ability on the battlefield doesn't, and one that only the zone tells from it
    // does.
    let on = r#""zone":"Exile""#;
    let there = changed("Creature", text, on, r#""zone":"Battlefield""#);
    assert!(!rendered(&there).0.contains("exiled"));
    let plain = "{2}: Draw a card.";
    let moved = changed("Creature", plain, r#""zone":"Battlefield""#, on);
    assert!(rendered(&moved).0.contains("only if ~ is exiled"));
}

/// Whether the card still says its own words with its ability number `n` changed.
fn says_the_card(name: &str, n: usize, change: &dyn Fn(&mut AbilityKind)) -> bool {
    let mut def = (*card(name)).clone();
    let abilities = &mut def.faces[0].chars.abilities;
    let mut all: Vec<Ability> = abilities.iter().cloned().collect();
    let mut kind = all[n].kind.clone();
    change(&mut kind);
    all[n] = AbilityDef::new(kind, all[n].text.clone());
    *abilities = all.into_iter().collect();
    check_card(&def).pass
}

#[test]
fn a_solved_ability_that_doesnt_wait_isnt_worded_as_the_case_is() {
    cr!("720.3a", "720.3c");
    let says_the_card =
        |n, change: &dyn Fn(&mut AbilityKind)| says_the_card("Case of the Lost Witness", n, change);
    assert!(says_the_card(3, &|_| ()));
    // Each half of "Solved — You may look ... and you may play ..." only once it's solved.
    for half in [2, 3] {
        assert!(!says_the_card(half, &|k| {
            let AbilityKind::Static(s) = k else {
                panic!("a static ability");
            };
            assert!(s.condition.take().is_some());
        }));
    }
    // The permission has no other terms.
    for change in [
        |p: &mut PlayPermission| p.flash = true,
        |p: &mut PlayPermission| p.cost = Some(Cost::mana(ManaCost::parse("{1}").unwrap())),
        |p: &mut PlayPermission| p.terms.spend_any_type = true,
    ] {
        assert!(!says_the_card(3, &|k| {
            let AbilityKind::Static(s) = k else {
                panic!("a static ability");
            };
            let StaticEffect::PlayPermission(p) = &mut s.effect else {
                panic!("a permission");
            };
            change(p);
        }));
    }
    // "To solve" is at the beginning of your end step, if it isn't solved.
    let ending = |step, whose| {
        says_the_card(1, &|k| {
            let AbilityKind::Triggered(t) = k else {
                panic!("a triggered ability");
            };
            t.trigger = TriggerCond::BeginningOf { step, whose };
        })
    };
    assert!(ending(TriggerStep::End, PlayerRel::You));
    assert!(!ending(TriggerStep::End, PlayerRel::Opponent));
    assert!(!ending(TriggerStep::Upkeep, PlayerRel::You));
}

#[test]
fn cards_revealed_this_way_arent_the_cards_drawn_since() {
    cr!("608.2c");
    let lands = "You gain 1 life for each land card revealed this way.";
    only(
        "Artifact",
        &before(
            [
                "{T}: Each player reveals the top card of their library, then draws a card. ",
                "{T}: Draw a card, then target opponent reveals their hand. ",
                "{T}: Reveal the top card of your library. ",
            ],
            lands,
        ),
        &before(
            [
                "{T}: Target opponent reveals their hand, then draws a card. ",
                "{T}: Target opponent reveals their hand. Draw a card. ",
                "{T}: Reveal the top card of your library, then draw a card. ",
            ],
            lands,
        ),
    );
    // Alexander's X is about each player's top card, not what the last instruction before it
    // left as the cards revealed: the cards drawn.
    let of = |cards: Sel| {
        says_the_card("Alexander, Ship's Fool", 2, &|k| {
            let AbilityKind::Activated(a) = k else {
                panic!("an activated ability");
            };
            let Effect::Seq(v) = &mut a.body.effect else {
                panic!("several instructions");
            };
            let Some(Effect::DealDamage { amount, .. }) = v.last_mut() else {
                panic!("damage last");
            };
            let Value::Max(greatest, _) = amount else {
                panic!("X, at least 0");
            };
            let Value::Aggregate(AggOp::Max, Stat::ManaValue, s) = greatest.as_mut() else {
                panic!("the greatest mana value");
            };
            **s = Sel::Matching(Box::new(cards.clone()), Filter::Card);
        })
    };
    assert!(of(Sel::Var(mtg_engine::kw::parley::REVEALED)));
    let dug = Sel::Var(vars::DUG);
    assert!(!of(Sel::Union(vec![
        dug.clone(),
        Sel::Matching(
            Box::new(Sel::Var(vars::REVEALED)),
            Filter::not(Filter::In(Box::new(dug))),
        ),
        Sel::Var(mtg_engine::kw::reveal_from_hand::REVEALED),
    ])));
}
