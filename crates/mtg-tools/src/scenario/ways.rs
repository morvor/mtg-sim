//! The answers to try for a question of this engine's that a scenario says nothing of (its own
//! program doesn't ask it), or answers in a way that only that program can read: by a place in
//! a list of its own, or in no words at all. The rules leave each of these choices to the
//! player; a question whose answer the rules or the card give isn't here, so that a scenario
//! can't pass by the engine asking it.

use super::exact_ask::{pays_with, retargets};
use super::run::Loose;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::types::Entity;

/// The orders of `n` things to try: this one first if there is one, then as they're listed and
/// the other way round, and up to three things every other one.
fn orders(n: usize, first: Option<&[usize]>) -> Vec<Answer> {
    let mut v: Vec<Vec<usize>> = Vec::new();
    v.extend(first.map(<[usize]>::to_vec));
    v.push((0..n).collect());
    v.push((0..n).rev().collect());
    if n == 3 {
        v.extend([[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1]].map(|o| o.to_vec()));
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    for o in v {
        if !out.contains(&o) {
            out.push(o);
        }
    }
    out.into_iter().map(Answer::Indices).collect()
}

fn indices(n: usize) -> impl Iterator<Item = Answer> {
    (0..n).map(Answer::Index)
}

/// Whether a question is for the order of triggered abilities.
pub fn of_triggers(d: &Decision) -> bool {
    matches!(d, Decision::Order { prompt, .. } if prompt.contains("triggered abilities"))
}

/// What a question for the order of things begins with that is asked one thing at a time.
const ONE_AT_A_TIME: [&str; 4] = [
    "Choose the one to consider next",
    "Choose which connives next",
    "Choose which explores next",
    "Choose the next target",
];

/// The things to put in order, if a question asks which of them is next.
fn next_among(d: &Decision) -> Option<&[Entity]> {
    match d {
        Decision::ChooseEntities {
            prompt,
            candidates,
            min: 1,
            max: 1,
            ..
        } if ONE_AT_A_TIME.contains(&prompt.as_str()) => Some(candidates),
        _ => None,
    }
}

/// Which of several replacement effects comes first, asked in words of its own.
const REPLACES: &str = "Choose which effect replaces the draws";

/// Which of the effects that may change the result of a die is offered next.
const MODIFIES: &str = "Choose a die roll modifier to consider";

/// The answers to a question of which a scenario says nothing, the engine's default first, and
/// what kind of question it is.
pub fn silent(d: &Decision) -> Option<(Loose, Vec<Answer>)> {
    let alike = |v: &[String]| v.iter().all(|x| *x == v[0]);
    if let Decision::ChooseOption {
        prompt, options, ..
    } = d
    {
        if prompt == MODIFIES {
            return Some((Loose::Order, indices(options.len()).collect()));
        }
    }
    if let Some(all) = next_among(d) {
        let one = |e: &Entity| Answer::Entities(vec![*e]);
        return Some((Loose::Order, all.iter().map(one).collect()));
    }
    Some(match d {
        Decision::Order { items, .. } => {
            let kind = match of_triggers(d) && !alike(items) {
                true => Loose::Triggers,
                false => Loose::Order,
            };
            (kind, orders(items.len(), None))
        }
        Decision::ChooseReplacement { options } => {
            (Loose::Effects, indices(options.len()).collect())
        }
        Decision::ChooseCastingMethod { options, .. } => {
            let all = std::iter::once(Answer::Default).chain(indices(options.len()));
            (Loose::Payment, all.collect())
        }
        // (Which of several that read the same it was, only what follows tells.)
        Decision::ChooseOption { options, .. } if alike(options) => {
            (Loose::Alike, indices(options.len()).collect())
        }
        Decision::ChooseOption {
            prompt, options, ..
        } => {
            let is = |all: &[&str]| all.iter().any(|p| prompt.contains(p));
            let pays = [
                "How will you pay",
                "Choose an additional cost to pay",
                "Pay the activation cost or an alternative cost",
            ];
            let other = [
                "permission you're using",
                "Tap or untap ",
                "Choose what to cast",
                REPLACES,
                "Choose which spell to cast",
                "Choose the permanent the ability triggers for",
                // (Where all there are come off, one by one.)
                "Choose a kind of counter to remove",
            ];
            let kind = match (is(&pays), is(&other)) {
                (true, _) => Loose::Payment,
                (_, true) => Loose::Question,
                _ => return None,
            };
            let all = std::iter::once(Answer::Default).chain(indices(options.len()));
            (kind, all.collect())
        }
        // (The number of those paid says it for all of them.)
        Decision::OptionalCost { name, .. } if name.contains('#') && !name.ends_with("#1") => {
            (Loose::Payment, vec![Answer::Bool(false)])
        }
        // (Whether it's paid is seen from what pays the rest.)
        Decision::OptionalCost {
            name,
            repeatable: false,
            ..
        } if name.starts_with("pay ") && name.contains(" life (") => (
            Loose::Payment,
            vec![Answer::Bool(false), Answer::Bool(true)],
        ),
        Decision::ChooseEntities {
            prompt, candidates, ..
        } if prompt.contains("permission you're using") => {
            let one = |e| Answer::Entities(vec![e]);
            (
                Loose::Question,
                candidates.iter().copied().map(one).collect(),
            )
        }
        // (A copy keeps its targets.)
        Decision::YesNo { prompt, .. } if retargets(prompt) => {
            (Loose::Question, vec![Answer::Bool(false)])
        }
        Decision::YesNo { prompt, .. } if prompt.starts_with("Cast it face down as a ") => (
            Loose::Question,
            vec![Answer::Default, Answer::Bool(true), Answer::Bool(false)],
        ),
        // (Paying with creatures and cards is said among the sources of mana, but for the only
        // ones there are.)
        Decision::ChooseEntities {
            prompt,
            candidates,
            min: 0,
            max,
            ..
        } if pays_with(prompt) => {
            let mut v = vec![Answer::Entities(vec![])];
            if candidates.len() > 1 && candidates.len() <= *max as usize {
                v.push(Answer::Entities(candidates.clone()));
            }
            let each = candidates.iter().take(6);
            v.extend(each.map(|e| Answer::Entities(vec![*e])));
            (Loose::Payment, v)
        }
        _ => return None,
    })
}

/// Every answer to a question with few.
fn every(d: &Decision) -> Option<Vec<Answer>> {
    let v: Vec<Answer> = match d {
        Decision::ChooseOption { options, .. } | Decision::ChooseReplacement { options } => {
            indices(options.len()).collect()
        }
        Decision::ChooseCastingMethod { options, .. } => indices(options.len()).collect(),
        Decision::YesNo { .. }
        | Decision::OptionalCost {
            repeatable: false, ..
        } => vec![Answer::Bool(true), Answer::Bool(false)],
        Decision::ChooseModes {
            available,
            min: 0 | 1,
            max: 1,
            ..
        } => {
            let one = |i: &usize| Answer::Indices(vec![*i]);
            available.iter().map(one).collect()
        }
        Decision::ChooseEntities {
            candidates,
            min: 1,
            max: 1,
            ..
        } => {
            let one = |e| Answer::Entities(vec![e]);
            candidates.iter().copied().map(one).collect()
        }
        _ => return None,
    };
    (v.len() <= 8).then_some(v)
}

/// What a question is about, in a word.
fn about(d: &Decision) -> &'static str {
    let prompt: &str = match d {
        Decision::ChooseReplacement { .. } => return "replacement",
        Decision::ChooseCastingMethod { .. } | Decision::OptionalCost { .. } => return "cost",
        Decision::Order { .. } => match of_triggers(d) {
            true => return "triggers",
            false => return "order",
        },
        Decision::ChooseOption { prompt, .. }
            if [REPLACES, "Which one exiles it?"].contains(&prompt.as_str()) =>
        {
            return "replacement"
        }
        Decision::ChooseOption { prompt, .. }
        | Decision::YesNo { prompt, .. }
        | Decision::ChooseEntities { prompt, .. } => prompt,
        _ => "",
    };
    let p = prompt.to_lowercase();
    let has = |all: &[&str]| all.iter().any(|w| p.contains(w));
    // (What the choice is made by comes before what the things to choose from say.)
    match () {
        _ if has(&["how will you pay"]) => "symbol",
        _ if p == "learn" => "learn",
        _ if has(&["next room"]) => "room",
        _ if has(&["choose a dungeon"]) => "dungeon",
        _ if has(&["sector"]) => "sector",
        _ if has(&["time travel"]) => "time travel",
        _ if has(&["into a pile"]) => "pile",
        _ if has(&["cost reductions"]) => "reduction",
        _ if has(&[
            "one result",
            "the result",
            "flip to keep",
            "reroll",
            "roll a die",
        ]) =>
        {
            "die"
        }
        _ if has(&["permission you're using"]) => "permission",
        _ if has(&["cost to pay", "how to cast", "alternative cost"]) => "cost",
        // (What pays a cost.)
        _ if has(&["(cost)", "(emerge)", "(harmonize)"]) => "payment",
        _ if has(&["if you don't, "]) => "cost",
        _ if has(&["mana type", "mana ability"]) => "mana",
        _ if has(&["counter to remove", "kind of counter", "remove a counter"]) => "counter",
        _ if has(&["which tokens"]) => "token",
        _ if has(&["outside the game"]) => "outside",
        _ if has(&["tap or untap "]) => "tap",
        _ => "clause",
    }
}

