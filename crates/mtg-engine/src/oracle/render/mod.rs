//! Renders compiled abilities ([`crate::ability`]) back into Oracle-style English.
//!
//! This is the reverse direction of the Oracle compiler, written independently of it: the
//! text is generated from what each AST node *means*, never from the parser's phrase
//! tables or from the source text kept on the AST for display (`AbilityDef::text`,
//! `TargetSpec::text`, `Mode::text`). Comparing the rendering with the card's Oracle text
//! ([`compare`]) shows whether the compiled abilities say what the card says.
//!
//! Every AST variant is handled by an exhaustive `match` (no catch-all arm). A node the
//! renderer can't put into words is recorded as a *gap* ([`Renderer::gap`]) and makes the
//! card a mismatch: nothing is silently dropped.

mod ability_cost_terms;
mod activation_triggers;
mod aura_returns;
mod behold_terms;
mod block_pairs;
mod cards7_terms;
mod cast_from_among;
mod cast_history_terms;
mod cast_rules;
mod chosen_from_targets;
mod chosen_numbers;
mod combat_7;
mod combat_procedures;
pub mod compare;
mod condition_terms;
mod copy_exceptions;
mod cost_amounts;
mod cost_named_set;
mod cost_paid_copies;
mod costs;
mod counter_replacements;
mod custom;
mod custom_effects;
mod custom_extra;
mod custom_filters;
mod custom_more;
mod custom_nodes;
mod deck_7;
mod delayed_spell_copy;
mod dig;
mod draft_terms;
mod each_player;
mod effect_terms;
mod effects;
mod events_happened;
mod extremes;
mod flashback_reduction;
mod game_rules;
mod graveyard_order;
mod graveyard_this_way;
mod guesses;
mod history_7;
mod history_filters;
mod history_last;
mod history_values;
mod joined_lines;
mod keywords;
mod last_exiled_terms;
mod libraries_7;
mod library_top;
mod life_for_each;
mod linked_terms;
mod more_terms;
mod named_effects;
mod named_qualities;
mod named_replacements;
mod named_statics;
mod next_time;
mod noted_name_terms;
mod nouns;
mod object_counts;
mod off_battlefield;
mod once_each_turn;
mod one_off_terms;
mod opt_in;
mod outcomes;
mod pairs5_terms;
mod pairs6_terms;
mod pairs_terms;
mod pile_terms;
mod play_terms;
pub(crate) mod players;
mod power_becomes;
mod procedures;
mod question_terms;
mod remembered_groups;
mod replacement_terms;
mod results_5;
mod same_is_true;
mod same_name_search;
mod spell_cost_terms;
mod spell_quality;
mod statics;
mod statics_7;
mod tail_filters;
mod tail_parts;
mod target_conditions;
mod this_turn;
pub(crate) mod to_player;
mod token_copies;
mod tokens_created_by;
mod trek_terms;
mod trigger_causes;
mod triggers;
mod triggers_memory;
mod unsaid;
mod values;
mod you_alone;

use crate::ability::*;
use crate::card::{CardDef, FaceDef};
use crate::types::*;

/// What the renderer knows about the face whose abilities it renders.
#[derive(Clone, Debug, Default)]
pub struct FaceInfo {
    pub name: String,
    pub card_types: CardTypeSet,
    pub subtypes: Vec<Subtype>,
    /// What an Aura on this face enchants ("creature", "land"), for "enchanted [thing]".
    pub enchant: Option<String>,
    /// For half of a meld pair: (the partner's noun, "a creature named Hanweir Garrison";
    /// the meld result's name), from the card's related cards.
    pub meld: Option<(String, String)>,
    /// The card an optional "you may reveal a [quality] card from your hand" additional
    /// cost reveals (Dragons of Tarkir), for "if you revealed a Dragon card or controlled
    /// a Dragon as you cast this spell".
    pub reveal_card: Option<crate::ability::Filter>,
    /// What an additional cost "behold a [quality]" beholds (CR 701.4a), for "if you
    /// revealed a Dragon card or chose a Dragon as you cast ~" and "the power of the
    /// creature you chose or the card you revealed".
    pub behold: Option<crate::ability::Filter>,
    /// The face has spree (CR 702.172): its modes are written "+ [cost] — [effect]".
    pub spree: bool,
    /// The face has tiered (CR 702.183): its modes are written "• [cost] — [effect]"
    /// after the keyword.
    pub tiered: bool,
    /// What the face's ability that notes an object for its linked abilities noted: "the
    /// chosen creature", "the creature put onto the battlefield with ~" (CR 607.2c,
    /// 607.2d).
    pub noted: Option<String>,
}

impl FaceInfo {
    pub fn of(face: &FaceDef) -> FaceInfo {
        FaceInfo::of_object(&face.chars)
    }

    /// The same of an object's characteristics.
    pub(crate) fn of_object(chars: &crate::object::Characteristics) -> FaceInfo {
        let mut info = FaceInfo {
            name: chars.name.to_string(),
            card_types: chars.card_types,
            subtypes: chars.subtypes.iter().cloned().collect(),
            enchant: None,
            meld: None,
            reveal_card: None,
            behold: None,
            spree: chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Keyword(k)
                    if k.kind == crate::keywords::KeywordKind::Spree)
            }),
            tiered: chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Keyword(k)
                    if k.kind == crate::keywords::KeywordKind::Tiered)
            }),
            noted: None,
        };
        info.enchant = enchant_noun(&chars.abilities, &info);
        info.reveal_card = reveal_card(&chars.abilities);
        info.behold = behold_terms::beheld(&chars.abilities);
        info.noted = linked_terms::noted_noun(&chars.abilities);
        info
    }

    fn has_subtype(&self, s: &str) -> bool {
        self.subtypes.iter().any(|x| x == s)
    }
}

/// The rendering of one face.
#[derive(Clone, Debug, Default)]
pub struct RenderedFace {
    /// One entry per ability (keyword abilities one per keyword).
    pub lines: Vec<String>,
    /// AST nodes that couldn't be rendered.
    pub gaps: Vec<String>,
    /// The same rendering with consecutive triggered abilities that do the same thing
    /// written as one ("When ~ enters or the creature it haunts dies, ..."), when there
    /// are any: cards print such abilities either way (CR 603.2).
    pub merged: Option<Vec<String>>,
    /// The same rendering with the conditions of static abilities worded the other way
    /// ("~ can't attack if ..." for "as long as ...", "As long as ..., ~ costs {1} less"
    /// for "if ..."), when there are any: a static ability's effect applies whenever its
    /// condition is true either way (CR 604.2, 611.3a).
    pub static_if: Option<Vec<String>>,
}

/// Renders every ability of a face.
pub fn render_face(face: &FaceDef) -> RenderedFace {
    let info = FaceInfo::of(face);
    render_abilities(&face.chars.abilities, &info)
}

/// An ability as the Oracle patterns read it, before the passes that only say how the
/// engine carries it out.
fn as_read(a: &Ability) -> Ability {
    super::patterns::exiled_by_this_ability::undone(&crate::one_move::unjoined(a))
}

/// Renders a list of abilities of an object described by `info`.
pub fn render_abilities(abilities: &[Ability], info: &FaceInfo) -> RenderedFace {
    let abilities: Vec<Ability> = abilities.iter().map(as_read).collect();
    let abilities = &abilities[..];
    let mut out = render_abilities_with(abilities, info, false);
    // (The players a creature can't attack may stand for a condition: "~ can't attack if
    // defending player controls ...".)
    let conditional_static = abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s) if s.condition.is_some()
            || matches!(&s.effect, StaticEffect::Restriction(Restriction::CantAttackPlayer { .. })))
    });
    if conditional_static {
        let other = render_abilities_with(abilities, info, true);
        if other.lines != out.lines {
            out.static_if = Some(other.lines);
        }
    }
    out
}

