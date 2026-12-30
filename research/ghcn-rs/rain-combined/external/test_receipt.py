import hashlib
import hmac
import json
import math
import unittest

import jsonschema

from gate import authenticated, failure
from score import forecast_day


class GateTests(unittest.TestCase):
    def test_boundary(self):
        req = b'{"method":"MICE","sites":2,"hours":10,"units":"mm per hour","timeout_s":5}'
        key = b"x" * 32
        receipt = dict(failure("run_failed", req), status="ok", sites=2, hours=10,
                       elapsed_ms=17, precip_mm=dict(bias=-0.5, mae=1, rmse=1.1))

        def signed(body):
            return hmac.digest(key, body, "sha256") + body

        body = json.dumps(receipt).encode()
        self.assertEqual(authenticated(signed(body), key, req, 17), receipt)
        for bad in (b"[]", b'{"version":1,' + body[1:], body + b"{}",
                    body.replace(b"1.1", b"1e999"), b"\xff"):
            with self.assertRaises((ValueError, jsonschema.ValidationError)):
                authenticated(signed(bad), key, req, 17)
        for update in (dict(method="PHIGI"), dict(hours=9), dict(sites=1),
                       dict(precip_mm=dict(mae=1, bias=2, rmse=3)),
                       dict(precip_mm=dict(mae=1, bias=0, rmse=0.1)),
                       dict(precip_mm=dict(mae=1, bias=0, rmse=math.nan)),
                       dict(status="run_failed"), dict(comment="extra"),
                       dict(elapsed_ms=22), dict(request_sha256="f" * 64)):
            with self.assertRaises((ValueError, jsonschema.ValidationError)):
                authenticated(signed(json.dumps(receipt | update).encode()), key, req, 17)
        with self.assertRaises(ValueError):
            authenticated(signed(body), b"y" * 32, req, 17)

    def test_integration(self):
        self.assertEqual(forecast_day([]), [0] * 24)
        self.assertEqual(forecast_day([(0.5, 0), (2, 3), (23, 3), (24, 4)]),
                         [1, 2] + [0] * 21 + [1])
        for bad in ([(1, 1)], [(0, 0), (0, 1)], [(0, 0), (25, 1)],
                    [(0, 0), (1, 2), (2, 1)]):
            with self.assertRaises(ValueError):
                forecast_day(bad)


class CalendarTests(unittest.TestCase):
    def test_keys_and_alignment(self):
        import datetime as dt
        from pathlib import Path
        import tempfile

        from score import evaluate

        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            outputs = root / 'stations'
            folder = outputs / 'A' / 'Output'
            folder.mkdir(parents=True)
            cli = folder / 'one.cli'
            header = '\n' * 13 + 'Day Month Year Breaks\nunits\n'
            data = '29 2 2020 2 1 1 1 1 1 1\n0 0\n1 3\n1 3 2020 0 1 1 1 1 1 1\n'
            cli.write_text(header + data)
            weather = root / 'A.weather.csv'
            weather.write_text('date,tmax_c,tmin_c,solar_mj_m2,wind_m_s,wind_deg,dewpoint_c\n'
                               '2020-02-29,1,0,1,1,1,1\n2020-03-01,1,0,1,1,1,1\n')
            start = dt.datetime(2020, 2, 29)
            stamps = [(start + dt.timedelta(hours=i+1)).isoformat() for i in range(48)]
            rain = root / 'A.rain.csv'
            body = 'end_local,rain_mm\n' + ''.join(
                f'{t},{3 if i == 0 else ""}\n' for i, t in enumerate(stamps))
            rain.write_text(body)
            truth = {('A', stamps[23]): 1, ('A', stamps[-1]): 0}
            self.assertEqual(evaluate(truth.copy(), root, outputs),
                             dict(mae=0.5, bias=-0.5, rmse=math.sqrt(0.5)))
            for wrong in (body.strip().rsplit("\n", 1)[0], body.replace(stamps[2], stamps[1]),
                          body.replace(',3\n', ',4\n'), body.replace(stamps[-1]+',', stamps[-1]+',0')):
                rain.write_text(wrong)
                with self.assertRaises(ValueError):
                    evaluate(truth.copy(), root, outputs)
            rain.write_text(body)
            for wrong in (data + data, data.replace('29 2', '28 2'), data.split('1 3 2020')[0]):
                cli.write_text(header + wrong)
                with self.assertRaises((ValueError, RuntimeError)):
                    evaluate(truth.copy(), root, outputs)
