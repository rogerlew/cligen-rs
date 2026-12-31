"""Build synthetic Parquet inputs, then verify them independently of cligen."""
from datetime import date, datetime, timedelta, timezone
from hashlib import sha256
import json
from pathlib import Path
import sys
import tempfile

import duckdb
import jsonschema
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
from scipy.linalg import solve_banded
import yaml

HERE = Path(__file__).resolve().parent
SPEC = HERE.parents[2] / "specifications"
START = date(2019, 1, 1)
UTC = timezone.utc
HOUR = timedelta(hours=1)


class Unique(yaml.SafeLoader):
    def construct_mapping(self, node, deep=False):
        mapping = super().construct_mapping(node, deep)
        if len(mapping) != len(node.value):
            raise ValueError("duplicate key")
        return mapping


def parse(text):
    return yaml.load(text, Loader=Unique)


def build(out):
    dates = [START + timedelta(days=i) for i in range(731)]
    low = np.arange(731) % 5 - 3.
    low[364:366] = [15., -17.]
    high = low + 9.5
    high[2] = low[2]
    x = np.tile([6,5,4,2,1,0,0,2,4,6,7,9,10,12,12,11,10,9,8,8,7,6,6,6], (731,1))
    x[0] = np.arange(24)
    x[1] = x[0, ::-1]
    x[2] = 7
    x[-1] = x[1]
    masks = [d != date(2020, 2, 29) for d in dates]
    weather = dict(day=dates, rain=np.resize([0., 0.02, 7.25, 0., 2.],731),
                   low=low, high=high, dew=low + 1., measured=masks)
    stamps = [datetime(2019,1,1,8,tzinfo=UTC)+i*HOUR for i in range(x.size)]
    donor = pa.table(dict(start=stamps, air=x.ravel()+273.15, alternate=x.ravel()+273.15))
    def write(name, table, size):
        pq.write_table(table, out/(name+'.parquet'), compression='snappy', row_group_size=size)
    write('daily.prn', pa.table(weather), 183)
    write('hourly', donor, 1001)
    names = parse((HERE/'frame.yaml').read_text())['observed']['columns']
    weather['day'] = pa.array(dates).cast(pa.timestamp('ns'))
    write('frame', pa.table(dict(zip(names.values(),weather.values()))), 201)
    write('renamed.prn', pa.table(dict(T=x.ravel(), time=stamps)), 515)
    # Invalid prefixes must fail at their first offending row, before EOF.
    for name, j in [('duplicate', 24), ('shuffled', 24), ('gap', 24),
                    ('null', 4), ('nan', 8), ('infinite', 9), ('fraction', 0),
                    ('flat', 0), ('null-time', 0), ('shift', 0)]:
        t, v = stamps[:48], donor['air'][:48].to_pylist()
        if name == 'duplicate':
            t[j] = t[j-1]
        if name == 'shuffled':
            t[j:j+2] = reversed(t[j:j+2])
        if name == 'gap':
            del t[j], v[j]
        if name == 'fraction':
            t[j] += timedelta(microseconds=1)
        if name == 'shift':
            t[j] += HOUR
        if name == 'null-time':
            t[j] = None
        if name in ('nan','infinite','null'):
            v[j] = dict(nan=np.nan,infinite=np.inf,null=None)[name]
        if name == 'flat':
            v[:24] = [270.]*24
        write(name, pa.table(dict(start=t,air=v)),24)
    write('partial', donor.slice(0, x.size-1), 1001)
    write('extra', pa.concat_tables([donor,donor.slice(0,1)]), 1001)


def verify(d, h, mapping):
    # Project only the named columns. Date ownership uses timezone conversion.
    stamps = h[mapping['timestamp_utc']].to_pylist()
    binding = mapping['air_temperature']
    x = h[binding['column']].to_numpy().astype(float)
    if binding['unit'] == 'K':
        x -= 273.15
    assert np.isfinite(x).all()
    local = timezone(timedelta(minutes=mapping['utc_offset_minutes']))
    assert len(stamps) == len(d)*24
    for i, stamp in enumerate(stamps):
        assert stamp and stamp.tzinfo and stamp.astimezone(local) == (
            datetime(2019,1,1,tzinfo=local) + i*HOUR)
    x = x.reshape(-1,24)
    lo, hi = [d[key].to_numpy()[:,None] for key in ('low','high')]
    assert ((np.ptp(x, axis=1) > 0) | (hi == lo).ravel()).all()
    return x, lo, hi


