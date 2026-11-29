## Scorecard

Time to the target level of each fork mode against upstream next, and of the fork against itself. Below +0.0% is faster. A scenario is the median of its seeds; a row is the median of the scenarios.

| Comparison | Scenarios | Median | Fresh | Deep (XP) | Returning | Faster | Slower | Yards | Back-walk |
|---|---|---|---|---|---|---|---|---|---|
| Fork defaults against upstream | 16 | -0.5% | +0.0% | +0.0% | -16.0% | 8 | 0 | -21.0% | -36.6% |
| Fork Fastest XP against upstream | 16 | -4.5% | -1.9% | -2.6% | -19.6% | 13 | 2 | -24.7% | -38.6% |
| Fork Fastest XP with Live order against upstream | 16 | -4.8% | -2.6% | -2.6% | -19.7% | 13 | 2 | -25.0% | -39.4% |
| Fork with every switch off against upstream (the two must match) | 16 | +0.0% | +0.0% | +0.0% | -13.1% | 3 | 1 | -17.8% | -24.7% |

Upstream is the pinned commit of fitzforge/polestar next that the fork last merged (tests/fixtures/bench/upstream.txt). It plays with the fork's player and test code, so the only difference is the addon. Upstream has one mode: Fastest XP, the step reorder and Live order are the fork's.
