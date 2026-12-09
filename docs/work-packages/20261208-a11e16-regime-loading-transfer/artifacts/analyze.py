#!/usr/bin/env python3
"""Execute A11E16 candidate-fit regime loading transfer."""
from __future__ import annotations
import argparse,hashlib,importlib.util,json,math,platform,subprocess,sys
from collections import defaultdict
from pathlib import Path
from typing import Any
import numpy as np
ROOT=Path(__file__).resolve().parents[4];HERE=Path(__file__).resolve().parent;MANIFEST=HERE/'execution-manifest-v1.json'
A14=ROOT/'docs/work-packages/20260910-a11e14-ar1-parameter-transfer/artifacts';A15=ROOT/'docs/work-packages/20261208-a11e15-transferred-ar1-fresh-burn-validation/artifacts';A9=ROOT/'docs/work-packages/20260910-a11e9-thermal-mean-regression-attribution/artifacts/execute.py';A5=ROOT/'docs/work-packages/20260827-a11e5-interannual-family-stability/artifacts/execute.py'
DEPS={'a11e14_analyzer':A14/'analyze.py','a11e14_manifest':A14/'execution-manifest-v1.json','a11e15_bundle':A15/'replay-input-bundle-v1.json','a11e15_decision':A15/'development-decision-v1.json','a11e15_loading':A15/'thermal-loading-bundle-v1.json','a11e15_executor':A15/'execute.py','a11e9_executor':A9,'metrics':A5}
METRICS=('monthly_temperature_dispersion_error','annual_temperature_dispersion_error','temperature_cross_month_correlation_rmse','annual_temperature_lag1_error','annual_temperature_low_frequency_error','monthly_temperature_mean_absolute_error_c');NONANNUAL=tuple(k for k in METRICS if k!='annual_temperature_dispersion_error')
class Error(RuntimeError):pass
def sha(p:Path)->str:return hashlib.sha256(p.read_bytes()).hexdigest()
def canon(v:Any)->str:return hashlib.sha256(json.dumps(v,sort_keys=True,separators=(',',':'),allow_nan=False).encode()).hexdigest()
def write(p:Path,v:Any)->None:q=p.with_suffix(p.suffix+'.part');q.write_text(json.dumps(v,indent=2,sort_keys=True,allow_nan=False)+'\n');q.replace(p)
def load(n:str,p:Path)->Any:s=importlib.util.spec_from_file_location(n,p);m=importlib.util.module_from_spec(s);sys.modules[n]=m;s.loader.exec_module(m);return m
def half(point_id:str)->int:return hashlib.sha256(point_id.encode()).digest()[0]&1
def leading_loading(covariance:Any)->list[float]:
 matrix=np.asarray(covariance,dtype=np.float64);matrix=(matrix+matrix.T)/2.0
 if matrix.shape!=(12,12) or not np.isfinite(matrix).all():raise Error('invalid covariance')
 values,vectors=np.linalg.eigh(matrix);maximum=float(values[-1]);tolerance=1e-12*max(1.0,abs(maximum));tied=[i for i,v in enumerate(values) if maximum-float(v)<=tolerance]
 if maximum<=0:return [0.0]*12
 if len(tied)!=1:raise Error('ambiguous positive leading eigenpair')
 vector=np.asarray(vectors[:,tied[0]],dtype=np.float64)
 if float(np.sum(vector))<0:vector*=-1
 elif float(np.sum(vector))==0:
  nonzero=np.flatnonzero(vector)
  if nonzero.size and vector[int(nonzero[0])]<0:vector*=-1
 loading=math.sqrt(maximum)*vector
 if not np.isfinite(loading).all():raise Error('nonfinite loading')
 return loading.tolist()
def residual_covariance(record:dict[str,Any])->np.ndarray:
 tmean=np.asarray(record['tmean'],dtype=np.float64);sd=np.asarray(record['texture']['temp_sd'],dtype=np.float64);days=np.asarray(record['observed_days'],dtype=np.float64)
 if tmean.shape!=(30,12) or sd.shape!=(30,12) or days.shape!=(30,12) or not np.isfinite(tmean).all() or not np.isfinite(sd).all() or not np.isfinite(days).all() or np.any(days<=0):raise Error('invalid candidate-fit texture')
 covariance=np.cov(tmean,rowvar=False,ddof=1);sampling=np.mean(sd*sd/days,axis=0);residual=covariance-np.diag(sampling);return (residual+residual.T)/2.0
