"""Build disposable native executables. Only the target loops and method dispatch change."""
from pathlib import Path
import os
import shutil
import subprocess
import sys

scratch = Path(sys.argv[1]).resolve()
os.environ["CARGO_TARGET_DIR"] = str(scratch/"target")
src = Path(__file__).resolve().parents[1]
dst = scratch / "research/ghcn-rs"
sn = dst / "snotel"
bins = dst / "src/bin"
out = scratch / "bin"
out.mkdir(exist_ok=True)
bins.mkdir(parents=True, exist_ok=True)
sn.mkdir(exist_ok=True)
for link, target in [(scratch / "docs", src.parents[1] / "docs"),
                     (dst / "lists", scratch / "lists")]:
    if not link.exists():
        link.symlink_to(target)
for rel in ["Cargo.toml","Cargo.lock","src/lib.rs","src/weather.rs",
            "solar/stations","solar-validation/targets","solar-forcing/stations",
            "snotel/Cargo.toml","snotel/Cargo.lock","snotel/examples/s8.rs",
            "snotel/examples/wind.rs","snotel/examples/solar.rs"]:
    (dst / rel).parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src / rel, dst / rel)
for name in ["solar","wind","humidity","temperature"]:
    rel = f"src/bin/ghcn-{name}.rs"
    shutil.copyfile(src / rel, dst / rel)
for rel in ["src/bin/"+d for d in ["temperature","humidity","ghcn-wind","solar"]] + ["snotel/src"]:
    shutil.copytree(src / rel, dst / rel, dirs_exist_ok=True)
shutil.copyfile(src/"h13/policy.rs", bins/"humidity/policy.rs")

def change(file, old, new):
    text = file.read_text()
    if text.count(old) != 1:
        raise RuntimeError(f"unexpected source shape in {file}: {old}")
    file.write_text(text.replace(old,new))

def target(batch, variable):
    return 'include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/lists/'+batch+'")).lines().any(|k| k == '+variable+')'

# Preserve the entire donor network. Predict T14 where covered and T13 elsewhere.
file = bins/"temperature/model.rs"
change(file, """if covered_only(k) {
        sites.retain(|_, s| s.covered);
    }""", 'ensure!(k == 14); sites.retain(|id, _| '+target('air','id')+'); ensure!(sites.len() == 18);')
change(file, 'f.predict(id, s, &x, k)', 'f.predict(id, s, &x, if s.covered {14} else {13})')
# Bind the existing H13 policy to the simultaneous D mask. The temperature
# input files are created by the timed air pass and verified by the model.
change(bins/"ghcn-humidity.rs", "mod physics;", 'mod physics;\n#[path="humidity/policy.rs"] mod policy;')
file = bins/"humidity/model.rs"
change(file, 'for (id, site) in sites {', 'for (id, site) in sites { if !'+target('air','id')+' {continue;}')
change(file, 'let pmm = chained(c, id, &delta)?;', '''let covered = c.prism.contains_key(id);
    let gaps = policy::gaps(&local.dew);
    let pmm = if covered { vec![f64::NAN; N] } else { chained(c, id, &delta)? };''')
change(file, 'for (k, (temp, dew)) in models.into_iter().enumerate() {',
       'for (k, (temp, dew)) in [policy::predictions(covered, covered, gaps[i], raw, &models)[5]] {')
change(file, 'let sites = sites()?;\n    let c = load(dir, kind, &sites)?;',
       '''ensure!(kind == "D");
    let mut sites = sites()?;
    let c = load(dir, kind, &sites)?;
    sites.retain(|id,_| c.air.contains_key(id));
    ensure!(sites.len()==18);''')
change(bins/"ghcn-solar.rs", '.filter(|line| {', '.filter(|line| '+target('sun','&line[..11]')+').filter(|line| {')
# Match the published S0–S2 workload. S3–S5 do not enter S2.
solar = bins/"solar/model.rs"
text = solar.read_text()
change(solar, text[text.index("let pmm = if window == Window::Development {"):text.index("let count = if pmm.is_some()")],
       "let pmm: Option<(Vec<f64>, Vec<f64>)> = None;\n    ")
# Keep the original index on each W5G output after filtering targets.
file = bins/"ghcn-wind/hybrid.rs"
change(file,'let predictions = (0..sites.len())', '''let ids = match std::env::var("WIND_PANEL")?.as_str() {
        "dense" => include_str!("../../../lists/dense"),
        "sparse" => include_str!("../../../lists/sparse"),
        _ => bail!("missing panel"),
    };
    let predictions = (0..sites.len())''')
change(file,'.map(|i| predict(&sites, &bg, i, guard))',
       '''.filter(|&i| ids.lines().any(|id| id == sites[i].id))
        .map(|i| predict(&sites, &bg, i, guard).map(|df| (i, df)))''')
change(file,'.enumerate()\n        .try_for_each(|(i, df)|', '.try_for_each(|(i, df)|')
# Keep original SNOTEL station indices. Fit shared inputs for all peers.
for file, needle, panel, sid in [
    ("src/temperature_model.rs", ".try_for_each(|sid| predict(sid,", "temperature","sid"),
    ("examples/s8.rs", ".try_for_each(|sid| {", "temperature","sid"),
    ("examples/solar.rs", ".try_for_each(|s| predict(s, &sites))", "solar","s.g.sid"),
    ("examples/wind.rs", ".try_for_each(|s| s.predict(&sites))", "wind","s.sid")]:
    var = sid.split('.')[0]
    check = f'.filter(|{var}| include_str!("../../lists/{panel}").lines().any(|id| id.parse::<usize>().ok() == Some('
    change(sn/file,needle,check+('*sid' if sid=='sid' else sid)+')))'+needle)

# Only the N2 speed and bearing are consumed. Keep donor counts and
# all shared station loading, gap parsing and calibration inside the clock.
change(sn/"examples/wind.rs","for m in 0..5 {","for m in [2] {")
change(sn/"examples/wind.rs","for (j, x) in values.into_iter().enumerate() {",
       "for (j, x) in values.into_iter().enumerate().skip(4).take(2) {")
def build(root, args, binaries):
    subprocess.run(["cargo","build","--locked","--offline","--release",*args],cwd=root,check=True)
    for f in binaries:
        shutil.copy2(Path(os.environ["CARGO_TARGET_DIR"])/"release"/f, out/Path(f).name)

ghcn = ["ghcn-"+n for n in ["wind","solar","temperature","humidity"]]
build(dst,[a for name in ghcn for a in ["--bin",name]],ghcn)
build(sn,["--bin","ghcn-snotel","--example","s8","--example","wind","--example","solar"],
      ["ghcn-snotel","examples/s8","examples/wind","examples/solar"])
