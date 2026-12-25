"""Describe range limits for A4c without altering the frozen fit."""

import json
from acquire import BASE
from review import load

records = []
for phase in ("dev", "fish"):
    fits = load(phase, "0")
    validation = load(phase, "1")
    for k, (_, days) in fits.items():
        held = validation[k][1]
        for m in range(1, 13):
            x = [v[0] for d, v in days.items() if d.month == m and v[0] > 0]
            y = [v[0] for d, v in held.items() if d.month == m and v[0] > 0]
            records.append(
                dict(
                    key=k,
                    month=m,
                    fit_wet=len(x),
                    validation_wet=len(y),
                    min_mm=min(x, default=None),
                    max_mm=max(x, default=None),
                    below=sum(p < min(x) for p in y) if x else None,
                    above=sum(p > max(x) for p in y) if x else None,
                )
            )
(BASE / "range.json").write_text(json.dumps(records, indent=2, allow_nan=False) + "\n")
