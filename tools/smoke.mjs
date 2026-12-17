// Mock the SDK 0.6 host ABI; verifies wasm execution and tree text, not GPU rendering.
import fs from 'node:fs';
import assert from 'node:assert/strict';
const wasm = process.argv[2];
if (!wasm) throw Error('Usage: node tools/smoke.mjs path/to/pid_departures.wasm');
const manifest=JSON.parse(fs.readFileSync(new URL('../manifest.json',import.meta.url)));
for (const [key,def] of Object.entries(manifest.params)) {
 if (def.type==='string') {
  assert.equal(def.optional,true,key+' must be optional');
  assert.equal(def.default_value,undefined,key+' must have no seeded value');
  assert(!('required' in def),key+' must not use obsolete property');
 }
}
const mod = new WebAssembly.Module(fs.readFileSync(wasm));
let instance, paramsVersion=1n, credentialVersion=1n, now=1767225600n, nextId=1, tree, snapshots, requests=[];
let settings={stops:'Vozovna Žižkov', cis_ids:'62901', stop_ids:'U837Z1P', title:'Tabule', demo:false};
let bound=false, tap=false;
function u16(n){const b=Buffer.alloc(2);b.writeUInt16LE(n);return b}
function u32(n){const b=Buffer.alloc(4);b.writeUInt32LE(n);return b}
function str(s){const b=Buffer.from(s);return Buffer.concat([u16(b.length),b])}
function paramBytes(){return Buffer.concat([u32(Object.keys(settings).length),...Object.entries(settings).map(([k,v])=>v===null?Buffer.concat([Buffer.from([4]),str(k)]):typeof v==='boolean'?Buffer.concat([Buffer.from([3]),str(k),Buffer.from([Number(v)])]):Buffer.concat([Buffer.from([0]),str(k),u32(Buffer.byteLength(v)),Buffer.from(v)]))])}
function credentialBytes(){return bound?Buffer.concat([u32(1),str('golemio'),str('generic-token'),str('test')]):u32(0)}
function mem(){return Buffer.from(instance.exports.memory.buffer)}
function copy(data,p,cap){if(cap>=data.length&&p) data.copy(mem(),p);return data.length}
function text(p,n){return mem().subarray(p,p+n).toString('utf8')}
function fetch(delay,timeout,mp,ml,up,ul,hp,hl){let id=nextId++;requests.push({id,delay,method:text(mp,ml),url:text(up,ul),headers:text(hp,hl)});return id;}
let env=Object.fromEntries(WebAssembly.Module.imports(mod).map(({name})=>[name,()=>0]));
Object.assign(env,{
 host_params_version:()=>paramsVersion, host_credentials_version:()=>credentialVersion,
 host_params_snapshot:(p,c)=>copy(paramBytes(),p,c),host_credentials_snapshot:(p,c)=>copy(credentialBytes(),p,c),
 host_widget_size:()=>1280n<<32n|480n,host_widget_viewport_shape:()=>0,
 host_get_system_time:p=>mem().writeBigInt64LE(now,p),
 host_tz_wall_clock:(_n,_p,_l,out)=>{Buffer.from([234,7,1,1,1,0,0,3]).copy(mem(),out);return 0;},
 host_submit_tree:(p,n,w,h)=>{assert.equal(w,1280);assert.equal(h,480);tree=Buffer.from(mem().subarray(p,p+n));},
 host_get_touch_click:(p,n,out)=>{
    if(!tap || text(p,n)!=='pid-board') return 0;
    tap=false;[1000,30,1280,480].forEach((value,i)=>mem().writeFloatLE(value,out+4*i));return 1;
 },
 host_fetch:(...args)=>fetch(0,...args),host_fetch_after:fetch,host_fetch_cancel:()=>1,
});
instance=new WebAssembly.Instance(mod,{env});
const ex=instance.exports;
assert.equal(ex.__bmc_sdk_init(),6n<<16n);
ex.init();ex.render(0);
assert(tree.includes(Buffer.from('Přiřaďte účet Golemio')));
assert.equal(requests.length,0);
settings.lines='not a line';settings.directions='nonexistent';settings.demo=true;paramsVersion++;ex.on_params_update();ex.render(0);
assert(tree.includes(Buffer.from('DEMO — fiktivní odjezdy')));
assert(!tree.includes(Buffer.from('ŽIVÁ DATA')));
assert(!tree.includes(Buffer.from('ZKUSIT DEMO')));
assert(tree.includes(Buffer.from('Bílá Hora')));
assert.equal(requests.length,0);
settings.lines='';settings.directions='';settings.demo=false;paramsVersion++;ex.on_params_update();
bound=true;credentialVersion++;ex.on_credentials_update();
assert.equal(requests.length,1);
const req=requests.at(-1);
assert(req.url.startsWith('https://api.golemio.cz/v2/pid/departureboards?cisIds=62901&'));
assert(!req.url.includes('names=') && !req.url.includes('&ids='));
assert(req.headers.includes('X-Access-Token: {{ credential.golemio.token }}'));
function respond(id,status,obj){const b=Buffer.from(JSON.stringify(obj));const p=ex.__alloc(b.length);b.copy(mem(),p);ex.__on_fetch_response(id,status,p,b.length);}
respond(req.id,200,{departures:[{route:{short_name:'22',type:0},trip:{id:'test',headsign:'Bílá Hora',is_canceled:false},stop:{id:'U1Z1P'},departure_timestamp:{scheduled:'2026-01-01T00:02:00Z',predicted:'2026-01-01T00:04:00Z'},delay:{is_available:true,seconds:120}}]});
ex.render(0);
assert(tree.includes(Buffer.from('Bílá Hora')));
assert(tree.includes(Buffer.from('4 min')));
assert(!tree.includes(Buffer.from('ZKUSIT DEMO')));
assert(!tree.includes(Buffer.from('ŽIVÁ DATA')));
now+=60n;ex.render(0);assert(tree.includes(Buffer.from('3 min')));
respond(requests.at(-1).id,503,{});ex.render(0);assert(tree.includes(Buffer.from('HTTP 503: Chyba serveru Golemio')));
now+=300n;ex.render(0);assert(tree.includes(Buffer.from('Data jsou příliš stará')));
assert(!tree.includes(Buffer.from('Bílá Hora')));
respond(requests.at(-1).id,1001,{});ex.render(0);assert(tree.includes(Buffer.from('SDK 1001')));
respond(requests.at(-1).id,0,{});ex.render(0);assert(tree.includes(Buffer.from('SDK 0')));
const before=requests.length;
tap=true;ex.render(0);ex.render(0);
assert(!tree.includes(Buffer.from('DEMO — fiktivní odjezdy')));
assert(!tree.includes(Buffer.from('ZKUSIT DEMO')));
assert.equal(requests.length,before);
assert(tap, 'canvas must not consume touches');
tap=false;
settings.demo=true;paramsVersion++;ex.on_params_update();ex.render(0);
assert(tree.includes(Buffer.from('DEMO — fiktivní odjezdy')));
assert(!tree.includes(Buffer.from('ŽIVÁ DATA')));
assert.equal(requests.length,before);
settings.demo=false;paramsVersion++;ex.on_params_update();ex.render(0);
assert(tree.includes(Buffer.from('Načítám odjezdy')));
assert.equal(requests.length,before+1);
respond(requests.at(-1).id,200,{departures:[],stops:[{stop_id:'U837Z1P',stop_name:'Vozovna Žižkov'}]});ex.render(0);
assert(tree.includes(Buffer.from('Golemio vrátilo 0 odjezdů')));
assert(tree.includes(Buffer.from('API: 0')));
// Restart from a fully configured state, as on scene startup.
now=1767225600n; requests=[];settings={stops:null,stop_ids:null,cis_ids:'62901',title:null,lines:null,directions:null,demo:false};
bound=true;paramsVersion++;credentialVersion++;
instance=new WebAssembly.Instance(mod,{env});
const cold=instance.exports;
assert.equal(cold.__bmc_sdk_init(),6n<<16n);
cold.init();cold.render(0);
assert(tree.includes(Buffer.from('Načítám odjezdy')));
assert(requests.at(-1).url.includes('cisIds=62901'));
assert(requests.at(-1).url.includes('limit=20'));
function coldRespond(obj) {
 const b=Buffer.from(JSON.stringify(obj)),p=cold.__alloc(b.length);
 b.copy(mem(),p); cold.__on_fetch_response(requests.at(-1).id,200,p,b.length);cold.render(0);
}
const realisticRows=Array.from({length:20},(_,i)=>({
 route:{short_name:String(9+i%3),type:0,is_night:false,is_regional:false,id:'L'+i},
 trip:{id:'trip-'+i,headsign:'Spoj '+i+' – Vozovna Žižkov',is_canceled:false,is_at_stop:false,wheelchair_accessible:true},
 stop:{id:'U837Z1P',platform_code:'A',sequence:i},
 departure_timestamp:{scheduled:'2026-01-01T00:02:00Z',predicted:'2026-01-01T00:04:00Z'},
 arrival_timestamp:{scheduled:'2026-01-01T00:01:00Z',predicted:'2026-01-01T00:03:00Z'},
 delay:{is_available:true,seconds:120,minutes:2},
 last_stop:{id:'U837Z1P',name:'Vozovna Žižkov'},origin_timestamp:{scheduled:'2026-01-01T00:00:00Z'}
}));
coldRespond({departures:realisticRows,stops:[{stop_id:'U837Z1P',stop_name:'Vozovna Žižkov'}]});
assert(tree.includes(Buffer.from('Spoj 0')));
assert(tree.includes(Buffer.from('20 spojů')));
for(let i=0;i<5;i++) assert(tree.includes(Buffer.from('Spoj '+i+' –')));
for(let i=5;i<20;i++) assert(!tree.includes(Buffer.from('Spoj '+i+' –')));

