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

use crate::card::FaceDef;
use serde_json::Value as J;
use std::collections::BTreeSet;

/// The shapes of a face's compiled abilities that the words don't show and that no right
/// form has, one message each.
pub fn unsaid(face: &FaceDef) -> Vec<String> {
    let mut out = Vec::new();
    for a in face.chars.abilities.iter() {
        let Ok(j) = serde_json::to_value(&a.kind) else {
            out.push("a compiled form that isn't JSON".to_string());
            continue;
        };
        check(&j, &a.text, &mut out);
    }
    out.sort();
    out.dedup();
    out
}

fn check(kind: &J, text: &str, out: &mut Vec<String>) {
    let text = text.to_lowercase();
    walk(kind, &mut Vec::new(), &mut |j, path| {
        node(j, path, out);
        words(j, path, &text, out);
    });
    Roles { out }.go(kind, &Scope::of(kind));
    variables(kind, out);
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

/// Those among them that only a permanent's own ability tells it to do ("Adapt 2").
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

/// What a spell being cast can't be.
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

fn node(j: &J, path: &Path, out: &mut Vec<String>) {
    let J::Object(m) = j else {
        return;
    };
    let mut say = |s: String| out.push(s);
    if let Some(c) = is(j, "CostModifier") {
        if c["applies_to"] == "ThisSpell" && c["who"] != "You" {
            say("a cost of this spell changed for a player other than its caster".into());
        }
    }
    if let Some([_, op, n]) = is(j, "Compare").map(list) {
        // ("If your life total is 0 or more": a player's life can be negative.)
        if constant(n) == Some(0) && (op == "Ge" || op == "Lt") && !mentions(j, "LifeTotal") {
            say("a number compared with 0 that never is negative".into());
        }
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
    if let Some(v) = is(j, "Or") {
        // ("Four or more instant and sorcery spells".)
        if list(v).iter().any(|x| is(x, "Or").is_some())
            && list(v)
                .iter()
                .any(|x| x == "Spell" || x == "Card" || x == "Permanent")
        {
            say("one of several qualities, one of which is again one of several".into());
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
    if let Some(a) = is(j, "ActivatedAbilities") {
        if relations(&a["sources"])
            .any(|(k, z)| k == "InZone" && z != "Battlefield" && z != "Graveyard")
        {
            say("activated abilities of objects in another zone".into());
        }
    }
    for mods in m.values().map(list) {
        let at = |f: &dyn Fn(&J) -> bool| mods.iter().position(f);
        let removed = at(&|x| x == "RemoveAllCreatureTypes");
        if at(&|x| is(x, "AddSubtypes").is_some()) < removed && removed.is_some() {
            if at(&|x| is(x, "AddSubtypes").is_some()).is_some() {
                say("creature types removed after others are added".into());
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
        if relations(&s["filter"]).any(|(k, z)| k == "InZone" && z != "Library") {
            say("a library searched for cards of another zone".into());
        }
    }
    if let Some(c) = is(j, "CastSpell") {
        if let Some(f) = c.get("filter") {
            for q in all_of(f) {
                if q.as_str().is_some_and(|q| NOT_A_SPELL.contains(&q)) {
                    say(format!("a spell being cast that is {q}"));
                }
            }
        }
    }
    if m.contains_key("per_player") && m.contains_key("chosen_by") {
        target_spec(j, &mut say);
    }
    if let Some(k) = is(j, "KeywordAction") {
        let act = variant(&k["action"]);
        if DONE_BY_PERMANENTS.contains(&act) && k["who"] != "You" {
            say(format!("{act} by another player"));
        }
        if DONE_BY_THE_SOURCE.contains(&act) && k["what"] != "This" {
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
        if act != "Amass" && constant(&k["n"]) != Some(1) {
            say(format!("{act} with a number"));
        }
        if act != "Vote" && k.get("secret").is_some_and(set) {
            say(format!("{act} in secret"));
        }
        if act != "Populate"
            && ["attacking", "tapped"]
                .iter()
                .any(|f| k.get(f).is_some_and(set))
        {
            say(format!("{act}, tapped or attacking"));
        }
    }
    by_the_rules(j, path, &mut say);
    if any_flash_entry(m) && m["event"] != serde_json::json!({ "EntersBattlefield": "Source" }) {
        say("what the permanent a spell becomes does, for another permanent".into());
    }
    for kind in ["Spells", "FlashPermission"] {
        for q in is(j, kind).map_or(&[][..], all_of) {
            if q.as_str().is_some_and(|q| NOT_A_SPELL.contains(&q)) {
                say(format!("spells that are {q}"));
            }
        }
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
    if let Some(p) = is(j, "AnyNumberOf").and_then(|a| a.get("part")) {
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
            // The cards looked at (`vars::DUG`), those still to be chosen from, or the ones
            // just moved.
            let dug = any(from, &|x| {
                is(x, "Var")
                    .and_then(J::as_i64)
                    .is_some_and(|v| matches!(v, 0 | 9211 | 9213))
            });
            // Those of them not chosen yet: both, not either or neither.
            if !dug || is(from, "All").is_some_and(|f| is(f, "And").is_none()) {
                say(format!("{step} from cards that weren't looked at"));
            }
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
        // "Any number of creatures you control": as many as there are of what's chosen from.
        if let Some(sel) = c.get("count").and_then(|n| is(n, "CountSel")) {
            if is(sel, "All") != c.get("filter") {
                say("a choice of as many objects as there are of another kind".into());
            }
        }
    }
    if m.contains_key("controller_duration") {
        for f in ["controller_duration", "duration_player", "way", "group"] {
            if m.get(f).is_some_and(|v| set(v) && v != 0) {
                say(format!("a permission's {f}, which only the game sets"));
            }
        }
    }
    if let Some(m) = is(j, "Move") {
        // "Under its owner's control": of the very objects that move.
        if let Some(of) = is(&m["to"]["controller"], "OwnerOf") {
            if *of != m["what"] && is(of, "Var").is_none() {
                say("objects put under the control of another object's owner".into());
            }
        }
    }
    if is(j, "PlayerTally").is_some_and(|t| t["who"] != "Iterated") {
        say("another player's number, where each player has their own".into());
    }
    if m.get("cond").is_some_and(|c| c == "Always") {
        say("an instruction on a condition that is always true".into());
    }
    if let (Some(event), Some(J::Bool(true)), true) =
        (m.get("event"), m.get("optional"), m.contains_key("action"))
    {
        // "You may ... instead": elsewhere the choice is part of what happens instead.
        if ![
            "CreateTokens",
            "DiscardCausedBy",
            "Draw",
            "SkipStep",
            "Where",
        ]
        .contains(&variant(event))
        {
            say(format!("an optional replacement of {}", variant(event)));
        }
    }
    if let Some(d) = is(j, "MoveInstead") {
        if ["face_down", "noted_counters"]
            .iter()
            .any(|f| d.get(f).is_some_and(set))
        {
            say("an object moved instead, face down or with noted counters".into());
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
    if let Some(v) = is(j, "Seq") {
        controller_before(list(v), &mut say);
    }
    if let Some(v) = is(j, "And") {
        conjunction(list(v), &mut say);
    }
    if let Some(v) = is(j, "Or") {
        every_other_zone(list(v), &mut say);
    }
    if m.get("divide_up_to") == Some(&J::Bool(true)) {
        say("up to an amount divided, which no text says".into());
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
    // An ability's instructions start with noting what the instructions before them moved.
    if let Some(e) = m.get("body").and_then(|b| b.get("effect")) {
        if !path
            .iter()
            .any(|p| matches!(*p, "DelayedTrigger" | "Reflexive" | "effect"))
            && !["DelayedTrigger", "Reflexive"]
                .iter()
                .any(|p| m.contains_key(*p))
            && (m.contains_key("trigger") || m.contains_key("cost"))
        {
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
            if counts_the_one_before(first) {
                say("as much as the instruction before the first did".into());
            }
            if from.is_some_and(|f| any(f, &|x| is(x, "Var").is_some_and(|v| v == 0))) {
                say("something noted of the objects moved before any are".into());
            }
        }
    }
}

/// What the rules decide about an ability and the text doesn't say: whether it is a mana
/// ability, a loyalty ability or a characteristic-defining one, and which replacement effects
/// are a spell's or ability's own.
fn by_the_rules(j: &J, path: &Path, say: &mut dyn FnMut(String)) {
    if let Some(a) = is(j, "Activated").filter(|a| a.get("is_loyalty").is_some()) {
        let loyalty = list(&a["cost"]["parts"]).iter().any(|p| {
            mentions(p, "Loyalty") || any(p, &|x| x.get("kind").is_some_and(|k| k == "loyalty"))
        });
        if set(&a["is_loyalty"]) != loyalty {
            say("a loyalty ability or not, against its cost (CR 606.2)".into());
        }
        let (mut does, mut costs) = (BTreeSet::new(), BTreeSet::new());
        done_by(&a["body"]["effect"], &mut does);
        done_by(&a["cost"], &mut costs);
        let mana = does.iter().any(|x| x.starts_with("AddMana"))
            && list(&a["body"]["targets"]).is_empty()
            && !loyalty
            && !does.union(&costs).any(|x| MOVES_LIBRARY_CARDS.contains(x));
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

/// What moves cards to or from a library (CR 605.1a).
const MOVES_LIBRARY_CARDS: &[&str] = &[
    "Dig",
    "DigStep",
    "Draw",
    "Mill",
    "Search",
    "SearchCards",
    "ShuffleIntoLibrary",
    "Surveil",
];

/// The names of what an effect or cost itself does, without abilities it grants or creates.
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

/// Whether an instruction is about "that much" of what the instruction before it did.
fn counts_the_one_before(j: &J) -> bool {
    is(j, variant(j)).is_some_and(|e| {
        ["n", "amount", "count"]
            .iter()
            .any(|f| e.get(f).is_some_and(|n| n == "Prev"))
    })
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

fn target_spec(t: &J, say: &mut dyn FnMut(String)) {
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
    if set(pt) && !(zero("power") && zero("toughness")) {
        say("an X/X token with another power or toughness".into());
    }
    if mentions(&s["abilities"], "CdaPT")
        && ["power", "toughness"]
            .iter()
            .any(|f| set(&s[*f]) && !zero(f))
    {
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

/// Objects that are two things at once. The comparison ignores "and", so "artifact
/// creatures" (both) and "artifacts and creatures" (either) read alike; whether the types
/// can go together tells most of them apart (the rest is checked in [`words`]).
fn conjunction(all: &[J], say: &mut dyn FnMut(String)) {
    let types: BTreeSet<&str> = all.iter().filter_map(|f| is(f, "Type")?.as_str()).collect();
    let has = |w: &str| all.iter().any(|f| f == w);
    let in_zone = |z: &str| all.iter().any(|f| is(f, "InZone").is_some_and(|x| x == z));
    if has("Permanent") && (has("Card") || in_zone("Stack")) {
        say("permanents that are cards in another zone or spells".into());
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
    let itself = all
        .iter()
        .any(|f| is(f, "Custom").is_some_and(|c| c == "the source or the object it became"));
    let from = |z: &str| all.iter().any(|f| is(f, "InZone").is_some_and(|x| x == z));
    if itself
        && (from("Graveyard") || from("Hand"))
        && !all
            .iter()
            .any(|f| is(f, "OwnedBy").is_some_and(|o| o == "You"))
    {
        say("the source in the graveyard or hand of a player other than \"you\"".into());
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

/// The source or a trigger's object is noted under the variables kept for that.
fn noted(s: &J, say: &mut dyn FnMut(String)) {
    let var = s["var"].as_i64().unwrap_or(-1);
    let known: &[i64] = match variant(&s["sel"]) {
        "This" => &[200, 1728, 6412, 6420, 8311],
        "TriggerObject" => &[50, 201],
        "TriggerLki" => &[202, 6422, 51311],
        "AttachedTo" => &[50],
        "TriggerPlayer" => &[6425],
        "TriggerObjects" | "TriggerOtherObject" | "TriggerSpell" | "AllTargets" => &[],
        _ => return,
    };
    if !known.contains(&var) {
        say(format!("{} noted as variable {var}", variant(&s["sel"])));
    }
}

// ---------------------------------------------------------------------------------------
// Words the text must have

/// Parts that the text has a word for whenever they are set.
const WORDS: &[(&str, &[&str])] = &[
    ("nonmana", &["mana abilit"]),
    ("optional", &["may", "up to"]),
    ("once_per_turn", &["once", "first"]),
    ("do_once_per_turn", &["once"]),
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
    ("no_regen", &["regenerated"]),
];

/// Where words other than the zone's own name it: "cards that aren't on the battlefield",
/// "cards you own", and backup, whose text the ability doesn't have.
const ANYWHERE: &[&str] = &[
    "on the battlefield",
    "cards you own",
    "backup",
    "commander's",
];

/// The words of the text that a compiled form's words come from, at least one of them for
/// each (a type, a quality, a player, a zone, a duration). Tokens' own abilities aside.
fn said(j: &J, path: &Path, text: &str, out: &mut Vec<String>) {
    if path.contains(&"spec") {
        return;
    }
    let mut need = |what: &str, any_of: &[&str], more: &[&str]| {
        if !any_of.iter().chain(more).any(|w| text.contains(w)) {
            out.push(format!("{what}, which the text doesn't say"));
        }
    };
    if let Some(w) = j.as_str() {
        let any_of: &[&str] = match w {
            "Attacking" => &["attack", "blocked", "backup"],
            "Blocking" | "Blocked" | "Unblocked" => &["block"],
            "Tapped" | "Untapped" => &["tap"],
            "Commander" => &["commander"],
            "Copy" => &["copy", "copies"],
            "Colorless" => &["colorless", "one or more colors", "{c}"],
            "Multicolored" => &["multicolored"],
            "EnteredThisTurn" => &["enter", "this turn"],
            "DiedThisTurn" => &["die", "graveyard"],
            "Opponent" | "EachOpponent" => &["opponent", "backup", "teammate"],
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
        need(t, &[&word, "card type", "permanent type", "backup"], more);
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
        && !["divided", "distribut", "backup"]
            .iter()
            .any(|w| text.contains(w))
    {
        out.push("something divided among targets, which the text doesn't say".into());
    }
    if m.contains_key("per_player")
        && (m.get("chosen_by").is_some_and(set) || m.get("chosen_by_opponent").is_some_and(set))
        && !text.contains("choos")
        && !text.contains("choice")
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
    // "As long as X, A and B": the condition is both parts'. (Where ~ is may be the zone
    // that the ability functions in.)
    if is(j, "Static").is_some_and(|s| {
        s.get("condition").is_some_and(J::is_null) && is(&s["effect"], "Custom").is_none()
    }) && text.starts_with("as long as ")
        && !text.starts_with("as long as ~ is")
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
    if is(j, "CostModifier").is_some_and(|c| c["who"] != "You") && text.contains("you may pay") {
        out.push("another player's costs, where the text says \"you may pay\"".into());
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
        if p.get("spells") == Some(&J::Bool(false)) && has_word(text, "cast") {
            out.push("a permission to play lands, where the text says \"cast\"".into());
        }
    }
    if let Some(f) = is(j, "FlipCoins") {
        // "If you lose the flip" needs a call, "heads" doesn't (CR 705.2).
        let says = |l: &[&str]| l.iter().any(|w| has_word(text, w));
        let won = says(&["win", "won", "lose", "lost", "call"]);
        let side = says(&["heads", "tails"]);
        if f["call"] != true && won && !side || f["call"] == true && side && !won {
            out.push("a coin called or not, against the text".into());
        }
        if f.get("max_flips").is_some_and(set) && !f.get("may_stop").is_some_and(set) {
            out.push("a most number of flips, without a choice to flip".into());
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
        let play = text.split("play ").skip(1).any(|r| {
            ![
                "land",
                "a land",
                "additional",
                "an additional",
                "one additional",
                "up to",
            ]
            .iter()
            .any(|l| r.starts_with(l))
        });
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
        if list(g).len() < 2 {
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
    // "Until end of turn, all creatures become black and all lands become Swamps."
    if is(j, "Modify").is_some_and(|x| x["duration"] == "Permanent")
        && text.starts_with("until end of turn,")
        && text.matches(". ").count() == 0
    {
        out.push("a permanent change, where the text says \"until end of turn\"".into());
    }
    // "Creatures your opponents control block this turn if able".
    if is(j, "AddRestriction").is_some_and(|x| x["duration"] == "Permanent")
        && (text.contains("this turn") || text.contains("until end of turn"))
    {
        out.push("a permanent restriction, where the text says \"this turn\"".into());
    }
    if is(j, "AddReplacement").is_some_and(|r| r["uses"] == 1) && text.contains("prevent all") {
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
        if e["zone"] == "Stack" && !text.contains("spell") {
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
    // "a card named ~ in exile, ..., and on the battlefield" is (Hedron Alignment).
    if let Some(v) = is(j, "And").map(list) {
        if v.iter().any(|f| f == "Card")
            && relations(j).any(|(k, z)| k == "InZone" && z == "Battlefield")
            && !text.contains("on the battlefield")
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

fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|w| w == word)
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
        _ => Some(is(f, "Subtype").or(is(f, "Type"))?.as_str()?.to_lowercase()),
    };
    let words: Vec<String> = all.iter().filter_map(word).collect();
    let tokens: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | '"' | '(' | ')' | '—'))
        .filter(|t| !t.is_empty())
        .collect();
    let kind = |t: &str, w: &str| {
        let t = t.trim_end_matches(',');
        t == w || t.strip_suffix('s') == Some(w) || t.strip_suffix("es") == Some(w)
    };
    let joins = |t: &str| matches!(t, "and" | "or" | "and/or");
    // "A b": one after the other. "A and b", "a, b, or c": in a list.
    let adjacent = |a: &str, b: &str| tokens.windows(2).any(|t| t[0] == a && kind(t[1], b));
    let listed = |a: &str, b: &str| {
        (0..tokens.len()).any(|i| {
            let next = |n: usize| tokens.get(i + n).copied().unwrap_or("");
            kind(tokens[i], a)
                && joins(next(1))
                && (kind(next(2), b) || matches!(next(2), "a" | "an") && kind(next(3), b))
        })
    };
    let in_list = |a: &str| {
        (0..tokens.len()).any(|i| {
            kind(tokens[i], a)
                && (tokens[i].ends_with(',')
                    || tokens.get(i + 1).is_some_and(|t| joins(t))
                    || i > 0 && joins(tokens[i - 1])
                    || i > 1 && joins(tokens[i - 2]))
        })
    };
    let alone = |b: &str| {
        (1..tokens.len()).any(|i| {
            kind(tokens[i], b)
                && (tokens[i - 1].ends_with(',')
                    || joins(tokens[i - 1])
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

/// Among the roles: there is an event, which may have an amount.
const AMOUNT: &str = "EventAmount";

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
    "own_cost_changes",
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
    if other_than(&["BeginningOf", "DayNightChanges"]) {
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
                    // An ability given to an object, or a token's.
                    if k == "kind"
                        && matches!(variant(v), "Triggered" | "Activated" | "Static" | "Spell")
                    {
                        self.go(v, &Scope::of(&J::Null));
                    } else if DESCRIBES_AN_EVENT.contains(&k.as_str()) {
                        self.go(v, &Scope::event());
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

    /// Each target is used by the instructions (or by another target's description).
    fn targets(&mut self, body: &J, targets: &[J], effect: &J) {
        for (i, t) in targets.iter().enumerate() {
            let from = list(&t["distinct_from"]);
            if from.iter().any(|d| d.as_u64() >= Some(i as u64)) {
                self.out
                    .push("a target other than itself or a later one".into());
            }
            let of = |x: &J| {
                ["ControlledBy", "OwnedBy"].iter().any(|r| {
                    is(x, r).and_then(|p| is(p, "Target")).and_then(J::as_u64) >= Some(i as u64)
                })
            };
            if any(&t["what"], &of) {
                self.out
                    .push("a target of its own controller or owner".into());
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
            if !used(effect, i) && !targets.iter().any(|t| used(&t["what"], i)) {
                self.out.push(format!("target {i} chosen for nothing"));
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// Variables

/// Variables that the engine sets, not an instruction of the ability: the objects and
/// numbers of costs, choices and keyword actions, by the constants that name them
/// (`ability.rs`, `vars`, and the modules that define their own).
const SET_BY_THE_ENGINE: &[i64] = &[
    0, 1, 2, 3, 6, 7, 8, 9, 134, 135, 136, 140, 141, 143, 155, 217, 710, 711, 712, 713, 741, 1040,
    1050, 1051, 1057, 1072, 2321, 2322, 2753, 3076, 4430, 4441, 4443, 5111, 6021, 6071, 7033, 7098,
    7411, 7530, 7532, 7536, 9211, 9212, 9213, 9214, 9215, 9774, 9880, 12110, 14010, 30531, 30532,
    30539, 30882, 41029, 41034, 51311, 52030, 52191, 52193, 60110, 60111, 60112, 61324, 61611,
    62011,
];

/// A variable is read after an instruction has set it.
fn variables(kind: &J, out: &mut Vec<String>) {
    const SETS: &[&str] = &["var", "store", "into", "result"];
    fn sets(j: &J) -> Option<i64> {
        SETS.iter().find_map(|k| j.get(k)?.as_i64())
    }
    let mut somewhere = BTreeSet::new();
    walk(kind, &mut Vec::new(), &mut |j, _| {
        somewhere.extend(SETS.iter().filter_map(|k| j.get(k)?.as_i64()));
    });
    // (Votes are counted under variables made from the choices' names.)
    let vote = mentions(kind, "Vote");
    fn scan(j: &J, own: Option<i64>, known: &mut BTreeSet<i64>, bad: &mut dyn FnMut(i64)) {
        match j {
            J::Object(m) => {
                let v = sets(j);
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
                    match (k.as_str(), x.as_i64()) {
                        ("Var", Some(n)) => {
                            // (`own`: "x = x and this one".)
                            if !known.contains(&n) && own != Some(n) {
                                bad(n);
                            }
                        }
                        _ => scan(x, v.or(own), known, bad),
                    }
                }
                known.extend(v);
            }
            J::Array(v) => v.iter().for_each(|x| scan(x, own, known, bad)),
            _ => {}
        }
    }
    let mut known: BTreeSet<i64> = SET_BY_THE_ENGINE.iter().copied().collect();
    let mut bad = |n: i64| {
        if somewhere.contains(&n) {
            out.push(format!("variable {n} read before it's set"));
        } else if !vote {
            out.push(format!(
                "variable {n} read, which nothing sets (if the engine does: \
                 SET_BY_THE_ENGINE in render/unsaid.rs)"
            ));
        }
    };
    scan(kind, None, &mut known, &mut bad);
}
