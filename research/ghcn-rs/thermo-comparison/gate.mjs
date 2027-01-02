// Independent receipt boundary. Canonical encoding rules out duplicate keys,
// trailing content and any unrecognized representation of numeric fields.
import assert from 'node:assert/strict';
import {createHmac, createHash} from 'node:crypto';
export const digest = x => createHash('sha256').update(x).digest('hex');
export const sign = (key, text) => createHmac('sha256',key).update(text).digest('hex');
export const failures = ['identity_mismatch','isolation_unavailable','entrypoint_unavailable','input_invalid','run_failed','output_invalid','scoring_failed'];
const keys = (v,names) => assert.deepEqual(Object.keys(v).sort(),names.split(' ').sort());
export function release(text, req, sha, key, signature) {
  const r = JSON.parse(text);
  assert.equal(JSON.stringify(r),text);
  assert.match(sha,/^[a-f0-9]{64}$/);
  assert.equal(r.request_sha256,sha);
  assert.equal(r.version,1);
  assert(['MICE','PHIGI'].includes(r.method) && r.method===req.method);
  const common='version request_sha256 method status';
  if (r.status!=='ok') {
    keys(r,common);
    assert(failures.includes(r.status));
    return r;
  }
  keys(r,common+' sites days tmin_c tmax_c td_c elapsed_ms');
  assert.equal(sign(key,text),signature);
  assert(r.sites===18 && r.sites===req.sites && r.days===615 && r.days===req.days);
  assert(Number.isSafeInteger(r.elapsed_ms) && r.elapsed_ms>0 && r.elapsed_ms<=req.timeout_ms*2+30000);
  assert.equal(req.units,'C');
  for (const x of [r.tmin_c,r.tmax_c,r.td_c]) {
    keys(x,'bias mae rmse');
    assert(Object.values(x).every(Number.isFinite));
    assert(x.mae>=0 && x.rmse>=0 && Math.abs(x.bias)<=x.mae+1e-9 && x.mae<=x.rmse+1e-9 && x.rmse<200 && x.rmse<=Math.sqrt(r.days)*x.mae+1e-9 && x.rmse**2<=200*x.mae+1e-8);
  }
  return r;
}