assert(tree.includes(Buffer.from('Vozovna Žižkov')));
const requestCount=requests.length;
settings.lines='Prázdné';settings.directions=' PRÁZDNÉ ';paramsVersion++;cold.on_params_update();cold.render(0);
assert(tree.includes(Buffer.from('Spoj 0')));
assert.equal(requests.length,requestCount);
settings.lines='9999';paramsVersion++;cold.on_params_update();cold.render(0);
assert(tree.includes(Buffer.from('Žádná z vybraných linek')));
assert(!tree.includes(Buffer.from('Spoj 0')));
settings.lines=null;settings.directions=null;paramsVersion++;cold.on_params_update();cold.render(0);
assert(tree.includes(Buffer.from('Spoj 0')));
assert.equal(requests.length,requestCount);
coldRespond({departures:[],oversize:'x'.repeat(32768)});
assert(tree.includes(Buffer.from('Příliš velká odpověď')));
const beforeClear=requests.length;
settings.cis_ids=null;paramsVersion++;cold.on_params_update();cold.render(0);
assert(tree.includes(Buffer.from('Zadejte platný název, CIS ID nebo GTFS ID')));
assert.equal(requests.length,beforeClear);
console.log('WASM smoke test OK: five visible departures out of 20, manifest optional fields, null parameters, legacy empty filters, real filter and clear, unset stop, configured cold start, 20 realistic rows, oversize guard, CIS priority, empty response diagnostics, demo with filters, credential header, live response, countdown, stale expiry, HTTP/SDK errors, no touch toggle, admin-only demo.');
