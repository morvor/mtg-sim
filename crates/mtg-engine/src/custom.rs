//! Named custom predicates, values, conditions, triggers, and effects — escape hatches
//! for behavior that doesn't fit the ability language. Referenced from the AST by name
//! (e.g. `Filter::Custom("...")`, `TriggerCond::Custom("chapter:1")`).

use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::*;
use crate::types::*;

/// "with an activated ability that isn't a mana ability" (e.g. cycling, which exists in
/// every zone, CR 702.29b).
pub const HAS_NONMANA_ACTIVATED_ABILITY: &str = "has_nonmana_activated_ability";

/// `Value::Custom` prefix before a letter: how much of that mana was spent to cast the source,
/// with the type named by its word ("at least three white mana"), which a text change can
/// change (CR 612.1). `mana_spent_of:` is the same for a mana symbol ("{W}{W}").
pub const COLOR_WORD_SPENT: &str = "mana spent, by its color word:";

/// A spell that was cast (CR 601.2i), including a copy of a card cast by an effect
/// (CR 707.12), unlike a copy put onto the stack (CR 707.10): "a spell you've cast".
pub const WAS_CAST: &str = "was_cast";

/// A permanent that was a spell you cast ("if you cast it" about a creature that entered),
/// and one you cast from your hand (CR 601.2a): not one whose spell you only gained control
/// of (`CastInfo::by`).
pub const PERMANENT_WAS_CAST: &str = "permanent_was_cast";
pub const PERMANENT_CAST_FROM_HAND: &str = "permanent_cast_from_hand";

/// A card in the hand of the player a cast prohibition is checked for (`Ctx::iter_player`,
/// the caster): "their hands" in "can't cast spells from anywhere other than their hands"
/// (Drannith Magistrate) is the caster's own hand, not another player's (a card cast from
/// an opponent's hand, Reversal of Fortune's ruling). A spell on the stack matches if it is
/// being (or was) cast from its caster's own hand (`CastInfo::from_hand_of`).
pub const IN_CASTERS_HAND: &str = "in_casters_hand";

/// A spell cast from its owner's hand ("target spell that wasn't cast from its owner's hand",
/// Wash Away), whoever cast it: `Filter::CastFrom(ZoneKind::Hand)` is about the caster's.
pub const CAST_FROM_OWNERS_HAND: &str = "cast_from_owners_hand";

/// A card or token an effect put into a hand ("for each creature returned to your hand this
/// way", The Eagles Are Coming!), also one that has left it or ceased to exist there since (CR
/// 704.5d): not a commander put into the command zone instead (CR 903.9b).
pub const PUT_INTO_HAND: &str = "put_into_hand";
/// The `Filter::Custom` predicates about characteristics, for the characteristics being
/// viewed: those of the spell a card would be cast as ("Aura spells with enchant creature",
/// for a creature card with bestow), not only its current ones (CR 601.3a-b, 601.3e).
pub fn viewed_filter(
    g: &Game,
    name: &str,
    id: ObjectId,
    chars: &crate::object::Characteristics,
    ctx: &Ctx,
) -> Option<bool> {
    crate::mana_value::custom_parity_filter(g, name, id, chars)
        // "with the chosen names" (CR 201.4).
        .or_else(|| crate::choices::chosen_names_filter(g, name, chars, ctx))
        // "with a mana ability", "with enchant creature".
        .or_else(|| crate::search_rules::characteristics_filter(name, chars))
}

