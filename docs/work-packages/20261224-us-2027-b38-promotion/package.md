# Promote B3.8 in the US 2027 explorer

Status: SCAFFOLDED · 24 December 2026

The operator chose B3.8 as the provisional primary explorer model and
requested regional normals and preservation of B3.1 and B3.2. Use
research/us-2027-b38-promotion from d2640db on the B3.9 stack. Main
329953b lacks these dependencies. Keep generator defaults and legacy
collections unchanged. No hosting, independent claim or reserved access.

Follow the [plan](../../exec-plans/20261224-us-2027-b38-promotion.md)
and [snapshot rules](../../specifications/SPEC-US-2027-B6.md#b38-promotion).
Calendar preflight reproduced the [receipt](../20261224-us-2027-b5a-b6/artifacts/preflight.json)
before science. The 10,958-label Gregorian 1991–2020 axis retains leap
days. A10 Daymet omits eight December 31 dates, leaving 10,950 days
and 10,942 consecutive pairs. Require complete native months before
intersection. No pairs over gaps. Boundary and missing-day fixtures
passed. B3 masks and threshold tests remain in force.
