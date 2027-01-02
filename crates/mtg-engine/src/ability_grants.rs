//! Objects that have or gain the abilities of other objects (CR 113.10, 613.1f): "~ has
//! all activated abilities of all creature cards in all graveyards" (Necrotic Ooze),
//! "creatures you control have all activated abilities of all land cards exiled with ~"
//! (Steward of the Harvest), "~ gains all activated abilities of target creature until
//! end of turn" (Quicksilver Elemental), "~ has all activated and triggered abilities of
//! the exiled card" (Idris, Soul of the TARDIS). See [`Modification::AddAbilitiesOf`].
//!
//! * **Which abilities.** Those of the selected kinds that the selected objects have as
//!   their characteristics stand when the effect applies in layer 6: an ability another
//!   layer-6 effect gives one of them is included once that effect has applied. Since
//!   applying such an effect changes what this one does, this one depends on it and waits
//!   for it (CR 613.8a–b; the layer system compares [`copied_uids`]). A static ability's
//!   effect is reevaluated each time characteristics are computed; a resolving spell's or
//!   ability's effect gains the abilities the object has as the effect is created
//!   (CR 608.2h, see [`snapshot`]).
//! * **Keyword abilities.** "Some keywords are activated abilities": a keyword that stands
//!   only for abilities of the selected kinds (cycling, equip, prowess) is gained as the
//!   keyword; of a keyword standing for abilities of several kinds, only the abilities of
//!   the selected kinds are gained. Keywords that stand for static abilities (flying) and
//!   static abilities aren't gained.
//! * **Identity.** Each gained ability is a distinct ability: restrictions such as
//!   "activate only once each turn" apply to it as acquired from that object (CR 602.5c).
//!   Abilities gained together from one object keep the links they had with each other on
//!   that object and are linked to no other ability (CR 607.5); one whose linked ability
//!   isn't gained is linked to nothing, and a choice it refers to is undefined (CR 607.5a).
//! * **Names.** Compiled abilities refer to the object they're on as "this object"
//!   ([`Sel::This`]), which is the object that has the ability: an ability that names the
//!   card it's printed on names the object that gained it instead (CR 201.5b).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Whether an activated ability belongs to a class (CR 605, 606).
fn in_class(class: AbilityClass, a: &AbilityDef, act: &ActivatedAbility) -> bool {
    match class {
        AbilityClass::Any => true,
        AbilityClass::Loyalty => {
            act.is_loyalty
                || act
                    .cost
                    .parts
                    .iter()
                    .any(|p| matches!(p, CostPart::Loyalty(_)))
        }
        AbilityClass::Mana => act.is_mana_ability,
        AbilityClass::Keyword(k) => crate::keyword_impls::ability_from_keyword(a) == Some(k),
    }
}

/// Whether a (non-keyword) ability is of the selected kinds.
pub fn selected(which: &AbilitySelection, a: &AbilityDef) -> bool {
    match &a.kind {
        AbilityKind::Activated(act) => {
            which.activated
                && which.only.is_none_or(|c| in_class(c, a, act))
                && !which.except.is_some_and(|c| in_class(c, a, act))
        }
        AbilityKind::Triggered(_) => which.triggered,
        _ => false,
    }
}

/// The abilities of `from` (as its characteristics currently stand) of the selected kinds,
/// as they are on that object: plain abilities, keywords standing only for such
/// abilities, and the abilities of such kinds of other keywords.
pub fn gained_from(g: &Game, which: &AbilitySelection, from: ObjectId) -> Vec<Ability> {
    let mut out = Vec::new();
    let abilities = &g.obj(from).chars.abilities;
    for a in abilities {
        match &a.kind {
            AbilityKind::Keyword(k) => {
                let derived = crate::keyword_impls::abilities_of_keyword(a, k);
                // A keyword whose abilities the object already has expanded (Lion Sash's
                // reconfigure, or a copy's outlast): those abilities are gained as they are,
                // once each.
                if derived.is_empty()
                    || derived
                        .iter()
                        .any(|d| abilities.iter().any(|x| x.uid == d.uid))
                {
                    continue;
                }
                if derived.iter().all(|d| selected(which, d)) {
                    out.push(a.clone());
                } else {
                    out.extend(derived.into_iter().filter(|d| selected(which, d)));
                }
            }
            _ if selected(which, a) => out.push(a.clone()),
            _ => {}
        }
    }
    out
}