pub fn custom_filter(g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> bool {
    let _ = (g, id, ctx);
    // Filters evaluated by keyword implementations (e.g. convoke, CR 702.51c).
    if let Some(b) = crate::kw::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "an object it could be attached to" (CR 303.4k).
    if let Some(b) = crate::attach::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "a battle you protect", "if an opponent protects it" (CR 310.9e).
    if let Some(b) = crate::battle::custom_filter(g, name, id, ctx) {
        return b;
    }
    // Game terms: "that was activated this turn" (CR 700.10), ...
    if let Some(b) = crate::game_terms::custom_filter(g, name, id, ctx) {
        return b;
    }
    if name == crate::game_rules::A_SOURCE {
        return true;
    }
    // "If an effect causes you to discard a card" (CR 701.9).
    if let Some(b) = crate::discard_rules::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "transformed permanent" (CR 701.27h).
    if let Some(b) = crate::transform_rules::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "creature cards above ~" in its graveyard (CR 404.1).
    if let Some(b) = crate::zones::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "if that creature doesn't have vanishing" in a copy exception (CR 707.9f).
    if let Some(b) = crate::copy_rules::custom_filter(g, name, id, ctx) {
        return b;
    }
    // "a loyalty ability" being activated (CR 606).
    if let Some(b) = crate::stack_ability_filters::custom_filter(g, name, id, ctx) {
        return b;
    }
    match name {
        HAS_NONMANA_ACTIVATED_ABILITY => g.obj(id).chars.abilities.iter().any(
            |a| matches!(&a.kind, crate::ability::AbilityKind::Activated(x) if !x.is_mana_ability),
        ),
        // CR 702.171b: the saddled designation.
        "saddled" => g.obj(id).saddled,
        WAS_CAST => g
            .obj(id)
            .stack
            .as_deref()
            .is_some_and(|si| si.cast.was_cast),
        PERMANENT_WAS_CAST => g
            .obj(id)
            .cast
            .as_deref()
            .is_some_and(|c| c.was_cast && c.by == Some(ctx.controller)),
        PERMANENT_CAST_FROM_HAND => g.obj(id).cast.as_deref().is_some_and(|c| {
            c.was_cast && c.by == Some(ctx.controller) && c.from_hand_of == Some(ctx.controller)
        }),
        // "Equipment attached to it" where "it" is each object an effect applies to.
        "attached_to_affected" => ctx
            .vars
            .get(&crate::ability::vars::AFFECTED)
            .and_then(|v| v.first().copied())
            .is_some_and(|e| g.obj(id).attached_to == Some(e)),
        // "Aura attached to it" where "it" is the object the source is attached to.
        "attached_to_host" => {
            let host = ctx.source.and_then(|s| g.obj(s).attached_to);
            host.is_some() && g.obj(id).attached_to == host
        }
        IN_CASTERS_HAND => match g.obj(id).zone {
            Zone::Hand(q) => ctx.iter_player.is_none_or(|p| p == q),
            Zone::Stack => {
                let o = g.obj(id);
                let caster = ctx.iter_player.unwrap_or(o.controller);
                o.stack
                    .as_ref()
                    .is_some_and(|si| si.cast.from_hand_of == Some(caster))
            }
            _ => false,
        },
        PUT_INTO_HAND => {
            let o = g.obj(id);
            o.zone.kind().or(o.ceased_in) == Some(crate::ability::ZoneKind::Hand)
        }
        CAST_FROM_OWNERS_HAND => {
            let o = g.obj(id);
            o.stack
                .as_ref()
                .is_some_and(|si| si.cast.was_cast && si.cast.from_hand_of == Some(o.owner))
        }
        // "with toughness greater than its power".
        "toughness_gt_power" => g.obj(id).toughness() > g.obj(id).power(),
        _ => false,
    }
}

fn cast_info<'a>(g: &'a Game, ctx: &'a Ctx) -> Option<&'a CastInfo> {
    g.cast_info(ctx)
}

pub fn custom_value(g: &Game, name: &str, ctx: &Ctx) -> i64 {
    // Values referring to stickers (CR 123.6d, 123.6e, 123.8a).
    if let Some(v) = crate::stickers::sticker_value(g, name, ctx) {
        return v;
    }
    // Values computed by keyword implementations (e.g. storm, CR 702.40a).
    if let Some(v) = crate::kw::custom_value(g, name, ctx) {
        return v;
    }
    // Die roll results (CR 706).
    if let Some(v) = crate::dice::custom_value(g, name, ctx) {
        return v;
    }
    // Game terms: the number of creatures in your party (CR 700.8), ...
    if let Some(v) = crate::game_terms::custom_value(g, name, ctx) {
        return v;
    }
    // A spell's own cost: "for each target beyond the first" (CR 601.2f).
    if let Some(v) = crate::spell_costs::custom_value(g, name, ctx) {
        return v;
    }
    // "The greatest mana value among your commanders" (CR 903.3e).
    if let Some(v) = crate::commander_rules::custom_value(g, name, ctx) {
        return v;
    }
    // "for each other instant and sorcery spell you've cast before it this turn".
    if let Some(v) = crate::spells_cast_before::custom_value(g, name, ctx) {
        return v;
    }
    // Information noted during the draft (CR 905.2b).
    if let Some(v) = crate::draft::custom_value(g, name, ctx) {
        return v;
    }
    let _ = (g, ctx);
    // "for each of its colors": the source, the object it's attached to, or the object
    // an effect is being applied to.
    if let Some(which) = name.strip_prefix("colors_of:") {
        let obj = match which {
            "source" => ctx.source,
            "host" => ctx
                .source
                .and_then(|s| g.obj(s).attached_to)
                .and_then(|e| e.object()),
            "affected" => ctx
                .vars
                .get(&crate::ability::vars::AFFECTED)
                .and_then(|v| v.first().copied())
                .and_then(|e| e.object()),
            _ => None,
        };
        return obj.map_or(0, |o| g.obj(o).chars.colors.count() as i64);
    }
    // The most counters of a kind any opponent has ("an opponent is poisoned").
    if let Some(k) = name.strip_prefix("max_opponent_counters:") {
        return g
            .players
            .iter()
            .filter(|p| !p.has_lost && g.are_opponents(ctx.controller, p.id))
            .map(|p| p.counter(k) as i64)
            .max()
            .unwrap_or(0);
    }
    // The total counters of a kind your opponents have ("for each poison counter your
    // opponents have").
    if let Some(k) = name.strip_prefix("opponents_counters:") {
        return g
            .players
            .iter()
            .filter(|p| !p.has_lost && g.are_opponents(ctx.controller, p.id))
            .map(|p| p.counter(k) as i64)
            .sum();
    }
    // "mana_spent_of:U": amount of mana of one type spent to cast it (adamant).
    if let Some(t) = name
        .strip_prefix("mana_spent_of:")
        .or_else(|| name.strip_prefix(COLOR_WORD_SPENT))
    {
        let Some(t) = t
            .chars()
            .next()
            .and_then(crate::mana::ManaType::from_letter)
        else {
            return 0;
        };
        return cast_info(g, ctx).map_or(0, |c| {
            c.mana_spent.iter().filter(|m| **m == t).count() as i64
        });
    }
    match name {
        // "at least three mana of the same color was spent to cast it" (adamant).
        "max_mana_spent_of_one_color" => cast_info(g, ctx).map_or(0, |c| {
            [
                crate::mana::ManaType::W,
                crate::mana::ManaType::U,
                crate::mana::ManaType::B,
                crate::mana::ManaType::R,
                crate::mana::ManaType::G,
            ]
            .iter()
            .map(|t| c.mana_spent.iter().filter(|m| *m == t).count() as i64)
            .max()
            .unwrap_or(0)
        }),
        // "the greatest number of creatures you control that have a creature type in
        // common" (Skemfar Shadowsage): a changeling has every creature type (CR 702.73a).
        "greatest_creatures_you_control_sharing_a_type" => {
            let mine: Vec<&crate::object::GameObject> = g
                .permanents()
                .filter(|o| o.controller == ctx.controller && o.is_creature())
                .collect();
            let all = mine
                .iter()
                .filter(|o| crate::kw::changeling::every_creature_type(&o.chars))
                .count() as i64;
            let types: std::collections::BTreeSet<&str> = mine
                .iter()
                .flat_map(|o| o.chars.subtypes.iter().map(|s| s.as_str()))
                .filter(|s| crate::types::is_creature_type(s))
                .collect();
            types
                .into_iter()
                .map(|ty| mine.iter().filter(|o| o.chars.has_subtype(ty)).count() as i64)
                .max()
                .unwrap_or(0)
                .max(all)
        }
        // Creatures that died under the controller's control this turn.
        "creatures_you_controlled_died_this_turn" => g
            .history
            .creatures_died
            .iter()
            .filter(|o| g.obj(**o).controller == ctx.controller)
            .count() as i64,
        // "the total number of cards in all players' hands"
        "cards_in_all_hands" => g
            .players_in_game()
            .into_iter()
            .map(|p| g.player(p).hand.len() as i64)
            .sum(),
        // "the total life lost by your opponents this turn"
        "life_lost_by_opponents_this_turn" => g
            .history
            .life_lost
            .iter()
            .filter(|(p, _)| g.are_opponents(ctx.controller, **p))
            .map(|(_, n)| *n as i64)
            .sum(),
        // "the number of creatures that were exiled under your opponents' control this
        // turn" (Vren, the Relentless): creatures an opponent controlled that left the
        // battlefield for exile (their last known information, CR 608.2h), whether or not
        // they're still there: a token that has ceased to exist (CR 704.5d) or a card that
        // has since left exile was still exiled.
        "creatures_exiled_from_opponents_this_turn" => {
            use crate::object::Zone;
            let exiled = |old: ObjectId| {
                g.turn_events.iter().chain(g.events.iter()).any(|e| {
                    matches!(e, crate::events::Event::ZoneChange {
                        old: o,
                        from: Zone::Battlefield,
                        to: Zone::Exile,
                        ..
                    } if *o == old)
                }) || g
                    .obj(old)
                    .next
                    .is_some_and(|n| g.obj(n).zone == Zone::Exile)
            };
            g.history
                .permanents_left
                .iter()
                .filter(|o| {
                    let old = g.obj(**o);
                    old.chars.is(crate::types::CardType::Creature)
                        && g.are_opponents(ctx.controller, old.controller)
                        && exiled(**o)
                })
                .count() as i64
        }
        // "the number of spells cast this turn" (by all players).
        "spells_cast_this_turn" => g.history.spells_cast.len() as i64,
        // Number of spells the controller has cast this turn.
        "spells_you_cast_this_turn" => g
            .history
            .spells_cast
            .iter()
            .filter(|(p, _)| *p == ctx.controller)
            .count() as i64,
        _ => 0,
    }
}

pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> bool {
    let _ = (g, ctx);
    // Conditions defined by keyword implementations (`kw/`).
    if let Some(b) = crate::kw::custom_condition(g, name, ctx) {
        return b;
    }
    // "you both own and control [this] and its meld partner" (CR 701.42a).
    if let Some(b) = crate::merge::custom_condition(g, name, ctx) {
        return b;
    }
    // "If you rolled doubles" (CR 706.5).
    if let Some(b) = crate::dice::custom_condition(name, ctx) {
        return b;
    }
    // "If two cards that share all their card types were milled this way" (CR 701.17c).
    if let Some(b) = crate::mill_rules::custom_condition(g, name, ctx) {
        return b;
    }
    // "If it's a creature card" about a revealed face-down permanent (CR 708.12).
    if let Some(b) = crate::facedown::custom_condition(g, name, ctx) {
        return b;
    }
    // "if you control three or more creatures that share a creature type".
    if let Some(b) = crate::oracle::patterns::creatures_share_a_type::custom_condition(g, name, ctx)
    {
        return b;
    }
    // A spell's own cost: "if you've cast another spell this turn" (CR 601.2f).
    if let Some(b) = crate::spell_costs::custom_condition(g, name, ctx) {
        return b;
    }
    // "Each player may search their library": whether that player can search.
    if let Some(b) = crate::search_rules::custom_condition(g, name, ctx) {
        return b;
    }
    // CR 307.5a: cast as though it had flash with its own ability, any time a sorcery
    // couldn't have been cast.
    if name == crate::oracle::patterns::r307_sorcery_timing::CAST_BY_OWN_FLASH_AT_INSTANT_TIMING {
        return ctx.source.is_some_and(|s| {
            let o = g.obj(s);
            ctx.cast.as_ref().or(o.cast.as_deref()).is_some_and(|c| {
                c.instant_timing
                    && matches!(c.method, CastMethod::Alternative(uid) if o.chars.abilities.iter().any(|a| {
                        a.uid == uid
                            && matches!(&a.kind, crate::ability::AbilityKind::Static(st)
                                if matches!(&st.effect, crate::ability::StaticEffect::CostModifier(cm)
                                    if matches!(cm.change, crate::ability::CostChange::FlashForAdditionalCost(_))))
                    }))
            })
        });
    }
    // "If you cast this spell during your main phase" (addendum).
    if let Some(b) =
        crate::oracle::patterns::r505_cast_during_main_phase::custom_condition(g, name, ctx)
    {
        return b;
    }
    // Main phase counting and "after upkeep" timing (CR 505.1b, 503.2).
    if let Some(b) = crate::turn_structure::custom_condition(g, name, ctx) {
        return b;
    }
    // "for as long as ~ remains tapped" (CR 611.2b).
    if let Some(b) = crate::untap_choice::custom_condition(g, name, ctx) {
        return b;
    }
    // Activation timings ("during their draw step", "before the end step").
    if let Some(b) =
        crate::oracle::patterns::activation_restrictions::custom_condition(g, name, ctx)
    {
        return b;
    }
    // Step-based casting restrictions ("only if you've been attacked this step").
    if let Some(b) = crate::oracle::patterns::restrictions_timing::custom_condition(g, name, ctx) {
        return b;
    }
    let you = ctx.controller;
    let h = &g.history;
    // "you've cast another red spell this turn": a spell of that color (as it was on the
    // stack) other than the source.
    if let Some(c) = name.strip_prefix("you_cast_another_spell_this_turn:") {
        let Some(color) = c.chars().next().and_then(Color::from_letter) else {
            return false;
        };
        // Not the source itself, nor the spell that became it ("When ~ enters, draw a card if
        // you've cast another blue spell this turn").
        return g.history.spells_cast.iter().any(|(p, o)| {
            *p == ctx.controller
                && crate::spell_costs::is_another(g, *o, ctx)
                && g.obj(*o).chars.colors.contains(color)
        });
    }
    // "[color] is the most common color among all permanents or is tied for most
    // common": a color no permanent has isn't common, even when all are colorless
    // (interpretation `a-color-no-permanent-has-isnt-the-most-common`).
    if let Some(c) = name.strip_prefix("most_common_color:") {
        let Some(color) = c.chars().next().and_then(Color::from_letter) else {
            return false;
        };
        let count = |c: Color| {
            g.permanents()
                .filter(|o| o.chars.colors.contains(c))
                .count()
        };
        let n = count(color);
        return n > 0 && Color::ALL.iter().all(|c| count(*c) <= n);
    }
    match name {
        // "if you attacked this turn" (raid): one or more creatures you controlled were
        // declared as attackers this turn (CR 508.3d).
        "you_attacked_this_turn" => h.attacking_players.contains(&you),
        // "if a permanent you controlled left the battlefield this turn" (last known
        // information of the permanents that left).
        "permanent_you_controlled_left_this_turn" => h
            .permanents_left
            .iter()
            .any(|o| g.obj(*o).controller == you),
        "creature_died_under_your_control_this_turn" => {
            h.creatures_died.iter().any(|o| g.obj(*o).controller == you)
        }
        "creature_died_under_an_opponents_control_this_turn" => h
            .creatures_died
            .iter()
            .any(|o| g.are_opponents(you, g.obj(*o).controller)),
        "you_descended_this_turn" => h.descended.get(&you).is_some_and(|n| *n > 0),
        "card_left_your_graveyard_this_turn" => {
            h.cards_left_graveyard.get(&you).is_some_and(|n| *n > 0)
        }
        "you_cast_noncreature_spell_this_turn" => h
            .spells_cast
            .iter()
            .any(|(p, s)| *p == you && !g.obj(*s).chars.card_types.contains(CardType::Creature)),
        // Werewolves (the previous turn's history).
        "no_spells_cast_last_turn" => {
            // (Before a game's first turn, restarted or not, there was no last turn.)
            g.last_turn_history.played && g.last_turn_history.spells_cast.is_empty()
        }
        "a_player_cast_two_spells_last_turn" => {
            let spells = &g.last_turn_history.spells_cast;
            spells
                .iter()
                .any(|(p, _)| spells.iter().filter(|(q, _)| q == p).count() >= 2)
        }
        "you_lost_life_last_turn" => g
            .last_turn_history
            .life_lost
            .get(&you)
            .is_some_and(|n| *n > 0),
        // "a permanent left the battlefield under your control this turn" (revolt).
        "permanent_left_under_your_control_this_turn" => g
            .history
            .permanents_left
            .iter()
            .any(|o| g.obj(*o).controller == ctx.controller),
        // "you were the starting player" (CR 103.1).
        "you_were_the_starting_player" => g.turn.starting_player == ctx.controller,
        // "an opponent lost life this turn".
        "opponent_lost_life_this_turn" => g
            .history
            .life_lost
            .iter()
            .any(|(p, n)| *n > 0 && g.are_opponents(ctx.controller, *p)),
        _ => false,
    }
}

/// Custom triggers. `chapter:N[,M]` implements Saga chapter abilities (CR 715.2c):
/// triggers when lore counters are put on the source, bringing the count from below N
/// to N or more.
pub fn custom_trigger(
    g: &Game,
    name: &str,
    src: ObjectId,
    ctl: PlayerId,
    ev: &Event,
) -> Vec<EventInfo> {
    let _ = ctl;
    // Triggers defined by keyword implementations (`kw/`).
    if let Some(v) = crate::kw::custom_trigger(g, name, src, ctl, ev) {
        return v;
    }
    // "When you unlock this door" (CR 709.5h), "Whenever this creature mutates".
    if let Some(v) = crate::rooms::custom_trigger(name, src, ev)
        .or_else(|| crate::merge::custom_trigger(name, src, ev))
        .or_else(|| crate::dice::custom_trigger(g, name, ctl, ev))
        .or_else(|| crate::variants::custom_trigger(g, name, src, ctl, ev))
        .or_else(|| crate::dungeons::custom_trigger(g, name, src, ev))
    {
        return v;
    }
    if let Some(ns) = name.strip_prefix("chapter:") {
        if let Event::CountersAdded {
            target: Entity::Object(o),
            kind,
            n,
            ..
        } = ev
        {
            if *o == src && kind.as_str() == counters::LORE {
                let after = g.obj(src).counter(counters::LORE);
                let before = after.saturating_sub(*n);
                let mut out = Vec::new();
                for part in ns.split(',') {
                    if let Ok(k) = part.trim().parse::<u32>() {
                        if before < k
                            && after >= k
                            && crate::saga::chapter_may_trigger(g, src, k, after)
                        {
                            out.push(EventInfo {
                                object: Some(src),
                                amount: k as i32,
                                ..Default::default()
                            });
                        }
                    }
                }
                return out;
            }
        }
        return vec![];
    }
    // "sticker placed:you" / "sticker placed:self": "Whenever you place a sticker",
    // "Whenever you put a sticker on ~".
    if let Some(which) = name.strip_prefix("sticker placed:") {
        if let Event::Custom {
            name: n,
            player: Some(p),
            obj: Some(o),
            amount,
        } = ev
        {
            let ok = n == crate::stickers::PLACED_EVENT
                && match which {
                    "you" => *p == ctl,
                    "self" => *o == src,
                    _ => false,
                };
            if ok {
                return vec![EventInfo {
                    object: Some(*o),
                    player: Some(*p),
                    amount: *amount,
                    ..Default::default()
                }];
            }
        }
        return vec![];
    }
    // "damage prevented:self": "Whenever damage that would be dealt to this is prevented"
    // (CR 615.13), once per prevention effect applied to simultaneous damage.
    if name == "damage prevented:self" {
        if let Event::DamagePrevented {
            source,
            target: Entity::Object(o),
            amount,
            ..
        } = ev
        {
            if *o == src {
                return vec![EventInfo {
                    object: Some(src),
                    other: Some(*source),
                    amount: *amount as i32,
                    ..Default::default()
                }];
            }
        }
        return vec![];
    }
    vec![]
}

pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) {
    // Effects defined by keyword implementations (`kw/`).
    if crate::kw::custom_effect(g, name, ctx) {
        return;
    }
    // A Siege's intrinsic ability (CR 310.12b).
    if crate::battle::custom_effect(g, name, ctx) {
        return;
    }
    // Game terms: choosing a party (CR 700.8d), ...
    if crate::game_terms::custom_effect(g, name, ctx) {
        return;
    }
    // "Each player may scry 1" (CR 701.22c).
    if crate::scry_rules::custom_effect(g, name, ctx) {
        return;
    }
    // "named-token:N:Name": create N tokens by name (CR 111.11).
    if let Some(spec) = name.strip_prefix("named-token:") {
        crate::tokens::create_named_tokens(g, spec, ctx);
        return;
    }
    // Zone rules and ante (CR 400-407).
    if crate::zones::custom_effect(g, name, ctx) {
        return;
    }
    // "The game is a draw" (CR 104.4c, 104.4e).
    if crate::game_end::custom_effect(g, name, ctx) {
        return;
    }
    // Redistributing life totals (CR 810.9f).
    if crate::multiplayer::two_headed::custom_effect(g, name, ctx) {
        return;
    }
    // "Target unblocked attacking creature becomes blocked" (CR 509.1h, 702.22i).
    if name == crate::oracle::patterns::k702_banding::TARGET_BECOMES_BLOCKED {
        let objs: Vec<ObjectId> = ctx
            .vars
            .get(&crate::ability::vars::AFFECTED)
            .map(|v| v.iter().filter_map(|e| e.object()).collect())
            .unwrap_or_default();
        for t in objs {
            crate::combat::become_blocked(g, t);
        }
        return;
    }
    // The planeswalking ability (CR 901.8, 701.31).
    if name == crate::planechase::PLANESWALK_EFFECT {
        crate::planechase::planeswalking_ability_resolves(g, ctx.controller);
        return;
    }
    // "Simultaneously planeswalk to [N plane cards]" (Spatial Merging).
    if let Some(n) = name.strip_prefix(crate::planechase::PLANESWALK_TO_PLANES) {
        crate::planechase::planeswalk_to(g, ctx.controller, n.parse().unwrap_or(1));
        return;
    }
    if name == crate::planechase::CHAOS_ENSUES_EFFECT {
        crate::planechase::chaos_ensues(g, ctx.controller);
        return;
    }
    if name == crate::planechase::ROLL_PLANAR_DIE_EFFECT {
        // Outside a Planechase game there's no planar die: nothing happens.
        if crate::planechase::is_planechase(g) {
            crate::planechase::roll_planar_die(g, ctx.controller);
        }
        return;
    }
    // "exile them, then meld them into [result]" (CR 701.42a).
    if crate::merge::custom_effect(g, name, ctx) {
        return;
    }
    // A merged or melded commander returning to the command zone (CR 903.9c).
    if crate::commander_rules::custom_effect(g, name, ctx) {
        return;
    }
    // Putting the cards a search found on top of a library in any order (CR 701.23).
    if crate::search_rules::custom_effect(g, name, ctx) {
        return;
    }
    // Locking and unlocking doors of Rooms (CR 709.5f, 709.5g).
    if crate::rooms::custom_effect(g, name, ctx) {
        return;
    }
    // "Roll again", rerolling stored results (CR 706.3c, 706.8b).
    if crate::dice::custom_effect(g, name, ctx) {
        return;
    }
    // Revealing a face-down permanent (CR 708.9, 708.12).
    if crate::facedown::custom_effect(g, name, ctx) {
        return;
    }
    // Distributing counters among targets (CR 601.2d).
    if crate::counter_rules::custom_effect(g, name, ctx) {
        return;
    }
    // Ordering the cards whose copies are cast one at a time (CR 707.12a).
    if crate::copy_rules::custom_effect(g, name, ctx) {
        return;
    }
    match name {
        crate::kw::suspend::CAST_SUSPENDED => crate::kw::suspend::cast_suspended(g, ctx),
        _ => {}
    }
}

/// "can't have more than N [kind] counters on it" (CR 704.5r).
pub fn counter_limits(g: &Game, id: ObjectId) -> Vec<(CounterKind, u32)> {
    crate::counter_rules::counter_limits(g, id)
}
