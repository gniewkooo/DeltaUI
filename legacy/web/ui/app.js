'use strict';
const pages=['Home','Assignment','Lighting','Macro','SNAP TAP','Settings'];
const names=['home','cube','sun','macro','snap','gear'];
const slots=Array.from({length:10},(_,i)=>'Macro '+(i+1));
const effects=['Wave','Color cycle','Random','Breathing','Trail','Solid color','Spiral','Star','River','Ripple','Reactive','Flash','Sine wave','Rain','Custom effect'];
const mouse=['Left Click','Right Click','Middle Click','Back','Forward','Scroll up','Scroll down'];
const media={768:'Media player',769:'Play / Pause',771:'Volume up',772:'Volume down',773:'Stop',774:'Previous track',775:'Next track',776:'Homepage',783:'Explorer',784:'Calculator',785:'Mail'};
const tools={1536:'Fn',2048:'Next profile',2052:'Previous profile'};
const shortcuts=['Ctrl','Shift','Alt','Win'];
const apiKey=location.hash.slice(1);
const panel=$('#panel'),stage=$('#stage'),heading=$('#heading'),board=$('#keyboard');
const caps=buildBoard(board,false);
buildBoard($('#mini'),true);
const edits=new Map();
let busy=false,online=false,failure='',profile=2,page=1,selected=null,category=0,layer=0,area=0,slot=0,group=0,target=1;
let cfg,blocks,scheme,groups,enabled,macros,recording=false,recordStart=0,lastTime=0,eventIndex=-1;
let timer,historyLog=[],held=new Set(),lastBrightness=4,previewLights=false;
function toast(message){
    historyLog.unshift(message);historyLog.length=Math.min(10,historyLog.length);
    const t=$('#toast');t.hidden=false;t.textContent=message;
    clearTimeout(timer);timer=setTimeout(()=>t.hidden=true,3900);
}
function change(id,...args){edits.set(id,args.join(' '));statusText()}
function statusText(){
    const s=$('#state');
    s.className=busy?'busy':'';
    s.textContent=(busy?'USB · '+(busy==='save'?'Saving…':'Reading…'):online?'': 'Offline preview')+(edits.size?'  • Unsaved':'');
    s.title=failure;
}
function demo(p){
    const data=new Uint8Array(1+26*256);data[0]=p;
    const c=data.subarray(1,257);c[8]=4;c[9]=14;c[53]=1;c.fill(4,10,25);c.fill(2,25,38);
    c[75]=255;
    for(const {i} of keys){
        for(let l=1;l<=2;l++){
            data[1+l*256+8+i]=CODES[i];data[1+l*256+104+i]=i===71?6:1;
        }
        for(let a=0;a<5;a++){
            const [r,g,b]=i===9?[0,0,255]:hsv((i*137+a*48+p*10)%360,.83,.94);
            const j=1+(6+2*a)*256;
            data[j+8+i]=r;data[j+104+i]=g;data[j+264+i]=b;
        }
    }
    data.set([0,4,7],1+5*256+9);
    return data;
}
function decode(data){
    if(data.length!==6657)throw Error('Incomplete profile.');
    profile=data[0];blocks=Array.from({length:26},(_,i)=>data.slice(1+i*256,257+i*256));
    cfg=blocks[0];scheme=Math.min(4,Math.max(0,cfg[53]-1));enabled=!!blocks[5][8];groups=[];
    for(let i=9;i<69&&blocks[5][i+1];i+=3)groups.push([...blocks[5].slice(i,i+3)]);
    macros=blocks.slice(16).map(b=>{
        const events=[];
        for(let i=8;i<248&&b[i+2];i+=3)events.push([b[i+2],b[i]>>7,(b[i]&127)*256+b[i+1]]);
        return events;
    });
    edits.clear();group=0;target=1;eventIndex=-1;selected=null;category=0;layer=0;lastBrightness=4;
}
async function request(path,body){
    const res=await fetch('/'+path,{method:'POST',headers:{'X-Delta':apiKey},body,signal:AbortSignal.timeout(20000)});
    if(!res.ok)throw Error(await res.text());
    return new Uint8Array(await res.arrayBuffer());
}
async function sync(cmd,p=profile,body){
    if(busy||recording)return false;
    if(['read','import'].includes(cmd)&&edits.size&&!confirm('Discard unsaved edits?'))return false;
    if(cmd==='activate'&&!online){toast('Read your keyboard first.');return false}
    if(!apiKey){
        if(cmd==='read'){decode(demo(p));render()}
        else toast('Open DarkProjectDelta.exe to connect via USB.');
        return;
    }
    busy=cmd;statusText();if(cmd==='read')$('#profile .select').textContent='Hardware Profile'+p;$('main').inert=true;$('#profiles').inert=true;
    try{
        const data=await request(cmd+'/'+p,body);
        if(cmd==='export'){
            const a=el('a');a.href=URL.createObjectURL(new Blob([data]));a.download='Delta-profil-'+p+'.delta';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000);
        }else{
            if(cmd!=='activate'||!online)decode(data);
            online=true;failure='';
            if(cmd==='save'||cmd==='import')toast('Saved and verified via USB.');
            if(cmd==='activate')toast('Profile '+profile+' activated.');
        }
    }catch(error){
        failure=error.message;
        if(cmd==='init'||cmd==='read'&&!online){decode(demo(p));online=false}
        if(cmd!=='init')toast(failure);
        if(cmd==='save'&&failure.includes('Activate this profile')&&confirm('Activate profile '+profile+' and retry saving your edits?'))setTimeout(()=>sync('activate').then(()=>{if(!failure)save()}),0);
    }finally{
        busy=false;$('main').inert=false;$('#profiles').inert=false;render();
    }
}
function save(){
    if(!online){toast(failure||'Offline preview. Connect your keyboard and click Read.');return}
    if(edits.has('snap')&&groups.some(g=>!g[1]||!g[2]))return toast('Complete the Snap Tap pair before saving.');
    if(!edits.size){toast('No unsaved changes.');return}
    if([...edits.keys()].some(k=>k.startsWith('macro'))&&!confirm('Save all changes, including macro slots shared by all profiles?'))return;
    sync('save',profile,[...edits.values()].join('\n'));
}
function openBackup(){
    if(!online)return toast('Read the keyboard first.');
    $('#backup').click();
}
$('#backup').onchange=async e=>{
    const f=e.target.files[0];e.target.value='';if(!f)return;
    if(f.size>65536)return toast('Invalid backup size.');
    if(confirm('Overwrite profile '+profile+' and all 10 shared macro slots from this .delta file?'))sync('import',profile,await f.arrayBuffer());
};
function go(n){
    if(recording)return toast('Stop recording first.');
    page=n;selected=null;category=0;render();
}
function render(){
    dismiss();statusText();
    $('#actions').replaceChildren(ib('bell','Notifications',()=>alert(historyLog.join('\n')||failure||'No notifications.'),'plain'),ib('gear','Settings',()=>go(5),'plain'));
    $('#files').replaceChildren(ib('in','Import',openBackup,'plain'),ib('out','Export from keyboard',()=>sync('export'),'plain'),ib('reload','Read from keyboard',()=>sync('read'),'plain'));
    $('#profile').replaceChildren(select('Current Profile',[1,2,3].map(p=>'Hardware Profile'+p),profile-1,i=>{sync('read',i+1);return false}));
    $('nav').replaceChildren(...names.slice(0,5).map((v,i)=>ib(v,pages[i],()=>go(i),i===page?'active':'')));
    const main=$('main');main.className=page===3?'macro':'';
    heading.replaceChildren(ib(names[page],pages[page],()=>go(page),'active'),el('span','',pages[page]));
    stage.replaceChildren(board);panel.className='';panel.replaceChildren();
    [settings,assignment,lighting,macro,snap,settings][page]();
    paint();
}
function colorAt(i){
    if(cfg[9]!==14)return [cfg[59],cfg[67],cfg[75]];
    const j=6+scheme*2;
    return [blocks[j][8+i],blocks[j][104+i],blocks[j+1][8+i]];
}
function paint(){
    const lit=page===2||page===0||page===1&&previewLights;
    const level=Math.min(cfg[10+cfg[9]],4)/4;
    for(const [i,cap] of caps){
        cap.classList.toggle('chosen',selected===i&&(page===1||page===2&&cfg[9]===14));
        cap.classList.toggle('paired',page===4&&!!CODES[i]&&!!groups[group]?.slice(1).includes(CODES[i]));
        cap.classList.toggle('lit',lit&&level>0);
        if(lit&&level)cap.style.setProperty('--ink','rgb('+colorAt(i).map(v=>Math.round(65+(v-65)*level)).join(',')+')');
        else cap.style.removeProperty('--ink');
    }
}
function pickKey(i){
    if(page===1){const tab=category;selected=i;loadBinding();category=tab;render()}
    if(page===2&&cfg[9]===14){selected=i;render()}
    if(page===4){
        if(!CODES[i])return toast('Fn cannot be used in Snap Tap.');
        if(!groups[group])return toast('Create a group first.');
        if(groups[group][3-target]===CODES[i])return toast('Choose different keys.');
        groups[group][target]=CODES[i];target=3-target;updateGroups();render();
    }
}
function settings(){
    panel.className='card pad';
    const line=el('div','inline');
    line.append(el('strong','','Dark Project ALU87B Delta'),el('span','',online?'USB · ANSI 87':failure||'Offline preview'));
    const controls=el('div','fields');
    const changed=()=>change('settings','settings',cfg[8],cfg[88]);
    controls.append(field('Polling rate',select('Polling rate',['125 Hz','250 Hz','500 Hz','1000 Hz'],cfg[8]-1,i=>{cfg[8]=i+1;changed()})),
        field('Debounce',select('Debounce',['0 ms','2 ms','8 ms','12 ms'],cfg[88],i=>{cfg[88]=i;changed()})));
    const actions=el('div','inline fields');
    actions.append(btn('Read',()=>sync('read')),btn('Activate profile '+profile,()=>sync('activate')),btn('Import',openBackup),btn('Export',()=>sync('export')),btn('Save changes',save,'active'));
    panel.append(line,controls,actions);
}
let binding=0,times=1;
function loadBinding(){
    const i=selected??9, b=blocks[layer+1],offset=layer*192+i*2,r=blocks[3+Math.floor(offset/248)],j=8+offset%248;
    binding=b[104+i]*256+b[8+i];
    times=binding>>8===5?(r[j]===255?256:r[j+1]):1;
    category=0;
}
function description(code){
    const high=code>>8,low=code&255;
    if(high===1)return keyName(low);
    if(high>=225&&high<=239)return shortcuts.filter((_,i)=>(high-224)&1<<i).join(' + ')+' + '+keyName(low);
    if(high===5)return 'Macro '+low;
    if(high===9)return mouse[low-1];
    return media[code]??tools[code]??(code===0?'Disabled':'Code '+code);
}
function setBinding(code,n=1){
    if(selected===null){toast('Select a key on the white keyboard first.');return}
    binding=code;times=n;
    const b=blocks[layer+1];b[8+selected]=code&255;b[104+selected]=code>>8;
    if(code>>8===5){
        const off=layer*192+2*selected,j=8+off%248,r=blocks[3+Math.floor(off/248)];
        r[j]=n===256?255:0;r[j+1]=Math.min(255,n);
    }
    change('bind'+layer+'-'+selected,'bind',layer,selected,code,n);render();
}
function assignment(){
    heading.append(btn('Fn1',()=>{layer=1-layer;loadBinding();render()},'fn'+(layer?' active':'')),ib('sun','Preview lighting',()=>{previewLights=!previewLights;render()},'last'+(previewLights?' active':'')));
    panel.className='assign';
    const preview=el('div','card preview'),choose=el('div','card'),tabs=el('div','tabs'),choices=el('div');choices.id='choices';
    const title=selected===null?'':selected===71?'Fn':keyName(CODES[selected]);
    preview.append(el('div','sample',title),el('div','summary',selected===null?'':description(binding)),ib('check','Save changes',save,edits.size?'active':''));
    const sections=['Default','Keyboard','Mouse','Assign macro','Media','Shortcuts','Functions','Disable key'];
    ['reset','keys','mouse','gear','play','copy','grid','off'].forEach((v,i)=>{
        tabs.append(ib(v,sections[i],()=>{category=i;render()},i===category?'active':''));
    });
    choose.append(tabs,choices);panel.append(preview,choose);
    const fields=el('div','fields');choices.append(fields);
    if(category===0&&selected!==null)fields.append(btn('Restore default',()=>setBinding(selected===71?1536:256+CODES[selected]),'action'));
    if(category===1){
        const areas=el('div','areas'),grid=el('div','keygrid');
        [0,1].forEach(i=>areas.append(btn('Area '+(i+1),()=>{area=i;render()},area===i?'active':'')));
        for(let row=0;row<6;row++){
            const line=el('div','keyrow');
            for(const k of keys.filter(k=>Math.floor(k.y)===row&&(k.x>=15)===(area===1))){
                if(!area&&[6,54].includes(k.i)){const spacer=el('i');spacer.style.flexGrow=1;line.append(spacer)}
                const alias={0:'ESC',1:'~',5:'LShift',70:'RShift',11:'LCtrl',17:'LWin',23:'LAlt',29:'Space',65:'RAlt',71:'Fn',77:'Menu',83:'RCtrl',79:'Backspace'};
                const code=k.i===71?1536:256+CODES[k.i];
                const item=btn(alias[k.i]??k.text.split(' ')[0],()=>setBinding(code),code===(selected===null?260:binding)?'active':'');
                item.style.flexGrow=area?1:k.w;line.append(item);
            }
            if(line.childElementCount)grid.append(line);
        }
        choices.replaceChildren(areas,grid);
    }
    if([2,4,6].includes(category)){
        const list=category===2?Object.fromEntries(mouse.map((label,i)=>[2305+i,label])):category===4?media:tools;
        for(const [n,label] of Object.entries(list))fields.append(btn(label,()=>setBinding(+n),'action'+(+n===binding?' active':'')));
    }
    if(category===3){
        const isMacro=binding>>8===5;
        let m=isMacro?binding-1281:0;
        const mode=times===256?3:times===0?2:times===1?0:1;
        fields.append(field('Select Macro',select('Select Macro',slots,m,i=>setBinding(1281+i,times))),
            field('Select Type of Macro',select('Select Type of Macro',['No Repeat','Repeat count','While pressed','Toggle'],mode,i=>setBinding(1281+m,[1,2,0,256][i]))));
        if(mode===1)fields.append(field('Repeat count',numeric(times,1,255,n=>setBinding(1281+m,n))));
        if(!isMacro&&selected!==null)fields.append(btn('Assign',()=>setBinding(1281+m),'action'));
    }
    if(category===5){
        const mods=shortcuts.map((v,i)=>{const label=el('label','',v),box=el('input');box.type='checkbox';box.checked=i===0;label.prepend(box);fields.append(label);return box});
        const list=keys.filter(k=>CODES[k.i]);let code=4;
        fields.append(select('Shortcut key',list.map(k=>keyName(CODES[k.i])),list.findIndex(k=>k.i===9),i=>code=CODES[list[i].i]));
        fields.append(btn('Assign shortcut',()=>{
            const mask=mods.reduce((n,b,i)=>n+(b.checked?1<<i:0),0);
            if(mask)setBinding((224+mask)*256+code);else toast('Select a modifier.');
        },'action'));
    }
    if(category===7)fields.append(btn('Disable key',()=>setBinding(0),'action'));
}

