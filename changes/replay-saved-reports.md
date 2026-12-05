---
section: contributors
---
- `node tools/replay-fixtures.js` plays every saved routing report that holds a
  start as a simulator start, and the routing check on a pull request now
  fails when one of those plays is stuck, breaks a scenario rule or turns the
  arrow back twice. The scenario kit has the events `next`, `prev` and `zone`,
  the rule `picked-step-holds`, and a docs test that keeps `docs/SCENARIOS.md`
  in step with its rules and events.
