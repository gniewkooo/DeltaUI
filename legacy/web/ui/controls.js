'use strict';
const $=q=>document.querySelector(q);
const all=q=>[...document.querySelectorAll(q)];
const glyphs={
 home:'M2 11 12 2l10 9m-3-2v12h-5v-7h-4v7H5V9',
 cube:'M5 5 14 2l6 5 2 9-11 6-9-8z M5 5l7 6 8-4m-8 4-1 11m3-20-2 9',
 sun:'M18 12a6 6 0 1 1-12 0 6 6 0 1 1 12 0 M12 1v2m0 18v2M1 12h2m18 0h2M4 4l1.5 1.5m13 13L20 20M4 20l1.5-1.5m13-13L20 4',
 macro:'M5 3h8q3 0 3 3v12q0 3-3 3H5q-3 0-3-3V6q0-3 3-3 M16 10l6-3v10l-6-3 M6 15V9l3 3 3-3v6',
 snap:'M6 2h12q4 0 4 4v12q0 4-4 4H6q-4 0-4-4V6q0-4 4-4 M7 7v10m5-10v10m5-10v10M5.5 10h3m2 4h3m2-5h3',
 bell:'M4 19h16l-2-3V9a6 6 0 0 0-12 0v7z M10 21q2 2 4 0M12 1v2',
 gear:'M10 2h4l.6 2.5 2 .8L19 4l2 3-1.6 2 .7 2 2 .5v3l-2.6.7-1 1.7 1 2.2-3 2-1.9-1.7-2 .4L12 22H9l-.6-2.6-2-.9L4 19l-1.7-3L4 14l-.3-2L2 11V8l2.8-.3L6 6l-.6-2 3-1.3L10 4z M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
 in:'M20 6V5q0-3-3-3H5Q2 2 2 5v14q0 3 3 3h12q3 0 3-3v-1 M22 12H10l4-4m-4 4 4 4',
 out:'M18 6V5q0-3-3-3H5Q2 2 2 5v14q0 3 3 3h10q3 0 3-3v-1 M9 12h13l-4-4m4 4-4 4',
 reload:'M20 9a9 9 0 1 0 0 7M20 3v6h-6',
 save:'M3 3h14l4 4v14H3z M7 3v6h9V3 M8 21v-8h8v8',
 check:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M7 12l3 3 7-7',
 keys:'M1 5h22v14H1z M4 9h1m3 0h1m3 0h1m3 0h1m3 0h.1 M4 12h1m3 0h1m3 0h1m3 0h1m3 0h.1 M7 15h10',
 mouse:'M5 10q0-8 7-8t7 8v4q0 8-7 8t-7-8z M12 2v7 M5 10h14',
 play:'M3 3h18v18H3z M10 8l6 4-6 4z',
 grid:'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
 copy:'M3 3h14v14H3z M7 7h14v14H7z',
 off:'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0 M6 12h12',
 reset:'M2 4h20M2 12h5m-5 8h7 M21 15a5 5 0 1 1-10 0 5 5 0 1 1 10 0 M16 8v2m0 10v2m-7-7h2m10 0h2',
 power:'M12 2v10 M7 5a9 9 0 1 0 10 0',
 close:'M6 6l12 12M6 18 18 6',
 more:'M4 12h.2M12 12h.2M20 12h.2',
 edit:'M3 21l1-5L17 3l4 4L8 20zM14 6l4 4',
 logo:'M2 9v6M6 4v13M10 8v12M14 4v12M18 7v12M22 9v6'
};
const icon=name=>'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+glyphs[name]+'"/></svg>';
function el(tag,cls='',text=''){
    const node=document.createElement(tag);node.className=cls;node.textContent=text;return node;
}
function btn(label,fn,cls=''){
    const b=el('button',cls,label);b.type='button';b.onclick=fn;return b;
}
function ib(name,title,fn,cls=''){
    const b=btn('',fn,'icon '+cls);b.innerHTML=icon(name);
    b.setAttribute('aria-label',title);b.dataset.tip=title;return b;
}
function field(name,control){
    const wrap=el('div','field');wrap.append(el('span','',name),control);return wrap;
}
function numeric(value,min,max,change){
    const n=el('input');n.type='number';n.min=min;n.max=max;n.value=value;
    n.onchange=()=>{n.value=Math.min(max,Math.max(min,Math.round(Number(n.value)||0)));change(+n.value)};
    return n;
}
let popup=null,closing=null,sequence=0;
function dismiss(restore=false){
    if(!popup)return;
    const {trigger,list}=popup;popup=null;
    trigger.setAttribute('aria-expanded','false');trigger.removeAttribute('aria-activedescendant');
    if(closing&&closing!==list)closing.remove();
    closing=list;
    list.classList.add('closing');list.inert=true;
    clearTimeout(list.cleanup);
    list.cleanup=setTimeout(()=>{
        if(closing===list){list.remove();closing=null}
    },155);
    if(restore)trigger.focus({preventScroll:true});
}
function select(label,values,index,change,cls=''){
    const trigger=btn(values[index]??'—',toggle,'select '+cls);
    trigger.setAttribute('role','combobox');trigger.setAttribute('aria-label',label);
    trigger.setAttribute('aria-expanded','false');trigger.setAttribute('aria-haspopup','listbox');
    const id='menu-'+(++sequence);
    trigger.setAttribute('aria-controls',id);
    function toggle(){
        if(popup?.trigger===trigger){dismiss();return}
        dismiss();trigger.focus({preventScroll:true});
        const box=trigger.getBoundingClientRect();
        const above=box.top-10,below=innerHeight-box.bottom-10;
        const up=below<Math.min(280,values.length*40+4)&&above>below;
        const width=Math.min(innerWidth-16,Math.max(box.width,145));
        Object.assign(list.style,{width:width+'px',left:Math.max(8,Math.min(box.left,innerWidth-width-8))+'px',
            [up?'bottom':'top']:(up?innerHeight-box.top+3:box.bottom+3)+'px',
            maxHeight:Math.min(300,up?above:below)+'px',transformOrigin:up?'bottom':'top'});
        list.classList.toggle('up',up);
        list.style[up?'top':'bottom']='auto';
        if(closing===list){clearTimeout(list.cleanup);closing=null}
        list.inert=false;
        list.classList.remove('closing');
        if(!list.isConnected)document.body.append(list);
        trigger.setAttribute('aria-expanded','true');
        popup={trigger,list,highlight,choose,at:-1};
        highlight(Math.max(index,0),values.length>3);
    }
    // Detached option nodes survive rapid reopen, without rebuilding the list.
    let at=-1;
    const list=el('div','options');list.id=id;list.setAttribute('role','listbox');
    list.setAttribute('aria-label',label);
    const options=values.map((v,i)=>{
        const item=el('div','option',v);item.id=id+'-'+i;item.setAttribute('role','option');
        item.setAttribute('aria-selected',i===index);
        item.onpointermove=()=>highlight(i,false);
        item.onmousedown=e=>e.preventDefault();
        item.onclick=()=>choose(i);
        list.append(item);return item;
    });
    function highlight(i,scroll){
        if(popup?.list!==list||i===popup.at)return;
        options[at]?.classList.remove('hot');at=popup.at=i;
        options[i].classList.add('hot');trigger.setAttribute('aria-activedescendant',options[i].id);
        if(scroll){const row=options[i];if(row.offsetTop<list.scrollTop)list.scrollTop=row.offsetTop;else if(row.offsetTop+row.offsetHeight>list.scrollTop+list.clientHeight)list.scrollTop=row.offsetTop+row.offsetHeight-list.clientHeight;}
    }
    function choose(i){
        dismiss(true);if(i===index)return;
        if(change(i)!==false){
            options[index]?.setAttribute('aria-selected','false');
            options[i].setAttribute('aria-selected','true');
            index=i;trigger.textContent=values[i];
        }
    }
    let search='',stamp=0;
    trigger.onkeydown=e=>{
        const k=e.key;
        if(k==='Tab'){dismiss();return}
        if(k==='Escape'){dismiss(true);e.preventDefault();return}
        if(!['ArrowDown','ArrowUp','Home','End',' ','Enter'].includes(k) && (k.length!==1||e.ctrlKey||e.altKey))return;
        e.preventDefault();
        if(popup?.trigger!==trigger){toggle();if([' ','Enter','ArrowDown','ArrowUp'].includes(k))return}
        if(k==='Enter'||k===' ')return popup.choose(popup.at);
        let i=popup.at;
        if(k==='ArrowDown')i++;
        else if(k==='ArrowUp')i--;
        else if(k==='Home')i=0;
        else if(k==='End')i=values.length-1;
        else{
            search=(performance.now()-stamp<700?search:'')+k.toLowerCase();stamp=performance.now();
            i=values.findIndex(v=>v.toLowerCase().startsWith(search));if(i<0)return;
        }
        popup.highlight(Math.max(0,Math.min(values.length-1,i)),true);
    };
    return trigger;
}
document.addEventListener('pointerdown',e=>{if(popup&&!popup.list.contains(e.target)&&!popup.trigger.contains(e.target))dismiss()},true);
addEventListener('resize',()=>dismiss());
addEventListener('blur',()=>dismiss());
addEventListener('scroll',e=>{if(popup&&e.target!==popup.list)dismiss()},true);

