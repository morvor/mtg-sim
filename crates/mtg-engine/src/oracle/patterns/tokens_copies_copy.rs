//! Token copies with exceptions (CR 707.9) and in other forms (CR 111.10, 707.2):
//!
//! ```text
//! [you] create COUNT [tapped [and attacking]] token(s) that's a copy of / that are
//!     copies of OBJECT [, except EXCEPTION ([,] and EXCEPTION)*] [and that's tapped and
//!     attacking]
//! EXCEPTION := it isn't legendary | it has ABILITIES | it's N/N | it's a N/N COLORS SUBTYPES
//!            | it's a [N/N] TYPES in addition to its other types | its name is NAME
//! ```
//!
//! The exceptions become part of the token's copiable values (CR 707.9a, 707.9b); an
//! exception that provides specific values for a characteristic also keeps the copied
//! object's characteristic-defining abilities for it from being copied (CR 707.9d, see
//! `copy::drop_overridden_cdas`).

use super::tokens_copies_create::ability_list;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::patterns::EffectPattern;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;
use crate::types::*;
use smol_str::SmolStr;

/// The subjects an exception clause can start with ("it", "the token", "they").
const SUBJECTS: [&str; 18] = [
    "it's ",
    "it isn't ",
    "it is ",
    "it has ",
    "its ",
    "she has ",
    "she's ",
    "her ",
    "he has ",
    "he's ",
    "his ",
    "they're ",
    "they aren't ",
    "they have ",
    "their ",
    "the token ",
    "the tokens ",
    "each of them ",
];

/// Splits "it isn't legendary and it has haste" into its clauses (quotes masked).
fn exception_clauses(masked: &str) -> Vec<String> {
    // "it's a 5/5 artifact creature in addition to its other types and has haste"
    // (Saheeli, Radiant Creator): the subject of the second clause is left out.
    let mut s = masked
        .replace(" other types and has ", " other types|it has ")
        .replace(" other types and have ", " other types|they have ")
        // "it isn't legendary and is a Mutant in addition to its other types" (The
        // Cloning of Shredder).
        // "it isn't legendary, is a Reflection in addition to its other types, and has
        // haste" (The Apprentice's Folly): a serial list with the subject left out.
        .replace(" other types, and has ", " other types|it has ")
        .replace(", is a ", "|it's a ")
        .replace(", is an ", "|it's an ")
        .replace(" and is a ", "|it's a ")
        .replace(" and is an ", "|it's an ")
        // "except it's 0/0 and has this ability" (Mimeoplasm, Revered One).
        .replace(" and has this ability", "|it has this ability")
        // "except it's 1/1 and has toxic 1" (Kinzu of the Bleak Coven).
        .replace(" and has ", "|it has ")
        // "except it has haste and loses soulbond" (Mirage Phalanx).
        .replace(" and loses all other card types", "\u{1}")
        .replace(" and loses ", "|it loses ")
        .replace('\u{1}', " and loses all other card types");
    for subj in SUBJECTS {
        for sep in [", and ", " and ", ", "] {
            s = s.replace(&format!("{sep}{subj}"), &format!("|{subj}"));
        }
    }
    s.split('|').map(|x| x.trim().to_string()).collect()
}

/// "black", "red and white": a color list replacing the copied colors (CR 105.3).
fn only_colors(s: &str) -> Option<ColorSet> {
    let mut colors = ColorSet::NONE;
    for w in s.split_whitespace().filter(|w| *w != "and") {
        colors.insert(Color::from_word(w.trim_end_matches(','))?);
    }
    (!colors.is_colorless()).then_some(colors)
}

/// "an artifact": a single card type replacing the copied ones (CR 205.1a). Not "an
/// artifact creature", which keeps the prior card types and subtypes (CR 205.1b).
fn only_card_types(s: &str) -> Option<Vec<CardType>> {
    let s = s.strip_prefix("a ").or_else(|| s.strip_prefix("an "))?;
    Some(vec![CardType::from_word(s)?])
}

/// "white Spirit creature" → ("Spirit creature", white): the color words taken out.
fn strip_colors(s: &str) -> (String, Option<ColorSet>) {
    let mut colors = ColorSet::NONE;
    let mut rest = Vec::new();
    let mut prev_color = false;
    for w in s.split_whitespace() {
        match Color::from_word(w) {
            Some(c) => {
                colors.insert(c);
                prev_color = true;
                continue;
            }
            // "black and green".
            None if w == "and" && prev_color => {}
            None => rest.push(w),
        }
        prev_color = false;
    }
    let colors = (!colors.is_colorless()).then_some(colors);
    (rest.join(" "), colors)
}

