//! CR 702.170 Plot: "Any time you have priority during your main phase while the stack is
//! empty, you may exile this card from your hand and pay [cost]. It becomes a plotted
//! card." — a special action (CR 116.2k, 702.170b). A plotted card may be cast from exile
//! without paying its mana cost during its owner's main phase while the stack is empty,
//! on a later turn, even if it doesn't have plot (CR 702.170d).
//!
//! * Spells and abilities may make a card in exile plotted ("It becomes plotted.",
//!   [`becomes_plotted`], CR 702.170c). Either way, the card reports a
//!   [`BECAME_PLOTTED`] event ("When this card becomes plotted").
//! * Effects that refer to plotting a card mean the special action (CR 702.170e):
//!   "Plotting cards from your hand costs {2} less." ([`from_hand_costs_less`]).
//! * An effect may let plot function in another zone (CR 702.170f): "You may plot nonland
//!   cards from the top of your library." ([`PLOT_FROM_LIBRARY_TOP`]); the card is exiled
//!   from there. "The top card of your library has plot. The plot cost is equal to its
//!   mana cost." ([`TOP_CARD_HAS_PLOT`]) gives the top card a plot cost.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::{CastOption, Illegal};
use crate::decision::{Action, SpecialAction};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;
use smol_str::SmolStr;

pub struct Plot;

/// `StaticEffect::Custom`: "You may plot nonland cards from the top of your library."
/// (Fblthp, Lost on the Range; CR 702.170f).
pub const PLOT_FROM_LIBRARY_TOP: &str =
    "plot:you may plot nonland cards from the top of your library";
/// `StaticEffect::Custom`: "The top card of your library has plot. The plot cost is equal
/// to its mana cost." (Fblthp, Lost on the Range).
pub const TOP_CARD_HAS_PLOT: &str =
    "plot:the top card of your library has plot equal to its mana cost";
/// Prefix of the `StaticEffect::Custom` "Plotting cards from your hand costs {N} less."
/// (Doc Aurlock, Grizzled Genius; CR 702.170e), followed by N.
const FROM_HAND_COSTS_LESS: &str = "plot:plotting cards from your hand costs less:";
/// `Event::Custom` name: a card (`obj`, in exile) became plotted (CR 702.170a, 702.170c).
pub const BECAME_PLOTTED: &str = "became plotted";
/// `Effect::Custom`: each card in [`PLOT_VAR`] that's in exile becomes plotted.
const BECOME_PLOTTED: &str = "plot:becomes plotted";
/// The variable holding the cards that become plotted (see [`becomes_plotted`]).
const PLOT_VAR: Var = vars::USER + 1702;

/// `StaticEffect::Custom` of an ability an effect gives a spell: "exile that spell instead
/// of putting it into your graveyard as it resolves" (Lilah, Undefeated Slickshot).
pub const EXILE_AS_IT_RESOLVES: &str =
    "plot:exile this spell instead of putting it into your graveyard as it resolves";
/// The same, followed by "If you do, it becomes plotted." (CR 702.170c).
pub const EXILE_AS_IT_RESOLVES_PLOTTED: &str =
    "plot:exile this spell instead of putting it into your graveyard as it resolves; it becomes plotted";

/// The marker ability [`EXILE_AS_IT_RESOLVES`] (or the plotted variant) given to a spell.
pub fn exile_as_it_resolves(plotted: bool) -> Modification {
    let name = if plotted {
        EXILE_AS_IT_RESOLVES_PLOTTED
    } else {
        EXILE_AS_IT_RESOLVES
    };
    let mut s = StaticAbility::new(StaticEffect::Custom(SmolStr::new(name)));
    s.zone = FunctionZone::Stack;
    Modification::AddAbility(AbilityDef::new(AbilityKind::Static(s), name))
}

/// Whether the spell has the marker ability `name`.
fn has_marker(g: &Game, spell: ObjectId, name: &str) -> bool {
    g.obj(spell).chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s) if matches!(&s.effect, StaticEffect::Custom(n) if n == name))
    })
}

/// `StaticEffect::Custom` name for "Plotting cards from your hand costs {n} less."
pub fn from_hand_costs_less(n: u32) -> SmolStr {
    SmolStr::new(format!("{FROM_HAND_COSTS_LESS}{n}"))
}