def validate(m:dict[str,Any])->None:
 d=json.loads((A15/'development-decision-v1.json').read_text())
 if m['confirmation_target_access'] is not False or m['expected']!={'fit_objects':1200,'objects_per_regime':200,'regimes':6,'downstream_rows':640} or m['hash_half_loading_difference_max_c']!=0.25 or d['disposition']!='TRANSFERRED_AR1_FRESH_BURN_VALIDATED':raise Error('manifest or authority invalid')
 for k,p in DEPS.items():
  if sha(p)!=m['dependencies'][k]:raise Error(f'dependency drift: {k}')
def source(commit:str)->dict[str,str]:
 head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip();remote=subprocess.check_output(['git','rev-parse','origin/main'],cwd=ROOT,text=True).strip()
 if commit!=head or commit!=remote or len(commit)!=40:raise Error('source not exact published main')
 for p in (Path(__file__),HERE/'test_analyze.py',MANIFEST,HERE.parent/'package.md',ROOT/'docs/specifications/SPEC-A11-REGIME-LOADING-TRANSFER.md',ROOT/'docs/exec-plans/20261208-a11e16-regime-loading-transfer.md'):
  rel=p.relative_to(ROOT).as_posix()
  if subprocess.check_output(['git','show',f'{commit}:{rel}'],cwd=ROOT)!=p.read_bytes():raise Error(f'working source differs: {rel}')
 return {'source_commit':commit,'source_tree':subprocess.check_output(['git','rev-parse',f'{commit}^{{tree}}'],cwd=ROOT,text=True).strip()}
def summary(rows:list[dict[str,Any]],gate:dict[str,Any],station_gate:bool=False)->dict[str,Any]:
 ratios={k:float(np.median([r['candidate_metrics'][k] for r in rows]))/max(float(np.median([r['faithful_metrics'][k] for r in rows])),1e-12) for k in METRICS};improved=sum(r['candidate_metrics']['annual_temperature_dispersion_error']<r['faithful_metrics']['annual_temperature_dispersion_error'] for r in rows);out={'metric_median_ratios_candidate_over_faithful':ratios,'annual_improved':improved,'annual_improvement_fraction':improved/len(rows)};passed=ratios['annual_temperature_dispersion_error']<=gate['annual_max'] and all(ratios[k]<=gate['noninferiority_max'] for k in NONANNUAL) and out['annual_improvement_fraction']>=gate['improvement_fraction_min']
 if station_gate:
  sr={s:float(np.median([r['candidate_metrics']['annual_temperature_dispersion_error'] for r in rows if r['station_id']==s]))/max(float(np.median([r['faithful_metrics']['annual_temperature_dispersion_error'] for r in rows if r['station_id']==s])),1e-12) for s in sorted({r['station_id'] for r in rows})};out['station_annual_error_ratios']=sr;passed=passed and max(sr.values())<=gate['station_annual_max']
 out['passes']=bool(passed);return out
def fit_loadings(fit:list[dict[str,Any]],m:dict[str,Any])->dict[str,Any]:
 groups=defaultdict(list)
 for r in fit:groups[r['regime']].append({'point_id':r['point_id'],'half':half(r['point_id']),'residual':residual_covariance(r)})
 if len(fit)!=m['expected']['fit_objects'] or len(groups)!=m['expected']['regimes'] or any(len(v)!=m['expected']['objects_per_regime'] for v in groups.values()):raise Error('candidate-fit group count mismatch')
 regime={};halves={};differences={}
 for name,rows in sorted(groups.items()):
  regime[name]=leading_loading(np.median(np.stack([r['residual'] for r in rows]),axis=0));halves[name]={str(h):leading_loading(np.median(np.stack([r['residual'] for r in rows if r['half']==h]),axis=0)) for h in (0,1)};differences[name]=max(abs(a-b) for a,b in zip(halves[name]['0'],halves[name]['1']))
 stable=all(v<=m['hash_half_loading_difference_max_c'] for v in differences.values());return {'schema_version':'a11e16-loading-fit-1','candidate_fit_count':len(fit),'candidate_fit_residual_sha256':canon([{'point_id':r['point_id'],'regime':r['regime'],'residual':residual_covariance(r).tolist()} for r in sorted(fit,key=lambda x:x['point_id'])]),'regime_loading_c':regime,'hash_half_loading_c':halves,'hash_half_max_abs_difference_c':differences,'stability_passes':stable,'confirmation_target_series_accessed':False}
