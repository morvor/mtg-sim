//! Registry of keyword rule implementations (CR 702).
//!
//! Each keyword (or small family of related keywords) lives in its own file in this
//! directory and implements [`KeywordRules`]. Register it in [`registry`] with one line.
//! Every hook has a no-op default, so an implementation only overrides what it needs.
//!
//! Hooks come in two flavors:
//! * **per-instance** hooks receive the [`Keyword`] instance (e.g. `derived`,
//!   `cast_options`, `optional_costs`) and are only called for objects that have the
//!   keyword;
//! * **global** hooks (combat checks, special actions, damage) are called on every
//!   registered implementation, which inspects the game itself.

use crate::ability::*;
use crate::casting::{CastOption, Illegal};
use crate::cost_choices::Announcing;
use crate::decision::{Action, SpecialAction};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::kwa::bending::with_waterbend_generic;
use crate::mana::{CostNeed, SpendContext};
use crate::object::*;
use crate::payment_rules;
use crate::rule_statics::payment::CostOf;
use crate::types::*;
use smol_str::SmolStr;
use std::sync::OnceLock;

/// Rules behavior for one keyword ability. All methods have no-op defaults.
#[allow(unused_variables)]
pub trait KeywordRules: Sync + Send {
    /// The keyword(s) this implementation handles.
    fn kinds(&self) -> &'static [KeywordKind];