def oracle(x, lo, hi):
    """Independent active-set solution, tridiagonal free equations and KKT check."""
    scale = np.ptp(x, axis=1, keepdims=True)
    b = lo + (hi-lo)*(x-x.min(1, keepdims=True))/np.where(scale,scale,1)
    l, u = [np.broadcast_to(v,x.shape).copy() for v in (lo, hi)]
    u[np.arange(len(x)), x.argmin(1)] = lo.ravel()
    l[np.arange(len(x)), x.argmax(1)] = hi.ravel()
    l,u,b = l.ravel(),u.ravel(),b.ravel()
    diag = np.full(len(b),3.)
    diag[[0,-1]] = 2
    y = b
    for _ in range(50):
        neighbors = np.r_[0,y[:-1]]+np.r_[y[1:],0]
        trial = (b + neighbors)/diag
        fixed = (l == u) | (trial <= l) | (trial >= u)
        off = fixed.astype(float)-1
        mat = np.array([np.r_[0,off[:-1]], np.where(fixed,1,diag), np.r_[off[1:],0]])
        y = solve_banded((1,1), mat, np.where(fixed,trial.clip(l,u),b))
        residual = np.diff(y)
        grad = y-b
        grad[1:] += residual
        grad[:-1] -= residual
        if np.max(abs(y-(y-grad).clip(l,u))) < 1e-12:
            return y.clip(l,u).reshape(x.shape)
    raise ArithmeticError("KKT failure")


def main(out):
    out.mkdir(exist_ok=False)
    build(out)
    read = lambda n: pq.read_table(out/(n+'.parquet'))
    d = read('daily.prn')
    assert d['day'].to_pylist() == [START+timedelta(days=i) for i in range(731)]
    assert d['measured'].to_pylist() == [v != date(2020,2,29) for v in d['day'].to_pylist()]
    for year, size, eligible, part in [(2019,365,365,d[:365]), (2020,366,365,d[365:])]:
        assert len(part) == size and sum(part['measured'].to_pylist()) == eligible
        print(year, 'forcing days/hours, eligible days/hours',size,size*24,eligible,eligible*24)
    for spec in ('observed-hourly-v1','provenance-v6','quality-report-s7-m3','capabilities-v4'):
        jsonschema.Draft202012Validator.check_schema(json.loads((SPEC/(spec+'.schema.json')).read_text()))
    schema = json.loads((SPEC/'observed-hourly-v1.schema.json').read_text())
    text = (HERE/'inp.yaml').read_text()
    for key in ['  source: synthetic-site','    timestamp_utc: start','    date: day']:
        try:
            parse(text.replace(key,key+'\n'+key))
        except ValueError:
            continue
        raise AssertionError(key)
    for name in ('inp','frame'):
        obs = parse((HERE/(name+'.yaml')).read_text())['observed']
        m = obs['hourly']
        jsonschema.validate(m,schema)
        roles = ['date','precip_mm','tmin_c','tmax_c','tdew_c','source_observed']
        daily = pq.read_table(out/obs['parquet'], columns=[obs['columns'][k] for k in roles])
        daily = daily.rename_columns(d.column_names)
        assert daily.cast(d.schema).equals(d)
        vector = verify(d, pq.read_table(out/m['parquet']), m)
        if name == 'inp':
            mapping = m
            x, lo, hi = vector
        else:
            np.testing.assert_array_equal(x,vector[0])
    for bad in [dict(air_temperature=dict(column='air',unit='F')),dict(utc_offset_minutes=841),
                dict(start='extra'),dict(method='auto'),dict(timestamp_utc=None)]:
        assert not jsonschema.Draft202012Validator(schema).is_valid(mapping | bad)
    for name in 'duplicate shuffled gap null nan infinite fraction flat null-time shift partial extra'.split():
        try:
            verify(d if name in ('partial','extra') else d[:2], read(name), mapping)
        except AssertionError:
            continue
        raise ValueError(name)
    print('rejected 3 duplicate YAML, 5 schema and 12 donor mutations')
    air = oracle(x,lo,hi)
    isolated = oracle(x[3:4],lo[3:4],hi[3:4])
    for name, data in [('normalized', x), ('air', air), ('isolated',isolated)]:
        data.astype('<f8').tofile(out/(name+'.f64le'))
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp)/'probe.parquet'
        field = pa.field('hourly_air_c',pa.list_(pa.field('element',pa.float64(),False),24),False)
        pq.write_table(pa.Table.from_arrays([air.tolist()],schema=pa.schema([field])),path)
        assert pq.read_schema(path).field(0) == field
        rows = duckdb.read_parquet(str(path))
        np.testing.assert_array_equal(air,[v[0] for v in rows.fetchall()])
        print('PyArrow',pa.__version__,field,'DuckDB',duckdb.__version__,rows.types)
    for f in sorted(out.iterdir()):
        print(sha256(f.read_bytes()).hexdigest(),f.name)


if __name__ == '__main__':
    main(Path(sys.argv[1]))
