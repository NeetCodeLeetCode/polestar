---
section: contributors
---
- The scenario simulator plays a whole run from level 1 to 60 (`SCENARIO_LEVEL`)
  and puts every second of it in one bucket: walking by goal kind, quest work,
  talks, services, flights, boats, the Hearthstone, level gates. It also counts
  the walking back to places already done and the goals passed on the way and
  left open. `node tools/sim-time.js runs.jsonl` prints the table, and
  `docs/SIM-TIME.md` explains it. Flights, boats and the Hearthstone now use the
  shipped travel data and the travel planner's rules, so the player no longer
  walks a flight's whole path.