fn render_abilities_with(abilities: &[Ability], info: &FaceInfo, static_if: bool) -> RenderedFace {
    let mut r = Renderer::new(info);
    r.static_if = static_if;
    let mut out = RenderedFace::default();
    let mut prev_changeling = false;
    // Per line: the body of the triggered ability it renders.
    let mut bodies: Vec<Option<String>> = Vec::new();
    let mut skip = 0;
    for (i, a) in abilities.iter().enumerate() {
        while bodies.len() < out.lines.len() {
            bodies.push(None);
        }
        if skip > 0 {
            skip -= 1;
            continue;
        }
        // "Creature cards you own that aren't on the battlefield have flash": compiled as
        // one ability for each zone (a continuous effect applies in one zone).
        if let Some((n, merged)) = off_battlefield_group(&abilities[i..]) {
            let line = r.ability(&merged);
            let line = line.replacen(" you own ", " you own that aren't on the battlefield ", 1);
            out.lines.push(line);
            skip = n - 1;
            continue;
        }
        if let Some((n, line)) = r
            .same_is_true_group(&abilities[i..])
            .or_else(|| draft_terms::removed_keywords_group(&abilities[i..]))
            .or_else(|| r.otherwise_group(&abilities[i..]))
            .or_else(|| r.exactly_one_static(&abilities[i..]))
            .or_else(|| r.cast_or_activate_group(&abilities[i..]))
            .or_else(|| r.once_each_turn_zones_group(&abilities[i..]))
            .or_else(|| r.once_each_turn_outside_or_graveyard(&abilities[i..]))
            .or_else(|| r.battlefield_or_graveyard_group(&abilities[i..]))
            .or_else(|| r.ignore_this_effect_group(&abilities[i..]))
            .or_else(|| r.cast_rules_line(&abilities[i..]))
            .or_else(|| r.copy_until_face_down_group(&abilities[i..]))
        {
            out.lines.push(line);
            skip = n - 1;
            continue;
        }
        if let Some(line) = r.chosen_keyword_modes(a) {
            out.lines.push(line);
            continue;
        }
        if let Some(line) = r.all_of_the_above(&abilities[..i], a) {
            out.lines.push(line);
            continue;
        }
        if let Some(n) = backup_n(a, &abilities[i + 1..]) {
            out.lines.push(format!("Backup {n}"));
            continue;
        }
        // CR 702.139a: the companion keyword and its condition are one line ("Companion —
        // Each permanent card in your starting deck has mana value 2 or less"), the
        // condition compiled after the keyword.
        if matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == crate::keywords::KeywordKind::Companion)
            && abilities.get(i + 1).is_some_and(|n| {
                matches!(&n.kind, AbilityKind::Static(s) if matches!(s.effect, StaticEffect::Companion(_)))
            })
        {
            continue;
        }
        // CR 702.73a: a printed changeling's "is every creature type" CDA is the keyword's
        // meaning, compiled next to it; it isn't printed separately.
        if prev_changeling && is_changeling_cda(a) {
            prev_changeling = false;
            continue;
        }
        prev_changeling = matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == crate::keywords::KeywordKind::Changeling);
        // Gift (CR 702.174): the keyword and the gift it gives are one line ("Gift a
        // card"); the gift is compiled as an ability that gives it if it was promised.
        if let Some(what) = gift_given(a) {
            if let Some(last) = out.lines.last() {
                if last == "Gift" {
                    out.lines.pop();
                }
            }
            out.lines.push(format!("Gift {what}"));
            continue;
        }
        // "~ is also a Cleric, Rogue, Warrior, and Wizard.": subtypes a CDA adds to the
        // object's own (CR 604.3a), in every zone.
        if let AbilityKind::Static(s) = &a.kind {
            if let (
                true,
                None,
                StaticEffect::Continuous {
                    affected: Filter::Source,
                    mods,
                },
            ) = (s.is_cda, &s.condition, &s.effect)
            {
                if let [Modification::AddSubtypes(v)] = mods.as_slice() {
                    let w: Vec<String> = v.iter().map(|x| x.to_string()).collect();
                    if !w.is_empty() {
                        out.lines.push(format!(
                            "~ is also {}.",
                            with_article(&join_list(&w, "and"))
                        ));
                        continue;
                    }
                }
            }
        }
        // "Equip {10}. This ability costs {X} less to activate, where X is ...".
        if let Some(line) = abilities.get(i + 1).and_then(|next| {
            r.keyword_with_own_cost(a, next)
                .or_else(|| r.flashback_with_reduction(a, next))
                .or_else(|| r.sacrifice_cost_with_copies(a, next))
        }) {
            out.lines.push(line);
            skip = 1;
            continue;
        }
        let line = r.ability(a);
        // CR 702.131a: ascend on an instant or sorcery is a spell ability, compiled next
        // to the keyword; it's the keyword's meaning, not printed separately.
        let ascend_spell = matches!(&a.kind, AbilityKind::Spell(s)
            if matches!(&s.body.effect, Effect::Custom(c) if c == "ascend:spell"));
        if ascend_spell && out.lines.last().is_some_and(|l| l == "Ascend") {
            continue;
        }
        out.lines.push(line);
        bodies.push(match &a.kind {
            AbilityKind::Triggered(t) if t.intervening_if.is_none() => {
                Some(format!("{:?}", t.body))
            }
            _ => None,
        });
    }
    while bodies.len() < out.lines.len() {
        bodies.push(None);
    }
    out.merged = merge_same_triggers(&out.lines, &bodies);
    if let Some(m) = &mut out.merged {
        merge_chapters(m);
    }
    // "{3}, {T} or {R}, {T}: ~ deals 1 damage to any target": one ability printed with
    // two costs, compiled as one ability for each.
    let base = out.merged.clone().unwrap_or_else(|| out.lines.clone());
    if let Some(m) = merge_alternative_costs(&base) {
        out.merged = Some(m);
    }
    merge_chapters(&mut out.lines);
    merge_shared_as_though(&mut out.lines);
    merge_copy_exceptions(&mut out.lines);
    out.gaps = std::mem::take(&mut r.gaps);
    out
}

/// Consecutive static abilities that are the same but for the zone of the cards they
/// affect, covering every zone but the battlefield a card can be played from: (how many,
/// the ability with the zone left out).
fn off_battlefield_group(abilities: &[Ability]) -> Option<(usize, Ability)> {
    fn split(a: &Ability) -> Option<(ZoneKind, String, StaticAbility)> {
        let AbilityKind::Static(s) = &a.kind else {
            return None;
        };
        let StaticEffect::Continuous { affected, mods } = &s.effect else {
            return None;
        };
        let Filter::And(v) = affected else {
            return None;
        };
        let zone = v.iter().find_map(|f| match f {
            Filter::InZone(z) => Some(*z),
            _ => None,
        })?;
        let rest: Vec<Filter> = v
            .iter()
            .filter(|f| !matches!(f, Filter::InZone(_)))
            .cloned()
            .collect();
        let mut s2 = s.clone();
        s2.effect = StaticEffect::Continuous {
            affected: Filter::And(rest),
            mods: mods.clone(),
        };
        let key = format!("{:?}{:?}", s2.effect, s2.condition);
        Some((zone, key, s2))
    }
    let (_, key, first) = split(abilities.first()?)?;
    let mut zones = Vec::new();
    for a in abilities {
        match split(a) {
            Some((z, k, _)) if k == key => zones.push(z),
            _ => break,
        }
    }
    let needed = [
        ZoneKind::Hand,
        ZoneKind::Graveyard,
        ZoneKind::Exile,
        ZoneKind::Library,
    ];
    if !needed.iter().all(|z| zones.contains(z)) || zones.contains(&ZoneKind::Battlefield) {
        return None;
    }
    let def = AbilityDef::new(AbilityKind::Static(first), "");
    Some((zones.len(), def))
}

/// See [`RenderedFace::merged`]: "When A, X." + "When B, X." = "When A or B, X."
/// Consecutive activated abilities that do the same with different costs, written as one
/// ability with either cost: "{3}, {T} or {R}, {T}: [effect]".
fn merge_alternative_costs(lines: &[String]) -> Option<Vec<String>> {
    let split = |l: &str| -> Option<(String, String)> {
        let (c, b) = l.split_once(": ")?;
        if c.is_empty() || c.contains(['"', '\n']) || c.contains("{alt:") {
            return None;
        }
        Some((c.to_string(), b.to_string()))
    };
    let mut out: Vec<String> = Vec::new();
    let mut any = false;
    let mut i = 0;
    while i < lines.len() {
        if let (Some((c1, b1)), Some((c2, b2))) =
            (split(&lines[i]), lines.get(i + 1).and_then(|l| split(l)))
        {
            if b1 == b2 {
                out.push(format!("{c1} or {c2}: {b1}"));
                any = true;
                i += 2;
                continue;
            }
        }
        out.push(lines[i].clone());
        i += 1;
    }
    any.then_some(out)
}

fn merge_same_triggers(lines: &[String], bodies: &[Option<String>]) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    let mut merged_any = false;
    let mut i = 0;
    while i < lines.len() {
        let mut line = lines[i].clone();
        while i + 1 < lines.len() && bodies[i].is_some() && bodies[i] == bodies[i + 1] {
            let next = &lines[i + 1];
            // The common ending is the effect; what's before it are the trigger events.
            let a: Vec<char> = line.chars().collect();
            let b: Vec<char> = next.chars().collect();
            let common = a
                .iter()
                .rev()
                .zip(b.iter().rev())
                .take_while(|(x, y)| x == y)
                .count();
            // The first ", " inside the common ending.
            let Some(k) = (a.len() - common..a.len().saturating_sub(1))
                .find(|&k| a[k] == ',' && a[k + 1] == ' ')
            else {
                break;
            };
            let kb = b.len() - (a.len() - k);
            let head_a: String = a[..k].iter().collect();
            let head_b: String = b[..kb].iter().collect();
            let tail: String = a[k + 2..].iter().collect();
            if tail.is_empty() {
                break;
            }
            let event_b = ["Whenever ", "When ", "At "]
                .iter()
                .find_map(|p| head_b.strip_prefix(p));
            let Some(event_b) = event_b else {
                break;
            };
            line = format!("{head_a} or {event_b}, {tail}");
            merged_any = true;
            i += 1;
        }
        out.push(line);
        i += 1;
    }
    merged_any.then_some(out)
}

/// CR 702.165a: "Backup N" means "When this creature enters, put N +1/+1 counters on
/// target creature. If that's another creature, it also gains the non-backup abilities of
/// this creature printed below this one until end of turn." An ability of that shape whose
/// granted abilities are exactly the ones after it renders as the keyword.
fn backup_n(a: &Ability, later: &[Ability]) -> Option<i32> {
    let AbilityKind::Triggered(t) = &a.kind else {
        return None;
    };
    if !matches!(t.trigger, TriggerCond::EntersBattlefield(Filter::Source))
        || t.intervening_if.is_some()
        || t.once_per_turn
        || t.do_once_per_turn
        || t.cant_be_countered
        || t.body.modal.is_some()
        || t.body.targets.len() != 1
        || !is_one_target_creature(&t.body.targets[0])
    {
        return None;
    }
    let Effect::Seq(v) = &t.body.effect else {
        return None;
    };
    let [Effect::AddCounters {
        what: Sel::Target(0),
        kind,
        n: Value::Const(n),
    }, Effect::If {
        cond: Condition::SelMatches(Sel::Target(0), Filter::Other),
        then,
        otherwise,
    }] = v.as_slice()
    else {
        return None;
    };
    if kind != "+1/+1" || !matches!(**otherwise, Effect::Noop) {
        return None;
    }
    let Effect::Modify {
        what: Sel::Target(0),
        mods,
        duration: Duration::EndOfTurn,
    } = &**then
    else {
        return None;
    };
    if mods.len() != later.len() {
        return None;
    }
    let same = mods.iter().zip(later).all(|(m, l)| match (m, &l.kind) {
        (Modification::AddKeyword(k), AbilityKind::Keyword(lk)) => k.kind == lk.kind,
        (Modification::AddAbility(g), lk) => format!("{:?}", g.kind) == format!("{lk:?}"),
        _ => false,
    });
    same.then_some(*n)
}

