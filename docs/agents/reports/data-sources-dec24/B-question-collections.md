# B. Collections of rules questions with answers

Read December 24, 2026. "Opened" means I read the page or file itself; anything known only from a web search says so. Downloads (about 130 MB) are in
`scratchpad/sources/B-dl/`, the scripts in `scratchpad/sources/B-tools/`.

| # | Collection | Questions | Dates | Licence | Verdict |
|---|---|---|---|---|---|
| 1 | Name the Rule set quizzes (judge blog) | 110 in 5 quizzes | Oct 2025 – Apr 2026 | none stated; copyright theirs | **Use now, first** |
| 2 | "No Mercy" 1–4 (judge blog, Judging FtW) | 64, and 836 in the blog's other posts | May 2014 – Jul 2019 | none stated | **Use now** |
| 3 | Board & Card Games Stack Exchange data dump | 5,237 tagged; 2,710 with an answer citing a rule; 1,279 of those quote only current rule text | 2010 – Sep 2026 | CC BY-SA 4.0 (3.0/2.5 for older) | **Use now, the large one** |
| 4 | Judge forum, Rules Q&A | 994 topics, about 790 answered | Dec 2012 – Aug 2026 | "All rights reserved"; ask before re-use | **Use now** (read and cite) |
| 5 | Cranial Insertion archive | about 21,000 in 1,055 weekly columns | Mar 2005 – Jul 2025 | none stated | **Trial**: 2020–2025 first |
| 6 | Ask a Magic Judge (Tumblr) | 19,785 posts, about three quarters rules | 2013 – Jul 2024 | none stated | Trial, after 1–5 |
| 7 | Rules Tips blog | 1,609 posts, 233 of them tournament rules | 2010 – 2019, 4 later | none stated | Trial, low priority |
| 8 | Judge Booth question bank | "over 280" in 2015 (search only) | 2012 – 2019 or later | not known | Trial: needs the GitHub repository |
| 9 | r/mtgrules on Hugging Face | 12,834 | Sep 2019 – Dec 2022 | marked CC BY-SA 4.0 by the uploader | Only as a source of situations |
| 10 | Perplexing Chimera puzzles | 50 puzzles with 50 solutions | Dec 2014 – Apr 2015 | none stated | Trial, small: scripted whole turns |
| 11 | Other puzzle collections (Possibility Storm, CoolStuffInc) | hundreds | 2015 – now | – | No: blocked, or solutions paid |
| 12 | Usenet rules newsgroup | 52 MB zipped | 1990s – 2000s | posters' copyright | No, except single lookups |
| 13 | Knowledge Pool | 797 posts | to Oct 2019 | none stated | No: tournament policy |
| 14 | Saturday School, Ask Wizards | 2 columns found | 2002, 2004 | Wizards | No: mostly gone, too old |
| 15 | Other Hugging Face sets | 80,012; 144,786; 23,097; ... | 2023 – 2024 | mixed | No: rulings and rules rewritten by a language model |
| 16 | JudgeApps exams and practice exams | – | current | login; exam content confidential | No |

## Terms common to nearly all of them

Only Stack Exchange has a licence that lets us copy. For the rest, do as the RulesGuru item does: describe the situation in our own words, cite the link and
date, commit no question or answer text. Facts (which cards, what happens) are what we need, not the wording. Stack Exchange text could be copied with
attribution but is share-alike, so it shouldn't go into MIT files either: same rule, plus a link to the question.

A judge's answer is not official, except where a NetRep signed it (source 4). The CR in `data/`, the Oracle texts and the rulings win.

## How much is new

- **Against our own tests.** Of the 1,901 Stack Exchange questions (of the 2,710) that name two or more cards, only 330 have *any pair* of their cards together in one of
  our 36,684 engine tests, and 46 have all of them. Rough: it counts cards named in the answers too, and says nothing of the same rule tested with other cards.
- **Against card rulings.** In 242 of the 2,710 (9%) an answer quotes a ruling of one of the question's cards. I read 14 at random, without looking up their cards' rulings: most
  looked like interactions of cards, not questions about one (controlled creature given mutate, an equipment-creature equipping itself, two "enters" replacement effects on simultaneous copies).