/// The objects whose abilities the effect gives to `target` (not `target` itself, which
/// already has its own abilities).
fn sources(g: &Game, from: &Sel, ctx: &Ctx, target: Option<ObjectId>) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = g
        .eval_sel_objects(from, ctx)
        .into_iter()
        .filter(|o| Some(*o) != target)
        .collect();
    // "As long as the top card of your library is [a card], ~ has all activated abilities
    // of that card": while a spell is being cast, an ability activated or a special action
    // taken, a new top card isn't revealed yet (CR 401.5), and an unrevealed top card gives
    // no abilities (Conspicuous Snoop's ruling).
    if matches!(from, Sel::TopOfLibrary(..)) {
        v.retain(|o| !crate::zones::top_not_revealed_yet(g, *o));
    }
    v.dedup();
    v
}

/// The links of the abilities a resolving effect gives ([`snapshot`]): from `0xC000` on,
/// apart from printed links (below `0x4000`), the links of copied abilities (`0x4000` to
/// `0x7ffd`, see `layers::copied_link`; haunt's and the pregame links are `0x7ffe` and
/// `0x7fff`) and those of abilities a continuously
/// reevaluated effect gives (`0x8000` to `0xbfff`, `acquired_links`).
pub const FRESH_LINK_BASE: u16 = 0xC000;
/// Links from here on aren't printed ones (see [`FRESH_LINK_BASE`]).
const PRINTED_LINKS_END: u16 = 0x4000;
const FRESH_LINK_COUNT: u32 = 0x4000;

/// The fresh links a game has handed out (CR 607.5). They're numbered per game, so a
/// game's links don't depend on what else the process did.
#[derive(Clone, Debug, Default)]
pub struct FreshLinks {
    /// How many have been handed out; the next is `FRESH_LINK_BASE + issued % 0x4000`.
    pub issued: u32,
}

/// Every link an object has or had data under: its abilities' links, the choices, cards
/// and notes kept for them, and the links of abilities continuous effects give.
fn links_in_use(g: &Game) -> std::collections::HashSet<u16> {
    let mut used = std::collections::HashSet::new();
    for o in &g.objects {
        used.extend(o.chars.abilities.iter().map(|a| a.link));
        used.extend(o.linked_choices.keys().copied());
        used.extend(o.linked.keys().copied());
        used.extend(o.created_by.map(|(_, l)| l));
        // Abilities on the stack (their effects may still note data under their link).
        if let Some(si) = o.stack.as_deref() {
            if let crate::object::StackKind::Activated { ability, .. }
            | crate::object::StackKind::Triggered { ability, .. } = &si.kind
            {
                used.insert(ability.link);
            }
        }
    }
    used.extend(g.linked_notes.links());
    // Triggered abilities waiting to be put on the stack, delayed triggers and saved
    // resolution contexts carry the link of the ability that created them.
    for t in &g.pending_triggers {
        used.insert(t.ability.link);
        used.extend(t.saved.as_ref().map(|c| c.link));
    }
    used.extend(g.delayed_triggers.iter().map(|d| d.ctx.link));
    used.extend(g.saved_ctx.values().map(|c| c.link));
    for m in g.effects.iter().flat_map(|e| &e.mods) {
        match m {
            Modification::AddAbility(a) => used.extend([a.link]),
            Modification::SetText { abilities, .. } => {
                used.extend(abilities.iter().map(|a| a.link));
            }
            _ => {}
        }
    }
    used
}

/// A link for abilities gained together that no other ability of any object has and no
/// data is kept under (CR 607.5: "They can't be linked to any other ability, regardless
/// of what other abilities the object may currently have or may have had in the past").
/// Links are handed out in order; once all of them have been, the ones still in use are
/// skipped (`taken`: those handed out for the effect being created).
/// One fresh link (see [`fresh_link`]): for data an effect keeps apart from earlier
/// data kept by the same ability (a choice each resolution makes for itself).
pub(crate) fn one_fresh_link(g: &mut Game) -> u16 {
    fresh_link(g, &mut Vec::new())
}

