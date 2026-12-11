# nversion-replacement-3: widening the replacement comparison's corpus

Item: docs/agents/items/nversion-replacement-3.md. Branch `wip/nversion-replacement-3`
(worker, Dec 11).

## What was built

- **Translation by shape** (`crates/mtg-replace-compare/src/ast.rs`, new): our replacement,
  prevention and "can't" effects are translated into the reference's from the shape of
  their definition (`ReplacementDef`, `Restriction`; the log already carried them as JSON),
  not card by card. Events: entering, zone changes, dying, draws, damage (combat only,
  noncombat), life gained, lost and lost to damage, counters (any, by an effect), tokens,
  destructions, losing the game, steps and turns beginning. Filters: card types (one, or
  "any of"), subtypes, colors, token/nontoken/card, controller and owner (you, an
  opponent), this/another, a permanent, tapped/untapped, a name, a counter, a zone, the
  object an Aura is attached to, an object a resolved effect was locked to. Actions:
  another destination, entering tapped/untapped/with counters/under your control/
  transformed/as a copy, "as this enters" choices (color, player, opponent, creature type,
  card type, basic land type, words), prevention (all, N, a shield's remaining amount),
  multiplied/increased/decreased amounts (damage, counters, tokens, life gained or lost),
  regeneration, life floors, instructions instead of the event or after it (draws, life
  gained or lost, "your life total becomes N", counters put on or removed from this,
  tokens, exiling the top of a library, "that player [does ...]", "that many", moving
  everything a player owns in some zones). The parts one printed ability was compiled
  into are one effect. Shield and finality counters (CR 122.1c, 122.1h) and Ashiok's
  custom effect on paying life are translated too. `corpus.rs` keeps the ~45 cards whose
  effects need more (entering costs and sacrifices, conditions).
- **Reference constructs** (`crates/mtg-replace-ref`, each with a test citing the CR or
  rulings, written from them alone): `Action::All` (one effect modifying the event in
  several ways, CR 614.1c, 616.1); `modify_count` on life gained and lost ("you gain twice
  that much life instead", CR 614.1a, Boon Reflection's and Rhox Faithmender's rulings);
  `Template::SetLife` (CR 119.5, Lich's Mirror's ruling); `Template::MoveAll` (Lich's
  Mirror's rulings: permanents you own, whoever controls them; not spells on the stack or
  exiled cards).
- **The log** (`crates/mtg-engine/src/replace_log.rs`, hook calls elsewhere): an entering
  permanent's own replacement abilities as it would exist on the battlefield, with the
  number an "enters with X counters" effect would put (computed by the pipeline's own
  helper, `Game::enter_counters_amount`, extracted from `replacement.rs`); whether a
  destruction can be regenerated; the kind and locked objects of each "can't" effect;
  objects that are copies of cards or spells; toxic; a shared team life; a losing
  player's graveyard. Destructions (`destroy_by`, `destroy_all_by`, lethal damage in
  `sba.rs`) and losses of the game (`lose_game`) are batches whose zone changes and
  replacing instructions follow from them; instructions a replacement effect leaves for
  after its event (CR 121.7: "draw that many cards instead") follow from that event.
  Hook calls only; off, nothing changes (the engine's tests pass with the log on).
- **Comparison** (`compare.rs`): destructions with the zone changes they become, and with
  the moves and losses of the same check of state-based actions; every permanent there
  before and after that either side changed (tapped, damage marked, counters: so
  regeneration, shield counters' removals and damage marked); counters a permanent entered
  with taken from the game afterwards; life a "can't" stops; `logs --shapes` (the shapes
  of the definitions not translated, largest first); labels for the readings registered.
- **Corpus-biased random decks**: `mtg-replace-compare pool FILE` writes the fully
  supported cards with a replacement or prevention effect (2,316), `mtg-sim
  --random-decks --random-pool FILE` draws random decks' spells from them only
  (`random_deck_from`), and `scripts/replace_compare.sh` runs them as a source of its own.

(Counts, triage and the rest follow.)