function hsv(h,s,v){
    const channel=n=>{
        const k=(n+h/60)%6;
        return Math.round(255*v*(1-s*Math.max(0,Math.min(k,4-k,1))));
    };
    return [channel(5),channel(3),channel(1)];
}
function picker(){
    const wrap=el('div'),top=el('div','picker'),colors=el('div'),channels=el('div','channels');
    const sv=el('div','sv'),hue=el('div','hue'),point=el('i'),mark=el('i');
    sv.append(point);hue.append(mark);colors.append(sv,hue);top.append(colors,channels);wrap.append(top);
    const i=selected??9,custom=cfg[9]===14;
    let rgb=colorAt(i),h=240,s=1,v=1;
    const inputs=rgb.map((value,n)=>{
        const label=el('label','','RGB'[n]),input=numeric(value,0,255,a=>{rgb[n]=a;update(true)});
        label.append(input);channels.append(label);return input;
    });
    const hex=el('input');hex.maxLength=7;hex.setAttribute('aria-label','Hex color');hex.className='hex';channels.append(hex);
    hex.onchange=()=>{
        if(/^#?[a-f0-9]{6}$/i.test(hex.value)){
            rgb=hex.value.replace('#','').match(/../g).map(a=>parseInt(a,16));update(true);
        }else{toast('Enter #RRGGBB.');update(true,false)}
    };
    function update(fromRgb,dirty=true){
        if(fromRgb){
            const [r,g,b]=rgb,max=Math.max(...rgb),diff=max-Math.min(...rgb);
            if(diff)h=(60*(max===r?(g-b)/diff:max===g?2+(b-r)/diff:4+(r-g)/diff)+360)%360;
            s=max?diff/max:0;v=max/255;
        }else rgb=hsv(h,s,v);
        sv.style.setProperty('--tone','hsl('+h+' 100% 50%)');
        point.style.left=s*100+'%';point.style.top=(1-v)*100+'%';
        mark.style.left=h/3.6+'%';mark.style.top='50%';
        inputs.forEach((input,n)=>input.value=rgb[n]);
        hex.value='#'+rgb.map(c=>c.toString(16).padStart(2,'0')).join('').toUpperCase();
        if(!dirty)return;
        if(custom){
            if(selected===null)selected=i;
            const j=6+scheme*2;
            [blocks[j][8+i],blocks[j][104+i],blocks[j+1][8+i]]=rgb;
            change('rgb'+scheme+'-'+i,'rgb',scheme,i,...rgb);
        }else{
            [cfg[59],cfg[67],cfg[75]]=rgb;change('color','color',...rgb);
            const e=cfg[9];cfg[38+e]=0;change('multi'+e,'multi',e,0);
            if($('#multi'))$('#multi').checked=false;
        }
        paint();
    }
    for(const node of [sv,hue]){
        let bounds;
        node.onpointerdown=e=>{bounds=node.getBoundingClientRect();node.setPointerCapture(e.pointerId);move(e)};
        node.onpointermove=e=>{if(node.hasPointerCapture(e.pointerId))move(e)};
        function move(e){
            const clamp=n=>Math.min(1,Math.max(0,n)),x=clamp((e.clientX-bounds.left)/bounds.width);
            if(node===hue)h=x*359.99;
            else {s=x;v=1-clamp((e.clientY-bounds.top)/bounds.height)}
            update(false);
        }
    }
    const swatches=el('div','swatches','Basic');
    for(const color of ['D96146','BF4DD0','E2AA4F','A79425','59BC6B','5095C3','476DD2','5942BB','EAEAEA']){
        const b=btn('',()=>{hex.value='#'+color;hex.onchange()});b.title='#'+color;b.style.background='#'+color;b.setAttribute('aria-label',b.title);swatches.append(b);
    }
    wrap.append(swatches);update(true,false);return wrap;
}
function lighting(){
    panel.className='card pad';
    const bar=el('div','bar'),body=el('div','lightbody'),e=cfg[9];
    const setEffect=()=>{cfg[53]=cfg[9]===14?scheme+1:0;change('effect','effect',cfg[9],scheme);render()};
    const level=el('input'),out=el('output');
    level.type='range';level.min=0;level.max=4;level.step=1;level.value=Math.min(cfg[10+e],4);
    level.setAttribute('aria-label','Brightness');
    function show(){
        out.textContent=level.value*25+'%';level.style.setProperty('--pct',out.textContent);
    }
    level.oninput=()=>{cfg[10+e]=+level.value;show();change('brightness'+e,'brightness',e,+level.value);paint()};
    show();
    bar.append(select('Lighting effect',effects,e,i=>{cfg[9]=i;setEffect()}),ib('power','Toggle lighting',()=>{
        if(+level.value){lastBrightness=+level.value;level.value=0}else level.value=lastBrightness;
        level.oninput();
    },'last'),ib('save','Save changes',save,edits.size?'active':''));
    const left=el('div','','Brightness'),range=el('div','range'),mid=el('div');
    range.innerHTML='<span>◦</span>'+icon('sun');range.insertBefore(level,range.lastChild);range.append(out);left.append(range);
    if(e===14){
        mid.append(field('Select Area',select('Select Area',[1,2,3,4,5].map(i=>'Cust'+i),scheme,i=>{scheme=i;setEffect()})));
    }else{
        mid.append(field('Speed',select('Speed',['100%','75%','50%','25%','0%'],cfg[24+e]-1,i=>{cfg[24+e]=i+1;change('speed'+e,'speed',e,i+1)})));
        const multi=el('input'),label=el('label','',' Multicolor');multi.type='checkbox';multi.id='multi';multi.checked=cfg[38+e]===8;
        multi.onchange=()=>{cfg[38+e]=multi.checked?8:0;change('multi'+e,'multi',e,cfg[38+e])};
        label.prepend(multi);mid.append(label);
    }
    body.append(left,mid,picker());panel.append(bar,body);
}
function updateGroups(){
    change('snap','snap',+enabled,...groups.flat());
}
function snap(){
    panel.className='card';
    const bar=el('div','bar snapbar'),body=el('div','snapbody');
    const toggle=btn('',()=>{enabled=!enabled;updateGroups();render()},'switch'+(enabled?' active':''));
    toggle.setAttribute('role','switch');toggle.setAttribute('aria-label','Snap Tap');toggle.setAttribute('aria-checked',enabled);
    bar.append(el('strong','','Snap Tap'),toggle,el('kbd','','FN'),el('span','plus','+'),el('kbd','','Right Shift'),ib('save','Save changes',save,'last'+(edits.size?' active':'')));
    const left=el('div'),pair=el('div','pair'),right=el('div','groups');
    left.append(el('p','','Select 2 keys from your keyboard.'),el('p','','Snap Tap monitors 2 selected keys.'),pair);
    for(const n of [1,2]){
        const v=groups[group]?.[n],label=el('div','','Key '+n);
        label.append(btn(v?keyName(v):'–',()=>{target=n;render()},n===target?'target':''));pair.append(label);
    }
    right.append(btn('Create a new group',()=>{
        if(groups.length>=20)return toast('Maximum 20 groups.');
        if(groups.some(g=>!g[1]||!g[2]))return toast('Complete the current pair first.');
        group=groups.length;groups.push([0,0,0]);target=1;updateGroups();render();
    },'action'));
    groups.forEach((g,i)=>{
        const line=el('div','group'+(i===group?' active':''));
        line.append(btn((i+1)+'　　 '+g.slice(1).map(k=>k?keyName(k):'–').join(' , '),()=>{group=i;target=1;render()}),
            select('Group '+(i+1)+' priority',['Last input Priority','First key Priority','Second key Priority','Neutral'],g[0],n=>{g[0]=n;updateGroups()}),
            ib('close','Remove group',()=>{groups.splice(i,1);group=Math.max(0,Math.min(groups.length-1,group));target=1;updateGroups();render()}));
        right.append(line);
    });
    body.append(left,right);panel.append(bar,body);
    if(group)right.children[group+1]?.scrollIntoView({block:'nearest'});
}
let operation=0,kind=0,direction=1,delay=1,hid=4,mouseIndex=0;
function changedMacro(){change('macro'+slot,'macro',slot,...macros[slot].flat())}
function stop(cancel=false){
    if(!recording)return;
    if(held.size&&!cancel)return toast('Release all recorded keys first.');
    if(cancel){macros[slot].splice(recordStart);toast('Recording cancelled when the window lost focus.')}
    else if(recordStart!==macros[slot].length)changedMacro();
    held.clear();recording=false;render();
}
function drawEvents(){
    const line=$('.timeline');line.replaceChildren();
    macros[slot].forEach(([code,down,ms],i)=>{
        const row=btn('',()=>{
            if(recording)return;
            eventIndex=i;operation=0;kind=0;direction=down;delay=ms;hid=code;render();
        },'event'+(i===eventIndex?' active':''));
        [i+1,keyName(code),down?'Key down':'Key up',ms+' ms'].forEach(t=>row.append(el('span','',t)));line.append(row);
    });
    if(recording)line.scrollTop=line.scrollHeight;
    else if(eventIndex>=0)line.children[eventIndex]?.scrollIntoView({block:'nearest'});
}
function macro(){
    const list=macros[slot];
    const choose=select('Macro slot',slots,slot,i=>{slot=i;eventIndex=-1;render()});
    const clear=ib('more','Clear macro',()=>{if(list.length&&confirm('Clear this macro?')){list.length=0;eventIndex=-1;changedMacro();render()}},'plain');
    choose.disabled=clear.disabled=recording;heading.append(choose,clear);
    const record=el('div','record'),timeline=el('div','timeline');
    const start=btn('●',()=>{
        if(recording)return;
        if(list.length>78)return toast('Not enough space to record.');
        recording=true;recordStart=list.length;lastTime=0;eventIndex=-1;render();
    },recording?'recording':'');
    start.title='Record keyboard';start.setAttribute('aria-label',start.title);
    const finish=btn('□',()=>stop());finish.title='Stop recording';finish.setAttribute('aria-label',finish.title);
    record.append(start,finish);if(recording)record.append(el('span','','Recording · '+list.length+'/80'));
    stage.replaceChildren(record,timeline);drawEvents();
    panel.className='card pad';panel.inert=recording;
    const bar=el('div','bar'),fields=el('div','fields');
    const ops=['Edit','Insert','Append','Delete'];
    bar.append(select('Edit event',ops,operation,n=>operation=n),ib('check','Apply event',()=>{
        if(operation===3){
            if(eventIndex<0)return toast('Select an event first.');
            list.splice(eventIndex,1);eventIndex=-1;
        }else{
            if(kind)return toast('Mouse buttons are supported in Assignment only.');
            const replace=operation===0&&eventIndex>=0;
            if(!replace&&list.length>=80)return toast('Maximum 80 events.');
            if(eventIndex<0||operation===2)eventIndex=list.length;
            list.splice(eventIndex,replace?1:0,[hid,direction,delay]);
        }
        changedMacro();render();
    },'last'),ib('save','Save changes',save,edits.size?'active':''));
    const valid=keys.filter(k=>CODES[k.i]);
    const key=select('Select Key',valid.map(k=>keyName(CODES[k.i])),valid.findIndex(k=>CODES[k.i]===hid),i=>hid=CODES[valid[i].i]);
    key.disabled=!!kind;
    const button=select('Mouse button',mouse,mouseIndex,i=>mouseIndex=i);button.disabled=!kind;
    fields.append(field('Select Action',select('Select Action',['Keyboard','Mice'],kind,i=>{kind=i;render()})),
        field('Key Press/Release',select('Key Press/Release',['Key down','Key up'],1-direction,i=>direction=1-i)),field('Select Key',key),
        field(' ',button),field('Delay time (ms)',numeric(delay,0,32767,n=>delay=n)));
    panel.append(bar,fields);
    if(kind)panel.append(el('p','','Mouse actions are available in Assignment. This firmware format supports keyboard events in macros.'));
}
function keyboardEvent(e){
    for(const lock of ['CapsLock','ScrollLock','NumLock'])all('.leds .'+lock).forEach(l=>l.classList.toggle('on',e.getModifierState(lock)));
    const i=NAMES.indexOf(e.code==='ContextMenu'?'Menu':e.code),down=e.type==='keydown';
    caps.get(i)?.classList.toggle('held',down);
    if(!recording)return;
    e.preventDefault();e.stopPropagation();
    if(e.repeat||!CODES[i])return;
    const list=macros[slot];
    if(down){if(held.has(i)||list.length+held.size+2>80)return;held.add(i)}
    else if(!held.delete(i))return;
    const now=performance.now();
    list.push([CODES[i],+down,lastTime?Math.min(32767,Math.round(now-lastTime)):0]);lastTime=now;
    $('.record span').textContent='Recording · '+list.length+'/80';drawEvents();
}
addEventListener('keydown',keyboardEvent,true);addEventListener('keyup',keyboardEvent,true);
addEventListener('blur',()=>{for(const cap of caps.values())cap.classList.remove('held');if(recording)stop(true)});
addEventListener('beforeunload',e=>{if(edits.size||recording||busy==='save'||busy==='import'){e.preventDefault();e.returnValue=true}});
decode(demo(2));render();
if(apiKey){
    sync('init');
    setInterval(()=>request('ping').catch(()=>{failure='Session ended. Reopen DarkProjectDelta.exe.';online=false;statusText()}),25000);
}
