//! What a card's words can't show, checked in the compiled form itself.
//!
//! The round trip compares words, so it can't see a part of the compiled form that no
//! wording says: the renderer leaves it out, because the right form never has another value
//! there, and a wrong form with another value then reads like the right one ("Pay 2 life:
//! ..." says nothing of a filter's zone; "it" is said of any object). `mtg-tools roundtrip
//! --mutate` finds such parts by changing compiled forms node by node (docs/ROUNDTRIP.md,
//! "The mutations"). Where the right form always has one shape, this file states it, and a
//! card whose form has another fails its round trip ([`super::compare::check_card`]) as if
//! the renderer couldn't say it.
//!
//! A card that fails here either has a wrong compiled form (a compiler bug) or is the first
//! whose right form has the shape: then the rule here is too narrow, and is widened together
//! with a rendering that says the difference.

use crate::ability::{vars, Var};
use crate::card::FaceDef;
use serde_json::Value as J;
use std::collections::BTreeSet;

/// The shapes of the compiled abilities of a card's face, its `half`th, that the words don't
/// show and that no right form has, one message each.
pub fn unsaid(face: &FaceDef, half: usize) -> Vec<String> {
    let mut out = Vec::new();
    let abilities: Vec<J> = face
        .chars
        .abilities
        .iter()
        .filter_map(|a| serde_json::to_value(a.as_ref()).ok())
        .collect();
    if half_a_changeling(&abilities) {
        out.push("changeling without what it means (CR 702.73a)".into());
    }
    offered_costs(&abilities, &mut out);
    enchant_lost(&abilities, &mut out);
    last_chosen(&abilities, &mut out);
    let somewhere = |name: &str| abilities.iter().any(|a| mentions(a, name));
    let this_door = half.to_string();
    let another_door = |j: &J| {
        j.as_str()
            .and_then(|name| name.strip_prefix(crate::rooms::UNLOCK_THIS_DOOR))
            .is_some_and(|door| door != this_door)
    };
    if abilities.iter().any(|a| any(a, &another_door)) {
        out.push("another door than this one (CR 709.5h)".into());
    }
    if ["LinkedNoted", "LinkedNotedLastKnown"]
        .iter()
        .any(|n| somewhere(n))
        && !["NoteLinked", "Custom"].iter().any(|n| somewhere(n))
    {
        out.push("something noted that no ability notes (CR 607.2e)".into());
    }
    // What the paragraphs of a spell set, which the later ones of them can read.
    let (nothing, mut before) = (BTreeSet::new(), BTreeSet::new());
    for a in face.chars.abilities.iter() {
        let Ok(j) = serde_json::to_value(&a.kind) else {
            out.push("a compiled form that isn't JSON".to_string());
            continue;
        };
        let spell = is(&j, "Spell").is_some();
        // (What backup gives is the text below it: CR 702.165a.)
        let mut text = a.text.to_lowercase();
        if text.starts_with("backup") {
            let all = face.chars.abilities.iter().map(|a| a.text.to_lowercase());
            text = all.collect::<Vec<_>>().join("\n");
        }
        check(&j, &text, if spell { &before } else { &nothing }, &mut out);
        if spell {
            before.extend(set_in(&j));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// `before`: the variables set before this ability's instructions.
fn check(kind: &J, text: &str, before: &BTreeSet<i64>, out: &mut Vec<String>) {
    walk(kind, &mut Vec::new(), &mut |j, path| {
        node(j, path, kind, text, out);
        words(j, path, text, out);
    });
    for j in parameters(kind) {
        walk(&j, &mut vec!["Custom"], &mut |j, path| {
            node(j, path, kind, text, out);
            words(j, path, text, out);
        });
    }
    Roles { out }.go(kind, &Scope::of(kind));
    variables(kind, before, out);
    chosen(kind, out);
    quality_chosen(kind, text, out);
    differences(kind, out);
    if !THEY_SACRIFICE.iter().any(|w| text.contains(w)) {
        sacrificed(kind, kind, false, out);
    }
    if let Some(spell) = is(kind, "Spell") {
        other_than_a_spell(spell, out);
    }
}

// ---------------------------------------------------------------------------------------
// Walking a form

type Path<'a> = Vec<&'a str>;

/// Calls `f` for each node, with the names of the fields and variants above it.
fn walk<'a>(j: &'a J, path: &mut Path<'a>, f: &mut dyn FnMut(&'a J, &Path<'a>)) {
    f(j, path);
    match j {
        J::Object(m) => {
            for (k, v) in m {
                path.push(k);
                walk(v, path, f);
                path.pop();
            }
        }
        J::Array(v) => v.iter().for_each(|x| walk(x, path, f)),
        _ => {}
    }
}

/// The parameters that the names of a form's hooks hold as JSON ("rv4:total toxic
/// value:{"Var":4440}").
fn parameters(j: &J) -> Vec<J> {
    let mut out = Vec::new();
    walk(j, &mut Vec::new(), &mut |j, path| {
        if let (Some(name), Some(&"Custom")) = (j.as_str(), path.last()) {
            out.extend(parameters_of(name));
        }
    });
    out
}

/// The same, of one hook.
fn parameters_of(name: &str) -> Vec<J> {
    let mut out = Vec::new();
    let mut rest = name;
    while let Some(at) = rest.find(['{', '[', '"']) {
        rest = &rest[at..];
        let mut read = serde_json::Deserializer::from_str(rest).into_iter::<J>();
        let end = match read.next() {
            Some(Ok(j)) => {
                out.push(j);
                read.byte_offset()
            }
            // (A mana symbol.)
            _ => 1,
        };
        rest = &rest[end..];
    }
    out
}

/// Whether a node of `j` satisfies `f`.
fn any(j: &J, f: &dyn Fn(&J) -> bool) -> bool {
    f(j) || match j {
        J::Object(m) => m.values().any(|v| any(v, f)),
        J::Array(v) => v.iter().any(|v| any(v, f)),
        _ => false,
    }
}

/// Whether `j` has a field or variant `name`, or is the variant `name`.
fn mentions(j: &J, name: &str) -> bool {
    any(j, &|x| x.as_str() == Some(name) || x.get(name).is_some())
}

/// The variant an enum's value is.
fn variant(j: &J) -> &str {
    match j {
        J::String(s) => s,
        J::Object(m) if m.len() == 1 => m.keys().next().map_or("", |k| k),
        _ => "",
    }
}

/// The contents of `j` if it is the variant `name`.
fn is<'a>(j: &'a J, name: &str) -> Option<&'a J> {
    (variant(j) == name).then(|| j.get(name)).flatten()
}

fn constant(j: &J) -> Option<i64> {
    is(j, "Const")?.as_i64()
}

fn list(j: &J) -> &[J] {
    j.as_array().map_or(&[], |v| v)
}

fn set(j: &J) -> bool {
    !j.is_null() && *j != J::Bool(false)
}

fn var(j: &J) -> Option<i64> {
    is(j, "Var")?.as_i64()
}

/// The contents of each variant `name` in `j`.
fn found<'a>(j: &'a J, name: &str) -> Vec<&'a J> {
    let mut out = Vec::new();
    walk(j, &mut Vec::new(), &mut |x, _| out.extend(is(x, name)));
    out
}

/// What the form's `Store`s note under a variable.
fn stored(kind: &J, v: i64) -> Vec<&J> {
    let mut out = Vec::new();
    walk(kind, &mut Vec::new(), &mut |j, _| {
        if let Some(s) = is(j, "Store").filter(|s| s["var"] == v) {
            out.push(&s["sel"]);
        }
    });
    out
}

/// The filters a filter requires all of.
fn all_of(filter: &J) -> &[J] {
    match is(filter, "And") {
        Some(v) => list(v),
        None => std::slice::from_ref(filter),
    }
}

/// Whose and where a filter says its objects are.
fn relations(filter: &J) -> impl Iterator<Item = (&str, &J)> {
    all_of(filter).iter().filter_map(|f| {
        let k = variant(f);
        matches!(k, "ControlledBy" | "OwnedBy" | "InZone").then(|| (k, &f[k]))
    })
}