/// "Target creature", and nothing more.
fn is_one_target_creature(t: &TargetSpec) -> bool {
    let plain = TargetSpec::one(
        TargetKind::Object(Filter::Type(CardType::Creature)),
        t.text.clone(),
    );
    format!("{t:?}") == format!("{plain:?}")
}

/// Renders a single ability (for tests and diagnostics). Gaps are returned as `Err`.
pub fn render_ability(a: &Ability, info: &FaceInfo) -> Result<String, Vec<String>> {
    let mut r = Renderer::new(info);
    let s = r.ability(&as_read(a));
    if r.gaps.is_empty() {
        Ok(s)
    } else {
        Err(r.gaps)
    }
}

/// Renders all faces of a card.
pub fn render_card(def: &CardDef) -> Vec<RenderedFace> {
    let meld = meld_info(def);
    def.faces
        .iter()
        .map(|f| {
            let mut info = FaceInfo::of(f);
            info.meld = meld.clone();
            render_abilities(&f.chars.abilities, &info)
        })
        .collect()
}

/// The meld partner and result of half of a meld pair (CR 701.42, 713.1).
fn meld_info(def: &CardDef) -> Option<(String, String)> {
    let db = crate::card::CardDb::global();
    let result = def
        .related
        .iter()
        .find(|(k, _)| k == "meld_result")
        .map(|(_, n)| n.clone())?;
    let partner = db
        .get(&result)?
        .related
        .iter()
        .find(|(k, n)| k == "meld_part" && !n.eq_ignore_ascii_case(&def.name))
        .map(|(_, n)| n.clone())?;
    let p = db.get(&partner)?;
    let kind = p.faces.first().map(|f| f.chars.card_types)?;
    let noun = if kind.contains(CardType::Creature) {
        "creature"
    } else if kind.contains(CardType::Land) {
        "land"
    } else {
        "permanent"
    };
    Some((format!("a {noun} named {partner}"), result))
}

/// The noun an Aura's enchant keyword names ("creature", "land", "player").
/// The card an optional reveal additional cost of the spell reveals (see
/// [`FaceInfo::reveal_card`]).
fn reveal_card(abilities: &[Ability]) -> Option<crate::ability::Filter> {
    use crate::ability::*;
    abilities.iter().find_map(|a| {
        let AbilityKind::Static(s) = &a.kind else {
            return None;
        };
        let StaticEffect::CostModifier(CostModifier {
            applies_to: CostTarget::ThisSpell,
            change: CostChange::OptionalAdditionalCost { name, cost },
            ..
        }) = &s.effect
        else {
            return None;
        };
        if name.as_str() != crate::kw::revealed_or_controlled::REVEAL {
            return None;
        }
        cost.parts.iter().find_map(|p| match p {
            CostPart::RevealFromHand { filter, .. } => Some(filter.clone()),
            _ => None,
        })
    })
}

pub fn enchant_noun(abilities: &[Ability], info: &FaceInfo) -> Option<String> {
    for a in abilities {
        if let AbilityKind::Keyword(k) = &a.kind {
            if k.kind == crate::keywords::KeywordKind::Enchant {
                // "enchanted creature" for "Enchant creature you control".
                let mut k = k.clone();
                k.filter = k.filter.map(|f| effects::strip_controller(&f));
                let mut r = Renderer::new(info);
                let s = r.keyword_lower(&k);
                return s.strip_prefix("enchant ").map(|x| x.to_string());
            }
        }
    }
    // "When ~ enters, it becomes an Aura with enchant creature" (Rageform): the enchant
    // ability it gains.
    fn gained_enchant(e: &Effect) -> Option<crate::keywords::Keyword> {
        match e {
            Effect::Seq(v) => v.iter().find_map(gained_enchant),
            Effect::Modify {
                what: Sel::This,
                mods,
                ..
            } => mods.iter().find_map(|m| match m {
                Modification::AddKeyword(k) if k.kind == crate::keywords::KeywordKind::Enchant => {
                    Some(k.clone())
                }
                _ => None,
            }),
            _ => None,
        }
    }
    for a in abilities {
        if let AbilityKind::Triggered(t) = &a.kind {
            if let Some(mut k) = gained_enchant(&t.body.effect) {
                k.filter = k.filter.map(|f| effects::strip_controller(&f));
                let mut r = Renderer::new(info);
                let s = r.keyword_lower(&k);
                return s.strip_prefix("enchant ").map(|x| x.to_string());
            }
        }
    }
    None
}

/// What a gift ability gives: "a card" for `If(gift promised, Custom("gift:give:a card"))`.
fn gift_given(a: &Ability) -> Option<String> {
    let body = match &a.kind {
        AbilityKind::Spell(s) => &s.body,
        AbilityKind::Triggered(t) => &t.body,
        _ => return None,
    };
    // CR 702.174b: on a permanent, "When this permanent enters, if its gift cost was paid,
    // [effect]."
    if let AbilityKind::Triggered(t) = &a.kind {
        if matches!(t.trigger, TriggerCond::EntersBattlefield(Filter::Source))
            && matches!(&t.intervening_if, Some(Condition::CostPaid(c)) if c == "gift")
        {
            if let Effect::Custom(n) = &t.body.effect {
                return n.strip_prefix("gift:give:").map(|s| s.to_string());
            }
        }
    }
    if let Effect::If {
        cond: Condition::CostPaid(c),
        then,
        otherwise,
    } = &body.effect
    {
        if c == "gift" && matches!(otherwise.as_ref(), Effect::Noop) {
            if let Effect::Custom(n) = then.as_ref() {
                return n.strip_prefix("gift:give:").map(|s| s.to_string());
            }
        }
    }
    None
}

/// Whether a condition is "this Case is solved" (CR 720.3).
pub(crate) fn is_solved(c: &Condition) -> bool {
    matches!(c, Condition::Custom(n) if n == "case: is solved")
}

pub(crate) fn is_changeling_cda(a: &Ability) -> bool {
    matches!(&a.kind, AbilityKind::Static(s) if s.is_cda && s.condition.is_none() && matches!(&s.effect,
        StaticEffect::Continuous { affected: Filter::Source, mods } if matches!(mods.as_slice(), [Modification::AllCreatureTypes])))
}

/// "~ saddles Mounts and crews Vehicles as though its power were two greater.": one
/// sentence for two static abilities of the object that differ only in what it does
/// ("~ saddles Mounts as though ..." and "~ crews Vehicles as though ...").
/// "You may have ~ enter as a copy of any creature on the battlefield, except it has
/// haste": the exceptions (CR 707.9b) are part of the copy effect's sentence.
fn merge_copy_exceptions(lines: &mut Vec<String>) {
    let mut i = 0;
    while i + 1 < lines.len() {
        let next = lines[i + 1].clone();
        let rest = ["As ~it enters, except ", "As ~ enters, except "]
            .iter()
            .find_map(|p| next.strip_prefix(p));
        if let Some(rest) = rest {
            if lines[i].contains(" as a copy of ") && lines[i].ends_with('.') {
                let head = lines[i].trim_end_matches('.').to_string();
                lines[i] = format!("{head}, except {rest}");
                lines.remove(i + 1);
                continue;
            }
        }
        i += 1;
    }
}

pub(crate) fn merge_shared_as_though(lines: &mut Vec<String>) {
    let mut out: Vec<String> = Vec::new();
    for l in lines.drain(..) {
        if let Some(prev) = out.last_mut() {
            if let Some(m) = join_as_though(prev, &l) {
                *prev = m;
                continue;
            }
        }
        out.push(l);
    }
    *lines = out;
}

fn join_as_though(a: &str, b: &str) -> Option<String> {
    if let Some(j) = joined_lines::join_lines(a, b) {
        return Some(j);
    }
    // "~ can't block or be blocked by non-Spirit creatures."
    if let (Some((sa, oa)), Some((sb, ob))) = (
        a.trim_end_matches('.').split_once(" can't block "),
        b.trim_end_matches('.').split_once(" can't be blocked by "),
    ) {
        if sa == sb && oa == ob {
            return Some(format!("{sa} can't block or be blocked by {oa}."));
        }
    }
    // "~ can't attack or block alone." (two restrictions, one sentence).
    let (a0, b0) = (a.trim_end_matches('.'), b.trim_end_matches('.'));
    if let (Some(sa), Some(sb)) = (
        a0.strip_suffix(" can't attack alone"),
        b0.strip_suffix(" can't block alone"),
    ) {
        if sa == sb {
            return Some(format!("{sa} can't attack or block alone."));
        }
    }
    let (pa, ta) = a.split_once(" as though ")?;
    let (pb, tb) = b.split_once(" as though ")?;
    let (sa, va) = pa.split_once(' ')?;
    let (sb, vb) = pb.split_once(' ')?;
    (ta == tb && sa == sb && sa == "~").then(|| format!("{sa} {va} and {vb} as though {ta}"))
}

/// Saga chapters with the same effect are printed on one line ("II, III — ...",
/// CR 715.2b).
fn merge_chapters(lines: &mut Vec<String>) {
    let mut out: Vec<String> = Vec::new();
    for l in lines.drain(..) {
        if let (Some(prev), Some((num, eff))) = (out.last_mut(), split_chapter(&l)) {
            if let Some((pnum, peff)) = split_chapter(prev) {
                if peff == eff {
                    *prev = format!("{pnum}, {num} — {eff}");
                    continue;
                }
            }
        }
        out.push(l);
    }
    *lines = out;
}

fn split_chapter(l: &str) -> Option<(String, String)> {
    let (head, rest) = l.split_once(" — ")?;
    head.split(", ")
        .all(|n| roman_value(n).is_some())
        .then(|| (head.to_string(), rest.to_string()))
}

