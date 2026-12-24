# D. Official and near-official statements beyond the CR and Scryfall's rulings

Research of Dec 24, 2026. "Opened" = I fetched the page or file and read it; "search" = seen only as a search tool showed it. Counts are mine unless marked *estimate*.
Downloads: `D-dl/` beside this file (71 MB). Scripts: `D-*.py`, `D-get.sh`.

## Verdicts

| # | Source | Size | How seen | Trust | Verdict |
|---|---|---|---|---|---|
| 1 | **Newer rulings + the 2026 release notes** (a gap in our own data) | Scryfall's file of Dec 23 has 2,029 rulings we lack (508 new texts); MSH, TRK and MBC notes hold about 680 more texts that Scryfall lacks today | opened | official | **use now** |
| 2 | **Wizards' rules people on Bluesky** (Dunks, Levine, Tabak) | 3,221 posts and replies; about 390 testable answers (*estimate*) | opened, whole feeds | the people who write the rules, informal | **use now** |
| 3 | **Magic Online patch notes** (weekly, Oct 2022 on) | about 250 testable entries (*estimate*); 29 in the 17 posts sampled | opened, 23 posts | the licensed official client; states intended behaviour | **use now** |
| 4 | **Academy Ruins API** (CR diffs, history of one rule) | one request per rule | opened | mechanical diffs of official text | **use now**, as a lookup tool |
| 5 | Penny Dreadful's Magic Online bug list | 301 open bugs | opened one page; its robots.txt then turned out to refuse Anthropic's crawlers | players; each names a wrong behaviour | trial, **through GitHub** (`PennyDreadfulMTG/modo-bugs`) if the coordinator adds it |
| 6 | MTG Arena patch notes | 90 notes, 2024.35 to 2026.66.20 | **blocked (403)**; search only | official client | good content, no permitted way to read it |
| 7 | Update bulletins and CR/Oracle change notes | 26 bulletins + 27 change pages on Wizards' site; the rest only in archives | opened 4 | official | use as lookup |
| 8 | Old release notes (general sections, wording changes) | 98 pages, Sep 2013 on | opened 8, measured 7 | official | no systematic pass; lookup for discrepancies |
| 9 | Archive of old CRs (RulesGuru's file server) | about 125 versions, Mar 1997 to Jul 2025, 44 MB | opened | official text, copied by judges | use only if `mtg-cr` lacks a date |
| 10 | Magic Rules Blog (new, by the rules team) | 2 articles | opened | official | read each new one |
| 11 | mtg.wiki "Comprehensive Rules/Changes" | about 125 sections | opened | players | index only |
| 12 | Arena's bug forum | 3,284 reports, 2,087 "Gameplay" | opened | players, unconfirmed (3 "Done", 2 "Not a Bug") | no |
| 13 | IPG and MTR examples | 23 example lists; about 15 examples | opened | official | no |
| 14 | "Official Rulings" page (judge blogs) | 5 rulings, 2018 | opened | judges | no (tournament policy) |
| 15 | Gatherer's own rulings | per card | opened 2 cards | official | use for the cards Scryfall lacks (see 1) |
| 16 | MTGRULES-L, rules managers' Twitter/X, Magic Online forum | - | unreachable or refused | - | no |

## 1. Our rulings data is out of date, and Scryfall lacks some sets

`data/rulings.jsonl.gz` is Scryfall's file of 2026-09-24. Yesterday's research already saw that new cards of MSH, FRA, MBC and TRK have none ("0 of 1,111 cards", `online-research-dec23-2/out_d5.md`). What is new here is how to close the gap, and how large it is.

- **Scryfall's current file** (https://data.scryfall.io/rulings/rulings-20261223220031.jsonl.gz, 5.5 MB, opened): 80,941 rulings against our 78,948; 2,029 (card, text) pairs are new, 508 texts are new, and 62 pairs are gone (reworded: Tatyova, Alhammarret's Archive, World at War, Pest Control ...). Newest date 2026-10-07. By the sets in our card file: FRA 684, TRK 112, FRC 76; 1,082 belong to cards our card file doesn't have.
- **What Scryfall still lacks**, by exact text (normalized) of the card-specific notes:

