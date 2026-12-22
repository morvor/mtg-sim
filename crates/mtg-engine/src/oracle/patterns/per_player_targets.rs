//! "For each opponent, gain control of up to one target creature that player controls
//! until end of turn." (Mass Mutiny), "For each player, exile up to one target non-Saga,
//! nonland permanent that player controls until ~ leaves the battlefield." (Battle at the
//! Helvault), "for each opponent, you may cast up to one target instant or sorcery card
//! from that player's graveyard without paying its mana cost" (Diluvian Primordial):
//! targets chosen for each player (`TargetSpec::per_player`, see
//! `src/per_player_targets.rs`).
//!
//! "That player" in the target phrase becomes an internal phrase the object phrase parser
//! reads as the player the target is chosen for (`PlayerRel::Iterated`); the rest of the
//! clause is parsed as usual and acts on every target chosen ("Untap those creatures").
//! Only when "that player" appears nowhere else: an effect that does something to or for
//! each player individually ("and that player gains life equal to its power") isn't
//! one effect on all the targets.

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::end;

const THAT_PLAYER: [(&str, &str); 5] = [
    ("that player controls", "the iterated player controls"),
    ("that opponent controls", "the iterated player controls"),
    // "for each opponent, choose up to one target creature they control with a rejection
    // counter on it" (Tolarian Contempt).
    (" they control", " the iterated player controls"),
    (
        "from that player's graveyard",
        "from the iterated player's graveyard",
    ),
    (
        "in that player's graveyard",
        "in the iterated player's graveyard",
    ),
];

fn for_each_player_targets(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    // "For any number of opponents, destroy target nonland permanent that player
    // controls." (Windgrace's Judgment): up to one target for each opponent.
    let mut up_to_one = false;
    let mut graveyard_with = false;
    let rewritten;
    let (players, rest) = if let Some(r) = l.strip_prefix("for any number of opponents, ") {
        up_to_one = true;
        (PlayerFilter::Opponent, r)
    } else if let Some(r) = l.strip_prefix("for each graveyard with ") {
        // "for each graveyard with an instant or sorcery card in it, exile target instant
        // or sorcery card from that graveyard" (Mysterious Stranger): a required target
        // for each player whose graveyard has such a card, and only for them (see below).
        let (what, r) = r.split_once(" in it, ")?;
        let what = what
            .strip_prefix("an ")
            .or_else(|| what.strip_prefix("a "))
            .unwrap_or(what);
        // The graveyards are described in the target's own words.
        if !r.contains(&format!("target {what} from that graveyard")) {
            return None;
        }
        graveyard_with = true;
        rewritten = r.replace("from that graveyard", "from that player's graveyard");
        (PlayerFilter::Any, rewritten.as_str())
    } else if let Some((who, r)) = l
        .strip_prefix("for each opponent who ")
        .and_then(|x| x.split_once(", "))
    {
        // "For each opponent who has three or more poison counters as you cast ~, ..."
        // (Geth's Summons): the opponents in that state as the targets are chosen.
        let who = who.strip_suffix(" as you cast ~").unwrap_or(who);
        let pf = match super::statics_conditions::player_predicate(who) {
            Some(pf) => pf,
            None => {
                // "has three or more poison counters"
                let x = who.strip_prefix("has ")?;
                let (cmp, n, kind) = super::statics_conditions::amount_cmp(x)?;
                let kind = kind.trim().strip_suffix(" counters")?;
                if kind.contains(' ') {
                    return None;
                }
                PlayerFilter::Counters(kind.into(), cmp, Box::new(n))
            }
        };
        (PlayerFilter::And(vec![PlayerFilter::Opponent, pf]), r)
    } else if let Some(r) = l.strip_prefix("for each opponent, ") {
        (PlayerFilter::Opponent, r)
    } else if let Some(r) = l.strip_prefix("for each player, ") {
        (PlayerFilter::Any, r)
    } else if let Some(r) = l.strip_prefix("for each other player, ") {
        (PlayerFilter::NotYou, r)
    } else {
        return None;
    };
    if !rest.contains("target ") {
        return None;
    }
    let mut s = rest.to_string();
    let mut replaced = false;
    for (from, to) in THAT_PLAYER {
        if s.contains(from) {
            s = s.replace(from, to);
            replaced = true;
        }
    }
    if !replaced
        || s.contains("that player")
        || s.contains("that opponent")
        || s.contains(" they ")
        || s.contains(" their ")
    {
        return None;
    }
    let before = b.targets.len();
    let e = parse_clause(&s, b)?;
    // One instance of the word "target", an object one described relative to the player.
    if b.targets.len() != before + 1 {
        return None;
    }
    let spec = &mut b.targets[before];
    let TargetKind::Object(f) = &spec.what else {
        return None;
    };
    if !mentions_iterated(f) || spec.together.is_some() || spec.related_to.is_some() {
        return None;
    }
    // "For each graveyard with an instant or sorcery card in it": the players with a card
    // in their graveyard that the target's object phrase describes, whether or not it can
    // be targeted (the condition read with the player as "that player").
    let players = if graveyard_with {
        PlayerFilter::History(Box::new(Condition::Exists(f.clone())))
    } else {
        players
    };
    spec.per_player = Some(players);
    if up_to_one {
        spec.min = Value::Const(0);
    }
    spec.text = spec.text.replace("the iterated player", "that player");
    // "Goad those creatures.": all the targets chosen for the players.
    let slot = Sel::Target(before as u8);
    // ("the chosen permanents" for "target artifact or creature that player controls",
    // Kitesail Larcenist: permanents of those types.)
    let permanent_types = [
        "artifact",
        "creature",
        "land",
        "enchantment",
        "planeswalker",
    ];
    for noun in ["creatures", "permanents", "artifacts", "cards"] {
        if spec.text.contains(&noun[..noun.len() - 1])
            || (noun == "permanents"
                && !spec.text.contains(" card")
                && permanent_types.iter().any(|t| spec.text.contains(t)))
        {
            b.named.push((format!("those {noun}"), slot.clone()));
            b.named.push((format!("the chosen {noun}"), slot.clone()));
        }
    }
    // "... unless its controller has you draw a card": each one's own controller decides.
    Some(super::unless_grammar::unless_for_each_target(
        e,
        before as u8,
    ))
}

/// Whether every object the filter matches is described relative to the player.
fn mentions_iterated(f: &Filter) -> bool {
    match f {
        Filter::ControlledBy(PlayerRel::Iterated) | Filter::OwnedBy(PlayerRel::Iterated) => true,
        Filter::And(v) => v.iter().any(mentions_iterated),
        Filter::Or(v) => !v.is_empty() && v.iter().all(mentions_iterated),
        _ => false,
    }
}

inventory::submit! { EffectPattern { name: "for each opponent/player, ... target ... that player controls", priority: 70, parse: for_each_player_targets } }