/// Whether a question of the scenario's program may be this one of ours.
fn may_be(theirs: &str, d: &Decision) -> bool {
    // (The cards of one permanent, each going its way: not what moves together.)
    if theirs == "OrderComponentCards" {
        return matches!(d, Decision::Order { prompt, .. } if prompt.contains("merged permanent"));
    }
    if theirs == "ChooseDieResult" && !matches!(d, Decision::ChooseOption { .. }) {
        return false;
    }
    let of: &[&str] = match theirs {
        "ChooseReplacement" => &["replacement"],
        "ChooseCost" => &["cost", "clause", "payment"],
        "ChooseReducedCost" => &["reduction"],
        "ChooseClause" => &["clause", "token", "cost", "counter", "outside"],
        "ChooseEntryOption" => &["clause"],
        "ChooseTokenKind" => &["token", "clause"],
        "ChooseLearn" => &["learn"],
        "ChooseRoom" => &["room"],
        "ChooseDungeon" => &["dungeon"],
        "ChooseHeldPermission" => &["permission", "cost"],
        "ChooseManaYield" => &["mana", "clause"],
        "ChooseDieResult"
        | "ChooseRollModifier"
        | "RerollDice"
        | "AdjustDieRoll"
        | "ChooseStoredRerolls" => &["die"],
        "ChooseTimeTravel" => &["time travel"],
        "DividePiles" => &["pile"],
        "ChooseMixedCounterRemoval" | "ChoosePlayerCounterRemoval" | "ChooseMovedCounters" => {
            &["counter", "clause"]
        }
        "ChooseFromOutsideTheGame" => &["outside"],
        "OrderTriggers" => &["triggers"],
        // (Not `OrderEntries`: in which order effects apply to what enters together, CR 616.1,
        // is no question here.)
        "OrderForEach"
        | "OrderTimestamps"
        | "OrderManaActivations"
        | "ArrangeLibraryArrivals"
        | "ArrangeLibraryCards"
        | "ArrangeGraveyardCards" => &["order"],
        _ => return false,
    };
    of.contains(&about(d))
}