/// The zones a filter asks for, in its alternatives too.
fn zones_asked(filter: &J) -> Vec<&J> {
    match (is(filter, "And").or(is(filter, "Or")), is(filter, "InZone")) {
        (Some(parts), _) => list(parts).iter().flat_map(zones_asked).collect(),
        (_, Some(zone)) => vec![zone],
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------------------
// Single nodes

/// Keyword actions a permanent does or has done to it: "it connives" names no player, and
/// the controller of the ability is the one acting.
const DONE_BY_PERMANENTS: &[&str] = &[
    "Adapt",
    "Airbend",
    "Assimilate",
    "Connive",
    "Convert",
    "Detain",
    "Earthbend",
    "Endure",
    "Explore",
    "Goad",
    "Harness",
    "Heal",
    "Monstrosity",
    "Suspect",
];

/// Those among them that only a permanent's own ability tells it to do ("Adapt 2"). (The
/// source may have been noted before: "Convert ~ at end of combat".)
const DONE_BY_THE_SOURCE: &[&str] = &["Adapt", "Convert", "Harness", "Monstrosity"];

/// Keyword actions whose wording has no number.
const WITHOUT_A_NUMBER: &[&str] = &[
    "Abandon",
    "Airbend",
    "Assimilate",
    "Clash",
    "Convert",
    "Detain",
    "Forage",
    "Goad",
    "Harness",
    "Learn",
    "Planeswalk",
    "RollAttractions",
    "Suspect",
];

/// The variables that hold cards an instruction looked at, revealed, drew or moved.
const LOOKED_AT: &[Var] = &[
    vars::IT,
    vars::REVEALED,
    vars::DUG,
    vars::DUG_FOUND,
    vars::DUG_CHOSEN,
    crate::piles::CHOSEN,
    crate::piles::OTHER,
];

/// Events that happen to permanents.
const EVENTS_OF_PERMANENTS: &[&str] = &[
    "Attacks",
    "AttacksAlone",
    "AttacksUnblocked",
    "BecomesBlocked",
    "BecomesTapped",
    "BecomesUntapped",
    "Blocks",
    "BlocksOrBecomesBlocked",
    "ControlChanged",
    "Dies",
    "EntersBattlefield",
    "LeavesBattlefield",
    "PhasesOut",
    "Sacrificed",
    "TokenCreated",
    "Transforms",
    "TurnedFaceUp",
    "YouSacrifice",
];

/// What a spell can't be: a permanent, or something that only a permanent is.
const NOT_A_SPELL: &[&str] = &[
    "Attacking",
    "Blocked",
    "Blocking",
    "DiedThisTurn",
    "EnteredThisTurn",
    "Permanent",
    "Tapped",
    "Token",
    "Unblocked",
    "Untapped",
];

/// What a card in a graveyard isn't (CR 110.1, 112.1, 704.5d).
const NO_CARD_ELSEWHERE: &[&str] = &["Permanent", "Spell", "SpellOnStack", "Token"];

/// Changes that take something away, and those of the same layer that give it.
const TAKES_AWAY: &[(&str, &[&str])] = &[
    (
        "RemoveAllAbilities",
        &[
            "AddAbilitiesOf",
            "AddAbility",
            "AddKeyword",
            "AddKeywordOwnCost",
            "AddKeywordX",
            "AddKeywordsOf",
            "AddThisAbility",
        ],
    ),
    (
        "RemoveAllCreatureTypes",
        &["AddSubtypes", "AllCreatureTypes"],
    ),
    ("SetColors", &["AddColors"]),
    ("SetSubtypes", &["AddSubtypes"]),
    ("SetTypes", &["AddSubtypes", "AddTypes"]),
];

/// Numbers that can be less than 0 (CR 107.1b): a life total, a power or toughness, and
/// what is reckoned with them or by subtraction.
const CAN_BE_NEGATIVE: &[&str] = &[
    "Aggregate",
    "BasePowerOf",
    "Custom",
    "Diff",
    "Extreme",
    "GreatestPower",
    "LifeTotal",
    "OfChosen",
    "PowerOf",
    "ToughnessOf",
    "Var",
];

/// A node by itself, in the form `kind` of an ability with the text `text`.
fn node(j: &J, path: &Path, kind: &J, text: &str, out: &mut Vec<String>) {
    let J::Object(m) = j else {
        return;
    };
    let mut say = |s: String| out.push(s);
    if let Some(c) = is(j, "CostModifier") {
        if c["applies_to"] == "ThisSpell" && c["who"] != "You" {
            say("a cost of this spell changed for a player other than its caster".into());
        }
    }
    if let Some([of, op, n]) = is(j, "Compare").map(list) {
        if of == n {
            say("a number compared with itself".into());
        }
        if constant(n) == Some(0)
            && (op == "Ge" || op == "Lt")
            && !CAN_BE_NEGATIVE.iter().any(|v| mentions(j, v))
        {
            say("a number compared with 0 that never is negative".into());
        }
        // "If an opponent lost 3 or more life this turn": how much, not how many times.
        const AMOUNTS: &[&str] = &["DealsDamage", "GainsLife", "IsDealtDamage", "LosesLife"];
        let times = any(of, &|x| {
            is(x, "EventsThisTurn")
                .is_some_and(|e| e[1] == "Events" && AMOUNTS.contains(&variant(&e[0])))
        });
        let much = ["or more life", "or more damage"];
        if times && constant(n) > Some(1) && much.iter().any(|w| text.contains(w)) {
            say("how many times life or damage, where the text says how much".into());
        }
    }
    if is(j, "OverPlayers").is_some_and(|o| !mentions(o, "Iterated")) {
        say("another player's number, where each player has their own".into());
    }
    if is(j, "PlayerAttacksWith").is_some_and(|a| a["min"] == 0) {
        say("an attack with zero or more creatures".into());
    }
    if let Some(f) = is(j, "TokenCreated") {
        let whose = relations(f).any(|(k, _)| k != "InZone");
        if !whose || !all_of(f).iter().any(|x| x == "Token") {
            say("an event of creating tokens that doesn't say whose".into());
        }
    }
    if is(j, "PlayerAttacked").is_some_and(|a| a["min"] == 0) {
        say("an attack by zero or more creatures".into());
    }
    if is(j, "Noncombat").is_some_and(|e| any(e, &|x| x.get("combat_only") == Some(&J::Bool(true))))
    {
        say("noncombat damage that is combat damage".into());
    }
    // "Tapped a land for mana this turn", asked of each player.
    if let Some([_, asked]) = is(j, "Each").and_then(|e| is(e, "And")).map(list) {
        if is(asked, "History").is_some()
            && any(asked, &|x| {
                is(x, "TappedForMana").is_some_and(|t| t["who"] == "You")
            })
        {
            say("what you did, asked of each player".into());
        }
    }
    if let Some(e) = is(j, "InTurnOrder").and_then(|e| e.get("effect")) {
        if is(e, "AsPlayer").is_some_and(|a| a["who"] != "Iterated") {
            say("an instruction for each player in turn that one other player follows".into());
        }
    }
    if is(j, "GrantPlayPermission")
        .and_then(|p| is(&p["what"], "Union"))
        .is_some_and(|u| list(u).len() < 2)
    {
        say("one of several cards, where there is only one".into());
    }
    if let Some(l) = is(j, "Activated") {
        // "{2}{W}: Level 2" (CR 717.2c): the level says everything else.
        if mentions(&l["body"]["effect"], "SetClassLevel") {
            let more = [
                "activator",
                "any_player",
                "cant_be_copied",
                "max_per_turn",
                "only_opponents",
            ];
            if more.iter().any(|f| l.get(f).is_some_and(set)) {
                say("a level ability with other conditions".into());
            }
        }
    }
    if let Some(v) = is(j, "Or").map(list) {
        // ("Four or more instant and sorcery spells": spells that are the one or the other,
        // not spells or anything that is.)
        let noun = |v: &[J]| {
            v.iter()
                .any(|x| x == "Card" || x == "Permanent" || x == "Spell" || x == "Token")
        };
        let mut inner = v.iter().filter_map(|x| is(x, "Or")).map(list).peekable();
        if inner.peek().is_some() && (noun(v) || inner.any(noun)) {
            say("one of several qualities, one of which is again one of several".into());
        }
    }
    // "From your hand": a card in it, or a spell cast from there (CR 601.2a).
    if let Some(v) = is(j, "Or").map(list) {
        let zones = |k: &str| -> BTreeSet<String> {
            v.iter()
                .filter_map(|x| Some(is(x, k)?.to_string()))
                .collect()
        };
        let (cards, spells) = (zones("InZone"), zones("CastFrom"));
        if !cards.is_empty() && !spells.is_empty() && cards != spells {
            say("cards of one zone or spells cast from another".into());
        }
    }
    // "Whenever a player plays a land or casts a spell": one player does either. ("... or an
    // opponent ..." is another.)
    if let Some(e) = is(j, "AnyOf").filter(|_| path.last() == Some(&"trigger")) {
        let who: BTreeSet<String> = list(e)
            .iter()
            .filter_map(|e| Some(acts(e)?.to_string()))
            .collect();
        let another = [
            "you",
            "a player",
            "an opponent",
            "another player",
            "your opponents",
        ]
        .iter()
        .any(|p| text.contains(&format!(" or {p} ")));
        if who.len() > 1 && !another {
            say("events of different players, where the text names one".into());
        }
    }
    if is(j, "Where").is_some_and(|w| {
        is(&w["cond"], "Custom").is_some_and(|c| c == "zone change:milled")
            && any(&w["trigger"], &|x| {
                is(x, "ZoneChange").is_some_and(|z| set(&z["to"]) && z["to"] != "Graveyard")
            })
    }) {
        say("cards milled into another zone than a graveyard".into());
    }
    // "When ~ becomes monstrous": nobody's action.
    if let Some(a) = is(j, "PlayerAction") {
        if a["name"] == "monstrous" && a["who"] != "Any" {
            say("a permanent that becomes monstrous by a player's action".into());
        }
    }
    if is(j, "SpellOrAbility").is_some_and(|f| f == "Spell") {
        say("spells or abilities, but only spells".into());
    }
    if m.get("sources")
        .is_some_and(|f| relations(f).any(|(k, z)| k == "InZone" && z == "Stack"))
    {
        say("abilities of spells".into());
    }
    if let Some(a) = is(j, "ActivatedAbilities") {
        if relations(&a["sources"])
            .any(|(k, z)| k == "InZone" && z != "Battlefield" && z != "Graveyard")
        {
            say("activated abilities of objects in another zone".into());
        }
    }
    if m.values().map(list).any(|v| half_a_changeling(v)) {
        say("changeling without what it means (CR 702.73a)".into());
    }
    // "Loses all other abilities and gains flying": the changes of a layer are made one after
    // the other, and one that takes away comes before those that give.
    for mods in m.values().map(list) {
        for (takes, gives) in TAKES_AWAY {
            let last = mods.iter().rposition(|x| variant(x) == *takes);
            let first = mods.iter().position(|x| gives.contains(&variant(x)));
            if first.is_some() && first < last {
                say(format!("{takes}, after what it takes away is given"));
            }
        }
    }
    if let (Some(modes), Some(max)) = (m.get("modes"), m.get("max").and_then(constant)) {
        let n = list(modes).len() as i64;
        if max > n && max < 90 && m.get("allow_repeat") != Some(&J::Bool(true)) {
            say("more modes to choose than there are".into());
        }
    }
    if let Some(parts) = m.get("parts") {
        list(parts).iter().for_each(|p| cost_part(p, &mut say));
    }
    if let Some(s) = is(j, "Search") {
        if zones_asked(&s["filter"]).iter().any(|z| *z != "Library") {
            say("a library searched for cards of another zone".into());
        }
    }
    // Discarded cards are in a hand, those looked at or revealed one by one in a library.
    for (does, zone) in [
        ("Cycled", "Hand"),
        ("Dig", "Library"),
        ("Discard", "Hand"),
        ("Discards", "Hand"),
        ("RevealUntil", "Library"),
        ("Take", "Library"),
        ("Until", "Library"),
    ] {
        let mut of = is(j, does).into_iter().flat_map(|x| {
            let each_of = x.get("each_of").map_or(&[][..], list);
            x.get("filter").into_iter().chain(each_of)
        });
        if of.any(|f| {
            zones_asked(f).iter().any(|z| *z != zone)
                || !each_can_be(f, NOT_A_SPELL)
                || !each_can_be(f, &["Spell", "SpellOnStack"])
        }) {
            say(format!(
                "{does}: cards that are something else, or in another zone"
            ));
        }
    }
    // Piles that each player made of their own things are chosen from player by player.
    if let Some(c) = is(j, "Choose").filter(|_| path.last() == Some(&"Piles")) {
        let own = found(kind, "Separate").iter().any(|s| s["own"] == true);
        if set(&c["of"]) != own {
            say("other piles than the ones there are".into());
        }
    }
    // (An ability on the stack is an object of its own, CR 113.1c.)
    if is(j, "Ability").is_some_and(|f| !each_can_be(f, &["Card", "Spell", "SpellOnStack"])) {
        say("an ability that is a card or a spell".into());
    }
    // What enters, attacks or dies is a permanent, which can be a token and is no spell.
    for event in EVENTS_OF_PERMANENTS {
        if is(j, event).is_some_and(|f| {
            relations(f).any(|(k, z)| k == "InZone" && z != "Battlefield")
                || !each_can_be(f, &["Card", "PermanentCard", "Spell", "SpellOnStack"])
        }) {
            say(format!("{event}: not of permanents, or not of tokens"));
        }
    }
    // (It can happen, CR 701.14c, but no text says so.)
    if is(j, "Fight").is_some_and(|f| f["a"] == f["b"]) && !text.contains("each other") {
        say("a creature that fights itself".into());
    }
    // ("Target spell or permanent" is a target of its own.)
    let a_target = j.get("Spell").is_some();
    if described_spells(j)
        .is_some_and(|f| !can_be(f, NOT_A_SPELL) || !a_target && !each_can_be(f, NOT_A_SPELL))
    {
        say("spells that are something no spell is".into());
    }
    if is(j, "CardsInGraveyard").is_some_and(|c| !each_can_be(&c[1], NO_CARD_ELSEWHERE)) {
        say("cards in a graveyard that are something no card there is".into());
    }
    // "Sliver spells you cast have cascade": a copy of a card can be cast, and that spell is
    // no card (CR 112.1b, 108.2). ("Spells with the chosen name can't be cast" lets it be, by a
    // ruling on Conjurer's Ban, but not "casts a spell with the chosen name".)
    let a_spell = |f: &J| {
        f == "Spell" || f == "SpellOnStack" || is(f, "InZone").is_some_and(|z| z == "Stack")
    };
    let of_spells = is(j, "And")
        .filter(|v| list(v).iter().any(a_spell))
        .map(|_| j);
    let forbidden = j.get("CantCast").is_some();
    let described = described_spells(j).filter(|f| !(forbidden && with_a_chosen_name(f)));
    if [of_spells, described]
        .into_iter()
        .flatten()
        .any(|f| !can_be(f, &["Card"]) && !mentions(f, crate::permissions::PLAYED_THIS_WAY))
        && !cards_cast(text)
    {
        say("spells that are cards, which the text doesn't say".into());
    }
    // "Can't be countered by blue or black spells": abilities of blue and black objects can.
    if let Some(c) = is(j, "CantBeCounteredBy") {
        let spells = |f: &str| mentions(&c[f], "Spell") || mentions(&c[f], "SpellOnStack");
        if !(spells("what") && spells("by")) && !text.contains("abilit") {
            say("what can't be countered, or can't counter it, not only spells".into());
        }
    }
    // "An ability of a creature" is one of a permanent, "an ability of a creature source" of a
    // creature card in a hand or graveyard too (CR 109.2). (Loyalty abilities are those of
    // permanents, CR 606.3.)
    for f in sources_of_abilities(j) {
        let (kind, place) = kind_and_place(f);
        let source = text
            .split("abilit")
            .skip(1)
            .any(|t| t.split(['.', ',', ':']).any(|t| t.contains(" source")));
        let anywhere = !kind && !place && !source && text.contains("of a permanent");
        if anywhere || (kind && place == source && !text.contains("loyalty abilit")) {
            say("abilities of permanents or of any objects, against the text (CR 109.2)".into());
        }
    }
    // "A permanent you control becomes the target": not any object of yours (CR 109.2).
    let targeted = [
        j.get("BecomesTarget").and_then(|x| x.get("filter")),
        j.get("MustTarget").and_then(|x| x.get("what")),
        j.get("Targets").filter(|x| x.get("objects").is_none()),
        j.get("Targets").and_then(|x| x.get("objects")),
    ];
    if text.contains("permanent")
        && (targeted.into_iter().flatten()).any(|f| set(f) && kind_and_place(f) == (false, false))
    {
        say("any object, where the text says a permanent".into());
    }
    if is(j, "MustTarget").is_some_and(|x| !kind_and_place(&x["what"]).1) {
        say("something that must be targeted wherever it is".into());
    }
    let to_play = ["GrantPlayPermission", "PlayPermission", "terms"]
        .iter()
        .find_map(|p| j.get(*p)?.get("what"));
    if to_play.is_some_and(|f| !each_can_be(f, &["Permanent"])) {
        say("cards to play that are permanents".into());
    }
    // "Cards exiled with ~": the ones linked to it, in exile (CR 607.2a). (Not "the Borg
    // assimilated with ~".)
    if let Some(v) = is(j, "And").map(list) {
        let linked = v.iter().any(|f| is(f, "In").is_some_and(|s| s == "Linked"));
        if linked
            && text.contains("exiled")
            && relations(j).any(|(k, z)| k == "InZone" && z != "Exile")
        {
            say("cards exiled with it, in another zone".into());
        }
    }
    // "That creature gains "... copy the exiled card"": nothing is linked to that creature by
    // an ability that doesn't exile it itself (CR 607.5); the effect that did notes what.
    let given = |x: &J, itself: &str, whom: &str| {
        x[whom] != itself
            && (list(&x["mods"]).iter().filter_map(|m| m.get("AddAbility"))).any(|a| {
                mentions(a, "Linked")
                    && !any(a, &|x| x["zone"] == "Exile" || is(x, "Exile").is_some())
            })
    };
    if is(j, "Modify").is_some_and(|x| given(x, "This", "what"))
        || is(j, "Continuous").is_some_and(|x| given(x, "Source", "affected"))
    {
        say("cards exiled with an object by no ability that it's given (CR 607.5)".into());
    }
    // "Exile target creature. Then if there are three or more cards exiled with ~": a token
    // exiled a moment ago is still there (CR 704.5d), and no card (CR 108.2b).
    if is(j, "Count").is_some_and(|f| {
        relations(f).any(|(k, z)| k == "InZone" && z == "Exile")
            && !mentions(f, "Card")
            && !mentions(f, "PermanentCard")
    }) && exiles_permanents(kind)
    {
        say("a token just exiled counted among the cards (CR 108.2b)".into());
    }
    if is(j, "CountSel").is_some_and(|s| {
        [
            "AttachedTo",
            "Iterated",
            "This",
            "TriggerLki",
            "TriggerPlayer",
            "TriggerSpell",
            "You",
        ]
        .iter()
        .any(|one| s == one)
    }) {
        say("the number of one thing".into());
    }
    if m.get("uses").is_some_and(|n| *n == 0) {
        say("a replacement effect that is used up from the start".into());
    }
    if let Some(w) = m.get("which") {
        if w.get("except").is_some_and(|k| k == "Any") {
            say("all abilities but those of any kind".into());
        }
    }
    if m.contains_key("per_player") && m.contains_key("chosen_by") {
        target_spec(j, text, &mut say);
    }
    if let Some(k) = is(j, "KeywordAction") {
        let act = variant(&k["action"]);
        if DONE_BY_PERMANENTS.contains(&act) && k["who"] != "You" {
            say(format!("{act} by another player"));
        }
        let itself = |what: &J| {
            what == "This"
                || var(what).is_some_and(|v| stored(kind, v).iter().any(|s| *s == "This"))
        };
        if DONE_BY_THE_SOURCE.contains(&act) && !itself(&k["what"]) {
            say(format!("{act} by another permanent"));
        }
        // (-1: all of it, "all damage already dealt to it is healed".)
        if WITHOUT_A_NUMBER.contains(&act) && constant(&k["n"]) != Some(1) {
            say(format!("{act} with a number"));
        }
        if constant(&k["n"]) == Some(0) {
            say(format!("{act} zero times"));
        }
    }
    if let Some(k) = is(j, "KeywordActionEx") {
        let act = variant(&k["action"]);
        if act != "Amass" && k.get("subtype").is_some_and(set) {
            say(format!("{act} with a creature type"));
        }
        // (0: "votes for up to one creature".)
        let up_to_one = act == "Vote" && k["n"]["Const"] == 0 && text.contains("up to one");
        if act != "Amass" && constant(&k["n"]) != Some(1) && !up_to_one {
            say(format!("{act} with a number"));
        }
        if act != "Vote" && k.get("secret").is_some_and(set) {
            say(format!("{act} in secret"));
        }
        // ("Populate. The token enters tapped and attacking", "cloak those cards. They enter
        // tapped".)
        for (f, word) in [("tapped", "tapped"), ("attacking", "attacking")] {
            if k.get(f).is_some_and(set) && !has_word(text, word) {
                say(format!("{act}, {f}, which the text doesn't say"));
            }
        }
    }
    by_the_rules(j, path, text, &mut say);
    if any_flash_entry(m) && m["event"] != serde_json::json!({ "EntersBattlefield": "Source" }) {
        say("what the permanent a spell becomes does, for another permanent".into());
    }
    // "As ~ enters, ...", "it enters with two +1/+1 counters on it".
    if is(j, "Replacement")
        .and_then(|r| is(&r["event"], "EntersBattlefield"))
        .is_some_and(|who| who != "Source")
        && !others_enter(text)
    {
        say("what happens as this object enters, for another one (CR 614.12)".into());
    }
    if let Some(a) = is(j, "ActivateAbilityOf") {
        if relations(a).any(|(k, z)| k == "InZone" && z != "Battlefield") {
            say("mana to activate abilities of objects in another zone".into());
        }
    }
    if let Some(w) = is(j, "Where") {
        // "Becomes the target of a spell": of the one that targets it.
        if w.get("trigger")
            .is_some_and(|t| is(t, "BecomesTarget").is_some())
            && is(&w["cond"], "SelMatches").is_some_and(|c| c[0] != "TriggerSpell")
        {
            say("a target of another spell than the one the trigger is about".into());
        }
    }
    if let Some(d) = m.get("dests").map(list) {
        if d.len() == 1 && set(&d[0]["count"]) {
            say("some of the cards found put somewhere, and nothing said of the rest".into());
        }
    }
    if let Some(a) = is(j, "AnyNumberOf") {
        let (min, says) = (&a["min"], |w: &str| text.contains(w));
        if *min == 0 && !says("any number") || *min == 1 && !says("one or more") {
            say("a cost paid at least another number of times than the text says".into());
        }
    }
    if let Some(p) = is(j, "AnyNumberOf").and_then(|a| a.get("part")) {
        cost_part(p, &mut say);
        let n = p.get(variant(p)).and_then(|p| p.get("count"));
        if n.is_some_and(|n| constant(n) != Some(1)) {
            say("a cost paid any number of times, more than one object each".into());
        }
    }
    for mods in m.values().map(list) {
        for k in mods.iter().filter_map(|x| is(x, "LoseKeyword")) {
            if set(&k["n"]) || set(&k["x"]) {
                say("a keyword lost, with a number".into());
            }
        }
    }
    if let Some(p) = is(j, "Separate") {
        // "Into two piles", of cards looked at or of a player's own permanents.
        if set(&p["own"]) != (p["count"] != 0) {
            say("piles of the wrong kind".into());
        }
    }
    if let Some(t) = is(j, "CreateTokenWithPT") {
        if ["power", "toughness"]
            .iter()
            .any(|f| t["spec"][*f] != 0 && Some(&t["spec"][*f]) != t[*f].get("Const"))
        {
            say("a token with two powers or toughnesses".into());
        }
    }
    for step in ["Take", "Rest"] {
        if let Some(from) = is(j, step).and_then(|s| s.get("from")) {
            // The cards looked at, those found or chosen among them, a pile of them, or the
            // ones just drawn or moved; also as an instruction noted them before.
            let looked_at = |v: i64| LOOKED_AT.iter().any(|l| i64::from(*l) == v);
            let dug = any(from, &|x| {
                var(x).is_some_and(|v| {
                    looked_at(v)
                        || stored(kind, v)
                            .iter()
                            .any(|s| var(s).is_some_and(looked_at))
                })
            });
            // Those of them not chosen yet: both, not either or neither.
            let of_them = |f: &J| is(f, "In").is_some();
            let not_chosen = |f: &J| is(f, "Not").is_some_and(of_them);
            let others = |f: &J| {
                let f = all_of(f);
                let (some, not) = (f.iter().any(of_them), f.iter().any(not_chosen));
                // (The rest: whatever they are.)
                let all = f.iter().all(|f| of_them(f) || not_chosen(f));
                not && (step == "Take" || some && all)
            };
            if !dug || is(from, "All").is_some_and(|f| !others(f)) {
                say(format!("{step} from cards that weren't looked at"));
            }
        }
    }
    if m.contains_key("zone") && m.contains_key("position") {
        if m.get("attached_to").is_some_and(set) && !text.contains("attach") {
            say("a card put onto the battlefield attached, which the text doesn't say".into());
        }
        const SEVERAL: &[&str] = &["Each", "EachOpponent", "EachOtherPlayer", "EachPlayer"];
        if m.get("controller")
            .is_some_and(|c| SEVERAL.contains(&variant(c)))
        {
            say("an object under the control of several players".into());
        }
    }
    if m.get("zone").is_some_and(|z| z == "Library") {
        if let Some(by) = m.get("arranged_by").filter(|b| set(b)) {
            if by != "You" {
                say("cards arranged in a library by another player".into());
            }
            if m["position"] == "BottomRandom" || m["position"] == "Shuffled" {
                say("cards in a random order arranged by a player".into());
            }
        }
    }
    if let Some(c) = is(j, "Choose") {
        // "Any number of creatures you control": as many as there are of what's chosen from
        // (but for a quality of the ones chosen together, "with different names"). "Then
        // chooses the same number of ...": as many as were chosen before.
        if let Some(of) = c
            .get("count")
            .and_then(|n| is(n, "CountSel"))
            .and_then(|sel| is(sel, "All"))
        {
            let chosen_from = |f: &J| -> Vec<J> {
                let together = |x: &&J| is(x, "Together").is_none();
                all_of(f).iter().filter(together).cloned().collect()
            };
            if chosen_from(of) != chosen_from(&c["filter"]) {
                say("a choice of as many objects as there are of another kind".into());
            }
        }
    }
    if m.contains_key("controller_duration") {
        for f in ["duration_player", "way", "group"] {
            if m.get(f).is_some_and(|v| set(v) && v != 0) {
                say(format!("a permission's {f}, which only the game sets"));
            }
        }
    }
    // "Until your next turn, players may play cards they exiled this way": "your" next turn
    // is that of the ability's controller, whoever gets the permission (CR 109.5).
    if j.get("GrantPlayPermission").is_some() || j.get("WithPlayTerms").is_some() {
        let theirs = any(j, &|x| {
            is(x, "GrantPlayPermission").is_some_and(|p| p["who"] != "You")
        });
        let yours = ["until your next", "until the end of your next"]
            .iter()
            .any(|d| text.contains(d));
        let terms = &j["WithPlayTerms"]["terms"];
        if !path.contains(&"WithPlayTerms")
            && set(&terms["controller_duration"]) != (theirs && yours)
        {
            say("a permission that lasts until another player's turn than the text's".into());
        }
    }
    if let Some(m) = is(j, "Move") {
        // "Under its owner's control": of the very objects that move (or of cards of that
        // very player: "a creature card from its owner's graveyard ... under the control of
        // that creature's owner").
        let to = &m["to"]["controller"];
        if let Some(of) = is(to, "OwnerOf") {
            let theirs = any(&m["what"], &|x| is(x, "OwnedByPlayer") == Some(to));
            if *of != m["what"] && is(of, "Var").is_none() && !theirs {
                say("objects put under the control of another object's owner".into());
            }
        }
    }
    // "You may cast ...": the instruction, the choice of the card, or both leave it open.
    if let Some(c) = is(j, "CastCard") {
        let may = text
            .split("may ")
            .skip(1)
            .any(|then| then.split(' ').take(4).any(|w| w == "cast"));
        let chosen = is(&c["what"], "Choose").is_some_and(|c| set(&c["up_to"]));
        let asked = path.iter().any(|p| matches!(*p, "May" | "PayOptional"));
        if may && !set(&c["optional"]) && !chosen && !asked {
            say("a card that must be cast, where the text says \"may\"".into());
        }
    }
    if is(j, "PlayerTally").is_some_and(|t| t["who"] != "Iterated") {
        say("another player's number, where each player has their own".into());
    }
    if m.get("cond").is_some_and(|c| c == "Always") {
        say("an instruction on a condition that is always true".into());
    }
    if let (Some(_), Some(_), Some(optional)) = (m.get("event"), m.get("action"), m.get("optional"))
    {
        // "If you would draw a card, you may ... instead", "if an effect causes you to
        // discard a card, discard it, but you may ... instead": whether the event is
        // replaced. (Elsewhere the choice is part of what happens instead, which the text
        // says with an "if you don't", or comes after it: "exile that spell instead, and you
        // may ...".)
        let chosen = text.split(". ").any(|s| {
            // ("..., instead you may skip that draw".)
            s.contains("instead you may")
                || s.split_once("would")
                    .or_else(|| s.split_once("causes you to"))
                    .map(|(_, then)| then.split("instead").next().unwrap_or(then))
                    .is_some_and(|then| has_word(then, "may"))
        });
        if set(optional) != (chosen && !text.contains("if you don't")) {
            say("a replacement that a player may choose or not, against the text".into());
        }
    }
    if let Some(d) = is(j, "MoveInstead") {
        if set(&d["face_down"]) && !["face down", "face-down"].iter().any(|w| text.contains(w)) {
            say("an object moved face down instead, which the text doesn't say".into());
        }
    }
    if let Some(spec) = m.get("spec") {
        token(spec, &mut say);
    }
    if let Some(each) = is(j, "ForEachPlayer").and_then(|e| e.get("effect")) {
        let steps = is(each, "Seq").map_or(std::slice::from_ref(each), list);
        for s in steps {
            if is(s, "AsPlayer").is_some_and(|a| a["who"] != "Iterated") {
                say("an instruction for each player that one other player follows".into());
            }
        }
    }
    if let Some(o) = is(j, "ChooseOne").and_then(|c| c.get("options")) {
        // "Gains your choice of trample or deathtouch until end of turn": one duration.
        let durations: BTreeSet<Vec<String>> = list(o)
            .iter()
            .map(durations)
            .filter(|d| !d.is_empty())
            .collect();
        if durations.len() > 1 {
            say("alternatives that last differently".into());
        }
    }
    // "Each Skeleton you control ... gets +X/+0, where X is the number of other Skeletons you
    // control": other than that Skeleton (`vars::AFFECTED`), not than the source.
    if let Some(c) = is(j, "Continuous") {
        let one = ["Source", "AttachedToSource"].map(|one| c["affected"] == one);
        let counts_others = |m: &J| {
            let amount = is(m, "ModifyPT").or_else(|| is(m, "SetPT"));
            amount.is_some_and(|a| mentions(a, "Other"))
        };
        if one == [false, false] && list(&c["mods"]).iter().any(counts_others) {
            say("\"other\" than the source, in an amount for each of several objects".into());
        }
    }
    if let Some(v) = is(j, "Seq").map(list) {
        controller_before(v, &mut say);
        later_or_at_once(v, text, &mut say);
        asked_of_either(v, &mut say);
        if v.windows(3).any(|w| {
            let sacrifice = |e: &J| is(e, "SacrificeObjects").is_some();
            // "Sacrifice it and attach ~ to a creature you control. If you do, ...": both were
            // done (CR 118.12), and the attaching waits for the sacrifice.
            let sacrificed = |c: &J| any(c, &|x| var(x) == Some(i64::from(vars::SACRIFICED)));
            let only_the_last = |c: &J| mentions(c, "PrevHappened") && !sacrificed(c);
            let attaches = |e: &J| is(e, "Attach").is_some();
            let waits =
                is(&w[1], "If").is_some_and(|i| attaches(&i["then"]) && sacrificed(&i["cond"]));
            (sacrifice(&w[0]) || is(&w[0], "If").is_some_and(|i| sacrifice(&i["then"])))
                && (attaches(&w[1]) || waits)
                && is(&w[2], "If").is_some_and(|i| {
                    let cond = &i["cond"];
                    only_the_last(cond) || !waits && mentions(cond, "PrevHappened")
                })
        }) {
            say(
                "\"if you do\" about only the last of two things, or the last without the first"
                    .into(),
            );
        }
    }
    if let Some(v) = is(j, "And") {
        conjunction(list(v), path, text, &mut say);
    }
    if let Some(v) = is(j, "Or") {
        every_other_zone(list(v), &mut say);
    }
    if m.get("divide_up_to").is_some_and(set)
        && !["distribute up to", "divide up to", "divided up to"]
            .iter()
            .any(|w| text.contains(w))
    {
        say("up to an amount divided, which the text doesn't say".into());
    }
    // "You may put a land card from among them ...", "put up to two of them ...".
    let or_fewer = is(j, "Take").is_some_and(|t| set(&t["up_to"]))
        || is(j, "Dig").is_some_and(|d| set(&d["take_up_to"]) && constant(&d["take"]) != Some(0));
    if or_fewer
        && !has_word(text, "may")
        && !["up to", "any number"].iter().any(|w| text.contains(w))
    {
        say("as many cards or fewer, which the text doesn't say".into());
    }
    if let Some(t) = is(j, "Take") {
        // "A creature card and/or a land card": at most one of each.
        let each = t.get("each_of").map_or(0, |e| list(e).len());
        if each > 0 && constant(&t["count"]).is_some_and(|n| n != each as i64) {
            say("another number of cards than one of each kind".into());
        }
    }
    if let Some(s) = is(j, "StoreValue") {
        use crate::oracle::patterns::gain_life_equal_to_damage_capped as capped;
        if s["var"] == capped::CAP
            && serde_json::to_value(capped::cap()).ok() != Some(s["value"].clone())
        {
            say("a cap of the life gained other than what the target had".into());
        }
    }
    if let Some(s) = is(j, "Store") {
        noted(s, &mut say);
    }
    // "Sacrifice ~", "exile the top creature card of your graveyard" as a cost: one.
    if let Some(c) = is(j, "Sacrifice").or_else(|| is(j, "Exile")) {
        let one = any(&c["filter"], &|f| {
            is(f, "Custom").and_then(J::as_str).is_some_and(|f| {
                f == crate::granted_by::GRANTER
                    || f.starts_with(crate::kw::graveyard_order::TOPMOST_IN_GRAVEYARD)
            })
        });
        if one && c.get("count").is_some_and(|n| constant(n) != Some(1)) {
            say("a cost of more or fewer than the one thing named".into());
        }
    }
    if let Some(m) = is(j, "MoveInstead") {
        let choice = list(&m["position_choice"]);
        if !choice.is_empty() && (choice != ["Top", "Bottom"] || m["position"] != "Top") {
            say("another choice than the top or bottom of a library".into());
        }
    }
    if is(j, "OneAtATime").is_some_and(|o| o["chooser"] != "You") {
        say("another player choosing one at a time".into());
    }
    // "Each player discards their hand, then draws that many cards": how many is noted for
    // each player.
    if let Some(s) = is(j, "Seq") {
        use crate::kw::hand_graveyard_actions::{RECORD_THAT_MANY, THAT_MANY_VAR};
        let s = list(s);
        let notes = |x: &J| is(x, "StoreValue").is_some_and(|s| s["var"] == THAT_MANY_VAR);
        let for_each = |x: Option<&J>| {
            x.and_then(|x| is(x, "Custom"))
                .is_some_and(|c| c == RECORD_THAT_MANY)
        };
        if (0..s.len()).any(|i| notes(&s[i]) && !for_each(s.get(i + 1))) {
            say("how many each player did something to, not noted for each".into());
        }
    }
    // Nothing was done before the first instruction, of an ability, a spell's paragraph or a
    // mode, that it could be about: neither "that much" nor the objects moved.
    if let Some(b) = m.get("body") {
        // (Not of a delayed or reflexive ability, which comes after what created it. An ability
        // given to an object starts anew.)
        let within = path.rsplit(|p| *p == "kind").next().unwrap_or(&[]);
        let delayed = ["DelayedTrigger", "Reflexive"];
        let later = within.iter().any(|p| delayed.contains(p) || *p == "effect")
            || delayed.iter().any(|p| m.contains_key(*p));
        let whole = m.contains_key("trigger") || m.contains_key("cost") || within == ["Spell"];
        let modes = b["modal"].get("modes").map_or(&[][..], list);
        for e in modes.iter().chain([b]).filter_map(|b| b.get("effect")) {
            if later || !whole {
                break;
            }
            let mut first = e;
            while let Some(s) = is(first, "Seq")
                .and_then(|s| list(s).first())
                .or_else(|| is(first, "May").and_then(|m| m.get("effect")))
                .or_else(|| is(first, "OneMove"))
            {
                first = s;
            }
            let from = is(first, "Store")
                .map(|s| &s["sel"])
                .or_else(|| is(first, "StoreValue").map(|s| &s["value"]));
            if counts_the_one_before(e) {
                say("as much as the instruction before the first did".into());
            }
            let moved = [vars::IT, vars::CREATED].map(i64::from);
            if from.is_some_and(|f| any(f, &|x| var(x).is_some_and(|v| moved.contains(&v)))) {
                say("something noted of the objects moved before any are".into());
            }
        }
    }
}

/// Whether an ability exiles permanents: targets, or all or some of those on the battlefield.
fn exiles_permanents(kind: &J) -> bool {
    let permanents = |f: &J| {
        relations(f).all(|(k, z)| k != "InZone" || z == "Battlefield") && !mentions(f, "In")
    };
    any(kind, &|x| {
        let what = is(x, "Exile").and_then(|e| e.get("what"));
        what.is_some_and(|what| {
            let chosen = is(what, "Choose").and_then(|c| c.get("filter"));
            let target = is(what, "Target").and_then(J::as_u64).is_some_and(|i| {
                any(kind, &|b| {
                    let of = b.get("targets").map(list).and_then(|t| t.get(i as usize));
                    of.and_then(|t| is(&t["what"], "Object"))
                        .is_some_and(permanents)
                })
            });
            target || is(what, "All").or(chosen).is_some_and(permanents)
        })
    })
}

/// The player that an event is something they do, if it is.
fn acts(event: &J) -> Option<&J> {
    const NAMES_ONLY_A_PLAYER: &[&str] = &[
        "CommitCrime",
        "FlipCoin",
        "Mills",
        "PlayerAttacks",
        "RollDie",
        "Searched",
    ];
    let e = event.get(variant(event))?;
    if NAMES_ONLY_A_PLAYER.contains(&variant(event)) {
        return Some(e);
    }
    e.get("who").or_else(|| acts(e.get("trigger").unwrap_or(e)))
}

/// What the rules decide about an ability and the text doesn't say: whether it is a mana
/// ability, a loyalty ability or a characteristic-defining one, and which replacement effects
/// are a spell's or ability's own.
fn by_the_rules(j: &J, path: &Path, text: &str, say: &mut dyn FnMut(String)) {
    if let Some(a) = is(j, "Activated").filter(|a| a.get("is_loyalty").is_some()) {
        // (An ability given to an object, whose text isn't this one: by its cost. "−X" is
        // written as removing that many loyalty counters.)
        let loyalty = if path.is_empty() {
            has_loyalty_symbol(text)
        } else {
            list(&a["cost"]["parts"]).iter().any(|p| {
                mentions(p, "Loyalty") || any(p, &|x| x.get("kind").is_some_and(|k| k == "loyalty"))
            })
        };
        if set(&a["is_loyalty"]) != loyalty {
            say("a loyalty ability or not, against its cost (CR 606.2)".into());
        }
        let (mut does, mut costs) = (BTreeSet::new(), BTreeSet::new());
        done_by(&a["body"]["effect"], &mut does);
        done_by(&a["cost"], &mut costs);
        let mana = does.iter().any(|x| x.starts_with("AddMana"))
            && list(&a["body"]["targets"]).is_empty()
            && !loyalty
            && !does
                .union(&costs)
                .any(|x| crate::oracle::MOVES_LIBRARY_CARDS.contains(x));
        if set(&a["is_mana_ability"]) != mana {
            say("a mana ability or not, against its text (CR 605.1a)".into());
        }
    }
    if let Some(t) = is(j, "Triggered").filter(|t| t.get("is_mana_ability").is_some()) {
        let mut does = BTreeSet::new();
        done_by(&t["body"]["effect"], &mut does);
        let from_mana = any(&t["trigger"], &|x| {
            x.get("TappedForMana").is_some()
                || x.get("TappedForManaOfType").is_some()
                || is(x, "Custom")
                    .and_then(J::as_str)
                    .is_some_and(crate::kw::mana_ability_added::is_mana_ability_trigger)
        });
        let mana = from_mana
            && does.iter().any(|x| x.starts_with("AddMana"))
            && list(&t["body"]["targets"]).is_empty();
        if set(&t["is_mana_ability"]) != mana {
            say("a triggered mana ability or not, against its text (CR 605.1b)".into());
        }
    }
    if let Some(s) = is(j, "Static").filter(|s| s.get("is_cda").is_some()) {
        const DEFINED: &[&str] = &[
            "AddSubtypes",
            "AllCreatureTypes",
            "CdaPT",
            "SetColors",
            "SetLinkedChosenColor",
        ];
        let defines = !set(&s["condition"])
            && is(&s["effect"], "Continuous").is_some_and(|c| {
                c["affected"] == "Source"
                    && list(&c["mods"])
                        .iter()
                        .all(|x| DEFINED.contains(&variant(x)))
            });
        // (An ability an effect grants defines nothing, one that a copy or a token is made
        // with does.)
        if set(&s["is_cda"]) != defines && (set(&s["is_cda"]) || !path.contains(&"AddAbility")) {
            say("a characteristic-defining ability or not (CR 604.3a)".into());
        }
    }
    if let Some(own) = j.get("self_replacement") {
        if set(own) != path.ends_with(&["SelfReplace", "replacement"]) {
            say("a self-replacement effect or not (CR 614.15)".into());
        }
    }
    if let (Some(per), Some(modes)) = (j.get("per_mode_cost"), j.get("modes")) {
        if set(per) != list(modes).iter().any(|m| set(&m["cost"])) {
            say("modes with costs or not (CR 700.2h)".into());
        }
    }
}

/// The description that a node has of spells: those cast, counted, copied, targeted or
/// restricted.
fn described_spells(j: &J) -> Option<&J> {
    let name = [
        "CantCast",
        "CastSpell",
        "FlashPermission",
        "NextSpell",
        "Spell",
        "SpellCopied",
        "Spells",
        "SpellsCastThisTurn",
        "spell_filter",
    ];
    let of = name.iter().find_map(|n| j.get(n))?;
    match of {
        J::Array(v) => v.get(1),
        J::Object(m) if m.contains_key("body") => None,
        J::Object(m) => ["filter", "what"]
            .iter()
            .find_map(|f| m.get(*f))
            .or(Some(of)),
        _ => Some(of),
    }
}

/// Whether a filter is about a chosen name.
fn with_a_chosen_name(f: &J) -> bool {
    mentions(f, "ChosenName") || mentions(f, crate::choices::CHOSEN_NAMES)
}

/// Whether a text says of cards, in one part of a sentence, that they are cast or played
/// ("whenever you play a card", "the next creature card you play", but not "casts a spell
/// with the same name as a card exiled with ~"), or anywhere but on the battlefield
/// ("creature cards you own that aren't on the battlefield").
fn cards_cast(text: &str) -> bool {
    let card = |w: &&str| matches!(*w, "card" | "cards");
    let spell = |w: &&str| matches!(*w, "spell" | "spells");
    text.split(['.', ',', ':', '\n']).any(|part| {
        let words: Vec<&str> = part.split(|c: char| !c.is_alphanumeric()).collect();
        words.iter().any(card) && part.contains("n't on the battlefield")
            || words.iter().enumerate().any(|(i, w)| {
                matches!(*w, "cast" | "casts" | "play" | "played" | "plays")
                    && (words[..i].iter().any(card)
                        || words[i..]
                            .iter()
                            .find(|w| card(w) || spell(w))
                            .is_some_and(card))
            })
    })
}

/// The objects whose abilities a node is about, if that's what it is about.
fn sources_of_abilities(j: &J) -> impl Iterator<Item = &J> {
    let of = [
        "AbilityActivated",
        "AbilityTriggered",
        "ActivatedAbilities",
        "AdditionalTrigger",
        "CantActivate",
        "scope",
    ]
    .iter()
    .filter_map(|n| j.get(*n))
    .filter_map(|x| x.get("source").or_else(|| x.get("sources")));
    of.chain(j.get("ActivateAbilityOf"))
}

/// Whether a filter says what kind of object it describes, and whether it says where.
fn kind_and_place(f: &J) -> (bool, bool) {
    const KINDS: &[&str] = &[
        "ChosenColor",
        "ChosenType",
        "Color",
        "Colorless",
        "Historic",
        "Multicolored",
        "Subtype",
        "Supertype",
        "Type",
    ];
    const NEITHER: &[&str] = &[
        "Any",
        "ChosenName",
        "ControlledBy",
        "Not",
        "Other",
        "OwnedBy",
        "Power",
        "Toughness",
    ];
    let each = |v: &J| list(v).iter().map(kind_and_place).collect::<Vec<_>>();
    match (is(f, "And"), is(f, "Or")) {
        (Some(all), _) => {
            let v = each(all);
            (v.iter().any(|x| x.0), v.iter().any(|x| x.1))
        }
        (_, Some(any)) => {
            let v = each(any);
            (v.iter().any(|x| x.0 && !x.1), v.iter().all(|x| x.1))
        }
        _ => {
            let kind = KINDS.contains(&variant(f));
            (kind, !kind && !NEITHER.contains(&variant(f)))
        }
    }
}

/// Whether something that has none of the qualities `never` can match a filter ("target spell
/// or permanent" is said of spells too).
fn can_be(f: &J, never: &[&str]) -> bool {
    match (is(f, "And"), is(f, "Or")) {
        (Some(all), _) => list(all).iter().all(|f| can_be(f, never)),
        (_, Some(any)) => list(any).iter().any(|f| can_be(f, never)),
        _ => f.as_str().is_none_or(|f| !never.contains(&f)),
    }
}

/// The same, by each of the filter's alternatives.
fn each_can_be(f: &J, never: &[&str]) -> bool {
    match (is(f, "And"), is(f, "Or")) {
        (Some(all), _) => list(all).iter().all(|f| each_can_be(f, never)),
        (_, Some(any)) => list(any).iter().all(|f| each_can_be(f, never)),
        _ => can_be(f, never),
    }
}

/// Whether an ability's text begins with a loyalty symbol ("+1:", "−X:", "0:").
fn has_loyalty_symbol(text: &str) -> bool {
    text.split_once(':').is_some_and(|(cost, _)| {
        let n = cost.trim_start_matches(['+', '-', '−']);
        n == "x" || !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
    })
}

/// The names of what an effect or cost itself does, without abilities it grants or creates
/// and without what the mana it adds may be spent on.
fn done_by<'a>(j: &'a J, out: &mut BTreeSet<&'a str>) {
    match j {
        J::String(s) => {
            out.insert(s);
        }
        J::Array(v) => v.iter().for_each(|x| done_by(x, out)),
        J::Object(m) => {
            for (k, v) in m {
                if [
                    "AddAbility",
                    "DelayedTrigger",
                    "Reflexive",
                    "AtNext",
                    "restriction",
                    "spec",
                ]
                .contains(&k.as_str())
                {
                    continue;
                }
                out.insert(k);
                // "When you spend this mana to cast ..., draw a card": later.
                let v = if k == "AddManaWithSpentTrigger" {
                    &v["add"]
                } else {
                    v
                };
                done_by(v, out);
            }
        }
        _ => {}
    }
}

/// Whether a replacement is "If you cast it any time a sorcery couldn't have been cast, the
/// controller of the permanent it becomes sacrifices it ..." (CR 307.5a).
fn any_flash_entry(m: &serde_json::Map<String, J>) -> bool {
    use crate::oracle::patterns::r307_sorcery_timing::CAST_BY_OWN_FLASH_AT_INSTANT_TIMING as FLASH;
    m.contains_key("event") && m.get("action").is_some_and(|a| any(a, &|x| x == FLASH))
}

/// Changeling is a keyword and "this object is every creature type" (CR 702.73a), which the
/// compiled form says apart: whether a list of abilities or changes has only the word.
fn half_a_changeling(all: &[J]) -> bool {
    let keyword = |x: &J| {
        is(x, "AddKeyword")
            .or_else(|| is(&x["kind"], "Keyword"))
            .is_some_and(|k| k["kind"] == "Changeling")
    };
    all.iter().any(keyword) && !all.iter().any(|x| mentions(x, "AllCreatureTypes"))
}

/// "As an additional cost to cast green permanent spells, you may pay 2 life. Those spells
/// cost {G} less to cast if you paid life this way": the abilities that offer the cost and
/// reduce the other one are about the same spells.
fn offered_costs(abilities: &[J], out: &mut Vec<String>) {
    use crate::kw::offered_costs::PAID_OFFERED_COST as PAID;
    let spells = |j: &J| is(&is(j, "CostModifier")?["applies_to"], "Spells").cloned();
    let (mut offered, mut reduced) = (Vec::new(), Vec::new());
    for a in abilities {
        walk(a, &mut Vec::new(), &mut |j, _| {
            let Some(spells) = spells(j) else {
                return;
            };
            if let Some(o) = is(&j["CostModifier"]["change"], "OptionalAdditionalCost") {
                offered.push((o["name"].as_str().unwrap_or("").to_string(), spells));
            } else if let Some(name) = all_of(&spells)
                .iter()
                .find_map(|f| is(f, "Custom")?.as_str()?.strip_prefix(PAID))
            {
                reduced.push((name.to_string(), spells.clone()));
            }
        });
    }
    let qualities = |spells: &J| -> Vec<J> {
        let paid = |f: &J| {
            is(f, "Custom")
                .and_then(J::as_str)
                .is_some_and(|c| c.starts_with(PAID))
        };
        all_of(spells)
            .iter()
            .filter(|f| !paid(f))
            .cloned()
            .collect()
    };
    let same = |a: &(String, J), b: &(String, J)| a.0 == b.0 && qualities(&a.1) == qualities(&b.1);
    if !reduced.iter().all(|r| offered.iter().any(|o| same(o, r))) {
        out.push("a cost paid for other spells than those it's offered for".into());
    }
}

/// "It loses "enchant creature card in a graveyard"": the enchant ability that the Aura has
/// (one that it doesn't have can't be lost).
fn enchant_lost(abilities: &[J], out: &mut Vec<String>) {
    let enchants = |k: &J| (k["kind"] == "Enchant").then(|| k["filter"].clone());
    let has: Vec<J> = abilities
        .iter()
        .filter_map(|a| enchants(is(&a["kind"], "Keyword")?))
        .collect();
    for a in abilities {
        walk(a, &mut Vec::new(), &mut |j, _| {
            let lost = is(j, "LoseKeyword").and_then(enchants);
            if !has.is_empty() && lost.is_some_and(|f| !has.contains(&f)) {
                out.push("another enchant ability lost than the one it has".into());
            }
        });
    }
}

/// "The last chosen card" (Koh, the Face Stealer) is the one chosen the last time: each choice
/// takes the place of the one before it. (Once each time a permanent enters, nothing was.)
fn last_chosen(abilities: &[J], out: &mut Vec<String>) {
    let says = |a: &J| {
        a["text"]
            .as_str()
            .is_some_and(|t| t.to_lowercase().contains("last chosen"))
    };
    if !abilities.iter().any(says) {
        return;
    }
    for a in abilities {
        let again = ["Activated", "Triggered"]
            .iter()
            .any(|k| is(&a["kind"], k).is_some());
        let added = any(a, &|x| {
            is(x, "NoteLinked").is_some_and(|n| n["replace"] == false)
        });
        if again && added {
            out.push("the last one chosen, but each one before it too".into());
        }
    }
}

/// The durations of an alternative's own continuous effects.
fn durations(j: &J) -> Vec<String> {
    let mut v = Vec::new();
    walk(j, &mut Vec::new(), &mut |x, path| {
        if let (Some(d), Some(_)) = (x.get("duration"), x.get("mods")) {
            if !path.contains(&"AddAbility") {
                v.push(d.to_string());
            }
        }
    });
    v.sort();
    v.dedup();
    v
}

/// Whether an instruction with none before it is about "that much" of what the one before
/// it did.
fn counts_the_one_before(j: &J) -> bool {
    match (variant(j), j.get(variant(j))) {
        ("Seq", Some(v)) => list(v).first().is_some_and(counts_the_one_before),
        ("If", Some(e)) => ["cond", "then", "otherwise"]
            .iter()
            .any(|f| counts_the_one_before(&e[*f])),
        ("AsPlayer" | "ForEachPlayer" | "May" | "PersistentMana" | "WithPlayTerms", Some(e))
            if e.get("effect").is_some() =>
        {
            counts_the_one_before(&e["effect"])
        }
        ("OneMove", Some(e)) => counts_the_one_before(e),
        _ => any(j, &|x| x == "Prev"),
    }
}

/// Costs are paid with a player's own permanents and cards ("Sacrifice a creature", CR
/// 701.21a: "you control" isn't always said), from the zone the cost names.
fn cost_part(part: &J, say: &mut dyn FnMut(String)) {
    let name = variant(part);
    let Some(c) = is(part, name).filter(|c| c.get("filter").is_some()) else {
        return;
    };
    let zone = match name {
        "Exile" => &c["zone"],
        "RevealFromHand" | "PutFromHandOnLibrary" => &J::from("Hand"),
        _ => &J::from("Battlefield"),
    };
    if !["Graveyard", "Hand", "Battlefield", "Stack"]
        .iter()
        .any(|z| zone == z)
    {
        say(format!("a cost paid from {zone}"));
    }
    for f in all_of(&c["filter"]) {
        let not = is(f, "Not").map_or("", variant);
        if matches!(not, "ControlledBy" | "OwnedBy" | "InZone") {
            say(format!("a cost {name} not paid with {not}"));
        }
    }
    let mut of_player = false;
    let mut related = false;
    for (k, r) in relations(&c["filter"]) {
        related = true;
        of_player |= k == "ControlledBy";
        let right = match (name, k) {
            (_, "InZone") => r == zone,
            // "Exile a card from a graveyard" (Thelon of Havenwood).
            ("Exile", "OwnedBy") => r == "You" || r == "Any",
            // "Untap a tapped creature an opponent controls" (Benthic Explorers).
            ("UntapTapped", _) => r == "You" || r == "Opponent",
            _ => r == "You",
        };
        if !right {
            say(format!("a cost {name} paid with {k} {r}"));
        }
    }
    if name == "TapUntapped" && related && !of_player {
        say("a cost of tapping permanents of any player".into());
    }
}

fn target_spec(t: &J, text: &str, say: &mut dyn FnMut(String)) {
    if set(&t["per_player"]) && !mentions(&t["what"], "Iterated") {
        say("targets for each player that don't depend on the player".into());
    }
    if set(&t["condition"])
        && !any(&t["condition"], &|x| {
            x.get("CostPaid").is_some()
                || x.as_str()
                    .is_some_and(|s| s == "CostPaid" || s.contains("cost was paid"))
        })
    {
        say("a target chosen only on a condition other than a paid cost".into());
    }
    if let (Some(min), Some(max)) = (constant(&t["min"]), constant(&t["max"])) {
        if min > max {
            say("at least more targets than at most".into());
        }
    }
    // Each target is dealt or given some of what is divided (CR 601.2d), so that many is the
    // most there can be of "any number".
    if set(&t["divide"])
        && ["among any number of", "to any number of"]
            .iter()
            .any(|w| text.contains(w))
        && (constant(&t["min"]) != Some(0) || t["max"] != t["divide"])
    {
        say("something divided among fewer than any number of targets".into());
    }
    // (They are chosen before any instruction is followed, CR 601.2c.)
    if ["min", "max", "divide"]
        .iter()
        .any(|f| mentions(&t[*f], "Prev"))
    {
        say("as many targets as an instruction did something to".into());
    }
}

/// CR 111.3, 208.1: a token has a power and toughness if it's a creature (or a Vehicle or
/// Spacecraft), and only then.
fn token(s: &J, say: &mut dyn FnMut(String)) {
    let (Some(types), Some(pt)) = (s.get("card_types"), s.get("pt_values")) else {
        return;
    };
    let creature = list(types).iter().any(|t| t == "Creature");
    let vehicle = list(&s["subtypes"])
        .iter()
        .any(|t| t == "Vehicle" || t == "Spacecraft");
    let (p, t) = (set(&s["power"]), set(&s["toughness"]));
    let zero = |f: &str| s[f] == 0;
    let of_its_own = |f: &str| set(&s[f]) && !zero(f);
    if set(pt) && (of_its_own("power") || of_its_own("toughness")) {
        say("an X/X token with another power or toughness".into());
    }
    if mentions(&s["abilities"], "CdaPT") && (of_its_own("power") || of_its_own("toughness")) {
        say("a token with a power or toughness, and an ability that defines it".into());
    }
    if !creature && !vehicle && (p || t) {
        say("a noncreature token with a power or toughness".into());
    }
    if creature && !set(pt) && !(p && t) && !mentions(&s["abilities"], "CdaPT") {
        say("a creature token without a power or toughness".into());
    }
}

/// "That player" before the control change is noted before it (see
/// `oracle/patterns/player_before_control_change.rs`).
fn controller_before(steps: &[J], say: &mut dyn FnMut(String)) {
    const CONTROLLED_BEFORE: i64 = 6617;
    let mut changed = false;
    for s in steps {
        if changed && is(s, "Store").and_then(|s| s["var"].as_i64()) == Some(CONTROLLED_BEFORE) {
            say("the former controller noted after the control change".into());
        }
        changed |= mentions(s, "GainControl");
    }
}

/// "At the beginning of the next combat this turn, gain control of that creature until end of
/// turn. Untap it.": a time named first is also that of the sentences after it (CR 608.2c).
fn later_or_at_once(steps: &[J], text: &str, say: &mut dyn FnMut(String)) {
    let time = ["at the beginning of ", "at end of ", "at the end of "];
    let named_first = |s: &str| time.iter().any(|t| s.starts_with(t));
    let later =
        |e: &J| is(e, "DelayedTrigger").is_some_and(|d| mentions(&d["trigger"], "BeginningOf"));
    if steps
        .windows(2)
        .any(|w| later(&w[0]) && is(&w[1], "DelayedTrigger").is_none())
        && text
            .split(['.', '\n'])
            .skip(1)
            .any(|s| named_first(s.trim_start()))
    {
        say("something done at once, after a later time that the text names first".into());
    }
}

/// "Create a Treasure token if .... Otherwise, you may pay {X}. When you do, ...": what "you
/// do" is the optional instruction; the other alternative isn't asked about (CR 608.2c).
fn asked_of_either(steps: &[J], say: &mut dyn FnMut(String)) {
    fn offers(e: &J) -> bool {
        let last = is(e, "Seq").and_then(|v| list(v).last()).unwrap_or(e);
        ["May", "PayOptional"].iter().any(|o| is(last, o).is_some())
    }
    let asks = |c: &J| c == "PrevHappened" || is(c, "Not").is_some_and(|c| c == "PrevHappened");
    if steps.windows(2).any(|w| {
        is(&w[0], "If").is_some_and(|i| !offers(&i["then"]) && offers(&i["otherwise"]))
            && is(&w[1], "If").is_some_and(|i| asks(&i["cond"]))
    }) {
        say("\"if you do\" of an alternative that offers nothing".into());
    }
}

/// Objects that are two things at once. The comparison ignores "and", so "artifact
/// creatures" (both) and "artifacts and creatures" (either) read alike; whether the types
/// can go together tells most of them apart (the rest is checked in [`words`]).
fn conjunction(all: &[J], path: &Path, text: &str, say: &mut dyn FnMut(String)) {
    fn flat(all: &[J]) -> Vec<J> {
        let inside = |f: &J| is(f, "And").map_or_else(|| vec![f.clone()], |v| flat(list(v)));
        all.iter().flat_map(inside).collect()
    }
    let all = flat(all);
    let types: BTreeSet<&str> = all.iter().filter_map(|f| is(f, "Type")?.as_str()).collect();
    let has = |w: &str| all.iter().any(|f| f == w);
    let in_zone = |z: &str| all.iter().any(|f| is(f, "InZone").is_some_and(|x| x == z));
    let elsewhere = |z: &str| all.iter().any(|f| is(f, "InZone").is_some_and(|x| x != z));
    let spell = has("Spell") || has("SpellOnStack");
    if has("Permanent") && (has("Card") || spell || elsewhere("Battlefield")) {
        say("permanents that are cards in another zone or spells".into());
    }
    if has("Token") && (has("Card") || has("PermanentCard") || spell) {
        say("tokens that are cards or spells (CR 108.2b)".into());
    }
    if has("PermanentCard") && all.iter().any(never_permanent) {
        say("permanent cards that are instants or sorceries (CR 110.4a)".into());
    }
    // ("Cast a spell from among them": one of the cards there.)
    let cast = path
        .iter()
        .any(|p| matches!(*p, "CastCard" | "GrantPlayPermission" | "PlayPermission"));
    if spell && elsewhere("Stack") && !cast {
        say("spells in another zone than the stack".into());
    }
    if types.len() > 1
        && ![
            ["Artifact", "Creature"],
            ["Artifact", "Land"],
            ["Creature", "Enchantment"],
            ["Creature", "Land"],
        ]
        .iter()
        .any(|p| types.iter().eq(p.iter()))
    {
        say(format!("objects that are each of {types:?}"));
    }
    for r in ["ControlledBy", "OwnedBy", "InZone"] {
        let of: BTreeSet<String> = all
            .iter()
            .filter_map(|f| Some(is(f, r)?.to_string()))
            .collect();
        let not = all
            .iter()
            .filter_map(|f| Some(is(is(f, "Not")?, r)?.to_string()));
        if of.len() > 1 || not.into_iter().any(|n| of.contains(&n)) {
            say(format!("objects {r} each of {of:?}, or not"));
        }
    }
    // "An artifact creature and a nonartifact creature": the choice of one kind says all of
    // them, and which one it is.
    for of in all.iter().filter_map(|f| {
        is(f, "Custom")?
            .as_str()?
            .strip_prefix("choice_grammar:one of each:")
    }) {
        let of: J = serde_json::from_str(of).unwrap_or(J::Null);
        let kind = &of["kinds"][of["slot"].as_u64().unwrap_or(0) as usize];
        if !all_of(kind).iter().all(|k| all.contains(k)) {
            say("an object chosen as one kind that is of another".into());
        }
    }
    // "Whenever ~ or another nontoken creature you control enters": the source is said by its
    // name, so the quality is the other one's alone. And it is no other than itself.
    let one_of = |f: &J| is(f, "Or").is_some_and(|v| list(v).iter().any(|x| x == "Source"));
    let whose = |f: &J| ["ControlledBy", "InZone", "OwnedBy"].contains(&variant(f));
    if all.iter().any(one_of) && !all.iter().all(|f| one_of(f) || whose(f)) {
        say("a quality of the source, which the text gives only the others".into());
    }
    if has("Source") && has("Other") {
        say("the source itself, other than itself".into());
    }
    // "Each other creature that shares a color with it" is other than the one just named; only
    // "other than ~" is the source as well. (In a spell the source is no permanent anyway.)
    let named = |f: &J| {
        is(f, "Not").is_some_and(|n| is(n, "In").is_some())
            || is(f, "Custom").is_some_and(|c| c == "other than the attached object")
    };
    if has("Other")
        && all.iter().any(named)
        && path.first() != Some(&"Spell")
        && !text.contains("other than")
    {
        say("other than the source as well as than the one named".into());
    }
    let itself = |f: &J| is(f, "Custom").is_some_and(|c| c == "the source or the object it became");
    let card_in = |f: &J| f == "Card" || is(f, "InZone").or(is(f, "OwnedBy")).is_some();
    let place = |f: &J| card_in(f) || is(f, "Or").is_some_and(|v| list(v).iter().all(card_in));
    let itself = all.iter().any(itself) && {
        if !all.iter().all(|f| itself(f) || place(f)) {
            say("a quality of the source's card, which is said by its name".into());
        }
        true
    };
    let yours = all
        .iter()
        .any(|f| is(f, "OwnedBy").is_some_and(|o| o == "You"));
    if itself
        && (in_zone("Graveyard") || in_zone("Hand"))
        && !yours
        && !["owner's graveyard", "owner's hand"]
            .iter()
            .any(|w| text.contains(w))
    {
        say("the source in the graveyard or hand of a player other than \"you\"".into());
    }
}

/// Whether everything that matches a filter is an instant or a sorcery.
fn never_permanent(f: &J) -> bool {
    match (is(f, "And"), is(f, "Or")) {
        (Some(all), _) => list(all).iter().any(never_permanent),
        (_, Some(any)) => list(any).iter().all(never_permanent),
        _ => is(f, "Type").is_some_and(|t| t == "Instant" || t == "Sorcery"),
    }
}

/// "Vampire creature cards you own that aren't on the battlefield" (Falkenrath Gorger): one
/// alternative for each other zone.
fn every_other_zone(alternatives: &[J], say: &mut dyn FnMut(String)) {
    let zones: BTreeSet<&str> = alternatives
        .iter()
        .filter_map(|a| all_of(a).iter().find_map(|f| is(f, "InZone")?.as_str()))
        .collect();
    // ("In any zone other than the battlefield or the stack": spells are said apart.)
    let all = ["Command", "Exile", "Graveyard", "Hand", "Library"];
    if zones.len() >= 4 && !all.iter().all(|z| zones.contains(z)) {
        say(format!("cards in some other zones, not each: {zones:?}"));
    }
}

/// What a delayed ability refers to of the ability that creates it, in the order of the
/// variables it's noted under (`patterns/triggers_delayed.rs`, `patterns/delayed_grammar.rs`).
const CAPTURED: &[&str] = &[
    "This",
    "TriggerObject",
    "TriggerLki",
    "TriggerOtherObject",
    "TriggerSpell",
    "TriggerPlayer",
];

/// The first of those variables, in each of the two files.
const CAPTURED_FROM: &[i64] = &[200, 6420];

/// Other variables that the source, or an object or player of the event, is noted under, by
/// the patterns that define them.
const NOTED: &[(&str, &[i64])] = &[
    // `DELAYED`, `MOUNT`, `REFERENT`, `RECIPIENT`, and the `RETURNED_BY`s of history_5.rs
    // and triggers_5.rs.
    ("This", &[50, 1728, 6412, 8311, 14561, 43113]),
    ("TriggerObject", &[50]),
    ("TriggerObjects", &[6412]),
    ("TriggerLki", &[51311]),
    // `FIRST` of results_5.rs.
    ("TriggerOtherObject", &[14550]),
    ("TriggerSpell", &[]),
    ("TriggerPlayer", &[]),
    // `FLICKER_HOST`.
    ("AttachedTo", &[50, 52039]),
    ("AllTargets", &[]),
];

/// The source, or an object or player of the event, is noted under the variables kept for
/// that: which of them "it" is, the text doesn't say.
fn noted(s: &J, say: &mut dyn FnMut(String)) {
    let var = s["var"].as_i64().unwrap_or(-1);
    if self::var(&s["sel"]) == Some(var) {
        say("something noted as itself".into());
    }
    let what = variant(&s["sel"]);
    let Some((_, known)) = NOTED.iter().find(|(w, _)| *w == what) else {
        return;
    };
    let captured = CAPTURED_FROM
        .iter()
        .find_map(|from| CAPTURED.get(usize::try_from(var - from).ok()?));
    if captured.map_or(!known.contains(&var), |c| *c != what) {
        say(format!("{what} noted as variable {var}"));
    }
}

// ---------------------------------------------------------------------------------------
// Words the text must have

/// Parts that the text has a word for whenever they are set.
const WORDS: &[(&str, &[&str])] = &[
    ("nonmana", &["mana abilit"]),
    ("optional", &["may", "up to"]),
    ("once_per_turn", &["once", "first"]),
    // ("If you haven't added mana with this ability this turn, ...")
    ("do_once_per_turn", &["once", "haven't"]),
    ("cant_be_countered", &["can't be countered"]),
    ("noted_counters", &["noted"]),
    ("allow_repeat", &["more than once"]),
    ("may_stop", &["you may flip", "stop", "as many times"]),
    ("attacking", &["attack"]),
    ("colored_only", &["reduces only"]),
    ("different_players", &["different player"]),
    (
        "face_down",
        &[
            "face down",
            "face-down",
            "manifest",
            "cloak",
            "morph",
            "disguise",
        ],
    ),
    ("flipped", &["flipped"]),
    ("not_starting_player", &["starting player"]),
    ("transformed", &["transformed", "converted", "meld"]),
    ("combat_only", &["combat", "other abilities"]),
    ("no_regen", &["regenerated"]),
];

/// Where words other than the zone's own name it: "cards that aren't on the battlefield",
/// "cards you own".
const ANYWHERE: &[&str] = &["on the battlefield", "cards you own", "commander's"];

/// The words of the text that a compiled form's words come from, at least one of them for
/// each (a type, a quality, a player, a zone, a duration). Tokens' own abilities aside.
fn said(j: &J, path: &Path, text: &str, out: &mut Vec<String>) {
    if path.contains(&"spec") {
        return;
    }
    // ("Play" isn't said by "player", nor "battle" by "battlefield".)
    let spoken = text.replace("player", "").replace("battlefield", "");
    let mut need = |what: &str, any_of: &[&str], more: &[&str]| {
        if !any_of.iter().chain(more).any(|w| match *w {
            "play" | "battle" => spoken.contains(w),
            w => text.contains(w),
        }) {
            out.push(format!("{what}, which the text doesn't say"));
        }
    };
    if let Some(w) = j.as_str() {
        let any_of: &[&str] = match w {
            "Attacking" => &["attack", "blocked"],
            "Blocking" | "Blocked" | "Unblocked" => &["block"],
            "Tapped" | "Untapped" => &["tap"],
            "Commander" => &["commander"],
            "Spell" | "SpellOnStack" => &["spell", "abilit", "cast", "cop", "play", "stack"],
            "Copy" => &["copy", "copies"],
            "Colorless" => &["colorless", "one or more colors", "{c}"],
            "Monocolored" => &["monocolored"],
            "Multicolored" => &["multicolored"],
            "Enchanted" => &["enchanted"],
            "Equipped" => &["equip"],
            "FaceDown" => &["face down", "face up", "face-down", "face-up"],
            "Historic" => &["historic"],
            "Modified" => &["modified"],
            "DealtDamageThisTurn" => &["damage"],
            // (Not `BatchBy::Other`.)
            "Other" if path.last() != Some(&"per") => &[
                "other",
                "else",
                "remaining",
                "the rest",
                "additional",
                // (CR 701.41a, 702.165a.)
                "support",
                "backup",
                // The object itself can't be what it's used up with: it's no card in a
                // graveyard as it enters, and is sacrificed only once.
                "as ~ enters, exile",
                "sacrifice ~ and",
            ],
            "EnteredThisTurn" => &["enter", "this turn"],
            "DiedThisTurn" => &["die", "graveyard"],
            "Opponent" | "EachOpponent" => &["opponent", "teammate"],
            // (The player chosen, an opponent or not: `PlayerRef::ChosenOpponent`.)
            "ChosenOpponent" => &[
                "opponent",
                "chosen player",
                "choose a player",
                "a player of your choice",
                "a player's graveyard",
                "do all of the above",
                "secretly",
            ],
            _ => return,
        };
        need(w, any_of, &[]);
        return;
    }
    if let Some(t) = is(j, "Type").and_then(J::as_str) {
        let more: &[&str] = match t {
            // ("Blocking" and "with power 4 or greater" are said of creatures.)
            "Creature" => return,
            "Artifact" => &["historic"],
            "Battle" => &["any target", "any other target", "can be protected"],
            "Planeswalker" => &["any target", "any other target"],
            // Lands aren't cast; playing cards is playing lands and casting spells.
            "Land" => &[
                "cast",
                "play",
                "earthbend",
                "plains",
                "island",
                "swamp",
                "mountain",
                "forest",
                "desert",
            ],
            // ("Protection from instants and from sorceries".)
            "Sorcery" => &["sorceries"],
            _ => &[],
        };
        let word = t.to_lowercase();
        need(t, &[&word, "card type", "permanent type"], more);
    }
    if let Some(z) = is(j, "InZone").and_then(J::as_str) {
        let any_of: &[&str] = match z {
            "Stack" => &[
                "spell",
                "stack",
                "abilit",
                "cast",
                "played",
                "from your graveyard",
            ],
            "Exile" => &["exile", "suspended", "ante"],
            "Hand" => &["hand", "discard", "draw", "reveal"],
            "Library" => &["librar", "reveal", "explore", "mill"],
            "Graveyard" => &[
                "graveyard",
                "die",
                "mill",
                "sacrificed",
                "discard",
                "destroy",
                "above",
            ],
            "Command" => &["command", "emblem", "dungeon"],
            _ => return,
        };
        need(z, any_of, ANYWHERE);
    }
    if let Some(d) = j.get("duration").and_then(J::as_str) {
        let any_of: &[&str] = match d {
            // (Terms of what an ability does at once: "and mana of any type can be spent to
            // cast that spell", "prevent X of that damage".)
            "EndOfTurn" => &["turn", "backup", "damage", "spend", "spent"],
            "EndOfCombat" => &["combat"],
            "UntilYourNextTurn" => &["next turn"],
            "WhileSourceOnBattlefield" => {
                &["for as long as", "until", "remains", "end this effect"]
            }
            _ => return,
        };
        need(d, any_of, &[]);
    }
}

fn words(j: &J, path: &Path, text: &str, out: &mut Vec<String>) {
    said(j, path, text, out);
    if j == "Token" && !text.contains("token") {
        out.push("a token, which the text doesn't say".into());
    }
    if j == "NotYou"
        && text.contains("opponent")
        && !["you don", "other player", "another opponent"]
            .iter()
            .any(|w| text.contains(w))
    {
        out.push("a player other than \"you\", for an opponent".into());
    }
    if path.ends_with(&["Triggered", "limit"])
        && !j.is_null()
        && !["once", "twice"].iter().any(|w| has_word(text, w))
    {
        out.push("a trigger that triggers only so often, which the text doesn't say".into());
    }
    if j == "Ne"
        && !["aren't equal", "becomes", "lowest", "other than"]
            .iter()
            .any(|w| text.contains(w))
    {
        out.push("another number than one that the text says".into());
    }
    let J::Object(m) = j else {
        return;
    };
    if m.get("random") == Some(&J::Bool(true))
        && !text.replace("in a random order", "").contains("random")
    {
        out.push("random, which the text doesn't say".into());
    }
    for (field, any_of) in WORDS {
        if m.get(*field) == Some(&J::Bool(true)) && !any_of.iter().any(|w| text.contains(w)) {
            out.push(format!("{field}, which the text doesn't say"));
        }
    }
    if m.contains_key("per_player")
        && m.get("divide").is_some_and(set)
        && !["divided", "distribut"].iter().any(|w| text.contains(w))
    {
        out.push("something divided among targets, which the text doesn't say".into());
    }
    let yours = text.replace("you choose", "");
    if m.contains_key("per_player")
        && (m.get("chosen_by").is_some_and(set) || m.get("chosen_by_opponent").is_some_and(set))
        && !yours.contains("choos")
        && !yours.contains("choice")
    {
        out.push("targets chosen by another player, which the text doesn't say".into());
    }
    if m.contains_key("per_player")
        && m.get("divide").is_some_and(set)
        && constant(&m["max"]) == Some(1)
    {
        out.push("something divided among one target".into());
    }
    if let Some([level, op, n]) = is(j, "Compare").map(list) {
        // "Level 2" and the abilities under it (CR 717.2a).
        if level == "ClassLevel" && op == "Ge" {
            let n = constant(n).unwrap_or(-1);
            if !text.contains(&format!("level {n}")) {
                out.push("another level than the text's".into());
            }
        }
    }
    // "As long as X, A and B": the condition is both parts'. (Where ~ is, is the zone that
    // the ability functions in.)
    let where_it_is = [
        "as long as ~ is on ",
        "as long as ~ is in ",
        "as long as ~ isn't on ",
        "as long as ~ isn't in ",
    ];
    if is(j, "Static").is_some_and(|s| {
        s.get("condition").is_some_and(J::is_null) && is(&s["effect"], "Custom").is_none()
    }) && text.starts_with("as long as ")
        && !where_it_is.iter().any(|w| text.starts_with(w))
        && !text.contains(". ")
        && !path.contains(&"AddAbility")
    {
        out.push("a static ability without the text's condition".into());
    }
    if is(j, "DelayedTrigger").is_some_and(|d| d["once"] == true)
        && !["when", "next", "first"].iter().any(|w| has_word(text, w))
        && !["at end of combat", "at the beginning", "at the end"]
            .iter()
            .any(|w| text.contains(w))
    {
        out.push("a delayed trigger that triggers once, where the text says \"whenever\"".into());
    }
    let of_kind = |x: &J, k: &str| x.get(k).is_some();
    if is(j, "And").is_some_and(|v| list(v).iter().filter(|x| of_kind(x, "Color")).count() > 1)
        && !text.contains("both")
        && !text.contains("all colors")
    {
        out.push("something that has two colors, which the text doesn't say".into());
    }
    if let Some(v) = is(j, "Or") {
        let kinds = ["Type", "Supertype", "Subtype", "Color"];
        let n = kinds
            .iter()
            .filter(|k| list(v).iter().any(|x| of_kind(x, k)))
            .count();
        if n > 1 && !["or", "and"].iter().any(|w| has_word(text, w)) {
            out.push("one quality or another, which the text doesn't say".into());
        }
    }
    if let Some(c) = is(j, "CostModifier") {
        let says_you = [
            "you activate ",
            "you cast ",
            "you may cast ",
            "you may pay ",
        ]
        .iter()
        .any(|w| text.contains(w));
        if c["who"] != "You" && says_you && !text.contains("opponent") {
            out.push("another player's costs, where the text says \"you\"".into());
        }
        // ("Spells with the chosen name cost {1} less to cast this turn": for each player that
        // the effect is given to.)
        let given = path.contains(&"AddPlayerEffect");
        if c["who"] == "You" && c["applies_to"] != "ThisSpell" && !given && !text.contains("you") {
            out.push("your costs, where the text says nothing of \"you\"".into());
        }
        if c["who"] != "You" && given {
            out.push("the costs of others than the player the effect is given to".into());
        }
    }
    if is(j, "Sacrifice").is_some_and(|s| {
        relations(&s["filter"]).any(|(k, p)| k == "ControlledBy" && p != "You" && p != "Iterated")
    }) {
        out.push("a player who sacrifices what another controls (CR 701.21a)".into());
    }
    // "If ..., you choose the permanents for each player instead": nothing else is another.
    if let Some(c) = is(j, "If") {
        let kept = |of: &str| found(&c[of], "KeepAndSacrificeRest");
        if let ([a], [b]) = (kept("then").as_slice(), kept("otherwise").as_slice()) {
            if a != b && text.matches("sacrifice").count() == 1 {
                out.push("another instruction than the one said once".into());
            }
        }
    }
    if let Some(k) = is(j, "KeepAndSacrificeRest")
        .and_then(|k| k.get("keep"))
        .map(list)
    {
        let types: Vec<&str> = k.iter().filter_map(|t| is(t, "Type")?.as_str()).collect();
        let named = text.contains(" from among ") && types.len() == k.len();
        if let (Some((one_of_each, _)), true) = (text.split_once("sacrifice"), named) {
            for t in [
                "Artifact",
                "Creature",
                "Enchantment",
                "Land",
                "Planeswalker",
            ] {
                let said = has_word(one_of_each, &t.to_lowercase());
                if said != types.contains(&t) {
                    out.push(format!("one {t} kept or not, against the text"));
                }
            }
        }
    }
    if let Some(t) = m.get("targets").map(list) {
        for (i, t) in t.iter().enumerate() {
            let here = t["text"].as_str().unwrap_or("").to_lowercase();
            let apart = !list(&t["distinct_from"]).is_empty();
            if ["other target", "another target"]
                .iter()
                .any(|w| here.contains(w))
                && !apart
                && !["Other", "Not", "NotYou"]
                    .iter()
                    .any(|n| mentions(&t["what"], n))
                || i > 0 && !apart && here.contains("any other target")
            {
                out.push("another target that can be the same".into());
            }
        }
    }
    if let Some(t) = m.get("targets").map(list).filter(|t| t.len() > 1) {
        let other = |t: &J| !list(&t["distinct_from"]).is_empty() || mentions(&t["what"], "Other");
        if text.contains("other target") && !t.iter().any(other) {
            out.push("another target that can be the same".into());
        }
    }
    if let Some(p) = is(j, "PlayPermission").or(is(j, "GrantPlayPermission")) {
        if p.get("spells") == Some(&J::Bool(false)) && has_word(text, "cast") && !lands_played(text)
        {
            out.push("a permission to play lands, where the text says \"cast\"".into());
        }
    }
    if let Some(f) = is(j, "FlipCoins") {
        // A flip is called, and won or lost, unless only heads or tails matter (CR 705.2).
        let says = |l: &[&str]| l.iter().any(|w| has_word(text, w));
        let won = says(&["win", "won", "lose", "lost", "call"]);
        let side = says(&["heads", "tails"]);
        if f["call"] != true && !side || f["call"] == true && side && !won {
            out.push("a coin called or not, against the text".into());
        }
        // "Flip a coin until you lose a flip", "... or choose to stop flipping", "... X
        // times or until you lose a flip": each says when to stop, not how many coins.
        let has = |k: &str| f.get(k).is_some_and(set);
        let until = has("until_lose");
        if !until && (has("max_flips") || has("may_stop"))
            || until && constant(&f["count"]) != Some(1)
            || has("max_flips") && has("may_stop")
        {
            out.push("another end of the flips than the text's".into());
        }
    }
    // "Search your library and/or graveyard": either is enough.
    if let Some(s) = is(j, "SearchCards") {
        let optional = text.split("and/or ").skip(1).any(|r| {
            let r = r.strip_prefix("your ").unwrap_or(r);
            let r = r.strip_prefix("their ").unwrap_or(r);
            ["graveyard", "hand", "library", "outside"]
                .iter()
                .any(|z| r.starts_with(z))
        });
        if (s["zones_optional"] == true) != optional {
            out.push("each zone searched or some of them, against the text".into());
        }
    }
    if let Some(c) = is(j, "GainControl") {
        let this_turn = |s: &str| s.contains("until end of turn") || s.contains("this turn");
        if ["EndOfTurn", "ThisTurn"].contains(&variant(&c["duration"]))
            && !text
                .split(['.', '\n'])
                .any(|s| s.contains("control") && this_turn(s))
        {
            out.push("control for a turn, which the text doesn't say".into());
        }
    }
    // "Boast — ...", "Forecast — ...": the word says when and how often (CR 702.142a,
    // 702.57b; once each turn for boast is `kw/boast.rs`'s).
    if let Some(a) = is(j, "Activated") {
        let boast = set(&a["condition"]) && !set(&a["max_per_turn"]);
        let forecast = a["max_per_turn"] == 1 && a["timing"] == "YourUpkeep";
        if text.starts_with("boast —") && !boast || text.starts_with("forecast —") && !forecast
        {
            out.push("a boast or forecast ability without its restrictions".into());
        }
    }
    if is(j, "SelMatches").is_some_and(|s| s[1] == "AttackedThisTurn" && s[0] != "This")
        && text.starts_with("boast —")
    {
        out.push("boast of another creature".into());
    }
    if text.starts_with("boast —") && is(j, "Not").is_some_and(|n| n == "AttackedThisTurn") {
        out.push("boast of a creature that didn't attack".into());
    }
    if let Some(p) = is(j, "PlayPermission") {
        if p["spells"] == false && text.contains("play cards") {
            out.push("a permission to play only lands, which the text doesn't say".into());
        }
        let play = text.split("play ").skip(1).any(|r| !of_lands(r));
        if p["spells"] == true && !play && !has_word(text, "cast") {
            out.push("a permission to cast spells, which the text doesn't say".into());
        }
    }
    if let Some(g) = is(j, "ShareCardTypeAmong") {
        if !list(g)
            .iter()
            .filter_map(J::as_str)
            .all(|t| text.contains(&t.to_lowercase()))
        {
            out.push("a type to share that the text doesn't say".into());
        }
        if list(g)
            .iter()
            .filter_map(J::as_str)
            .collect::<BTreeSet<_>>()
            .len()
            < 2
        {
            out.push("one type to share, of several".into());
        }
    }
    // "Then discards two cards": somebody else does (`AsPlayer`: for whom "you" is that
    // player).
    for (e, verb) in [
        ("Discard", "discard"),
        ("Draw", "draw"),
        ("GainLife", "gain"),
        ("LoseLife", "lose"),
        ("Mill", "mill"),
    ] {
        if is(j, e).is_some_and(|x| x["who"] == "You")
            && !["AddAbility", "AsPlayer", "spec"]
                .iter()
                .any(|p| path.contains(p))
            && !text.contains("life total")
            && has_word(text, &format!("{verb}s"))
            && !has_word(text, verb)
            && !text.contains("then draw")
        {
            out.push(format!(
                "you {verb}, where the text says that a player {verb}s"
            ));
        }
    }
    // "Attacking red creatures get +2/+0 and attacking white creatures get +0/+2 until end
    // of turn": how long each of them lasts.
    if LASTING
        .iter()
        .any(|e| is(j, e).is_some_and(|x| x["duration"] == "Permanent"))
        && !path.contains(&"AddAbility")
        && !lasts_for_good(text)
    {
        out.push("a permanent change, where the text says until when it lasts".into());
    }
    // "Creatures your opponents control block this turn if able".
    if is(j, "AddRestriction").is_some_and(|x| x["duration"] == "Permanent")
        && (text.contains("this turn") || text.contains("until end of turn"))
    {
        out.push("a permanent restriction, where the text says \"this turn\"".into());
    }
    // ("The next time a creature would deal damage to you this turn, prevent all but 1 of
    // that damage" is one event's.)
    if is(j, "AddReplacement").is_some_and(|r| r["uses"] == 1)
        && text.contains("prevent all")
        && !text.contains("the next time")
    {
        out.push("a prevention of \"all\" damage, once".into());
    }
    if is(j, "CantAttackPlayer").is_some_and(|c| c["battles"] == false)
        && text.contains("defending player")
    {
        out.push("a restriction by defending player that leaves out battles".into());
    }
    // "When you do" asks whether it was done, unless zero is enough ("tap any number of
    // untapped creatures you control": rulings on Teferi Akosa of Zhalfir and Yotia
    // Declares War).
    if is(j, "Seq").is_some_and(|v| list(v).iter().any(|e| is(e, "Reflexive").is_some()))
        && text.contains("when you do,")
        && !text.contains("any number")
    {
        out.push("\"when you do\" whether or not it was done".into());
    }
    // "A token that's a copy of that card, except it's a 3/3 black Wraith": no other type.
    if let Some(mods) = is(j, "CreateTokenCopy")
        .and_then(|c| c.get("mods"))
        .map(list)
    {
        if mods.iter().any(|x| is(x, "AddSubtypes").is_some())
            && mods.iter().any(|x| is(x, "SetPT").is_some())
            && !mods.iter().any(|x| x == "RemoveAllCreatureTypes")
            && !text.contains("in addition")
        {
            out.push("creature types added to a copy, not \"in addition to\" others".into());
        }
    }
    // "Becomes a Construct artifact creature" replaces its creature types (CR 205.1b).
    for mods in m.values().map(list) {
        let creature =
            |x: &J| is(x, "AddTypes").is_some_and(|t| list(t).iter().any(|t| t == "Creature"));
        if mods.iter().any(creature)
            && mods.iter().any(|x| is(x, "AddSubtypes").is_some())
            && !mods.iter().any(|x| x == "RemoveAllCreatureTypes")
            && !text.contains("in addition")
            && !text.contains("still")
        {
            out.push("creature types added, not \"in addition to\" others".into());
        }
    }
    if let Some(e) = is(j, "Exile").filter(|e| e.get("filter").is_some()) {
        // (In the cost itself, not in "spend this mana only to cast creature spells".)
        let cost = text.split(':').next().unwrap_or(text);
        if e["zone"] == "Stack" && !cost.contains("spell") {
            out.push("a cost of exiling a spell, which the text doesn't say".into());
        }
    }
    if let Some(c) = is(j, "Choose") {
        if relations(&c["filter"]).any(|(_, z)| z == "Stack") && !text.contains("spell") {
            out.push("a spell chosen, which the text doesn't say".into());
        }
    }
    if let Some(f) = is(j, "All") {
        if relations(f).any(|(_, z)| z == "Stack")
            && !["spell", "stack", "abilit"]
                .iter()
                .any(|w| text.contains(w))
        {
            out.push("objects on the stack, which the text doesn't say".into());
        }
    }
    either_or_both(j, text, out);
    // "A nonland card exiled this way" isn't one on the battlefield (Author of Shadows),
    // "a card named ~ in exile, ..., and on the battlefield" is (Hedron Alignment), and so is
    // "a creature card you put onto the battlefield this way".
    if let Some(v) = is(j, "And").map(list) {
        if v.iter().any(|f| f == "Card")
            && relations(j).any(|(k, z)| k == "InZone" && z == "Battlefield")
            && !["on the battlefield", "onto the battlefield this way"]
                .iter()
                .any(|w| text.contains(w))
        {
            out.push("cards on the battlefield, which are permanents".into());
        }
    }
    // "Exile a card from your graveyard" as a cost.
    if let Some(e) = is(j, "Exile").filter(|e| e.get("filter").is_some()) {
        if e["zone"] == "Graveyard"
            && text.contains("from your graveyard")
            && relations(&e["filter"]).all(|(k, _)| k == "InZone")
        {
            out.push("a cost paid from any graveyard".into());
        }
    }
    // "Eldrazi Spawn creature": both types, one after the other.
    if let Some(v) = is(j, "And") {
        let subtypes: BTreeSet<String> = list(v)
            .iter()
            .filter_map(|f| Some(is(f, "Subtype")?.as_str()?.to_lowercase()))
            .collect();
        let adjacent = |a: &String, b: &String| {
            a != b && {
                // (Of the second only a beginning: "Human Werewolves".)
                let b = &b[..b.len().saturating_sub(1)];
                text.contains(&format!("{a} {b}"))
            }
        };
        if subtypes.len() > 1
            && !subtypes
                .iter()
                .any(|a| subtypes.iter().any(|b| adjacent(a, b)))
        {
            out.push(format!("objects that are each of {subtypes:?}"));
        }
    }
}

/// Whether what follows "play" is lands ("play lands", "play an additional land", "play up
/// to two lands").
fn of_lands(played: &str) -> bool {
    [
        "land",
        "a land",
        "additional",
        "an additional",
        "one additional",
        "up to",
    ]
    .iter()
    .any(|l| played.starts_with(l))
}

/// Whether the text says that lands are played ("play a land and cast ... from among them").
fn lands_played(text: &str) -> bool {
    text.split("play ").skip(1).any(of_lands)
}

fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|w| w == word)
}