/// "It becomes plotted": each of the cards, if it's in exile (following it there, CR
/// 400.7j), becomes a plotted card (CR 702.170c).
pub fn becomes_plotted(what: Sel) -> Effect {
    Effect::ForEach {
        sel: what,
        var: PLOT_VAR,
        effect: Box::new(Effect::Custom(BECOME_PLOTTED.into())),
    }
}

/// Whether `p` controls a static ability named `name`.
fn controls_custom(g: &Game, p: PlayerId, name: &str) -> bool {
    g.statics
        .customs
        .iter()
        .any(|(_, ctl, n)| *ctl == p && n == name)
}

/// Whether `card` is the top card of `p`'s library.
fn is_library_top(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    g.obj(card).zone == Zone::Library(p) && g.player(p).library.last() == Some(&card)
}

/// The plot costs of `card` for `p`: its own plot abilities', and its mana cost if it's
/// the top card of `p`'s library and an effect gives that card plot. A card with plot of
/// its own that an effect also gives plot may be plotted using either cost (Fblthp, Lost
/// on the Range's rulings).
fn plot_costs(g: &Game, p: PlayerId, card: ObjectId) -> Vec<Cost> {
    let o = g.obj(card);
    let mut costs: Vec<Cost> = o
        .chars
        .keywords()
        .filter(|k| k.kind == KeywordKind::Plot)
        .map(|k| k.cost.clone().unwrap_or_default())
        .collect();
    if is_library_top(g, p, card) && controls_custom(g, p, TOP_CARD_HAS_PLOT) {
        if let Some(m) = o.chars.mana_cost.clone() {
            costs.push(Cost::mana(m));
        }
    }
    costs
}

/// The costs `p` may pay to plot `card` (one for each plot cost it has), after effects
/// that change the cost of plotting (CR 702.170e).
fn total_plot_costs(g: &Game, p: PlayerId, card: ObjectId) -> Vec<Cost> {
    let less: u32 = if g.obj(card).zone == Zone::Hand(p) {
        g.statics
            .customs
            .iter()
            .filter(|(_, ctl, _)| *ctl == p)
            .filter_map(|(_, _, n)| n.strip_prefix(FROM_HAND_COSTS_LESS))
            .filter_map(|n| n.parse::<u32>().ok())
            .sum()
    } else {
        0
    };
    plot_costs(g, p, card)
        .into_iter()
        .flat_map(|cost| match &cost.mana {
            Some(m) if less > 0 => crate::hybrid_halves::generic_reduced(m, less)
                .into_iter()
                .map(|m| Cost {
                    mana: Some(m),
                    parts: cost.parts.clone(),
                })
                .collect(),
            _ => vec![cost],
        })
        .collect()
}

/// The plot costs of `card` that `p` can pay now.
fn payable_plot_costs(g: &Game, p: PlayerId, card: ObjectId) -> Vec<Cost> {
    total_plot_costs(g, p, card)
        .into_iter()
        .filter(|cost| g.can_pay_cost(p, cost, Some(card), &Ctx::new(Some(card), p)))
        .collect()
}

/// Whether `p` could plot `card` now: from their hand, or from the top of their library if
/// an effect lets plot function there (CR 702.170f).
fn can_plot(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    let o = g.obj(card);
    let zone_ok = o.zone == Zone::Hand(p)
        || (is_library_top(g, p, card)
            && !o.chars.is(CardType::Land)
            && controls_custom(g, p, PLOT_FROM_LIBRARY_TOP));
    zone_ok && g.has_priority(p) && g.is_sorcery_timing(p) && !plot_costs(g, p, card).is_empty()
}

/// Whether `card` is a plotted card (CR 702.170a, 702.170c), and the turn it became one.
pub fn plotted_turn(g: &Game, card: ObjectId) -> Option<u32> {
    crate::special_actions::marked(g, card, KeywordKind::Plot)
}

/// Makes a card in exile a plotted card (CR 702.170a, 702.170c).
pub fn make_plotted(g: &mut Game, card: ObjectId) {
    crate::special_actions::mark(g, card, KeywordKind::Plot);
    let owner = g.obj(card).owner;
    g.log(|g| format!("{} becomes plotted", g.describe(card)));
    g.emit(Event::Custom {
        name: SmolStr::new(BECAME_PLOTTED),
        player: Some(owner),
        obj: Some(card),
        amount: 0,
    });
}