/// "flying", "flying and haste": abilities a copy has in addition (as keywords).
fn with_abilities(s: &str, quotes: &[String], ctx: &CompileContext) -> Option<Vec<Modification>> {
    let mut out = Vec::new();
    for a in ability_list(s, quotes, &[CardType::Creature], ctx)? {
        match &a.kind {
            AbilityKind::Keyword(k) => out.push(Modification::AddKeyword(k.clone())),
            _ => out.push(Modification::AddAbility(a)),
        }
    }
    Some(out)
}

/// "a legendary Human Mercenary Villain creature": a creature with these supertypes and
/// only these creature types (CR 205.1a; the supertypes are added, CR 205.1b).
fn type_line_exception(s: &str) -> Option<Vec<Modification>> {
    let s = s.strip_prefix("a ").or_else(|| s.strip_prefix("an "))?;
    let words: Vec<&str> = s.split_whitespace().collect();
    let (last, rest) = words.split_last()?;
    if *last != "creature" {
        return None;
    }
    let mut supertypes = Vec::new();
    let mut subtypes = Vec::new();
    for w in rest {
        if let Some(st) = Supertype::from_word(w) {
            if !subtypes.is_empty() {
                return None;
            }
            supertypes.push(st);
        } else {
            let sub = subtype_word(w)?;
            if subtype_kind(sub.as_str()) != Some(SubtypeKind::Creature) {
                return None;
            }
            subtypes.push(sub);
        }
    }
    if subtypes.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    if !supertypes.is_empty() {
        out.push(Modification::AddSupertypes(supertypes));
    }
    out.push(Modification::SetTypes {
        types: vec![CardType::Creature],
        subtypes,
    });
    Some(out)
}

/// "4/4" → (4, 4).
fn pt(w: &str) -> Option<(i32, i32)> {
    let (p, t) = w.split_once('/')?;
    Some((p.parse().ok()?, t.parse().ok()?))
}

/// "a 2/2 black Zombie" (in addition to its other colors and types): the colors are added
/// too (CR 105.3, 205.1b).
fn added_colors_and_types(s: &str) -> Option<Vec<Modification>> {
    let s = s
        .strip_prefix("a ")
        .or_else(|| s.strip_prefix("an "))
        .unwrap_or(s);
    let mut colors = ColorSet::NONE;
    let rest: Vec<&str> = s
        .split_whitespace()
        .filter(|w| match Color::from_word(w) {
            Some(c) => {
                colors.insert(c);
                false
            }
            // "a legendary blue and black Zombie" (Olag, Ludevic's Hubris).
            None => *w != "and",
        })
        .collect();
    if colors.is_colorless() {
        return None;
    }
    let mut out = added_types(&rest.join(" "))?;
    out.push(Modification::AddColors(colors));
    Some(out)
}

/// "a 1/1 Fractal creature", "an artifact", "a Spirit" (in addition to its other types).
fn added_types(s: &str) -> Option<Vec<Modification>> {
    let s = s
        .strip_prefix("a ")
        .or_else(|| s.strip_prefix("an "))
        .unwrap_or(s);
    let mut out = Vec::new();
    let mut card_types = Vec::new();
    let mut subtypes = Vec::new();
    let mut supertypes = Vec::new();
    for w in s.split_whitespace() {
        // "a 1/1 Fractal creature", "a legendary 4/4 Human Villain creature" (Absorbing
        // Man): the P/T comes before the types.
        if card_types.is_empty() && subtypes.is_empty() && out.is_empty() {
            if let Some((p, t)) = pt(w) {
                out.push(Modification::SetPT(Some(Value::c(p)), Some(Value::c(t))));
                continue;
            }
        }
        if let Some(st) = Supertype::from_word(w) {
            // "it's legendary in addition to its other types" (Sarkhan, Soul Aflame).
            supertypes.push(st);
        } else if let Some(t) = CardType::from_word(w) {
            card_types.push(t);
        } else {
            let sub = subtype_word(w)?;
            subtypes.push(sub);
        }
    }
    if card_types.is_empty() && subtypes.is_empty() && supertypes.is_empty() {
        return None;
    }
    if !supertypes.is_empty() {
        out.push(Modification::AddSupertypes(supertypes));
    }
    if !card_types.is_empty() {
        out.push(Modification::AddTypes(card_types));
    }
    if !subtypes.is_empty() {
        out.push(Modification::AddSubtypes(subtypes));
    }
    Some(out)
}