/// Whether the text says that other objects than the ability's own enter.
fn others_enter(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(2).any(|w| {
        let enters = w[1].trim_end_matches(|c: char| !c.is_alphabetic());
        matches!(enters, "enter" | "enters") && !matches!(w[0], "~" | "it" | "he" | "she")
    })
}

/// Changes that last until the time their sentence says or, if it says none, until the end
/// of the game (CR 611.2a).
const LASTING: &[&str] = &[
    "AddPlayerEffect",
    "BecomeCopy",
    "ExchangeControl",
    "GainControl",
    "Modify",
];

/// Whether a sentence speaks of a change and not until when it lasts, or none says until
/// when anything lasts.
fn lasts_for_good(text: &str) -> bool {
    const CHANGES: &[&str] = &[
        "are", "become", "becomes", "doesn", "don", "exchange", "gain", "gains", "get", "gets",
        "has", "have", "is", "lose", "loses", "may", "skip", "skips", "would",
    ];
    // (A quoted ability's sentences are its own.)
    let said = text.split('"').step_by(2).collect::<Vec<_>>().join("");
    let said = said.replace(". ", "\n");
    let until = |s: &str| ["until ", "as long as"].iter().any(|w| s.contains(w));
    let mut sentences = said.split(['\n', '•', '—']);
    !until(&said) || sentences.any(|s| !until(s) && CHANGES.iter().any(|w| has_word(s, w)))
}