fn fresh_link(g: &mut Game, taken: &mut Vec<u16>) -> u16 {
    let mut used = None;
    let mut tries = 0;
    loop {
        let n = g.fresh_links.issued;
        g.fresh_links.issued = n.wrapping_add(1);
        let link = FRESH_LINK_BASE + (n % FRESH_LINK_COUNT) as u16;
        if n < FRESH_LINK_COUNT && !taken.contains(&link) {
            taken.push(link);
            return link;
        }
        let used = used.get_or_insert_with(|| links_in_use(g));
        tries += 1;
        if (!used.contains(&link) && !taken.contains(&link)) || tries > FRESH_LINK_COUNT {
            taken.push(link);
            return link;
        }
    }
}

/// Ability `a` of `from` as `target` gains it through an effect of `granter`, with a
/// stable identity across recomputation; the effect's activation instructions become part
/// of it (CR 113.10a). Its link is the same for abilities `from` has with the same link,
/// distinct from the links of printed abilities and of abilities gained from other objects
/// or other effects (CR 607.5, `acquired_links`).
fn gained(
    game: &Game,
    target: ObjectId,
    a: &Ability,
    granter: Option<ObjectId>,
    from: ObjectId,
    terms: &GainedTerms,
) -> Ability {
    type Key = (
        u64,
        u32,
        u32,
        u16,
        Option<u32>,
        Option<Vec<crate::mana::ManaType>>,
    );
    static CACHE: OnceLock<Mutex<HashMap<Key, Ability>>> = OnceLock::new();
    let link = crate::acquired_links::link(
        game,
        target,
        crate::acquired_links::LinkKey::Gained {
            granter,
            from,
            link: a.link,
        },
    );
    let g = granter.map_or(u32::MAX, |s| s.0);
    let m = CACHE.get_or_init(Default::default);
    let mut c = m.lock().unwrap();
    c.entry((
        a.uid,
        g,
        from.0,
        link,
        terms.max_per_turn,
        terms.spend_as_any_color.clone(),
    ))
    .or_insert_with(|| {
        let new = AbilityDef::with_link(with_terms(&a.kind, terms), a.text.clone(), link);
        let (max, mana) = (terms.max_per_turn, terms.spend_as_any_color.clone());
        let giver = crate::ability_origin::Giver::AbilitiesOf(g, from.0, link, max, mana);
        crate::ability_origin::given(new.uid, a.uid, giver);
        new
    })
    .clone()
}

/// The `abilities` of the card `from` as `target` has them while an effect of `granter` gives it
/// that card's full text (CR 612.6): each a distinct ability as acquired from that object, the
/// same one each time it's acquired from it (CR 602.5c), with the links they have with each
/// other and with no other ability (CR 607.5, `acquired_links`; the links that stand for a
/// keyword's or a rule's own data, above the printed ones, stay).
pub fn in_text_of(
    g: &Game,
    target: ObjectId,
    from: ObjectId,
    granter: Option<ObjectId>,
    abilities: &[Ability],
) -> Vec<Ability> {
    type Key = (u64, Option<ObjectId>, ObjectId, u16);
    static CACHE: OnceLock<Mutex<HashMap<Key, Ability>>> = OnceLock::new();
    let m = CACHE.get_or_init(Default::default);
    let acquired = |a: &Ability| {
        let link = if a.link < PRINTED_LINKS_END {
            let key = crate::acquired_links::LinkKey::Gained {
                granter,
                from,
                link: a.link,
            };
            crate::acquired_links::link(g, target, key)
        } else {
            a.link
        };
        let mut c = m.lock().unwrap_or_else(|e| e.into_inner());
        c.entry((a.uid, granter, from, link))
            .or_insert_with(|| {
                let what = format!("card {}", from.0);
                std::sync::Arc::new(AbilityDef {
                    link,
                    ..crate::ability_origin::anew(a, &what)
                })
            })
            .clone()
    };
    abilities.iter().map(acquired).collect()
}

