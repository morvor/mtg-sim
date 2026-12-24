# A. Records of games that were really played

2026-12-24. "Opened" means I read the page or file itself; "search only" means I saw it only in search results.
Measurements come from my own scripts in `Ascripts/`, on the samples named. Nothing was compared with our engine yet:
the checks below are against Oracle text and printed values only.

## Verdicts

| # | Source | Size | Licence | Complete enough for rules? | Verdict |
|---|---|---|---|---|---|
| 1 | 17lands `cards.csv`, `abilities.csv` (Arena id lists) | 27,423 cards and tokens; 23,539 ability texts; 4.2 MB | CC BY 4.0 | An id list, not games | **Use now**: maps 55 of the 72 card ids arena-logs-2 couldn't, plus 1,318 tokens and most ability ids |
| 2 | 17lands replay data | 105 CSVs, 13.0 GB gzipped, about 23 million games, 2021-2026 | CC BY 4.0 | Per half-turn: cards, attackers, blockers, ability ids, mana, board, life. No targets, order, counters or tapped state | **Use now** for costs, triggers, legality of attacks and blocks; not for replaying games |
| 3 | mage-bench.com (XMage games played by language models) | 345 games, Feb-Mar 2026 | None stated on the site | **Yes**: both hands, every permanent with current P/T, counters, attachments, stack, targets, legal choices | **Worth a trial**, once the licence is known |
| 4 | Hugging Face `nishtahir/mtg-forge-simulations-commander` | 37,010 four-player Forge games, 606 MB | MIT (dataset card) | Event log: casts, mana, triggers, targets, damage by source. No life totals, deaths, draws or counters | **Worth a trial**: about 15,400 different cards cast in the tenth I read |
| 5 | 17lands per-game replay histories (Arena's own messages) | Unknown | Not published; robots.txt and guidelines rule out fetching | Yes, as the 7 games already used | **Ask 17lands**; don't fetch |
| 6 | Penny Dreadful match logs (Magic Online) | Large, still growing | robots.txt disallows it | Not established | **Ask the owner**; don't fetch |
| 7 | Magic Online `Match_GameLog_*.dat` | No public corpus found | - | Text of actions, no board | No, unless the user has their own |
| 8 | Cockatrice, XMage and Forge logs elsewhere | None found | - | - | No |
| 9 | Written tournament coverage | Hundreds of articles | Wizards' copyright | No, prose | No |

## 1-2. 17lands

**Who.** A tracker whose users upload their Arena logs. Arena's rules engine produced the facts; 17lands' summarising adds
the errors listed below.

**Where.** <https://www.17lands.com/public_datasets> (opened: the page's script and the list it loads). No account. Files:
`https://data.17landscapes.com/analysis_data/replay_data/replay_data_public.<SET>.<FORMAT>.csv.gz`, and
`.../analysis_data/cards/cards.csv` and `abilities.csv`. The domain looks odd, but it is the one 17lands' own list links to.

**Licence**, on that page: "Unless otherwise noted, these data sets are licensed under a Creative Commons Attribution 4.0
International License". Use, sharing and commits are allowed with attribution. The
[usage guidelines](https://www.17lands.com/usage_guidelines) exempt the public datasets, but say "we discourage automated
scraping of our API". I called the list API once; further runs should use the file URLs directly.

**Size.** 105 files (all sizes read by HEAD): Premier Draft 10.3 GB, Traditional Draft 1.7, Sealed 0.63, Pick-Two 0.30,
Traditional Sealed 0.10. Smallest 0.96 MB (PIO TradSealed), largest 716 MB. Sets STX (June 2021)
to HOB (August 2026). TRK has no replay file yet. The 23 million games figure is from a third party's rebuild (see "Other").

**Sample.** I read all of HOB and FDN Traditional Sealed: 12,501 games, 111,551 half-turns, 32,529 combats, 6.7 MB. The page
says "one row per turn"; it is really **one row per game** with about 2,300-2,500 columns. One game's half-turn (HOB):

    oppo_turn_4_non_creatures_cast = Dwarven Shortsword
    oppo_turn_4_oppo_abilities = 205061 (When CARDNAME enters, create a 2/2 red Dwarf creature token, then atta...)
    oppo_turn_4_creatures_attacked = Ori, Keeper of Songs      oppo_turn_4_creatures_blocking = Little Bear
    oppo_turn_4_user_creatures_killed_combat = Little Bear     oppo_turn_4_oppo_creatures_killed_combat = Ori
    oppo_turn_4_oppo_mana_spent = 4.0

### Columns that could catch an engine bug

Prefix `user_turn_N_` or `oppo_turn_N_` (whose turn), N up to 30.

| Columns | What they'd check | What I measured |
|---|---|---|
| `user_mana_spent`, `oppo_mana_spent`, with the `*_cast` columns | **Costs**: every total a card was really cast for must be one our engine can reach (kicker, flashback, reductions, additional costs). The Arena checks don't cover costs | With no activated ability and no {X}, mana spent equals mana value in 60,768 of 62,065 cases (97.9%). Taking half-turns with one spell: 439 cards, 58,754 samples, and the alternatives stand out: Stir Up Trouble {B} paid 1 (83 times) or 5 (67); Gnarlid Colony {1}{G} 2 (329) or 5 (114); Luminous Rebuke {4}{W} 5 (48) or 2 (43) |
| `user_abilities`, `oppo_abilities` (ability ids) | **Triggers**: a permanent whose condition was met must have its ability listed, and ours must trigger too | Unconditional "when this enters": listed for 14,088 of 18,141 casts. 2,263 more had an id `abilities.csv` lacks; 1,560 are one card worded differently (Goblin Plate Mail). About 230 (1.3%) are left, not looked into |
| `creatures_attacked`, `creatures_blocked`, `creatures_unblocked`, `creatures_blocking` | **Legality**: our engine must allow that attack, and some assignment of those blockers | 40,907 attackers, 7,940 blockers. Exceptions are few enough to read: 169 attacks the turn a creature was cast without printed haste, 33 fliers blocked without printed flying or reach. 70 of the 169 are Óin the Brave, who has haste conditionally; the flier blocks I read often had an Equipment or trick that turn. Not all explained |
| `*_creatures_killed_combat`, `*_creatures_killed_non_combat` | Deaths in simple combats | Rarely clean: only 4 one-on-one blocks between plain creatures with nothing else happening; 3 match printed values and the fourth had an Equipment in play |
| `*_combat_damage_taken`, `eot_*_life` | Combat damage and life | Attackers all plain and unblocked, nothing else happening: 600 of 607 equal printed power; the 7 others look like lifelink or a bonus from another creature |
| `eot_*_creatures_in_play`, `eot_*_non_creatures_in_play`, `eot_*_lands_in_play` | The board to start from, and what arrived or left | 97,984 of 98,846 quiet transitions add up (99.1%) |

**What isn't there.** Counters, attachments, tapped state, power and toughness, token characteristics, targets, modes, order
within a turn, which blocker blocked which attacker, the opponent's hand (a count only), and the library order.
So a game can't be replayed, and an exact board check would have to guess.

**Noise found**
- `combat_damage_taken` is the **life change during combat**, not damage: a lifelink attacker shows as -2 for its controller.
  Comparing it with the life columns is circular (8,206 of 8,206 agree).
- Creatures cast on the other player's turn (flash) are missing from `creatures_cast`; tokens that leave aren't always listed.
- In 855 of 32,529 combats, attackers don't equal blocked plus unblocked.
- A user reported two spells cast on turn one in five WOE rows, unanswered ([gist](https://gist.github.com/joelnitta/98b6a9c00f58c433334c323b10052558)).
- 26 ability ids in FDN have no text (4,216 uses across both files, 7%).

Because of this, judge **per card over many games**, not per game: report a card when a cost, a trigger or an illegal attack
recurs, and ignore singles.

**Effort.** `cards.csv`: small, an extra `--grp-map` source. `abilities.csv`: small to medium; it gives `arena-replay` the text of
abilities on the stack, where today only 18 keywords are recognised. Cost and trigger checks: medium, a new `mtg-tools`
command over CSV. Legality: medium, needs boards built with uncertain attachments. Start with the 16 files under 5 MB.

**Gain for `arena-replay`.** Of the 72 non-token card ids listed as unmapped in arena-logs-2, `cards.csv` names 55
(Dauthi Voidwalker 76955, Angelic Enforcer 81981, the second halves of Adventure and split cards...). Its 1,318 tokens have name
and types only, no power, toughness or abilities.

**The per-game histories** (Arena's full message stream, the format of the 7 FDN games already used) aren't a published
dataset. robots.txt disallows `/history/`, `/details/`, `/deck/` and `/draft/`. This is the best complete source there is, but it needs
17lands' permission.

## 3. mage-bench.com: XMage games with full state

**What.** Language models play each other in a fork of XMage, and the site publishes every game. Opened: the
[list](https://mage-bench.com/games/), the About page and three games. 345 games, 10 February to 27 March 2026: Standard 98,
Jumpstart 94, Modern 57, Legacy 50, Commander 46. The site has no robots.txt (that address returns the home page).

**Format.** Each game page is 1-5 MB of HTML holding one JSON block (`<script id="game-data">`). In
[one Jumpstart game](https://mage-bench.com/games/game_20260327_070751_g2): 349 snapshots over 19 turns, each with turn, step, active and
priority player, both hands, graveyards, exile, library sizes, the stack with controllers and targets, and combat with
attackers, blockers and P/T. A permanent:

    {"name": "Danitha Capashen, Paragon", "id": "p38", "tapped": false, "summoning_sick": false, "power": 4, "toughness": 6,
     "counters": {"+1/+1": 2}, "rules": ["First strike", "Vigilance", "Lifelink", ...]}   and   Shining Armor "attached_to": "p38"

The page also carries XMage's log ("loses 5 life at combat from ...") and, at each decision, the **legal choices** XMage offered.

**Limits.** February games may use an older format: the one I opened has only names, tapped state and P/T (no ids, counters or
attachments). Library order isn't recorded. XMage is another program, not an authority: a difference is a lead to settle with the rules.

**What it checks that we don't already.** XMage hasn't been compared with us at all, and this has what Arena's records lack:
both hands, targets, the playable-card list, and paper-only cards. Boards could be rebuilt as `arena-replay` does.

**Licence.** None on the site. XMage is MIT as I recall it, not checked. The coordinator should read `GregorStocks/mage-bench` for its licence; a
Hacker News comment (search only) says the site's folder there holds the games gzipped, which would avoid fetching 345 pages.

**Effort.** Medium: a new reader in front of the existing board builder. **Verdict**: worth a trial.

## 4. Forge Commander simulations

**What.** [nishtahir/mtg-forge-simulations-commander](https://huggingface.co/datasets/nishtahir/mtg-forge-simulations-commander) (card opened, one of nine
Parquet files read in full: 3,701 games, 61 MB). 37,010 games, 3.8 GB as text, updated 2025-12-25, no account. The card says `license: mit`
and "simulated games gennerated with a modified copy of Forge ... Matches were run using the built in simulations AI". Players are
placeholders, so there is no personal data. How the decks were chosen and which Forge version was used aren't stated.

    Add to stack: <|PLAYER_1|> cast <<CARD owner="<|PLAYER_1|>"|card="Ajani's Pridemate"|id=67>>
    Resolve stack: Ajani's Pridemate - Creature 2 / 2
    Add to stack: <|PLAYER_1|> triggered <<CARD ...|card="Ajani's Welcome"|id=46>>
    Resolve stack: Whenever a creature you control enters, you gain 1 life. [Zone Changer: ...]

**Measured on that file.** About 40 turns a game; 163,112 casts, 265,715 triggers, 52,070 activations, 78,349 of these with targets;
562,478 mana payments; 212,415 damage lines. **15,402 different cards cast** (12,049 of them verified in our tiers), far more than Arena can reach.
- Creatures with an unconditional enters ability: the trigger follows in 10,347 of 10,709 cases (1,310 cards). The rest I looked at mostly
  need a target that may not have existed (Archaeomancer, Frilled Mystic); I didn't confirm each.
- Paid only by sources making one mana: the number of mana equals mana value in 100,084 of 115,780 casts (86%). The rest is probably
  commander tax, reductions and alternative costs; not looked into.

**What it would check.** Our Forge comparison so far is static (card scripts). This is behaviour: which triggers fire on which event, what
targets were legal, what was paid, enters-tapped and other replacements, across most of the card pool.

**Noise.** No life totals, deaths, draws, counters or token creation lines, so the battlefield can't be tracked exactly; check per event and
per card. Also Forge's own bugs, AI failures logged in between ("AI failed to play"), "Correcting zone" lines (3,127), 913 games stopped as slow, and
Universes Within or flavour names.

**Effort.** Medium for triggers and targets per event; large for anything needing the whole board. Running Forge ourselves with a richer log would give
more, if the static comparison's checkout can be built. **Verdict**: worth a trial, triggers and targets first.

## 5-6. Good sources we'd have to ask for

**17lands histories**: above.

**Penny Dreadful logs** (`logs.pennydreadfulmagic.com`): a bot watches Magic Online league games and publishes the text log a day later. The home
page showed ten matches in seven hours. Its robots.txt ends with `User-agent: *` / `Disallow: /`, and also names ClaudeBot and anthropic-ai.
**I opened three pages (home, about, one match with no log yet) before reading that file to its end**; I then stopped. The saved pages hold player
names and stay in the scratchpad. A search excerpt shows timestamped lines such as a player casting a named card; whether targets
and triggers are written, I couldn't see. This is the only sizeable public source of **real Magic Online games** I found (older cards than Arena), so it is
worth the user writing to the site's owner for an export.

## 7-9. Not useful

- **Magic Online `.dat` logs.** No published corpus found (search only). The format: timestamp, sender and text, with card and instance ids in
  the markup; actions, not states. Trackers (MTGO-Tracker, now retired; [Mox Data](https://cderickson.io/mox-data/), page opened) turn them into
  tables of plays but publish no downloads. Useful only if the user has their own.
- **Cockatrice.** Records replays, but it doesn't enforce rules, so they can't show what should happen. No collection found; one tool's author
  says their test replays are private for data protection (search only).
- **Tournament coverage.** [magic.gg's 2026 finals article](https://magic.gg/news/the-finals-of-pro-tour-lorwyn-eclipsed) (opened) is narrative, with no
  turn order or board. Older feature matches are indexed by [Library of Leng](https://library-of-leng.com/articles/wizards-magic-en-articles-archive-feature-21f79b80)
  (opened), which "does not yet have permission to republish the full text". The Wayback Machine copy didn't load (connection reset, twice).
- **playgroup.gg** (about page opened): 860,000+ Commander games by its own count (search only), mostly results; no download offered.

## Other finds

- `TrevorJS/17lands-corpus` on Hugging Face (card opened, CC BY 4.0): the 17lands files as tidy Parquet, `replay_games` 22,976,950 rows. Easier to
  query, but it has stray `column2022`-style columns that look like parse damage. Prefer the originals.
- `unclemusclez/17LandsDSK-Replays`: one original 17lands file, unpacked. Nothing new.
- `danbrooks/draftzero-selfplay-games` (CC BY 4.0): XMage self-play, **empty** so far; look again later.
- `Frogski/xMageData` (first lines read, 48 MB, no licence): Oracle text paired with XMage's Java for each card. Not games, but relevant to
  whoever compares implementations; the XMage repository itself is the better source.

## Repositories for the coordinator to read (search only)

| Repository | Why |
|---|---|
| GregorStocks/mage-bench | Licence and gzipped game files for section 3; most useful of these |
| pabloxrl/mtg-lab | Issues plan 500 XMage and 500 Forge games in a matched format; seemingly unfinished |
| jackmaiorino/mage | XMage fork with a `shared-data/trajectories` folder |
| lerljaku/mtgostats, BigPeet/mtgo_utils, Pedrogush/MTGO_Tools | Magic Online log parsers; may hold sample logs |
| hlynurd/open-mtg | `game_log_example.txt` |
| nedbrek/mtg-arena, solean/ponder, RdHamilton/hollowmark, robinchoudhuryums/mtga | Arena parsers not in our two reports; may hold log fixtures |
| killriam/mtg-replay-notation | JSON replay format with a few samples |

## Couldn't open

| Host | What happened |
|---|---|
| Kaggle | 429 "TooManyRequests" on every dataset search; one web search found card lists only |
| OSF | 403 |
| Codeberg | "Your IP address has been blocked" |
| Zenodo | robots.txt disallows search and the API; one web search found nothing |
| web.archive.org | Connection reset twice (archive.org's own search worked: nothing for Magic logs) |
| figshare | Three title searches returned nothing usable; one web search found a card list only |

So whether Kaggle, OSF or Zenodo hold game logs isn't settled. On Hugging Face I listed the results of 13 name searches; only the datasets above are game records.

## Suggested order

1. Add `cards.csv` and `abilities.csv` to `arena-replay`, and rerun the 230 logs: fewer proxies, and abilities on the stack become readable.
2. Cost totals per card from the small 17lands files, against the totals our engine can produce.
3. Trigger checks from the 17lands ability ids and the Forge logs, per card.
4. mage-bench boards, if its licence allows.
5. The user may want to write to 17lands (histories) and to Penny Dreadful's owner (logs). Nobody has been contacted.
