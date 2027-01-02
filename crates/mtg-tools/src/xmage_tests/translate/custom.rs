//! Cards a test makes up: an ability put together from XMage's classes, on a card that is
//! nothing else. The scenario has a card with that ability as a card would say it
//! ([`crate::scenario::Custom`]), which our engine reads like any card's text.
//!
//! What each class does was read from its source in XMage; a class, or an argument of one,
//! that isn't known here stops the test. Some classes do what no card says (a static ability
//! whose effect ends with the turn): those stay unknown.

use super::*;
use crate::scenario::Custom;

/// A cost, effect or target a test adds to an ability or effect it has, kept as one more
/// argument under this mark and the method's name.
const MORE: char = '+';

/// What the second of two cards made up with one name has behind it.
const TWIN: &str = " (another)";

/// A name two cards made up have, if something besides their making is about it.
pub(super) fn twins(ops: &[Op]) -> Option<String> {
    let mut names = ops.iter().filter_map(|o| match o {
        Op::Define(c) => c.name.strip_suffix(TWIN),
        _ => None,
    });
    let told: Vec<String> = ops
        .iter()
        .filter(|o| !matches!(o, Op::Define(_) | Op::Place(_)))
        .map(|o| serde_json::to_string(o).unwrap_or_default())
        .collect();
    names
        .find(|n| told.iter().any(|t| t.contains(n)))
        .map(String::from)
}

/// An ability in a card's words, and how the test calls it where that's something else.
struct Words {
    text: String,
    called: Option<String>,
}

/// `ability.addTarget(...)`, `effect.setText(...)`: the thing with what is added.
pub(super) fn with_more(v: &Value, n: &str, args: &[Value]) -> Option<Value> {
    let V::Obj(c, all) = v else {
        return None;
    };
    let ours = c.ends_with("Ability") || c.ends_with("Effect");
    // (It is a target. A card in a hand isn't one without this: it's just chosen.)
    if c.starts_with("Target") && matches!((n, args), ("withNotTarget", [V::Bool(false)])) {
        let mut all = all.clone();
        if c == "TargetCardInHand" {
            all.push(V::Obj(format!("{MORE}{n}"), args.to_vec()));
        }
        return Some(V::Obj(c.clone(), all));
    }
    let known = ["addTarget", "addCost", "addEffect", "setText", "concatBy"].contains(&n);
    let filter = c.starts_with("Filter") && n == "add";
    (ours && known || filter).then(|| {
        let mut all = all.clone();
        all.push(V::Obj(format!("{MORE}{n}"), args.to_vec()));
        V::Obj(c.clone(), all)
    })
}

/// A constructor's arguments, and what was added with the method `n`.
fn split(all: &[Value]) -> (Vec<Value>, Vec<(String, Vec<Value>)>) {
    let mut own = Vec::new();
    let mut more = Vec::new();
    for a in all {
        match a {
            V::Obj(m, x) if m.starts_with(MORE) => more.push((m[1..].to_string(), x.clone())),
            a => own.push(a.clone()),
        }
    }
    (own, more)
}

fn upper(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}

fn number(n: i64) -> String {
    let words = ["zero", "a", "two", "three", "four", "five", "six", "seven"];
    let w = usize::try_from(n).ok().and_then(|n| words.get(n));
    w.map_or(n.to_string(), |w| w.to_string())
}

fn is(v: &Value, class: &str, name: &str) -> bool {
    matches!(v, V::Const(c, n) if c == class && n == name)
}