/// The answer to a question which of several things is next that a scenario gives by their
/// places all at once, and the places of the others among those that are left.
pub fn next(theirs: &str, places: &[usize], d: &Decision) -> Option<(Vec<Answer>, Vec<usize>)> {
    let all = next_among(d)?;
    let mut sorted = places.to_vec();
    sorted.sort_unstable();
    if theirs != "OrderForEach" || !sorted.into_iter().eq(0..all.len()) {
        return None;
    }
    let (first, rest) = places.split_first()?;
    let mut v: Vec<Answer> = all.iter().map(|e| Answer::Entities(vec![*e])).collect();
    let said = v.remove(*first);
    v.insert(0, said);
    let rest = rest.iter().map(|i| i - usize::from(i > first)).collect();
    Some((v, rest))
}

/// The answers to a question that a scenario gives by places in a list of its own program's,
/// for its question of that name: the same places in our list first, then every other.
/// `None`: that isn't an answer to this question.
pub fn listed(theirs: &str, places: &[usize], d: &Decision) -> Option<Vec<Answer>> {
    if !may_be(theirs, d) {
        return None;
    }
    if let Decision::Order { prompt, items } = d {
        let n = items.len();
        let mut all = places.to_vec();
        all.sort_unstable();
        if !all.into_iter().eq(0..n) {
            return None;
        }
        // (Theirs goes from the end of the library inwards, and down the graveyard from its top,
        // the cards offered too. Ours is mostly the order they're put there in.)
        let put = prompt.contains("in the order they");
        let under = prompt.contains("bottom") && prompt.contains("top first");
        let back = places.iter().rev();
        let first: Vec<usize> = match theirs {
            "ArrangeLibraryArrivals" if put || under => back.copied().collect(),
            "ArrangeGraveyardCards" if put => back.map(|i| n - 1 - i).collect(),
            _ => places.to_vec(),
        };
        return Some(orders(n, Some(&first)));
    }
    let [i] = places else { return None };
    let mut v = every(d)?;
    // (Theirs counts what comes before a choice, too: "Draw a card, then choose one".)
    if theirs == "ChooseClause" {
        let mut first: Vec<Answer> = v.drain(..v.len().min(i + 1)).collect();
        first.reverse();
        first.extend(v);
        return Some(first);
    }
    if *i < v.len() {
        let said = v.remove(*i);
        v.insert(0, said);
    }
    Some(v)
}