pub(crate) fn roman(n: u32) -> String {
    const R: [(u32, &str); 9] = [
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
        (0, ""),
        (0, ""),
        (0, ""),
        (0, ""),
    ];
    let mut n = n;
    let mut s = String::new();
    for (v, t) in R {
        while v > 0 && n >= v {
            s.push_str(t);
            n -= v;
        }
    }
    s
}

fn roman_value(s: &str) -> Option<u32> {
    (1..=20).find(|n| roman(*n) == s)
}

/// Grammatical number of a noun phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Num {
    One,
    Many,
}

/// The renderer: holds the state of the ability being rendered (its targets, which of
/// them have been mentioned) and the gaps found so far.
#[derive(Clone)]
pub struct Renderer<'a> {
    pub(crate) info: &'a FaceInfo,
    pub gaps: Vec<String>,
    /// Names for what the ability refers to, for a text a player reads during a game.
    pub(crate) names: Option<&'a dyn to_player::Naming>,
    /// See [`custom_extra::ExtraState`].
    pub(crate) extra: custom_extra::ExtraState,
    /// Target slots of the body being rendered.
    pub(crate) targets: Vec<TargetSpec>,
    /// The name of the token whose abilities are being rendered, which they call it by
    /// ("Jumblebones can't block").
    pub(crate) token_self: Option<String>,
    /// An earlier instruction of the sequence looked at the top card of your library, so
    /// "it" names that card ("you may cast it").
    pub(crate) top_looked: bool,
    /// The kind of cards the dig just looked for, in the plural ("reveal cards from the top
    /// of your library until you reveal two land cards"): "those land cards" after it.
    pub(crate) dug_kind: Option<String>,
    /// Which target slots have been introduced ("target creature") already; later
    /// mentions are anaphoric ("it").
    pub(crate) introduced: Vec<bool>,
    /// Nesting depth of quoted abilities (granted abilities refer to their own object as
    /// "this creature").
    pub(crate) quote_depth: u32,
    /// Rendering the parameter of a keyword granted without quotes ("Equipped creature has
    /// mobilize X, where X is its power"): the object that has the keyword is "it".
    pub(crate) granted_keyword: bool,
    /// Rendering a target's description right after the object itself was named (see
    /// [`Renderer::target_mention`]).
    pub(crate) self_before_target: bool,
    /// The last instruction rendered was performed by a player other than you ("If they
    /// do, ...").
    pub(crate) last_actor_other: bool,
    /// Inside an instruction performed as another player (`Effect::AsPlayer`), whose
    /// "you" is reworded for that player; text about the controller made there is marked
    /// with [`KEEP_YOU`] so it isn't.
    pub(crate) in_as_player: bool,
    /// Inside an instruction about the opponents of another player ("each of that
    /// player's opponents may draw a card"): that player, possessive.
    pub(crate) opponents_of: Option<String>,
    /// Within what each player does or is subject to in turn: "that player" is no one yet.
    pub(crate) each_in_turn: bool,
    /// See [`RenderedFace::static_if`].
    pub(crate) static_if: bool,
    /// The zone the ability being rendered functions from.
    pub(crate) zone: FunctionZone,
    /// The object itself was the last object mentioned (a trigger "When ~ attacks"), so
    /// cards refer to it as "it": rendered as `~it`, which the comparison matches with
    /// either "~" or "it".
    pub(crate) self_salient: bool,
    /// The activation cost of the ability being rendered exiles the object itself
    /// ("Exile ~ from your hand: ..."), so the card the cost moved is "~".
    pub(crate) cost_exiles_self: bool,
    /// Another object (one the trigger condition named, "it" for the triggering object)
    /// is what "it" refers to: the object itself is "~" until it's named again.
    pub(crate) other_salient: bool,
    /// The object itself was named in the clause being rendered while another object
    /// was "it" (see [`Renderer::me`]).
    pub(crate) self_named_in_clause: bool,
    /// The triggered ability being rendered triggers on the object this permanent is
    /// attached to leaving the battlefield ("When enchanted creature dies, return ~ from
    /// your graveyard ..."): by resolution the Aura is in the graveyard (CR 704.5m).
    pub(crate) attached_left: bool,
    /// Rendering a triggered ability, a replacement effect, or a delayed or reflexive
    /// trigger: an event is in scope, so "it" can be the object the event names. Outside
    /// one, a selection of the triggering object finds nothing (`Ctx::event` is unset),
    /// so it's a gap, not "it".
    pub(crate) event_scope: bool,
    /// The trigger condition is about the object itself ("Whenever ~ attacks"), so the
    /// triggering object is the object itself.
    pub(crate) trigger_is_self: bool,
    /// The trigger condition names the object itself and another object ("Whenever ~
    /// becomes blocked by a creature"): "it" is the object itself, "that creature" the
    /// other.
    pub(crate) trigger_self_and_other: bool,
    /// Numbers remembered by `Effect::StoreValue` ("X ..., where X is ..."): the value,
    /// and whether a later mention (rendered "X") needs its definition.
    pub(crate) stored_values: Vec<(Var, Value, bool)>,
    /// Card types of the subject of a "becomes" effect, when known ("It's still a land").
    pub(crate) subject_types: Vec<CardType>,
    /// Rendering an "each [noun]" phrase: "each creature your opponents control".
    pub(crate) each_mode: bool,
    /// Alternatives in a head noun join with "and" ("for each instant and sorcery card").
    pub(crate) alt_and: bool,
    /// Rendering a plural noun phrase whose alternatives are each named in full ("red
    /// spells and white spells").
    pub(crate) plural_alts: bool,
    /// The noun for a filter that names no type: "source" for damage sources.
    pub(crate) default_head: Option<&'static str>,
    /// Naming the source of a damage replacement: a type may say "source" too ("an
    /// instant or sorcery source you control").
    pub(crate) damage_source_noun: bool,
    /// The previous instruction was a clash ("If you win, ...", CR 701.30).
    pub(crate) after_clash: bool,
    /// The body of a triggered ability without an intervening "if" is a conditional
    /// effect: its condition is checked only as the ability resolves, so it's worded
    /// "[effect] if [condition]", not "if [condition], [effect]", which after a trigger
    /// condition is an intervening "if" clause (CR 603.4).
    pub(crate) trigger_body_if: bool,
    /// Selections stored in variables by the ability being rendered ("other creatures
    /// you control gain ..." stored, then modified): the first mention is the phrase.
    pub(crate) var_defs: Vec<(Var, Sel, bool)>,
    /// Variables stored by the ability's controller outside an instruction performed as
    /// another player: "you" in them stays the controller.
    pub(crate) outer_vars: Vec<Var>,
    /// Players stored in variables by the ability being rendered ("defending player",
    /// for "until the end of defending player's next turn").
    pub(crate) player_vars: Vec<(Var, PlayerRef)>,
    /// What the last instruction did to a group of objects ("permanents destroyed this
    /// way"), for counting them.
    pub(crate) it_done: Option<String>,
    /// The kind of counter the last instruction put on "it" (see `Effect::AddCounters`).
    pub(crate) counters_put: Option<CounterKind>,
    /// Rendering a value about an earlier moment ("the number of Mountains you control
    /// as you cast ~", "damage dealt by sources they controlled"): "you control" may be
    /// "you controlled".
    pub(crate) control_past: bool,
    /// Rendering a triggered ability whose event is excess damage dealt: its amount is
    /// "that excess damage" (CR 120.10).
    pub(crate) excess_trigger: bool,
    /// Rendering an ability that triggers on a spell "that targets one or more creatures": its
    /// targets are "those creatures", not the "that creature" of one "that targets only a
    /// single creature".
    pub(crate) several_spell_targets: bool,
    /// The player actions a triggered ability's event is one of ("Whenever you waterbend,
    /// earthbend, firebend, or airbend"), for "if you've done all four this turn".
    pub(crate) trigger_actions: Vec<smol_str::SmolStr>,
    /// Rendering a trigger event that triggers once for a whole batch of events
    /// (`BatchPer::Batch`): "one or more players", "one or more Humans".
    pub(crate) batch_once: bool,
    /// Rendering a trigger that triggers once per source of a batch of damage events.
    pub(crate) batch_per_source: bool,
    /// The instruction before is one the player must follow if able ("Sacrifice a
    /// creature. If you can't, ...").
    pub(crate) prev_mandatory: bool,
    /// An instruction of this ability milled cards ("from among the milled cards").
    pub(crate) milled: bool,
    /// Rendering an emblem's own abilities ("this emblem"): the quote depth they're at (an
    /// ability one of them grants to another object, quoted deeper, calls that object "~").
    pub(crate) in_emblem: Option<u32>,
    /// The kind of counter an instruction of this ability removed ("for each charge
    /// counter removed this way").
    pub(crate) removed_kind: Option<String>,
    /// How the trigger's player is called in the ability being rendered ("that spell's
    /// controller" for a targeting trigger).
    pub(crate) trigger_player: Option<&'static str>,
    /// A hand was just revealed: a card chosen from it is "from it".
    pub(crate) revealed_hand: bool,
    /// Whose hand that is (the player reference, as `Debug` writes it).
    pub(crate) revealed_hand_of: Option<String>,
    /// The object an earlier instruction moved, "it" from then on, is this one ("exile ~,
    /// then return her to the battlefield transformed").
    pub(crate) it_is_me: bool,
    /// The object of the trigger's event is this one ("whenever ~ attacks alone").
    pub(crate) event_is_mine: bool,
    /// Target slots an earlier instruction gave another controller: "that player" is still
    /// the one before.
    pub(crate) control_changed: Vec<u8>,
    /// Whose owner (`true`) or controller (`false`) the text named last: "that player".
    pub(crate) last_player: Option<(bool, Sel)>,
    /// Variables holding a choice of up to one object made by you ("you may choose a
    /// nonland card from it"): "if you do" is whether one was chosen.
    pub(crate) chosen_up_to_one: Vec<Var>,
    /// Variables holding one object chosen by an earlier instruction ("Choose a creature
    /// you control. Each other creature you control ...").
    pub(crate) chosen_one: Vec<Var>,
    /// What X stands for when the cost defined it ("for each storage counter removed this
    /// way").
    pub(crate) x_for_each: Option<String>,
    /// The trigger condition names an opponent ("a land an opponent controls enters").
    pub(crate) trigger_names_opponent: bool,
    /// The objects the triggered ability's intervening "if" says exist ("if you control
    /// one or more other creatures that spell could target"): "those creatures" later.
    pub(crate) intervening_exists: Option<Filter>,
    /// Rendering a static ability: a choice it refers to was made by another ability of
    /// the object, possibly more than once ("the last chosen color").
    pub(crate) in_static: bool,
    /// The quote depth of the static ability being rendered: its own text, not an ability
    /// it grants in quotes.
    pub(crate) static_quote_depth: Option<u32>,
    /// The keyword an activated ability is introduced by ("Boast — ...").
    pub(crate) keyword_ability: Option<crate::keywords::KeywordKind>,
    /// The head noun of what the cost sacrificed ("the sacrificed artifact").
    pub(crate) sacrificed: Option<String>,
    /// The last group of objects named ("all creatures you control"), for "them".
    pub(crate) last_group: Option<String>,
    /// What the last search did with the cards it found ("exiled", "put"), for "the
    /// cards exiled from their hand this way".
    pub(crate) search_verb: Option<&'static str>,
    /// Variables holding groups of objects (several), which later mentions call "them".
    pub(crate) plural_vars: Vec<Var>,
    /// The terms of the permissions to play cards being rendered.
    pub(crate) play_terms: Option<PlayTerms>,
    /// An earlier instruction of the sequence being rendered exiled objects.
    pub(crate) after_exile: bool,
    /// An earlier instruction had each player reveal the top card of their library.
    pub(crate) tops_revealed: bool,
    /// An earlier instruction drew cards, after the latest one that revealed cards.
    pub(crate) drew_since_reveal: bool,
    /// Rendering a permission given "during any turn [something happened]": the card
    /// leaves its usual duration ("for as long as it remains exiled") unsaid.
    pub(crate) any_turn_permission: bool,
    /// The players an opt-in choice being rendered recorded (who accepted, who did it),
    /// with what they did ("discarded a card" / "discard a card"), for "each player who
    /// doesn't" (see `opt_in.rs`).
    pub(crate) opt_in_vars: Vec<(Var, String, String)>,
    /// Variables an earlier instruction of the sequence being rendered filled with the
    /// objects it acted on, and what it did to them ("destroyed", "discarded"): "the
    /// number of creatures destroyed this way" (see `tail_parts.rs`).
    pub(crate) this_way: Vec<(Var, &'static str, Option<CardType>)>,
    /// What earlier instructions did, as known where a number was remembered
    /// (`Effect::StoreValue`): "where X is the number of creatures tapped this way" is
    /// worded after the sentence, where those instructions are out of scope.
    pub(crate) stored_this_way: Vec<(Var, &'static str, Option<CardType>)>,
    /// The target contexts outside the current one ([`Renderer::with_targets`]): a
    /// number remembered as an ability resolves can be about its targets, and be said in
    /// a delayed ability created then.
    pub(crate) target_stack: Vec<(Vec<TargetSpec>, Vec<bool>)>,
    /// What a target slot of the ability a cost change is about is called ("the
    /// creature it targets"), while a cost change of that ability is rendered.
    pub(crate) targeted_noun: Option<&'static str>,
    /// Rendering a noun phrase both with and without its shared qualities factored out
    /// (see `nouns::factor_or`).
    pub(crate) factoring: bool,
    /// The target an effect done "for each" target is about (a single target).
    pub(crate) each_target: Option<u8>,
    /// Targets remembered in variables, first mentioned through them: (variable, target
    /// phrase, mentioned yet).
    pub(crate) target_vars: Vec<(Var, String, bool)>,
    /// The static ability being rendered grants abilities to an Equipment ("As long as
    /// enchanted permanent is an Equipment, it has \"Equipped creature has flying.\"").
    pub(crate) grants_to_equipment: bool,
    /// The quote depth of an ability granted to an Equipment: there, the object the
    /// ability's holder is attached to is "equipped creature".
    pub(crate) equipment_holder_depth: Option<u32>,
    /// The numbers an enclosing condition compares ("if you have fewer than seven cards
    /// in hand"): their difference is "the difference".
    pub(crate) compared: Vec<(Value, Value)>,
    /// The words of a vote earlier in the ability ("grace", "condemnation"), and what the
    /// players voted for when they voted for objects ("permanent").
    pub(crate) vote_words: Vec<String>,
    pub(crate) vote_noun: Option<String>,
    /// The single object an instruction done "for each" of it is done to ("it"), for
    /// instructions about the iterated object.
    pub(crate) for_each_subject: Option<String>,
    /// Rendering a triggered ability that triggers on an attack: the active player is the
    /// attacking player.
    pub(crate) attack_trigger: bool,
    /// Rendering a triggered ability that triggers when a creature blocks or becomes
    /// blocked by a creature: the triggering object is the other creature.
    pub(crate) block_pair_trigger: bool,
    /// Rendering a triggered ability that triggers when a creature dealt damage by the
    /// enchanted or equipped creature dies: the latter can be "that creature".
    pub(crate) attached_damager_trigger: bool,
    /// The target player who is the subject of the instruction being rendered: named
    /// again in it, "they" (see `effects.rs`, life gained or lost).
    pub(crate) they_target: Option<u8>,
}

impl<'a> Renderer<'a> {
    /// Runs `f`; when it says nothing, undoes whatever it changed (targets mentioned,
    /// gaps, the object last named), so another wording can be tried.
    pub(crate) fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        let before = self.clone();
        let r = f(self);
        if r.is_none() {
            *self = before;
        }
        r
    }

    /// Renders two wordings of the same thing from the same state (each sees the state
    /// as it was before either), keeping the state the second leaves and the gaps of both.
    pub(crate) fn two_ways(
        &mut self,
        a: impl FnOnce(&mut Self) -> String,
        b: impl FnOnce(&mut Self) -> String,
    ) -> (String, String) {
        let before = self.clone();
        let x = a(self);
        let gaps = std::mem::take(&mut self.gaps);
        *self = before;
        let y = b(self);
        for g in gaps {
            if !self.gaps.contains(&g) {
                self.gaps.push(g);
            }
        }
        (x, y)
    }

    pub fn new(info: &'a FaceInfo) -> Renderer<'a> {
        Renderer {
            info,
            gaps: Vec::new(),
            names: None,
            extra: Default::default(),
            targets: Vec::new(),
            token_self: None,
            top_looked: false,
            dug_kind: None,
            introduced: Vec::new(),
            quote_depth: 0,
            grants_to_equipment: false,
            equipment_holder_depth: None,
            compared: Vec::new(),
            vote_words: Vec::new(),
            vote_noun: None,
            for_each_subject: None,
            attack_trigger: false,
            block_pair_trigger: false,
            attached_damager_trigger: false,
            they_target: None,
            granted_keyword: false,
            self_before_target: false,
            last_actor_other: false,
            in_as_player: false,
            opponents_of: None,
            each_in_turn: false,
            static_if: false,
            zone: FunctionZone::Battlefield,
            self_salient: false,
            cost_exiles_self: false,
            other_salient: false,
            self_named_in_clause: false,
            attached_left: false,
            event_scope: false,
            trigger_is_self: false,
            trigger_self_and_other: false,
            stored_values: Vec::new(),
            subject_types: Vec::new(),
            each_mode: false,
            alt_and: false,
            plural_alts: false,
            default_head: None,
            damage_source_noun: false,
            after_clash: false,
            trigger_body_if: false,
            sacrificed: None,
            search_verb: None,
            last_group: None,
            var_defs: Vec::new(),
            outer_vars: Vec::new(),
            player_vars: Vec::new(),
            it_done: None,
            counters_put: None,
            control_past: false,
            excess_trigger: false,
            several_spell_targets: false,
            trigger_actions: Vec::new(),
            batch_once: false,
            batch_per_source: false,
            prev_mandatory: false,
            milled: false,
            in_emblem: None,
            removed_kind: None,
            trigger_player: None,
            revealed_hand: false,
            revealed_hand_of: None,
            it_is_me: false,
            event_is_mine: false,
            control_changed: Vec::new(),
            last_player: None,
            chosen_up_to_one: Vec::new(),
            chosen_one: Vec::new(),
            x_for_each: None,
            trigger_names_opponent: false,
            intervening_exists: None,
            in_static: false,
            static_quote_depth: None,
            keyword_ability: None,
            plural_vars: Vec::new(),
            play_terms: None,
            after_exile: false,
            tops_revealed: false,
            drew_since_reveal: false,
            any_turn_permission: false,
            opt_in_vars: Vec::new(),
            this_way: Vec::new(),
            stored_this_way: Vec::new(),
            each_target: None,
            target_vars: Vec::new(),
            target_stack: Vec::new(),
            targeted_noun: None,
            factoring: false,
        }
    }

    /// Records a node that can't be rendered; returns a visible marker for the output.
    pub fn gap(&mut self, what: impl Into<String>) -> String {
        let w = what.into();
        let marker = format!("⟨{w}⟩");
        self.gaps.push(w);
        marker
    }

    /// Runs `f` with a fresh target context for `targets`, restoring the outer one after.
    pub(crate) fn with_targets<T>(
        &mut self,
        targets: &[TargetSpec],
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let saved_t = std::mem::replace(&mut self.targets, targets.to_vec());
        let saved_i = std::mem::replace(&mut self.introduced, vec![false; targets.len()]);
        let saved_c = std::mem::take(&mut self.control_changed);
        let saved_p = std::mem::take(&mut self.last_player);
        self.target_stack.push((saved_t.clone(), saved_i.clone()));
        let out = f(self);
        self.target_stack.pop();
        self.control_changed = saved_c;
        self.last_player = saved_p;
        // Targets that the effect never mentions still have to appear.
        let missing: Vec<usize> = (0..self.targets.len())
            .filter(|i| !self.introduced[*i])
            .collect();
        for i in missing {
            let t = self.target_phrase(i as u8);
            self.gaps
                .push(format!("target slot {i} never mentioned ({t})"));
        }
        // The words with which its player is asked to choose it.
        if self.names.is_none() {
            for (i, _) in targets
                .iter()
                .enumerate()
                .filter(|(_, t)| t.text.is_empty())
            {
                self.gaps.push(format!("target slot {i} has no text"));
            }
        }
        self.targets = saved_t;
        self.introduced = saved_i;
        out
    }

    /// The self-reference.
    /// The first mention in an ability is "~"; later ones may be "it" (`~it`). While
    /// another object is "it" (the trigger condition named one, or the triggering object
    /// was just called "it"), the object itself is "~"; naming it makes it "it" again from
    /// the next clause on ("Whenever a land enters, put a counter on ~. It gains
    /// flying."), but not in the rest of the same clause ("~ deals 2 damage to it": "it"
    /// is the other object).
    pub(crate) fn me(&mut self) -> String {
        if self.in_emblem == Some(self.quote_depth) {
            return "{alt:this emblem|~}".into();
        }
        // A token's own abilities name it ("Jumblebones can't block") or say "this
        // creature" (which the comparison reads as the object itself).
        if let Some(n) = self.token_self.clone() {
            if self.self_salient && !self.other_salient {
                return format!("{{alt:~it|{n}}}");
            }
            self.self_salient = true;
            if self.other_salient {
                self.self_named_in_clause = true;
            }
            return format!("{{alt:~|{n}}}");
        }
        if self.self_salient && !self.other_salient {
            "~it".to_string()
        } else {
            self.self_salient = true;
            if self.other_salient {
                self.self_named_in_clause = true;
            }
            "~".to_string()
        }
    }

    /// Starts rendering a new clause (an instruction or a condition): the object itself,
    /// if the previous clause named it, is now what "it" refers to.
    pub(crate) fn new_clause(&mut self) {
        if self.self_named_in_clause {
            self.self_named_in_clause = false;
            self.other_salient = false;
        }
    }

    /// Renders an ability in a nested position (a quoted granted ability, an emblem's or a
    /// token's ability).
    pub(crate) fn nested_ability(&mut self, a: &Ability) -> String {
        let saved_t = std::mem::take(&mut self.targets);
        let saved_i = std::mem::take(&mut self.introduced);
        let saved_s = self.self_salient;
        let saved_o = std::mem::replace(&mut self.other_salient, false);
        let saved_n = std::mem::replace(&mut self.self_named_in_clause, false);
        let saved_ts = std::mem::replace(&mut self.trigger_is_self, false);
        let saved_me = self.it_is_me;
        let saved_v = std::mem::take(&mut self.var_defs);
        let saved_ov = std::mem::take(&mut self.outer_vars);
        let saved_p = std::mem::take(&mut self.plural_vars);
        let saved_eq = self.equipment_holder_depth;
        let saved_ge = std::mem::replace(&mut self.grants_to_equipment, false);
        self.quote_depth += 1;
        if saved_ge {
            self.equipment_holder_depth = Some(self.quote_depth);
        }
        let s = self.ability(a);
        self.quote_depth -= 1;
        self.equipment_holder_depth = saved_eq;
        self.grants_to_equipment = saved_ge;
        self.var_defs = saved_v;
        self.outer_vars = saved_ov;
        self.plural_vars = saved_p;
        self.targets = saved_t;
        self.introduced = saved_i;
        self.self_salient = saved_s;
        self.other_salient = saved_o;
        self.self_named_in_clause = saved_n;
        self.trigger_is_self = saved_ts;
        self.it_is_me = saved_me;
        s
    }

    /// One ability.
    pub fn ability(&mut self, a: &Ability) -> String {
        self.self_salient = false;
        self.extra.x_paid = false;
        self.extra.x_energy = false;
        self.var_defs.clear();
        self.outer_vars.clear();
        self.it_done = None;
        self.milled = false;
        self.tops_revealed = false;
        self.drew_since_reveal = false;
        self.removed_kind = None;
        self.plural_vars.clear();
        self.target_vars.clear();
        self.stored_values.clear();
        self.stored_this_way.clear();
        self.trigger_player = None;
        self.intervening_exists = None;
        self.revealed_hand = false;
        self.revealed_hand_of = None;
        self.it_is_me = false;
        self.chosen_up_to_one.clear();
        self.chosen_one.clear();
        self.x_for_each = None;
        self.sacrificed = None;
        self.vote_words.clear();
        self.vote_noun = None;
        self.last_group = None;
        self.trigger_names_opponent = false;
        self.excess_trigger = false;
        self.several_spell_targets = false;
        let saved_scope = std::mem::replace(
            &mut self.event_scope,
            // A step trigger ("at the beginning of your upkeep") has no event object.
            matches!(&a.kind, AbilityKind::Triggered(t)
                if !matches!(t.trigger, TriggerCond::BeginningOf { .. })),
        );
        let s = self.ability_kind(a);
        self.event_scope = saved_scope;
        s
    }

    fn ability_kind(&mut self, a: &Ability) -> String {
        match &a.kind {
            AbilityKind::Spell(s) => self.body(&s.body),
            AbilityKind::Activated(act) => {
                self.keyword_ability = crate::keyword_impls::ability_from_keyword(a);
                let s = self.activated(act);
                self.keyword_ability = None;
                // "Exhaust — {2}{R}: ..." (CR 702.177a), "Power-up — ...", "Boast — ...":
                // keywords that modify the activated ability they introduce, recognized
                // the same way the engine recognizes them.
                match crate::keyword_impls::ability_from_keyword(a) {
                    Some(k) => format!("{} — {s}", k.name()),
                    None => s,
                }
            }
            AbilityKind::Triggered(t) => self.triggered(t),
            AbilityKind::Static(s) => {
                let saved = std::mem::replace(
                    &mut self.grants_to_equipment,
                    statics::grants_to_equipment(s),
                );
                let saved_static = std::mem::replace(&mut self.in_static, true);
                let saved_depth = self.static_quote_depth.replace(self.quote_depth);
                let t = self.static_ability(s);
                self.in_static = saved_static;
                self.static_quote_depth = saved_depth;
                self.grants_to_equipment = saved;
                t
            }
            AbilityKind::Keyword(k) => self.keyword(k),
            AbilityKind::Unsupported(_) => self.gap("unsupported ability"),
        }
    }

    /// A body: targets + effect, or modes.
    pub(crate) fn body(&mut self, b: &Body) -> String {
        // Modes that are only target descriptions for one instruction (Call Damage
        // Control): worded as that instruction about each mode's target, as compare.rs
        // words the card's text.
        if let Some(m) = crate::oracle::patterns::target_description_modes::instruction_modes(b) {
            return self.modal(&m);
        }
        self.check_target_conditions(&b.targets, &b.effect);
        for mode in b.modal.iter().flat_map(|m| &m.modes) {
            self.check_target_conditions(&mode.targets, &mode.effect);
        }
        if let Some(m) = &b.modal {
            let head = self.with_targets(&b.targets, |r| {
                let e = r.effect_sentences(&b.effect);
                e
            });
            let modes = self.modal(m);
            if head.is_empty() {
                return modes;
            }
            return format!("{head} {modes}");
        }
        // "For each opponent, destroy up to one target artifact that player controls"
        // (targets chosen once for each such player).
        let per_player = b.targets.iter().find_map(|t| t.per_player.clone());
        let self_named = self.self_salient;
        let before = self.clone();
        let s = self.with_targets(&b.targets, |r| {
            let s = r.effect_sentences(&b.effect);
            let s = r.choose_unmentioned_targets(s);
            r.define_stored_x(s)
        });
        let mut s = where_x_self_pronoun(&s, self_named);
        // What's divided among the targets is announced with them (CR 601.2d).
        if b.targets.iter().any(|t| t.divide.is_some())
            && !["divide", "Distribute", "distribute"]
                .iter()
                .any(|w| s.contains(w))
        {
            s.push_str(&self.gap("a division among targets"));
        }
        // "Choose any number of target creatures. Each of those creatures gains persist
        // until end of turn.": several targets of one instruction named first (as they're
        // chosen, CR 601.2c), then referred to. (Only for wordings without markup: the
        // comparison doesn't look inside alternatives nested in alternatives.)
        let s = match self.targets_named_first(before, b) {
            Some(first)
                if !s.contains('{')
                    && !first.contains('{')
                    && !s.contains('X')
                    && !first.contains('X') =>
            {
                format!("{{alt:{s}|{first}}}")
            }
            _ => s,
        };

        match per_player {
            Some(pf) => {
                let n = self.player_filter_noun(&pf, Num::One);
                format!("For each {n}, {s}")
            }
            None => s,
        }
    }

    /// The body worded with its one target slot, of several objects, named first ("Choose
    /// any number of target creatures. ..."), from the state `before` the body was
    /// rendered; the state stays as the usual wording left it. None if that wording has
    /// gaps the usual one doesn't, or the body isn't one instruction about such targets.
    fn targets_named_first(&mut self, before: Self, b: &Body) -> Option<String> {
        let [t] = b.targets.as_slice() else {
            return None;
        };
        let many = t.max.as_const().is_some_and(|m| m > 1);
        if !many
            || b.modal.is_some()
            || matches!(b.effect, Effect::Seq(_))
            || t.chosen_by.is_some()
            || t.chosen_by_opponent
            || t.per_player.is_some()
            || t.divide.is_some()
        {
            return None;
        }
        let after = std::mem::replace(self, before);
        let gaps = self.gaps.len();
        let first = self.with_targets(&b.targets, |r| {
            let t = r.target_mention(0, players::Case::Obj);
            let s = r.effect_sentences(&b.effect);
            format!("choose {t}. {s}")
        });
        let ok = self.gaps.len() == gaps;
        *self = after;
        ok.then_some(first)
    }

    /// "You draw X cards and you lose X life, where X is ...": the number the
    /// instructions remembered (`Effect::StoreValue`), defined once, at the end of the
    /// sentence that last mentions it.
    fn define_stored_x(&mut self, s: String) -> String {
        let mut defs: Vec<Value> = Vec::new();
        for (_, v, used) in self.stored_values.iter_mut() {
            if *used {
                *used = false;
                if !defs.iter().any(|d| format!("{d:?}") == format!("{v:?}")) {
                    defs.push(v.clone());
                }
            }
        }
        let s = s.replace(", where X is X", "");
        match defs.as_slice() {
            [] => s,
            [v] => {
                let saved = self.this_way.clone();
                self.this_way.extend(self.stored_this_way.clone());
                let w = self.outer_value(v);
                self.this_way = saved;
                if w == "X" || s.contains(&format!(", where X is {w}")) {
                    return s;
                }
                let last_x = s
                    .match_indices('X')
                    .filter(|(i, _)| {
                        let b = s.as_bytes();
                        (*i == 0 || !b[i - 1].is_ascii_alphanumeric())
                            && b.get(i + 1).is_none_or(|c| !c.is_ascii_alphanumeric())
                    })
                    .map(|(i, _)| i)
                    .last()
                    .unwrap_or(0);
                let end = s[last_x..]
                    .find(". ")
                    .map(|j| last_x + j)
                    .unwrap_or_else(|| s.trim_end_matches('.').len());
                format!("{}, where X is {w}{}", &s[..end], &s[end..])
            }
            _ => self.gap("several remembered numbers"),
        }
    }

    /// A number remembered by `Effect::StoreValue`, as "X" (see [`Self::body`]).
    pub(crate) fn stored_x(&mut self, v: &Value) -> Option<String> {
        let Value::Var(n) = v else {
            return None;
        };
        let e = self.stored_values.iter_mut().find(|(x, _, _)| x == n)?;
        // How many the instruction before it did ("Remove all +1/+1 counters from target
        // creature you control. Draw that many cards."): said as that where it's used.
        if matches!(e.1, Value::Prev) {
            return None;
        }
        e.2 = true;
        Some("X".into())
    }

    fn modal(&mut self, m: &Modal) -> String {
        // CR 702.172a: spree means "choose one or more modes; as an additional cost,
        // pay the costs of each chosen mode", which its "+ [cost] — [effect]" lines say.
        if self.info.spree
            && m.per_mode_cost
            && matches!(m.chooser, ModeChooser::Controller)
            && m.min.as_const() == Some(1)
            && m.max.as_const().is_none_or(|b| b as usize >= m.modes.len())
            && !m.optional
            && !m.allow_repeat
            && m.modes.iter().all(|x| x.cost.is_some())
        {
            let mut lines = Vec::new();
            for mode in &m.modes {
                let cost = mode.cost.as_ref().map(|c| self.cost(c)).unwrap_or_default();
                let text = self.with_targets(&mode.targets, |r| r.effect_sentences(&mode.effect));
                lines.push(format!("+ {cost} — {text}"));
            }
            return lines.join("\n");
        }
        // CR 702.183a: tiered means "choose one mode; as an additional cost, pay the cost
        // of the chosen mode", which its "• [cost] — [effect]" bullets say.
        if self.info.tiered
            && m.per_mode_cost
            && matches!(m.chooser, ModeChooser::Controller)
            && m.min.as_const() == Some(1)
            && m.max.as_const() == Some(1)
            && !m.optional
            && !m.allow_repeat
            && m.modes.iter().all(|x| x.cost.is_some())
        {
            let mut lines = Vec::new();
            for mode in &m.modes {
                let cost = mode.cost.as_ref().map(|c| self.cost(c)).unwrap_or_default();
                let text = self.with_targets(&mode.targets, |r| r.effect_sentences(&mode.effect));
                lines.push(format!("• {cost} — {text}"));
            }
            return lines.join("\n");
        }
        let mut head = match &m.chooser {
            ModeChooser::Controller => "choose".to_string(),
            ModeChooser::Opponent => "an opponent chooses".to_string(),
            ModeChooser::Random | ModeChooser::RandomUnless(_) => "choose".to_string(),
            ModeChooser::Pawprints(n) => format!("choose up to {n} {{P}} worth of modes"),
            ModeChooser::Unchosen { .. } => "choose".to_string(),
        };
        if !matches!(m.chooser, ModeChooser::Pawprints(_)) {
            let count = match (m.min.as_const(), m.max.as_const()) {
                (Some(a), Some(b)) if a == b => self.count_word(a),
                (Some(0), Some(b)) => format!("up to {}", self.count_word(b)),
                (Some(1), Some(2)) if m.modes.len() == 2 => "one or both".to_string(),
                (Some(1), Some(b)) if b as usize >= m.modes.len() && b > 1 => {
                    "one or more".to_string()
                }
                (Some(a), Some(b)) => format!("{} or {}", self.count_word(a), self.count_word(b)),
                (Some(1), None) if m.per_mode_cost => "one or more".to_string(),
                // "Choose one. If ~ was cast using teamwork, choose both instead." (the
                // minimum may change with the maximum)
                (min, None)
                    if matches!(&m.max, Value::If(..))
                        && (min.is_some() || format!("{:?}", m.min) == format!("{:?}", m.max)) =>
                {
                    let a = match (min, &m.max) {
                        (Some(a), _) => a,
                        (None, Value::If(_, _, no)) => no.as_const().unwrap_or(1),
                        _ => 1,
                    };
                    let Value::If(c, yes, no) = &m.max else {
                        return self.gap("modal max");
                    };
                    // The modes are chosen as the spell is cast (CR 601.2b), so that's
                    // when the condition is checked; cards may say so.
                    let c = format!("{} {{opt:as you cast ~}}", self.condition(c));
                    let no_s = match no.as_ref() {
                        Value::Const(n) if *n == a => self.count_word(*n),
                        other => self.value(other),
                    };
                    let yes_s = match yes.as_ref() {
                        Value::Const(2) if m.modes.len() == 2 => "both".to_string(),
                        Value::Const(n) if *n as usize >= m.modes.len() && a == 1 => {
                            "one or more".to_string()
                        }
                        Value::Const(n) => self.count_word(*n),
                        other => self.value(other),
                    };
                    // The minimum stays: "you may choose both instead" (CR 700.2).
                    if min.is_some()
                        && !matches!(no.as_ref(), Value::Const(n) if *n != a)
                        && !yes_s.contains(" or ")
                    {
                        format!("{no_s}. If {c}, you may choose {yes_s} instead")
                    } else {
                        format!("{no_s}. If {c}, choose {yes_s} instead")
                    }
                }
                // "Choose one. If this spell was kicked, choose any number instead": none
                // to all of them when the condition holds.
                (None, None)
                    if matches!((&m.min, &m.max), (Value::If(c1, y1, n1), Value::If(c2, y2, n2))
                        if format!("{c1:?}") == format!("{c2:?}")
                            && y1.as_const() == Some(0)
                            && n1.as_const() == Some(1)
                            && n2.as_const() == Some(1)
                            && y2.as_const().is_some_and(|k| k as usize >= m.modes.len())) =>
                {
                    let Value::If(c, _, _) = &m.min else {
                        return self.gap("modal min");
                    };
                    let c = format!("{} {{opt:as you cast ~}}", self.condition(c));
                    format!("one. If {c}, choose any number instead")
                }
                // "choose up to X, where X is the number of Lesson cards in your graveyard".
                _ if !matches!(m.max, Value::X) && m.min.as_const() == Some(0) => {
                    let v = self.value(&m.max);
                    format!("up to X, where X is {v}")
                }
                // "When you pay this cost one or more times, choose up to that many":
                // the times it was paid.
                _ if matches!(m.max, Value::X) && self.extra.x_paid => "up to that many".into(),
                // "Choose X": exactly that many modes.
                _ if format!("{:?}", m.min) == format!("{:?}", m.max) => self.value(&m.max),
                _ => {
                    let v = self.value(&m.max);
                    format!("up to {v}")
                }
            };
            head = format!("{head} {count}");
            // "You may choose two" (Shadrix Silverquill): that many modes or none.
            if m.optional {
                head = format!("you may {head}");
            }
            match &m.chooser {
                ModeChooser::Random => head.push_str(" at random"),
                ModeChooser::RandomUnless(c) => {
                    let c = self.condition(c);
                    head.push_str(&format!(" at random. If {c}, you choose one instead"));
                }
                ModeChooser::Unchosen { this_turn } => {
                    head.push_str(" that hasn't been chosen");
                    if *this_turn {
                        head.push_str(" this turn");
                    }
                }
                _ => {}
            }
        }
        let mut s = format!("{head} —");
        if m.allow_repeat {
            s = format!("{head}. You may choose the same mode more than once.");
        }
        if m.different_players {
            s = format!("{head}. Each mode must target a different player.");
        }
        for mode in &m.modes {
            let cost = mode.cost.as_ref().map(|c| self.cost(c));
            let text = self.with_targets(&mode.targets, |r| {
                let s = r.effect_sentences(&mode.effect);
                // "where X is ...": a number the mode's instructions remembered.
                r.define_stored_x(s)
            });
            let pp = mode.pawprints();
            let mut prefix = String::new();
            if pp > 0 {
                prefix = format!("{} — ", "{P}".repeat(pp as usize));
            }
            match cost {
                Some(c) => s.push_str(&format!("\n• {prefix}{c} — {text}")),
                None => s.push_str(&format!("\n• {prefix}{text}")),
            }
        }
        s
    }

    /// "a"/"an"/"two"... for a count of objects.
    pub(crate) fn count_word(&self, n: i32) -> String {
        match n {
            1 => "one".into(),
            n => number_word(n),
        }
    }
}

/// Cardinal number words as printed on cards ("two", "ten"; larger numbers as digits).
/// The two numbers a condition compares ("if you have fewer than seven cards in hand").
pub(crate) fn compared_values(c: &Condition) -> Option<(Value, Value)> {
    match c {
        Condition::Compare(a, Cmp::Lt | Cmp::Gt | Cmp::Le | Cmp::Ge, b) => {
            Some((a.clone(), b.clone()))
        }
        _ => None,
    }
}

pub fn number_word(n: i32) -> String {
    const W: [&str; 21] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    if (0..=20).contains(&n) {
        W[n as usize].to_string()
    } else {
        n.to_string()
    }
}

/// Ordinal words ("second", "third").
pub fn ordinal_word(n: u32) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        4 => "fourth".into(),
        5 => "fifth".into(),
        6 => "sixth".into(),
        7 => "seventh".into(),
        8 => "eighth".into(),
        9 => "ninth".into(),
        10 => "tenth".into(),
        n => format!("{n}th"),
    }
}