    /// The implementing type with its module's path: its place in [`registry`]. Not meant to
    /// be overridden.
    fn type_path(&self) -> &'static str {
        std::any::type_name::<Self>()
    }

    /// Abilities the keyword stands for (triggered/activated/static). Called once per
    /// distinct keyword instance and cached.
    fn derived(&self, kw: &Keyword) -> Option<Vec<Ability>> {
        None
    }
    /// Whether a variable X the granting effect defines ("has ward {X}, where X is ...")
    /// is determined as the keyword's ability resolves (kept in [`Keyword::x`]) rather than
    /// whenever characteristics are computed (CR 702.21b).
    fn x_determined_on_resolution(&self) -> bool {
        false
    }
    /// Additional ways to cast `card` because it has `kw`.
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        vec![]
    }
    /// Ways to cast `card` because it has `kw` that don't involve an alternative cost
    /// (CR 118.9), so that an effect instructing a player to cast the card (CR 608.2g),
    /// even "without paying its mana cost", allows them too, e.g. casting a prototype card
    /// as a prototyped spell (CR 719.3). Without an alternative cost of their own.
    fn cast_options_with_any_cost(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
    ) -> Vec<CastOption> {
        vec![]
    }
    /// Whether a rule this keyword defines prohibits `p` from casting `card` as a spell
    /// with the characteristics `chars` (CR 601.3), e.g. "this half of this split card
    /// can't be cast from any zone other than a graveyard" (aftermath, CR 702.127a).
    /// `card` may be the spell already on the stack as its proposal is checked
    /// (CR 601.2e). Called for every registered implementation.
    fn cast_prohibited(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        false
    }
    /// Choices made for the spell or ability `stack_obj` with its targets, before them
    /// (CR 601.2c, 602.2b), that the targets' legality depends on: e.g. a player chosen
    /// (not targeted) whose graveyard the targets must come from, kept in `ctx` and the
    /// stack object for "that player". Returns false if a required choice can't be made.
    /// Called for every registered implementation; one acts only on a `body` its own
    /// rule marks. (`costs`: what the spell's targets must leave it able to pay.)
    fn choose_with_targets(
        &self,
        g: &mut Game,
        stack_obj: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
        costs: crate::cost_choices::Costs<'_>,
    ) -> bool {
        true
    }
    /// Whether a rule this implementation defines keeps `card` revealed to all players
    /// ("plays with that card revealed in their hand"). Called for every registered
    /// implementation.
    fn card_revealed(&self, g: &Game, card: ObjectId) -> bool {
        false
    }
    /// Replacement effects that act on a permanent that would become tapped, before it
    /// does ("if it would become tapped, instead it's turned face up and becomes tapped").
    /// Called for every registered implementation.
    fn before_tap(&self, g: &mut Game, obj: ObjectId) {}
    /// Replacement effects that act on the sources and recipients of damage about to be
    /// dealt (`events`: source, recipient, amount), before it's dealt. Called for every
    /// registered implementation.
    fn before_damage(&self, g: &mut Game, events: &[(ObjectId, Entity, u32)]) {}
    /// Replacement effects that act on the creatures that would assign combat damage in
    /// this combat damage step (`creatures`), before damage is assigned (CR 510.1).
    /// Called for every registered implementation.
    fn before_combat_damage_assignment(&self, g: &mut Game, creatures: &[ObjectId]) {}
    /// Ways to cast `card` that don't depend on a keyword it currently has, e.g. a
    /// foretold card face down in exile (CR 702.143a) or a plotted card (CR 702.170d).
    /// Called for every registered implementation.
    fn global_cast_options(&self, g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
        vec![]
    }
    /// Land cards outside `p`'s hand that a keyword's rule lets them play, e.g. a card
    /// with mayhem they discarded this turn (CR 702.187c). Called for every registered
    /// implementation; the usual rules for playing lands still apply (CR 305.2).
    fn playable_lands(&self, g: &Game, p: PlayerId) -> Vec<ObjectId> {
        vec![]
    }
    /// Optional additional costs announced while casting (name, cost, repeatable).
    fn optional_costs(
        &self,
        g: &Game,
        spell: ObjectId,
        kw: &Keyword,
    ) -> Vec<(SmolStr, Cost, bool)> {
        vec![]
    }
    /// Optional additional costs announced while casting `spell` that depend on all of its
    /// keywords together rather than on one instance of a keyword, e.g. several instances
    /// of replicate, each paid separately (CR 702.56b). Called for every registered
    /// implementation, after the per-instance [`KeywordRules::optional_costs`].
    fn spell_optional_costs(&self, g: &Game, spell: ObjectId) -> Vec<(SmolStr, Cost, bool)> {
        vec![]
    }
    /// Choices that casting `spell` with `method` calls for as it's proposed (CR 601.2b),
    /// e.g. the unblocked attacker to return for sneak (CR 702.190a), adding any costs they
    /// entail to `extra` (paid with the rest of the total cost, CR 601.2h). Called once
    /// per keyword kind the spell has, after its optional additional costs are announced. (See
    /// [`Self::permanent_to_choose`] too.)
    fn announce(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        kw: &Keyword,
        method: &CastMethod,
        extra: &mut Cost,
    ) -> Result<(), Illegal> {
        Ok(())
    }
    /// The permanent the controller of `card` chooses as they choose to cast it for the keyword
    /// `kw` it has (CR 601.2b), which is sacrificed or tapped as the total cost is paid and takes
    /// something off it: emerge, offering, harmonize ([`chosen_permanent`]). `None` for other
    /// keywords.
    fn permanent_to_choose(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
    ) -> Option<chosen_permanent::Choice> {
        None
    }
    /// Choices announced as `spell` is proposed (CR 601.2b) that are recorded by name in
    /// its `CastInfo::paid` (`paid`), such as promising a gift to an opponent
    /// (CR 702.174a, 702.174k). Called once per keyword kind the spell has, after its
    /// optional additional costs (`extra`) are announced.
    fn announce_choices(
        &self,
        g: &mut Game,
        spell: &Announcing<'_>,
        kw: &Keyword,
        extra: &Cost,
        paid: &mut Vec<SmolStr>,
    ) {
    }
    /// Adjust the targets/effect of a spell being cast.
    fn adjust_spell_body(&self, g: &Game, spell: ObjectId, kw: &Keyword, body: Body) -> Body {
        body
    }
    /// A text-changing effect (CR 612) this keyword makes on the spell `spell` that has
    /// it, cast paying the costs named `paid` (`CastInfo::paid`), applied to its
    /// characteristics `chars` in layer 3 (CR 613.1c), e.g. overload's "target" → "each"
    /// (CR 702.96c). Also applied to the characteristics a card would have as a spell cast
    /// a given way (CR 601.3e). `g.obj(spell).chars` isn't meaningful meanwhile.
    fn spell_text_change(
        &self,
        g: &Game,
        spell: ObjectId,
        kw: &Keyword,
        paid: &[SmolStr],
        chars: &mut Characteristics,
    ) {
    }
    /// Reduce/modify the total cost of the spell `card` cast with `method` (CR 601.2f): a
    /// cost reduction the keyword makes, applied after every increase and before the
    /// effects that directly affect the total cost (Trinisphere). `card` may still be in
    /// the zone it would be cast from (while checking whether it could be cast).
    fn cost_reduction(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
        x: u32,
    ) {
    }
    /// Changes to the total cost of `card` cast by `p` applied after every other cost
    /// increase and reduction (CR 601.2f), e.g. the reduction a card about to be cast
    /// would gain as it's put on the stack (a minimum total cost,
    /// [`GameRule::MinimumSpellCost`], applies after these). Called for every registered
    /// implementation.
    fn global_spell_cost(&self, g: &Game, p: PlayerId, card: ObjectId, cost: &mut Cost) {}
    /// Where a resolved instant/sorcery goes, if the keyword changes it.
    fn resolved_destination(
        &self,
        g: &Game,
        spell: ObjectId,
        kw: &Keyword,
    ) -> Option<(Zone, LibraryPosition)> {
        None
    }
    /// Where a resolving permanent spell is put instead of onto the battlefield, if the
    /// keyword changes it: e.g. a creature spell with rebound cast from its owner's hand
    /// is exiled (CR 702.88a; Jeskai Baller). [`KeywordRules::after_spell_resolved`] is
    /// then called as for an instant or sorcery.
    fn permanent_resolved_destination(
        &self,
        g: &Game,
        spell: ObjectId,
        kw: &Keyword,
    ) -> Option<(Zone, LibraryPosition)> {
        None
    }
    /// Whether [`KeywordRules::resolved_destination`] is a replacement effect of the
    /// spell being put into its owner's graveyard ("instead of putting it into your
    /// graveyard as it resolves, ...", CR 614.1a): if other replacement effects would
    /// apply to that event, its controller chooses which to apply (CR 616.1). Not so for
    /// an effect that applies wherever the card would go ("exile it instead of putting it
    /// anywhere else", see [`KeywordRules::resolved_destination_anywhere_else`]), nor for a
    /// spell whose own instruction puts it somewhere ("Exile this spell.").
    fn resolved_destination_replaces(&self) -> bool {
        true
    }
    /// Whether [`KeywordRules::resolved_destination`] is an effect that applies wherever
    /// the card would go ("exile it instead of putting it anywhere else": flashback,
    /// jump-start, ...): a replacement effect of a static ability of the card, which the
    /// keyword's derived ability generates. The spell is then proposed to its owner's
    /// graveyard, and its controller chooses among that effect and the others replacing
    /// the move (CR 616.1; `keyword_impls::choose_resolved_spell_destination`): another
    /// one applied first (Rest in Peace's, Feather, the Redeemed's), this one no longer
    /// applies to a card already going to exile.
    fn resolved_destination_anywhere_else(&self) -> bool {
        false
    }
    /// After an instant or sorcery spell with this keyword resolved and was put where it
    /// goes (`new` is the card there, e.g. in exile after
    /// [`KeywordRules::resolved_destination`] sent it there), e.g. rebound's delayed
    /// triggered ability (CR 702.88a). Called once per keyword kind the spell had as it
    /// last existed on the stack; for a keyword that replaces its being put into a graveyard
    /// ([`KeywordRules::resolved_destination_replaces`]), only if that's the effect applied.
    fn after_spell_resolved(&self, g: &mut Game, spell: ObjectId, kw: &Keyword, new: ObjectId) {}
    /// Where each effect applying to a resolved instant or sorcery spell other than its own
    /// keywords' sends it ("exile that spell instead of putting it into your graveyard as it
    /// resolves"), with a description of that effect. Called for every registered
    /// implementation. The spell's controller chooses among these and the other effects that
    /// replace its being put into a graveyard (CR 616.1; [`resolved_destinations`]).
    fn global_resolved_destinations(
        &self,
        g: &Game,
        spell: ObjectId,
    ) -> Vec<((Zone, LibraryPosition), String)> {
        vec![]
    }
    /// After an instant or sorcery spell resolved and was put (`new`) where the `which`th of
    /// this implementation's [`KeywordRules::global_resolved_destinations`] sent it: what else
    /// that effect does ("If you do, return it to your hand at the beginning of the next end
    /// step.").
    fn global_after_spell_resolved(
        &self,
        g: &mut Game,
        spell: ObjectId,
        which: usize,
        new: ObjectId,
    ) {
    }
    /// After a permanent spell with this keyword resolves (`new` is the permanent).
    fn after_permanent_resolves(&self, g: &mut Game, spell: ObjectId, new: ObjectId, kw: &Keyword) {
    }

    // --- global hooks ---
    fn special_actions(&self, g: &Game, p: PlayerId) -> Vec<Action> {
        vec![]
    }
    /// Return Some(result) if this implementation handles the special action.
    fn perform_special_action(
        &self,
        g: &mut Game,
        p: PlayerId,
        sa: &SpecialAction,
    ) -> Option<Result<(), Illegal>> {
        None
    }
    fn block_allowed(&self, g: &Game, blocker: ObjectId, attacker: ObjectId) -> bool {
        true
    }
    /// Whether `p` may activate the activated ability `a` of `src` as far as this
    /// implementation is concerned (e.g. "Players can't cycle cards", CR 702.29f).
    fn activation_allowed(&self, g: &Game, p: PlayerId, src: ObjectId, a: &Ability) -> bool {
        true
    }
    /// Whether the ability `a` of `src` could still be activated (as a mana ability, CR
    /// 605.3a) once `p` has begun to activate the ability `during` (source, uid): checked
    /// when deciding whether `during` could be activated and paid for.
    fn activation_allowed_during(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        during: (ObjectId, u64),
    ) -> bool {
        true
    }
    /// The increases and reductions a keyword's rules make to the total cost of `p` activating
    /// the ability `a` of `src`, applied with those of effects (CR 601.2f, 602.2b): e.g. a
    /// power-up ability's cost is reduced by its permanent's mana cost the turn it entered (CR
    /// 702.193a).
    fn activation_cost_changes(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
    ) -> Vec<CostChange> {
        vec![]
    }
    fn attack_declaration_ok(&self, g: &Game, decl: &[(ObjectId, Entity)]) -> bool {
        true
    }
    fn block_declaration_ok(
        &self,
        g: &Game,
        options: &[(ObjectId, Vec<ObjectId>)],
        decl: &[(ObjectId, ObjectId)],
    ) -> bool {
        true
    }
    fn pay_attack_costs(&self, g: &mut Game, ap: PlayerId, declared: &[(ObjectId, Entity)]) {}
    fn pay_block_costs(&self, g: &mut Game, blocks: &[(ObjectId, ObjectId)]) {}
    fn before_combat_damage(&self, g: &mut Game, assignments: &mut Vec<(ObjectId, Entity, u32)>) {}
    fn assigns_as_though_unblocked(&self, g: &mut Game, creature: ObjectId) -> bool {
        false
    }
    /// The player who assigns this attacking or blocking creature's combat damage instead
    /// of its controller, dividing it freely among the creatures it's blocked by or
    /// blocking (banding, CR 702.22j–k).
    fn combat_damage_assigner(&self, g: &Game, creature: ObjectId) -> Option<PlayerId> {
        None
    }
    /// Attack requirements this implementation's rules impose on the attacking players'
    /// creatures (CR 508.1d). Called for every registered implementation.
    fn attack_requirements(&self, g: &Game) -> Vec<crate::combat::AttackRequirement> {
        vec![]
    }
    /// Other attacking creatures that become blocked by the same blocking creature when
    /// `attacker` becomes blocked by it (or become blocked when an effect blocks it), e.g.
    /// the rest of its band (CR 702.22h–i).
    fn also_blocked(&self, g: &Game, attacker: ObjectId) -> Vec<ObjectId> {
        vec![]
    }
    fn after_damage(
        &self,
        g: &mut Game,
        source: ObjectId,
        target: Entity,
        amount: u32,
        combat: bool,
    ) {
    }
    /// Prevention effects (CR 615) that keyword abilities generate for a proposed damage
    /// event, each preventing all of that damage (e.g. protection, CR 702.16e).
    fn damage_prevention(&self, g: &Game, source: ObjectId, target: Entity) -> Vec<KeywordShield> {
        vec![]
    }
    fn day_night_changed(&self, g: &mut Game) {}
    /// Whether a rule this implementation defines forbids `e` as a target of the target
    /// slot `spec` of the spell or ability `source` (CR 115.4), e.g. "can't be the target
    /// of spells that can target only Walls". Called for every registered implementation.
    fn target_forbidden(
        &self,
        g: &Game,
        spec: &TargetSpec,
        e: Entity,
        source: Option<ObjectId>,
    ) -> bool {
        false
    }
    /// Whether damage marked on the permanent `id` isn't removed in the cleanup step (an
    /// exception to CR 514.2).
    fn keeps_damage_in_cleanup(&self, g: &Game, id: ObjectId) -> bool {
        false
    }
    /// A player drew `card` (the `nth` card they drew this turn), as it's drawn: e.g.
    /// "you may reveal this card as you draw it" (CR 121.9, 702.94a).
    fn after_draw(&self, g: &mut Game, p: PlayerId, card: ObjectId, nth: u32) {}
    fn is_mutating(&self, g: &Game, spell: ObjectId) -> bool {
        false
    }
    fn resolve_mutate(&self, g: &mut Game, spell: ObjectId) -> bool {
        false
    }
    fn unbestow(&self, g: &mut Game, spell: ObjectId) -> bool {
        false
    }
    /// Just before a resolving permanent spell is put onto the battlefield (CR 608.3):
    /// e.g. the effect making a bestowed Aura spell an Aura is carried over to the
    /// permanent, so it enters as an Aura (CR 702.103b, 614.12).
    fn before_permanent_enters(&self, g: &mut Game, spell: ObjectId) {}
    /// How the permanent a resolving permanent spell becomes enters the battlefield
    /// (CR 608.3), if a keyword of the spell changes it: e.g. a spell whose sneak cost was
    /// paid enters tapped and attacking (CR 702.190b). Called for every registered
    /// implementation, after [`KeywordRules::before_permanent_enters`].
    fn permanent_spell_etb(
        &self,
        g: &mut Game,
        spell: ObjectId,
        etb: &mut crate::replacement::EtbInfo,
    ) {
    }
    /// Called for each event as triggered abilities are detected (CR 603.2): for
    /// triggered abilities a keyword's rules define that have no source (e.g. the
    /// inherent ability of a player with speed, CR 702.179d), and for records a keyword's
    /// rules keep about the game.
    fn on_event(&self, g: &mut Game, ev: &Event) {}
    /// Whether an Aura that's unattached or attached to an illegal object or player stays
    /// on the battlefield instead of being put into its owner's graveyard (an exception to
    /// CR 704.5m, e.g. a bestowed Aura, CR 702.103f): the keyword's own
    /// [`KeywordRules::state_based_actions_after_moves`] deal with it.
    fn keeps_unattached_aura(&self, g: &Game, aura: ObjectId) -> bool {
        false
    }
    /// Called as the permanent `obj` becomes attached to an object or player, or enters the
    /// battlefield attached to one, its characteristics as computed before that: rules
    /// about what attaching it does ("Attaching an Equipment with reconfigure to another
    /// creature causes the Equipment to stop being a creature", CR 702.151b).
    fn became_attached(&self, g: &mut Game, obj: ObjectId) {}
    /// Called when the permanent `obj` has become unattached ([`Game::unattach`]): rules
    /// about what a permanent does once it's unattached ("If a bestowed Aura becomes
    /// unattached, it ceases to be bestowed", CR 702.103f).
    fn became_unattached(&self, g: &mut Game, obj: ObjectId) {}
    /// Replaces `p`'s paying `n` (> 0) life, which they can pay (CR 119.4), with something
    /// else ("If you would pay life ..., exile that many cards ... instead"); returns true
    /// if it did (the life counts as paid).
    fn pay_life_instead(&self, g: &mut Game, p: PlayerId, n: u32) -> bool {
        false
    }
    /// Whether [`KeywordRules::pay_life_instead`] would replace `p`'s paying `n` (> 0) life
    /// now, in one payment or several: `p` keeps that life, for the plan of a payment.
    fn replaces_paying_life(&self, g: &Game, p: PlayerId, n: u32) -> bool {
        false
    }
    /// What a static ability of this keyword does "any time" the game is in some state,
    /// such as a player getting the city's blessing from ascend (CR 702.131b). Checked each
    /// time state-based actions are checked, before them.
    fn static_state_checks(&self, g: &mut Game) {}
    /// State-based actions a keyword defines (e.g. space sculptor's sector designations,
    /// CR 704.5u). Returns true if any action was performed.
    fn state_based_actions(&self, g: &mut Game) -> bool {
        false
    }
    /// State-based actions a keyword defines that change permanents other state-based
    /// actions of the same check may move (a bestowed Aura becoming unattached and ceasing
    /// to be bestowed, CR 702.103f). They're performed after those zone changes, like the
    /// check's other unattachments, so a permanent that left keeps its last known
    /// information from before any of them (CR 704.3, 704.8). Returns true if any action
    /// was performed.
    fn state_based_actions_after_moves(&self, g: &mut Game) -> bool {
        false
    }
    /// The permanents `active` untaps during their untap step (CR 502.3), about to be
    /// untapped: a replacement effect may take some out and do something else instead.
    fn untap_step(&self, g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {}
    /// A spending restriction (CR 106.6) on mana `p` adds to their pool with a mana
    /// ability of `src` that carries none of its own.
    fn added_mana_restriction(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
    ) -> Option<crate::mana::ManaRestriction> {
        None
    }
    /// Additional times `p` may activate one loyalty ability of the planeswalker `src` this
    /// turn (CR 606.3), on top of the usual once.
    fn extra_loyalty_activations(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
    ) -> Vec<crate::activation_costs::ExtraLoyaltyActivations> {
        vec![]
    }
    /// Evaluates a named [`Condition::Custom`] this implementation defines, if it's one.
    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        None
    }
    /// Performs a named [`Effect::Custom`] this implementation defines; returns true if it
    /// was one.
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        false
    }
    /// Whether the player (`ctx.controller`) could perform a named [`Effect::Custom`] this
    /// implementation defines when it's a cost or an optional action (CR 118.3), e.g.
    /// exiling a craft ability's materials: `None` if it isn't one of its effects.
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        None
    }
    /// Matches a named [`TriggerCond::Custom`] this implementation defines against an
    /// event, for the triggered ability of `src` controlled by `ctl`.
    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        src: ObjectId,
        ctl: PlayerId,
        ev: &Event,
    ) -> Option<Vec<EventInfo>> {
        None
    }
    /// Whether a named [`TriggerCond::Custom`] this implementation defines "looks back in
    /// time" for the event (CR 603.10), e.g. one that triggers on a player sacrificing a
    /// permanent (CR 603.10a): whether it triggers is determined from the abilities that
    /// existed immediately before the event. `None` if it isn't one of its triggers.
    fn custom_trigger_looks_back(&self, name: &str, ev: &Event) -> Option<bool> {
        None
    }
    /// A named value (`Value::Custom(name)`) computed by this implementation, e.g. the
    /// number of spells cast before a storm spell (CR 702.40a).
    fn custom_value(&self, g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<i64> {
        None
    }
    /// Applies a named [`Modification::Custom`] this implementation defines to the
    /// characteristics `chars` of `target` (in the modification's layer); returns true if
    /// it was one.
    fn custom_modification(
        &self,
        g: &Game,
        name: &str,
        chars: &mut Characteristics,
        ctx: &Ctx,
        target: ObjectId,
    ) -> bool {
        false
    }
    /// A named object filter (`Filter::Custom(name)`) evaluated by this implementation,
    /// e.g. "creature that convoked it" (CR 702.51c).
    fn custom_filter(
        &self,
        g: &Game,
        name: &str,
        id: ObjectId,
        ctx: &crate::eval::Ctx,
    ) -> Option<bool> {
        None
    }
    /// Once the total cost of `spell` is locked in (CR 601.2f), and before any of it is paid:
    /// activates the mana abilities (CR 601.2g) that put something where this keyword then
    /// takes it from to pay part of `cost` ([`Self::pay_mana_otherwise`]): a permanent
    /// sacrificed for mana, whose card is exiled for delve.
    fn activate_mana_abilities_first(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        cost: &Cost,
    ) {
    }
    /// Once the total cost of `spell` is locked in (CR 601.2f), ways this keyword lets its
    /// controller pay part of it other than with mana, performed as the total cost is paid
    /// (CR 601.2h): e.g. tapping creatures for convoke (CR 702.51a–b). Takes what was paid
    /// out of `cost`.
    fn pay_mana_otherwise(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        kw: &Keyword,
        cost: &mut Cost,
    ) -> Result<(), Illegal> {
        Ok(())
    }
    /// Whether what [`Self::pay_mana_otherwise`] paid relies on the spell still having this
    /// keyword as its total cost is paid (CR 601.2h): a static ability of the spell that
    /// functions while it's on the stack ("rather than pay that mana": convoke, improvise,
    /// delve), not part of determining the total cost (CR 601.2f). If the spell lost it
    /// while mana abilities were activated (CR 601.2g), that payment can't be made.
    fn pays_as_cost_is_paid(&self) -> bool {
        false
    }
    /// For the check whether `card` could be cast with `method`, as a spell with the
    /// characteristics `chars` (the keywords it would be given included): takes out of
    /// `cost` what this keyword could pay other than with mana (see
    /// [`KeywordRules::pay_mana_otherwise`]).
    #[allow(clippy::too_many_arguments)]
    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
    ) {
    }
    /// The objects this keyword of `spell` could take, one for each generic mana of its total cost
    /// `cost`, and how many at most (delve's cards, improvise's artifacts): for the default choice
    /// of a keyword that pays before it ([`left_by_those_after`]).
    fn could_take(&self, g: &Game, p: PlayerId, spell: ObjectId, cost: &Cost) -> Option<CostNeed> {
        None
    }
}