/// Where a choice of a clause is within our options, if the last of these is a choice itself ("It
/// gains your choice of flying or trample"): which option, and which of its own.
pub fn within(theirs: &str, places: &[usize], d: &Decision) -> Option<(usize, usize)> {
    let Decision::ChooseOption {
        prompt, options, ..
    } = d
    else {
        return None;
    };
    let ([n], "ChooseClause") = (places, theirs) else {
        return None;
    };
    let last = options.len().checked_sub(1)?;
    let choice = |s: &str| s.contains("your choice of ");
    let listed = prompt.rsplit_once('•').is_some_and(|(_, s)| choice(s));
    let nested = choice(&options[last]) || listed;
    (nested && *n >= last).then(|| (last, n - last))
}

/// Whether a question of theirs is about how something is paid.
pub fn pays(theirs: &str) -> bool {
    let all = [
        "ChooseManaToSpend",
        "PayLifeForMana",
        "ChooseReducedCost",
        "ChooseManaSpentOnX",
    ];
    all.contains(&theirs)
}

/// The orders in which several may have been asked how much of something each gets.
pub fn turns(n: usize) -> Vec<Vec<usize>> {
    let all = orders(n, None).into_iter();
    all.filter_map(|a| match a {
        Answer::Indices(v) => Some(v),
        _ => None,
    })
    .collect()
}

/// The answers to a question that a scenario may answer in a way nothing here reads.
pub fn unread(theirs: &str, d: &Decision) -> Option<Vec<Answer>> {
    every(d).filter(|_| may_be(theirs, d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_engine::types::ObjectId;

    fn option(prompt: &str, options: &[&str]) -> Decision {
        Decision::ChooseOption {
            source: None,
            prompt: prompt.into(),
            options: options.iter().map(|o| o.to_string()).collect(),
        }
    }

    fn order(prompt: &str, items: &[&str]) -> Decision {
        Decision::Order {
            prompt: prompt.into(),
            items: items.iter().map(|o| o.to_string()).collect(),
        }
    }

    #[test]
    fn what_the_rules_leave_open_is_tried() {
        let triggers = "Order triggered abilities (first = bottom of stack)";
        let (kind, all) = silent(&order(triggers, &["A: draw", "B: gain"])).unwrap();
        assert_eq!((kind, all.len()), (Loose::Triggers, 2));
        let (kind, _) = silent(&order(triggers, &["A: draw", "A: draw"])).unwrap();
        assert_eq!(kind, Loose::Order);
        let (_, all) = silent(&order("Order the cards", &["A", "B", "C"])).unwrap();
        assert_eq!(all.len(), 6);
    }

    #[test]
    fn what_a_card_says_is_not_tried() {
        // A free choice of X or between two things is one a scenario has to answer.
        let x = Decision::ChooseX {
            source: ObjectId(1),
            min: 0,
            max: 5,
        };
        assert!(silent(&x).is_none());
        assert!(silent(&option("Choose one", &["draw", "discard"])).is_none());
    }

    #[test]
    fn a_place_is_the_same_place_here_first() {
        let d = option("As this resolves, choose one", &["draw", "discard", "scry"]);
        let v = listed("ChooseClause", &[1], &d).unwrap();
        assert_eq!(v.len(), 3);
        assert_eq!(v[0], Answer::Index(1));
        // Not of a question about something else.
        assert!(listed("ChooseRoom", &[1], &d).is_none());
        assert!(listed("ChooseReplacement", &[1], &d).is_none());
        let d = option(
            "How will you pay {W/U}?",
            &["{W/U}: either way", "{W}", "{U}"],
        );
        assert!(listed("ChooseClause", &[1], &d).is_none());
    }

    #[test]
    fn an_order_is_asked_for_one_at_a_time() {
        let next_of = |n: u32| Decision::ChooseEntities {
            source: None,
            prompt: "Choose which connives next".into(),
            candidates: (0..n).map(|i| Entity::Object(ObjectId(i))).collect(),
            min: 1,
            max: 1,
        };
        let (v, rest) = next("OrderForEach", &[1, 2, 0], &next_of(3)).unwrap();
        assert_eq!(v[0], Answer::Entities(vec![Entity::Object(ObjectId(1))]));
        // Of the two that are left, the second is next.
        assert_eq!((v.len(), rest), (3, vec![1, 0]));
        assert!(next("OrderForEach", &[1, 2, 0], &next_of(2)).is_none());
        assert_eq!(silent(&next_of(2)).unwrap().0, Loose::Order);
    }

    #[test]
    fn a_new_order_is_of_all_and_no_more() {
        let d = order("Order the cards to put on the bottom", &["A", "B", "C"]);
        let v = listed("ArrangeLibraryCards", &[2, 0, 1], &d).unwrap();
        assert_eq!(v[0], Answer::Indices(vec![2, 0, 1]));
        assert_eq!(v.len(), 6);
        assert!(listed("ArrangeLibraryCards", &[1, 0], &d).is_none());
        assert!(listed("OrderTriggers", &[2, 0, 1], &d).is_none());
    }
}