/// "a" or "an" before a word.
pub fn article(next: &str) -> &'static str {
    let w = next.trim_start_matches(['"', '(']).to_lowercase();
    let vowel_sound = w.starts_with(['a', 'e', 'i', 'o'])
        || (w.starts_with('u') && !w.starts_with("uni") && !w.starts_with("use"))
        || w.starts_with("x ")
        || w.starts_with("8")
        || w.starts_with("11")
        || w.starts_with("18");
    if vowel_sound && !w.starts_with("one") {
        "an"
    } else {
        "a"
    }
}

/// `a`/`an` + phrase.
pub fn with_article(phrase: &str) -> String {
    format!("{} {phrase}", article(phrase))
}

/// English plural of a noun (the last word of a phrase).
pub fn plural(phrase: &str) -> String {
    // "card with different names" → "cards with different names": the head noun.
    if let Some((head, rest)) = phrase.split_once(" with ") {
        if !head.is_empty() && !head.contains('{') {
            return format!("{} with {rest}", plural(head));
        }
    }
    let (head, last) = match phrase.rsplit_once(' ') {
        Some((h, l)) => (format!("{h} "), l),
        None => (String::new(), phrase),
    };
    let p = plural_word(last);
    format!("{head}{p}")
}

/// The singular of a plural phrase made by [`plural`] ("Heroes" → "Hero", "sorceries"
/// → "sorcery").
pub fn singular(phrase: &str) -> String {
    let (head, last) = match phrase.rsplit_once(' ') {
        Some((h, l)) => (format!("{h} "), l),
        None => (String::new(), phrase),
    };
    let mut cands: Vec<String> = Vec::new();
    if let Some(r) = last.strip_suffix("ies") {
        cands.push(format!("{r}y"));
    }
    if let Some(r) = last.strip_suffix("es") {
        cands.push(r.to_string());
    }
    if let Some(r) = last.strip_suffix('s') {
        cands.push(r.to_string());
    }
    cands.push(last.to_string());
    let one = cands
        .iter()
        .find(|c| plural_word(c) == last)
        .cloned()
        .unwrap_or_else(|| last.trim_end_matches('s').to_string());
    format!("{head}{one}")
}