/// The ability `v` makes, in a card's words. `Err` names what isn't known.
fn ability(v: &Value) -> R<Words> {
    let V::Obj(class, all) = v else {
        return Err(format!("a card with {}", kind(v)));
    };
    let (mut own, more) = split(all);
    let other = || format!("a card with {class} of other arguments");
    // (On the battlefield it works the same where it works everywhere; the cards made up by
    // `custom` with such an ability are all there.)
    let activated = class == "SimpleActivatedAbility";
    let there = |z: &Value| is(z, "Zone", "BATTLEFIELD") || activated && is(z, "Zone", "ALL");
    if own.first().is_some_and(there) {
        own.remove(0);
    }
    let mut targets = Vec::new();
    let mut costs = Vec::new();
    let mut effects = Vec::new();
    for (m, x) in &more {
        match (m.as_str(), x.as_slice()) {
            ("addTarget", [t]) => targets.push(target(t)?),
            ("addCost", [c]) => costs.push(cost(c)?),
            ("addEffect", [e]) => effects.push(e.clone()),
            _ => return Err(format!("{m} of a {class}")),
        }
    }
    let plain = |text: String| Words { text, called: None };
    let said = |effects: &[Value], targets: &[String]| -> R<String> {
        let mut targets = targets.iter();
        let all: R<Vec<_>> = effects.iter().map(|e| effect(e, &mut targets)).collect();
        let all = all?;
        if targets.next().is_some() {
            return Err(format!("a {class} with a target no effect has"));
        }
        Ok(all.join(" "))
    };
    Ok(match (class.as_str(), own.as_slice()) {
        ("SimpleActivatedAbility", [e, c]) => {
            costs.insert(0, cost(c)?);
            effects.insert(0, e.clone());
            let text = said(&effects, &targets)?;
            let free = costs.len() == 1 && costs[0].is_empty();
            costs.retain(|c| !c.is_empty());
            // An ability that costs nothing at all has its effect's text alone there.
            let words: Option<Vec<String>> = effects.iter().map(called).collect();
            // (Without a text of its own, its own words.)
            let words = words.map(|w| w.join(" "));
            let called = match free {
                true => Some(words.unwrap_or_else(|| text.clone())),
                false => words.map(|w| format!("{}: {w}", costs.join(", "))),
            };
            let cost = match free {
                true => "{0}".to_string(),
                false => costs.join(", "),
            };
            Words {
                text: format!("{cost}: {text}"),
                called,
            }
        }
        _ if !costs.is_empty() => return Err(format!("addCost of a {class}")),
        ("SimpleStaticAbility", [e]) if effects.is_empty() && targets.is_empty() => {
            plain(lasting(e)?)
        }
        ("BeginningOfCombatTriggeredAbility", [e]) => {
            effects.insert(0, e.clone());
            let then = said(&effects, &targets)?;
            plain(triggered("At the beginning of combat on your turn", &then))
        }
        ("EntersBattlefieldAllTriggeredAbility", [e, f, V::Bool(false)]) => {
            effects.insert(0, e.clone());
            let then = said(&effects, &targets)?;
            plain(triggered(
                &format!("Whenever a {} enters", filtered(f, "permanent")?),
                &then,
            ))
        }
        ("SpellCastControllerTriggeredAbility", [e, f @ V::Obj(..), V::Bool(false)]) => {
            effects.insert(0, e.clone());
            let then = said(&effects, &targets)?;
            plain(triggered(
                &format!("Whenever you cast a {}", filtered(f, "spell")?),
                &then,
            ))
        }
        ("CommittedCrimeTriggeredAbility", [e, V::Bool(false)]) => {
            effects.insert(0, e.clone());
            let then = said(&effects, &targets)?;
            plain(triggered("Whenever you commit a crime", &then))
        }
        ("SpellCastControllerTriggeredAbility", [V::Obj(e, copy), spell, V::Bool(false), it])
            if e == "CopyTargetStackObjectEffect"
                && is(spell, "StaticFilters", "FILTER_SPELL")
                && is(it, "SetTargetPointer", "SPELL")
                && matches!(copy.as_slice(), [V::Bool(true)])
                && more.is_empty() =>
        {
            plain(
                "Whenever you cast a spell, copy that spell. You may choose new targets for the \
                 copy."
                    .into(),
            )
        }
        ("AnyColorManaAbility", []) if more.is_empty() => {
            plain("{T}: Add one mana of any color.".into())
        }
        (_, []) if more.is_empty() => {
            let k = keyword(v).map_err(|_| format!("a card with {class}"))?;
            plain(upper(&k))
        }
        (
            "SimpleActivatedAbility"
            | "SimpleStaticAbility"
            | "BeginningOfCombatTriggeredAbility"
            | "CommittedCrimeTriggeredAbility"
            | "EntersBattlefieldAllTriggeredAbility"
            | "SpellCastControllerTriggeredAbility",
            _,
        ) => return Err(other()),
        _ => return Err(format!("a card with {class}")),
    })
}

fn triggered(when: &str, then: &str) -> String {
    let mut c = then.chars();
    let first = c
        .next()
        .map_or(String::new(), |f| f.to_lowercase().collect());
    format!("{when}, {first}{}", c.as_str())
}

