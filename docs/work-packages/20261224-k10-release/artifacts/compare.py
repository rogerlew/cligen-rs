"""After preflight, pass WEPPpy checkout, controlled comparator and optionally Rust CLI."""
from hashlib import sha256
from pathlib import Path
import json
import shutil
import subprocess
import sys
import tempfile

root = Path(sys.argv[1]).resolve() / "wepppy/climates/cligen"
legacy = root / "bin/cligen532"
digest = lambda p: sha256(p.read_bytes()).hexdigest()
assert digest(legacy) == json.loads(legacy.with_suffix(".json").read_bytes())["binary"]["sha256"] == "119ba1de5bc48757901224c8d6e91022a91bf255a45043a98579199e681aaddc"
old = root / "bin/cligen-rs-6.0.0/cligen"
assert digest(old) == json.loads(Path("release/records/v6.0.0.json").read_bytes())["inventory"]["targets"]["x86_64-unknown-linux-gnu"]["executable_sha256"]
for location, par, mode, counts, days in [
    ("new-meadows-id", "id106388.par", "continuous", [0,0,2292,2243,2256], 11322),
    ("mt-wilson-ca", "ca046006.par", "observed", [0,0,690,683,686], 7670)
]:
    station = Path("fixtures") / location / par
    assert digest(station) == digest(root / "2015_par_files" / par)
    for seed, expected in zip([None,0,17,12345,99999],counts):
        flags = ["-i"+par]
        opts = "  begin_year: 1\n  years: 31"
        stdin = "5\n1\n31\nwepp.cli\nn\n\n"
        if mode == "observed":
            flags.extend(["-Ows.prn","-owepp.cli","-t6","-I2"])
            opts = "  interpolation: fourier\nobserved:\n  prn: ws.prn"
            stdin = ""
        if seed is not None:
            flags.append(f"-r{seed}")
            opts += f"\nrng:\n  burn: {seed}"
        spec = (f"cligen_runspec: 1\nstation:\n  par: {par}\nmode: {mode}\nsimulation:\n"
                f'{opts}\noutput:\n  cli: wepp.cli\n  command_echo: "{" ".join(flags)}"\n')

        def run(binary, rust=False, compat=False):
            with tempfile.TemporaryDirectory() as tmp:
                wd = Path(tmp)
                shutil.copy(station, wd/par)
                if mode == "observed":
                    shutil.copy(station.with_name("ws.prn"), wd/"ws.prn")
                (wd/"inp.yaml").write_text(spec + ("generation_profile: wepppy_k10_v1\n" if compat else ""))
                subprocess.run([Path(binary).resolve(), *(["run","inp.yaml"] if rust else flags)],
                               cwd=wd,input=stdin,text=True,stdout=subprocess.DEVNULL,timeout=40,check=True)
                return (wd/"wepp.cli").read_bytes()

        a,b = run(legacy),run(old,True)
        assert run(sys.argv[2]) == a
        aa,bb = a.splitlines(keepends=True),b.splitlines(keepends=True)
        assert len(aa)==len(bb) and len([r for r in aa[15:] if r.strip()])==days
        diff = [i for i,(l,r) in enumerate(zip(aa,bb)) if l!=r]
        assert len(diff)==expected and all(i>=15 and [j for j,(x,y) in enumerate(zip(aa[i].split(),bb[i].split(),strict=True)) if x!=y]==[5] for i in diff)
        print(mode, seed, len(diff), diff[:1], *(sha256(x).hexdigest() for x in [a,b,b"".join(aa[15:])]),flush=True)
        if len(sys.argv)>3:
            assert run(sys.argv[3],True)==b
            k = run(sys.argv[3],True,True)
            assert k==run(sys.argv[3],True,True)
            marked = a.replace(" ".join(flags).encode(), " ".join(flags).encode()+b" --generation-profile wepppy-k10-v1",1)
            assert marked!=a and k==marked, next(((i,l,r) for i,(l,r) in enumerate(zip(k.splitlines(True), marked.splitlines(True))) if l!=r), "length")
            print("K10", sha256(k).hexdigest())