fn plural_word(w: &str) -> String {
    let irregular = [
        ("Elf", "Elves"),
        ("Dwarf", "Dwarves"),
        ("Wolf", "Wolves"),
        ("Werewolf", "Werewolves"),
        ("Mouse", "Mice"),
        ("Ox", "Oxen"),
        ("Fungus", "Fungi"),
        ("Pegasus", "Pegasi"),
        ("Cyclops", "Cyclopes"),
        ("Plains", "Plains"),
        ("Equipment", "Equipment"),
        ("Sphinx", "Sphinxes"),
        ("Phenomenon", "Phenomena"),
        ("phenomenon", "phenomena"),
        ("Octopus", "Octopuses"),
        ("Mercenary", "Mercenaries"),
        ("Fish", "Fish"),
        ("Sheep", "Sheep"),
        ("Moonfolk", "Moonfolk"),
        ("Kithkin", "Kithkin"),
        ("Merfolk", "Merfolk"),
        ("Kor", "Kor"),
        ("Samurai", "Samurai"),
        ("Eldrazi", "Eldrazi"),
        ("Spacecraft", "Spacecraft"),
        ("Nephilim", "Nephilim"),
        ("Ainur", "Ainur"),
        ("Jackal", "Jackals"),
        ("Ninja", "Ninjas"),
        ("Thopter", "Thopters"),
        ("Homunculus", "Homunculi"),
        ("Aurochs", "Aurochs"),
        ("Hero", "Heroes"),
        // "each other attacking Kavu", "protection from Kavu".
        ("Kavu", "Kavu"),
    ];
    for (s, p) in irregular {
        if w == s {
            return p.to_string();
        }
    }
    if w.ends_with('}') || w.is_empty() || w == "~" {
        return w.to_string();
    }
    let lower = w.to_lowercase();
    if lower.ends_with('y')
        && !lower.ends_with("ay")
        && !lower.ends_with("ey")
        && !lower.ends_with("oy")
        && !lower.ends_with("uy")
    {
        return format!("{}ies", &w[..w.len() - 1]);
    }
    if lower.ends_with('s')
        || lower.ends_with('x')
        || lower.ends_with("ch")
        || lower.ends_with("sh")
        || lower.ends_with('z')
    {
        return format!("{w}es");
    }
    format!("{w}s")
}