/// The text a test gives an effect, by which it then calls the ability.
fn called(e: &Value) -> Option<String> {
    let V::Obj(class, all) = e else {
        return None;
    };
    let (_, more) = split(all);
    let given = more.iter().rev().find_map(|(m, x)| match x.as_slice() {
        [V::Str(s)] if m == "setText" => Some(s.clone()),
        _ => None,
    });
    let given = given.or_else(|| match class.as_str() {
        "SelectExileAndGainLifeCustomEffect" => Some("select, exile and gain life".into()),
        _ => None,
    })?;
    // (What joins it to the effect before it.)
    let and = more.iter().rev().find_map(|(m, x)| match x.as_slice() {
        [V::Str(s)] if m == "concatBy" => Some(s),
        _ => None,
    });
    Some(and.map_or(given.clone(), |a| format!("{a} {given}")))
}

fn cost(v: &Value) -> R<String> {
    match v {
        V::Obj(c, a) => match (c.as_str(), a.as_slice()) {
            ("ManaCostsImpl", [V::Str(s)]) => return Ok(s.clone()),
            ("GenericManaCost", [V::Int(n)]) => return Ok(format!("{{{n}}}")),
            ("TapSourceCost", []) => return Ok("{T}".into()),
            _ => {}
        },
        _ => return Err(format!("the cost {}", kind(v))),
    }
    Err(format!("the cost {}", kind(v)))
}

/// What an ability targets.
fn target(v: &Value) -> R<String> {
    let V::Obj(c, a) = v else {
        return Err(format!("the target {}", kind(v)));
    };
    let any = |f: &Value, n: &str| is(f, "StaticFilters", n);
    let (a, more) = split(a);
    let chosen = c == "TargetCardInHand" && more.is_empty();
    Ok(match (c.as_str(), a.as_slice()) {
        _ if chosen => return Err("a card in a hand that isn't a target".into()),
        ("TargetPermanent", []) => "target permanent".into(),
        ("TargetPermanent", [V::Int(1), f]) if any(f, "FILTER_PERMANENT") => {
            "target permanent".into()
        }
        ("TargetPermanent", [V::Int(n @ 2..), f]) if any(f, "FILTER_PERMANENT") => {
            format!("{} target permanents", number(*n))
        }
        ("TargetPlayer", []) => "target player".into(),
        ("TargetSpell", []) => "target spell".into(),
        ("TargetCreaturePermanent", []) => "target creature".into(),
        ("TargetAnyTarget", []) => "any target".into(),
        ("TargetPlayer", [V::Int(1)]) => "target player".into(),
        ("TargetPermanentOrPlayer", [V::Int(1)]) => "target permanent or player".into(),
        ("TargetCardInHand", [V::Int(0), V::Int(n @ 2..), f]) if any(f, "FILTER_CARD") => {
            format!("up to {} target cards from your hand", number(*n))
        }
        _ => return Err(format!("the target {c}")),
    })
}