impl KeywordRules for Plot {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Plot]
    }

    fn special_actions(&self, g: &Game, p: PlayerId) -> Vec<Action> {
        let mut cards: Vec<ObjectId> = g.player(p).hand.clone();
        if let Some(top) = g.player(p).library.last() {
            cards.push(*top);
        }
        cards
            .into_iter()
            .filter(|c| can_plot(g, p, *c))
            .filter(|c| !payable_plot_costs(g, p, *c).is_empty())
            .map(|card| Action::Special(SpecialAction::Plot { card }))
            .collect()
    }

    fn perform_special_action(
        &self,
        g: &mut Game,
        p: PlayerId,
        sa: &SpecialAction,
    ) -> Option<Result<(), Illegal>> {
        let SpecialAction::Plot { card } = sa else {
            return None;
        };
        let card = *card;
        if !g.is_live(card) || !can_plot(g, p, card) {
            return Some(Err(Illegal("can't plot that card".into())));
        }
        // With more than one plot cost it can pay, the player chooses which to pay.
        let mut costs = payable_plot_costs(g, p, card);
        if costs.is_empty() {
            return Some(Err(Illegal("can't pay the plot cost".into())));
        }
        let names: Vec<String> = costs
            .iter()
            .map(|c| format!("Plot for {}", crate::prompts::cost(c)))
            .collect();
        let i = g.ask_option(p, Some(card), "Choose the plot cost to pay", names);
        let cost = costs.swap_remove(i.min(costs.len() - 1));
        if !crate::special_actions::pay(g, p, &cost, Some(card), &Ctx::new(Some(card), p)) {
            return Some(Err(Illegal("can't pay the plot cost".into())));
        }
        // Exiled from the zone it's in (its owner's hand, or where an effect lets plot
        // function, CR 702.170f).
        let new = g.move_object_ev(MoveEv {
            obj: card,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: MoveCause::Exile,
            by: Some(p),
            etb: EtbInfo::default(),
            source: None,
        });
        if let Some(new) = new {
            make_plotted(g, new);
        }
        Some(Ok(()))
    }

    fn global_cast_options(&self, g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
        let o = g.obj(card);
        if o.zone != Zone::Exile || o.owner != p || o.face_down {
            return vec![];
        }
        let Some(turn) = plotted_turn(g, card) else {
            return vec![];
        };
        // A later turn, during its owner's main phase while the stack is empty.
        if turn >= g.turn.number || !g.is_sorcery_timing(p) {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Plot);
        opt.alt_cost = Some(Cost::free());
        opt.tag = Some("plot");
        crate::cast_faces::for_each_face(g, card, opt)
    }

    /// "Exile that spell instead of putting it into your graveyard as it resolves[. If you do,
    /// it becomes plotted]" (a replacement effect of where it goes, CR 608.2n, 614.1a).
    fn global_resolved_destinations(
        &self,
        g: &Game,
        spell: ObjectId,
    ) -> Vec<((Zone, LibraryPosition), String)> {
        let exile = crate::prompts::moved_instead(Zone::Exile);
        [
            (EXILE_AS_IT_RESOLVES_PLOTTED, format!("{exile}, plotted")),
            (EXILE_AS_IT_RESOLVES, exile),
        ]
        .into_iter()
        .filter(|(name, _)| has_marker(g, spell, name))
        .map(|(_, label)| ((Zone::Exile, LibraryPosition::Top), label))
        .collect()
    }

    /// "If you do, it becomes plotted." (CR 702.170c)
    fn global_after_spell_resolved(
        &self,
        g: &mut Game,
        spell: ObjectId,
        which: usize,
        new: ObjectId,
    ) {
        let plotted = which == 0 && has_marker(g, spell, EXILE_AS_IT_RESOLVES_PLOTTED);
        if plotted && g.obj(new).zone == Zone::Exile {
            make_plotted(g, new);
        }
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != BECOME_PLOTTED {
            return false;
        }
        let cards: Vec<ObjectId> = ctx
            .vars
            .get(&PLOT_VAR)
            .into_iter()
            .flatten()
            .filter_map(|e| e.object())
            .collect();
        for c in cards {
            let now = g.current(c);
            if g.is_live(now) && g.obj(now).zone == Zone::Exile {
                make_plotted(g, now);
            }
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&Plot) }