/// See [`KeywordRules::static_state_checks`].
pub fn static_state_checks(g: &mut Game) {
    for r in registry() {
        r.static_state_checks(g);
    }
}

/// Keyword-defined state-based actions (see [`KeywordRules::state_based_actions`]).
pub fn state_based_actions(g: &mut Game) -> bool {
    let mut performed = false;
    for r in registry() {
        performed |= r.state_based_actions(g);
    }
    performed
}

/// See [`KeywordRules::state_based_actions_after_moves`].
pub fn state_based_actions_after_moves(g: &mut Game) -> bool {
    let mut performed = false;
    for r in registry() {
        performed |= r.state_based_actions_after_moves(g);
    }
    performed
}

// Every file in this directory is a module (generated by build.rs).
include!(concat!(env!("OUT_DIR"), "/kw_mods.rs"));

/// A prevention effect generated by a keyword ability of a permanent or player (see
/// [`KeywordRules::damage_prevention`]).
#[derive(Clone, Debug)]
pub struct KeywordShield {
    /// The permanent or player whose ability generates the effect.
    pub holder: Entity,
    /// Distinguishes the holder's abilities: each applies only once to an event (CR 614.5).
    pub id: u64,
    /// The player who controls the effect.
    pub controller: PlayerId,
    pub text: String,
}

/// Registration of a keyword implementation. In a file in `src/kw/`:
///
/// ```ignore
/// pub struct Prowess;
/// impl KeywordRules for Prowess { fn kinds(&self) -> &'static [KeywordKind] { &[KeywordKind::Prowess] } ... }
/// inventory::submit! { KeywordRegistration(&Prowess) }
/// ```
pub struct KeywordRegistration(pub &'static dyn KeywordRules);
inventory::collect!(KeywordRegistration);

/// All registered keyword implementations, by type path. The actions and costs a player is
/// offered are listed in this order, and `inventory` has the registrations as the linker
/// placed them, which changes from build to build: a seed, or a transcript's answers by
/// number, would play another game.
pub fn registry() -> &'static [&'static dyn KeywordRules] {
    static R: OnceLock<Vec<&'static dyn KeywordRules>> = OnceLock::new();
    R.get_or_init(|| {
        let mut all: Vec<_> = inventory::iter::<KeywordRegistration>
            .into_iter()
            .map(|r| r.0)
            .collect();
        all.sort_by_key(|r| r.type_path());
        all
    })
}

fn impls_for(kind: KeywordKind) -> impl Iterator<Item = &'static &'static dyn KeywordRules> {
    registry().iter().filter(move |r| r.kinds().contains(&kind))
}

// ---------------------------------------------------------------------------
// Dispatchers used by keyword_impls.rs
// ---------------------------------------------------------------------------

pub fn x_determined_on_resolution(kind: KeywordKind) -> bool {
    impls_for(kind).any(|r| r.x_determined_on_resolution())
}

pub fn derived(kw: &Keyword) -> Vec<Ability> {
    for r in impls_for(kw.kind) {
        if let Some(v) = r.derived(kw) {
            return v;
        }
    }
    vec![]
}

pub fn cast_options(g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
    let mut out = cast_options_as_it_is(g, p, card);
    // Cast as another face or half, with the keywords it has with that face's
    // characteristics (CR 601.3e), or as a prototyped spell (CR 719.3a).
    crate::cast_faces::extend_cast_options(g, p, card, &mut out);
    out
}

/// The ways that marks on `card` (a plotted or foretold card) and the keywords it has, or
/// would have as it's cast, offer to cast it with the characteristics it has.
pub fn cast_options_as_it_is(g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
    let mut out: Vec<CastOption> = registry()
        .iter()
        .flat_map(|r| r.global_cast_options(g, p, card))
        .collect();
    let mut kws: Vec<Keyword> = g
        .characteristics_to_cast(card)
        .keywords()
        .cloned()
        .collect();
    // Keywords static abilities make it gain as it's cast ("Assassin spells you cast have
    // freerunning {B}{B}", CR 611.3a, 601.3).
    for k in crate::next_spell::cast_grant_keywords(g, p, card) {
        if !kws.iter().any(|x| format!("{x:?}") == format!("{k:?}")) {
            kws.push(k);
        }
    }
    out.extend(keyword_cast_options(g, p, card, &kws));
    out
}

/// The ways `kws` (keywords `card` has, or would have, CR 601.3e) offer to cast it.
pub fn keyword_cast_options(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    kws: &[Keyword],
) -> Vec<CastOption> {
    let mut out = Vec::new();
    for kw in kws {
        for r in impls_for(kw.kind) {
            out.extend(r.cast_options(g, p, card, kw));
        }
    }
    out
}

/// See [`KeywordRules::playable_lands`].
pub fn playable_lands(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    registry()
        .iter()
        .flat_map(|r| r.playable_lands(g, p))
        .collect()
}