/// The text boxes that a resolving effect exchanges ([`Modification::SetText`], CR 612.5) give
/// other abilities than any the object has or had, though they may read the same (CR 602.5c), with
/// the links they have with each other and with no other ability: a choice made for its own
/// abilities, or cards they exiled, aren't theirs (CR 607.5, 607.5a).
pub(crate) fn in_exchanged_text(g: &mut Game, mods: &mut [Modification]) {
    let what = format!("text {}", g.fresh_links.issued);
    let mut taken = Vec::new();
    for m in mods {
        let Modification::SetText { abilities, .. } = m else {
            continue;
        };
        let mut links: HashMap<u16, u16> = HashMap::new();
        for a in abilities {
            let link = match a.link {
                crate::kw::haunt::HAUNT_LINK | PREGAME_LINK => a.link,
                l => *(links.entry(l)).or_insert_with(|| fresh_link(g, &mut taken)),
            };
            *a = std::sync::Arc::new(AbilityDef {
                link,
                ..crate::ability_origin::anew(a, &what)
            });
        }
    }
}

/// An ability's kind with the activation instructions `terms` (for activated abilities).
fn with_terms(kind: &AbilityKind, terms: &GainedTerms) -> AbilityKind {
    match kind {
        AbilityKind::Activated(act) if !terms.is_empty() => {
            let mut act = act.clone();
            terms.apply(&mut act);
            AbilityKind::Activated(act)
        }
        other => other.clone(),
    }
}

/// [`gained_from`], with keywords standing for activated abilities expanded when the
/// effect gives the abilities activation instructions (which apply to each ability).
fn gained_from_with(
    g: &Game,
    which: &AbilitySelection,
    from: ObjectId,
    terms: &GainedTerms,
) -> Vec<Ability> {
    let v = gained_from(g, which, from);
    if terms.is_empty() {
        return v;
    }
    v.into_iter()
        .flat_map(|a| match &a.kind {
            AbilityKind::Keyword(k) => crate::keyword_impls::derived_abilities(k)
                .into_iter()
                .filter(|d| selected(which, d))
                .collect(),
            _ => vec![a],
        })
        .collect()
}

/// The abilities a continuously reevaluated effect from `ctx.source` gives `target`.
pub fn abilities_for(
    g: &Game,
    from: &Sel,
    which: &AbilitySelection,
    terms: &GainedTerms,
    ctx: &Ctx,
    target: ObjectId,
) -> Vec<Ability> {
    let mut out = Vec::new();
    for o in sources(g, from, ctx, Some(target)) {
        for a in gained_from_with(g, which, o, terms) {
            out.push(gained(g, target, &a, ctx.source, o, terms));
        }
    }
    out
}

/// What the effect currently gives, for dependency checks (CR 613.8a: "what it does to
/// any of the things it applies to"): the uids of the abilities it would copy.
pub fn copied_uids(g: &Game, from: &Sel, which: &AbilitySelection, ctx: &Ctx) -> Vec<i64> {
    let mut out = Vec::new();
    for o in sources(g, from, ctx, None) {
        out.push(-(o.0 as i64) - 1);
        out.extend(gained_from(g, which, o).iter().map(|a| a.uid as i64));
    }
    out
}

/// The abilities a resolving spell's or ability's effect gives, fixed as the effect is
/// created (CR 608.2h): fresh abilities, each distinct from every other ability ("You can
/// activate the ability more than once, collecting abilities from multiple creatures (or
/// the same creature more than once)"), with the links among those gained from one object
/// kept (CR 607.5).
pub fn snapshot(
    g: &mut Game,
    from: &Sel,
    which: &AbilitySelection,
    terms: &GainedTerms,
    ctx: &Ctx,
    taken: &mut Vec<u16>,
) -> Vec<Modification> {
    let mut out = Vec::new();
    for o in sources(g, from, ctx, None) {
        let mut links: HashMap<u16, u16> = HashMap::new();
        for a in gained_from_with(g, which, o, terms) {
            let link = match links.get(&a.link) {
                Some(l) => *l,
                None => {
                    let l = fresh_link(g, taken);
                    links.insert(a.link, l);
                    l
                }
            };
            out.push(Modification::AddAbility(AbilityDef::with_link(
                with_terms(&a.kind, terms),
                a.text.clone(),
                link,
            )));
        }
    }
    out
}
