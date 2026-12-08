import {chromium} from 'playwright';
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import assert from 'node:assert/strict';
const wasmDir=resolve(process.argv[2]);
const files = new Map([
  ['/geo_wasm.js',[resolve(wasmDir,'geo_wasm.js'),'text/javascript']],
  ['/geo_wasm_bg.wasm',[resolve(wasmDir,'geo_wasm_bg.wasm'),'application/wasm']],
  ['/index.js',[resolve('sdk/ts/dist/index.js'),'text/javascript']],
  ['/exact.json',[resolve('fixtures/exact.json'),'application/json']],
  ['/group.json',[resolve('fixtures/group-exact.json'),'application/json']]
]);
const server=createServer(async(req,res)=>{
  try {
    if(req.url==='/') {res.writeHead(200,{'content-type':'text/html'});res.end('<!doctype html><title>Local WASM smoke</title>');return;}
    const f=files.get(req.url);
    if(!f){res.writeHead(404);res.end();return;}
    res.writeHead(200,{'content-type':f[1]});res.end(await readFile(f[0]));
  } catch {res.writeHead(500);res.end();}
});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
let browser;
try {
  browser=await chromium.launch({headless:true});
  const page=await browser.newPage();
  await page.goto('http://127.0.0.1:'+server.address().port);
  const result=await page.evaluate(async()=>{
    const wasm=await import('/geo_wasm.js');
    await wasm.default();
    const {createKernel}=await import('/index.js');
    const k=createKernel(wasm);
    const q=await fetch('/exact.json').then(r=>r.json());
    const g=await fetch('/group.json').then(r=>r.json());
    const c=k.compare(q), paired=k.group(g);
    let rejected=false;try{wasm.compare_json('{}')}catch{rejected=true}
    return {status:c.matches[0].status,iou:c.matches[0].candidates[0].metrics.iou,legal:c.legal_confirmation,pairs:paired.pairs.length,rejected,version:k.version};
  });
  assert.equal(result.status,'strong_candidate');assert.ok(Math.abs(result.iou-1)<2e-6);assert.equal(result.legal,false);assert.equal(result.pairs,1);assert.equal(result.rejected,true);
  console.log('Real Chromium WASM/TypeScript smoke PASS',JSON.stringify(result));
} finally {await browser?.close();await new Promise(r=>server.close(r))}