/// See [`KeywordRules::cast_options_with_any_cost`].
pub fn cast_options_with_any_cost(g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
    let mut out = Vec::new();
    for kw in &distinct_kinds(&g.obj(card).chars) {
        for r in impls_for(kw.kind) {
            out.extend(r.cast_options_with_any_cost(g, p, card, kw));
        }
    }
    out
}

/// See [`KeywordRules::card_revealed`].
pub fn card_revealed(g: &Game, card: ObjectId) -> bool {
    registry().iter().any(|r| r.card_revealed(g, card))
        || crate::cast_rules::revealed_and_unplayable(g, card)
        || crate::cast_rules::revealed_while_on_top(g, card)
}

/// See [`KeywordRules::before_tap`].
pub fn before_tap(g: &mut Game, obj: ObjectId) {
    for r in registry() {
        r.before_tap(g, obj);
    }
}

/// See [`KeywordRules::before_damage`].
pub fn before_damage(g: &mut Game, events: &[(ObjectId, Entity, u32)]) {
    for r in registry() {
        r.before_damage(g, events);
    }
}

/// See [`KeywordRules::before_combat_damage_assignment`].
pub fn before_combat_damage_assignment(g: &mut Game, creatures: &[ObjectId]) {
    for r in registry() {
        r.before_combat_damage_assignment(g, creatures);
    }
}

/// See [`KeywordRules::choose_with_targets`].
pub fn choose_with_targets(
    g: &mut Game,
    stack_obj: ObjectId,
    body: &Body,
    ctx: &mut Ctx,
    costs: crate::cost_choices::Costs<'_>,
) -> bool {
    registry()
        .iter()
        .all(|r| r.choose_with_targets(g, stack_obj, body, ctx, costs))
}

/// See [`KeywordRules::cast_prohibited`].
pub fn cast_prohibited(g: &Game, p: PlayerId, card: ObjectId, chars: &Characteristics) -> bool {
    registry()
        .iter()
        .any(|r| r.cast_prohibited(g, p, card, chars))
}

pub fn optional_costs(g: &Game, spell: ObjectId) -> Vec<(SmolStr, Cost, bool)> {
    let mut out = Vec::new();
    let kws: Vec<Keyword> = g.obj(spell).chars.keywords().cloned().collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            out.extend(r.optional_costs(g, spell, kw));
        }
    }
    for r in registry() {
        out.extend(r.spell_optional_costs(g, spell));
    }
    out
}

/// See [`KeywordRules::announce`] and [`KeywordRules::permanent_to_choose`]. (`paid`: the names
/// of the additional costs announced for the spell, `extra`.)
pub fn announce(
    g: &mut Game,
    spell: &Announcing<'_>,
    paid: &[SmolStr],
    extra: &mut Cost,
) -> Result<(), Illegal> {
    let kws = distinct_kinds_cast_with(&g.obj(spell.id).chars, spell.opt);
    for kw in &kws {
        for r in impls_for(kw.kind) {
            r.announce(g, spell.p, spell.id, kw, &spell.opt.method, extra)?;
        }
    }
    chosen_permanent::announce(g, spell, extra, paid)
}

/// See [`KeywordRules::announce_choices`].
pub fn announce_choices(
    g: &mut Game,
    spell: &Announcing<'_>,
    extra: &Cost,
    paid: &mut Vec<SmolStr>,
) {
    for kw in &distinct_kinds(&g.obj(spell.id).chars) {
        for r in impls_for(kw.kind) {
            r.announce_choices(g, spell, kw, extra, paid);
        }
    }
}

pub fn adjust_spell_body(g: &Game, spell: ObjectId, mut body: Body) -> Body {
    let kws: Vec<Keyword> = g.obj(spell).chars.keywords().cloned().collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            body = r.adjust_spell_body(g, spell, kw, body);
        }
    }
    body
}

/// Layer 3: the text-changing effects keywords make on the spells that have them (see
/// [`KeywordRules::spell_text_change`]).
pub fn spell_text_changes(g: &mut Game, live: &[ObjectId]) {
    let spells: Vec<ObjectId> = g
        .stack
        .iter()
        .copied()
        .filter(|id| live.contains(id) && g.obj(*id).is_spell())
        .collect();
    for id in spells {
        let paid = g
            .obj(id)
            .stack
            .as_deref()
            .map(|si| si.cast.paid.clone())
            .unwrap_or_default();
        let mut c = std::mem::take(&mut g.objects[id.0 as usize].chars);
        apply_spell_text_changes(g, id, &paid, &mut c);
        g.objects[id.0 as usize].chars = c;
    }
}

/// The text-changing effects the keywords of `chars` make on a spell cast paying the costs
/// named `paid` (see [`KeywordRules::spell_text_change`]).
pub fn apply_spell_text_changes(
    g: &Game,
    spell: ObjectId,
    paid: &[SmolStr],
    chars: &mut Characteristics,
) {
    for kw in &distinct_kinds(chars) {
        for r in impls_for(kw.kind) {
            r.spell_text_change(g, spell, kw, paid, chars);
        }
    }
}

/// The keywords of `chars` that reduce or otherwise change the cost `cost` of casting
/// `card` (see [`KeywordRules::cost_reduction`]).
pub fn cost_changing_keywords(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    x: u32,
) -> Vec<Keyword> {
    let mut out = Vec::new();
    for kw in chars.keywords() {
        for r in impls_for(kw.kind) {
            let mut c = cost.clone();
            r.cost_reduction(g, p, card, kw, method, &mut c, x);
            if format!("{c:?}") != format!("{cost:?}")
                && !out
                    .iter()
                    .any(|k: &Keyword| format!("{k:?}") == format!("{kw:?}"))
            {
                out.push(kw.clone());
            }
        }
    }
    out
}

/// The reductions the keywords of `card` make to its total cost `cost` as it's cast with
/// `opt` (see [`KeywordRules::cost_reduction`]): each instance's (undaunted, CR 702.125c),
/// but of the keyword whose cost it's cast for only the instance's with that cost; those of
/// the permanent it has chosen for emerge, offering or harmonize included.
pub fn cost_reductions(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    cost: &mut Cost,
    x: u32,
) {
    let cast_for = |k: &&Keyword| opt.method == CastMethod::Keyword(k.kind);
    let used = distinct_kinds_cast_with(chars, opt);
    let others = chars.keywords().filter(|k| !cast_for(k));
    for kw in others.chain(used.iter().filter(cast_for)) {
        for r in impls_for(kw.kind) {
            r.cost_reduction(g, p, card, kw, &opt.method, cost, x);
        }
    }
    chosen_permanent::reduce(g, p, card, chars, opt, cost);
}

/// See [`KeywordRules::global_spell_cost`].
pub fn global_spell_cost(g: &Game, p: PlayerId, card: ObjectId, cost: &mut Cost) {
    for r in registry() {
        r.global_spell_cost(g, p, card, cost);
    }
}

/// What sent a resolved instant or sorcery spell elsewhere instead of its being put into its
/// owner's graveyard: the one of the effects that replace that its controller chose (CR
/// 616.1), so only what follows from it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SentBy {
    /// It was cast as an Adventure or an Omen (CR 716.3d, 721.3d).
    Inset,
    /// A keyword it has (rebound, buyback).
    Keyword(KeywordKind),
    /// An effect applying to it: which implementation's, and which of those
    /// ([`KeywordRules::global_resolved_destinations`]).
    Effect(usize, usize),
}

/// An effect that would send a resolved instant or sorcery spell to `to` instead of its being
/// put into its owner's graveyard ([`resolved_destinations`]).
pub struct SentTo {
    pub to: (Zone, LibraryPosition),
    pub by: SentBy,
    pub label: String,
}

/// The destination the spell's own instruction gives it as it resolves ("Exile this
/// spell.", paradigm): a keyword's destination that is neither a replacement effect among
/// which its controller chooses ([`KeywordRules::resolved_destination_replaces`]) nor an
/// "anywhere else" effect ([`KeywordRules::resolved_destination_anywhere_else`]). The
/// spell isn't put into a graveyard, so no effect replacing that applies (Feather, the
/// Redeemed's ruling: "If an instant or sorcery spell's own instructions tell you to exile
/// it or put it anywhere else, it won't try to be put into your graveyard").
pub fn own_instruction_destination(g: &Game, spell: ObjectId) -> Option<(Zone, LibraryPosition)> {
    distinct_kinds(&g.obj(spell).chars).iter().find_map(|kw| {
        impls_for(kw.kind)
            .filter(|r| {
                !r.resolved_destination_replaces() && !r.resolved_destination_anywhere_else()
            })
            .find_map(|r| r.resolved_destination(g, spell, kw))
    })
}

/// The effects that replace a resolved instant or sorcery spell's being put into its owner's
/// graveyard ("... instead of putting it into your graveyard as it resolves", CR 614.1a), of
/// which its controller chooses one (CR 616.1): what an Adventure or Omen spell does, its
/// keywords (rebound, buyback), and other effects applying to it (Feather, the Redeemed's).
/// Those that replace such a move of any card (Rest in Peace's), or any move from the stack
/// ([`KeywordRules::resolved_destination_anywhere_else`]), apply in the replacement pipeline.
pub fn resolved_destinations(g: &Game, spell: ObjectId) -> Vec<SentTo> {
    let mut out: Vec<SentTo> = crate::adventure::resolved_destination(g, spell)
        .into_iter()
        .collect();
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind).filter(|r| r.resolved_destination_replaces()) {
            out.extend(r.resolved_destination(g, spell, kw).map(|to| SentTo {
                to,
                by: SentBy::Keyword(kw.kind),
                label: format!(
                    "{}: {} instead",
                    kw.kind.name(),
                    crate::prompts::moved_to(to.0)
                ),
            }));
        }
    }
    for (i, r) in registry().iter().enumerate() {
        let effects = r.global_resolved_destinations(g, spell).into_iter();
        out.extend(effects.enumerate().map(|(k, (to, label))| SentTo {
            to,
            by: SentBy::Effect(i, k),
            label,
        }));
    }
    out
}

/// See [`KeywordRules::permanent_resolved_destination`].
pub fn permanent_resolved_destination(
    g: &Game,
    spell: ObjectId,
) -> Option<((Zone, LibraryPosition), SentBy)> {
    distinct_kinds(&g.obj(spell).chars).iter().find_map(|kw| {
        impls_for(kw.kind)
            .find_map(|r| r.permanent_resolved_destination(g, spell, kw))
            .map(|to| (to, SentBy::Keyword(kw.kind)))
    })
}

