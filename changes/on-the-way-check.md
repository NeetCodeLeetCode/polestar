---
section: contributors
---
- The stop planner now gives each nearby line its cheapest leg of its own, and
  the Engine marks each shown line "now", "later" or "off" the route, with
  Take nearby objectives on or off. The routing report counts them, and the
  scenario rule `on-the-way-agrees` checks that the arrow never holds a line
  the list calls off the route.
