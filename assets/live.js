// Only explicitly published matches get a binding. The local event log is the offline queue.
let matchId=0,practice=false,seq=0,waiting=new Map(),busy=new Set()
let rooms=JSON.parse(localStorage.getItem('live-v1')||'{}')
function persist(){localStorage.setItem('live-v1',JSON.stringify(rooms))}
function nonce(){return Array.from(crypto.getRandomValues(new Uint8Array(16)),v=>v.toString(16).padStart(2,'0')).join('')}
function received(id,json){let cb=waiting.get(id);waiting.delete(id);if(cb)cb(JSON.parse(json))}
function request(body){return new Promise(resolve=>{const n=++seq;waiting.set(n,resolve);Android.request(n,JSON.stringify(body))})}
const snap=i=>Android.run(JSON.stringify(['snapshot '+i]))
function drawLive(){
 const box=document.getElementById('sharing'),r=rooms[matchId]
 if(!box||!r||practice)return
 const button=(name,op)=>'<button class="btn" data-a="'+op+'">'+name+'</button>'
 box.innerHTML='<p id="net"></p><div class="grid">'+button('Viewer link','viewer')+button('Refresh','state')+'</div>'+
 (r.remote?button('Take back scoring','take'):r.confirm?'<h3>Confirm device · '+r.confirm+'</h3><p>Check this ID with your scorer first.</p>'+button('Approve handover','approve')+button('Decline','take'):
 (r.code?'<p>App · Home → Join as scorer</p><h3>'+r.id.slice(0,8)+'-'+r.code+'</h3><p>Web · Viewer link → Request scoring access</p><h2>'+r.code+'</h2><p>Send one code privately. Single use · 10 minutes.</p>':'')+button('New scorer code','invite'))+
 '<br>'+button('Reset viewer link','rotate')+button('Stop sharing','stop')
 document.getElementById('net').textContent=r.status||'Connecting…'
}
function info(t){document.getElementById('msg').textContent=t;setTimeout(()=>{if(document.getElementById('msg').textContent===t)document.getElementById('msg').textContent=''},3500)}
async function sync(i,op=''){
 const r=rooms[i];i=String(i);if(!r||practice||busy.has(i))return
 const raw=snap(i);if(raw==='null')return
 const dirty=r.sent!==raw
 if(r.conflict&&!op)return
 if(r.lock)op='state';else if(!r.rev)op='create'
 else if(!op)op=r.remote||!dirty?'state':'sync'
 if(op==='approve'&&dirty){info('Sync first, then approve');return}
 if(op==='approve')r.lock=true
 busy.add(i);persist()
 try{
 const body={id:r.id,key:r.key,rev:r.rev,op,confirm:r.confirm}
 if(['create','sync'].includes(op))body.data=JSON.parse(raw)
 if(JSON.stringify(body).length>500000)throw Error('Match exceeds live size limit')
 const v=await request(body)
 if(rooms[i]!==r)return
 if(v.error){
 if(v.error==='Room unavailable'&&r.rev){delete rooms[i];info('Live link expired. Start a new room.');return}
 if(v.error.includes('Review')){r.conflict=true}
 throw Error(v.error)
}
 if(op==='state'&&v.game&&!r.remote&&!r.conflict&&!v.remote&&r.sent!==raw){r.conflict=true;throw Error('Conflict · Refresh to review or stop sharing')}
 if(v.stopped){delete rooms[i];run('back');return}
 if(v.game&&(r.remote||r.conflict&&op==='state'||r.lock&&v.remote)){
  if(practice)throw Error('Exit practice to update')
  const response=Android.run(JSON.stringify(['remote '+i,JSON.stringify(v.game)]))
  if(JSON.parse(response)[3])throw Error(JSON.parse(response)[3])
  r.sent=snap(i)
  if(!editing&&+i===matchId&&JSON.parse(response)[2]!==last){if(document.getElementById('sharing'))Android.run('["sharing"]');else renderResponse(response)}else if(!editing&&+i===matchId&&!document.getElementById('sharing'))renderResponse(response)
 }
 if(body.data)r.sent=raw
 if(op==='state')r.conflict=false
 Object.assign(r,{rev:v.rev,view:v.view,remote:v.remote,confirm:v.confirm,code:v.code,lock:false,status:v.remote?'Guest scoring · Owner read only':'Synced · Owner scoring'})
 }catch(e){r.status=e.message}
 finally{busy.delete(i);persist();if(!editing&&+i===matchId){drawLive();const tag=document.querySelector('.liveStatus');if(tag)tag.textContent=r.status}}
}
function onlineAction(action){
 if(scorerAction(action))return true
 if(!practice&&['saveplayer','join'].includes(action)&&Object.values(rooms).some(r=>r.remote||r.lock)){
 info('Take back scoring before adding players');return true
 }
 let r=rooms[matchId]
 if(action==='publish'){
 if(practice||!Android.host()){info('Live sharing requires a configured match outside practice');return true}
 rooms[matchId]={id:nonce(),key:nonce()+nonce()};sync(matchId);drawLive();return true
 }
 if(action==='viewer'){if(r?.view)Android.files('link',Android.host()+'/#'+r.id+'.'+r.view);else info('Waiting for connection');return true}
 if(['state','approve','take','invite','rotate','stop'].includes(action)){
 if(!r)return true
 if(r.conflict&&action==='state'&&!confirm('Replace this local score with the server score? Stop sharing instead to keep your local version.'))return true
 if(!r.rev&&action==='stop'){delete rooms[matchId];persist();run('back');return true}
 if(action==='stop'&&r.remote){info('Take back scoring first');return true}
 sync(matchId,action);return true
 }
 if(action==='replace'&&Object.keys(rooms).length){info('Stop live sharing before restoring');return true}
 if(!practice&&(r?.remote||r?.lock||r?.conflict)&&/^(run |swap|leave|extra|out$|batterin|bowlin|switch|join|finish|undo|super|start$)/.test(action)&&last!=='opening'){
 info('Take back scoring in Live sharing first');return true
 }
 return false
}
function refreshLive(){
 if(editing){scorerBar();return}
 drawLive()
 if(practice)return
 const r=rooms[matchId]
 if(r&&['score','result','break','batter','bowler','card','changebowler'].includes(last)){
 const el=document.createElement('button');el.className='liveStatus';el.dataset.a='sharing';el.textContent=r.sent!==snap(matchId)?'Live · pending sync':r.status||'Live · pending'
 const target=document.querySelector('.sheet section')||document.querySelector('main')
 target.prepend(el)
 }
}
setInterval(()=>{if(document.hidden||practice||editing)return
 for(const i of Object.keys(rooms)){
 const r=rooms[i]
 if(r.remote||r.lock||r.sent!==snap(i)||(+i===matchId&&last==='sharing'))sync(i)
 }
},4200)

