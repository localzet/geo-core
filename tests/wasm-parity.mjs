import assert from 'node:assert/strict';
import {readFileSync, writeFileSync} from 'node:fs';
import {spawnSync} from 'node:child_process';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {createKernel} from '../sdk/ts/dist/index.js';
const wasm = await import(pathToFileURL(resolve(process.argv[2], 'geo_wasm.js')).href);
const bindings = wasm.default ?? wasm;
const kernel = createKernel(bindings);
const cases = JSON.parse(readFileSync('fixtures/parity-v1.json', 'utf8'));
const cli = process.argv[3];
const report = {version: kernel.version, ratio_tolerance: 2e-6, cases: [], passed: false};
function same(a,b,path='') {
  if(typeof a==='number' && typeof b==='number') {
    assert.ok(Number.isFinite(a) && Number.isFinite(b));
    const tol = path.endsWith('_approx') ? 2e-6 * Math.max(1,Math.abs(b)) : 2e-6;
    assert.ok(Math.abs(a-b)<=tol, path+': '+a+' != '+b);
  } else if(a && b && typeof a==='object' && typeof b==='object') {
    assert.equal(Array.isArray(a),Array.isArray(b),path);
    assert.deepEqual(Object.keys(a).sort(),Object.keys(b).sort(),path);
    for(const k of Object.keys(a)) same(a[k],b[k],path+'.'+k);
  } else assert.equal(a,b,path);
}
function native(command,q) {
  const p=spawnSync(cli,[command],{input:JSON.stringify(q),encoding:'utf8',maxBuffer:32*1024*1024});
  assert.equal(p.status,0,p.stderr);
  return JSON.parse(p.stdout);
}
try {
  for(const c of cases) {
    same(kernel.compare(c.request),native('compare',c.request));
    report.cases.push(c.name);
  }
  const group=JSON.parse(readFileSync('fixtures/group-exact.json','utf8'));
  same(kernel.group(group),native('group',group));report.cases.push('group');
  const ambiguous=structuredClone(group);
  ambiguous.right.features.push({...ambiguous.right.features[0],id:'second'});
  same(kernel.group(ambiguous),native('group',ambiguous));report.cases.push('group_ambiguous');
  assert.throws(()=>bindings.compare_json('not json'));
  assert.throws(()=>bindings.group_json('{}'));
  const bad=structuredClone(group);bad.right.source.kind='cadastral';
  assert.throws(()=>kernel.group(bad));
  const tooLarge=' '.repeat(32*1024*1024+1);
  assert.throws(()=>bindings.compare_json(tooLarge));
  report.passed=true;
} finally {
  writeFileSync('wasm-parity-report.json',JSON.stringify(report,null,2)+'\n');
}
console.log('Native/WASM parity PASS:',report.cases.length,'cases; invalid requests rejected');
