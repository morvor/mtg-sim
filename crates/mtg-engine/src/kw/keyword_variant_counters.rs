//! "Put a hexproof counter on any creature you control if a creature card in your
//! graveyard has hexproof", one keyword of Kathril, Aspect Warper's list: a counter of
//! each variant of the keyword those cards have. Kathril's ruling (2020-06-23): "If cards
//! in your graveyard have multiple hexproof abilities (such as hexproof, hexproof from
//! white, and hexproof from black), a counter of each variant kind will be put onto a
//! creature." CR 122.1b: "... The keywords that a keyword counter can be are flying, ...,
//! hexproof, ... as well as any variants of those keywords." (see
//! `layers::keyword_counter`). Trample has a variant too, trample over planeswalkers (CR
//! 702.19c).
//!
//! [`Effect::Custom`] `VARIANT_COUNTERS` + the keyword's name, after a `Store` of the
//! cards to look at in [`VARIANT_SOURCES`] (`oracle/patterns/keyword_repetition.rs`): for
//! each distinct variant of the keyword the cards have, its controller chooses a creature
//! they control and puts a counter of that variant on it, each counted as "put on a
//! creature this way" ([`crate::oracle::patterns::keyword_repetition::PUT_THIS_WAY`]).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::CounterKind;

/// `Effect::Custom` prefix: then the keyword's name ("hexproof").
pub const VARIANT_COUNTERS: &str =
    "a counter of each variant of the keyword on a creature you control:";

/// `Effect::Custom` prefix: then the keyword's name ("hexproof"). "It enters with a
/// hexproof counter on it if a card discarded this way has hexproof" (Indominus Rex,
/// Alpha): the entering permanent enters with a counter of each variant of the keyword the
/// cards in [`VARIANT_SOURCES`] have (`oracle/patterns/keyword_repetition.rs`).
pub const VARIANT_ENTRY_COUNTERS: &str = "enters with a counter of each variant of the keyword:";

/// `Effect::Custom` prefix: then the keyword's name ("trample"). "If that creature has haste
/// and ~ doesn't, put a haste counter on ~. Do the same for ..., trample, ..."
/// (Super-Adaptoid): a counter of each variant of the keyword the creature in
/// [`VARIANT_SOURCES`] has is put on the source.
pub const VARIANT_COUNTERS_ON_THIS: &str =
    "a counter of each variant of the keyword on this permanent:";

/// The objects whose variants of the keyword count.
pub const VARIANT_SOURCES: Var = vars::USER + 5107;

struct KeywordVariantCounters;

impl KeywordRules for KeywordVariantCounters {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if let Some(kind) = name
            .strip_prefix(VARIANT_ENTRY_COUNTERS)
            .and_then(KeywordKind::from_name)
        {
            for k in variants(g, kind, ctx) {
                g.exec(
                    &Effect::EnterWithCounters {
                        kind: k,
                        n: Value::c(1),
                    },
                    ctx,
                );
            }
            return true;
        }
        if let Some(kind) = name
            .strip_prefix(VARIANT_COUNTERS_ON_THIS)
            .and_then(KeywordKind::from_name)
        {
            for k in variants(g, kind, ctx) {
                g.exec(
                    &Effect::AddCounters {
                        what: Sel::This,
                        kind: k,
                        n: Value::c(1),
                    },
                    ctx,
                );
            }
            return true;
        }
        let Some(kind) = name
            .strip_prefix(VARIANT_COUNTERS)
            .and_then(KeywordKind::from_name)
        else {
            return false;
        };
        let kinds = variants(g, kind, ctx);
        let you_control = Filter::and(vec![
            Filter::Type(crate::types::CardType::Creature),
            Filter::ControlledBy(PlayerRel::You),
            Filter::InZone(ZoneKind::Battlefield),
        ]);
        let put = crate::oracle::patterns::keyword_repetition::PUT_THIS_WAY;
        for k in kinds {
            let e = Effect::seq(vec![
                Effect::AddCounters {
                    what: Sel::Choose {
                        chooser: PlayerRef::You,
                        filter: you_control.clone(),
                        count: Value::c(1),
                        up_to: false,
                        store: None,
                    },
                    kind: k,
                    n: Value::c(1),
                },
                Effect::StoreValue {
                    var: put,
                    value: Value::Sum(vec![
                        Value::Var(put),
                        Value::If(
                            Box::new(Condition::Exists(you_control.clone())),
                            Box::new(Value::c(1)),
                            Box::new(Value::c(0)),
                        ),
                    ]),
                },
            ]);
            g.exec(&e, ctx);
        }
        true
    }
}

/// Each distinct variant of `kind` the cards in [`VARIANT_SOURCES`] have, as a counter
/// kind, in the order first found (CR 122.1b).
fn variants(g: &Game, kind: KeywordKind, ctx: &Ctx) -> Vec<CounterKind> {
    let sources: Vec<_> = ctx
        .vars
        .get(&VARIANT_SOURCES)
        .into_iter()
        .flatten()
        .filter_map(|e| e.object())
        .collect();
    let mut kinds: Vec<CounterKind> = Vec::new();
    for o in sources {
        for kw in g.obj(o).chars.keywords_of(kind) {
            if let Some(k) = crate::layers::keyword_counter_name(kw) {
                if !kinds.contains(&k) {
                    kinds.push(k);
                }
            }
        }
    }
    kinds
}

inventory::submit! { KeywordRegistration(&KeywordVariantCounters) }
