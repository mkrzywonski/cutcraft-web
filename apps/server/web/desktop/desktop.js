// Browser transport only. Geometry and all desktop widgets are drawn by the Rust UI.
// Mutations retain the exact request through a lost reply; no optimistic project state.
import init, {start} from '/desktop/pkg/cutcraft_ui.js';
const PROTOCOL=9;
let modelVersion=0,pictureVersion=0,repaint=null,repaintQueued=false;
const trackedObjects=new WeakMap(),rawObjects=new WeakMap(),modelValues=new Map();
const raw=value=>value && typeof value==='object'?(rawObjects.get(value)||value):value;
function modelChanged(){
 modelVersion++;
 if(repaint && !repaintQueued){repaintQueued=true;requestAnimationFrame(()=>{repaintQueued=false;repaint?.();});}
}
// Nested interaction state (preferences, recovery flags) also wakes the canvas. The
// transport remains the only writer; the canvas still submits validated commands.
function tracked(value){
 if(!value || typeof value!=='object')return value;
 if(trackedObjects.has(value))return trackedObjects.get(value);
 const proxy=new Proxy(value,{
  get:(target,key)=>tracked(Reflect.get(target,key)),
  set:(target,key,next)=>{
   next=raw(next);
   if(Object.is(raw(target[key]),next))return true;
   if(target===modelData && next!==null && typeof next==='object'){
    const signature=JSON.stringify(next);
    const previous=modelValues.has(key)?modelValues.get(key):JSON.stringify(target[key]);
    if(previous===signature)return true;
    modelValues.set(key,signature);
   }else if(target===modelData){
    modelValues.delete(key);
   }else{
    modelValues.clear();
   }
   const changed=Reflect.set(target,key,next);
   if(changed){if(target===modelData && key==='picture')pictureVersion++;modelChanged();}
   return changed;
  },
  deleteProperty:(target,key)=>{if(!Object.hasOwn(target,key))return true;const changed=Reflect.deleteProperty(target,key);if(changed){modelValues.clear();modelChanged();}return changed;}
 });
 trackedObjects.set(value,proxy);trackedObjects.set(proxy,proxy);rawObjects.set(proxy,value);return proxy;
}
const modelData={pages:{},origin:globalThis.location?.origin||"",snapshot:{protocol:PROTOCOL,incarnation:"",revision:0,materials:[]},geometry:{id:""},state:{},uploads:{},me:{},connected:false,pending:false,message:'',result:{},result_id:0,picture:'',picture_id:''};
const model=tracked(modelData);
try{model.preferences=JSON.parse(localStorage.getItem("cutcraft.desktop")||"{}");}catch{model.preferences={};}
let controls={},refreshing=false,live=null,uploadMode={},pictureFlight=false,pictureWanted=null,recoveryFlight=null,historyFlight=null,privateEpoch=0,fontCatalog=null,fontQuery='',fontGeneration=0,refreshFlight=null,refreshAgain=false,snapshotFloor=null;
const key=()=>crypto.randomUUID?.()||Array.from(crypto.getRandomValues(new Uint8Array(16)),x=>x.toString(16).padStart(2,'0')).join('');
function csrf(){return document.cookie.split(';').map(s=>s.trim()).find(s=>s.startsWith('cpi_csrf='))?.split('=').slice(1).join('=')||'';}
async function api(path,method='GET',body,signal){
 const headers={'x-cutcraft-protocol':String(PROTOCOL),'x-csrf-token':decodeURIComponent(csrf())};
 if(body!==undefined && !(body instanceof FormData))headers['content-type']='application/json';
 const r=await fetch(path,{method,credentials:'same-origin',headers,signal,body:body instanceof FormData?body:body===undefined?undefined:JSON.stringify(body)});
 const value=r.status===204?{}:await r.json();
 if(!r.ok || value.answer==='refused'){const e=new Error(value.message||`Request failed (${r.status})`);e.code=value.code||value.error;e.status=r.status;throw e;}return value;
}
function request(id,params={}){return{id,params,key:key(),incarnation:model.snapshot.incarnation,revision:model.snapshot.revision};}
async function command(id,params={},fence={}){
 const body={...request(id,params),...Object.fromEntries(Object.entries(fence).filter(([,value])=>value!==undefined))},epoch=privateEpoch;
 const accepted=reply=>{if(epoch===privateEpoch && body.incarnation===model.snapshot.incarnation && Number.isSafeInteger(reply.revision))snapshotFloor={incarnation:body.incarnation,revision:Math.max(snapshotFloor?.incarnation===body.incarnation?snapshotFloor.revision:0,reply.revision)};return reply;};
 try{return accepted(await api('/api/v1/design/command','POST',body));}
 catch(e){if(e instanceof TypeError){model.message='Connection lost. Checking whether your change was applied…';const answer=await api(`/api/v1/design/lookup/${body.key}`);if(answer.answer==='applied')return accepted(answer);if(answer.answer==='refused')throw new Error(answer.message);throw new Error('The change was not applied. Review the current project and try again.');}throw e;}
}
const startStorageKey=owner=>'cutcraft.pending-start.'+encodeURIComponent(owner);
const uncertainStartMessage='Start is not confirmed. Check the cutter before trying again.';
function restoreStart(){
 model.start_recovery=null;
 if(!model.me.principal)return;
 try{const saved=JSON.parse(sessionStorage.getItem(startStorageKey(model.me.principal))||'null');
  if(saved!==null){if(saved.owner!==model.me.principal || !saved.cutter || !saved.body?.key)throw new Error('Invalid saved Start');model.start_recovery=saved;}
 }catch{model.start_recovery={owner:model.me.principal,unreadable:true};}
}
function sameStart(saved){
 try{return JSON.parse(sessionStorage.getItem(startStorageKey(saved.owner))||'null')?.body?.key===saved.body?.key;}catch{return false;}
}
function saveStart(saved){
 // Store before sending motion, so reload cannot turn an unknown outcome into a new Start.
 sessionStorage.setItem(startStorageKey(saved.owner),JSON.stringify(saved));
 if(model.me.principal===saved.owner)model.start_recovery={...saved};
}
function clearStart(saved){
 if(!sameStart(saved))return false;
 sessionStorage.removeItem(startStorageKey(saved.owner));
 if(model.me.principal===saved.owner)model.start_recovery=null;
 return true;
}
function startFenced(saved,state){
 const v=state.cutters?.find(c=>c.id===saved.cutter)?.view;
 return (state.boot!==undefined && state.boot!==saved.body.boot) ||
  (v?.action_epoch!==undefined && v.action_epoch!==saved.body.action_epoch) ||
  (v?.mat?.generation!==undefined && v.mat.generation!==saved.body.generation);
}
async function reconcileStart(state){
 const saved=model.start_recovery;
 if(model.pending || !saved || saved.unreadable || !startFenced(saved,state))return;
 // Observe the invalidating fence BEFORE lookup: an admission also advances the epoch.
 // A subsequent missing receipt means a late copy cannot start with the old fence.
 await lookupStart(saved,true);
}
function queueStartReconciliation(state){
 const saved=model.start_recovery;
 if(recoveryFlight || model.pending || !saved || saved.unreadable || !startFenced(saved,state))return;
 // A receipt lookup is independent of project refresh and the live connection.
 recoveryFlight=reconcileStart(state).catch(e=>{
  if(model.me.principal===saved.owner && sameStart(saved))model.message=e.message;
 }).finally(()=>{recoveryFlight=null;});
}
async function lookupStart(saved,retire=false){
 try{
  const result=await api(`/api/v1/cutters/${encodeURIComponent(saved.cutter)}/starts/${encodeURIComponent(saved.body.key)}`,'GET',undefined,AbortSignal.timeout(10000));
  if(result.answer==='started'){
   if(clearStart(saved) && retire && model.me.principal===saved.owner)model.message='The original Start was confirmed.';
   return true;
  }
 }catch(e){
  if(e.status===409){clearStart(saved);throw e;}
  const missing=e.status===404 && e.code==='start-not-found';
  if(missing && retire){
   if(clearStart(saved) && model.me.principal===saved.owner)model.message='The earlier Start can no longer run. Inspect the cutter before preparing another cut.';
   return true;
  }
  saved.lookup_failed=e instanceof TypeError || e.status>=500 || e.name==='TimeoutError' || e.name==='AbortError';
  const current=sameStart(saved);
  if(current)saveStart(saved);
  if(current && saved.lookup_failed && model.me.principal===saved.owner)model.connected=false;
  if(e.status===401 || e.status===403){
   if(current && model.me.principal===saved.owner){clearPrivate();model.me.login_required=true;model.connected=true;}
   throw e;
  }
  if(!missing)throw new Error(uncertainStartMessage);
 }
 return false;
}
async function sendStart(saved){
 if(model.me.principal!==saved.owner)throw new Error('The account changed. No Start was sent.');
 if(!sameStart(saved))throw new Error('This Start was already resolved. No Start was sent.');
 try{await api(`/api/v1/cutters/${encodeURIComponent(saved.cutter)}/start`,'POST',saved.body);clearStart(saved);}
 catch(e){
  if(e.status>=400 && e.status<500){clearStart(saved);throw e;}
  if(await lookupStart(saved))return;
  throw new Error(uncertainStartMessage);
 }
}
// Server data for the Library, Cutters and Settings screens, kept by key for the Rust UI.
async function fetchPage(key,path){
 if(!String(path).startsWith('/api/v1/'))return;
 const epoch=privateEpoch;
 try{const value=await api(path);if(epoch===privateEpoch)model.pages={...model.pages,[key]:value};}
 catch(e){if(epoch===privateEpoch)model.pages={...model.pages,[key]:{error:e.message}};}
}
// Pictures (thumbnails and previews) for those screens, fetched once and handed over as base64.
const thumbs=new Map();
function thumb(path){
 const known=thumbs.get(path);
 if(known!==undefined)return typeof known==='string'?known:'';
 if(!String(path).startsWith('/api/v1/'))return '';
 const epoch=privateEpoch;thumbs.set(path,null);
 raster(path).then(buffer=>{
  if(epoch!==privateEpoch)return;
  const bytes=new Uint8Array(buffer);let s='';for(let i=0;i<bytes.length;i+=8192)s+=String.fromCharCode(...bytes.subarray(i,i+8192));
  thumbs.set(path,btoa(s));modelChanged();
 }).catch(()=>{if(epoch===privateEpoch)thumbs.set(path,false);});
 return '';
}
// The server draws thumbnails and previews as SVG; the Rust UI decodes raster images only. The
// picture loads from its own address (the policy allows same-origin images, not blob: ones).
async function raster(path){
 const image=new Image();image.src=path;await image.decode();
 const scale=Math.min(4,640/Math.max(image.naturalWidth||1,image.naturalHeight||1));
 const canvas=document.createElement('canvas');canvas.width=Math.max(1,Math.round((image.naturalWidth||320)*scale));canvas.height=Math.max(1,Math.round((image.naturalHeight||320)*scale));
 canvas.getContext('2d').drawImage(image,0,0,canvas.width,canvas.height);
 return await (await new Promise(resolve=>canvas.toBlob(resolve,'image/png'))).arrayBuffer();
}
const when=unix=>unix>0?new Date(unix*1000).toLocaleString([], {dateStyle:'medium',timeStyle:'short'}):'never';
function clearPicture(){model.picture='';model.picture_id='';model.picture_source='';model.picture_region=null;model.picture_key='';pictureWanted=null;}
function queueCutHistory(){
 const owner=model.me.principal,cutter=model.selectedCutter,epoch=privateEpoch;
 if(historyFlight || !owner || !cutter || !['cut','test-cut'].includes(model.snapshot.ui?.screen))return;
 historyFlight=api(`/api/v1/cutters/${encodeURIComponent(cutter)}/history`,'GET',undefined,AbortSignal.timeout(5000)).then(history=>{
  if(privateEpoch!==epoch || model.me.principal!==owner || model.selectedCutter!==cutter)return;
  for(const record of history.executions)record.when=new Date(record.started*1000).toLocaleString();
  model.cut_history=history;model.history_error='';
 }).catch(()=>{
  if(privateEpoch===epoch && model.me.principal===owner && model.selectedCutter===cutter){model.cut_history={};model.history_error='Cut outcomes are unavailable. Retrying…';}
 }).finally(()=>{historyFlight=null;});
}
function clearPrivate(){model.last_execution_preview={};model.cutter_request='';model.stopping_cutter='';model.cancelling=false;document.querySelector("#font-file")?.remove();
 privateEpoch++;snapshotFloor=null;fontCatalog=null;fontQuery='';
 model.snapshot={protocol:PROTOCOL,incarnation:'',revision:0,materials:[]};model.geometry={id:''};model.cut_preview={};model.cut_history={};model.history_error='';model.state={};model.uploads={};model.fonts={};model.result={};model.pages={};thumbs.clear();
 model.start_recovery=null;clearPicture();document.title='CutCraft';live?.close();live=null;
}
function pollRefresh(){if(!refreshing)void refresh();}
async function refresh(){
 if(refreshing){refreshAgain=true;return refreshFlight;}
 refreshing=true;
 refreshFlight=(async()=>{do{refreshAgain=false;await refreshOnce();}while(refreshAgain);})()
  .finally(()=>{refreshing=false;refreshFlight=null;});
 return refreshFlight;
}
async function refreshOnce(){
 const epoch=privateEpoch;
 const initialCopy=model.cut_preview?.copy?.id;
 try{
  const me=await api('/api/v1/me');
  if(epoch!==privateEpoch){refreshAgain=true;return;}
  if(model.me.mode!==me.mode || model.me.principal!==me.principal)clearPrivate();
  model.me={...me,login_required:me.mode==='users'&&!me.user};
  if(model.me.login_required || me.must_change || me.mode==='locked'){clearPrivate();model.connected=true;return;}
  const readEpoch=privateEpoch;
  const [snapshot,state]=await Promise.all([api('/api/v1/design/snapshot'),api('/api/v1/state')]);
  if(readEpoch!==privateEpoch){refreshAgain=true;return;}
  const floor=Math.max(snapshotFloor?.incarnation===snapshot.incarnation?snapshotFloor.revision:0,model.snapshot.incarnation===snapshot.incarnation?model.snapshot.revision:0);
  if(snapshot.revision<floor){refreshAgain=true;return;}
  if(snapshot.protocol!==PROTOCOL)throw new Error('The server was updated. Reload this page.');
  const old=model.snapshot;
  if(old.ui?.screen!==snapshot.ui.screen || old.design?.opened_source_sha256!==snapshot.design?.opened_source_sha256)model.last_execution_preview={};
  if(old.incarnation && old.incarnation!==snapshot.incarnation)clearPrivate();
  // Clear the old source before publishing the new snapshot. Once the canvas sees
  // that snapshot it may already have requested its correctly sized viewport.
  if((old.design?.opened_source_sha256 || old.design?.source_sha256)!==(snapshot.design?.opened_source_sha256 || snapshot.design?.source_sha256)){clearPicture();model.fonts={};fontCatalog=null;}
  restoreStart();
  model.snapshot=snapshot;model.state=state;model.connected=!model.start_recovery?.lookup_failed;
  document.title=(snapshot.design?.name?`${snapshot.design.name} — `:'')+'CutCraft';
  if(snapshot.design?.geometry?.id && (snapshot.design.geometry.id!==old.design?.geometry?.id || !model.geometry.id)){
   const geometry=await api('/api/v1/design/geometry');if(model.snapshot.incarnation===snapshot.incarnation && model.snapshot.design?.geometry?.id===geometry.id)model.geometry=geometry;
  }
  model.selectedCutter ||= model.preferences.cutter || model.state.cutters?.[0]?.id;
  const cutter=model.state.cutters?.find(c=>c.id===model.selectedCutter);
  // A completed or removed turn no longer owns a prepared preview. Keep queued copies,
  // and never discard a copy published while these read requests were in flight.
  if(initialCopy && model.cut_preview?.copy?.id===initialCopy && !model.pending && cutter &&
     cutter.view.turn?.job.job_id!==initialCopy && cutter.view.cutting?.job_id!==initialCopy && !cutter.view.queue?.some(q=>q.job.job_id===initialCopy))model.cut_preview={};
  if(model.message==='Stop requested — waiting for the cutter' && cutter && !model.stopping_cutter && ['idle','check-cutter'].includes(cutter.view.activity))model.message='';
  const previewJob=cutter?.view?.cutting || cutter?.view?.turn?.job;
  const hasActivePreview=cutter?.view?.execution && model.cut_preview?.execution===cutter.view.execution && model.cut_preview?.copy?.id===previewJob?.job_id && model.cut_preview?.geometry;
  if(['cut','test-cut'].includes(snapshot.ui.screen) && !hasActivePreview && cutter?.view?.turn && (!model.cut_preview?.copy || previewJob?.job_id===model.cut_preview.copy.id)){
    try {
    const preview=await api(`/api/v1/cutters/${encodeURIComponent(cutter.id)}/preview?kind=${snapshot.ui.screen==='test-cut'?'test':'main'}`);
    if(model.selectedCutter===cutter.id && model.snapshot.incarnation===snapshot.incarnation && model.snapshot.ui.screen===snapshot.ui.screen && (!model.cut_preview?.copy || model.cut_preview.copy.id===previewJob.job_id))model.cut_preview={...preview,copy:preview.copy || model.cut_preview?.copy};
    } catch(e) {if(model.selectedCutter===cutter.id && model.snapshot.incarnation===snapshot.incarnation && (!model.cut_preview?.copy || model.cut_preview.copy.id===previewJob.job_id)){model.cut_preview={copy:model.cut_preview?.copy};if(e.status!==404)model.message=e.message;}}
  }
  if(previewJob && cutter?.view?.execution && model.cut_preview?.geometry && model.cut_preview.execution===cutter.view.execution && model.cut_preview.copy?.id===previewJob.job_id && model.last_execution_preview?.execution!==cutter.view.execution){
    model.last_execution_preview={...model.cut_preview,cutter:cutter.id};
  }
  if(!snapshot.design){model.geometry={id:""};clearPicture();}
  const art=snapshot.design?.art;
  if(art && pictureWanted?.art.id!==art.id){const region=art.bounds.map(n=>n/art.scale);const scale=Math.min(1200/(region[2]-region[0]),1600/(region[3]-region[1]));const width=Math.max(1,Math.round((region[2]-region[0])*scale)),height=Math.max(1,Math.round((region[3]-region[1])*scale));requestPicture(art,{art:art.id,region,zoom_step:0,width,height});}else void pumpPicture();
  if(!live){live=new EventSource(`/api/v1/design/live?protocol=${PROTOCOL}`);live.addEventListener('snapshot',()=>refresh());live.onerror=()=>{model.connected=false;};}
  queueStartReconciliation(state);
  queueCutHistory();
 }catch(e){const auth=e.status===401 || e.status===403;if(auth){clearPrivate();model.me.login_required=true;}model.connected=auth;model.message=e.message;}
}
function requestPicture(art,request){
 const scope=presentationScope(), source=`${model.snapshot.incarnation}|${model.snapshot.design.opened_source_sha256 || model.snapshot.design.source_sha256}`;
 const key=JSON.stringify([scope,request]);
 if(pictureWanted?.key!==key)pictureWanted={art,request,scope,source,key};
 void pumpPicture();
}
async function pumpPicture(){
 if(model.pending || model.snapshot.busy_key || pictureFlight || !pictureWanted || pictureWanted.key===model.picture_key || Date.now()<(pictureWanted.retryAt||0))return;
 const wanted=pictureWanted;
 if(wanted.scope!==presentationScope() || wanted.art.id!==model.snapshot.design?.art?.id)return;
 pictureFlight=true;
 try{
  const {art,request}=wanted;const [x0,y0,x1,y1]=request.region;
  const q=new URLSearchParams({art:art.id,x0,y0,x1,y1,zoom_step:request.zoom_step,width:request.width,height:request.height});
  const r=await fetch(`/api/v1/design/picture?${q}`,{headers:{'x-cutcraft-protocol':String(PROTOCOL)},signal:AbortSignal.timeout(35000)});if(!r.ok)throw new Error('Preview unavailable');
  const bytes=new Uint8Array(await r.arrayBuffer());let s='';for(let i=0;i<bytes.length;i+=8192)s+=String.fromCharCode(...bytes.subarray(i,i+8192));
  if(pictureWanted===wanted && presentationScope()===wanted.scope && model.snapshot.design?.art?.id===art.id){model.picture=btoa(s);model.picture_id=art.id;model.picture_key=wanted.key;model.picture_source=wanted.source;model.picture_region=request.region;}
  wanted.failures=0;wanted.retryAt=0;
 }catch{/* Keep the last complete image and back off instead of feeding a refusal loop. */wanted.failures=(wanted.failures||0)+1;wanted.retryAt=Date.now()+Math.min(8000,500*2**Math.min(wanted.failures-1,4));}
 finally{pictureFlight=false;if(pictureWanted && pictureWanted!==wanted)void pumpPicture();}
}
function savedBody(params){return {...params,key:key(),incarnation:model.snapshot.incarnation,revision:model.snapshot.revision};}
async function open(body){try{await api('/api/v1/design/open','POST',savedBody(body));model.result={close_dialog:true};}catch(e){if(e.code==='unsaved-changes'&&confirm('The current design has unsaved changes. Open this file and keep the previous work as a draft?')){await api('/api/v1/design/open','POST',savedBody({...body,replace_unsaved:true}));}else throw e;}}
async function upload(file){if(!file)return;await execute(async()=>{const r=await fetch(`/api/v1/design/upload?name=${encodeURIComponent(file.name)}`,{method:'POST',headers:{'x-cutcraft-protocol':String(PROTOCOL),'x-csrf-token':decodeURIComponent(csrf())},body:file});const result=await r.json();if(!r.ok)throw new Error(result.message);const uploaded=result.design;if(uploadMode.update){await api('/api/v1/design/update','POST',savedBody({design:uploaded.id}));}else await open({design:uploaded.id});});}
async function execute(fn){if(model.pending)return;model.pending=true;model.message='';model.result={};try{await fn();model.result_id++;}catch(e){model.message=e.message;model.result={error_code:e.code||''};model.result_id++;}finally{try{await refresh();}finally{model.pending=false;void pumpPicture();}}}
function viewParams(screen){
 const cutter=model.selectedCutter,job=model.cut_preview?.copy?.id;
 return {screen,...(cutter?{cutter}:{}),...(job?{job_id:job}:{})};
}
function fontScope(){return `${privateEpoch}|${model.me.principal}|${model.snapshot.incarnation}|${model.snapshot.design?.opened_source_sha256||''}`;}
function filterFonts(query){
 fontQuery=query;if(!fontCatalog)return;
 const matches=fontCatalog.fonts.filter(font=>`${font.family} ${font.style}`.toLowerCase().includes(query.toLowerCase()));
 model.fonts={...fontCatalog,fonts:matches.slice(0,100),matches:matches.length,query:fontQuery};
}
async function refreshFonts(){
 const scope=fontScope(),generation=++fontGeneration;
 const archive=await api('/api/v1/fonts/installed');
 if(scope!==fontScope() || generation!==fontGeneration)return;
 fontCatalog={...archive,fonts:[],project_fonts:[],loading:true};filterFonts(fontQuery);
 // Removal and byte downloads must work while the font parser is unavailable.
 void api('/api/v1/fonts','GET',undefined,AbortSignal.timeout(35000)).then(fonts=>{
  if(scope===fontScope() && generation===fontGeneration){fontCatalog={...fonts,installed:archive.installed,loading:false};filterFonts(fontQuery);}
 }).catch(()=>{
  if(scope===fontScope() && generation===fontGeneration){fontCatalog={...fontCatalog,loading:false,catalog_error:'Available fonts could not be checked. You can still download or remove library fonts, then refresh.'};filterFonts(fontQuery);}
 });
}
async function dispatch({action,params:p}){
 if(action==='cancel-preparation'){
  const epoch=privateEpoch,owner=model.me.principal;
  if(model.cancelling || !p.key || !owner || !model.connected || p.incarnation!==model.snapshot.incarnation || p.key!==model.snapshot.busy_key)return;
  model.cancelling=true;
  try{
   const result=await api('/api/v1/design/command','POST',{...request('design.cancel',{key:p.key}),incarnation:p.incarnation},AbortSignal.timeout(5000));
   if(epoch===privateEpoch && owner===model.me.principal)model.message=result.value?.cancel_requested?'Cancellation requested — waiting for preparation to finish.':'There is no active preparation to cancel.';
  }catch(e){if(epoch===privateEpoch && owner===model.me.principal)model.message=`Cancellation is not confirmed: ${e.message}`;}
  finally{if(epoch===privateEpoch){model.cancelling=false;await refresh();}}
  return;
 }
 if(action==='artwork'){const art=model.snapshot.design?.art;if(art?.id===p.art)requestPicture(art,p);return;}
 if(action==='cutter' && p.action==='stop'){const epoch=privateEpoch;model.stopping_cutter=p.id;model.message='Stop requested — waiting for the cutter';try{await api(`/api/v1/cutters/${encodeURIComponent(p.id)}/stop`,'POST',{});}catch(e){if(epoch===privateEpoch)model.message=`Stop is not confirmed: ${e.message}`;}finally{await refresh();if(epoch===privateEpoch && model.stopping_cutter===p.id)model.stopping_cutter='';}return;}
 if(action==='select-cutter'){if(model.selectedCutter!==p.cutter){model.last_execution_preview={};model.cut_preview={};model.cut_history={};model.history_error='';}model.selectedCutter=p.cutter;model.preferences.cutter=p.cutter;localStorage.setItem('cutcraft.desktop',JSON.stringify(model.preferences));return;}
 if(action==='font-search'){filterFonts(p.query||'');return;}
 if(action==='font-upload'){
  const scope=fontScope(),fence={incarnation:model.snapshot.incarnation,revision:model.snapshot.revision};
  const missing=new Set((model.snapshot.ui?.report?.pending||[]).flatMap(issue=>(issue.choices||[])
   .filter(choice=>choice.decision==='font_substitute').map(choice=>choice.family.toLowerCase())));
  const input=document.createElement('input');input.type='file';input.accept='.ttf,.otf,.ttc';input.id='font-file';input.hidden=true;document.querySelector('#font-file')?.remove();document.body.append(input);
  input.onchange=async()=>{const file=input.files?.[0];input.remove();if(!file || scope!==fontScope())return;
   await execute(async()=>{
    if(file.size>16*1024*1024)throw new Error('The font exceeds 16 MiB.');
    const q=new URLSearchParams({name:file.name});if(p.replace)q.set('replace',p.replace);
    const response=await fetch('/api/v1/fonts/upload?'+q,{method:'POST',headers:{'x-csrf-token':decodeURIComponent(csrf())},body:file});
    const result=await response.json();if(!response.ok)throw new Error(result.message);
    if(scope!==fontScope())return;
    model.message='Font installed for everyone.';
    if(result.font.faces.some(face=>missing.has(face.family.toLowerCase()))){
     try{await command('prepare.run',{},fence);}
     catch(e){if(scope===fontScope())model.message='Font installed. The design could not be rechecked: '+e.message;}
    }
    if(scope===fontScope())await refreshFonts();
   });
  };input.click();return;
 }
 if(action==='upload'){uploadMode=p;document.querySelector('#file').click();return;}
 if(action==='link'){window.open(p.url,'_blank','noopener,noreferrer');return;}
 if(action==='fetch'){void fetchPage(p.key,p.path);return;}
 if(action==='href'){if(!String(p.path).startsWith('/api/v1/'))return;const a=document.createElement('a');a.href=p.path;a.download='';a.click();return;}
 if(action==='highlight'){model.message='Show me: inspecting the affected artwork.';return;}
 if(!model.pending)model.cutter_request=action==='cutter'?(p.action==='practice'?(p.body.load?'load':'unload'):p.action):action;
 try{await execute(async()=>{
  switch(action){
   case 'command':{const params=p.id==='view.show'?viewParams(p.params.screen):p.params;const r=await command(p.id,params,{incarnation:p.incarnation,revision:p.revision});model.result={value:r.value,close_dialog:p.close_dialog===true || ['materials.save','mats.save','materials.save_current'].includes(p.id)};break;}
   case 'save':{const {close_after,...save}=p;await api('/api/v1/design/save','POST',savedBody(save));if(close_after){await refresh();await command('design.close');}model.result={close_dialog:true};const where=['Library',...(save.as?.folder||[])].join(' › ');const named=save.as?.name||model.snapshot.design?.name;model.message=named?`Saved “${named}” to ${where}.`:`Saved to ${where}.`;break;}
   case 'open':await open(p);break;
   case 'fonts':await refreshFonts();break;
   case 'font-remove':await api('/api/v1/fonts/'+encodeURIComponent(p.id),'DELETE');await refreshFonts();break;
   case 'font-download':{
    const scope=fontScope(),response=await fetch('/api/v1/fonts/'+encodeURIComponent(p.id)+'/download');
    if(!response.ok)throw new Error((await response.json()).message);
    const blob=await response.blob();if(scope!==fontScope())break;
    const url=URL.createObjectURL(blob),a=document.createElement('a');a.href=url;a.download=p.name || response.headers.get('content-disposition')?.match(/filename="([^"]+)"/)?.[1] || 'font.ttf';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);break;
   }
   case 'call':{
    // The Library, Cutters and Settings screens: each step is one server request, in order.
    for(const step of p.steps){
     if(!String(step.path).startsWith('/api/v1/') || !['GET','POST','PATCH','DELETE'].includes(step.method))throw new Error('Refused request.');
     const value=await api(step.path,step.method,step.body===null?undefined:step.body);
     if(step.store)model.pages={...model.pages,[step.store]:value};
    }
    for(const f of p.refetch||[])await fetchPage(f.key,f.path);
    if(p.close_dialog===true)model.result={close_dialog:true};
    break;
   }
   case 'uploads':model.uploads=await api('/api/v1/design/designs');break;
   case 'login':await api('/api/v1/login','POST',{name:p.username,password:p.password});break;
   case 'password':await api('/api/v1/me/password','POST',p);break;
   case 'logout':await api('/api/v1/logout','POST',{});clearPrivate();break;
   case 'download-cut-report':{
     const owner=model.me.principal,epoch=privateEpoch,cutter=p.cutter || model.selectedCutter;
     if(!owner || !cutter)throw new Error('Select a cutter first.');
     const report=await api(`/api/v1/cutters/${encodeURIComponent(cutter)}/report`);
     if(epoch!==privateEpoch || owner!==model.me.principal)return;
     const url=URL.createObjectURL(new Blob([JSON.stringify(report,null,2)],{type:'application/json'}));
     const a=document.createElement('a');a.href=url;a.download='cutcraft-cut-report.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);break;
   }
   case 'registration-template':{const q=new URLSearchParams({width_mm:String(p.width_mm),height_mm:String(p.height_mm)});const r=await fetch(`/api/v1/registration-template?${q}`,{headers:{'x-cutcraft-protocol':String(PROTOCOL)}});if(!r.ok){const e=await r.json();throw new Error(e.message);}const url=URL.createObjectURL(await r.blob());const a=document.createElement('a');a.href=url;a.download=r.headers.get('content-disposition')?.match(/filename="([^"]+)"/)?.[1]||'print-and-cut-template.svg';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);model.message='Template downloaded. Print it at 100 % (Actual size) after adding your artwork.';break;}
   case 'download':{const r=await fetch(`/api/v1/design/download?kind=${encodeURIComponent(p.kind)}`,{headers:{'x-cutcraft-protocol':String(PROTOCOL)}});if(!r.ok){const e=await r.json();throw new Error(e.message);}const url=URL.createObjectURL(await r.blob());const a=document.createElement('a');a.href=url;a.download=r.headers.get('content-disposition')?.match(/filename="([^"]+)"/)?.[1] || (p.kind==='project'?'design.cutcraft':`cutcraft.${p.kind==='preview-svg'?'svg':p.kind==='preview-png'?'png':p.kind==='plan'?'json':'gpgl'}`);a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);break;}
   case 'prepare-cut':{
     model.selectedCutter=p.cutter;
     const view=model.state.cutters?.find(c=>c.id===p.cutter)?.view;
     const current=view?.turn;
     const prior=model.cut_preview?.copy;
     const result=await command('cut.copy',p.test?{test:true}:{});
     const copy=result.value.copy;
     const path=`/api/v1/cutters/${encodeURIComponent(p.cutter)}`;
     if(prior && current?.job.job_id===prior.id){
       await api(`${path}/replace`,'POST',{key:key(),boot:model.state.boot,turn:current.id,
         previous:current.job,next:{job_id:copy.id,revision:copy.revision},
         kind:p.test?'test':'main',action_epoch:view.action_epoch,generation:view.mat.generation??null});
     }else{
       await api(`${path}/queue`,'POST',{job_id:copy.id,revision:copy.revision,key:key()});
     }
     model.last_execution_preview={};model.cut_preview={copy};model.result={copy};break;
   }
   case 'start':{
     if(!model.me.principal)throw new Error('Sign in before starting a cut.');
     restoreStart();if(model.start_recovery)throw new Error(uncertainStartMessage);
     const saved={owner:model.me.principal,cutter:p.cutter,body:{...p.start,key:key()}};
     try{saveStart(saved);}catch{throw new Error('Could not remember this Start safely. Nothing was sent. Allow browser session storage and try again.');}
     await sendStart(saved);break;
   }
   case 'check-start':case 'retry-start':{
     restoreStart();const saved=model.start_recovery;if(!saved)break;
     if(saved.unreadable)throw new Error('Browser session storage is unreadable. Start is blocked; other project controls remain available.');
     if(await lookupStart(saved)){model.message='The original Start was confirmed.';break;}
     if(action==='retry-start')await sendStart(saved);
     else throw new Error(uncertainStartMessage);
     break;
   }
   case 'cutter':await api(`/api/v1/cutters/${encodeURIComponent(p.id)}/${p.action}`,'POST',p.body||{});break;
  }
 });}finally{if(!model.pending)model.cutter_request='';}
}
const presentationScope=()=>JSON.stringify([model.me.principal,model.snapshot.incarnation,model.snapshot.design?.opened_source_sha256 || model.snapshot.design?.source_sha256]);
let dispatchQueue=Promise.resolve();
window.CutCraft={thumb,when,editables:s=>{editRects=JSON.parse(s);},state:()=>JSON.stringify(modelData),state_version:()=>modelVersion,state_update:()=>JSON.stringify({...modelData,picture:undefined}),picture_version:()=>pictureVersion,picture:()=>model.picture,on_change:callback=>{repaint=callback;},dispatch:s=>{const intent=JSON.parse(s);if(intent.action==='artwork' || (intent.action==='cutter'&&intent.params.action==='stop')){void dispatch(intent);}else{const scope=presentationScope();dispatchQueue=dispatchQueue.then(()=>{if(scope===presentationScope())return dispatch(intent);});}},inspect:s=>{controls=JSON.parse(s);},controls:()=>controls};
// iOS opens its keyboard only when an input is focused inside the touch event itself, and only if it
// keeps that focus. egui learns that a tap hit a text field a frame or more later, and until then
// eframe gives the focus back to the canvas. So a tap on a field the app reported as editable
// focuses eframe's hidden text agent once, and nothing may take it away for a moment.
// A drag leaves the focus alone: scrolling must not bring back a keyboard the person put away.
let editRects=[],holdFocus=0,press=null;
const keyboardOpen=()=>!!window.visualViewport && innerHeight-visualViewport.height*visualViewport.scale>120;
const held=()=>press?.dragged || performance.now()<holdFocus;
let agent,blurAgent=()=>{},focusAgent=()=>{};
function guardFocus(canvas){
 agent=canvas.parentNode.querySelector('input[type="text"]');if(!agent)return;
 const blur=agent.blur,focus=agent.focus,focusCanvas=canvas.focus;
 blurAgent=()=>blur.call(agent);focusAgent=()=>focus.call(agent,{preventScroll:true});
 agent.blur=()=>{if(!held())blurAgent();};
 agent.focus=options=>{if(!press?.dragged)focus.call(agent,options);};
 canvas.focus=options=>{if(!held())focusCanvas.call(canvas,options);};
}
function openKeyboard(again){
 holdFocus=0;
 // Focusing it again would not reopen a dismissed keyboard. Leave an open one alone.
 if(document.activeElement===agent && (again || !keyboardOpen()))blurAgent();
 focusAgent();holdFocus=performance.now()+800;
}
document.addEventListener?.('touchstart',e=>{
 const canvas=document.querySelector('#cutcraft'),t=e.changedTouches[0];
 if(e.touches.length>1){if(press){press.dragged=true;press.field=false;}return;}
 if(!t||!agent||e.target!==canvas){press=null;return;}
 const box=canvas.getBoundingClientRect(),x=t.clientX-box.left,y=t.clientY-box.top;
 press={x:t.clientX,y:t.clientY,dragged:false,field:editRects.some(r=>x>=r[0]-4&&x<=r[2]+4&&y>=r[1]-4&&y<=r[3]+4)};
 // eframe cancels every touch, which also stops iOS from giving a page that lost the focus its
 // focus back. Let a tap on a field through as an ordinary click.
 if(press.field)e.preventDefault=()=>{};
},{capture:true,passive:true});
document.addEventListener?.('touchmove',e=>{
 const t=e.changedTouches[0];
 if(press && t && Math.hypot(t.clientX-press.x,t.clientY-press.y)>6)press.dragged=true;
},{capture:true,passive:true});
document.addEventListener?.('touchend',e=>{
 if(!press||e.touches.length)return;
 const tap=press;
 // After eframe's own handlers for this touch.
 setTimeout(()=>{if(press===tap)press=null;},tap.dragged?0:700);
 if(tap.dragged){tap.field=false;return;}
 holdFocus=0;
 if(!tap.field)return;
 e.preventDefault=()=>{};
 tap.page=document.hasFocus();
 openKeyboard(false);
},{capture:true,passive:true});
document.addEventListener?.('touchcancel',()=>{press=null;},{capture:true,passive:true});
// The click iOS makes from such a tap. Its mouse press would give the canvas the focus.
document.addEventListener?.('mousedown',e=>{if(press?.field)e.preventDefault();},{capture:true});
document.addEventListener?.('click',()=>{
 const tap=press;if(!tap?.field)return;press=null;
 if(!tap.page||document.activeElement!==agent)openKeyboard(true);
},{capture:true});
// Lay a phone out in the part of the window above the keyboard, so nothing hides behind it.
window.visualViewport?.addEventListener('resize',()=>{
 const canvas=document.querySelector('#cutcraft'),phone=innerWidth<600||innerHeight<480;
 const height=phone&&visualViewport.scale<1.05&&keyboardOpen()?`${visualViewport.height}px`:'';
 if(canvas.style.height!==height){canvas.style.height=height;scrollTo(0,0);}
});
document.querySelector('#file').addEventListener('change',e=>{void upload(e.target.files[0]);e.target.value='';});
window.addEventListener('dragover',e=>e.preventDefault());window.addEventListener('drop',e=>{e.preventDefault();uploadMode={};void upload(e.dataTransfer.files[0]);});
try{await refresh();await init();await start(document.querySelector('#cutcraft'));guardFocus(document.querySelector('#cutcraft'));document.querySelector('#loading').hidden=true;setInterval(pollRefresh,1000);}catch(e){
 const canGl=()=>{const c=document.createElement('canvas');return !!(c.getContext('webgl2')||c.getContext('webgl'));};
 document.querySelector('#loading').textContent=canGl()?`CutCraft could not start: ${e?.message||e}. Reload to try again.`:'CutCraft draws with WebGL, which this browser does not provide. Turn on graphics acceleration in its settings, or use Firefox, Chrome, Edge or Safari.';
}