/// What follows the resolved spell's having been put where it goes (`new`), sent there `by`
/// one of its [`resolved_destinations`] if not by its own instruction or another effect.
pub fn after_spell_resolved(g: &mut Game, spell: ObjectId, new: ObjectId, by: Option<SentBy>) {
    match by {
        Some(SentBy::Inset) => crate::adventure::after_resolved(g, spell, new),
        Some(SentBy::Effect(i, k)) => registry()[i].global_after_spell_resolved(g, spell, k, new),
        _ => {}
    }
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind) {
            if !r.resolved_destination_replaces() || by == Some(SentBy::Keyword(kw.kind)) {
                r.after_spell_resolved(g, spell, kw, new);
            }
        }
    }
}

pub fn after_permanent_resolves(g: &mut Game, spell: ObjectId, new: ObjectId) {
    let kws: Vec<Keyword> = g.obj(new).chars.keywords().cloned().collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            r.after_permanent_resolves(g, spell, new, kw);
        }
    }
}

pub fn special_actions(g: &Game, p: PlayerId) -> Vec<Action> {
    registry()
        .iter()
        .flat_map(|r| r.special_actions(g, p))
        .collect()
}

pub fn perform_special_action(g: &mut Game, p: PlayerId, sa: SpecialAction) -> Result<(), Illegal> {
    for r in registry() {
        if let Some(res) = r.perform_special_action(g, p, &sa) {
            return res;
        }
    }
    Err(Illegal(format!("unsupported special action {sa:?}")))
}

pub fn block_allowed(g: &Game, blocker: ObjectId, attacker: ObjectId) -> bool {
    registry()
        .iter()
        .all(|r| r.block_allowed(g, blocker, attacker))
}

/// See [`KeywordRules::activation_cost_changes`].
pub fn activation_cost_changes(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
) -> Vec<CostChange> {
    let mut changes = Vec::new();
    for r in registry() {
        let more = r.activation_cost_changes(g, p, src, a);
        if !more.is_empty() {
            changes.extend(more);
        }
    }
    changes
}

pub fn activation_allowed(g: &Game, p: PlayerId, src: ObjectId, a: &Ability) -> bool {
    registry()
        .iter()
        .all(|r| r.activation_allowed(g, p, src, a))
}

pub fn activation_allowed_during(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    during: (ObjectId, u64),
) -> bool {
    registry()
        .iter()
        .all(|r| r.activation_allowed_during(g, p, src, a, during))
}

pub fn attack_declaration_ok(g: &Game, decl: &[(ObjectId, Entity)]) -> bool {
    registry().iter().all(|r| r.attack_declaration_ok(g, decl))
}

pub fn block_declaration_ok(
    g: &Game,
    options: &[(ObjectId, Vec<ObjectId>)],
    decl: &[(ObjectId, ObjectId)],
) -> bool {
    registry()
        .iter()
        .all(|r| r.block_declaration_ok(g, options, decl))
}

pub fn pay_attack_costs(g: &mut Game, ap: PlayerId, declared: &[(ObjectId, Entity)]) {
    for r in registry() {
        r.pay_attack_costs(g, ap, declared);
    }
}

pub fn pay_block_costs(g: &mut Game, blocks: &[(ObjectId, ObjectId)]) {
    for r in registry() {
        r.pay_block_costs(g, blocks);
    }
}

pub fn before_combat_damage(g: &mut Game, assignments: &mut Vec<(ObjectId, Entity, u32)>) {
    for r in registry() {
        r.before_combat_damage(g, assignments);
    }
}

pub fn also_blocked(g: &Game, attacker: ObjectId) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    for r in registry() {
        for x in r.also_blocked(g, attacker) {
            if x != attacker && !out.contains(&x) {
                out.push(x);
            }
        }
    }
    out
}

/// See [`KeywordRules::attack_requirements`].
pub fn attack_requirements(g: &Game) -> Vec<crate::combat::AttackRequirement> {
    registry()
        .iter()
        .flat_map(|r| r.attack_requirements(g))
        .collect()
}

/// The player who assigns the combat damage of the attacking creature `id` rather than its
/// controller: a rule's player ([`crate::ability::GameRule::AssignsCombatDamageOf`]), or
/// an implementation's (banding, CR 702.22j).
pub fn combat_damage_assigner(g: &Game, id: ObjectId) -> Option<PlayerId> {
    crate::game_rules::combat_damage_assigner(g, id).or_else(|| {
        registry()
            .iter()
            .find_map(|r| r.combat_damage_assigner(g, id))
    })
}

pub fn assigns_as_though_unblocked(g: &mut Game, id: ObjectId) -> bool {
    registry()
        .iter()
        .any(|r| r.assigns_as_though_unblocked(g, id))
}

pub fn after_damage(g: &mut Game, source: ObjectId, target: Entity, amount: u32, combat: bool) {
    for r in registry() {
        r.after_damage(g, source, target, amount, combat);
    }
}

pub fn damage_prevention(g: &Game, source: ObjectId, target: Entity) -> Vec<KeywordShield> {
    registry()
        .iter()
        .flat_map(|r| r.damage_prevention(g, source, target))
        .collect()
}

/// See [`KeywordRules::target_forbidden`].
pub fn target_forbidden(g: &Game, spec: &TargetSpec, e: Entity, source: Option<ObjectId>) -> bool {
    registry()
        .iter()
        .any(|r| r.target_forbidden(g, spec, e, source))
}

/// See [`KeywordRules::keeps_damage_in_cleanup`].
pub fn keeps_damage_in_cleanup(g: &Game, id: ObjectId) -> bool {
    registry().iter().any(|r| r.keeps_damage_in_cleanup(g, id))
}

pub fn day_night_changed(g: &mut Game) {
    for r in registry() {
        r.day_night_changed(g);
    }
}

pub fn after_draw(g: &mut Game, p: PlayerId, card: ObjectId, nth: u32) {
    for r in registry() {
        if !g.is_live(card) {
            return;
        }
        r.after_draw(g, p, card, nth);
    }
}

pub fn is_mutating(g: &Game, spell: ObjectId) -> bool {
    registry().iter().any(|r| r.is_mutating(g, spell))
}

pub fn resolve_mutate(g: &mut Game, spell: ObjectId) {
    for r in registry() {
        if r.resolve_mutate(g, spell) {
            return;
        }
    }
}

pub fn unbestow(g: &mut Game, spell: ObjectId) {
    for r in registry() {
        if r.unbestow(g, spell) {
            return;
        }
    }
}

/// See [`KeywordRules::before_permanent_enters`].
pub fn before_permanent_enters(g: &mut Game, spell: ObjectId) {
    for r in registry() {
        r.before_permanent_enters(g, spell);
    }
}

/// See [`KeywordRules::permanent_spell_etb`].
pub fn permanent_spell_etb(g: &mut Game, spell: ObjectId, etb: &mut crate::replacement::EtbInfo) {
    for r in registry() {
        r.permanent_spell_etb(g, spell, etb);
    }
}

/// See [`KeywordRules::on_event`].
pub fn on_event(g: &mut Game, ev: &Event) {
    for r in registry() {
        r.on_event(g, ev);
    }
}

/// See [`KeywordRules::pay_life_instead`].
pub fn pay_life_instead(g: &mut Game, p: PlayerId, n: u32) -> bool {
    registry().iter().any(|r| r.pay_life_instead(g, p, n))
}

/// See [`KeywordRules::replaces_paying_life`].
pub fn replaces_paying_life(g: &Game, p: PlayerId, n: u32) -> bool {
    registry().iter().any(|r| r.replaces_paying_life(g, p, n))
}

/// Whether a keyword keeps an unattached or illegally attached Aura from being put into
/// its owner's graveyard (see [`KeywordRules::keeps_unattached_aura`]).
pub fn keeps_unattached_aura(g: &Game, aura: ObjectId) -> bool {
    registry().iter().any(|r| r.keeps_unattached_aura(g, aura))
}

/// See [`KeywordRules::became_attached`].
pub fn became_attached(g: &mut Game, obj: ObjectId) {
    for r in registry() {
        r.became_attached(g, obj);
    }
}

/// See [`KeywordRules::became_unattached`].
pub fn became_unattached(g: &mut Game, obj: ObjectId) {
    for r in registry() {
        r.became_unattached(g, obj);
    }
}

/// See [`KeywordRules::extra_loyalty_activations`].
pub fn extra_loyalty_activations(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
) -> Vec<crate::activation_costs::ExtraLoyaltyActivations> {
    registry()
        .iter()
        .flat_map(|k| k.extra_loyalty_activations(g, p, src))
        .collect()
}

/// See [`KeywordRules::added_mana_restriction`].
pub fn added_mana_restriction(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
) -> Option<crate::mana::ManaRestriction> {
    registry()
        .iter()
        .find_map(|k| k.added_mana_restriction(g, p, src))
        .or_else(|| crate::cast_rules::added_mana_restriction(g, p, src))
}

/// See [`KeywordRules::untap_step`].
pub fn untap_step(g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {
    for k in registry() {
        k.untap_step(g, active, to_untap);
    }
}

pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    registry()
        .iter()
        .find_map(|r| r.custom_condition(g, name, ctx))
}

pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
    registry().iter().any(|r| r.custom_effect(g, name, ctx))
}

/// See [`KeywordRules::custom_effect_possible`].
pub fn custom_effect_possible(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    registry()
        .iter()
        .find_map(|r| r.custom_effect_possible(g, name, ctx))
}

pub fn custom_trigger(
    g: &Game,
    name: &str,
    src: ObjectId,
    ctl: PlayerId,
    ev: &Event,
) -> Option<Vec<EventInfo>> {
    registry()
        .iter()
        .find_map(|r| r.custom_trigger(g, name, src, ctl, ev))
}

/// Whether a keyword-defined custom trigger looks back in time for the event (see
/// [`KeywordRules::custom_trigger_looks_back`]).
pub fn custom_trigger_looks_back(name: &str, ev: &Event) -> bool {
    registry()
        .iter()
        .find_map(|r| r.custom_trigger_looks_back(name, ev))
        .unwrap_or(false)
}

