"""Check outputs of the CLI guide examples. Pass their directory as argv[1]."""
import copy
import json
from pathlib import Path
import sys
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

docs = Path("docs/specifications")
registry = Registry()
schemas = {}
for name in ["observed-parquet-v1", "quality-report", "provenance",
             *(f"provenance-v{n}" for n in range(1, 5)),
             *(f"quality-report-s{n}-m3" for n in range(2, 6))]:
    schema = json.loads((docs / (name + ".schema.json")).read_bytes())
    Draft202012Validator.check_schema(schema)
    registry = registry.with_resource(schema["$id"], Resource.from_contents(schema))
    schemas[name] = schema

for stem, version in [("generated", 3), ("observed", 3), ("site", 4)]:
    for kind in ["quality-report", "provenance"]:
        suffix = "quality" if kind == "quality-report" else "provenance"
        data = json.loads((Path(sys.argv[1]) / f"{stem}.cli.{suffix}.json").read_bytes())
        validator = Draft202012Validator(schemas[kind], registry=registry)
        validator.validate(data)
        bad = copy.deepcopy(data)
        p = bad if suffix == "provenance" else bad["identity"]["provenance"]
        assert p["provenance_schema_version"] == version
        p["generation"]["rng_scheme"] = "cligen_randn_5_32_3"
        assert not validator.is_valid(bad)
        print(stem, kind, "valid, mislabeled RNG rejected")
        p["generation"]["rng_scheme"] = "cligen_randn_wepppy_k10_v1"
        e = p["effective_runspec"]
        e["output"]["command_echo"] += " --qc-filter off"
        assert not validator.is_valid(bad)
        e["output"]["command_echo"] = e["output"]["command_echo"].removesuffix(" --qc-filter off")
        if version == 4:
            for parent, field in [(e, "burn"), (p["generation"], "burn_per_stream")]:
                parent[field] = 100000
                assert not validator.is_valid(bad)
                parent[field] = 17
