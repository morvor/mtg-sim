//! Wordings of the Star Trek cards the other pattern files don't read:
//!
//! - "you control five or more differently named lands" (CR 201.2b), a condition;
//! - "draw a card for every five [things]": the instruction once for each complete group;
//! - "If you draw three or more cards this way, ...";
//! - "If that card is still on top of your library, ..." after the top card was revealed;
//! - "For each opponent, choose a land card that player owns exiled this way. You may play
//!   the chosen cards for as long as they remain exiled.";
//! - "You may sacrifice a [permanent]. If you do, return all other [cards] from your
//!   graveyard to the battlefield.": other than the card sacrificed;
//! - "Assimilate one of the creature cards revealed this way. Then each opponent puts the
//!   other cards they revealed this way on the bottom of their library in a random order.";
//! - "Exile the Borg assimilated with ~, then return it to the battlefield under its
//!   owner's control." (CR 607.2a, 701.72c).

use super::{ConditionPattern, EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::*;

/// "you control N or more differently named lands": permanents with that many different
/// names among them (CR 201.2b: a permanent without a name isn't counted).
fn differently_named(c: &str) -> Option<Condition> {
    let r = end(c).strip_prefix("you control ")?;
    let (n, r) = parse_number(r)?;
    let noun = r.trim_start().strip_prefix("or more differently named ")?;
    let (f, true, rest) = parse_object_phrase(noun)? else {
        return None;
    };
    if !end(rest).is_empty() || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    Some(Condition::Compare(
        Value::DistinctNames(f.you_control()),
        Cmp::Ge,
        n,
    ))
}

inventory::submit! { ConditionPattern { name: "you control N or more differently named [permanents]", priority: 100, parse: differently_named } }

/// "[instruction] for every five [things]" (Sarek, Federation Ambassador: with five to nine
/// creature types, one card; with ten to fourteen, two).
fn for_every(l: &str, b: &mut Builder) -> Option<Effect> {
    let (clause, r) = end(l).rsplit_once(" for every ")?;
    let (n, thing) = parse_number(r)?;
    let n = n.as_const().filter(|n| *n > 1)?;
    let targets = b.targets.len();
    let count = super::damage_removal_foreach::count_of(thing.trim_start(), b)?;
    let e = parse_clause(clause, b)?;
    let e = super::damage_removal_foreach::multiply(e, Value::Div(Box::new(count), n, false));
    if e.is_none() || b.targets.len() != targets {
        b.targets.truncate(targets);
        return None;
    }
    e
}

// (After the counter grammar's own "for every".)
inventory::submit! { EffectPattern { name: "[instruction] for every N [things]", priority: 410, parse: for_every } }

/// The last instruction of an effect.
fn last(e: &Effect) -> &Effect {
    match e {
        Effect::Seq(v) if !v.is_empty() => last(&v[v.len() - 1]),
        e => e,
    }
}

fn push(prev: &mut Effect, e: Effect) {
    *prev = Effect::seq(vec![std::mem::take(prev), e]);
}

/// "[instruction]" or "you may [instruction]", with no new target.
fn instruction(x: &str, b: &mut Builder) -> Option<Effect> {
    let targets = b.targets.len();
    let e = match x.strip_prefix("you may ") {
        Some(y) => Effect::May {
            who: PlayerRef::You,
            effect: Box::new(parse_clause(y, b)?),
        },
        None => parse_clause(x, b)?,
    };
    if b.targets.len() != targets {
        b.targets.truncate(targets);
        return None;
    }
    Some(e)
}

/// The other sentences of the paragraph the sentence `l` is in: those before the one just
/// before it (which a [`FollowupPattern`] gets as an effect), and those after it.
fn other_sentences(l: &str, b: &Builder) -> Option<(Vec<String>, Vec<String>)> {
    let l = end(l);
    let text = crate::oracle::normalize(&crate::oracle::raw_text(), b.ctx).to_lowercase();
    text.lines().find_map(|line| {
        let all: Vec<&str> = line.split(". ").map(end).collect();
        let i = all.iter().position(|s| *s == l)?;
        let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        Some((owned(&all[..i.saturating_sub(1)]), owned(&all[i + 1..])))
    })
}

/// "If you draw N or more cards this way, [instruction]." after your draw: the cards you
/// drew, also because a replacement effect replaced one of the draws, but not the draws
/// replaced with something else (`draw_rules::DRAWN_THIS_WAY`).
fn if_you_draw_or_more(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = end(l).strip_prefix("if you draw ") else {
        return false;
    };
    let Some((n, r)) = parse_number(r) else {
        return false;
    };
    let Some(x) = r.trim_start().strip_prefix("or more cards this way, ") else {
        return false;
    };
    if !matches!(
        last(prev),
        Effect::Draw {
            who: PlayerRef::You,
            ..
        }
    ) {
        return false;
    }
    // (Only the cards of the last instruction are counted.)
    let draws = |s: &String| {
        s.split(|c: char| !c.is_alphanumeric())
            .any(|w| matches!(w, "draw" | "draws"))
    };
    if other_sentences(l, b).is_some_and(|(before, _)| before.iter().any(draws)) {
        return false;
    }
    let Some(e) = instruction(x, b) else {
        return false;
    };
    let drawn = Value::CountSel(Box::new(Sel::Matching(
        Box::new(Sel::Var(crate::draw_rules::DRAWN_THIS_WAY)),
        Filter::OwnedBy(PlayerRel::You),
    )));
    push(
        prev,
        Effect::If {
            cond: Condition::Compare(drawn, Cmp::Ge, n),
            then: Box::new(e),
            otherwise: Box::new(Effect::Noop),
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "if you draw N or more cards this way, [instruction]", priority: 140, apply: if_you_draw_or_more } }

/// Whether the one instruction so far that looked at cards of a library revealed (or looked
/// at) just the top card of yours.
fn revealed_your_top_card(e: &Effect) -> bool {
    fn top_card(e: &Effect) -> bool {
        match e {
            Effect::Seq(v) => v.iter().any(top_card),
            Effect::Dig {
                who: PlayerRef::You,
                n: Value::Const(1),
                ..
            } => true,
            _ => false,
        }
    }
    let all = format!("{e:?}");
    // (Whether a shuffled library still has it on top isn't known.)
    let others = [
        "Mill {",
        "RevealUntil {",
        "Until {",
        "TopOfLibrary(",
        "Shuffle",
        "shuffles: true",
    ];
    top_card(e) && all.matches("Dig {").count() == 1 && !others.iter().any(|x| all.contains(x))
}

/// "If that card is still on top of your library, [instruction]." (Commander Spock) after
/// "reveal the top card of your library", perhaps with other sentences between
/// (`referents_values_4::lookback`): that card is the top card now. A card that left
/// the library is a new object (CR 400.7), and an empty library had no card to reveal.
pub(crate) fn if_still_on_top(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(x) = end(l).strip_prefix("if that card is still on top of your library, ") else {
        return false;
    };
    if !revealed_your_top_card(prev) {
        return false;
    }
    let Some(e) = instruction(x, b) else {
        return false;
    };
    let still = Sel::Matching(
        Box::new(Sel::TopOfLibrary(PlayerRef::You, Value::c(1))),
        Filter::In(Box::new(Sel::Var(vars::DUG))),
    );
    push(
        prev,
        Effect::If {
            cond: Condition::Compare(Value::CountSel(Box::new(still)), Cmp::Ge, Value::c(1)),
            then: Box::new(e),
            otherwise: Box::new(Effect::Noop),
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "if that card is still on top of your library, [instruction]", priority: 60, apply: if_still_on_top } }

/// The cards chosen for each opponent.
pub(crate) const CHOSEN_CARDS: Var = vars::USER + 60202;

/// Whether an instruction exiles cards from the tops of libraries, face up.
fn exiles_tops(e: &Effect) -> bool {
    match e {
        Effect::Exile {
            what: Sel::TopOfLibrary(..),
            face_down: false,
            ..
        } => true,
        Effect::ForEachPlayer { effect, .. } | Effect::AsPlayer { effect, .. } => {
            exiles_tops(effect)
        }
        _ => false,
    }
}

/// "For each opponent, choose a land card that player owns exiled this way." (Ensign Pavel
/// Chekov) after an instruction exiling cards from the tops of libraries, and before "You may
/// play the chosen cards ..." ([`play_the_chosen`]): you choose one of the cards each of them
/// owns, as the ability resolves (CR 608.2d).
fn choose_for_each_opponent(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(what) = end(l)
        .strip_prefix("for each opponent, choose ")
        .and_then(|r| r.strip_suffix(" that player owns exiled this way"))
        .and_then(|r| r.strip_prefix("a ").or_else(|| r.strip_prefix("an ")))
    else {
        return false;
    };
    let Some((f, false, rest)) = parse_object_phrase(what) else {
        return false;
    };
    if !end(rest).is_empty() || !what.ends_with(" card") || !exiles_tops(last(prev)) {
        return false;
    }
    // (Any other sentence about these cards would be read about all the exiled ones.)
    let play = |s: &String| {
        [
            "you may play the chosen cards ",
            "you may cast the chosen cards ",
        ]
        .iter()
        .any(|p| s.starts_with(p))
    };
    if !other_sentences(l, b).is_some_and(|(_, after)| after.len() == 1 && play(&after[0])) {
        return false;
    }
    let choose = Effect::Store {
        var: CHOSEN_CARDS,
        sel: Sel::Union(vec![
            Sel::Var(CHOSEN_CARDS),
            Sel::Choose {
                chooser: PlayerRef::You,
                filter: Filter::and(vec![
                    f,
                    // (The cards of all the players the instruction exiled.)
                    Filter::In(Box::new(Sel::Var(vars::IT))),
                    Filter::InZone(ZoneKind::Exile),
                    Filter::OwnedBy(PlayerRel::Iterated),
                ]),
                count: Value::c(1),
                up_to: false,
                store: None,
            },
        ]),
    };
    push(
        prev,
        Effect::Seq(vec![
            Effect::Store {
                var: CHOSEN_CARDS,
                sel: Sel::Union(vec![]),
            },
            Effect::ForEachPlayer {
                who: PlayerRef::EachOpponent,
                effect: Box::new(choose),
            },
        ]),
    );
    true
}

inventory::submit! { FollowupPattern { name: "for each opponent, choose a [card] that player owns exiled this way", priority: 60, apply: choose_for_each_opponent } }

/// "You may play the chosen cards for as long as they remain exiled." after
/// [`choose_for_each_opponent`].
fn play_the_chosen(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let chose = matches!(last(prev), Effect::ForEachPlayer { effect, .. }
        if matches!(&**effect, Effect::Store { var: CHOSEN_CARDS, .. }));
    if !chose || !l.contains(" the chosen cards") {
        return false;
    }
    let reworded = end(l).replacen(" the chosen cards", " those cards", 1);
    let Some(p) = super::permission_grammar::parse(&reworded).filter(|p| p.duration.is_some())
    else {
        return false;
    };
    let Some(e) = super::permission_grammar::to_effect(&p, Some(ZoneKind::Exile), b.ctx) else {
        return false;
    };
    push(
        prev,
        Effect::Seq(vec![
            Effect::Store {
                var: vars::IT,
                sel: Sel::Var(CHOSEN_CARDS),
            },
            e,
        ]),
    );
    true
}

inventory::submit! { FollowupPattern { name: "you may play the chosen cards for as long as they remain exiled", priority: 60, apply: play_the_chosen } }

/// "Klingon and Warrior creature cards": cards of either kind (each card is one or the other,
/// or both).
fn kinds_of_cards(s: &str) -> Option<Filter> {
    let one = |s: &str| match parse_object_phrase(s)? {
        (f, true, rest) if end(rest).is_empty() => Some(f),
        _ => None,
    };
    match s.split_once(" and ") {
        Some((a, b)) => {
            // "[kind] and [kind] creature cards": the last words describe both.
            let (kind, noun) = b.split_once(' ')?;
            if a.contains([' ', ',']) || !noun.ends_with("cards") {
                return None;
            }
            Some(Filter::Or(vec![
                one(&format!("{a} {noun}"))?,
                one(&format!("{kind} {noun}"))?,
            ]))
        }
        None => one(s),
    }
}

/// "If you do, return all other Klingon and Warrior creature cards from your graveyard to the
/// battlefield." (The Promise of Kahless) after "you may sacrifice a [permanent]": all but
/// the card that was just put into the graveyard.
fn return_all_other(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Some(r) = end(l).strip_prefix("if you do, return all other ") else {
        return false;
    };
    let (kinds, tapped) = match (
        r.strip_suffix(" from your graveyard to the battlefield"),
        r.strip_suffix(" from your graveyard to the battlefield tapped"),
    ) {
        (Some(k), _) => (k, false),
        (_, Some(k)) => (k, true),
        _ => return false,
    };
    let sacrificed_one = matches!(last(prev), Effect::May { who: PlayerRef::You, effect }
        if matches!(&**effect, Effect::Sacrifice { who: PlayerRef::You, count: Value::Const(1), .. }));
    if !sacrificed_one || !kinds.ends_with(" cards") {
        return false;
    }
    let Some(f) = kinds_of_cards(kinds) else {
        return false;
    };
    let mut to = Destination::battlefield();
    to.controller = Some(PlayerRef::You);
    to.tapped = tapped;
    push(
        prev,
        Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(Effect::Move {
                what: Sel::All(Filter::and(vec![
                    f,
                    // The card it became in the graveyard ("it", CR 400.7).
                    Filter::not(Filter::In(Box::new(Sel::Var(vars::IT)))),
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::You),
                ])),
                to,
            }),
            otherwise: Box::new(Effect::Noop),
        },
    );
    true
}

inventory::submit! { FollowupPattern { name: "you may sacrifice a [permanent]. if you do, return all other [cards] from your graveyard", priority: 60, apply: return_all_other } }

/// "Assimilate one of the creature cards revealed this way." (Gift of Perfection) after
/// "Each opponent reveals cards from the top of their library until they reveal a creature
/// card": you choose among the cards all of them revealed.
fn assimilate_one_revealed(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Some(what) = end(l)
        .strip_prefix("assimilate one of the ")
        .and_then(|r| r.strip_suffix(" revealed this way"))
    else {
        return false;
    };
    let Some((f, true, rest)) = parse_object_phrase(what) else {
        return false;
    };
    if !end(rest).is_empty() || !what.ends_with(" cards") {
        return false;
    }
    // Each player's reveal, collected over all of them.
    let Effect::ForEachPlayer { who, effect } = &*prev else {
        return false;
    };
    let Effect::AsPlayer {
        who: PlayerRef::Iterated,
        effect,
    } = &**effect
    else {
        return false;
    };
    let Effect::RevealUntil {
        who: PlayerRef::You,
        filter,
        found_to,
        rest_to,
    } = &**effect
    else {
        return false;
    };
    // (The filter is judged for the ability's controller then: only a plain one.)
    let plain = !format!("{filter:?}").contains("You");
    if !plain || !crate::dig_steps::in_place(found_to) || !crate::dig_steps::in_place(rest_to) {
        return false;
    }
    let reveal = Effect::RevealUntil {
        who: who.clone(),
        filter: filter.clone(),
        found_to: found_to.clone(),
        rest_to: rest_to.clone(),
    };
    *prev = Effect::Seq(vec![
        reveal,
        Effect::KeywordAction {
            action: KeywordAction::Assimilate,
            who: PlayerRef::You,
            what: Sel::Choose {
                chooser: PlayerRef::You,
                filter: Filter::and(vec![
                    f,
                    Filter::In(Box::new(Sel::Var(vars::DUG))),
                    Filter::InZone(ZoneKind::Library),
                ]),
                count: Value::c(1),
                up_to: false,
                store: None,
            },
            n: Value::c(1),
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "assimilate one of the [cards] revealed this way", priority: 60, apply: assimilate_one_revealed } }

/// "Then each opponent puts the other cards they revealed this way on the bottom of their
/// library in a random order." after [`assimilate_one_revealed`]: all of them still there,
/// each into its owner's library. One that couldn't be assimilated is among them (register
/// `chosen-card-that-cant-enter-as-what-it-would-be`).
fn others_to_the_bottom(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let l = end(l);
    if l.strip_prefix("then ").unwrap_or(l)
        != "each opponent puts the other cards they revealed this way on the bottom of their library in a random order"
    {
        return false;
    }
    let Effect::Seq(v) = &*prev else {
        return false;
    };
    if !matches!(
        v.as_slice(),
        [
            Effect::RevealUntil {
                who: PlayerRef::EachOpponent,
                ..
            },
            Effect::KeywordAction {
                action: KeywordAction::Assimilate,
                what: Sel::Choose { .. },
                ..
            }
        ]
    ) {
        return false;
    }
    let mut to = Destination::library_top();
    to.position = LibraryPosition::BottomRandom;
    push(
        prev,
        Effect::DigStep(Box::new(DigStep::Rest {
            from: Sel::Var(vars::DUG),
            to,
        })),
    );
    true
}

inventory::submit! { FollowupPattern { name: "each opponent puts the other cards they revealed this way on the bottom of their library", priority: 60, apply: others_to_the_bottom } }

/// "Exile the Borg assimilated with ~, then return it to the battlefield under its owner's
/// control." (The Best of Both Worlds): each permanent an ability of ~ assimilated (CR
/// 607.2a, 701.72c), whatever it is now and whoever controls it.
fn exile_assimilated(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("exile the borg assimilated with ")?;
    if !matches!(
        r,
        "~, then return it to the battlefield under its owner's control"
            | "~, then return them to the battlefield under their owners' control"
    ) || b.ctx.is_spell()
    {
        return None;
    }
    let mut to = Destination::battlefield();
    to.controller = Some(PlayerRef::OwnerOf(Box::new(Sel::Var(vars::IT))));
    Some(Effect::Seq(vec![
        Effect::Exile {
            what: Sel::All(Filter::and(vec![
                Filter::In(Box::new(Sel::Linked)),
                Filter::InZone(ZoneKind::Battlefield),
            ])),
            face_down: false,
            link: false,
        },
        Effect::Move {
            what: Sel::Var(vars::IT),
            to,
        },
    ]))
}

inventory::submit! { EffectPattern { name: "exile the borg assimilated with ~, then return it", priority: 60, parse: exile_assimilated } }

#[cfg(test)]
mod tests {
    use crate::card::Layout;
    use crate::oracle::{compile, CompileContext};
    use crate::types::TypeLine;

    fn compiles(ty: &str, text: &str) -> bool {
        let tl = TypeLine::parse(ty);
        let ctx = CompileContext {
            card_name: "Test Card",
            full_name: "Test Card",
            type_line: &tl,
            layout: Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        };
        compile(text, &ctx).unsupported.is_empty()
    }

    #[test]
    fn wordings_read_and_refused() {
        for (ty, text, ok) in [
            ("Creature", "{1}: Draw a card. Activate only if you control four or more differently named artifacts.", true),
            ("Creature", "{1}: Draw a card. Activate only if you control four or more differently named blorps.", false),
            ("Sorcery", "You gain 2 life for every three lands you control.", true),
            ("Sorcery", "You gain 2 life for every three blorps you control.", false),
            ("Sorcery", "Draw X cards, where X is the number of creatures you control. If you draw one or more cards this way, discard two cards.", true),
            // Nothing was drawn by the instruction before.
            ("Sorcery", "You gain 3 life. If you draw one or more cards this way, discard two cards.", false),
            // Cards of two instructions.
            ("Sorcery", "Draw a card. Draw a card. If you draw two or more cards this way, discard two cards.", false),
            ("Sorcery", "Reveal the top card of your library. If that card is still on top of your library, draw a card.", true),
            ("Sorcery", "Reveal the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If that card is still on top of your library, draw a card.", true),
            ("Sorcery", "Reveal the top two cards of your library. You gain 3 life. If that card is still on top of your library, draw a card.", false),
            ("Sorcery", "You gain 3 life. If that card is still on top of your library, draw a card.", false),
            // Not known after a shuffle.
            ("Sorcery", "Reveal the top card of your library. Shuffle. If that card is still on top of your library, draw a card.", false),
            ("Sorcery", "Reveal the top card of your library. You may shuffle. If that card is still on top of your library, draw a card.", false),
            ("Sorcery", "Each opponent exiles the top three cards of their library. For each opponent, choose a creature card that player owns exiled this way. You may play the chosen cards for as long as they remain exiled.", true),
            ("Sorcery", "You gain 3 life. For each opponent, choose a creature card that player owns exiled this way.", false),
            ("Sorcery", "Each opponent exiles the top three cards of their library. For each opponent, choose a creature card that player owns exiled this way. Draw a card. You may play the chosen cards for as long as they remain exiled.", false),
            // Counters for what it is, but not a number about itself.
            ("Creature", "{T}: You may put a creature card from your hand onto the battlefield. It enters with X additional +1/+1 counters on it if it's an Elf, where X is the number of lands you control.", true),
            ("Creature", "{T}: You may put a creature card from your hand onto the battlefield. It enters with X additional +1/+1 counters on it if it's an Elf, where X is its power.", false),
            ("Creature", "{T}: You may put a creature card from your hand onto the battlefield. It enters with X additional +1/+1 counters on it if it's an Elf, where X is that card's mana value.", false),
            ("Creature", "Each creature you control enters with an additional +1/+1 counter on it for each creature type among creatures you already control.", true),
            // Other than each of them.
            ("Creature", "Each creature you control enters with an additional +1/+1 counter on it for each creature type among other creatures you already control.", false),
            ("Creature", "Each creature you control enters with an additional +1/+1 counter on it for each other creature you already control.", false),
            ("Sorcery", "You may sacrifice a creature. If you do, return all other creature cards from your graveyard to the battlefield tapped.", true),
            ("Sorcery", "You may sacrifice a creature. If you do, return all other Elf and Goblin creature cards from your graveyard to the battlefield.", true),
            ("Sorcery", "Each opponent reveals cards from the top of their library until they reveal an artifact card. Assimilate one of the artifact cards revealed this way. Then each opponent puts the other cards they revealed this way on the bottom of their library in a random order.", true),
            ("Sorcery", "Assimilate one of the creature cards revealed this way.", false),
            ("Creature", "When ~ enters, exile target creature.\nWhen ~ dies, assimilate a creature card exiled with ~.", true),
            // "It" is the target.
            ("Creature", "Whenever ~ attacks, tap target creature. Assimilate a creature card exiled with it.", false),
            ("Artifact", "{T}: Exile the Borg assimilated with ~, then return it to the battlefield under its owner's control.", true),
            // Mana of the chosen color.
            ("Land", "{T}: Choose a color. Add an amount of mana of that color equal to the number of artifacts you control.", true),
            ("Land", "{T}: Choose a color. Add an amount of mana of that color equal to the number of permanents you control of that color.", false),
            ("Land", "{T}: Choose a color. Add an amount of mana of that color equal to the number of blorps you control.", false),
            // Base power and toughness with no duration.
            ("Creature", "{3}: ~'s base power and toughness become 7/9.", true),
            // Granted beam me up.
            ("Creature", "During your main phase, each card in your graveyard has beam me up. The beam me up cost is equal to that spell's mana cost.", true),
        ] {
            assert_eq!(compiles(ty, text), ok, "{text}");
        }
    }
}