/// What an effect of a resolving ability does: a sentence.
fn effect<'a>(v: &Value, targets: &mut impl Iterator<Item = &'a String>) -> R<String> {
    let V::Obj(class, all) = v else {
        return Err(format!("the effect {}", kind(v)));
    };
    let (own, more) = split(all);
    if more.iter().any(|(m, _)| m != "setText" && m != "concatBy") {
        return Err(format!("the effect {class} with more"));
    }
    let mut at = || {
        let t = targets.next().cloned();
        t.ok_or_else(|| format!("the effect {class} without a target"))
    };
    Ok(match (class.as_str(), own.as_slice()) {
        ("DestroyTargetEffect", []) => format!("Destroy {}.", at()?),
        ("ExileTargetEffect", []) => format!("Exile {}.", at()?),
        ("TransformTargetEffect", []) => format!("Transform {}.", at()?),
        ("TapTargetEffect", []) => format!("Tap {}.", at()?),
        ("UntapTargetEffect", []) => format!("Untap {}.", at()?),
        ("ExileThenReturnTargetEffect", [V::Bool(yours), V::Bool(_)]) => {
            let whose = if *yours { "your" } else { "its owner's" };
            format!(
                "Exile {}, then return that card to the battlefield under {whose} control.",
                at()?
            )
        }
        ("DamageTargetEffect", [V::Int(n)]) => {
            format!("This permanent deals {n} damage to {}.", at()?)
        }
        ("DamageTargetEffect", [x]) if is(x, "GetXValue", "instance") => {
            format!("This permanent deals X damage to {}.", at()?)
        }
        ("AddCountersTargetEffect", [V::Obj(c, of)]) if c == "Counter" => match of.as_slice() {
            [V::Str(k), V::Int(n @ 1..)] if k == "energy" => {
                format!("{} gets {}.", upper(&at()?), "{E}".repeat(*n as usize))
            }
            [V::Str(k), V::Int(n @ 1..)] => {
                let s = if *n == 1 { "" } else { "s" };
                let n = match (*n, k.starts_with(['a', 'e', 'i', 'o', 'u'])) {
                    (1, true) => "an".into(),
                    (n, _) => number(n),
                };
                format!("Put {n} {k} counter{s} on {}.", at()?)
            }
            _ => return Err(format!("the effect {class}")),
        },
        ("CounterUnlessPaysEffect", [x]) if is(x, "GetXValue", "instance") => {
            format!("Counter {} unless its controller pays {{X}}.", at()?)
        }
        ("AddConditionalManaEffect", [V::Obj(m, what), V::Obj(b, none)])
            if m == "Mana" && none.is_empty() =>
        {
            let [V::Str(what)] = what.as_slice() else {
                return Err(format!("the effect {class}"));
            };
            let only = match b.as_str() {
                "InstantOrSorcerySpellManaBuilder" => "cast instant and sorcery spells",
                "SimpleActivatedAbilityManaBuilder" => "activate abilities",
                _ => return Err(format!("the mana of a {b}")),
            };
            format!("Add {what}. Spend this mana only to {only}.")
        }
        // (Of cards moved by the effect before it.)
        ("GainLifeEffect", [n]) if is(n, "TotalTargetsValue", "instance") => {
            "You gain life equal to the number of cards exiled this way.".into()
        }
        ("CreateTokenEffect", [V::Obj(t, none), V::Int(n @ 1..)])
            if ["FoodToken", "TreasureToken"].contains(&t.as_str()) && none.is_empty() =>
        {
            let t = t.trim_end_matches("Token");
            format!(
                "Create {} {t} token{}.",
                number(*n),
                if *n == 1 { "" } else { "s" }
            )
        }
        ("DestroyAllEffect", [f]) if is(f, "StaticFilters", "FILTER_PERMANENT") => {
            "Destroy all permanents.".into()
        }
        ("GainLifeEffect", [V::Int(n)]) => format!("You gain {n} life."),
        ("GainLifeEffect", [n]) if is(n, "PartyCount", "instance") => {
            "You gain life equal to the number of creatures in your party.".into()
        }
        ("LoseLifeAllPlayersEffect", [V::Int(n)]) => format!("Each player loses {n} life."),
        ("LoseGameSourceControllerEffect", []) => "You lose the game.".into(),
        ("WinGameSourceControllerEffect", []) => "You win the game.".into(),
        ("DrawCardSourceControllerEffect", [V::Int(1)]) => "Draw a card.".into(),
        ("DrawCardSourceControllerEffect", [V::Int(n)]) => format!("Draw {} cards.", number(*n)),
        ("VentureIntoTheDungeonEffect", []) => "Venture into the dungeon.".into(),
        ("TapAllEffect", [f]) => {
            let yours = match is(f, "StaticFilters", "FILTER_CONTROLLED_A_CREATURE") {
                true => " you control",
                false => "",
            };
            format!("Tap all {}{yours}.", creatures(f)?)
        }
        ("UntapAllControllerEffect", [f]) => format!("Untap all {} you control.", creatures(f)?),
        ("BoostSourceEffect", [V::Int(p), V::Int(t), V::Const(d, until)]) if d == "Duration" => {
            let until = match until.as_str() {
                "EndOfTurn" => "until end of turn",
                "UntilYourNextTurn" => "until your next turn",
                "UntilYourNextEndStep" => "until your next end step",
                "UntilYourNextUpkeepStep" => "until your next upkeep",
                "UntilEndCombatOfYourNextTurn" => "until end of combat on your next turn",
                _ => return Err(format!("the duration {until}")),
            };
            format!("This creature gets {p:+}/{t:+} {until}.")
        }
        // (A class of a test's own: so many cards from the hand, chosen as it resolves.)
        ("SelectExileAndGainLifeCustomEffect", [V::Int(0), V::Int(n), _]) => format!(
            "Exile up to {} cards from your hand. You gain life equal to the number of cards \
             exiled this way.",
            number(*n)
        ),
        _ => return Err(format!("the effect {class}")),
    })
}