- **Against RulesGuru: not measured.** Its questions are being fetched by rulesguru-1, and its terms ask for one fetch. Once that index exists, compare card sets
  (`B-dl/se-cards.json` has them per Stack Exchange question). RulesGuru has 1,487 questions, so most of a 2,700-question set can't be in it one for one.

## 1. Name the Rule set quizzes: use now, first

- **What**: 5 posts by Simon Matthee, multiple choice in the style of judge tests, with the right answer and a worked explanation that cites the CR rule at each step.
  Spider-Man 25 questions, Avatar 19, Lorwyn Eclipsed 24, Turtles 20, Secrets of Strixhaven 22. All five downloaded and counted; I read three questions of the last one.
- **Get it**: `https://blogs.magicjudges.org/nametherule/wp-json/wp/v2/posts?per_page=100&search=quiz` (0.8 MB, no account; robots.txt allows it).
  Pages: [SPM](https://blogs.magicjudges.org/nametherule/rules-quiz-spm/) (2025-10-01), [TLA](https://blogs.magicjudges.org/nametherule/rules-quiz-tla/) (2025-11-20),
  [ECL](https://blogs.magicjudges.org/nametherule/rules-quiz-ecl/) (2026-01-23), [TMT](https://blogs.magicjudges.org/nametherule/rules-quiz-tmt/) (2026-03-04),
  [SOS](https://blogs.magicjudges.org/nametherule/rules-quiz-sos/) (2026-04-29). No quiz found for later sets.
- **Sample (SOS, last question)**: a spell chooses two creatures on resolution and uses the difference of their powers; only one creature is left, with power -1. Answer: the
  missing power counts as 0, X = 1, so draw one card and give +1/+1 and trample (cites 608.2d, 609.3, 107.1b, 107.2).
- **Licence**: the site says only "Fan Content permitted under the Fan Content Policy"; no reuse grant.
- **Trust**: high, though one author's work. Dated and kept up ("last reviewed on 2026-04-30"), wrong options given too, which are the mistakes an engine would make.
- **How dated**: hardly. 457 rule citations; 9 distinct numbers no longer exist in our CR (712.18, 506.7e, 715.3d, 712.4c, 712.8f, 722.5, 722.3a–c), so check those for renumbering or change.
- **What it checks**: the newest mechanics and cards (prepare spells, for example), where there are the fewest rulings, old forum answers and RulesGuru questions.
- **How**: one test per question, the answer worked out from the CR first. About one session for all 110. Noise: almost none.
- **Beside it, same blog**: "Unofficial Update Bulletins" and "Potential Amendments" per set, up to [Reality Fracture](https://blogs.magicjudges.org/nametherule/pra-fra/) (2026-12-07).
  They list faults and gaps the author sees in the *current* CR and Oracle texts. Not questions, but a ready list to compare our interpretation register with. Worth its own item.

## 2. "No Mercy" 1–4: use now

- **What**: a yearly collection of the hardest rules questions, each answered with CR citations. Counted in the files: 20 + 20 + 15 + 9 = 64, with 152 citations.
  The contest's own rule: a question names at most three cards and must have "a correct answer which can be determined from the Comprehensive Rules alone".
- **Get it**: [1](https://blogs.magicjudges.org/ftw/2014/12/09/107/) (2014-12-09), [2](https://blogs.magicjudges.org/ftw/2015/12/15/no-mercy-2-2015-12-15/),
  [3](https://blogs.magicjudges.org/ftw/2016/12/17/no-mercy-3/), [4](https://blogs.magicjudges.org/ftw/2017/12/31/no-mercy-4/) (2017-12-31). Under 100 KB of text, no account.
- **Samples read**: Purelace on a Clone spell that then copies a devoid creature (it ends up white); Persuasion, Mind Control and Steal Enchantment in one layer-2 dependency; Sindbad's draw
  replaced by Enduring Renewal; Volrath's Shapeshifter with Clone or Shapesharer on top of the graveyard; Progenitus and Animate Dead.
- **Trust**: judges, for judges; no official review. **How dated**: 7 to 12 years. Rule numbers have moved, and some answers are plainly overtaken: No Mercy 4 redirects
  damage from a player to a planeswalker, which the rules no longer do. Expect a noticeable share of `outdated`.
- **What it checks**: layers, dependency, replacement effects, last known information, with old odd cards that few people ask about. Of the
  64, three have all the cards of the question together in one of our tests today.
- **Effort**: well under a session per two articles.
- **The rest of that blog** (Judging FtW, May 2014 – July 2019) has 836 more questions in the same form with rule citations, mostly in its 20 set digests
  (counted in the files, 1,092 rule citations in all; I read part of one: a Clone copying a cycling creature dies under Abandoned Sarcophagus, so it's exiled, 614.1): `https://blogs.magicjudges.org/ftw/wp-json/wp/v2/posts?per_page=100`, 1.5 MB, 48 posts. Each digest covers one set's mechanics and cards, so more overlap with rulings; a few questions are policy.

## 3. Board & Card Games Stack Exchange data dump: use now, the large one

- **What**: every question, answer, vote and edit. I downloaded and parsed the September 30, 2026 dump. Tagged magic-the-gathering: 5,237 questions (3,628 with an accepted answer,
  577 closed). Most asked 2014–2019; 102 in 2025, 36 in 2026. With an answer scoring 2 or more, an answer citing a CR rule, and not closed: **2,710**.
- **Get it**: `https://archive.org/download/stackexchange_20260930/stackexchange_20260930/boardgames.stackexchange.com.7z`, 47.8 MB, no account. This is a community upload,
  "an unofficial replacement for the now-killed official archive.org release"; the last official one there is April 2, 2024
  (`https://archive.org/download/stackexchange/boardgames.stackexchange.com.7z`, 44.5 MB). The site's own pages forbid robots, so use the dump, not the site.
- **Licence**, from the dump's license.txt: "licensed as a whole under CC BY-SA 4.0"; attribution means naming the site, linking the question, and naming and linking the author.
- **Trust**: judges and experienced players, voted on. Good, not authoritative; errors survive on low-vote questions.
- **How dated, measured**: I compared the rules quoted in the answers with our CR by text (first 120 characters, any rule number):

  | Quoted rule text | Questions |
  |---|---|
  | all of it word for word in our CR | 1,279 (903 of them name two or more cards) |
  | some of it | 710 |
  | none of it | 281 |
  | no rule quoted in a block | 440 |

  By number only half of the 6,096 quotes still match (3,137), by text three quarters (4,564): the rules moved more than they changed. A current quote doesn't prove the answer still holds, and
  a cut or paraphrased quote counts as not current, so 1,279 is a priority list, not a verdict.
- **What it checks**: what players really run into: 702 keywords, 603 triggers, 613 layers, 704, 601, 701, 510, 400 are the most quoted.
- **How**: as RulesGuru: ids in an index with a status, batches of 100 by rule, rules reading before the answer, test before the engine is run. Start with the 1,279
  (`B-dl/se-quote-status.json`, key "all current"; the cards of each in `se-cards.json`), those naming two or more cards first.
- **Noise**: the question is prose, so each needs reading; many are basic (priority, summoning sickness) and will come out `covered`; some ask several things; some are about deck building.
  An index check by card pair and rule first would discard the basic ones cheaply. About 13 batches for the 1,279, 27 for all.

## 4. Judge forum, Rules Q&A: use now

- **What**: 994 topics, 2,102 posts, 50 pages, December 2012 to August 2026, nearly all before 2020. In 8 of the 50 pages sampled, 123 of 155 topics had a reply (79%).
  From about 2013 to 2019 the replies are by moderators signing "Rules NetRep" or "Wizards.Com Boards NetRep" (Nathan Long, Callum Milne, Daniel Kitachewsky, Scott Marshall), the nearest to an official answer here.
- **Get it**: `https://apps.magicjudges.org/forum/73/?page=1` to `50`, then `https://apps.magicjudges.org/forum/topic/<id>/`; about 1,050 pages of 3–4 KB, no account.
  robots.txt closes only /judges/ and /api/. At one request every 3 seconds that is under an hour.
- **Samples read** (8 topics): [requirements and blocking costs](https://apps.magicjudges.org/forum/topic/18698/) (2015-06-01): a creature that costs {2} to block needn't block the creature that
  must be blocked, but if it blocks at all it must block that one. [Sylvan Library and dredge](https://apps.magicjudges.org/forum/topic/18441/) (2015-05-19) is answered by quoting the card's ruling.
- **Terms**: "All rights reserved"; "Prior to any re-use of content, you should identify and gain permission from the original author." So read, reword, link; never copy.
- **Overlap**: we already look questions up here one at a time; nobody has gone through it whole. Some answers restate rulings (2 of the 6 answered ones I read leaned on a ruling or a rules manager's post).
- **How dated**: no year since 2019 has many answers; same check as source 3. **Effort**: about 8 batches of 100. The forum's policy sections are not for us.

## 5. Cranial Insertion: trial, newest first

- **What**: a weekly column by judges, 1,055 columns counted from the archive's year pages (52 a year), first March 2005, last July 14, 2025 ("indefinite hiatus"). In 21 columns, one drawn at random per year,
  an average of 20 questions: **about 21,000**, the largest collection written by judges.
- **Get it**: `https://www.cranial-insertion.com/archive?year=2005` to `2025` lists them (ids already in `B-dl/ciy-*.html`), then `/article/<id>`, English version; about 1,060 pages, no account; the site has no robots.txt.
  Format: "Q:" and "A:" paragraphs, easy to split.
- **Terms**: none about reuse; the member terms only forbid posting judge exam content.
- **Trust**: judges, but its FAQ says "we do make errors", "Older articles may contain outdated answers", and "answers may leave out corner cases".
- **How dated**: answers seldom cite a rule (0 or 1 citations in 18 of the 21 columns sampled), so staleness can't be measured by text as in source 3. Every column over two years old carries a warning.
- **Overlap**: high with rulings for the prerelease columns, which answer what the release notes answer; mostly one card and one rule. New material per question is much lower than in 1–4.
- **Trial**: the 288 columns of 2020–2025 (about 5,800 questions); take 5 columns, see how many end up neither covered by a ruling nor by a test, then decide. The year-end quizzes are the denser ones.

## 6. Ask a Magic Judge (Tumblr): trial, after the others

19,785 posts by one judge (then level 3) from 2013 to "The End", July 1, 2024. `https://magicjudge.tumblr.com/api/read/json?num=50&start=0` lists them with no account (its robots.txt answered "Rate limit exceeded" once; the
listing worked later at a slow pace; stop if it refuses). I read 21 posts at 7 points: 16 were rules questions, the rest tournaments and personal matters, which must be skipped unread where possible. Answers
are one or two lines, correct as far as I could tell, without rules cited: for example, a creature under a Threaten effect that phases out phases in under its owner's control
([July 17, 2023](https://magicjudge.tumblr.com/post/723125149543563264)). Good as an index of situations people ask about, weak as proof. The posts from 2020 on are the ones worth trying.

## 7. Rules Tips blog: low priority

1,609 posts, all fetched (`https://blogs.magicjudges.org/rulestips/wp-json/wp/v2/posts?per_page=100&page=1..17`): 1,575 from 2010–2018, 30 in 2019 and 4 since. 16 cite a CR rule. Categories are useful for sorting (triggered abilities 513,
resolving spells 441, replacement effects 143, layers 14, tournament rules 233); some posts are translations. One tip per post, usually one card and close to its ruling: large overlap with the rulings we already test.
The three posts on Tishana's Tidebinder (2024–2026) are worth reading now.

## 8. Judge Booth

Questions in several languages, sorted by difficulty, which judges used at events. `booth.magicjudges.org` no longer resolves. A 2015 post on its blog says "over 280 questions" (as a search quoted it).
The code is at **bra1n/judgebooth** on GitHub (from a search, not opened): for the coordinator to add if the questions are in it. Check its licence first.

## 9. r/mtgrules on Hugging Face (Javier-Jimenez99/reddit-mtgrules-qa)

12,834 question and answer pairs, 6 MB, no account, "answers with at least 1 upvote ... the highest vote count was selected". I read 15. The questions are rich Commander interactions with card names in
[[brackets]], so they sort easily; the answers are by anyone. One simply asks "Is there a question here?". The CC BY-SA label is the uploader's, not Reddit's or the authors'. The answers can't be an oracle. Use, if at all: draw
card combinations from the questions for the engine to run, and look closely where it disagrees with a well-voted answer.

## 10–11. Puzzles

A puzzle is a full board plus one winning line, so its solution can be replayed as one long scripted turn: every step must be legal and the win must happen. That tests the engine over many steps, with the solution's text giving the state after each.
It can't show that a losing alternative really loses, and none was written as a rules test.

- **Perplexing Chimera** (opened): puzzles 1–50 with written solutions, all on [the site](https://perplexingchimera.com/) (105 posts, `/wp-json/wp/v2/posts`, no account). Number 50's solution is a dozen numbered steps
  with graveyard contents after each. No licence stated. A trial of 5 would show what a script costs.
- **What the Cat Dragged In** (its continuation to puzzle 300, on CoolStuffInc): the page answers automated reads with an empty challenge. Not pursued.
- **Possibility Storm**: possibilitystorm.com shows a bot check, MTGGoldfish refuses (403); the StarCityGames pages open, but the puzzle is a picture and the solution is in a newsletter, older ones for paying supporters. No.
- *Magic: The Puzzling* (1996, and The Duelist) is on 1990s rules (search only). No.

## 12–16. Not worth it

- **Usenet** `rec.games.trading-cards.magic.rules`: an archive exists (`https://archive.org/details/usenet-rec`, 52 MB zipped; listing opened, file not). Written for rules since replaced (mana burn, damage on the stack). Keep it for looking up one question.
- **Knowledge Pool**: opened; every category is an infraction or a policy matter, and many posts are translations. Out of scope for the engine.
- **Saturday School**: #85 (July 3, 2004) opened: about ten letters, with mana burn in the answers. The sitemap has two of them, and eight guessed addresses gave 404. **Ask Wizards**: no page found. The Internet Archive's Wayback Machine is closed to this session.
- **Hugging Face**: jakeboggs/MTG-Eval (80,012 rows) is, in its own words, "synthetic question-answer pairs" from card texts, rulings and Commander Spellbook; Javier-Jimenez99's 10K–145K sets merge the others;
  TrevorJS/mtg-rules-qa (23,097) asks what a rule's text says, about the 2023 rules; FringeFields/MTG-Rules-QA has 54 rows of definitions; RiverTest's sets contain invented mechanics (search only). All repeat sources we have, with errors added. They are also made for training models, which we don't do. No Kaggle set turned up.
- **JudgeApps exams**: the exam page asks for a login, and judge organisations treat exam questions as confidential. Never use them, even where a copy turns up. Name the Rule's quizzes are the open substitute.
- **StarCityGames "Ask the Judge"** (2000s): the articles open, but the listing needs a login, so it can't be enumerated; too old in any case.

## Suggested order

1. Name the Rule's five quizzes (110) and No Mercy (64): one work item, the highest yield for each question read. Then Judging FtW's other 836.
2. Fetch the judge forum once (about 1,050 pages), triage by title, batches of 100.
3. Stack Exchange, the 1,279 with current rule text, those with two or more cards first; share RulesGuru's index format (`source<TAB>id<TAB>status<TAB>test<TAB>note`) and one citation macro with a source name, not a macro per site.
4. Compare the "Potential Amendments" posts with the interpretation register.
5. Five Cranial Insertion columns from 2024–2025 as a trial, then decide.
