"""Cross-check the published comparison from values using pandas and an independent pressure oracle."""

import json
import subprocess
import sys
from unittest.mock import patch

import numpy as np
import pandas as pd
import pyarrow.parquet as pq
from joint import Bank, fixtures
from preflight import BASE, CASES, KERNEL, axis, check, sha


def frame(file, implied):
    x = pq.read_table(file).to_pandas()
    if implied:

        def sat(t):
            return 611 * np.exp(17.3 * t / (237.3 + t))

        for k in ("min", "max"):
            x["vpd" + k + "_pa"] = (sat(x["t" + k + "_c"]) - sat(x.tdew_c)).clip(
                lower=0
            )
    x["td_c"] = x.tdew_c
    x["range_c"] = x.tmax_c - x.tmin_c
    x["solar_mj"] = x.solar_langley_day * 0.04184
    return x


def verify(root):
    fixtures()
    with patch("preflight.axis", side_effect=AssertionError("role access")):
        # The generator prepares from the companion alone.
        Bank()
    summary = json.loads((root / "quality.json").read_bytes())
    check(
        summary["monthly_sha256"] == sha((root / "monthly.jsonl").read_bytes()),
        "detail hash",
    )
    check(summary["seal_sha256"] == sha((root / "seal.json").read_bytes()), "seal hash")
    held, _ = axis("temporal_validation")
    ref = pd.DataFrame(
        list(held.values()),
        columns=[
            "precip_mm",
            "tmin_c",
            "tmax_c",
            "solar_mj",
            "td_c",
            "vpdmin_pa",
            "vpdmax_pa",
        ],
    )
    ref["tdew_c"] = ref.td_c
    ref["month"] = [d.month for d in held]
    ref["range_c"] = ref.tmax_c - ref.tmin_c
    fields = summary["fields"]
    target = ref.groupby("month")[fields].mean()

    def validate(x, s):
        # Equality is defined on A3 pressures. A strict temperature
        # inequality can round to identical pressures at the last bit.
        temps = np.column_stack([x.tmin_c, x.tdew_c])
        raw = subprocess.check_output(
            [KERNEL], input="".join(f"{t}\n" for t in temps.ravel()), text=True
        )
        cold, vp = np.fromstring(raw, sep=" ").reshape(-1, 2).T
        approx = 611 * np.exp(17.3 * temps / (237.3 + temps))
        np.testing.assert_allclose(
            approx, np.column_stack([cold, vp]), rtol=1e-14, atol=0
        )
        check(
            (x.vpdmin_pa == 0).sum() == s["zero_min"]
            and (vp > cold).sum() == s["cold_gt"]
            and (vp == cold).sum() == s["cold_eq"],
            "cold pressure",
        )
        check((x.precip_mm > 0).sum() == s["wet"]["n"], "wet days")
        np.testing.assert_allclose(
            x[fields].mean(), s["all"]["mean"], rtol=0, atol=1e-9
        )
        np.testing.assert_allclose(
            x[fields].corrwith(x[fields].shift()), s["lag"], rtol=0, atol=1e-10
        )

    validate(ref, summary["prism"])
    fit, _ = axis("fit")
    raw = np.array(list(fit.values()))
    sensitivity = {}
    for case in CASES:
        folder = root / case
        control = frame(folder / "weather.cli.parquet", True)
        candidate = frame(folder / "joint.study.parquet", False)
        src = raw[candidate.donor_index.to_numpy()]
        t = candidate.tmin_c.to_numpy()
        d = candidate.tdew_c.to_numpy()
        err = max(np.abs(src[:, 1] - t).max(), np.abs(src[:, 4] - d).max())
        check(err < 1e-9, "donor temperature precision")
        eq = src[:, 1] == src[:, 4]
        check(np.array_equal(eq, np.abs(d - t) < 1e-9), "precision sensitivity")
        sensitivity[case] = dict(
            source_gt=int(sum(src[:, 4] > src[:, 1])),
            source_eq=int(eq.sum()),
            reconstructed_temperature_gt=int(sum(d > t)),
            reconstructed_temperature_eq=int(sum(d == t)),
            max_abs_c=float(err),
        )
        for col in [
            "precip_mm",
            "duration_h",
            "time_to_peak_fraction",
            "peak_intensity_ratio",
            "wind_velocity_m_s",
            "wind_direction_deg",
        ]:
            check(
                control[col].to_numpy().tobytes()
                == candidate[col].to_numpy().tobytes(),
                col,
            )
        for kind, x in [("a4a", control), ("a4c", candidate)]:
            s = summary["cases"][case]
            validate(x, s[kind])
            mae = (x.groupby("month")[fields].mean() - target).abs().mean()
            np.testing.assert_allclose(
                mae, [m[kind] for m in s["mae"]["mean"]], rtol=0, atol=1e-9
            )
    print(json.dumps(sensitivity, indent=2))


if __name__ == "__main__":
    verify(BASE / sys.argv[1])