| Release notes (magic.wizards.com) | card notes | in our data | in Scryfall today | distinct texts missing today |
|---|---|---|---|---|
| Marvel Super Heroes (Jun 12, 2026) | 892 | 420 | 423 | **462** |
| Star Trek (Oct 30, 2026) | 676 | 258 | 586 | **90** |
| Mystery Booster Commander Edition | 212 | 84 | 84 | **127** |
| Reality Fracture (Sep 18, 2026) | 271 | 122 | 263 | 8 |


  These counts include a few lines of card text my parser took for notes (at least 5 of the first 14 "absent" Star Trek lines), so the real totals are somewhat lower. In our card file only 1 of 273 MSH cards has any ruling, even against today's Scryfall file.
- Gatherer has the missing ones: Cloak and Dagger, Entwined (https://gatherer.wizards.com/MSH/en-us/211/cloak-and-dagger-entwined, opened) shows six rulings dated 6/19/2026.
- Samples read: Glava, Five-Advents Mage (MBC): "If the number of targets a spell or activated ability has is dependent on the value of X, those targets are chosen during the casting of that spell ... Changing the value of X later with Glava's ability won't affect the number of targets that spell has." The City on the Edge of Forever (TRK): "Once there are no permanents with the ability "Permanents can't phase in" on the battlefield ..."
- **Use**: refresh with `scripts/new-set.sh`, then take the MSH/TRK/MBC notes into the rulings batches from Wizards' pages or Gatherer. `ruling!` finds only Scryfall's texts, so these need their own citation macro or wording. Effort: the refresh is routine; then about 680 texts to test, many of them template notes our tests already cover on other cards. Noise: low.

## 2. Wizards' rules people on Bluesky (the best find for open questions)

- Accounts (profiles opened): **wotcjess.bsky.social**, Jess Dunks, "Magic's Game Rules Architect. I lead the team that updates Magic's big book of rules"; **raginglevine.com**, Eric Levine, "Game Rules Manager"; **wotcmatt.bsky.social**, Matt Tabak, former rules manager, now "Principal Game Experience Designer". They tag official answers `#WotCstaff`.
- Fetched whole through Bluesky's public API, no account: `https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed?actor=wotcjess.bsky.social&limit=100&filter=posts_with_replies`. Dunks 195 posts since 2026-01-14, Levine 172 since 2023-09, Tabak 2,854 since 2023-07; each reply comes with the question it answers. `D-dl/soc/feed-*.json` (user handles inside: keep in the scratchpad).
- Tagged replies: Dunks 95, Levine 29, Tabak 488. In random samples I judged about 21 of 25, 4 of 20 and 28 of 45 to be testable statements about play: **about 390** (*estimate*), plus untagged ones.
- **Terms**: bsky.app/robots.txt: "By default, may crawl anything on this domain", and it points bulk users to the API. The posts are their authors': cite link and date, quote at most a sentence, don't commit the feed.
- **Trust**: the best there is after published documents, but written off the cuff. They say so ("Off the top of my head", "One of these answers is probably wrong"), and Tabak isn't on the rules team now. Treat as strong evidence for a reading, not as a ruling.
- **It already speaks to our register.** Found in one keyword pass (75 hits); links are `https://bsky.app/profile/<handle>/post/<id>`:

| Date, who, post | Says | Touches |
|---|---|---|
| Aug 2, 2026, Dunks, 3ms4ptrpyuc2d | Tempt with Bunnies: "It isn't "draw N cards, then create N tokens," it's "draw a card and create a token N times." ... it must be a sequence." | the tempting-offers question (`tempting-offers-dec23.md`, "together, about 90%") |
| Aug 2, Dunks, 3ms4skozol22d | Tempt with Reflections: "Off the top of my head, that looks like it should be a simultaneous event." | same; supports "together" when there is a single action |
| Aug 3, Dunks, 3ms5jxooz7226 | asked whether this changes an earlier answer: "One of these answers is probably wrong." | same: not final |
| Jun 27-28, 2025, Tabak, 3lsmaq6bfmk22, 3lsmaq6hrps22, 3lso7qawu3c2w | Kalitas and Thalia: exile and create happen "sequentially, just like everything else", though "still part of the same event", with the replacement applied before anything happens | the Kalitas entry (`replacement-prevention.md`, line 526 on: "All of it is one event", decided by the rules). Partly for it, partly against: **re-read this entry** |
| Mar 24 and 27, 2026, Dunks, 3mht4on325k2w, 3mi3d7gof3s2a | Reanimated Clone under Containment Priest: Clone's effect first (616.1c). That it would then be exiled as a copy "certainly shouldn't be the case" and may need a rules update | copies, entering replaced by exile |
| Apr 24, 2026, Dunks, 3mkb7xjsr6c2j | Gorma doesn't count devoured creatures: "they aren't actually sacrificed until the moment the creature enters" | agrees with the entry at line 251 (entries worked out before anything moves) |
| Feb 21, 2026, Dunks, 3mfdd6vejtk24 | "you may instead do Y" when Y is impossible: "Impossible actions should be impossible all the time" (a gap they mean to fix) | dredge, Archmage Ascension with Stranglehold; I found no entry naming them |
| Jan 22, 2026, Dunks, 3mczprg3rds2m | Academy Manufactor may be applied before Esix; 616.1c isn't about creating a token that is already a copy | token replacement order; no entry names Esix |
| Jun 23, 2026, Tabak, 3mowdjupbgs2t, 3mowdnvozdc2t | cumulative upkeep's coin flips are one event ("the cost becomes "flip three coins""); Mutalith Vortex Beast's flips are simultaneous | coin flips, costs paid once per age counter |
| Jun 22, 2026, Dunks, 3movr3dxyg22e | Dralnu's Crusade + Opalescence + Conspiracy (Goblin): always a black Goblin Zombie, by dependency | layers |

- **Use**: (a) search the three feeds for every provisional entry's cards and words, one session; (b) turn the testable answers into tests like RulesGuru's, about four batches of 100; (c) re-read the feeds monthly. Noise: jokes, templating talk, answers a later CR overtook.

## 3. Magic Online patch notes

- https://www.mtgo.com/news/mtgoMMDDYY (by Sep 2025; to Mar 2025 at least, `mtgo-blog-...`), archive by month at `/archive/YYYY/MM`: 378 articles from 2022 (43), 2023 (71), 2024 (100), 2025 (86) and 2026 (78), most weeks' "Weekly Announcements" with a **PATCH NOTES / Card Fixes** section. Plain HTML, no account, no robots.txt (404). Made by Daybreak Games under Wizards' licence.
- **Measured**: every fourth weekly post, Sep 23, 2025 to Dec 15, 2026: 17 posts, 15 with patch notes, about 66 entries, **29 stating a testable rules behaviour (44%)**; about 8 more name a situation that crashed or reset the game, useful as scenarios. Older posts are thinner: about 5 testable in 6 posts of 2022-2024. *Estimate*: 66 weekly posts since mid-Sep 2025 x 1.7 = about 110, plus about 135 before: **about 250**.
- **Ten real examples** (opened):
  1. "If Dress Down is cast in response to a creature spell containing an as-enters replacement effect (Phyrexian Metamorph, Arcbound Ravager, etc), that as-enters effect correctly won't occur." (Mar 11, 2026)
  2. "Consign to Memory will correctly be able to counter delayed triggered abilities such as from Chance for Glory." (Oct 21, 2026)
  3. "Basic lands chosen by the attacking player while resolving Settle the Wreckage will correctly enter tapped." (Oct 21, 2026)
  4. "Emperor of Bones will not reanimate creatures exiled with Agatha's Soul Cauldron." (Sep 23, 2026)
  5. "When controlling an opponent's turn, activating Karn, the Great Creator's -2 ability or using other effects to access the sideboard will correctly fail to do so." (Jul 2026)
  6. "Rain of Riches, Alchemist's Talent, and other abilities caring about mana from a Treasure being spent will correctly ignore mana from other artifact sources." (Jul 1, 2026)
  7. "Library of Leng's replacement will correctly not apply to cards discarded as part of a cost (cycling, etc)." (Dec 17, 2025)
  8. "Hallowed Moonlight and Mistcaller will correctly keep Living End & Living Death from returning creatures to the battlefield." (Sep 23, 2025)
  9. "City of Traitors will correctly be sacrificed if the land side of a double-faced card is played." (Sep 23, 2025)
  10. "Gonti's Machinations will correctly trigger when its controller pays life to play a shockland untapped." (Mar 27, 2024)
- **What it adds**: every entry is an interaction a professional implementation got wrong, so a likely place for our own bugs. By a rough check (a test file naming both cards of the entry), examples 1, 3, 5 and 6 may be covered already, and **2, 4, 7, 8, 9 and 10 have no test file naming both sides**.
- **Terms** (Daybreak's, opened): personal, non-commercial use of its games; no bulk-reading ban found that covers reading the news pages ("scrape" appears only for viruses and hostile programs). State the facts in our own words with the link.
- **Noise**: interface entries (half), "will function as intended" without saying how. An MTGO entry can itself be wrong, so derive each from the CR first.
- **Effort**: fetch about 280 posts (about 15 minutes at 3 s each), filter, then about 250 tests in 2-3 batches.
- Not readable: help.mtgo.com with its "Top Known Issues" (403), forums.mtgo.com (robots.txt: `Disallow: /`). Build notes from before Daybreak (2022): Wizards' site keeps almost nothing (https://magic.wizards.com/en/news/making-magic/beta-goes-2013-03-13 opened: it refers to a forum thread that is gone).

## 4. Academy Ruins (CR history)

- https://api.academyruins.com (documentation at /openapi.json, opened): `/diff/cr?old=MSH&new=HOB` (every changed rule of a release, old and new text; the newest, FRA to TRK, has 58 changes and 242 moves), and **`/cr/trace/605.1a`**: that rule's edits, here MSH-HOB, GRN-RNA, C17-XLN, DTK-ORI, each with both texts. `/file/cr/{set}` gives the CR of a set.
- Run by lunakv; code AGPL-3.0; robots.txt disallows nothing. The text is Wizards'. We'd only read it.
- **Use**: dates a rule change in one request, where a worker now compares archived files. It decides whether a RulesGuru, forum or Bluesky answer or a ruling predates a change. It could date-check all rulings against the edits of the rules they rest on, but that mapping is ours to make. Add it to `worker.md`.

## 5. Penny Dreadful's bug list

- https://pennydreadfulmagic.com/bugs/ (opened once, 229 kB): **301 current Magic Online bugs**: 116 "Disadvantageous", 106 "Advantageous", 33 "Graphical", 17 unclassified, 25 game-breaking, 4 others; 219 link to issues of the repository `PennyDreadfulMTG/modo-bugs`. About 220 state a wrong rules behaviour, so the opposite is a test (*estimate*).
- Samples: "Cards like Lake of the Dead sacrifice less lands if multiple enter at the same time"; "Szadek, Lord of Secrets won't deal any damage at all nor get its replacement effect when a "Damage can't be prevented" ability is active"; "If you control Platinum Emperion you cannot even pay 0 life for costs".
- **Its robots.txt refuses ClaudeBot, anthropic-ai and Claude-Web**; I read that after the one fetch and stopped. Use the GitHub repository instead. Licence not seen. Players' reports: the claimed rule must be derived from the CR.

## 6. MTG Arena patch notes and known issues

- The support site's sitemap (opened) lists **90 patch notes, 2024.35.00 to 2026.66.20**, and a Known Issues List. The article I requested answers curl with **403**, a bot check. I didn't go round it, nor through another tool.
- As the search tool shows them, the "Gameplay" sections are exactly what we'd want (at least 20 distinct testable entries in about 10 notes): "Spells copied by Taigam, Master Opportunist weren't triggering "becomes the target of a spell" abilities. Now they trigger as intended." (2025); "Bloom Tender's ability now works correctly when Cryptolith Rite is in play, rather than being replaced." (2025.47.00); "The second ability on Mistrise Village no longer protects spells already on the stack." (2025.49.00); face-down permanents improperly triggering exalted (2025.52); "sacrifice the copy" end-step triggers pointing at the copied object (2024.44.00); Dawn of a New Age not sacrificed when it had no counters left (2026.60.0).
- Other copies: magic.wizards.com has 8 Arena "release notes" (2021-2023; 3 opened): presentation, no fixes. Steam's news API (opened, 71 items) has none. draftsim.com and mtgazone.com mirror old notes, but their robots.txt refuses `anthropic-ai` and `Claude-Web` (I had fetched one mtgazone page along with its robots.txt; not used).
- **Verdict**: valuable, about 200+ testable entries if the sample holds (*a guess*). If the user opens the 90 pages in a browser and saves them, use them like source 3.

## 7. Update bulletins, CR and Oracle change notes

- In Wizards' sitemap: 26 update bulletins (Journey into Nyx 2014, Kaladesh 2016, then 2021 to Star Trek, Nov 6, 2026) and 27 "Comprehensive Rules Changes" / "Oracle Changes" pages (2019-2023). The bulletins of 2010-2013 I tried under their old links are 404 on the site; the project already reads them in `maxmakesmagic/ormos` (to 2022).
- They state **intent**: Reality Fracture (Sep 21, 2026): "Only one mana is necessary" (Generator Servant, Arena of Glory); Sylvan Primordial's Forests enter simultaneously. The Hobbit (Aug 10, 2026) lists the ten cards that lost their mana ability (Chromatic Sphere, Selvala, Millikin, the Eggs ...). Star Trek: Werewolf Pack Leader's new text.
- **Cheap check**: the 2026 Oracle changes made after our card file (Sep 24), i.e. Werewolf Pack Leader's. A data refresh covers it.
- yawgatog.com (opened, no robots limits) has side-by-side CR changes and Oracle changes for every set from Ravnica (2005) to Ixalan (2017): **the only readable list of old Oracle wordings I found**, useful to call a ruling "outdated" with a date. No licence stated; read only.

## 8. What the release notes have that the rulings don't (measured)

98 set release notes are on magic.wizards.com, Theros (Sep 2013) to Star Trek (some cover two products). Older set FAQs aren't on the site; I found only scattered copies (a forum, Scribd; by search).

| | The Hobbit (Jun-Aug 2026) | Kaladesh (Sep 2016) | Secrets of Strixhaven (Apr 2026) |
|---|---|---|---|
| Statements parsed (words) | 221 (8,173) | 431 (12,248, some card text) | 654 (23,240) |
| Card notes the rulings have word for word (or nearly) | 179 of 179 | 260 same, 43 near | 591 same, 8 near of 602 |
| Card notes really absent | **0** | **about 6** | **1** (Archmage Emeritus with paradigm copies) |
| General notes absent | 11: legality, flavour, definitions; **0 testable** beyond the CR | 34: mostly legality, story, CR quotations; about 3 testable, all in the CR | 15: same kind |
| Notes filed under another card in our data | 0 | 0 (7 flagged, all from decks' cards my parser missed or reworded template notes) | not checked |

- Method: each paragraph normalized and compared with all 78,948 rulings (exact, then word-level similarity); the leftovers read by hand (HOB, KLD).
- The general sections' mechanic notes are copied onto each card's rulings; only definitions and legality stay behind.
- **Kaladesh differs in wording, not substance**: Scryfall's texts were updated ("is countered" to "doesn't resolve", "converted mana cost" to "mana value"). Absent today: Consulate Surveillance's planeswalker redirection (a rule since removed); negative power for Electrostatic Pummeler and Cultivator of Blades ("if Electrostatic Pummeler's power is -2, its last ability gives it -2/-2", true in 2016 and **outdated**: 107.1b's exception for effects that modify power and toughness is in the CR of 2017-04-28 and gone from that of 2017-07-08; its Chameleon Colossus example now says the opposite); Ghirapur Guide after blocks; Eager Construct's order.
- **Verdict**: a sweep of old release notes would find almost nothing: 0 to 6 notes a set, some withdrawn on purpose. Their real use is the one they already have: showing the original words of a ruling that looks miscopied. The exception is the sets whose rulings are missing altogether (section 1).

## 9-16. The rest, briefly

- **CR archive** (https://rulesguru.org/archive/, opened): `cr-archives.tar.gz`, about 125 versions from 1997-03-24 (Fifth Edition) to 2025-07-24, plus one marked current, named by date and set; also 30.8 MB of MTRs, 11.6 MB of IPGs, and a collection of older rulebooks. The site's question terms ("any non-commercial purpose so long as proper attribution is provided") aren't stated for this folder. Reaches further back than most needs; the 1999 text dates the pre-2003 rulings.
- **Magic Rules Blog** (Sep 21 and Nov 19, 2026, opened): the second article confirms the new mana-ability test "looks only at the text on the card itself and doesn't take replacement effects or other variables into account", and that a card drawn while casting is face down, so an Elvish Spirit Guide drawn with Selvala can't pay (under the old rule). The team plans to answer readers' questions there: **a place to send ours**.
- **mtg.wiki changes page** (opened; "CC BY-NC-SA 4.0"): a list by set with footnotes; players' summary.
- **Arena bug forum** (feedback.wizards.com, opened): the top gameplay reports are connection and freeze complaints; Wizards marks almost none.
- **IPG** (Sep 23, 2024 edition, opened): examples are player errors ("A player casts Wrath of God for 3W"). **MTR**: about 15 examples, all prizes, seating and drafts.
- **"Official Rulings"** (blogs.magicjudges.org/rules/official-rulings/, opened): Cavern of Souls, Inkmoth Nexus, detrimental triggers, loops; last updated Jul 17, 2018; tournament policy. The planned "much more comprehensive list" (JudgeApps project 264) holds no list.
- **Gatherer** (opened for Homicide Investigator and Cloak and Dagger): Homicide Investigator's wrong ruling is still there today, so that discrepancy is Wizards', not Scryfall's. robots.txt allows everything but /random-card.
- **MTGRULES-L**: its host (oracle.wizards.com) doesn't answer; no archive found in one search. **X/Twitter** (Tabak, Shiffrin, Dunks before 2026): no archive found. "tabaks" on Tumblr is someone else.

## Wizards' terms

- Terms (https://company.wizards.com/en/legal/terms, opened): "a limited, personal, non-exclusive ... license to use the Websites and Services solely for your individual and non-commercial use"; users may not "Use any **unauthorized** means, process, or software that accesses, collects, reads ... data scrapes, including without limitation, agents, robots, scripts, or spiders". magic.wizards.com's robots.txt disallows nothing and lists the sitemaps.
- Fan Content Policy (opened): free, unofficial content is allowed, but "does not include the verbatim copying and reposting of Wizards' IP".
- **So**: read page by page at a slow pace, as the project does; don't commit whole release notes or patch notes to the public repository; describe and cite. Whether a one-off fetch of about 100 pages is "authorized" is unclear: a decision for the user. For section 1 only four pages are needed (all already in `D-dl/rn/`).

## Repositories worth adding (not opened)

- `PennyDreadfulMTG/modo-bugs`: Magic Online bugs as issues, the source of the 301 above, with closed ones too. Known from the links on its website.
- `lunakv/academyruins-api`: named in the API's documentation (AGPL-3.0); may hold the parsed CRs and diffs.
- `maxmakesmagic/ormos` and `pit142857/mtg-cr`: already used by the project; ormos also has Wizards' old Magic Online columns (not checked for bug lists).

## Order I'd take them

1. Refresh the data and add the MSH, TRK and MBC notes. 2. Search the three Bluesky feeds for the provisional entries, starting with the tempting offers and Kalitas. 3. Magic Online's card fixes as tests. 4. `/cr/trace` into `worker.md`. 5. Ask the user about saving the Arena pages, and add `modo-bugs`.