/// Joins items as an English list: "a", "a or b", "a, b, or c".
pub fn join_list(items: &[String], conj: &str) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        2 => format!("{} {conj} {}", items[0], items[1]),
        n => format!("{}, {conj} {}", items[..n - 1].join(", "), items[n - 1]),
    }
}

/// Capitalizes the first letter (sentence start).
pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// Color words in the order cards print them: clockwise around the color wheel (white,
/// blue, black, red, green), starting after the widest gap ("green and white", "red and
/// white", "red, green, and white", "blue, black, red, and green"); three colors two
/// steps apart each start where both steps are two ("white, black, and green", "red,
/// white, and black").
pub fn color_words(cs: ColorSet) -> Vec<String> {
    let v: Vec<Color> = cs.iter().collect();
    let n = v.len();
    let i = |c: Color| Color::ALL.iter().position(|x| *x == c).unwrap_or(0);
    // The step from each color to the next one clockwise.
    let step = |k: usize| (i(v[(k + 1) % n]) + 5 - i(v[k])) % 5;
    let start = if n < 2 || n == 5 {
        0
    } else if n == 3 && (0..n).filter(|k| step(*k) == 2).count() == 2 {
        // A wedge: the color after the one-step gap.
        (0..n).find(|k| step((k + n - 1) % n) == 1).unwrap_or(0)
    } else {
        // After the widest gap.
        (0..n)
            .max_by_key(|k| (step((k + n - 1) % n), n - k))
            .unwrap_or(0)
    };
    (0..n)
        .map(|k| v[(start + k) % n].word().to_string())
        .collect()
}