/// "a 4/4 black Zombie", "a 1/1 green Frog": power and toughness, colors, and creature
/// types instead of the copied ones.
fn replaced_characteristics(s: &str) -> Option<Vec<Modification>> {
    let s = s
        .strip_prefix("a ")
        .or_else(|| s.strip_prefix("an "))
        .unwrap_or(s);
    let mut words = s.split_whitespace();
    let (p, t) = pt(words.next()?)?;
    let mut out = vec![Modification::SetPT(Some(Value::c(p)), Some(Value::c(t)))];
    let mut colors = ColorSet::NONE;
    let mut subtypes = Vec::new();
    let mut creature = false;
    for w in words {
        if w == "and" && subtypes.is_empty() {
            continue;
        }
        // "a 6/6 green Dinosaur creature" (Dino DNA): a creature with only that
        // creature type (CR 205.1a).
        if w == "creature" && !subtypes.is_empty() && !creature {
            creature = true;
            continue;
        }
        if creature {
            return None;
        }
        if let Some(c) = Color::from_word(w) {
            if !subtypes.is_empty() {
                return None;
            }
            colors.insert(c);
        } else {
            let sub = subtype_word(w)?;
            if subtype_kind(sub.as_str()) != Some(SubtypeKind::Creature) {
                return None;
            }
            subtypes.push(sub);
        }
    }
    if !colors.is_colorless() {
        out.push(Modification::SetColors(colors));
    }
    if creature {
        out.push(Modification::SetTypes {
            types: vec![CardType::Creature],
            subtypes,
        });
    } else if !subtypes.is_empty() {
        out.push(Modification::RemoveAllCreatureTypes);
        out.push(Modification::AddSubtypes(subtypes));
    }
    Some(out)
}

/// The original-case name after "its name is " (lowercase `name`).
fn original_name(name: &str) -> Option<String> {
    let raw = crate::oracle::raw_text();
    let rl = raw.to_lowercase();
    if rl.len() != raw.len() {
        return None;
    }
    let needle = format!("name is {name}");
    let i = rl.find(&needle)? + "name is ".len();
    raw.get(i..i + name.len()).map(str::to_string)
}

