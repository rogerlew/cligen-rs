"""Build a private observational probe from pinned Forest sources and S14."""

import subprocess
from pathlib import Path

from common import X, digest, save

W = Path("/home/workdir/wepp-forest-rs")
REV = "608854993029a02686af38d1c833045be8575bef"
BIN = W / "target/release/wepp-forest-rs"
DECK = "tests/fixtures/blackwood_snow/runs/"


def pinned(rel):
    return subprocess.check_output(["git", "-C", W, "show", REV + ":" + rel])


def replace(text, anchor, new):
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, new)


def build():
    tmp = X / "probe"
    (tmp / "standard").mkdir(parents=True)
    assert (
        digest(BIN)
        == "4c2421ea1dc42c8d2cb5893f9ac447b122954ab3ebbe43e6200ca00f4c12d7ed"
    )
    for n in ("solar", "phase", "portable", "winter"):
        (tmp / (n + ".rs")).write_bytes(pinned("src/continuous/" + n + ".rs"))
    p = tmp / "probe.rs"
    p.write_bytes(pinned("docs/work-packages/20261223_blackwood_snow/basin/probe.rs"))
    assert (
        digest(p) == "83c5f2e79814c5ae8ca304c772d615b8acc86451c7d100db58652b91012e899c"
    )
    w = tmp / "winter.rs"
    # S14 partition.py observer plus wet hours within ±2 C and terminal pending.
    text = w.read_text().replace("pub(super)", "pub(crate)")
    text = replace(
        text,
        "pub(crate) struct WinterRelease {",
        "pub(crate) struct WinterRelease { pub snow_mm:f64, pub rain_mm:f64, pub near:[f64;4], pub next_rst:f32,",
    )
    text = replace(
        text,
        "let mut out = [0.; 24];",
        "let mut out = [0.; 24]; let (mut snow_mm,mut rain_mm)=(0.,0.); let mut near=[0.;4];",
    )
    anchor = "            if snow > 0. {\n                // WINTER"
    text = replace(
        text,
        anchor,
        """
            let liquid = f64::from(rain)*1000.;
            let frozen = (f64::from(water)-f64::from(rain))*1000.;
            snow_mm += frozen;
            rain_mm += liquid;
            if water > 0. && temp.abs() <= 2. {
                near[0] += frozen;
                near[1] += liquid;
                near[2] += 1.;
                if day.tdpt > f64::from(temp) { near[3] += 1.; }
            }
"""
        + anchor,
    )
    w.write_text(
        replace(
            text,
            "Ok(WinterRelease {",
            "Ok(WinterRelease {snow_mm,rain_mm,near,next_rst:f32::INFINITY,",
        )
    )
    text = replace(
        p.read_text(),
        "let mut trace = 0.;",
        "let mut trace = 0.; let mut near = [0.;4];",
    )
    text = replace(text, "snow = r.snow_mm;", "snow = r.snow_mm; near=r.near;")
    p.write_text(
        replace(
            text,
            "                            trace,",
            " trace,near[0],near[1],near[2],near[3],pack.pending_m()*1000.,",
        )
    )
    deps = W / "target/release/deps"
    args = [
        "rustc",
        "--edition=2024",
        "-O",
        p,
        "-o",
        tmp / "probe",
        "-L",
        f"dependency={deps}",
    ]
    libhash = {}
    for label, name, expected in [
        (
            "openwepp_input_contract",
            "libwepp_forest_input_contract-a4a95da93c940723.rlib",
            "71e67318cb0ae5a960572ca96d74c8083afb6f72d103099f16bfba8d271da905",
        ),
        (
            "openwepp_climate_runtime_adapter",
            "libwepp_forest_climate-e70bbccb0e91ad1e.rlib",
            "e5befa12f245ecea9601823e0cdb12c778e08f616953541a83983fb4b3c68772",
        ),
    ]:
        assert digest(deps / name) == expected
        libhash[name] = expected
        args.extend(["--extern", f"{label}={deps / name}"])
    subprocess.run(args, check=True)
    save(
        tmp / "build.json",
        {
            "revision": REV,
            "forest": digest(BIN),
            "deps": libhash,
            "files": {p.name: digest(p) for p in tmp.iterdir() if p.is_file()},
        },
    )


if __name__ == "__main__":
    build()