/// A keyword ability's cost that `p` pays as an additional cost (buyback, CR 702.27a) or
/// outside casting a spell (a morph cost to turn a permanent face up, CR 702.37e), after
/// the effects that modify that keyword's costs ("Buyback costs cost {2} less", "All morph
/// costs cost {2} more"): the increases are added to the keyword's cost, then the
/// reductions are taken off its generic mana, never below zero (CR 118.7a). Such an effect
/// changes that cost, one component of the spell's total cost, and no other part of the
/// total (Memory Crystal's rulings): a reduction larger than the keyword cost's generic
/// mana is lost rather than taken off a cost increase (Thalia) or the mana cost the total
/// also includes (interpretation `keyword-cost-reduction-on-an-additional-cost-within-it`).
/// An alternative cost is [`set_alternative_keyword_cost`]'s.
pub fn modified_keyword_cost(g: &Game, p: PlayerId, kind: KeywordKind, cost: &Cost) -> Cost {
    let (increase, reduction) = keyword_cost_changes(g, p, kind);
    let mut cost = with_generic_increase(cost, increase);
    if let (Some(m), true) = (cost.mana.as_mut(), reduction > 0) {
        crate::hybrid_halves::reduce_generic(m, reduction);
    }
    cost
}

/// Makes `cost`, the alternative cost of keyword `kind` (flashback, dash, blitz, ...: "You
/// may cast this card by paying [cost] rather than its mana cost"), the cost `opt` casts
/// the spell for, with the effects that modify that keyword's costs ("Flashback costs you
/// pay cost {2} less", "Flashback costs your opponents pay cost {2} more"). The additional
/// costs and cost increases that apply to the spell are applied to that alternative cost
/// (CR 118.9d), so a reduction of it comes off the total cost after all of them, with the
/// other reductions (CR 601.2f), never below zero and only its generic mana (CR 118.7a):
/// Catalyst Stone with Thalia makes Deep Analysis's flashback {1}{U} + {1} - {2} = {U}
/// (interpretations `keyword-cost-reduction-on-an-alternative-cost-after-increases` and,
/// for the additional costs, `alternative-keyword-cost-reduction-reduces-additional-costs`).
/// The increases are added to the cost here; the reduction is `opt.alt_cost_reduction`,
/// which the total cost takes off (`Game::total_cost_reduced`), an X in the cost included.
pub fn set_alternative_keyword_cost(
    g: &Game,
    p: PlayerId,
    kind: KeywordKind,
    cost: &Cost,
    opt: &mut CastOption,
) {
    let (increase, reduction) = keyword_cost_changes(g, p, kind);
    opt.alt_cost = Some(with_generic_increase(cost, increase));
    opt.alt_cost_reduction = reduction;
}

/// `cost` with `n` more generic mana.
fn with_generic_increase(cost: &Cost, n: u32) -> Cost {
    let mut cost = cost.clone();
    if n > 0 {
        cost.mana
            .get_or_insert_with(crate::mana::ManaCost::default)
            .add(&crate::mana::ManaCost::generic(n));
    }
    cost
}

/// The generic mana the functioning effects that modify `kind`'s costs add to, and take
/// off, a cost `p` pays for that keyword: (increase, reduction).
fn keyword_cost_changes(g: &Game, p: PlayerId, kind: KeywordKind) -> (u32, u32) {
    let (mut more, mut less) = (0u32, 0u32);
    for (s, ctl, cm) in &g.statics.cost_modifiers {
        if !matches!(cm.applies_to, CostTarget::Keyword(k) if k == kind) {
            continue;
        }
        let ctx = Ctx::new(Some(*s), *ctl);
        if !g.player_rel_matches(cm.who, p, &ctx) {
            continue;
        }
        match &cm.change {
            CostChange::ReduceGeneric(v) => less += g.eval_value(v, &ctx).max(0) as u32,
            CostChange::IncreaseGeneric(v) => more += g.eval_value(v, &ctx).max(0) as u32,
            _ => {}
        }
    }
    (more, less)
}

pub fn custom_value(g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<i64> {
    registry().iter().find_map(|r| r.custom_value(g, name, ctx))
}

/// See [`KeywordRules::custom_modification`].
pub fn custom_modification(
    g: &Game,
    name: &str,
    chars: &mut Characteristics,
    ctx: &Ctx,
    target: ObjectId,
) {
    for r in registry() {
        if r.custom_modification(g, name, chars, ctx, target) {
            return;
        }
    }
}

pub fn custom_filter(g: &Game, name: &str, id: ObjectId, ctx: &crate::eval::Ctx) -> Option<bool> {
    registry()
        .iter()
        .find_map(|r| r.custom_filter(g, name, id, ctx))
}

/// Keyword instances of `chars` with distinct kinds: several instances of a payment
/// keyword are redundant (e.g. CR 702.51d).
fn distinct_kinds(chars: &Characteristics) -> Vec<Keyword> {
    let mut out: Vec<Keyword> = Vec::new();
    for kw in chars.keywords() {
        if !out.iter().any(|k| k.kind == kw.kind) {
            out.push(kw.clone());
        }
    }
    out
}

/// [`distinct_kinds`] of a spell cast with `opt`: of several instances of the keyword whose
/// cost it's cast for, the one with that cost. The abilities an instance stands for are
/// linked: "this spell's emerge cost" and "the sacrificed creature" are its own (CR 607.1,
/// 607.5; Herigast, Erupting Nullkite gives a creature spell another emerge ability).
fn distinct_kinds_cast_with(chars: &Characteristics, opt: &CastOption) -> Vec<Keyword> {
    let mut out = distinct_kinds(chars);
    if let (CastMethod::Keyword(kind), Some(cast_for)) = (&opt.method, &opt.alt_cost) {
        let its_cost = |c: &Cost| c.mana == cast_for.mana;
        let used = chars
            .keywords()
            .find(|k| k.kind == *kind && k.cost.as_ref().is_some_and(its_cost));
        let first = out.iter_mut().find(|k| k.kind == *kind);
        if let (Some(used), Some(first)) = (used, first) {
            *first = used.clone();
        }
    }
    out
}

/// CR 601.2g: activates the mana abilities keywords of the spell need activated before they
/// pay part of its total cost (see [`KeywordRules::activate_mana_abilities_first`]).
pub fn activate_mana_abilities_first(g: &mut Game, p: PlayerId, spell: ObjectId, cost: &Cost) {
    with_waterbend_generic(&mut cost.clone(), |cost| {
        for kw in distinct_kinds(&g.obj(spell).chars) {
            for r in impls_for(kw.kind) {
                r.activate_mana_abilities_first(g, p, spell, cost);
            }
        }
    });
}

/// CR 601.2h: lets keywords of the spell pay part of its total cost other than with mana, as
/// `how` says ([`settle_payment`]). Returns the keywords the spell must still have when the total
/// cost is paid (see [`KeywordRules::pays_as_cost_is_paid`]).
pub fn pay_mana_otherwise(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    how: &PaidOtherwise,
    cost: &mut Cost,
) -> Result<Vec<KeywordKind>, Illegal> {
    let mut kws = distinct_kinds(&g.obj(spell).chars);
    kws.sort_by_key(|k| how.order.iter().position(|o| *o == k.kind));
    let mut relied_on = Vec::new();
    let untapped: Vec<ObjectId> = g.permanents().filter(|o| !o.tapped).map(|o| o.id).collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            let unpaid = format!("{cost:?}");
            // What one of them tapped (convoke), no mana ability takes to pay what the next one
            // leaves (improvise): it's tapped as the cost is paid, after those are activated (CR
            // 601.2g-h).
            let tapped: Vec<ObjectId> = untapped
                .iter()
                .copied()
                .filter(|o| g.is_in_zone(*o, Zone::Battlefield) && g.obj(*o).tapped)
                .collect();
            let before = std::mem::replace(&mut g.special.pay_after, how.after(kw.kind));
            let paid = g.with_paid_otherwise(&tapped, |g| {
                with_waterbend_generic(cost, |cost| r.pay_mana_otherwise(g, p, spell, kw, cost))
            });
            g.special.pay_after = before;
            paid?;
            let changed = unpaid != format!("{cost:?}");
            if changed && r.pays_as_cost_is_paid() && !relied_on.contains(&kw.kind) {
                relied_on.push(kw.kind);
            }
            if changed && crate::structure::enabled() {
                let c = &g.obj(spell).chars;
                let want = format!("{kw:?}");
                if let Some(a) = c
                    .abilities
                    .iter()
                    .find(|a| a.keyword().is_some_and(|k| format!("{k:?}") == want))
                {
                    crate::structure::record(a, &c.name, "keyword");
                }
            }
        }
    }
    Ok(relied_on)
}

/// A card seen as the spell its caster would put on the stack.
struct AsSpell<'c> {
    id: ObjectId,
    chars: &'c Characteristics,
    caster: PlayerId,
}

impl crate::eval::View for AsSpell<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.id {
            self.chars
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        if id == self.id {
            self.caster
        } else {
            g.obj(id).controller
        }
    }
    fn controller_override(&self, id: ObjectId) -> Option<PlayerId> {
        (id == self.id).then_some(self.caster)
    }
}

/// The characteristics `card` would have as a spell `p` casts, including the keywords
/// that static abilities give such spells ("Artifact spells you cast have convoke"), for
/// checking whether it could be cast (CR 601.3e). As it's cast, the spell on the stack
/// gets them from the layer system.
pub fn with_granted_spell_keywords(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
) -> Characteristics {
    let mut out = chars.clone();
    let sources: Vec<ObjectId> = g
        .permanents()
        .map(|o| o.id)
        .chain(g.command.iter().copied())
        .collect();
    for src in sources {
        let o = g.obj(src);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::Continuous { affected, mods } = &s.effect else {
                continue;
            };
            if !g.ability_functions(o, s.zone, s.is_cda) {
                continue;
            }
            let ctx = crate::eval::Ctx::new(Some(src), o.controller);
            if s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx)) {
                continue;
            }
            let granted: Vec<Keyword> = mods
                .iter()
                .filter_map(|m| match m {
                    Modification::AddKeyword(k) => Some(k.clone()),
                    Modification::AddKeywordOwnCost(k, reduce) => {
                        Some(crate::layers::own_cost_keyword(k, *reduce, chars))
                    }
                    _ => None,
                })
                .collect();
            // Judged as the spell it would be: with these characteristics, controlled by
            // its caster.
            let view = AsSpell {
                id: card,
                chars,
                caster: p,
            };
            if granted.is_empty()
                || !g.matches_view(
                    &view,
                    card,
                    &crate::casting::as_spell_filter(affected),
                    &ctx,
                )
            {
                continue;
            }
            for k in granted {
                out.abilities.push(AbilityDef::new(
                    AbilityKind::Keyword(k.clone()),
                    k.kind.name(),
                ));
            }
        }
    }
    // "The next [quality] spell you cast this turn has [keyword]" (CR 611.2f).
    let view = AsSpell {
        id: card,
        chars,
        caster: p,
    };
    for e in &g.next_spell_effects {
        let expired = matches!(e.expires, Duration::EndOfTurn | Duration::ThisTurn)
            && e.created_turn != g.turn.number;
        let ctx = crate::eval::Ctx::new(e.source, e.player);
        if e.player != p
            || expired
            || !g.matches_view(
                &view,
                card,
                &crate::casting::as_spell_filter(&e.filter),
                &ctx,
            )
        {
            continue;
        }
        for m in &e.mods {
            if let Modification::AddKeyword(k) = m {
                out.abilities.push(AbilityDef::new(
                    AbilityKind::Keyword(k.clone()),
                    k.kind.name(),
                ));
            }
        }
    }
    out
}

