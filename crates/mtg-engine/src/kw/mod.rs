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
use crate::decision::{Action, SpecialAction};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;
use std::sync::OnceLock;

/// Rules behavior for one keyword ability. All methods have no-op defaults.
#[allow(unused_variables)]
pub trait KeywordRules: Sync + Send {
    /// The keyword(s) this implementation handles.
    fn kinds(&self) -> &'static [KeywordKind];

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
    /// as a prototyped spell (CR 718.3). Without an alternative cost of their own.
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
    /// Whether player `p` draws cards from the bottom of their library rather than the
    /// top ("You draw cards from the bottom of your library rather than the top"): each
    /// draw takes the bottom card, and is still a draw (CR 121.1, 121.2). Called for
    /// every registered implementation.
    fn draws_from_bottom(&self, g: &Game, p: PlayerId) -> bool {
        false
    }
    /// The number of loyalty counters damage dealt to the planeswalker `pw` removes, if a
    /// rule this implementation defines replaces that result of the damage (CR 120.3c,
    /// 614.1): `n` is the number it would remove. The damage is still dealt with all its
    /// other results. Called for every registered implementation, each seeing the
    /// previous ones' result.
    ///
    /// A hook rather than a `replace()` event: the counter removal is a result of damage
    /// already dealt, so prevention, redirection and damage replacements have applied to
    /// the damage event first (CR 615, 616.1), and no other card replaces this result
    /// (Deification is the only one; several copies give the same result in any order,
    /// so the CR 616.1 order choice can't matter).
    fn loyalty_removed_by_damage(&self, g: &Game, pw: ObjectId, n: u32) -> Option<u32> {
        None
    }
    /// Called as player `p` rolls the dice `dice` (N-sided, not the planar die), after
    /// the modifiers have applied (CR 706.2) and before the results are used or the
    /// rolls trigger anything: a rule that changes the results it sees ("instead roll them
    /// and you may exchange one result with ...") changes `dice` here. `bonus` is the roll
    /// instruction's own modifier, already part of each die's result as it's used
    /// (`RolledDie::result() + bonus`). Called for every registered implementation.
    fn dice_rolled(
        &self,
        g: &mut Game,
        p: PlayerId,
        dice: &mut [crate::dice::RolledDie],
        bonus: i64,
        source: Option<ObjectId>,
    ) {
    }
    /// Choices made for the spell or ability `stack_obj` with its targets, before them
    /// (CR 601.2c, 602.2b), that the targets' legality depends on: e.g. a player chosen
    /// (not targeted) whose graveyard the targets must come from, kept in `ctx` and the
    /// stack object for "that player". Returns false if a required choice can't be made.
    /// Called for every registered implementation; one acts only on a `body` its own
    /// rule marks.
    fn choose_with_targets(
        &self,
        g: &mut Game,
        stack_obj: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
    ) -> bool {
        true
    }
    /// A permission to spend mana in another way to pay part of the total cost `cost` of
    /// `card` cast by `p` (CR 609.4b: how the cost is paid, not what it is), for the
    /// check whether it could be cast: changes `cost` as though the permission were
    /// used. `mana_cost` is the spell's mana cost when it's cast paying it (not an
    /// alternative cost). Called for every registered implementation.
    fn spend_permission(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        mana_cost: Option<&crate::mana::ManaCost>,
        cost: &mut Cost,
    ) {
    }
    /// As [`Self::spend_permission`], as `spell` is cast and its total cost is about to
    /// be paid (CR 601.2g-h): the player may choose to use the permission (a use-once
    /// permission is then used up). Called for every registered implementation.
    fn use_spend_permission(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        mana_cost: Option<&crate::mana::ManaCost>,
        cost: &mut Cost,
    ) {
    }
    /// Cards `searcher` found in a search that included `owner`'s library (in any of the
    /// zones searched), before the searching effect puts them anywhere: returns true if
    /// this implementation's rule dealt with them instead (e.g. "they exile each card they
    /// find"), so the effect doesn't move them.
    fn search_found(
        &self,
        g: &mut Game,
        searcher: PlayerId,
        owner: PlayerId,
        found: &[ObjectId],
    ) -> bool {
        false
    }
    /// Whether a rule this implementation defines prohibits `p` from playing the land
    /// card `card` (CR 305.2). Called for every registered implementation.
    fn land_play_prohibited(&self, g: &Game, p: PlayerId, card: ObjectId) -> bool {
        false
    }
    /// A replacement of countering (CR 701.6, 614.1a): the spell `spell` would be countered
    /// by `cause` (the spell or ability countering it and its controller). Returns true if
    /// this implementation's rule replaced the event (the spell was then not countered,
    /// and the countering effect continues). Called for every registered implementation
    /// until one replaces it.
    fn replace_counter(
        &self,
        g: &mut Game,
        spell: ObjectId,
        cause: crate::event_causes::Cause,
    ) -> bool {
        false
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
    /// A replacement of beginning a turn (CR 614.10): `p` would begin a turn. Returns true
    /// if this implementation's rule skips that turn instead. Called for every registered
    /// implementation until one skips it.
    fn replace_turn_begin(&self, g: &mut Game, p: PlayerId) -> bool {
        false
    }
    /// Whether a rule this implementation defines prohibits `p` from venturing into the
    /// dungeon now (CR 101.2, 701.49). Called for every registered implementation.
    fn venture_prohibited(&self, g: &Game, p: PlayerId) -> bool {
        false
    }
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
    /// e.g. the permanent to sacrifice for emerge (CR 702.119c), adding any costs they
    /// entail to `extra` (paid with the rest of the total cost, CR 601.2h). Called once
    /// per keyword kind the spell has, after its optional additional costs are announced.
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
    /// Choices announced as `spell` is proposed (CR 601.2b) that are recorded by name in
    /// its `CastInfo::paid` (`paid`), such as promising a gift to an opponent
    /// (CR 702.174a, 702.174k). Called once per keyword kind the spell has, after its
    /// optional additional costs are announced.
    fn announce_choices(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        kw: &Keyword,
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
    /// increase and reduction (CR 601.2f), e.g. a minimum total cost. Called for every
    /// registered implementation.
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
    /// last existed on the stack.
    fn after_spell_resolved(&self, g: &mut Game, spell: ObjectId, kw: &Keyword, new: ObjectId) {}
    /// Where a resolved instant/sorcery goes because of something other than its keywords
    /// (an effect that applies to that spell: "exile that spell instead of putting it into
    /// your graveyard as it resolves"). Called for every registered implementation, after
    /// the keywords' [`KeywordRules::resolved_destination`].
    fn global_resolved_destination(
        &self,
        g: &Game,
        spell: ObjectId,
    ) -> Option<(Zone, LibraryPosition)> {
        None
    }
    /// After any instant or sorcery spell resolved and was put where it goes (`new`).
    /// Called for every registered implementation.
    fn global_after_spell_resolved(&self, g: &mut Game, spell: ObjectId, new: ObjectId) {}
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
    /// Changes a keyword's rules make to the total cost of activating the ability `a` of
    /// `src` (CR 601.2f, 602.2b), after cost-modifying effects: e.g. a power-up ability's
    /// cost is reduced by its permanent's mana cost the turn it entered (CR 702.193a).
    fn activation_cost(&self, g: &Game, p: PlayerId, src: ObjectId, a: &Ability, cost: &mut Cost) {}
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
    fn combat_damage_amount(&self, g: &Game, creature: ObjectId) -> Option<u32> {
        None
    }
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
    /// A way the attacking creature `attacker` may assign its `power` combat damage other
    /// than the usual one (an exception to CR 510.1b–c), e.g. "divided as you choose among
    /// defending player and/or any number of creatures they control": the assignment, if
    /// this implementation's rule applies and its controller chose to use it. Not called
    /// for a blocked creature whose blockers are all gone (it assigns no damage).
    fn assign_combat_damage(
        &self,
        g: &mut Game,
        attacker: ObjectId,
        power: u32,
    ) -> Option<Vec<(ObjectId, Entity, u32)>> {
        None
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
    /// The number damage marked on `creature` is checked against to determine whether
    /// it's lethal damage (CR 704.5g, 702.19b, 120.4a), if not its toughness: e.g.
    /// "lethal damage ... is determined by their power rather than their toughness".
    fn lethal_damage_basis(&self, g: &Game, creature: ObjectId) -> Option<i32> {
        None
    }
    /// Whether `creature`, which has lethal damage marked on it, isn't destroyed by the
    /// state-based action for lethal damage (an exception to CR 704.5g).
    fn survives_lethal_damage(&self, g: &Game, creature: ObjectId) -> bool {
        false
    }
    /// Whether damage `source` deals to the player `p` is dealt as though the source had
    /// infect (CR 120.3b, 702.90b): it results in poison counters, not life loss.
    fn damage_as_though_infect(&self, g: &Game, source: ObjectId, p: PlayerId) -> bool {
        false
    }
    /// The colors `source` has as a source of damage, if a rule makes them differ from
    /// its colors (e.g. "black and/or red ... spells are colorless sources of damage").
    /// Used where effects look at the damage's source: prevention and replacement effects
    /// and protection (CR 702.16e), not triggered abilities.
    fn damage_source_colors(&self, g: &Game, source: ObjectId) -> Option<ColorSet> {
        None
    }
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
    /// Whether the step or phase `step` of `active`'s turn that's about to begin is
    /// skipped (CR 614.1b, 614.10) because of a rule this implementation defines (for a
    /// skipped combat phase, each of its steps).
    fn skips_step(&self, g: &Game, step: crate::turn::Step, active: PlayerId) -> bool {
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
    /// Replaces `p`'s paying `n` (> 0) life, which they can pay (CR 119.4), with something
    /// else ("If you would pay life ..., exile that many cards ... instead"); returns true
    /// if it did (the life counts as paid).
    fn pay_life_instead(&self, g: &mut Game, p: PlayerId, n: u32) -> bool {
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
    /// Whether the resolving ability `stack_obj` (whose body is `body`) resolves even
    /// though all its targets have become illegal (an exception to CR 608.2b: "this
    /// ability still resolves if its target becomes illegal"); its illegal targets are
    /// still left out as it resolves.
    fn resolves_despite_illegal_targets(&self, g: &Game, stack_obj: ObjectId, body: &Body) -> bool {
        false
    }
    /// Whether a rule this implementation defines keeps counters of `kind` from being
    /// removed from `target` ("Stun counters can't be removed from permanents your
    /// opponents control"): removing them removes nothing (CR 122.8 still lets a
    /// replacement such as a stun counter's apply).
    fn counters_cant_be_removed(&self, g: &Game, target: Entity, kind: &str) -> bool {
        false
    }
    /// Whether the planeswalker `pw` isn't put into its owner's graveyard by the
    /// state-based action for having 0 loyalty (an exception to CR 704.5i).
    fn keeps_zero_loyalty_planeswalker(&self, g: &Game, pw: ObjectId) -> bool {
        false
    }
    /// Whether the spell or ability `id` can't be countered by `cause` (the spell or
    /// ability countering it, if any), e.g. "can't be countered by blue or black spells".
    fn cant_be_countered_by(&self, g: &Game, id: ObjectId, cause: Option<ObjectId>) -> bool {
        false
    }
    /// How many additional copies `controller` makes when an effect would have them copy a
    /// spell one or more times ("instead copy it that many times plus an additional
    /// time").
    fn additional_spell_copies(&self, g: &Game, controller: PlayerId) -> u32 {
        0
    }
    /// Whether the commander tax `p` would pay for casting `card` (CR 903.8) is paid with
    /// life instead of mana ("pay 2 life that many times").
    fn commander_tax_paid_with_life(&self, g: &Game, p: PlayerId, card: ObjectId) -> bool {
        false
    }
    /// `searcher` is about to search their own library (before looking for the cards):
    /// e.g. "While you're searching your library, you may cast ~ from your library".
    fn searching_library(&self, g: &mut Game, searcher: PlayerId) {}
    /// The permanents `active` untaps during their untap step (CR 502.3), about to be
    /// untapped: a replacement effect may take some out and do something else instead.
    fn untap_step(&self, g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {}
    /// Whether the permanent `o` can't be attacked (an exception to CR 506.3c, 508.1b):
    /// it's no attack target.
    fn cant_be_attacked(&self, g: &Game, o: ObjectId) -> bool {
        false
    }
    /// Whether attacking doesn't cause the creature `attacker` to tap (CR 508.1f), as
    /// vigilance does (CR 702.20b).
    fn attacks_without_tapping(&self, g: &Game, attacker: ObjectId) -> bool {
        false
    }
    /// Whether `p` may activate the mana ability `a` of `src`, a permanent another player
    /// controls (CR 602.2, 605.3a: normally only its controller may).
    fn may_activate_others_mana_ability(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
        a: &crate::ability::Ability,
    ) -> bool {
        false
    }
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
    /// `p` is about to planeswalk (CR 701.31, 901.8): "if you would planeswalk, instead
    /// ..., then planeswalk" replacement effects do their part first.
    fn before_planeswalk(&self, g: &mut Game, p: PlayerId) {}
    /// `obj` is adapting: returns true if it adapts as though it had no +1/+1 counters on
    /// it (CR 701.46a), using up the effect that says so ("the next time ... adapts").
    fn adapts_ignoring_counters(&self, g: &mut Game, obj: ObjectId) -> bool {
        false
    }
    /// Additional times `p` may activate loyalty abilities of the planeswalker `src` this
    /// turn (CR 606.3), on top of the usual once.
    fn extra_loyalty_activations(&self, g: &Game, p: PlayerId, src: ObjectId) -> u32 {
        0
    }
    /// For the check whether `p` could activate the ability `a` of `src`: takes out of
    /// `cost` what this implementation's rule lets them pay other than with mana.
    fn activation_payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        cost: &mut Cost,
    ) {
    }
    /// As `p` pays the total cost of activating `a` of `src` (CR 602.2b, 601.2h): pays part
    /// of it other than with mana, taking what was paid out of `cost`.
    fn pay_activation_otherwise(
        &self,
        g: &mut Game,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        cost: &mut Cost,
    ) {
    }
    /// The blocks the defending players `group` make instead of declaring blockers
    /// (CR 509.1), if a rule this implementation defines replaces their declaration.
    fn blocks_instead(
        &self,
        g: &mut Game,
        group: &[PlayerId],
    ) -> Option<Vec<(ObjectId, ObjectId)>> {
        None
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
    /// Whether a named [`Effect::Custom`] this implementation defines, used as an "as this
    /// enters" replacement effect, makes the permanent enter as a copy of another object
    /// (The Mimeoplasm): such an effect is chosen with the copy effects (CR 616.1c).
    fn custom_effect_enters_as_copy(&self, name: &str) -> bool {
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
    /// Once the total cost of `spell` is locked in (CR 601.2f), ways this keyword lets its
    /// controller pay part of it other than with mana, performed as the total cost is paid
    /// (CR 601.2h): e.g. tapping creatures for convoke (CR 702.51a–b), or sacrificing the
    /// permanent offered for offering, which reduces the mana to pay by its mana cost
    /// (CR 702.48a–c). Takes what was paid out of `cost`.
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
    /// For the check whether `card` could be cast with `method`: takes out of `cost` what
    /// this keyword could pay other than with mana (see
    /// [`KeywordRules::pay_mana_otherwise`]).
    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
    ) {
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

/// All registered keyword implementations.
pub fn registry() -> &'static [&'static dyn KeywordRules] {
    static R: OnceLock<Vec<&'static dyn KeywordRules>> = OnceLock::new();
    R.get_or_init(|| {
        inventory::iter::<KeywordRegistration>
            .into_iter()
            .map(|r| r.0)
            .collect()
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
    for kw in &kws {
        for r in impls_for(kw.kind) {
            out.extend(r.cast_options(g, p, card, kw));
        }
    }
    // The back face of a modal double-faced card is cast with its own characteristics
    // (CR 712.11b, 601.3e): keywords static abilities give spells with those
    // characteristics as they're cast offer ways to cast it as that face (Henzie "Toolbox"
    // Torre's ruling, 2022-04-29: "If the back face of a modal double-faced card is a
    // creature with mana value 4 or greater, you may cast it using the blitz ability
    // granted by Henzie.").
    if crate::casting::castable_faces(g, card).contains(&crate::object::FaceState::Back) {
        let back = g.face_characteristics(card, crate::object::FaceState::Back);
        for kw in crate::next_spell::cast_grant_keywords_as(g, p, card, &back) {
            for r in impls_for(kw.kind) {
                for mut o in r.cast_options(g, p, card, &kw) {
                    if o.face == crate::object::FaceState::Front {
                        o.face = crate::object::FaceState::Back;
                        out.push(o);
                    }
                }
            }
        }
    }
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

/// See [`KeywordRules::replace_counter`].
pub fn replace_counter(g: &mut Game, spell: ObjectId, cause: crate::event_causes::Cause) -> bool {
    registry()
        .iter()
        .any(|r| r.replace_counter(g, spell, cause))
}

/// See [`KeywordRules::card_revealed`].
pub fn card_revealed(g: &Game, card: ObjectId) -> bool {
    registry().iter().any(|r| r.card_revealed(g, card))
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

/// See [`KeywordRules::replace_turn_begin`].
pub fn replace_turn_begin(g: &mut Game, p: PlayerId) -> bool {
    registry().iter().any(|r| r.replace_turn_begin(g, p))
}

/// See [`KeywordRules::loyalty_removed_by_damage`].
pub fn loyalty_removed_by_damage(g: &Game, pw: ObjectId, n: u32) -> u32 {
    registry()
        .iter()
        .fold(n, |n, r| r.loyalty_removed_by_damage(g, pw, n).unwrap_or(n))
}

/// See [`KeywordRules::dice_rolled`].
pub fn dice_rolled(
    g: &mut Game,
    p: PlayerId,
    dice: &mut [crate::dice::RolledDie],
    bonus: i64,
    source: Option<ObjectId>,
) {
    for r in registry() {
        r.dice_rolled(g, p, dice, bonus, source);
    }
}

/// See [`KeywordRules::choose_with_targets`].
pub fn choose_with_targets(g: &mut Game, stack_obj: ObjectId, body: &Body, ctx: &mut Ctx) -> bool {
    registry()
        .iter()
        .all(|r| r.choose_with_targets(g, stack_obj, body, ctx))
}

/// See [`KeywordRules::spend_permission`].
pub fn spend_permission(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    mana_cost: Option<&crate::mana::ManaCost>,
    cost: &mut Cost,
) {
    for r in registry() {
        r.spend_permission(g, p, card, mana_cost, cost);
    }
}

/// See [`KeywordRules::use_spend_permission`].
pub fn use_spend_permission(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    mana_cost: Option<&crate::mana::ManaCost>,
    cost: &mut Cost,
) {
    for r in registry() {
        r.use_spend_permission(g, p, spell, mana_cost, cost);
    }
}

/// See [`KeywordRules::draws_from_bottom`].
pub fn draws_from_bottom(g: &Game, p: PlayerId) -> bool {
    registry().iter().any(|r| r.draws_from_bottom(g, p))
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

/// See [`KeywordRules::announce`].
pub fn announce(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    method: &CastMethod,
    extra: &mut Cost,
) -> Result<(), Illegal> {
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind) {
            r.announce(g, p, spell, kw, method, extra)?;
        }
    }
    Ok(())
}

/// See [`KeywordRules::announce_choices`].
pub fn announce_choices(g: &mut Game, p: PlayerId, spell: ObjectId, paid: &mut Vec<SmolStr>) {
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind) {
            r.announce_choices(g, p, spell, kw, paid);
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

pub fn cost_reductions(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &mut Cost,
    x: u32,
) {
    let kws: Vec<Keyword> = chars.keywords().cloned().collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            r.cost_reduction(g, p, card, kw, method, cost, x);
        }
    }
}

/// See [`KeywordRules::global_spell_cost`].
pub fn global_spell_cost(g: &Game, p: PlayerId, card: ObjectId, cost: &mut Cost) {
    for r in registry() {
        r.global_spell_cost(g, p, card, cost);
    }
}

pub fn resolved_destination(g: &Game, spell: ObjectId) -> Option<(Zone, LibraryPosition)> {
    resolved_destination_by(g, spell).map(|(d, _)| d)
}

/// Like [`resolved_destination`], with a description of the replacement effect that
/// sends the spell there, if it is one (see [`KeywordRules::resolved_destination_replaces`];
/// effects applying to the spell, [`KeywordRules::global_resolved_destination`], are).
pub fn resolved_destination_by(
    g: &Game,
    spell: ObjectId,
) -> Option<((Zone, LibraryPosition), Option<String>)> {
    let kws: Vec<Keyword> = g.obj(spell).chars.keywords().cloned().collect();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            if let Some(d) = r.resolved_destination(g, spell, kw) {
                let label = r
                    .resolved_destination_replaces()
                    .then(|| format!("{}: put it into {:?} instead", kw.kind.name(), d.0));
                return Some((d, label));
            }
        }
    }
    registry()
        .iter()
        .find_map(|r| r.global_resolved_destination(g, spell))
        .map(|d| (d, Some(format!("Put it into {:?} instead", d.0))))
}

/// The destination an effect applying to the spell gives it as it resolves
/// ([`KeywordRules::global_resolved_destination`], e.g. Feather, the Redeemed's "exile
/// that card instead of putting it into your graveyard"), with a description.
pub fn global_resolved_destination(
    g: &Game,
    spell: ObjectId,
) -> Option<((Zone, LibraryPosition), String)> {
    registry()
        .iter()
        .find_map(|r| r.global_resolved_destination(g, spell))
        .map(|d| (d, format!("Put it into {:?} instead", d.0)))
}

/// The destination a keyword's "exile it instead of putting it anywhere else" effect gives
/// the spell as it resolves (see [`KeywordRules::resolved_destination_anywhere_else`]),
/// with a description.
pub fn anywhere_else_destination(
    g: &Game,
    spell: ObjectId,
) -> Option<((Zone, LibraryPosition), String)> {
    distinct_kinds(&g.obj(spell).chars).iter().find_map(|kw| {
        impls_for(kw.kind)
            .filter(|r| r.resolved_destination_anywhere_else())
            .find_map(|r| r.resolved_destination(g, spell, kw))
            .map(|d| {
                (
                    d,
                    format!("{}: put it into {:?} instead", kw.kind.name(), d.0),
                )
            })
    })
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

/// Every destination keywords give the spell as it resolves (see
/// [`resolved_destination_by`]), one per keyword (e.g. both rebound and buyback, among
/// which the spell's controller chooses, CR 616.1); or else the one an effect applying to
/// the spell gives it.
pub fn resolved_destinations(
    g: &Game,
    spell: ObjectId,
) -> Vec<((Zone, LibraryPosition), Option<String>)> {
    let mut out = Vec::new();
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind) {
            if let Some(d) = r.resolved_destination(g, spell, kw) {
                let label = r
                    .resolved_destination_replaces()
                    .then(|| format!("{}: put it into {:?} instead", kw.kind.name(), d.0));
                out.push((d, label));
            }
        }
    }
    if out.is_empty() {
        out.extend(resolved_destination_by(g, spell));
    }
    out
}

/// See [`KeywordRules::permanent_resolved_destination`].
pub fn permanent_resolved_destination(
    g: &Game,
    spell: ObjectId,
) -> Option<(Zone, LibraryPosition)> {
    distinct_kinds(&g.obj(spell).chars).iter().find_map(|kw| {
        impls_for(kw.kind).find_map(|r| r.permanent_resolved_destination(g, spell, kw))
    })
}

pub fn after_spell_resolved(g: &mut Game, spell: ObjectId, new: ObjectId) {
    for r in registry() {
        r.global_after_spell_resolved(g, spell, new);
    }
    for kw in &distinct_kinds(&g.obj(spell).chars) {
        for r in impls_for(kw.kind) {
            r.after_spell_resolved(g, spell, kw, new);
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

/// See [`KeywordRules::activation_cost`].
pub fn activation_cost(g: &Game, p: PlayerId, src: ObjectId, a: &Ability, cost: &mut Cost) {
    for r in registry() {
        r.activation_cost(g, p, src, a, cost);
    }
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

pub fn combat_damage_amount(g: &Game, id: ObjectId) -> Option<u32> {
    registry()
        .iter()
        .find_map(|r| r.combat_damage_amount(g, id))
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

/// See [`KeywordRules::assign_combat_damage`].
pub fn assign_combat_damage(
    g: &mut Game,
    attacker: ObjectId,
    power: u32,
) -> Option<Vec<(ObjectId, Entity, u32)>> {
    registry()
        .iter()
        .find_map(|r| r.assign_combat_damage(g, attacker, power))
}

pub fn combat_damage_assigner(g: &Game, id: ObjectId) -> Option<PlayerId> {
    registry()
        .iter()
        .find_map(|r| r.combat_damage_assigner(g, id))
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

/// The number damage marked on `creature` is checked against for lethal damage: its
/// toughness unless a rule changes it (see [`KeywordRules::lethal_damage_basis`]).
pub fn lethal_damage_basis(g: &Game, creature: ObjectId) -> i32 {
    registry()
        .iter()
        .find_map(|r| r.lethal_damage_basis(g, creature))
        .unwrap_or_else(|| g.obj(creature).toughness())
}

/// See [`KeywordRules::damage_as_though_infect`].
pub fn damage_as_though_infect(g: &Game, source: ObjectId, p: PlayerId) -> bool {
    registry()
        .iter()
        .any(|r| r.damage_as_though_infect(g, source, p))
}

/// Whether `source`, as a source of damage, matches `f` (see
/// [`KeywordRules::damage_source_colors`]).
pub fn damage_source_matches(g: &Game, source: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    match registry()
        .iter()
        .find_map(|r| r.damage_source_colors(g, source))
    {
        None => g.matches(source, f, ctx),
        Some(colors) => {
            let mut chars = g.obj(source).chars.clone();
            chars.colors = colors;
            crate::casting::matches_with_chars(g, source, &chars, f, ctx)
        }
    }
}

/// See [`KeywordRules::search_found`].
pub fn search_found(g: &mut Game, searcher: PlayerId, owner: PlayerId, found: &[ObjectId]) -> bool {
    registry()
        .iter()
        .any(|r| r.search_found(g, searcher, owner, found))
}

/// See [`KeywordRules::land_play_prohibited`].
pub fn land_play_prohibited(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    registry()
        .iter()
        .any(|r| r.land_play_prohibited(g, p, card))
}

/// See [`KeywordRules::venture_prohibited`].
pub fn venture_prohibited(g: &Game, p: PlayerId) -> bool {
    registry().iter().any(|r| r.venture_prohibited(g, p))
}

/// See [`KeywordRules::target_forbidden`].
pub fn target_forbidden(g: &Game, spec: &TargetSpec, e: Entity, source: Option<ObjectId>) -> bool {
    registry()
        .iter()
        .any(|r| r.target_forbidden(g, spec, e, source))
}

/// See [`KeywordRules::skips_step`].
pub fn skips_step(g: &Game, step: crate::turn::Step, active: PlayerId) -> bool {
    registry().iter().any(|r| r.skips_step(g, step, active))
}

/// See [`KeywordRules::keeps_damage_in_cleanup`].
pub fn keeps_damage_in_cleanup(g: &Game, id: ObjectId) -> bool {
    registry().iter().any(|r| r.keeps_damage_in_cleanup(g, id))
}

/// See [`KeywordRules::survives_lethal_damage`].
pub fn survives_lethal_damage(g: &Game, creature: ObjectId) -> bool {
    registry()
        .iter()
        .any(|r| r.survives_lethal_damage(g, creature))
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

/// Whether a keyword keeps an unattached or illegally attached Aura from being put into
/// its owner's graveyard (see [`KeywordRules::keeps_unattached_aura`]).
pub fn keeps_unattached_aura(g: &Game, aura: ObjectId) -> bool {
    registry().iter().any(|r| r.keeps_unattached_aura(g, aura))
}

/// See [`KeywordRules::adapts_ignoring_counters`] (every implementation is asked, so each
/// effect that applies is used up).
pub fn adapts_ignoring_counters(g: &mut Game, obj: ObjectId) -> bool {
    let mut any = false;
    for k in registry() {
        any |= k.adapts_ignoring_counters(g, obj);
    }
    any
}

/// See [`KeywordRules::extra_loyalty_activations`].
pub fn extra_loyalty_activations(g: &Game, p: PlayerId, src: ObjectId) -> u32 {
    registry()
        .iter()
        .map(|k| k.extra_loyalty_activations(g, p, src))
        .sum()
}

/// See [`KeywordRules::activation_payable_otherwise`].
pub fn activation_payable_otherwise(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    cost: &mut Cost,
) {
    for k in registry() {
        k.activation_payable_otherwise(g, p, src, a, cost);
    }
}

/// See [`KeywordRules::pay_activation_otherwise`].
pub fn pay_activation_otherwise(
    g: &mut Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    cost: &mut Cost,
) {
    for k in registry() {
        k.pay_activation_otherwise(g, p, src, a, cost);
    }
}

/// See [`KeywordRules::cant_be_attacked`].
pub fn cant_be_attacked(g: &Game, o: ObjectId) -> bool {
    registry().iter().any(|k| k.cant_be_attacked(g, o))
}

/// See [`KeywordRules::attacks_without_tapping`].
pub fn attacks_without_tapping(g: &Game, attacker: ObjectId) -> bool {
    registry()
        .iter()
        .any(|k| k.attacks_without_tapping(g, attacker))
}

/// See [`KeywordRules::may_activate_others_mana_ability`].
pub fn may_activate_others_mana_ability(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &crate::ability::Ability,
) -> bool {
    registry()
        .iter()
        .any(|k| k.may_activate_others_mana_ability(g, p, src, a))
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
}

/// See [`KeywordRules::before_planeswalk`].
pub fn before_planeswalk(g: &mut Game, p: PlayerId) {
    for k in registry() {
        k.before_planeswalk(g, p);
    }
}

/// See [`KeywordRules::blocks_instead`].
pub fn blocks_instead(g: &mut Game, group: &[PlayerId]) -> Option<Vec<(ObjectId, ObjectId)>> {
    for k in registry() {
        if let Some(v) = k.blocks_instead(g, group) {
            return Some(v);
        }
    }
    None
}

/// See [`KeywordRules::additional_spell_copies`].
pub fn additional_spell_copies(g: &Game, controller: PlayerId) -> u32 {
    registry()
        .iter()
        .map(|k| k.additional_spell_copies(g, controller))
        .sum()
}

/// See [`KeywordRules::commander_tax_paid_with_life`].
pub fn commander_tax_paid_with_life(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    registry()
        .iter()
        .any(|k| k.commander_tax_paid_with_life(g, p, card))
}

/// See [`KeywordRules::searching_library`].
pub fn searching_library(g: &mut Game, searcher: PlayerId) {
    for k in registry() {
        k.searching_library(g, searcher);
    }
}

/// See [`KeywordRules::untap_step`].
pub fn untap_step(g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {
    for k in registry() {
        k.untap_step(g, active, to_untap);
    }
}

/// Whether counters of `kind` can't be removed from `target` (see
/// [`KeywordRules::counters_cant_be_removed`]).
pub fn counters_cant_be_removed(g: &Game, target: Entity, kind: &str) -> bool {
    registry()
        .iter()
        .any(|k| k.counters_cant_be_removed(g, target, kind))
}

/// Whether a planeswalker with 0 loyalty stays on the battlefield (see
/// [`KeywordRules::keeps_zero_loyalty_planeswalker`]).
pub fn keeps_zero_loyalty_planeswalker(g: &Game, pw: ObjectId) -> bool {
    registry()
        .iter()
        .any(|k| k.keeps_zero_loyalty_planeswalker(g, pw))
}

/// Whether `id` can't be countered by `cause` (see
/// [`KeywordRules::cant_be_countered_by`]).
pub fn cant_be_countered_by(g: &Game, id: ObjectId, cause: Option<ObjectId>) -> bool {
    registry()
        .iter()
        .any(|k| k.cant_be_countered_by(g, id, cause))
}

/// Whether an ability resolves although all its targets are illegal (see
/// [`KeywordRules::resolves_despite_illegal_targets`]).
pub fn resolves_despite_illegal_targets(g: &Game, stack_obj: ObjectId, body: &Body) -> bool {
    registry()
        .iter()
        .any(|k| k.resolves_despite_illegal_targets(g, stack_obj, body))
}

pub fn custom_condition(g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
    registry()
        .iter()
        .find_map(|r| r.custom_condition(g, name, ctx))
}

pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
    registry().iter().any(|r| r.custom_effect(g, name, ctx))
}

/// See [`KeywordRules::custom_effect_enters_as_copy`].
pub fn custom_effect_enters_as_copy(name: &str) -> bool {
    registry()
        .iter()
        .any(|r| r.custom_effect_enters_as_copy(name))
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
        m.reduce_generic(reduction);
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
/// which the total cost takes off (`Game::total_cost_and_x`), an X in the cost included.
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

/// CR 601.2h: lets keywords of the spell pay part of its total cost other than with mana.
/// Returns the keywords the spell must still have when the total cost is paid (see
/// [`KeywordRules::pays_as_cost_is_paid`]).
pub fn pay_mana_otherwise(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &mut Cost,
) -> Result<Vec<KeywordKind>, Illegal> {
    let kws = distinct_kinds(&g.obj(spell).chars);
    let mut relied_on = Vec::new();
    for kw in &kws {
        for r in impls_for(kw.kind) {
            let unpaid = format!("{cost:?}");
            r.pay_mana_otherwise(g, p, spell, kw, cost)?;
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
    for kw in &distinct_kinds(chars) {
        for r in impls_for(kw.kind) {
            r.payable_otherwise(g, p, card, kw, method, cost);
        }
    }
}