/// Mana type symbol.
pub fn mana_symbol(t: crate::mana::ManaType) -> String {
    use crate::mana::ManaType::*;
    match t {
        W => "{W}",
        U => "{U}",
        B => "{B}",
        R => "{R}",
        G => "{G}",
        C => "{C}",
    }
    .to_string()
}

pub fn color_word(c: Color) -> &'static str {
    c.word()
}

pub fn zone_word(z: ZoneKind) -> &'static str {
    match z {
        ZoneKind::Library => "library",
        ZoneKind::Hand => "hand",
        ZoneKind::Battlefield => "battlefield",
        ZoneKind::Graveyard => "graveyard",
        ZoneKind::Stack => "stack",
        ZoneKind::Exile => "exile",
        ZoneKind::Command => "command zone",
        ZoneKind::Ante => "ante",
        ZoneKind::Outside => "outside the game",
    }
}

/// A counter kind as printed: "+1/+1 counter", "loyalty counter".
pub fn counter_name(k: &str) -> String {
    format!("{k} counter")
}

/// Marks a "you" that means the ability's controller inside an instruction performed as
/// another player (removed when that instruction is put into words).
pub(crate) const KEEP_YOU: char = '\u{1}';

impl Renderer<'_> {
    /// Renders `f` with an event in scope (see [`Renderer::event_scope`]).
    pub(crate) fn in_event_scope<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let saved = std::mem::replace(&mut self.event_scope, true);
        let r = f(self);
        self.event_scope = saved;
        r
    }
}

/// "Put X +1/+1 counters on ~, where X is its power": a "where X is" clause about the
/// object itself, after a text that named it (or a trigger condition that did, `named`)
/// and no target object since, may call it "it" (the value is rendered before the rest
/// of its sentence, so the pronoun can't be chosen as it's rendered).
fn where_x_self_pronoun(s: &str, named: bool) -> String {
    const W: &str = ", where X is ";
    let Some(i) = s.find(W) else {
        return s.to_string();
    };
    let before = s[..i].to_lowercase();
    let words: Vec<&str> = before
        .split(|c: char| !(c.is_alphanumeric() || c == '~' || c == '\''))
        .filter(|w| !w.is_empty())
        .collect();
    // Another object the text names ("target creature", "any target", "put counters on
    // it") could be what "it" means.
    let other_object = words.iter().enumerate().any(|(j, w)| {
        (*w == "target"
            && !matches!(
                words.get(j + 1).copied(),
                Some("player" | "players" | "opponent" | "opponents")
            ))
            || matches!(*w, "it" | "its" | "it's" | "they" | "them" | "their")
    });
    if other_object || !(named || before.contains('~')) {
        return s.to_string();
    }
    let start = i + W.len();
    let end = s[start..].find(". ").map_or(s.len(), |e| start + e);
    let clause = s[start..end]
        .replace("~'s", "~it's")
        .replace(" ~ ", " ~it ");
    let clause = match clause.strip_suffix(" ~") {
        Some(c) => format!("{c} ~it"),
        None => clause,
    };
    let clause = match clause.strip_suffix(" ~.") {
        Some(c) => format!("{c} ~it."),
        None => clause,
    };
    format!("{}{clause}{}", &s[..start], &s[end..])
}
