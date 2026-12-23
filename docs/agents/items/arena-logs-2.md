# arena-logs-2: compare with more MTG Arena logs

Read docs/agents/reports/arena-logs-1.md (the tool `arena-replay`, what it found, its "next" list). The user has since allowed `api.scryfall.com` and `data.scryfall.io` (Dec 22), so the first blocker is gone.
1. Build the per-printing card-id map from Scryfall's bulk data (`default_cards`: `arena_id`; the list's download field is `jsonl_download_uri`) as a `--grp-map` TSV made by a script, not committed if large; report unmapped
   ids per set. Send a generic User-Agent and at most one request at a time.
2. Re-run every log of arena-logs-1 with it; triage every disagreement (our bug with a regression test, the harness, a known Arena difference).
3. Look for more public logs whose licence allows this use, on hosts this environment allows. Commit no raw logs, no player names or ids. If a host is blocked, list it and go on.
4. Streaming reads for logs of several hundred megabytes, if step 3 finds any.
Reviewer at effort max on every classification. Yield row; notify.