/// One of the things a filter lets through, in words: "red spell", "permanent with mana value
/// 3".
fn filtered(f: &Value, noun: &str) -> R<String> {
    let V::Obj(class, all) = f else {
        return Err(format!("the filter {}", kind(f)));
    };
    let (own, more) = split(all);
    let of = match class.as_str() {
        "FilterSpell" => "spell",
        "FilterPermanent" => "permanent",
        _ => "",
    };
    if of != noun || !own.is_empty() {
        return Err(format!("the filter {class}"));
    }
    let (mut before, mut with) = (String::new(), Vec::new());
    for (_, p) in &more {
        let [p] = p.as_slice() else {
            return Err(format!("the filter {class} with more"));
        };
        let exactly = |c: &Value| is(c, "ComparisonType", "EQUAL_TO");
        match p {
            V::Const(c, i) if c == "ColorlessPredicate" && i == "instance" => {
                before += "colorless ";
            }
            V::Obj(c, a) => match (c.as_str(), a.as_slice()) {
                ("ColorPredicate", [V::Const(o, k)]) if o == "ObjectColor" => {
                    before += &format!("{} ", k.to_lowercase());
                }
                ("PowerPredicate", [e, V::Int(n)]) if exactly(e) => with.push(format!("power {n}")),
                ("ToughnessPredicate", [e, V::Int(n)]) if exactly(e) => {
                    with.push(format!("toughness {n}"))
                }
                ("ManaValuePredicate", [e, V::Int(n)]) if exactly(e) => {
                    with.push(format!("mana value {n}"))
                }
                _ => return Err(format!("a filter with {c}")),
            },
            _ => return Err(format!("a filter with {}", kind(p))),
        }
    }
    // (As cards say it: "a 3/2 creature".)
    if let [p, t] = with.as_slice() {
        if let (Some(p), Some(t)) = (p.strip_prefix("power "), t.strip_prefix("toughness ")) {
            return Ok(format!("{before}{p}/{t} {noun}"));
        }
    }
    let with = match with.is_empty() {
        true => String::new(),
        false => format!(" with {}", with.join(" and ")),
    };
    Ok(format!("{before}{noun}{with}"))
}

/// A filter for equip abilities and nothing else.
fn only_equip(all: &[Value]) -> bool {
    let (_, more) = split(all);
    let equip = |(_, p): &(String, Vec<Value>)| match p.as_slice() {
        [V::Obj(c, a)] if c == "AbilityClassPredicate" => {
            matches!(a.as_slice(), [V::Const(k, _)] if k == "EquipAbility")
        }
        _ => false,
    };
    more.len() == 1 && more.iter().all(equip)
}

fn creatures(f: &Value) -> R<String> {
    match f {
        f if is(f, "StaticFilters", "FILTER_CONTROLLED_A_CREATURE") => {
            return Ok("creatures".into())
        }
        V::Obj(c, a) if c == "FilterCreaturePermanent" => match a.as_slice() {
            [] => return Ok("creatures".into()),
            [V::Const(s, k), ..] if s == "SubType" => return Ok(format!("{}s", subtype(k))),
            _ => {}
        },
        _ => {}
    }
    Err(format!("the filter {}", kind(f)))
}

