---
section: contributors
---
- A fixed set of simulated runs plays a build in three modes and compares it
  with a saved baseline. `node tools/bench.js` plays the set, tries a setting
  before any code exists, and finds where two builds first send the arrow to
  different places. A new workflow writes the table to a pull request's run
  summary. See `docs/BENCH.md`.