/// `chars` with the keywords a permission's rider gives the spell cast with it ("That
/// spell has undaunted.", "If you cast a creature spell this way, it has affinity for
/// artifacts."): the spell has them as its total cost is determined (CR 601.2f), so
/// whether it could be cast counts them, as [`with_granted_spell_keywords`] does for
/// static abilities.
pub fn with_permission_rider_keywords(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    perm: Option<&crate::permissions::CastPermission>,
) -> Characteristics {
    let mut out = chars.clone();
    let Some(e) = perm.and_then(|c| c.terms.on_cast.as_deref()) else {
        return out;
    };
    let ctx = crate::eval::Ctx::new(perm.and_then(|c| c.source), p);
    let view = AsSpell {
        id: card,
        chars,
        caster: p,
    };
    let mut todo = vec![e];
    while let Some(e) = todo.pop() {
        match e {
            Effect::Seq(v) => todo.extend(v.iter()),
            Effect::If {
                cond: Condition::SelMatches(Sel::Var(v), f),
                then,
                ..
            } if *v == vars::IT => {
                if g.matches_view(&view, card, &crate::casting::as_spell_filter(f), &ctx) {
                    todo.push(then);
                }
            }
            Effect::Modify {
                what: Sel::Var(v),
                mods,
                ..
            } if *v == vars::IT => {
                for m in mods {
                    if let Modification::AddKeyword(k) = m {
                        out.abilities.push(AbilityDef::new(
                            AbilityKind::Keyword(k.clone()),
                            k.kind.name(),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// What of `cost` the keywords of `chars` could pay other than with mana.
pub fn payable_otherwise(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &mut Cost,
) {
    let mut ways = generic_halves(chars, cost);
    if ways.len() > 1 {
        let payable = |c: &Cost| {
            let mut c = c.clone();
            payable_with_these_halves(g, p, card, chars, method, &mut c);
            g.can_pay_cost_optimistic(p, &c, Some(card), chars)
        };
        let i = ways.iter().position(payable).unwrap_or(0);
        *cost = ways.swap_remove(i);
    }
    payable_with_these_halves(g, p, card, chars, method, cost);
}

/// What the keywords of `chars` could leave of `cost` to pay with mana, for each way of paying its
/// monocolored hybrid symbols and each choice of the mana that creatures convoke
/// ([`payable_otherwise`] takes one that could be payable).
pub(crate) fn rests_otherwise(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
) -> Vec<Cost> {
    let mut kws = distinct_kinds(chars);
    let convokes = kws.iter().any(|k| k.kind == KeywordKind::Convoke);
    kws.retain(|k| k.kind != KeywordKind::Convoke);
    // (A creature tapped for the generic mana of a waterbend cost needn't convoke it.)
    let left = |mut c: Cost| {
        with_waterbend_generic(&mut c, |c| {
            for kw in &kws {
                for r in impls_for(kw.kind) {
                    r.payable_otherwise(g, p, card, chars, kw, method, c);
                }
            }
        });
        let rests = match c.mana.as_ref().filter(|_| convokes) {
            Some(m) => convoke::may_leave(g, p, m),
            None => return vec![c],
        };
        let rests = rests.into_iter().map(|(m, _)| Cost {
            mana: Some(m),
            parts: c.parts.clone(),
        });
        rests.collect()
    };
    let ways = generic_halves(chars, cost).into_iter();
    ways.flat_map(left).collect()
}

/// The most of the ways for the keywords after the one choosing to pay that are looked at
/// ([`left_by_those_after`]).
const MAX_LEFT: usize = 24;

/// What may be left of `cost`, of `spell`, to pay with mana, and what's taken to pay the rest, for
/// the default choice of the keyword that pays now: all of it and nothing, or what those that pay
/// after it may leave if it counts on them ([`PaidOtherwise::together`]), those that pay the most
/// first. (Not always the most they can: Cryptex may need a card that delve could exile.) But for
/// the first, only what there could be enough mana for.
pub(crate) fn left_by_those_after(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
) -> Vec<(Cost, Vec<CostNeed>)> {
    let after = &g.special.pay_after;
    let Some(m) = cost.mana.as_ref().filter(|_| !after.is_empty()) else {
        return vec![(cost.clone(), Vec::new())];
    };
    let of = after.iter().flat_map(|k| impls_for(*k));
    let takes = of.filter_map(|r| r.could_take(g, p, spell, cost));
    let takes: Vec<CostNeed> = takes.collect();
    let generic = m.generic_amount() as usize;
    let mut numbers: Vec<Vec<usize>> = vec![Vec::new()];
    for t in &takes {
        let with_one_more = |v: Vec<usize>| {
            let left = generic - v.iter().sum::<usize>();
            let each = 0..=left.min(t.count);
            each.map(move |n| [&v[..], &[n]].concat())
        };
        numbers = numbers.into_iter().flat_map(with_one_more).collect();
    }
    numbers.sort_by_key(|v| std::cmp::Reverse(v.iter().sum::<usize>()));
    let convokes = after.contains(&KeywordKind::Convoke);
    let left = |v: Vec<usize>| {
        let mut rest = m.clone();
        rest.reduce_generic(v.iter().sum::<usize>() as u32);
        let taken = takes.iter().zip(&v).filter(|(_, n)| **n > 0);
        let taken = taken.map(|(t, n)| CostNeed {
            count: *n,
            ..t.clone()
        });
        let taken: Vec<CostNeed> = taken.collect();
        let ways = match convokes {
            true => convoke::may_leave(g, p, &rest),
            false => vec![(rest, Vec::new())],
        };
        ways.into_iter().map(move |(m, creatures)| {
            let tapped = CostNeed {
                count: creatures.len(),
                pool: creatures,
                taps: true,
            };
            let rest = Cost {
                mana: Some(m),
                parts: cost.parts.clone(),
            };
            let tapped = Some(tapped).filter(|t| t.count > 0);
            (rest, taken.iter().cloned().chain(tapped).collect())
        })
    };
    let mut lefts = numbers.into_iter().flat_map(left);
    let first = lefts.next();
    let most = crate::mana_abilities::most_mana(g, p);
    let enough = |(rest, _): &(Cost, Vec<CostNeed>)| {
        let least = |m| crate::mana_abilities::least_mana(g, p, m);
        rest.mana
            .as_ref()
            .and_then(least)
            .is_some_and(|n| n <= most)
    };
    let others = lefts.filter(enough);
    first.into_iter().chain(others).take(MAX_LEFT).collect()
}

/// [`payable_otherwise`] with the monocolored hybrid symbols of `cost` left as they are.
fn payable_with_these_halves(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &mut Cost,
) {
    // (Convoke last: the others pay only generic mana, and which mana creatures are best tapped
    // for depends on how much of that they leave.)
    let mut kws = distinct_kinds(chars);
    kws.sort_by_key(|k| k.kind == KeywordKind::Convoke);
    with_waterbend_generic(cost, |cost| {
        for kw in &kws {
            for r in impls_for(kw.kind) {
                r.payable_otherwise(g, p, card, chars, kw, method, cost);
            }
        }
    });
}

/// The keywords by which something other than their controller's mana may pay generic mana
/// (convoke: with a creature of any color, where the other half of a {2/W} takes a white one).
const PAY_GENERIC_MANA: [KeywordKind; 4] = [
    KeywordKind::Assist,
    KeywordKind::Convoke,
    KeywordKind::Delve,
    KeywordKind::Improvise,
];

/// The ways of paying the monocolored hybrid symbols ({2/W}) still open in `cost`, the total
/// cost of a spell with the characteristics `chars`, that matter if one of its keywords may
/// pay their generic half (CR 107.4e, 702.51a, 702.66a, 702.126a, 702.132a): `cost` itself
/// first, then with the fewest of them paid with {2}.
fn generic_halves(chars: &Characteristics, cost: &Cost) -> Vec<Cost> {
    let open = |m: &&crate::mana::ManaCost| {
        let two = |s| matches!(s, &crate::mana::ManaSymbol::TwoHybrid(_));
        m.symbols.iter().any(two) && PAY_GENERIC_MANA.iter().any(|k| chars.has_keyword(*k))
    };
    let Some(m) = cost.mana.as_ref().filter(open) else {
        return vec![cost.clone()];
    };
    let ways = crate::hybrid_halves::with_generic_halves(m).into_iter();
    ways.map(|m| Cost {
        mana: Some(m),
        parts: cost.parts.clone(),
    })
    .collect()
}

/// The orders in which the keywords of a spell with the characteristics `chars` may pay part of
/// its total cost ([`PAY_GENERIC_MANA`]; CR 601.2h, "in any order"): its own first.
fn orders(chars: &Characteristics) -> Vec<Vec<KeywordKind>> {
    fn of(kinds: &[KeywordKind]) -> Vec<Vec<KeywordKind>> {
        if kinds.is_empty() {
            return vec![vec![]];
        }
        let first = |i: usize| {
            let others = [&kinds[..i], &kinds[i + 1..]].concat();
            let then = of(&others).into_iter();
            then.map(move |v| [vec![kinds[i]], v].concat())
        };
        (0..kinds.len()).flat_map(first).collect()
    }
    let kinds = distinct_kinds(chars).into_iter().map(|k| k.kind);
    of(&kinds
        .filter(|k| PAY_GENERIC_MANA.contains(k))
        .collect::<Vec<_>>())
}

/// How the keywords of a spell pay for part of its total cost by default ([`settle_payment`]).
#[derive(Clone, Debug, Default)]
pub struct PaidOtherwise {
    /// The order in which they pay.
    order: Vec<KeywordKind>,
    /// Whether each counts on those after it to pay all that they could. Otherwise each pays as if
    /// there were no other.
    together: bool,
}

impl PaidOtherwise {
    /// The keywords the one of the kind `k` counts on to pay after it. (Not assist: that's up to an
    /// opponent, CR 702.132a.)
    fn after(&self, k: KeywordKind) -> Vec<KeywordKind> {
        let own = self.order.iter().position(|o| *o == k);
        let Some(own) = own.filter(|_| self.together) else {
            return Vec::new();
        };
        let after = self.order[own + 1..].iter().copied();
        after.filter(|k| *k != KeywordKind::Assist).collect()
    }
}

/// How the keywords of `spell` pay for part of its total cost `cost` by default is settled before
/// they do (CR 601.2h), such that the cost can be paid:
/// - the monocolored hybrid symbols that its controller left to the automatic payment ("either
///   way", CR 601.2b, 118.13a), if one of the keywords may pay the generic half: as few as
///   possible are paid with {2};
/// - the order in which the keywords pay, which is returned: the spell's own, or if that doesn't
///   do, one that does. Each pays as if there were no other: improvise taps an artifact whose
///   mana is needed for what's left once delve has paid. If no order does, each counts on those
///   after it: delve exiles only the cards that improvise can't pay for.
///
/// If that doesn't do, it's settled for as much help as another player could give a spell with
/// assist, and that player pays first.
///
/// `payable` is asked about what's left once the keywords (it's told which) have paid by default,
/// in the game as it is then: strictly, as the casting pays, or roughly if that finds nothing.
pub fn settle_payment(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &mut Cost,
    payable: impl Fn(&Game, &Cost, &[KeywordKind], bool) -> bool,
) -> PaidOtherwise {
    let chars = &g.obj(spell).chars;
    let mut ways = generic_halves(chars, cost);
    let mut orders = orders(chars);
    if ways.len() * orders.len() < 2 {
        return PaidOtherwise {
            order: orders.swap_remove(0),
            together: false,
        };
    }
    let own = settled(g, p, spell, &orders, &ways, &payable);
    let settled = match own {
        Some((how, w, true)) => Some((how, w)),
        _ => {
            let helped = settled_with_help(g, p, spell, &orders, &ways, &payable);
            let better = helped.filter(|(_, _, strictly)| *strictly || own.is_none());
            better.or(own).map(|(how, w, _)| (how, w))
        }
    };
    // (Or what other choices could pay.)
    let perhaps = || {
        let method = cast_method(g, spell);
        let way = ways.iter().position(|c| {
            let mut rest = c.clone();
            payable_with_these_halves(g, p, spell, chars, &method, &mut rest);
            payable(g, &rest, &[], false)
        });
        way.map(|w| (PaidOtherwise::default(), w))
    };
    let (mut how, w) = settled.or_else(perhaps).unwrap_or_default();
    if how.order.is_empty() {
        how.order = orders.swap_remove(0);
    }
    *cost = ways.swap_remove(w);
    how
}

/// How many permanents of `p`'s convoke and improvise could tap for `spell`.
pub(crate) fn could_be_tapped_for(g: &Game, p: PlayerId, spell: ObjectId) -> usize {
    let has = |k| g.obj(spell).chars.has_keyword(k);
    let (convoke, improvise) = (has(KeywordKind::Convoke), has(KeywordKind::Improvise));
    g.permanents()
        .filter(|o| o.controller == p && !o.tapped)
        .filter(|o| {
            convoke && o.is_creature() || improvise && o.chars.is(crate::types::CardType::Artifact)
        })
        .count()
}

/// The first of `orders` in which the keywords of `spell` can pay for part of its total cost, and of
/// the `ways` its cost can be paid, by default such that the rest is payable: strictly (then it's
/// `true`), each paying as if there were no other, or else counting on the others, or else roughly.
fn settled(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    orders: &[Vec<KeywordKind>],
    ways: &[Cost],
    payable: impl Fn(&Game, &Cost, &[KeywordKind], bool) -> bool,
) -> Option<(PaidOtherwise, usize, bool)> {
    // (Not by [`payable_otherwise`], which counts a creature that makes mana for both.)
    let once_paid = |c: &Cost, how: &PaidOtherwise| {
        let mut then = crate::mana_abilities::looking_ahead(g);
        let mut rest = c.clone();
        activate_mana_abilities_first(&mut then, p, spell, &rest);
        let untapped = then.permanents().filter(|o| !o.tapped).map(|o| o.id);
        let untapped: Vec<ObjectId> = untapped.collect();
        let by = pay_mana_otherwise(&mut then, p, spell, how, &mut rest).ok()?;
        let tapped = |o: &ObjectId| then.is_in_zone(*o, Zone::Battlefield) && then.obj(*o).tapped;
        then.paid_otherwise = untapped.into_iter().filter(tapped).collect();
        Some((then, rest, by))
    };
    let mut roughly = None;
    for together in [false, true] {
        for order in orders {
            let order = order.clone();
            let how = PaidOtherwise { order, together };
            if together && how.order.iter().all(|k| how.after(*k).is_empty()) {
                continue;
            }
            for (w, way) in ways.iter().enumerate() {
                let paid = crate::costs_export::untracked(|| once_paid(way, &how));
                let Some((then, rest, by)) = paid else {
                    continue;
                };
                if payable(&then, &rest, &by, true) {
                    return Some((how, w, true));
                }
                if roughly.is_none() && payable(&then, &rest, &by, false) {
                    roughly = Some((how.clone(), w, false));
                }
            }
        }
    }
    roughly
}

/// [`settled`] with as much help as another player could give `spell` with assist. (By default no
/// opponent helps, but what the one who's asked pays is known before the rest is paid, CR
/// 702.132a.)
fn settled_with_help(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    orders: &[Vec<KeywordKind>],
    ways: &[Cost],
    payable: impl Fn(&Game, &Cost, &[KeywordKind], bool) -> bool,
) -> Option<(PaidOtherwise, usize, bool)> {
    let assist_first = |o: &Vec<KeywordKind>| {
        let others = o.strip_prefix(&[KeywordKind::Assist])?;
        Some(others.to_vec())
    };
    let orders: Vec<Vec<KeywordKind>> = orders.iter().filter_map(assist_first).collect();
    let help = match orders.is_empty() {
        true => 0,
        false => assist::most_help(g, p),
    };
    if help == 0 {
        return None;
    }
    let mut rests = ways.to_vec();
    for m in rests.iter_mut().filter_map(|c| c.mana.as_mut()) {
        m.reduce_generic(help);
    }
    let (mut how, w, strictly) = settled(g, p, spell, &orders, &rests, payable)?;
    how.order.insert(0, KeywordKind::Assist);
    Some((how, w, strictly))
}

/// How the spell on the stack was cast.
pub(crate) fn cast_method(g: &Game, spell: ObjectId) -> CastMethod {
    let si = g.obj(spell).stack.as_deref();
    si.map(|s| s.cast.method.clone()).unwrap_or_default()
}

/// How the mana of `spell`'s total cost `cost` may be paid, as the casting pays it
/// (restricted mana only if it may be spent on the spell), if what gives the spell the
/// keyword `by` is kept, as it must be when `by` pays part of the cost. For the default
/// choices of convoke, improvise and delve; what the permission the spell is cast with
/// allows ("you may spend mana as though ...") isn't looked for.
pub(crate) fn spend_context(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    by: KeywordKind,
) -> SpendContext {
    let rules = payment_rules::spell_rules_for(chars, method);
    let mut ctx = Ctx::new(Some(spell), p);
    ctx.cost_of = Some(CostOf::Spell);
    let mut cost_needs = crate::next_spell::cast_grant_needs(g, p, spell, chars, &[by]);
    let needs = crate::cost_needs::cost_needs(g, p, &cost.parts, Some(spell), &ctx);
    cost_needs.extend(needs);
    SpendContext {
        is_spell: true,
        card_types: chars.card_types,
        subtypes: chars.subtypes.to_vec(),
        all_creature_types: changeling::every_creature_type(chars),
        // An {X} in an alternative cost isn't looked for.
        has_x: matches!(method, CastMethod::Normal | CastMethod::Half(_))
            && chars.mana_cost.as_ref().is_some_and(|c| c.has_x()),
        source: Some(spell),
        any_color_by: g.any_color_by(p, spell, false),
        cost_of: ctx.cost_of,
        no_mana: payment_rules::no_mana(&rules),
        only_from: payment_rules::only_from(&rules),
        cost_needs,
        casting: Some(spell).filter(|s| g.obj(*s).zone != Zone::Stack),
        totals_needed: crate::cost_needs::totals_needed(g, p, &cost.parts, Some(spell), &ctx),
        life_needed: crate::cost_needs::life_needed(g, p, &cost.parts, &ctx),
        ..Default::default()
    }
}

/// The payment of `need`, what's left to pay with mana of the total cost `cost` of `spell`, judged
/// as the casting pays it (`spend`: [`spend_context`] for the keyword `by`), and what it's planned
/// with. It leaves `taken`, what the spell's keywords take (the cards delve exiles), and what the
/// other parts of the cost do (CR 118.3, 601.2h), the cards they take from the graveyard included:
/// Cryptex doesn't exile the only one for "As an additional cost to cast this spell, collect
/// evidence 3."
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_leaving(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    need: &crate::mana::ManaCost,
    spend: &SpendContext,
    by: KeywordKind,
    taken: Vec<CostNeed>,
) -> Option<(crate::mana_abilities::Plan, SpendContext)> {
    let parts: Vec<&CostPart> = cost.parts.iter().collect();
    let shares_graveyard = parts.iter().any(|c| crate::cost_order::judged_together(c));
    let chars = &g.obj(spell).chars;
    let mut spend = spend.clone();
    if shares_graveyard {
        // (What the parts take is for `cost_order` to add.)
        spend.cost_needs = crate::next_spell::cast_grant_needs(g, p, spell, chars, &[by]);
    }
    spend.cost_needs.extend(taken);
    let its = Some(spell);
    if shares_graveyard {
        let mut ctx = Ctx::new(its, p);
        ctx.cost_of = Some(CostOf::Spell);
        spend = crate::cost_order::spend_with_fed_cards(
            g, p, need, &parts, its, chars, &spend, its, &ctx,
        )?;
    }
    let plan = crate::mana_abilities::plan_payment_by(g, p, need, &spend, its)?;
    Some((plan, spend))
}