def analyze(m:dict[str,Any])->tuple[dict[str,Any],dict[str,Any],dict[str,Any],dict[str,Any]]:
 a14=load('a11e16_a14',A14/'analyze.py');fit,_,preflight=a14.load_observed();loading_fit=fit_loadings(fit,m);bundle=json.loads((A15/'replay-input-bundle-v1.json').read_text());oracle=json.loads((A15/'thermal-loading-bundle-v1.json').read_text())['stations'];oracle_by={r['station_id']:r for r in oracle};a15=load('a11e16_a15',A15/'execute.py');a9=load('a11e16_a9',A9);metric=load('a11e16_metric',A5);weights=np.asarray([31,28,31,30,31,30,31,31,30,31,30,31],dtype=np.float64);weights/=weights.sum();rows=[]
 predicted={r['station_id']:loading_fit['regime_loading_c'][r['regime']] for r in oracle};target=[x for r in oracle for x in r['loading_c']];estimate=[x for r in oracle for x in predicted[r['station_id']]];mae=float(np.mean(np.abs(np.asarray(estimate)-np.asarray(target))));zero=float(np.mean(np.abs(target)))
 for r in bundle['rows']:
  states=a15.ar1(r['innovations'],r['phi']);q=a9.balanced_tenths(np.asarray(predicted[r['station_id']]),states);f=np.asarray(r['faithful_tmean']);p=np.asarray(r['faithful_precipitation']);obs={'tmean':np.asarray(r['observed_tmean']),'precipitation':np.asarray(r['observed_precipitation'])};rows.append({'station_id':r['station_id'],'regime':r['regime'],'cohort_id':r['cohort_id'],'candidate_index':r['candidate_index'],'burn':r['burn'],'delta_tenths_sha256':canon(q.tolist()),'balanced_delta_sum_tenths':[int(x) for x in q.sum(axis=0)],'faithful_metrics':a9.metrics(p,f,obs,weights,metric),'candidate_metrics':a9.metrics(p,f+q/10.0,obs,weights,metric)})
 if len(rows)!=m['expected']['downstream_rows'] or any(any(x for x in r['balanced_delta_sum_tenths']) for r in rows):raise Error('downstream grid invalid')
 overall=summary(rows,m['gate'],True);cohorts={str(c):summary([r for r in rows if r['cohort_id']==c],m['gate']) for c in range(4)};cohort_pass=all(x['passes'] for x in cohorts.values());mae_pass=mae<zero;passed=loading_fit['stability_passes'] and mae_pass and overall['passes'] and cohort_pass;disp='REGIME_LOADING_TRANSFER_SUPPORTED' if passed else 'LOADING_NONDEPLOYABLE_RETIRE_THERMAL_CAMPAIGN';decision={'schema_version':'a11e16-decision-1','terminal':'EXECUTED-COMPLETE','disposition':disp,'loading_mae_c':mae,'zero_loading_mae_c':zero,'loading_mae_improves_zero':mae_pass,'stability_passes':loading_fit['stability_passes'],'overall':overall,'cohorts':cohorts,'cohort_stability_passes':cohort_pass,'fresh_burn_fully_transferred_validation_authorized':passed,'confirmation_authorized':False,'production_authorized':False};evidence={'schema_version':'a11e16-evidence-1','record_count':len(rows),'loading_fit':loading_fit,'rows':rows,'decision':decision,'confirmation_target_series_accessed':False};evidence['evidence_sha256']=canon(evidence);pre={'schema_version':'a11e16-preflight-1','candidate_fit':preflight['fit'],'fitting_role':'candidate_fit','fitting_object_count':len(fit),'regime_counts':{g:sum(r['regime']==g for r in fit) for g in sorted({r['regime'] for r in fit})},'confirmation_target_series_accessed':False};return pre,loading_fit,evidence,decision
def main()->None:
 p=argparse.ArgumentParser();p.add_argument('--source-commit');p.add_argument('--execute',action='store_true');p.add_argument('--replay',action='store_true');p.add_argument('--validate-manifest',action='store_true');a=p.parse_args();m=json.loads(MANIFEST.read_text());validate(m)
 if a.validate_manifest:print(canon(m));return
 if not a.source_commit or a.execute==a.replay:p.error('choose execute or replay with source commit')
 src=source(a.source_commit);runtime={'python':platform.python_version(),'numpy':np.__version__,'system':platform.system(),'machine':platform.machine()}
 if runtime!=m['runtime']:raise Error(f'runtime drift {runtime}')
 pre,fit,evidence,decision=analyze(m)
 for n,v in [('calendar-missingness-preflight-v1.json',pre),('loading-fit-v1.json',fit),('transfer-evidence-v1.json',evidence),('transfer-decision-v1.json',decision)]:write(HERE/n,v)
 write(HERE/'execution-receipt-v1.json',{'schema_version':'a11e16-execution-receipt-1','mode':'replay' if a.replay else 'execute',**src,'runtime':runtime,'inputs':{k:sha(v) for k,v in DEPS.items()},'outputs':{n:sha(HERE/n) for n in ('calendar-missingness-preflight-v1.json','loading-fit-v1.json','transfer-evidence-v1.json','transfer-decision-v1.json')},'confirmation_target_series_accessed':False})
if __name__=='__main__':main()
