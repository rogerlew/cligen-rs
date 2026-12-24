"""Validate the closed local schema graph, including reused A1 definitions."""
import json
from pathlib import Path
import sys
from jsonschema import Draft202012Validator
from referencing import Registry, Resource

specs = Path(__file__).resolve().parents[3] / "specifications"
registry = Registry()
validators = {}
for name in ("provenance-v1", "quality-report-s2-m3", "observed-parquet-v1",
             "climate-header-v2", "provenance-v2", "quality-report-s3-m3", "runspec"):
    schema = json.loads((specs / (name + ".schema.json")).read_text())
    Draft202012Validator.check_schema(schema)
    registry = registry.with_resource(schema["$id"], Resource.from_contents(schema))
    validators[name] = Draft202012Validator(schema, registry=registry)
for case in json.load(sys.stdin):
    for name, value in case.items():
        validators[name].validate(value)