// The owner database is never replaced. Only the service applies editor actions.
let session=JSON.parse(localStorage.getItem('scorer')||'null'),editing=false,editorBusy=false,depth=0
function remember(s){
 session=s
 if(s)localStorage.setItem('scorer',JSON.stringify(s))
 else localStorage.removeItem('scorer')
}
function exitEditor(message){
 editing=false
 run('tab 0')
 if(message)info(message)
}
function joinPanel(){
 const panel=document.createElement('div')
 panel.className='sheet'
 panel.id='joinPanel'
 panel.innerHTML='<section><h2>Join as scorer</h2>'+
 (session?'<p id="pending">Checking access…</p><button class=btn data-a="checkEditor">Check access</button>':
 '<p>Enter the app code from the match owner.</p><input id="appCode" placeholder="XXXXXXXX-000000" maxlength="18" autocomplete="off" autocapitalize="none"><button class=btn data-a="requestEditor">Request access</button>')+
 '<button class=btn data-a="back">Close</button></section>'
 document.querySelector('main').append(panel)
 if(session)editorCall()
}
async function editorCall(args,release=false){
 if(editorBusy)return
 editorBusy=true
 try{
 if(!session){
 const code=document.getElementById('appCode').value.replace(/[-\s]/g,'').toLowerCase()
 if(!/^[a-f0-9]{8}\d{6}$/.test(code))throw Error('Enter the complete app code')
 const v=await request({op:'join',code})
 if(!v.ticket)throw Error(v.error||'Request failed')
 remember({key:v.ticket,id:v.id})
 document.getElementById('joinPanel')?.remove()
 joinPanel()
 }
 const v=await request({...session,op:release?'release':'app',args})
 if(v.error){
 if(['Access revoked','Room unavailable'].includes(v.error)){
 remember(null);exitEditor('Scoring access ended');return
 }
 throw Error(v.error)
 }
 if(v.pending){
 document.getElementById('pending').textContent='Waiting for owner · Confirm '+session.key.slice(0,8)+' with the owner'
 return
 }
 if(v.released){remember(null);exitEditor('Scoring returned to owner');return}
 if(!v.screen)throw Error('Refresh to check access')
 const response=Android.run(JSON.stringify(['editorView',v.screen]))
 const view=JSON.parse(v.screen)
 depth=view.stack.length
 remember({...session,rev:v.rev})
 editing=true
 renderResponse(response)
 if(last==='late'){
 const fields=document.querySelectorAll('.sheet select')
 for(const o of Array.from(fields[1].options).slice(1))if(!view.d.players[o.value]||view.d.players[o.value].name==='–')o.remove()
 fields[2].disabled=true
 }
 }catch(e){info(e.message+' · Refresh before retrying')}
 finally{editorBusy=false}
}
function scorerAction(action){
 if(document.getElementById('joinPanel')){
 if(action==='back'&&!editorBusy)document.getElementById('joinPanel').remove()
 if(['checkEditor','requestEditor'].includes(action))editorCall()
 return true
 }
 if(!editing){
 if(action!=='joinLive')return false
 if(!Android.host())info('Live service not configured')
 else joinPanel()
 return true
 }
 if(editorBusy)return true
 if(action==='share'||action==='savepng'){
 const c=document.getElementById('poster')
 if(c)Android.files(action,c.toDataURL('image/png').split(',')[1])
 }else if(action==='returnOwner'){
 if(confirm('Return scoring to the owner?'))editorCall(null,true)
 }else if(action==='checkEditor')editorCall()
 else if(action==='tab 0'||action==='back'&&!depth)exitEditor('Use Join as scorer to resume')
 else editorCall([action,...Array.from(document.querySelectorAll('input,select'),x=>x.value)])
 return true
}
function scorerBar(){
 document.querySelectorAll('[data-a="sharing"],[data-a^="person "]').forEach(b=>{
 if(b.dataset.a==='sharing')b.remove()
 else {b.removeAttribute('data-a');b.disabled=true}
 })
 const bar=document.createElement('div')
 bar.className='grid'
 bar.innerHTML='<button class=btn data-a="checkEditor">Scorer · Refresh</button><button class=btn data-a="returnOwner">Return to owner</button>'
 ;(document.querySelector('.sheet section')||document.querySelector('main')).prepend(bar)
}
setInterval(()=>{
 if(!document.hidden&&!editorBusy&&session&&document.getElementById('pending'))editorCall()
},3500)