/// What a static ability does as long as its permanent is on the battlefield.
fn lasting(v: &Value) -> R<String> {
    let V::Obj(class, all) = v else {
        return Err(format!("the effect {}", kind(v)));
    };
    let (own, more) = split(all);
    if more.iter().any(|(m, _)| m != "setText" && m != "concatBy") {
        return Err(format!("the effect {class} with more"));
    }
    let on_battlefield = |d: &Value| is(d, "Duration", "WhileOnBattlefield");
    Ok(match (class.as_str(), own.as_slice()) {
        ("PreventAllDamageToAllEffect", [d, f])
            if on_battlefield(d) && is(f, "StaticFilters", "FILTER_PERMANENT") =>
        {
            "Prevent all damage that would be dealt to permanents.".into()
        }
        ("PreventAllDamageToPlayersEffect", [d, V::Bool(false)]) if on_battlefield(d) => {
            "Prevent all damage that would be dealt to players.".into()
        }
        ("AbilitiesCostReductionControllerEffect", [V::Obj(f, equip)])
            if f == "FilterAbility" && only_equip(equip) =>
        {
            "Equip abilities you activate cost {1} less to activate.".into()
        }
        ("SpellsCostIncreasingAllEffect", [V::Int(n), V::Obj(f, none), who])
            if f == "FilterCard" && none.is_empty() && is(who, "TargetController", "ANY") =>
        {
            format!("Spells cost {{{n}}} more to cast.")
        }
        ("SpellsCostReductionAllEffect", [V::Obj(f, named), V::Int(n)]) if f == "FilterCard" => {
            let (own, more) = split(named);
            let name = match (own.as_slice(), more.as_slice()) {
                ([], [(_, p)]) => match p.as_slice() {
                    [V::Obj(c, a)] if c == "NamePredicate" => a.first(),
                    _ => None,
                },
                _ => None,
            };
            let Some(V::Str(name)) = name else {
                return Err(format!("the effect {class}"));
            };
            format!("Spells named {name} cost {{{n}}} less to cast.")
        }
        (
            "ConditionalPreventionEffect" | "ConditionalCostModificationEffect",
            [then, rest @ .., when, V::Str(_)],
        ) => {
            let (yours, others) = ("it's your turn", "it's not your turn");
            let (yes, no) = match when {
                w if is(w, "MyTurnCondition", "instance") => (yours, others),
                w if is(w, "NotMyTurnCondition", "instance") => (others, yours),
                _ => return Err(format!("the condition {}", kind(when))),
            };
            let as_long = |c: &str, e: &Value| -> R<String> {
                let c = match c == yours {
                    true => "During your turn".to_string(),
                    false => format!("As long as {c}"),
                };
                Ok(triggered(&c, &lasting(e)?))
            };
            let mut lines = vec![as_long(yes, then)?];
            match rest {
                [] => {}
                [otherwise] => lines.push(as_long(no, otherwise)?),
                _ => return Err(format!("the effect {class}")),
            }
            lines.join("\n")
        }
        _ => return Err(format!("the effect {class}")),
    })
}