/// "Vehicles and/or creatures" are one or the other, "Vehicle creatures" both, though the
/// comparison ignores "and" and "or": which of them the text says.
fn either_or_both(j: &J, text: &str, out: &mut Vec<String>) {
    let (both, all) = match variant(j) {
        "And" => (true, list(&j["And"])),
        "Or" => (false, list(&j["Or"])),
        _ => return,
    };
    let word = |f: &J| match f.as_str() {
        Some("Spell") if !both => Some("spell".to_string()),
        Some("Card") if !both => Some("card".to_string()),
        Some("Permanent") if !both => Some("permanent".to_string()),
        Some("Token") if !both => Some("token".to_string()),
        _ => ["Color", "Subtype", "Supertype", "Type"]
            .iter()
            .find_map(|k| Some(is(f, k)?.as_str()?.to_lowercase())),
    };
    let words: Vec<String> = all.iter().filter_map(word).collect();
    let tokens: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | ':' | '"' | '(' | ')' | '—'))
        .filter(|t| !t.is_empty())
        .collect();
    let kind = |t: &str, w: &str| {
        let t = t.trim_end_matches(',');
        t == w || t.strip_suffix('s') == Some(w) || t.strip_suffix("es") == Some(w)
    };
    // (Not the "or" of "two or more".)
    let joins = |i: usize| {
        matches!(tokens.get(i), Some(&("and" | "or" | "and/or")))
            && !matches!(
                tokens.get(i + 1),
                Some(&("fewer" | "greater" | "less" | "more"))
            )
    };
    // "A b": one after the other. "A and b", "a, b, or c": in a list.
    let adjacent = |a: &str, b: &str| tokens.windows(2).any(|t| t[0] == a && kind(t[1], b));
    // (But "both a and b".)
    let listed = |a: &str, b: &str| {
        (0..tokens.len()).any(|i| {
            let next = |n: usize| tokens.get(i + n).copied().unwrap_or("");
            kind(tokens[i], a)
                && (i == 0 || tokens[i - 1] != "both")
                && joins(i + 1)
                && (kind(next(2), b) || matches!(next(2), "a" | "an") && kind(next(3), b))
        })
    };
    // (Another comma, "and" or "or" soon after one: "creatures, put a counter on" is no list.)
    let goes_on =
        |i: usize| (i + 1..tokens.len().min(i + 6)).any(|k| tokens[k].ends_with(',') || joins(k));
    let in_list = |a: &str| {
        (0..tokens.len()).any(|i| {
            kind(tokens[i], a)
                && (tokens[i].ends_with(',') && goes_on(i)
                    || joins(i + 1)
                    || i > 0 && joins(i - 1)
                    || i > 1 && joins(i - 2))
        })
    };
    let alone = |b: &str| {
        (1..tokens.len()).any(|i| {
            kind(tokens[i], b)
                && (tokens[i - 1].ends_with(',')
                    || joins(i - 1)
                    || [
                        "a", "all", "an", "another", "any", "each", "of", "other", "target",
                        "that", "the",
                    ]
                    .contains(&tokens[i - 1]))
        })
    };
    for (i, a) in words.iter().enumerate() {
        for b in words[i + 1..].iter().filter(|b| *b != a) {
            let next_to = adjacent(a, b) || adjacent(b, a);
            if both && !next_to && (listed(a, b) || listed(b, a)) {
                out.push(format!("objects that are both {a} and {b}, for either"));
            }
            if !both && next_to && !in_list(a) && !in_list(b) {
                out.push(format!("objects that are {a} or {b}, for both"));
            }
            // "Merfolk spells and Wizard spells": "spells" is never said by itself.
            let bare = |b: &str| matches!(b, "card" | "permanent" | "spell" | "token");
            if !both && next_to && [a, b].iter().any(|b| bare(b) && !alone(b)) {
                out.push(format!("objects that are {a} or {b}, for both"));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// What "it", "they" and "that player" can stand for

/// What an instruction can refer to where it stands.
#[derive(Clone)]
struct Scope {
    /// The roles of the event it answers (`None`: any, in the description of an event).
    roles: Option<BTreeSet<&'static str>>,
    /// How many targets there are.
    targets: usize,
    /// Whether something goes through players (`PlayerRef::Iterated`).
    iterated: bool,
}

const ROLES: &[&str] = &[
    "AttackingPlayer",
    "Defending",
    "DefendingPlayer",
    "TriggerLki",
    "TriggerObject",
    "TriggerObjects",
    "TriggerOtherObject",
    "TriggerPlayer",
    "TriggerSpell",
    "TriggerSpellTargets",
];

/// Among the roles: the event is a hook's, whose roles aren't known.
const OF_A_HOOK: &str = "Custom";

/// Among the roles: the event has an amount.
const AMOUNT: &str = "EventAmount";

/// The events that have an amount ("that much", "that many"; `triggers.rs`), each for itself.
/// So has every event of several objects at once ([`TriggerCond::Batched`]).
///
/// [`TriggerCond::Batched`]: crate::ability::TriggerCond::Batched
const HAVE_AN_AMOUNT: &[&str] = &[
    "Attacks",
    "CounterThreshold",
    "CountersPut",
    "CountersPutBy",
    "CountersRemoved",
    "Custom",
    "Cycled",
    "DealsDamage",
    "DealtExcessDamage",
    "Draws",
    "Expend",
    "FlipCoin",
    "GainsLife",
    "IsDealtDamage",
    "LosesLife",
    "ManaAbilityResolves",
    "Mills",
    "PlayerAction",
    "PlayerAttacked",
    "PlayerAttacks",
    "PlayerAttacksPlayer",
    "PlayerAttacksRecipient",
    "PlayerAttacksWith",
    "PlayerDealtDamage",
    "RollDie",
    "TappedForMana",
    "TappedForManaOfType",
];

/// Descriptions of events, whose objects and players are their own.
const DESCRIBES_AN_EVENT: &[&str] = &[
    "AddManaWithSpentTrigger",
    "AddReplacement",
    "CostModifier",
    "Custom",
    "EventsDuring",
    "EventsThisTurn",
    "History",
    "OpeningHand",
    "PreventAndThen",
    "PreventDamage",
    "Replacement",
    // (Of `SelfReplace`.)
    "replacement",
];

/// What goes through players.
const GOES_THROUGH_PLAYERS: &[&str] = &[
    "CountPlayers",
    "Each",
    "EachPlayer",
    "EventsDuring",
    "EventsThisTurn",
    "Extreme",
    "ForEachPlayer",
    "History",
    "InTurnOrder",
    "OverPlayers",
    "XOneOf",
];

/// The events a trigger condition is about.
fn events(t: &J, out: &mut BTreeSet<String>) {
    let name = variant(t);
    let inner = t.get(name).unwrap_or(t);
    match name {
        "AnyOf" => list(inner).iter().for_each(|x| events(x, out)),
        "Where" => events(&inner["trigger"], out),
        "Batched" | "Noncombat" | "FirstTimeEachTurn" | "ThisTurn" | "UntilYourNextTurn"
        | "ForRestOfGame" | "ForAsLongAs" | "ThisCombat" => {
            if name == "Batched" {
                out.insert(name.into());
            }
            let x = inner.get(0).unwrap_or(inner);
            events(x.get("trigger").unwrap_or(x), out);
        }
        // Lore counters put on the Saga (CR 715.2b): no other object, and no player's doing.
        "Custom" if inner.as_str().is_some_and(|n| n.starts_with("chapter:")) => {
            out.insert("Chapter".into());
        }
        _ => {
            out.insert(name.into());
        }
    }
}

/// The roles there are in the event of a trigger condition (`triggers.rs`, `EventInfo`).
fn roles_of(trigger: &J) -> BTreeSet<&'static str> {
    let mut names = BTreeSet::new();
    events(trigger, &mut names);
    let batched = names.remove("Batched");
    let has = |l: &[&str]| names.iter().any(|n| l.contains(&n.as_str()));
    let other_than = |l: &[&str]| names.iter().any(|n| !l.contains(&n.as_str()));
    let mut r = BTreeSet::new();
    // (Of a spell cast: its mana value, which the text then speaks of.)
    let spells_value = has(&["CastSpell"]) && mentions(trigger, "ManaValue");
    if batched || spells_value || has(HAVE_AN_AMOUNT) {
        r.insert(AMOUNT);
    }
    if has(&["Custom"]) {
        r.insert(OF_A_HOOK);
    }
    if has(&[
        "AbilityActivated",
        "AbilityTriggered",
        "BecomesTarget",
        "CastSpell",
        "CounteredBy",
        "Custom",
        "ManaAbilityResolves",
        "NthSpellCast",
        "SpellCopied",
        "SpellCountered",
    ]) {
        r.extend(["TriggerSpell", "TriggerSpellTargets"]);
    }
    if batched
        || has(&[
            "AttackDifferentPlayers",
            "Custom",
            "Mills",
            "PlayerAttacked",
            "PlayerAttacks",
            "PlayerAttacksPlayer",
            "PlayerAttacksRecipient",
            "PlayerAttacksWith",
        ])
    {
        r.insert("TriggerObjects");
    }
    if has(&[
        "AbilityTriggered",
        "AttachChanged",
        "BecomesUnattached",
        "BlockedByCreature",
        "BlocksCreature",
        "CounteredBy",
        "CountersPutBy",
        "Custom",
        "DealsDamage",
        "DealtExcessDamage",
        "DestroyedBy",
        "IsDealtDamage",
        "PlayerDealtDamage",
    ]) {
        r.insert("TriggerOtherObject");
    }
    if other_than(&[
        "BeginningOf",
        "Chapter",
        "CommitCrime",
        "DayNightChanges",
        "Expend",
        "FlipCoin",
        "GainsLife",
        "LosesLife",
        "PlayerAttacked",
        "PlayerAttacks",
        "PlayerAttacksWith",
        "PlayerLoses",
        "RollDie",
        "Searched",
        "State",
    ]) {
        r.extend(["TriggerObject", "TriggerLki"]);
    }
    if has(&[
        "AttackDifferentPlayers",
        "Attacks",
        "AttacksAlone",
        "AttacksPlayerAlone",
        "AttacksRecipient",
        "AttacksUnblocked",
        "BecomesBlocked",
        "BlockedByCreature",
        "BlockedByN",
        "Blocks",
        "BlocksCreature",
        "Custom",
        "DealsDamage",
        "PlayerAttacks",
        "PlayerAttacksPlayer",
        "PlayerAttacksRecipient",
        "PlayerAttacksWith",
        "State",
        "StateOf",
    ]) {
        r.extend(["Defending", "DefendingPlayer"]);
    }
    if has(&[
        "Attacks",
        "AttacksRecipient",
        "Custom",
        "DealsDamage",
        "IsAttacked",
        "IsDealtDamage",
        "PlayerAttacked",
        "PlayerAttacks",
        "PlayerAttacksPlayer",
        "PlayerAttacksRecipient",
        "PlayerAttacksWith",
        "PlayerDealtDamage",
    ]) {
        r.insert("AttackingPlayer");
    }
    if other_than(&[
        "AttachChanged",
        "AttacksAlone",
        "BecomesBlocked",
        "BecomesTapped",
        "BecomesUnattached",
        "BecomesUntapped",
        "BlockedByCreature",
        "BlockedByN",
        "Blocks",
        "BlocksCreature",
        "BlocksOrBecomesBlocked",
        "Chapter",
        "CountersPut",
        "Dies",
        "EntersBattlefield",
        "IsDealtDamage",
        "LeavesBattlefield",
        "State",
        "StateOf",
        "Transforms",
        "TurnedFaceUp",
        "ZoneChange",
    ]) {
        r.insert("TriggerPlayer");
    }
    r
}

impl Scope {
    fn of(kind: &J) -> Scope {
        Scope {
            roles: Some(if variant(kind) == "Triggered" {
                BTreeSet::new()
            } else {
                BTreeSet::from(["Defending", "DefendingPlayer"])
            }),
            targets: 0,
            iterated: false,
        }
    }

    fn event() -> Scope {
        Scope {
            roles: None,
            targets: usize::MAX,
            iterated: true,
        }
    }
}

struct Roles<'a> {
    out: &'a mut Vec<String>,
}

impl Roles<'_> {
    fn go(&mut self, j: &J, scope: &Scope) {
        match j {
            J::Object(m) => {
                if let (Some(t), true) = (m.get("trigger"), m.contains_key("body")) {
                    // A triggered ability: what the event adds (a delayed one keeps what the
                    // ability that created it had).
                    let mut inside = scope.clone();
                    if let Some(r) = &mut inside.roles {
                        r.extend(roles_of(t));
                    }
                    self.go(t, &Scope::event());
                    m.iter()
                        .filter(|(k, _)| *k != "trigger")
                        .for_each(|(_, v)| self.go(v, &inside));
                    return;
                }
                if let (Some(J::Array(t)), Some(effect)) = (m.get("targets"), m.get("effect")) {
                    self.targets(j, t, effect);
                    let mut inside = scope.clone();
                    if !t.is_empty() {
                        inside.targets = inside.targets.max(t.len());
                    }
                    for (k, v) in m {
                        if k == "targets" {
                            let mut s = inside.clone();
                            s.targets = usize::MAX;
                            self.go(v, &s);
                        } else {
                            self.go(v, &inside);
                        }
                    }
                    return;
                }
                let mut here = scope.clone();
                here.iterated |= m.get("per_player").is_some_and(set)
                    || m.get("who").is_some_and(|w| set(w) && w != "You");
                for (k, v) in m {
                    if k == "Target" && v.is_u64() {
                        if v.as_u64().unwrap_or(0) as usize >= here.targets {
                            self.out.push("a target the ability doesn't have".into());
                        }
                        continue;
                    }
                    if let ("Custom", Some(name)) = (k.as_str(), v.as_str()) {
                        parameters_of(name).iter().for_each(|x| self.go(x, &here));
                    }
                    // An ability given to an object, or a token's.
                    if k == "kind"
                        && matches!(variant(v), "Triggered" | "Activated" | "Static" | "Spell")
                    {
                        self.go(v, &Scope::of(&J::Null));
                    } else if DESCRIBES_AN_EVENT.contains(&k.as_str()) {
                        self.go(v, &Scope::event());
                    } else if k == "own_cost_changes" {
                        // "Costs {1} less to activate if it targets a creature with ...".
                        let mut s = Scope::event();
                        s.targets = list(&j["body"]["targets"]).len();
                        self.go(v, &s);
                    } else if k == "Reflexive" {
                        // ("When you do": as much as was done.)
                        let mut s = here.clone();
                        s.roles.iter_mut().for_each(|r| {
                            r.insert(AMOUNT);
                        });
                        self.go(v, &s);
                    } else if let ("PlayerMatches", Some([who, what])) =
                        (k.as_str(), v.as_array().map(Vec::as_slice))
                    {
                        // Only what is asked of the player goes through players.
                        self.go(who, &here);
                        let mut s = here.clone();
                        s.iterated = true;
                        self.go(what, &s);
                    } else {
                        let mut s = here.clone();
                        s.iterated |= GOES_THROUGH_PLAYERS.contains(&k.as_str());
                        self.go(v, &s);
                    }
                }
            }
            J::Array(v) => v.iter().for_each(|x| self.go(x, scope)),
            J::String(s) => {
                if s == "AllTargets" && scope.targets == 0 {
                    self.out.push("a target the ability doesn't have".into());
                }
                if s == "Iterated" && !scope.iterated {
                    self.out.push("one of several players, of none".into());
                }
                if s == "EventAmount" && scope.roles.as_ref().is_some_and(|r| !r.contains(AMOUNT)) {
                    self.out.push("the amount of an event, of none".into());
                }
                // "That player" is the event's, which isn't always the active one.
                if s == "ActivePlayer"
                    && scope
                        .roles
                        .as_ref()
                        .is_some_and(|r| r.contains("TriggerPlayer") && !r.contains(OF_A_HOOK))
                {
                    self.out
                        .push("the active player for \"that player\"".into());
                }
                if let (Some(r), true) = (&scope.roles, ROLES.contains(&s.as_str())) {
                    if !r.contains(s.as_str()) {
                        self.out.push(format!("{s}, which the event doesn't have"));
                    }
                }
            }
            _ => {}
        }
    }

    /// Each target is used by the instructions (or by another target's description or
    /// number).
    fn targets(&mut self, body: &J, targets: &[J], effect: &J) {
        for (i, t) in targets.iter().enumerate() {
            let from = list(&t["distinct_from"]);
            if from.iter().any(|d| d.as_u64() >= Some(i as u64)) {
                self.out
                    .push("a target other than itself or a later one".into());
            }
            // "Another target creature with lesser power": than one chosen before it.
            let later = |x: &J| {
                ["Target", "TargetOrController"]
                    .iter()
                    .any(|k| x.get(*k).and_then(J::as_u64) >= Some(i as u64))
            };
            if any(&t["what"], &later) || t["related_to"][0].as_u64() >= Some(i as u64) {
                self.out
                    .push("a target described by itself or a later one".into());
            }
        }

        let used = |j: &J, i: usize| {
            any(j, &|x| {
                x.as_str() == Some("AllTargets")
                    || ["Target", "TargetLeavesBattlefield"]
                        .iter()
                        .any(|k| x.get(*k).is_some_and(|t| t.as_u64() == Some(i as u64)))
            })
        };
        // A hook or a procedure uses its ability's targets itself, and "choose target opponent who controls
        // more creatures than you" (the Keepers and Oaths) names a player only to be
        // allowed; a divided amount goes to all of them.
        if any(body, &|x| {
            x.get("Custom").is_some() || x.get("Procedure").is_some()
        }) || targets.iter().any(|t| set(&t["divide"]))
            || targets
                .iter()
                .any(|t| is(&t["what"], "Player").is_some_and(|p| mentions(p, "And")))
        {
            return;
        }
        for i in 0..targets.len() {
            if targets[i]["what"] == "AnyTarget"
                && any(effect, &|x| {
                    x.get("to_players").is_some_and(J::is_null)
                        && x["to_objects"]["In"]["Target"].as_u64() == Some(i as u64)
                })
            {
                self.out
                    .push("damage to any target, but not to a player".into());
            }
            // ("Choose up to X target cards, where X is the number of black permanents
            // target opponent controls".)
            let by_a_target = |t: &J| {
                ["what", "min", "max", "divide"]
                    .iter()
                    .any(|f| used(&t[*f], i))
            };
            if !used(effect, i) && !targets.iter().any(by_a_target) {
                self.out.push(format!("target {i} chosen for nothing"));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Variables

/// Whether the engine sets a variable, not an instruction of the ability: the objects and
/// numbers of costs, dice, choices and keyword actions.
fn set_by_the_engine(v: i64) -> bool {
    use crate::kwa::kvars;
    use crate::oracle::patterns::{counter_if_it_would_destroy, zone_move_grammar};
    use crate::{
        apnap, bidding, choices, copy_rules, cost_sets, dice, dig_steps, discard_rules, draw_rules,
        excess_damage, granted_captures, kw, kwa, piles, prevention, procedures, scry_rules,
        search_rules, transform_rules, zones,
    };
    const SET: &[Var] = &[
        vars::IT,
        vars::CREATED,
        vars::REVEALED,
        vars::DAMAGED,
        vars::TESTED,
        vars::EXCESS,
        vars::AFFECTED,
        vars::SACRIFICED,
        vars::TAPPED,
        vars::EACH_ATTACKER,
        vars::CHOSEN_ATTACKED,
        vars::MANA_LOST,
        vars::TURNED_FACE_DOWN,
        vars::DUG,
        vars::DUG_FOUND,
        vars::DUG_CHOSEN,
        vars::DUG_TAKEN,
        vars::PHASED_OUT,
        vars::DAMAGED_PLAYERS,
        vars::MODIFIED,
        vars::FOUGHT,
        apnap::KEPT,
        bidding::HIGH_BIDDER,
        bidding::HIGH_BID,
        choices::CHOSEN_OBJECTS_VAR,
        copy_rules::COPIED,
        cost_sets::COST_UNTAPPED,
        counter_if_it_would_destroy::DESTROYED,
        dice::RESULT,
        kw::counters_put_this_way::HOW_MANY,
        dice::NATURAL,
        dice::DOUBLES,
        dice::WINS,
        dice::LOSSES,
        dice::HEADS,
        dice::TAILS,
        dice::OTHER,
        dice::EVENS,
        dice::ODDS,
        dice::DIFFERENT,
        dice::HIGHEST,
        dice::PLAYERS_FLIPPED,
        dice::PLAYERS_ALL_HEADS,
        dig_steps::DUG_PLACED,
        discard_rules::DISCARDED,
        draw_rules::DRAWN_THIS_WAY,
        excess_damage::FIGHT_EXCESS_TO_SECOND,
        granted_captures::CAPTURED_CASTER,
        granted_captures::CAPTURED_EXILED,
        granted_captures::CAPTURED_YOU,
        kvars::AMASSED,
        kvars::BLIGHTED,
        kvars::CLASHED_WITH,
        kvars::DISCOVERED,
        kvars::MANIFESTED,
        kwa::goad::GOADED,
        kwa::vote::VOTES_CAST,
        kwa::vote::WINNERS,
        kw::dice_coins_4::CHOSEN_CREATURE_OR_PLAYER,
        kw::friend_or_foe::FOES,
        kw::friend_or_foe::FRIENDS,
        kw::parley::REVEALED,
        kw::reveal_from_hand::REVEALED,
        kw::spell_cost_grammar::AMOUNT_PAID,
        kw::value_results::COUNTERED,
        kw::value_results::DESTROYED,
        piles::PILE_A,
        piles::PILE_B,
        piles::CHOSEN,
        piles::OTHER,
        piles::ALL_CHOSEN,
        piles::ALL_OTHER,
        prevention::THAT_DAMAGE,
        procedures::CHOSEN_BEFORE,
        scry_rules::LOOKED_ON_TOP,
        scry_rules::SURVEILED_TO_GRAVEYARD,
        search_rules::FROM_HAND,
        transform_rules::TRANSFORMED_THIS_WAY,
        zone_move_grammar::RANDOM_PICK,
        zones::COST_EXILED,
        zones::COST_MOVED,
        zones::COST_MOVED_SELF,
        zones::COST_RETURNED,
        zones::COST_REVEALED,
        zones::COST_UNATTACHED,
        zones::COST_UNATTACHED_FROM,
    ];
    let Ok(v) = Var::try_from(v) else {
        return false;
    };
    SET.contains(&v) || (1..=20).any(|n| v == dice::RESULT_COUNT + n)
}

/// The variables that something in `j` sets.
fn set_in(j: &J) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    walk(j, &mut Vec::new(), &mut |j, _| {
        out.extend(SETS.iter().filter_map(|k| j.get(k)?.as_i64()));
    });
    out
}

const SETS: &[&str] = &["var", "store", "into", "result"];

/// A variable is read after an instruction has set it. `before`: those that the paragraphs of
/// a spell before this one set.
fn variables(kind: &J, before: &BTreeSet<i64>, out: &mut Vec<String>) {
    let somewhere = set_in(kind);
    // (Votes are counted under variables made from the choices' names.)
    let vote = mentions(kind, "Vote");
    fn scan(j: &J, own: Option<i64>, known: &mut BTreeSet<i64>, bad: &mut dyn FnMut(i64)) {
        match j {
            J::Object(m) => {
                let v = SETS.iter().find_map(|k| j.get(k)?.as_i64());
                // What's done to each, or then, comes after the rest.
                const LATER: &[&str] = &["effect", "body", "then", "otherwise"];
                let (later, first): (Vec<_>, Vec<_>) =
                    m.iter().partition(|(k, _)| LATER.contains(&k.as_str()));
                let mut later = later;
                later.sort_by_key(|(k, _)| k.as_str() == "otherwise");
                for (k, x) in first.into_iter().chain(later) {
                    if let (Some(v), "effect" | "body") = (v, k.as_str()) {
                        known.insert(v);
                    }
                    // A mode can't count on another one, which may not be chosen.
                    if let ("modes", J::Array(modes)) = (k.as_str(), x) {
                        let before = known.clone();
                        for mode in modes {
                            let mut inside = before.clone();
                            scan(mode, v.or(own), &mut inside, bad);
                            known.extend(inside);
                        }
                        continue;
                    }
                    match (k.as_str(), x) {
                        ("Var", J::Number(n)) => {
                            // (`own`: "x = x and this one".)
                            let n = n.as_i64().unwrap_or(-1);
                            if !known.contains(&n) && !set_by_the_engine(n) && own != Some(n) {
                                bad(n);
                            }
                            continue;
                        }
                        // A hook that sets a variable is told which.
                        ("Custom", J::String(hook)) => known.extend(
                            hook.split(|c: char| !c.is_ascii_digit())
                                .filter_map(|n| n.parse::<i64>().ok()),
                        ),
                        // "Repeat this process": what it set the time before.
                        ("RepeatProcess", _) => known.extend(set_in(x)),
                        _ => {}
                    }
                    scan(x, v.or(own), known, bad);
                }
                known.extend(v);
            }
            J::Array(v) => v.iter().for_each(|x| scan(x, own, known, bad)),
            _ => {}
        }
    }
    let mut bad = |n: i64| {
        if somewhere.contains(&n) {
            out.push(format!("variable {n} read before it's set"));
        } else if !vote {
            out.push(format!(
                "variable {n} read, which nothing sets (if the engine does: \
                 set_by_the_engine in render/unsaid.rs)"
            ));
        }
    };
    scan(kind, None, &mut before.clone(), &mut bad);
}

/// "The color of your choice": an instruction chooses it. (Not for mana, whose colors are
/// chosen as it's added.)
fn quality_chosen(kind: &J, text: &str, out: &mut Vec<String>) {
    let says = ["color", "colors", "type"]
        .iter()
        .any(|q| text.contains(&format!("{q} of your choice")));
    let chosen = any(kind, &|x| {
        is(x, "Choose").is_some_and(|c| c.get("kind").is_some())
    });
    // (A deck's colors are chosen as it's built, CR 903.5e.)
    let deck = any(kind, &|x| {
        is(x, "Custom").and_then(J::as_str).is_some_and(|n| {
            crate::commander_rules::deck_rules_named(n).is_some_and(|rules| {
                use crate::commander_rules::DeckRule::ChosenColors;
                rules.iter().any(|r| matches!(r, ChosenColors { .. }))
            })
        })
    });
    if says && !chosen && !deck && !text.contains("mana") {
        out.push("a color or type of your choice that isn't chosen".into());
    }
}

/// A choice is made for something: "choose a card exiled this way. ... you may play that
/// card" is about the card chosen, noted as [`CHOSEN`], which something then reads. (A form
/// that reads all the cards exiled instead has the same words.)
///
/// [`CHOSEN`]: crate::oracle::patterns::choice_grammar_objects::CHOSEN
fn chosen(kind: &J, out: &mut Vec<String>) {
    use crate::oracle::patterns::choice_grammar_objects::CHOSEN;
    let of_a_choice = |sel: &&J| mentions(sel, "Choose");
    if !stored(kind, CHOSEN.into()).iter().any(of_a_choice) {
        return;
    }
    // (A hook's instructions are written inside its name.)
    let form = kind.to_string().replace('\\', "");
    let read = form
        .split(&format!("\"Var\":{CHOSEN}"))
        .skip(1)
        .any(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()));
    if !read {
        out.push("a choice that nothing is then done with".into());
    }
}

/// "Draw cards equal to the difference", of two numbers that a condition compares ("if X is
/// greater than Y"): the greater one less the lesser, not the other way around.
fn differences(kind: &J, out: &mut Vec<String>) {
    let mut greater: Vec<(J, J)> = Vec::new();
    let mut differences: Vec<(J, J)> = Vec::new();
    let mut compared = |a: J, op: &J, b: J| match op.as_str() {
        Some("Ge" | "Gt") => greater.push((a, b)),
        Some("Le" | "Lt") => greater.push((b, a)),
        _ => {}
    };
    walk(kind, &mut Vec::new(), &mut |j, _| {
        if let Some([a, op, b]) = is(j, "Compare").map(list) {
            compared(a.clone(), op, b.clone());
        }
        // "If its power is greater than 4".
        if let Some([sel, f]) = is(j, "SelMatches").map(list) {
            for (quality, of) in [("Power", "PowerOf"), ("Toughness", "ToughnessOf")] {
                for f in all_of(f) {
                    if let Some([op, n]) = is(f, quality).map(list) {
                        compared(serde_json::json!({ of: sel }), op, n.clone());
                    }
                }
            }
        }
        if let Some([a, b]) = is(j, "Diff").map(list) {
            differences.push((a.clone(), b.clone()));
        }
    });
    let the_other_way = |(a, b): &(J, J)| {
        let is_greater = |a: &J, b: &J| greater.iter().any(|(x, y)| x == a && y == b);
        is_greater(b, a) && !is_greater(a, b)
    };
    if differences.iter().any(the_other_way) {
        out.push("a difference, the greater number from the lesser".into());
    }
}

/// Where a text says that someone else than "you" sacrifices something.
const THEY_SACRIFICE: &[&str] = &[
    "controllers sacrifice",
    "players sacrifice",
    "sacrificed by",
    "sacrifices",
    "they sacrifice",
];

/// "Sacrifice it": "you" do, who can only sacrifice what they control (CR 701.21a). The engine
/// has the controller of each object sacrifice it ("that player sacrifices it"), so the form
/// says or asks that it's yours (`asked`: a condition around it did), unless it was chosen
/// among a player's own or is the ability's source or the object granting it, which the
/// engine asks about itself (`Effect::SacrificeObjects`).
fn sacrificed(j: &J, kind: &J, asked: bool, out: &mut Vec<String>) {
    let yours = |j: &J| any(j, &|x| is(x, "ControlledBy").is_some_and(|p| p == "You"));
    if let Some(s) = is(j, "SacrificeObjects") {
        let what = &s["what"];
        let own = *what == "This" || mentions(what, crate::granted_by::GRANTER);
        let chosen = var(what).is_some_and(|v| {
            let noted = stored(kind, v);
            let of_their_own = |s: &&J| mentions(s, "Choose") && mentions(s, "ControlledBy");
            !noted.is_empty() && noted.iter().all(of_their_own)
        });
        if !asked && !own && !yours(what) && !chosen {
            out.push("something sacrificed whoever controls it".into());
        }
    }
    match j {
        J::Object(m) => {
            for (k, v) in m {
                let asks = k == "then" && m.get("cond").is_some_and(yours);
                sacrificed(v, kind, asked || asks, out);
            }
        }
        J::Array(v) => v.iter().for_each(|x| sacrificed(x, kind, asked, out)),
        _ => {}
    }
}

/// "Other" is other than the ability's source. A spell is no permanent (CR 110.1), so in its
/// instructions "each other creature you control" is other than one that they named before
/// (CR 608.2c): "regenerate target creature. ... also regenerate each other creature you
/// control", "create a ... token, then put a +1/+1 counter on each other ... token".
///
/// (Where the ones named before have left the battlefield, as in "return ... to your hand.
/// Then destroy all other enchantments", the source says the same; a card like that is to
/// name them all the same.)
fn other_than_a_spell(j: &J, out: &mut Vec<String>) {
    match j {
        // (Abilities it gives to objects or tokens have a source of their own; a target
        // slot says apart from which other one it is.)
        J::Object(m) if m.contains_key("kind") && m.contains_key("text") => {}
        J::Object(m) => {
            if let Some(all) = is(j, "And").map(list) {
                let of_spells_or_cards = all.iter().any(|f| f == "Card" || f == "Spell")
                    || relations(j).any(|(k, z)| k == "InZone" && z != "Battlefield");
                let named = |f: &J| is(f, "Not").is_some_and(|n| is(n, "In").is_some());
                if all.iter().any(|f| f == "Other") && !of_spells_or_cards && !all.iter().any(named)
                {
                    out.push("permanents other than the spell itself".into());
                }
            }
            m.iter()
                .filter(|(k, _)| !["targets", "spec"].contains(&k.as_str()))
                .for_each(|(_, v)| other_than_a_spell(v, out));
        }
        J::Array(v) => v.iter().for_each(|x| other_than_a_spell(x, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::card::card;

    /// Cards that fail the round trip for their wording, with right forms that checks here
    /// once took for wrong ones. (The passing cards are held right by `roundtrip --check`.)
    #[test]
    fn right_forms_are_let_through() {
        const RIGHT: &[&str] = &[
            "Aether Gust",
            "Battletide Alchemist",
            "Become Anonymous",
            "Blood of the Martyr",
            "Breathstealer's Crypt",
            "Broken Visage",
            "Burning-Rune Demon",
            "Carpet of Flowers",
            "Conqueror's Galleon // Conqueror's Foothold",
            "Coram, the Undertaker",
            "Cultural Exchange",
            "Endless Whispers",
            "Explosive Revelation",
            "Fa'adiyah Seer",
            "Flickerform",
            "Forcefield",
            "Forgotten Lore",
            "Gemini Engine",
            "Hans Eriksson",
            "Infinite Authority",
            "Invasion of Alara // Awaken the Maelstrom",
            "Island Sanctuary",
            "Jace, Architect of Thought",
            "Jace, Mirror Mage",
            "Kalitas, Bloodchief of Ghet",
            "Krovikan Vampire",
            "Lathiel, the Bounteous Dawn",
            "Library of Leng",
            "Lim-Dûl's Vault",
            "Love on the Battlefield",
            "Memory Vessel",
            "Mirror-Style Master",
            "Muldrotha, the Gravetide",
            "Necrotic Plague",
            "Next of Kin",
            "Pact Weapon",
            "Portcullis",
            "Press the Enemy",
            "Pulmonic Sliver",
            "Reap",
            "Reincarnation",
            "Retriever Phoenix",
            "Ritual of the Returned",
            "Rocco, Street Chef",
            "Sanity Grinding",
            "Seraph",
            "Shrouded Lore",
            "Sindbad",
            "Soul Separator",
            "Squee's Revenge",
            "Telemin Performance",
            "The Skullspore Nexus",
            "Traveling Plague",
            "Truth or Tale",
            "Tunnel Vision",
            "Ultra Magnus, Tactician // Ultra Magnus, Armored Carrier",
            "Vault 11: Voter's Dilemma",
            "Winter, Cynical Opportunist",
        ];
        for name in RIGHT {
            let faces = &card(name).faces;
            let says: Vec<String> = (faces.iter().enumerate())
                .flat_map(|(half, face)| super::unsaid(face, half))
                .collect();
            assert!(says.is_empty(), "{name}: {says:?}");
        }
    }

    /// Forms two cards once had, which read like the right ones.
    #[test]
    fn wrong_forms_are_said() {
        use crate::ability::*;
        let gain = Effect::GainLife {
            who: PlayerRef::You,
            n: Value::c(1),
        };
        let offer = Effect::May {
            who: PlayerRef::You,
            effect: Box::new(gain.clone()),
        };
        let either = Effect::If {
            cond: Condition::YourTurn,
            then: Box::new(gain.clone()),
            otherwise: Box::new(offer),
        };
        let if_you_do = Effect::If {
            cond: Condition::PrevHappened,
            then: Box::new(gain),
            otherwise: Box::new(Effect::Noop),
        };
        let said = |j: serde_json::Value| {
            let mut out = vec![];
            super::check(&j, "", &Default::default(), &mut out);
            out
        };
        let asked = serde_json::to_value(Effect::Seq(vec![either, if_you_do])).unwrap();
        assert!(said(asked).iter().any(|s| s.contains("offers nothing")));
        let other = Filter::and(vec![Filter::Other, Filter::Subtype("Skeleton".into())]);
        let each = StaticEffect::Continuous {
            affected: Filter::Subtype("Skeleton".into()),
            mods: vec![Modification::ModifyPT(Value::Count(other), Value::c(0))],
        };
        let counted = said(serde_json::to_value(each).unwrap());
        assert!(counted.iter().any(|s| s.contains("than the source")));
    }
}