const labels={Escape:'Esc',Backquote:'\u0060 ~',Minus:'- _',Equal:'= +',Backspace:'⟵',BracketLeft:'[ {',BracketRight:'] }',Backslash:'\\ |',CapsLock:'Caps',Semicolon:'; :',Quote:"' \"",Comma:', <',Period:'. >',Slash:'/ ?',ShiftLeft:'Shift',ShiftRight:'Shift',ControlLeft:'Ctrl',ControlRight:'Ctrl',AltLeft:'Alt',AltRight:'Alt',Space:'────',MetaLeft:'⊞',Custom_Fnkey:'Fn',Menu:'☷',PrintScreen:'Print',ScrollLock:'Scroll',Insert:'Ins',Delete:'Del',PageUp:'PgUp',PageDown:'PgDn',ArrowUp:'▴',ArrowDown:'▾',ArrowLeft:'◂',ArrowRight:'▸'};
const rows=[
 [0,0,'0'],[2,0,'6 12 18 24'],[6.5,0,'30 36 42 48'],[11,0,'54 60 66 72'],[15.2,0,'78 84 90'],
 [0,1.26,'1 7 13 19 25 31 37 43 49 55 61 67 73 79:2'],[15.2,1.26,'85 91 87'],
 [0,2.26,'2:1.5 8 14 20 26 32 38 44 50 56 62 68 74 80:1.5'],[15.2,2.26,'86 92 93'],
 [0,3.26,'3:1.75 9 15 21 27 33 39 45 51 57 63 69 75:2.25'],
 [0,4.26,'5:2.25 10 16 22 28 34 40 46 52 58 64 70:2.75'],[16.2,4.26,'76'],
 [0,5.26,'11:1.25 17:1.25 23:1.25 29:6.25 65:1.25 71:1.25 77:1.25 83:1.25'],[15.2,5.26,'89 95 82']
];
const keys=[];
for(let [x,y,items] of rows){
    for(const entry of items.split(' ')){
        const [i,w=1]=entry.split(':').map(Number),id=NAMES[i];
        const text=labels[id]??(id.startsWith('Digit')?id[5]+' '+')!@#$%^&*('[id[5]]:id.replace(/^Key/,''));
        keys.push({i,id,text,x,y,w});x+=w;
    }
}
const keyName=code=>{
    const i=CODES.indexOf(code);
    const id=NAMES[i];return id?.replace(/^(Digit|Key)/,'')??'Code '+code;
};
function buildBoard(node,mini){
    const map=new Map();
    for(const {i,id,text,x,y,w} of keys){
        const light=w>1&&i!==29||x>=15||i===0||y===0&&x>6&&x<11;
        const cap=mini?el('i'):btn('',()=>pickKey(i));
        cap.className='cap'+(light?' white':'');
        cap.style.cssText='left:'+((x+.62)/19.44*100)+'%;top:'+((y+.61)/7.48*100)+'%;width:'+(w/19.44*100)+'%;height:'+(100/7.48)+'%;--hue:'+(x*8+23)+'deg';
        cap.append(el('span','',text));
        if(i===71)cap.firstChild.innerHTML=icon('logo');
        if(!mini){cap.setAttribute('aria-label',id);cap.title=id}
        node.append(cap);map.set(i,cap);
    }
    const leds=el('div','leds');
    for(const lock of ['CapsLock','ScrollLock','NumLock']){
        const bar=el('i',lock);bar.title=lock;leds.append(bar);
    }
    node.append(leds);
    return map;
}
