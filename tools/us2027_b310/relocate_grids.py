"""Read moved cells through the audited B12 adapters on the updated axis."""

import csv
import json

import numpy as np
from calendar_window import DATES, DAYMET
from relocate_inputs import AUDIT, BASE, OUT, PROOF, TARGET, YEARS, fetch, grid

# isort: split
import prism
import readers
from provider._bulk_protocol import snap


def prism_cells(rows, files):
    prism.DATES = DATES
    keys = {
        r["par"]: snap(r["longitude"], r["latitude"]) for r in rows if fetch.conus(r)
    }
    cells = sorted(set(keys.values()), key=lambda c: c.id)
    annual = []
    heights = None
    for year in YEARS:
        folder = TARGET / "prism" / f"{year}-0"
        z, values, receipt = prism.batch(folder, year, cells)
        files[f"prism/{folder.name}/data.csv"] = receipt["sha256"]
        if annual:
            np.testing.assert_array_equal(z, heights)
        else:
            heights = z
        annual.append(values[:, :5])
    joined = np.concatenate(annual, axis=2)
    for key, cell in keys.items():
        i = cells.index(cell)
        yield key, (cell.id, int(heights[i]), joined[i])


def gridmet_cells(rows, files):
    assert (
        fetch.digest(BASE / "grid_elev.nc")
        == json.loads((AUDIT / "sources.json").read_bytes())["grid_elev.nc"]
    )
    assert (
        fetch.digest(OUT / "gridmet.json")
        == json.loads((PROOF / "gridmet.json").read_bytes())["input_manifest"]
    )
    with (AUDIT / "grid_files.csv").open() as f:
        info = {r["file"]: r for r in csv.DictReader(f)}
    info.update(json.loads((OUT / "gridmet.json").read_bytes()))
    _, _, x, y, z, inside = grid.geometry(rows)
    fields = []
    for name in fetch.GRID[:4]:
        arrays = []
        for year in YEARS:
            stem = f"{name}_{year}"
            row = info[stem + ".nc"]
            # grid.extract verifies the original NetCDF against its receipt.
            assert (
                json.loads((TARGET / "grid" / (stem + ".nc.json")).read_bytes())[
                    "sha256"
                ]
                == row["sha256"]
            )
            files["grid/" + stem + ".nc"] = row["sha256"]
            path = TARGET / "slices" / (stem + ".npy")
            files["slices/" + path.name] = fetch.digest(path)
            a = np.load(path)
            assert a.shape == (len(rows), sum(d.year == year for d in DATES))
            if row["permanent"]:
                a[:, int(row["permanent"]) :] = np.nan
            arrays.append(a)
        fields.append(np.concatenate(arrays, axis=1))
    values = np.stack(fields, axis=1)
    for i, r in enumerate(rows):
        if inside[i]:
            assert not np.ma.is_masked(z[i])
            yield r["par"], (f"r{y[i]}c{x[i]}", float(z[i]), values[i])


def daymet_cells(rows, files):
    readers.ROOT = TARGET
    readers.YEARS = YEARS
    readers.DAYMET = DAYMET
    for r in rows:
        loc, data = readers.daymet({**r, "reported_m": r["elevation"] * 0.3048})
        assert loc["status"] == "sampled"
        files[f"day/{r['latitude']}_{r['longitude']}.csv"] = loc["sha256"]
        yield (
            r["par"],
            (
                loc["cell"],
                loc["elevation_m"],
                np.stack([data[n] for n in ("p", "low", "high", "solar")]),
            ),
        )


def screened(data, daymet):
    assert data.shape[1] == len(DATES) and not np.isinf(data).any()
    if daymet:
        assert np.isnan(data[:, ~np.array(DAYMET)]).all()
    data[1:3, data[1] > data[2]] = np.nan
    for j in (0, 3):
        data[j, data[j] < 0] = np.nan
    return data
