"""Build one new snapshot, or compare it with B3.1 in a separate process."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
A = ROOT / "docs/work-packages/20261224-us-2027-b38-promotion/artifacts"
sys.path.insert(0, str(ROOT / "tools/us2027_b6"))

if __name__ == "__main__":
    _, task, source, output = sys.argv
    out = Path(output).resolve()
    if task == "compare":
        from compare import compare

        out.mkdir()
        compare(Path(source), out, A)
    elif task == "release":
        from release import run

        run(out, Path(source), A)
    else:
        raise ValueError(task)
