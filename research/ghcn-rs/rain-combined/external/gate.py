"""Release boundary for registered, independently scored hourly batches."""
import hashlib
import hmac
import json
import math
from pathlib import Path

import jsonschema

from score import require

SCHEMA = Path(__file__).resolve().parents[4] / "docs/specifications/ghcnh-precip-comparison-v1.schema.json"
VALIDATOR = jsonschema.Draft202012Validator(json.loads(SCHEMA.read_bytes()))


def unique(pairs):
    require(len(dict(pairs)) == len(pairs))
    return dict(pairs)


def parse(body):
    return json.loads(body.decode("utf-8"), object_pairs_hook=unique,
                      parse_constant=lambda _: require(False))


def validate(body, request):
    item = parse(body)
    VALIDATOR.validate(item)
    registered = parse(request)
    require(item["request_sha256"] == hashlib.sha256(request).hexdigest())
    require(item["method"] == registered["method"])
    require(type(item["version"]) is int)
    return item, registered


def authenticated(message, key, request, elapsed_ms):
    tag, body = message[:32], message[32:]
    require(len(key) == 32 and hmac.compare_digest(hmac.digest(key, body, "sha256"), tag))
    receipt, req = validate(body, request)
    require(receipt["status"] == "ok")
    require(req["units"] == "mm per hour")
    for name in ("sites", "hours"):
        require(type(receipt[name]) is int and receipt[name] == req[name])
    require(type(receipt["elapsed_ms"]) is int and receipt["elapsed_ms"] == elapsed_ms)
    require(elapsed_ms <= req["sites"] * (req["timeout_s"] + 2) * 1000)
    metrics = receipt["precip_mm"]
    require(all(math.isfinite(value) for value in metrics.values()))
    require(abs(metrics["bias"]) <= metrics["mae"] + 1e-12)
    require(metrics["mae"] <= metrics["rmse"] + 1e-12)
    return receipt


def failure(code, request):
    require(code != "ok")
    item = dict(version=1, request_sha256=hashlib.sha256(request).hexdigest(),
                method=parse(request)["method"], status=code)
    return validate(json.dumps(item).encode(), request)[0]
