Plan: find user-facing text with task names / 'plan row' / private names in src/distance.rs and doc comments; strip them; add tools/check_user_text.py with self-test; wire into tools/gate.sh; run focused tests only (not whole gate).
Next: read AGENTS.md, grep for words.
- wrote tools/check_user_text.py; running it to list hits
- applied header/checklist fixes; checker dict emptied
- gate step added; running check_pages + cargo check
- cargo check ok; distance test run; committing
- last: committing; ~10 min used