impl Interp<'_> {
    /// The test's methods that make up a card.
    pub(super) fn custom(&mut self, n: &str, args: &[Value]) -> R<Option<Value>> {
        let [first, second, rest @ ..] = args else {
            let [V::Player(p)] = args else {
                return Ok(None);
            };
            return self.custom_effect(n, *p, 1);
        };
        if let ("addCustomCardWithAbility", V::Str(name), V::Player(p)) = (n, first, second) {
            let (ability, rest) = match rest {
                [a] => (a, [].as_slice()),
                // (No spell ability of its own.)
                [a, V::Null, rest @ ..] if rest.len() >= 3 => (a, rest),
                _ => return Err("addCustomCardWithAbility with a spell".into()),
            };
            let (mut types, mut cost, mut zone) = (String::new(), String::new(), "BATTLEFIELD");
            if let [t, V::Str(c), V::Const(z, at), subtypes @ ..] = rest {
                if z != "Zone" {
                    return Err("addCustomCardWithAbility with other arguments".into());
                }
                (cost, zone) = (c.clone(), at);
                types = match t {
                    V::Null => String::new(),
                    V::Const(_, k) => words(k),
                    _ => return Err("a card type that isn't known".into()),
                };
                let subtypes = match subtypes {
                    [V::List(l)] => l.as_slice(),
                    l => l,
                };
                for (i, s) in subtypes.iter().enumerate() {
                    let V::Const(_, k) = s else {
                        return Err("a subtype that isn't known".into());
                    };
                    types += if i == 0 { " \u{2014} " } else { " " };
                    types += &subtype(k);
                }
            }
            let w = match ability {
                V::Null => Words {
                    text: String::new(),
                    called: None,
                },
                a => self::ability(a)?,
            };
            let everywhere =
                matches!(ability, V::Obj(_, a) if a.first().is_some_and(|z| is(z, "Zone", "ALL")));
            if everywhere && zone != "BATTLEFIELD" {
                return Err("a card with an ability that works everywhere".into());
            }
            let zone = self::zone(zone).ok_or("a zone a card can't be in")?;
            let creature = types.contains("Creature");
            self.make(*p, zone, name, types, cost, creature, w);
            return Ok(Some(V::Unit));
        }
        let (V::Player(p), V::Int(x), []) = (first, second, rest) else {
            return Ok(None);
        };
        self.custom_effect(n, *p, *x)
    }

    /// The cards the test class makes up for whoever needs one: a permanent with an ability
    /// that costs nothing (or a static one).
    fn custom_effect(&mut self, n: &str, p: Seat, x: i64) -> R<Option<Value>> {
        let who = self.seats[p as usize].clone();
        let many = |what: &str| match x {
            1 => format!("{what} target permanent."),
            _ => format!("{what} {} target permanents.", number(x)),
        };
        let free = |called: &str, text: String| {
            let called = called.to_string();
            (
                format!("{called} for {who}"),
                Some(called),
                format!("{{0}}: {text}"),
            )
        };
        let all = match n {
            "addCustomEffect_TargetDestroy" => vec![free("target destroy", many("Destroy"))],
            "addCustomEffect_TargetExile" => vec![free("target exile", many("Exile"))],
            "addCustomEffect_TargetTransform" => {
                vec![free("target transform", many("Transform"))]
            }
            "addCustomEffect_AllDestroy" => {
                vec![free("all destroy", "Destroy all permanents.".into())]
            }
            "addCustomEffect_TargetDamage" => vec![free(
                &format!("target damage {x}"),
                format!("This permanent deals {x} damage to any target."),
            )],
            "addCustomEffect_TargetBlink" => vec![free(
                "target blink",
                "Exile target permanent, then return that card to the battlefield under your \
                 control."
                    .into(),
            )],
            "addCustomEffect_ReturnFromAnyToHand" => vec![
                free(
                    "return from graveyard",
                    "Return target card from a graveyard to its owner's hand.".into(),
                ),
                free(
                    "return from exile",
                    "Return target card in exile to its owner's hand.".into(),
                ),
                free(
                    "return from library",
                    "Search your library for a card, put it into your hand, then shuffle.".into(),
                ),
            ],
            "addCustomEffect_SpellCostModification" => {
                let how = if x < 0 { "less" } else { "more" };
                vec![(
                    format!("cost modification {who}"),
                    None,
                    format!("Spells you cast cost {{{}}} {how} to cast.", x.abs()),
                )]
            }
            _ => return Ok(None),
        };
        for (name, called, text) in all {
            let w = Words { text, called };
            self.make(
                p,
                Where::Battlefield,
                &name,
                String::new(),
                String::new(),
                false,
                w,
            );
        }
        Ok(Some(V::Unit))
    }

    #[allow(clippy::too_many_arguments)]
    fn make(
        &mut self,
        p: Seat,
        zone: Where,
        name: &str,
        types: String,
        cost: String,
        creature: bool,
        w: Words,
    ) {
        if let Some(c) = w.called {
            self.called.push((c, w.text.clone()));
        }
        // (Two cards of one name and another text: no check or action may be about the name,
        // see `twins`.)
        let other = |o: &Op| matches!(o, Op::Define(c) if c.name == name && c.text != w.text);
        let twin = format!("{name}{TWIN}");
        let name = match self.ops.iter().any(other) {
            true => twin.as_str(),
            false => name,
        };
        self.ops.push(Op::Define(Custom {
            name: name.to_string(),
            types,
            cost,
            text: w.text,
            // (Every creature made up there is a 1/1.)
            size: creature.then_some((1, 1)),
        }));
        self.ops.push(Op::Place(Placement {
            seat: p,
            zone,
            card: name.to_string(),
            tapped: false,
            label: None,
        }));
    }

    /// An ability as the test calls it, in the words of the card made up with it.
    pub(super) fn in_its_words(&self, text: &str) -> String {
        let low = text.to_lowercase();
        let is = |c: &str| c.to_lowercase() == low;
        let begins = |c: &str| !low.is_empty() && c.to_lowercase().starts_with(&low);
        let all = &self.called;
        let found = all.iter().find(|(c, _)| is(c));
        let found = found.or_else(|| all.iter().find(|(c, _)| begins(c)));
        found.map_or(text.to_string(), |(_, t)| t.clone())
    }
}