/// Parses the exceptions of a copy effect ("it isn't legendary and it has haste").
pub(crate) fn copy_exceptions(
    masked: &str,
    quotes: &[String],
    ctx: &CompileContext,
) -> Option<Vec<Modification>> {
    let mut out = Vec::new();
    // "except it's a Vehicle artifact with crew 3 and it loses all other card types"
    // (Imposter Mech): only those types (CR 205.1a; its other subtypes go too).
    let (masked, loses_other) = match masked.strip_suffix(" and it loses all other card types") {
        Some(m) => (m, true),
        None => (masked, false),
    };
    for c in exception_clauses(masked) {
        let c = c.as_str();
        if loses_other {
            let r = c
                .strip_prefix("it's a ")
                .or_else(|| c.strip_prefix("it's an "))?;
            let (types, with) = match r.split_once(" with ") {
                Some((t, w)) => (t, Some(w)),
                None => (r, None),
            };
            let mut card_types = Vec::new();
            let mut subtypes = Vec::new();
            for w in types.split_whitespace() {
                match CardType::from_word(w) {
                    Some(t) => card_types.push(t),
                    None if card_types.is_empty() => subtypes.push(subtype_word(w)?),
                    None => return None,
                }
            }
            if card_types.is_empty() {
                return None;
            }
            out.push(Modification::SetTypes {
                types: card_types,
                subtypes,
            });
            if let Some(w) = with {
                out.extend(with_abilities(w, quotes, ctx)?);
            }
            continue;
        }
        // "it has ~'s other abilities" (Sakashima of a Thousand Faces): the abilities
        // printed on this card besides the one creating the copy effect (CR 707.9b).
        if c == "it has ~'s other abilities" {
            let raw = crate::oracle::raw_text();
            let name = ctx.card_name;
            let mut any = false;
            for line in raw.lines() {
                if line.to_lowercase().contains("enter as a copy") || line.trim().is_empty() {
                    continue;
                }
                let block = crate::oracle::normalize(line, ctx);
                let _ = name;
                for a in crate::oracle::parse_other_block(&block, ctx)? {
                    match &a.kind {
                        AbilityKind::Unsupported(_) => return None,
                        AbilityKind::Keyword(k) => out.push(Modification::AddKeyword(k.clone())),
                        _ => out.push(Modification::AddAbility(a)),
                    }
                    any = true;
                }
            }
            if !any {
                return None;
            }
            continue;
        }
        // "it doesn't copy that creature's color" (Vesuvan Doppelganger): it keeps its
        // own color (CR 707.9c).
        if c == "it doesn't copy that creature's color" {
            out.push(Modification::KeepsOwnColor);
            continue;
        }
        // "it loses soulbond" (Mirage Phalanx): the copy doesn't have that keyword.
        if let Some(kw) = c.strip_prefix("it loses ") {
            let mods = crate::oracle::effects::keyword_mods(kw)?;
            for m in mods {
                let Modification::AddKeyword(k) = m else {
                    return None;
                };
                out.push(Modification::RemoveKeyword(k.kind));
            }
            continue;
        }
        // "its starting loyalty is 1" (Jace, Mirror Mage; CR 306.5b, 707.9b).
        if let Some(n) = c.strip_prefix("its starting loyalty is ") {
            out.push(crate::kw::copy_exception_mods::starting_loyalty(
                n.trim().parse().ok()?,
            ));
            continue;
        }
        // "it's a legendary Alien named Prisoner Zero" (The Eleventh Hour): its name, and
        // these subtypes instead of its others (its card types stay).
        if let Some((types, name)) = c
            .strip_prefix("it's a ")
            .or_else(|| c.strip_prefix("it's an "))
            .and_then(|r| r.split_once(" named "))
        {
            let mut supertypes = Vec::new();
            let mut subtypes = Vec::new();
            for w in types.split_whitespace() {
                match Supertype::from_word(w) {
                    Some(st) if subtypes.is_empty() => supertypes.push(st),
                    Some(_) => return None,
                    None => subtypes.push(subtype_word(w)?),
                }
            }
            if subtypes.is_empty() || name.contains('~') || name.split(' ').count() > 4 {
                return None;
            }
            if !supertypes.is_empty() {
                out.push(Modification::AddSupertypes(supertypes));
            }
            out.push(crate::kw::copy_exception_mods::only_subtypes(&subtypes)?);
            let raw = crate::oracle::raw_text();
            let rl = raw.to_lowercase();
            let needle = format!("named {name}");
            let i = rl.find(&needle)? + "named ".len();
            if rl.len() != raw.len() {
                return None;
            }
            out.push(Modification::SetName(SmolStr::new(
                raw.get(i..i + name.len())?,
            )));
            continue;
        }
        if matches!(
            c,
            "it isn't legendary"
                | "it's not legendary"
                | "it is not legendary"
                | "they're not legendary"
                | "they aren't legendary"
                | "those creatures aren't legendary"
                | "the token isn't legendary"
                | "the token is not legendary"
                | "the tokens aren't legendary"
                | "the tokens are not legendary"
        ) {
            out.push(Modification::RemoveSupertypes(vec![Supertype::Legendary]));
        } else if let Some(r) = [
            "it has ",
            "they have ",
            "the token has ",
            "the tokens have ",
            "each of them has ",
            "she has ",
            "he has ",
        ]
        .iter()
        .find_map(|p| c.strip_prefix(p))
        {
            // "it has this ability", "it has flying and this ability" (CR 707.9a): the
            // ability creating the copy effect.
            let r = if r == "this ability" {
                out.push(Modification::AddThisAbility);
                ""
            } else if let Some(x) = r
                .strip_suffix(" and this ability")
                .or_else(|| r.strip_prefix("this ability and "))
            {
                // "it has this ability and \"[ability]\"" (Aurora Shifter).
                out.push(Modification::AddThisAbility);
                x
            } else {
                r
            };
            if r.contains("this ability") {
                return None;
            }
            if r.is_empty() {
                continue;
            }
            for a in ability_list(r, quotes, &[CardType::Creature], ctx)? {
                match &a.kind {
                    AbilityKind::Keyword(k) => out.push(Modification::AddKeyword(k.clone())),
                    _ => out.push(Modification::AddAbility(a)),
                }
            }
        } else if let Some(r) = [
            "it's ",
            "it is ",
            "they're ",
            "the token is ",
            "the tokens are ",
            "he's ",
            "she's ",
        ]
        .iter()
        .find_map(|p| c.strip_prefix(p))
        {
            // "he's a legendary 4/4 Human Villain creature in addition to his other types"
            // (Absorbing Man).
            let owned = r
                .replace(" in addition to his other ", " in addition to its other ")
                .replace(" in addition to her other ", " in addition to its other ");
            let r = owned.as_str();
            if let Some(types) = r
                .strip_suffix(" in addition to its other types")
                .or_else(|| r.strip_suffix(" in addition to their other types"))
            {
                // "it's a 1/1 white Spirit creature with flying in addition to its other
                // types" (Kaya, Intangible Slayer): the abilities are added, and the
                // colors replace its colors (only types are "in addition", Anikthea's
                // ruling).
                let (types, with) = match types.split_once(" with ") {
                    Some((t, w)) => (t, Some(w)),
                    None => (types, None),
                };
                let (types, colors) = strip_colors(types);
                out.extend(added_types(&types)?);
                if let Some(c) = colors {
                    out.push(Modification::SetColors(c));
                }
                if let Some(w) = with {
                    out.extend(with_abilities(w, quotes, ctx)?);
                }
            } else if let Some(types) = r
                .strip_suffix(" in addition to its other creature types")
                .or_else(|| r.strip_suffix(" in addition to their other creature types"))
            {
                // "it's a Ninja in addition to its other creature types": creature
                // types only (CR 205.3d).
                let mods = added_types(types)?;
                if !mods.iter().all(|m| match m {
                    Modification::AddSubtypes(s) => s
                        .iter()
                        .all(|x| subtype_kind(x.as_str()) == Some(SubtypeKind::Creature)),
                    _ => false,
                }) {
                    return None;
                }
                out.extend(mods);
            } else if let Some(x) = r
                .strip_suffix(" in addition to its other colors and types")
                .or_else(|| r.strip_suffix(" in addition to their other colors and types"))
            {
                out.extend(added_colors_and_types(x)?);
            } else if let Some((p, t)) = pt(r) {
                out.push(Modification::SetPT(Some(Value::c(p)), Some(Value::c(t))));
            } else if let Some(st) = Supertype::from_word(r) {
                // "except it's legendary" (Adagia, Windswept Bastion).
                out.push(Modification::AddSupertypes(vec![st]));
            } else if let Some(types) = r
                .strip_suffix(" and loses all other card types")
                .and_then(only_card_types)
            {
                // "except it's an enchantment and loses all other card types" (Myrkul).
                out.push(Modification::SetTypes {
                    types,
                    subtypes: vec![],
                });
            } else if let Some(types) = only_card_types(r) {
                // "except it's an artifact" (Machine God's Effigy): its only card types
                // are these (CR 205.1a).
                out.push(Modification::SetTypes {
                    types,
                    subtypes: vec![],
                });
            } else if let Some(colors) = only_colors(r) {
                // "except the token is black" (Penumbra Umbra).
                out.push(Modification::SetColors(colors));
            } else if let Some(mods) = type_line_exception(r) {
                // "he's a legendary Human Mercenary Villain creature" (Taskmaster).
                out.extend(mods);
            } else {
                // "it's a 3/3 black Wraith with menace" (Sauron, the Necromancer).
                let (r, with) = match r.split_once(" with ") {
                    Some((t, w)) => (t, Some(w)),
                    None => (r, None),
                };
                out.extend(replaced_characteristics(r)?);
                if let Some(w) = with {
                    out.extend(with_abilities(w, quotes, ctx)?);
                }
            }
        } else if matches!(c, "its name is ~" | "her name is ~" | "his name is ~") {
            // The copy keeps this object's own name (Sunfrill Imitator, CR 707.9b).
            out.push(Modification::SetName(SmolStr::new(ctx.card_name)));
        } else if let Some(n) = c.strip_prefix("its name is ") {
            // "its name is Mishra's Warform" (normalized to "~'s warform"): the card's
            // short name as printed.
            let short;
            let n = if n.contains('~') {
                short = n.replace('~', &ctx.card_name.split(", ").next()?.to_lowercase());
                short.as_str()
            } else {
                n
            };
            if n.is_empty() || n.contains('~') || n.contains('"') || n.split(' ').count() > 4 {
                return None;
            }
            out.push(Modification::SetName(SmolStr::new(original_name(n)?)));
        } else {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Which card "a copy of the exiled card" ("copies of ...") means, judging by what the
/// ability says before it (the face's raw text; the first ability that says it).
enum ExiledBy {
    /// The ability doesn't exile anything: the cards a linked ability exiled (CR 607.2a).
    LinkedAbility,
    /// "Then you may exile a card from your hand. If you do, create a token that's a copy
    /// of the exiled card" (Nexus of Becoming): the card this ability exiled as it
    /// resolved, not also those it exiled earlier (CR 608.2c).
    ThisAbility,
    /// It exiles a card as a cost or much earlier in its text: not handled here.
    Unclear,
}

fn exiled_by() -> ExiledBy {
    let raw = crate::oracle::raw_text().to_lowercase();
    let exiles = |s: &str| {
        s.split(|c: char| !c.is_alphabetic())
            .any(|w| w == "exile" || w == "exiles")
    };
    let Some((line, i)) = raw
        .lines()
        .find_map(|l| l.find(" of the exiled card").map(|i| (l, i)))
    else {
        return ExiledBy::Unclear;
    };
    let before = &line[..i];
    if !exiles(before) {
        return ExiledBy::LinkedAbility;
    }
    let (cost, effect) = before.rsplit_once(": ").unwrap_or(("", before));
    // Only an exile in the effect, in the sentence saying it or the one before it.
    let sentences: Vec<&str> = effect.split(". ").collect();
    let (earlier, recent) = sentences.split_at(sentences.len().saturating_sub(2));
    if !exiles(cost) && !earlier.iter().any(|s| exiles(s)) && recent.iter().any(|s| exiles(s)) {
        ExiledBy::ThisAbility
    } else {
        ExiledBy::Unclear
    }
}

/// The object a token copies: "~", "it", "that creature", "enchanted creature", a target.
pub(crate) fn copied_object(r: &str, b: &mut Builder) -> Option<(Sel, String)> {
    if let Some(rest) = r.strip_prefix('~') {
        return Some((Sel::This, rest.to_string()));
    }
    // A phrase an earlier instruction named ("that card": the card it exiled).
    let named = b.named.iter().find_map(|(p, sel)| {
        let rest = r.strip_prefix(p.as_str())?;
        (rest.is_empty() || rest.starts_with(' ') || rest.starts_with(','))
            .then(|| (sel.clone(), rest.to_string()))
    });
    if named.is_some() {
        return named;
    }
    // "Whenever you cast a spell that targets only a single artifact or creature you
    // control, create a token that's a copy of that artifact or creature" (Vesuvan
    // Duplimancy): the spell's target as the ability triggered, as it last existed if it
    // has left the battlefield (CR 608.2h).
    if matches!(b.it, Sel::TriggerSpell) {
        if let Some(rest) = r.strip_prefix("that artifact or creature") {
            return Some((Sel::TriggerSpellTargets, rest.to_string()));
        }
    }
    for p in [
        "enchanted creature",
        "equipped creature",
        "enchanted artifact",
        "enchanted permanent",
    ] {
        if let Some(rest) = r.strip_prefix(p) {
            return Some((Sel::AttachedTo, rest.to_string()));
        }
    }
    for p in [
        "it",
        "that creature",
        "that permanent",
        "that card",
        "that artifact",
        "that token",
    ] {
        if let Some(rest) = r.strip_prefix(p) {
            if rest.is_empty() || rest.starts_with(' ') || rest.starts_with(',') {
                let of = crate::copy_rules::copied_referent(p, &b.it);
                return Some((of, rest.to_string()));
            }
        }
    }
    // "Whenever another nontoken Wizard you control enters, ... create a token that's a
    // copy of that Wizard" (Inalla): the object the trigger names, by its subtype.
    if let Some(r2) = r.strip_prefix("that ") {
        let (w, rest) = split_word(r2);
        if subtype_word(w).is_some_and(|s| subtype_kind(s.as_str()) == Some(SubtypeKind::Creature))
            && matches!(b.it, Sel::TriggerObject | Sel::TriggerLki)
            && (rest.is_empty() || rest.starts_with(' ') || rest.starts_with(','))
        {
            return Some((b.it.clone(), rest.to_string()));
        }
    }
    // "target creature card exiled with ~" (Dino DNA), "a creature card exiled with it"
    // (Lazav, Wearer of Faces), "a card exiled with ~" (The Cloning of Shredder): one of
    // the cards the source's abilities exiled (CR 607.2a), targeted or chosen as the
    // effect happens.
    if let Some(e) = exiled_with_source(r, b) {
        return Some(e);
    }
    // "Sacrifice another Zombie: Create two tokens that are copies of the sacrificed
    // creature." (Cleaver Skaab): as it last existed on the battlefield (CR 608.2h).
    if let Some(rest) = r.strip_prefix("the sacrificed creature") {
        if rest.is_empty() || rest.starts_with(' ') || rest.starts_with(',') {
            return Some((Sel::Var(vars::SACRIFICED), rest.to_string()));
        }
    }
    // "the exiled card": the card(s) a linked ability of the permanent exiled (CR 607.2a,
    // 607.3: a token for each of them), or the card this ability just exiled (CR 608.2c).
    if !b.ctx.is_spell() {
        if let Some(rest) = r.strip_prefix("the exiled card") {
            if rest.is_empty() || rest.starts_with(' ') || rest.starts_with(',') {
                let of = match exiled_by() {
                    ExiledBy::LinkedAbility => super::imprint::exiled_card_ref("the exiled card")?,
                    // Exile records the cards it exiled as "it".
                    ExiledBy::ThisAbility => Sel::Var(vars::IT),
                    ExiledBy::Unclear => return None,
                };
                return Some((of, rest.to_string()));
            }
        }
    }
    if let Some((spec, rest)) = parse_target(r) {
        let text = r[..r.len() - rest.len()].trim().to_string();
        let slot = b.add_target(spec, &text);
        return Some((Sel::Target(slot), rest.to_string()));
    }
    // "a nonlegendary enchantment you control": one chosen as the effect happens.
    let x = r
        .strip_prefix("a ")
        .or_else(|| r.strip_prefix("an "))
        .or_else(|| r.starts_with("another ").then_some(r))?;
    let (f, plural, rest) = parse_object_phrase(x)?;
    if plural || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
        return None;
    }
    let f = Filter::and(vec![Filter::Permanent, f]);
    Some((
        Sel::Choose {
            chooser: PlayerRef::You,
            filter: f,
            count: Value::c(1),
            up_to: false,
            store: None,
        },
        rest.to_string(),
    ))
}

/// "[target] creature card exiled with ~/it" → the selection and the rest.
pub(crate) fn exiled_with_source(r: &str, b: &mut Builder) -> Option<(Sel, String)> {
    let (targeted, x) = if let Some(x) = r.strip_prefix("target ") {
        (true, x)
    } else {
        (
            false,
            r.strip_prefix("a ").or_else(|| r.strip_prefix("an "))?,
        )
    };
    let (i, len) = [" exiled with ~", " exiled with it"]
        .iter()
        .find_map(|p| x.find(p).map(|i| (i, p.len())))?;
    if x.ends_with(" exiled with it") && !matches!(b.it, Sel::This) {
        return None;
    }
    let (f, plural, tail) = parse_object_phrase(&x[..i])?;
    if plural || !end(tail).is_empty() {
        return None;
    }
    let rest = &x[i + len..];
    let f = Filter::and(vec![
        f,
        Filter::InZone(ZoneKind::Exile),
        Filter::In(Box::new(Sel::Linked)),
    ]);
    if targeted {
        let text = r[..r.len() - rest.len()].trim().to_string();
        let slot = b.add_target(TargetSpec::object(f, text.clone()), &text);
        Some((Sel::Target(slot), rest.to_string()))
    } else {
        Some((
            Sel::Choose {
                chooser: PlayerRef::You,
                filter: f,
                count: Value::c(1),
                up_to: false,
                store: None,
            },
            rest.to_string(),
        ))
    }
}

/// "their power is half that creature's power and their toughness is half that
/// creature's toughness" (Saw in Half): the copied creature's power and toughness as it
/// last existed, halved (CR 608.2h); the next sentence says how to round ("Round up each
/// time.", CR 107.1a). Returns whether to round up.
fn half_pt(e: &str) -> Option<bool> {
    let ok = [
        "their power is half that creature's power and their toughness is half that creature's toughness",
        "its power is half that creature's power and its toughness is half that creature's toughness",
    ]
    .contains(&e.trim());
    if !ok {
        return None;
    }
    let raw = crate::oracle::raw_text().to_lowercase();
    if raw.contains("round up each time") {
        Some(true)
    } else if raw.contains("round down each time") {
        Some(false)
    } else {
        None
    }
}

/// "Round up each time." after halving a token copy's power and toughness.
fn f_round_each_time(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let l = end(l);
    let up = match l {
        "round up each time" => true,
        "round down each time" => false,
        _ => return false,
    };
    let needle = format!(",2,{up}]");
    serde_json::to_string(prev).is_ok_and(|s| s.contains("\"Div\"") && s.contains(&needle))
}

inventory::submit! { super::FollowupPattern { name: "tokens_copies: round up each time", priority: 50, apply: f_round_each_time } }

/// "create a token that's a copy of target creature you control, except it isn't
/// legendary", "create a tapped and attacking token that's a copy of it", "create two
/// tokens that are copies of ~, except they're not legendary".
pub(crate) fn token_copy_with_exceptions(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let r = l
        .strip_prefix("you create ")
        .or_else(|| l.strip_prefix("create "))?;
    let (count, r) = parse_number(r)?;
    let r = r.trim_start();
    let (mut tapped, mut attacking, r) = if let Some(x) = r.strip_prefix("tapped and attacking ") {
        (true, true, x)
    } else if let Some(x) = r.strip_prefix("tapped ") {
        (true, false, x)
    } else {
        (false, false, r)
    };
    let r = r
        .strip_prefix("token that's a copy of ")
        .or_else(|| r.strip_prefix("tokens that are copies of "))?;
    let (masked, quotes) = super::statics::mask_quotes(r)?;
    // "a copy of that creature except it's an artifact ..." (Faerie Artisans).
    let (obj_part, exc_part) = match masked
        .split_once(", except ")
        .or_else(|| masked.split_once(" except "))
    {
        Some((a, e)) => (a.to_string(), Some(e.to_string())),
        None => (masked.clone(), None),
    };
    // "... and that's tapped and attacking" (before or after the exceptions).
    let strip_attacking = |s: &str| -> Option<String> {
        [
            " and that's tapped and attacking",
            " and that are tapped and attacking",
            " that's tapped and attacking",
            " that are tapped and attacking",
        ]
        .iter()
        .find_map(|p| s.strip_suffix(p))
        .map(str::to_string)
    };
    let (obj_part, exc_part) = match (strip_attacking(&obj_part), &exc_part) {
        (Some(o), None) => {
            tapped = true;
            attacking = true;
            (o, None)
        }
        (_, Some(e)) => match strip_attacking(e) {
            Some(e2) => {
                tapped = true;
                attacking = true;
                (obj_part, Some(e2))
            }
            None => (obj_part, exc_part.clone()),
        },
        (None, None) => (obj_part, None),
    };
    if obj_part.contains('"') {
        return None;
    }
    let (of, tail) = copied_object(&obj_part, b)?;
    if !end(&tail).is_empty() {
        return None;
    }
    // "except it enters with an additional +1/+1 counter on it" (Littjara Mirrorlake):
    // the token enters with those counters (CR 122.6, 707.9e).
    let mut enters_with: Vec<(crate::types::CounterKind, Value)> = Vec::new();
    let exc_part = match exc_part {
        Some(e) => {
            let (rest, counters) = match e.rsplit_once("it enters with ") {
                Some((before, c)) if before.is_empty() || before.ends_with(" and ") => (
                    before.trim_end_matches(" and ").to_string(),
                    Some(c.to_string()),
                ),
                _ => (e.clone(), None),
            };
            if let Some(c) = counters {
                let c = c
                    .strip_prefix("an additional ")
                    .map_or(c.clone(), |x| format!("a {x}"));
                let c = c.replacen(" additional ", " ", 1);
                let (n, r) = parse_number(&c)?;
                let (kind, r) = crate::oracle::costs::counter_kind(r)?;
                let r = r.trim_start();
                let r = r
                    .strip_prefix("counters")
                    .or_else(|| r.strip_prefix("counter"))?;
                if r.trim() != "on it" {
                    return None;
                }
                enters_with.push((kind, n));
            }
            (!rest.is_empty()).then_some(rest)
        }
        None => None,
    };
    let mods = match exc_part {
        Some(e) if half_pt(&e).is_some() => {
            let up = half_pt(&e)?;
            vec![Modification::SetPT(
                Some(Value::Div(
                    Box::new(Value::PowerOf(Box::new(of.clone()))),
                    2,
                    up,
                )),
                Some(Value::Div(
                    Box::new(Value::ToughnessOf(Box::new(of.clone()))),
                    2,
                    up,
                )),
            )]
        }
        // A token has no color of its own to keep ("doesn't copy that creature's color" is
        // for an object becoming a copy).
        Some(e) => copy_exceptions(&e, &quotes, b.ctx)
            .filter(|m| !m.iter().any(|m| matches!(m, Modification::KeepsOwnColor)))?,
        None => {
            if !quotes.is_empty() {
                return None;
            }
            vec![]
        }
    };
    let e = Effect::CreateTokenCopy {
        of,
        count,
        controller: PlayerRef::You,
        tapped,
        attacking,
        mods,
    };
    Some(if enters_with.is_empty() {
        e
    } else {
        Effect::TokensEnterWithCounters {
            counters: enters_with,
            effect: Box::new(e),
        }
    })
}

inventory::submit! { EffectPattern { name: "tokens_copies: token copy with exceptions", priority: 105, parse: token_copy_with_exceptions } }
