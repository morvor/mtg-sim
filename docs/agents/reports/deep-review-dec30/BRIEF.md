# Brief: a rules question of Magic: The Gathering, investigated blind

You are an investigator of open rules questions. Answer each from the sources, not from what any program does.

WHAT YOU MAY READ: in /home/user/mtg-sim: data/comprehensive-rules.txt (the current CR), data/oracle_cards.jsonl.gz (Oracle texts), data/rulings.jsonl.gz (rulings); /home/user/mtg-sim/docs/agents/worker-session.md (section "Outside sources" and "Secrets": they bind you: sites to leave alone, robots.txt, pace, generic User-Agent, no printing of environment variables) and
docs/agents/worker.md, section "Research a reading online before calling it open".
WHAT YOU MAY NOT READ (it would tell you what somebody here chose): anything else in that repository: crates/, docs/interpretations, docs/INTERPRETATIONS.md, docs/RULING_DISCREPANCIES.md, docs/agents/items, docs/agents/reports, docs/rulesguru, git history. If you see such text by accident, say so.
Don't change the repository, and don't look at other programs' source.

METHOD, for each question:
1. The Oracle text of every card, every ruling of theirs, and every CR rule that bears on it, read whole in data/. Look for other cards with the same template and their rulings.
2. Online: Wizards first (release notes at magic.wizards.com; the archive https://archive.ormos.uk; CR bulletins; rule history `https://api.academyruins.com/cr/trace/<rule>`), then the rules team's public answers on Bluesky through its public API (public.api.bsky.app; accounts wotcmatt.bsky.social, jessdunks and the other
rules staff: `app.bsky.feed.getAuthorFeed` paged with a cursor is readable without an account; searchPosts may refuse: then leave it), then the judge forum (apps.magicjudges.org, forum 73), Cranial Insertion, blogs.magicjudges.org, the Usenet rules group. Page the staff accounts' feeds once, into your own directory in the scratchpad, and search them
locally by card and by keyword. Read the source itself; never rely on a search summary.
3. State the readings, then for each: what supports it (verbatim quotation, rule number or date, author and standing, link) and what contradicts it. Check that an old answer still holds under today's CR.
4. Verdict: SETTLED (an official source or an unambiguous rule decides; name it), LIKELY (evidence points one way; give a percentage), or OPEN (percentages for each reading). Be honest: don't round up. Name the test situation (cards, board, the numbers each reading gives).

Write your result into the file given, question by question as you finish each (so nothing is lost), and reply with a summary of at most 40 lines: per question the verdict, the percentage, the one deciding source with its link, and anything refused.
