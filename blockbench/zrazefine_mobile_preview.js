/* ZRAZEFINE Mobile Preview — Blockbench 5.1+ (web & desktop). MIT. */
(function () {
  'use strict';
  const ID = 'zrazefine_mobile_preview';
  const defaults = { device: 'iphone', width: 2532, height: 1170, customFov: false, fov: 70, hideHands: true, safe: true, margin: 5, itemName: '', boneName: 'grip', calibrate: false, dx: 0, dy: 0, dz: 0, factor: 1, profiles: {}, sharedCalibration: true, splitMarks: {}, simpleVersion: 3 };
  const ratios = { native: 16/9, iphone: 19.5/9, android: 20/9, ipad: 4/3, tablet: 16/10 };
  let cfg = {...defaults}, action, timer, overlay, safeFrame, badge, active, originalRender, wrappedRender, proto, dialog;
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Math.abs(a-b) < 0.00001;
  function read() { try { const saved = JSON.parse(localStorage.getItem(ID) || '{}'); if (saved && typeof saved === 'object') { cfg = {...defaults,...saved}; if(saved.simpleVersion!==3){cfg.calibrate=false;cfg.profiles={};cfg.simpleVersion=3;} } } catch (_) {} }
  function save() { try { localStorage.setItem(ID, JSON.stringify(cfg)); } catch (_) {} }
  function first() { return typeof Project !== 'undefined' && Project && Project.bedrock_animation_mode === 'attachable_first' && typeof Modes !== 'undefined' && Modes.animate; }
  function preview() { if (typeof main_preview !== 'undefined' && main_preview && main_preview.canvas && main_preview.canvas.isConnected) return main_preview; return typeof Preview !== 'undefined' ? Preview.selected : null; }
  function ratio() { const r = cfg.device === 'custom' ? Number(cfg.width)/Number(cfg.height) : ratios[cfg.device]; return Number.isFinite(r) && r >= 0.3 && r <= 5 ? r : 16/9; }
  function fov() { return Math.max(30, Math.min(110, Number(cfg.fov) || 70)); }
  function restore(leaving) {
    if (!active) return;
    const a=active, p=a.p; active=null;
    if (p && p.canvas && p.canvas.isConnected) {
      let changed=false;
      if (near(p.aspect_ratio,a.lastRatio)) { p.aspect_ratio = leaving ? undefined : a.baseRatio; changed=true; }
      if (a.lastFov !== null && near(p.camPers.fov,a.lastFov)) {
        const native = leaving && typeof settings !== 'undefined' && settings.fov ? Number(settings.fov.value) : a.baseFov;
        p.setFOV(Number.isFinite(native) ? native : a.baseFov);
      }
      if (changed) p.resize();
    }
  }
  function createOverlay() {
    overlay=document.createElement('div'); overlay.style.cssText='position:fixed;z-index:35;pointer-events:none;display:none;box-sizing:border-box;';
    safeFrame=document.createElement('div'); safeFrame.style.cssText='position:absolute;box-sizing:border-box;border:1px dashed rgba(235,235,235,.85);pointer-events:none;'; overlay.appendChild(safeFrame);
    badge=document.createElement('button'); badge.type='button'; badge.title='Настройки Mobile Preview'; badge.style.cssText='position:absolute;right:8px;top:8px;pointer-events:auto;background:#202124e8;color:#fff;border:1px solid #73777f;border-radius:5px;padding:5px 9px;font:12px sans-serif;cursor:pointer;white-space:nowrap;';
    badge.addEventListener('pointerdown', e=>e.stopPropagation()); badge.addEventListener('click', e=>{e.stopPropagation();openSettings();}); overlay.appendChild(badge);document.body.appendChild(overlay);
  }
  function updateOverlay(p) {
    if (!overlay) return;
    const r=p.canvas.getBoundingClientRect(); if (!r.width || !r.height) {overlay.style.display='none';return;}
    Object.assign(overlay.style,{display:'block',left:r.left+'px',top:r.top+'px',width:r.width+'px',height:r.height+'px'});
    safeFrame.style.display=cfg.safe?'block':'none'; safeFrame.style.inset=Math.max(0,Math.min(20,Number(cfg.margin)||0))+'%';
    const labels={native:'16:9',iphone:'iPhone 19.5:9',android:'Android 20:9',ipad:'iPad 4:3',tablet:'Tablet 16:10',custom:cfg.width+'×'+cfg.height};
    badge.textContent=(labels[cfg.device]||'16:9')+'  / Studio';
  }
  function tick() {
    const p=preview();
    if (!first() || !p || p.isOrtho || !p.canvas || !p.canvas.isConnected) {restore(true);if(overlay)overlay.style.display='none';return;}
    if (!active || active.p!==p) {restore(false); active={p,baseRatio:p.aspect_ratio || 16/9,baseFov:p.camPers.fov,lastRatio:null,lastFov:null};}
    const a=active, r=ratio();
    if (a.lastRatio !== null && !near(p.aspect_ratio,a.lastRatio) && p.aspect_ratio) a.baseRatio=p.aspect_ratio;
    if (!near(p.aspect_ratio,r)) {p.aspect_ratio=r;p.resize();} a.lastRatio=r;
    if (cfg.customFov) {
      if (a.lastFov!==null && !near(p.camPers.fov,a.lastFov)) a.baseFov=p.camPers.fov;
      const f=fov(); if(!near(p.camPers.fov,f))p.setFOV(f);a.lastFov=f;
    } else if(a.lastFov!==null) {if(near(p.camPers.fov,a.lastFov))p.setFOV(a.baseFov);a.lastFov=null;}
    updateOverlay(p);
  }
  const studio=(function studioCode(){
  let panel=null, css=null, cameraOpen=false, advancedOpen=false, tab='animations';
  const channels=['position','rotation','scale'];
  const roles=['first','third','use_first','use_third'];
  const labels=['Удержание · 1-е лицо','Удержание · 3-е лицо','Использование · 1-е лицо','Использование · 3-е лицо'];
  const message=s=>Blockbench.showQuickMessage(s,3500);
  const ac=()=>typeof BBAnimation!=='undefined'?BBAnimation:Animation;
  const animations=()=>Array.isArray(ac().all)?ac().all:[];
  const slug=s=>String(s||'item').toLowerCase().replace(/[^a-z0-9_.-]+/g,'_').replace(/^_+|_+$/g,'')||'item';
  const itemName=()=>slug(cfg.itemName||((typeof Project!=='undefined'&&Project)?(Project.geometry_name||Project.name||'item'):'item'));
  const nameFor=(r)=>'animation.'+itemName()+'.'+r;
  const byRole=r=>animations().find(a=>a.name===nameFor(r));
  const allGroups=()=>typeof Group!=='undefined'&&Array.isArray(Group.all)?Group.all:[];
  function bone(){
    const gs=allGroups(), named=gs.filter(g=>g.name===cfg.boneName);
    const selected=gs.filter(g=>g.selected&&g.name===cfg.boneName);
    if(selected.length===1)return selected[0];
    if(named.length===1)return named[0];
    if(named.length>1)throw Error('Выберите нужную кость '+cfg.boneName+' в Outliner.');
    throw Error('Кость '+cfg.boneName+' не найдена. Укажите её имя в настройках.');
  }
  function inProject(){
    if(typeof Project==='undefined'||!Project||typeof Modes==='undefined'||!Modes.animate)throw Error('Откройте модель и режим Animate.');
    if(typeof Format!=='undefined'&&Format&&!Format.animation_mode)throw Error('Формат проекта не поддерживает анимации.');
  }
  function getAnimator(a,g){return a.animators&&a.animators[g.uuid];}
  function sorted(animator,ch){return (animator?.keyframes||[]).filter(k=>k.channel===ch).slice().sort((a,b)=>a.time-b.time);}
  function point(k){const p=k?.data_points?.[0];return p?{x:p.x,y:p.y,z:p.z}:null;}
  function defaultsFor(ch){const n=ch==='scale'?1:0;return{x:n,y:n,z:n};}
  function createFrame(b,ch,t,p,undo){const k=b.createKeyframe({data_points:[{x:p.x,y:p.y,z:p.z}],interpolation:'linear'},t,ch,undo,false);if(!k||typeof k.set!=='function')throw Error('Не удалось создать кадр '+ch);for(const ax of ['x','y','z'])k.set(ax,p[ax],0);return k;}
  function createOne(role){
    inProject();const g=bone(), existing=byRole(role);
    const wantFirst=role.endsWith('first');
    if(wantFirst!==!!first())throw Error('В верхней панели выберите '+(wantFirst?'Item 1st Person':'Item 3rd Person')+'.');
    if(existing){existing.select(); if(typeof g.select==='function')g.select(); renderPanel();return;}
    const isUse=role.startsWith('use_');
    const base=isUse?byRole(role.slice(4)):null;
    if(isUse&&!base)throw Error('Сначала создайте и настройте удержание в этом виде.');
    const source=base?getAnimator(base,g):null;
    if(isUse&&(!source||!source.keyframes.length))throw Error('Сначала настройте начальную позу удержания.');
    const duration=isUse?1:1;
    const a=new (ac())({name:nameFor(role),length:duration,loop:isUse?'once':'loop',scope:g.scope});
    a.scope=g.scope;
    // Register and select before creating keyframes: the editor updates Animation.selected.length.
    a.add(true);
    a.select();
    if(ac().selected!==a)throw Error('Blockbench не выбрал новую анимацию. Выберите её слева и добавьте кадры вручную.');
    if(typeof g.select==='function')g.select();
    const b=a.getBoneAnimator(g);
    if(!b)throw Error('Кость вне области анимации. Проверьте Scope.');
    for(const ch of channels){
      const src=source&&sorted(source,ch).find(k=>Math.abs(k.time)<0.0001);
      const p=point(src)||defaultsFor(ch);
      createFrame(b,ch,0,p,false);
      // The final pose is added only when requested.
    }
    a.setLength(duration);
    if(typeof g.select==='function')g.select();
    if(typeof Timeline!=='undefined'&&typeof Timeline.setTime==='function')Timeline.setTime(0);
    if(typeof Animator!=='undefined'&&Animator.preview)Animator.preview();
    message('Анимация создана. Настройте позу в редакторе.');renderPanel();
  }
  function current(){const a=ac().selected;if(!a)throw Error('Сначала выберите анимацию.');return a;}
  function closeLoop(){
    inProject();const a=current(),g=bone(),b=getAnimator(a,g);
    if(!b)throw Error('В выбранной анимации нет кадров этой кости.');
    const length=Math.max(Number(a.length)||0,Number(a.getMaxLength?.())||0);
    if(length<=0)throw Error('Укажите длительность анимации.');
    const edits=[];
    for(const ch of channels){const frames=sorted(b,ch);if(!frames.length)continue;
      const start=frames.find(k=>Math.abs(k.time)<0.0001);
      if(!start)throw Error('Для '+ch+' отсутствует кадр на 0.0 с.');
      if(start.data_points?.length!==1)throw Error('Сложный начальный кадр '+ch+' — закройте цикл вручную.');
      edits.push({ch,p:point(start),end:frames.find(k=>Math.abs(k.time-length)<0.0001)});
    }
    if(!edits.length)throw Error('Нет ключевых кадров.');
    if(edits.some(e=>e.end)&&!confirm('Заменить конечные кадры выбранной кости начальными?'))return;
    if(edits.some(e=>e.end&&e.end.data_points?.length!==1))throw Error('Сложные конечные кадры — измените вручную.');
    for(const e of edits){
      if(e.end){
        Undo.initEdit({keyframes:[e.end]});
        for(const axis of ['x','y','z'])e.end.set(axis,e.p[axis],0);
        Undo.finishEdit('Match loop endpoint',{keyframes:[e.end]});
      }else createFrame(b,e.ch,length,e.p,true);
    }
    a.setLoop('loop',true);a.setLength(length);
    if(typeof Animator!=='undefined'&&Animator.preview)Animator.preview();
    message('Цикл замкнут для кости '+g.name+'.');
  }
  function repeatStart(){
    inProject();const a=current(),t=Number(Timeline.time);
    if(!Number.isFinite(t)||t<=0)throw Error('Выберите время после 0.0 на таймлайне.');
    const jobs=[];
    for(const b of Object.values(a.animators||{})){
      if(typeof b.createKeyframe!=='function')continue;
      for(const ch of channels){
        const ks=sorted(b,ch),k=ks.find(k=>Math.abs(k.time)<0.0001);
        if(!k)continue;
        const end=ks.find(k=>Math.abs(k.time-t)<0.0001);
        if(k.data_points?.length!==1||(end&&end.data_points?.length!==1))throw Error('Сложные кадры необходимо копировать вручную.');
        jobs.push({b,ch,p:point(k),end});
      }
    }
    if(!jobs.length)throw Error('Нет начальной позы.');
    if(jobs.some(j=>j.end)&&!confirm('Заменить кадры в текущей точке?'))return;
    for(const j of jobs){
      if(j.end){Undo.initEdit({keyframes:[j.end]});for(const ax of ['x','y','z'])j.end.set(ax,j.p[ax],0);Undo.finishEdit('Repeat opening pose',{keyframes:[j.end]});}
      else createFrame(j.b,j.ch,t,j.p,true);
    }
    if(t>Number(a.length))a.setLength(t);
    if(typeof Animator!=='undefined'&&Animator.preview)Animator.preview();
    showResult('Начало скопировано на '+t.toFixed(3)+' с. Зацикливание не включено.');
  }
  function selectRole(r){createOne(r);}
  function profileKey(){const p=typeof Project!=='undefined'&&Project;return 'p:'+String(p?(p.geometry_name||p.name||'model'):'model')+':'+itemName()+':'+cfg.boneName;}
  function profile(){return (cfg.profiles||{})[profileKey()]||null;}
  function setProfile(p){cfg.profiles={...(cfg.profiles||{}),[profileKey()]:p};save();}
  function rawCompile(a){if(typeof a.compileBedrockAnimation!=='function')throw Error('Экспорт недоступен в этой версии Blockbench.');const j=a.compileBedrockAnimation();if(!j||typeof j!=='object')throw Error('Не удалось экспортировать '+a.name);return JSON.parse(JSON.stringify(j));}
  function vectorAtZero(track,n){
    if(track===undefined)return [n,n,n];
    if(Array.isArray(track)&&track.length===3&&track.every(numeric))return track.slice();
    if(numeric(track))return [track,track,track];
    if(track&&typeof track==='object'&&!Array.isArray(track)){
      if('post' in track)return vectorAtZero(track.post,n);
      if('pre' in track)return vectorAtZero(track.pre,n);
      const keys=Object.keys(track).filter(k=>Number.isFinite(Number(k))).sort((a,b)=>Number(a)-Number(b));
      const key=keys.find(k=>Math.abs(Number(k))<0.00001);
      if(key!==undefined)return vectorAtZero(track[key],n);
      if(keys.length)throw Error('В эталоне нужен кадр на 0.0 с.');
    }
    throw Error('Эталон должен содержать числовые координаты, без MoLang.');
  }
  function referenceCalibration(){
    inProject();const g=bone(), a=byRole('first');
    if(!a)throw Error('Сначала создайте и настройте анимацию удержания от первого лица.');
    const source=rawCompile(a).bones?.[g.name];
    if(!source)throw Error('В first нет анимации кости '+g.name);
    const key=profileKey();
    Blockbench.import({extensions:['json'],type:'Bedrock animation JSON',readtype:'text',multiple:false},files=>run(()=>{
      if(!files||!files.length)return;
      if(profileKey()!==key)throw Error('Проект изменился. Повторите импорт.');
      const json=JSON.parse(files[0].content), entries=Object.entries(json.animations||{});
      const candidates=entries.filter(([n,v])=>v?.bones?.[g.name]&&/\.(first|first_person)$/.test(n));
      let ref=entries.find(([n,v])=>n===a.name&&v?.bones?.[g.name]);
      if(!ref&&candidates.length===1)ref=candidates[0];
      if(!ref){const eligible=entries.filter(([n,v])=>v?.bones?.[g.name]);if(eligible.length===1)ref=eligible[0];}
      if(!ref)throw Error('Неоднозначный эталон. Экспортируйте отдельно проверенную анимацию удержания first.');
      const target=ref[1].bones[g.name], oldP=vectorAtZero(source.position,0), newP=vectorAtZero(target.position,0);
      const oldS=vectorAtZero(source.scale,1),newS=vectorAtZero(target.scale,1);
      if(oldS.some(v=>v<=0)||newS.some(v=>v<=0))throw Error('Масштаб эталона должен быть положительным.');
      const delta=newP.map((v,i)=>v-oldP[i]), scales=newS.map((v,i)=>v/oldS[i]);
      const oldR=vectorAtZero(source.rotation,0),newR=vectorAtZero(target.rotation,0);
      const differs=oldR.some((v,i)=>Math.abs(v-newR[i])>0.1);
      setProfile({delta,scales,reference:ref[0],enabled:true});
      renderPanel();
      showResult('Калибровка сохранена для этого предмета. Смещение: '+delta.map(v=>v.toFixed(2)).join(', ')+'. Масштаб: '+scales.map(v=>v.toFixed(2)).join(', ')+(differs?'\nПовороты отличаются: поправка поворота не вычислялась. Проверьте ориентацию отдельно.':'')+'\nПроверьте экспорт в игре.');
    }));
  }
  function numeric(v){return typeof v==='number'&&Number.isFinite(v);}
  function mapVector(value,op){
    if(Array.isArray(value)&&value.length===3&&value.every(numeric))return value.map((v,i)=>op(v,i));
    if(numeric(value))return [0,1,2].map(i=>op(value,i));
    if(value&&typeof value==='object'&&!Array.isArray(value)){
      const out={...value};
      for(const k of Object.keys(out)){
        if(k==='lerp_mode')continue;
        out[k]=mapVector(out[k],op);
      }return out;
    }
    throw Error('Калибровка не применяется к выражениям MoLang. Отключите её для экспорта.');
  }
  // Reference pose correction for the standard six-bone item rig.
  const referenceRig=[
    ['grip',[6,14,-1.7]],['rightItem',[6,15,1]],['rightArm',[5,22,0]],
    ['body',[0,24,0]],['waist',[0,12,0]],['root',[0,0,0]]
  ];
  const sharedProfile={enabled:true,delta:[3.5,-17,2],scales:[1.15,1.15,1.15],reference:'Standard item rig'};
  function compatibleRig(g){
    let n=g;
    for(const [name,pivot] of referenceRig){
      if(!n||typeof n!=='object'||n.name!==name||!n.origin||!pivot.every((v,i)=>Math.abs(Number(n.origin[i])-v)<0.001))return false;
      if(n.rotation&&Array.from(n.rotation).some(v=>Math.abs(Number(v))>0.001))return false;
      n=n.parent;
    }
    return !n||n==='root';
  }
  function effectiveProfile(g){
    const p=profile();
    if(p)return p;
    return cfg.sharedCalibration&&compatibleRig(g)?sharedProfile:null;
  }
  function compile(a,g,calibrate){
    const data=rawCompile(a), p=effectiveProfile(g);
    if(calibrate&&p?.enabled&&/\.(first|use_first)$/.test(a.name)){
      const b=data.bones?.[g.name];
      if(!b)throw Error('В '+a.name+' отсутствует кость '+g.name);
      const delta=p.delta, scales=p.scales;
      if(delta.some(v=>!numeric(v))||scales.some(v=>!numeric(v)||v<=0))throw Error('Некорректная калибровка.');
      if(delta.some(v=>v!==0))b.position=b.position===undefined?delta:mapVector(b.position,(v,i)=>v+delta[i]);
      if(scales.some(v=>v!==1))b.scale=b.scale===undefined?scales:mapVector(b.scale,(v,i)=>v*scales[i]);
    }
    return data;
  }
  function screenCheck(g){
    if(!first())return 'Проверка рамки: переключитесь в Item 1st Person.';
    const p=preview(),cam=p?.camPers;if(!cam||typeof THREE==='undefined'||typeof Cube==='undefined')return 'Проверка рамки недоступна.';
    let count=0,inside=0,safe=0;
    const edge=1-2*Math.max(0,Math.min(20,Number(cfg.margin)||0))/100;
    cam.updateMatrixWorld(true);
    for(const cube of Cube.all){
      let node=cube.parent;let match=false;
      while(node&&typeof node==='object'){if(node===g){match=true;break;}node=node.parent;}
      const mesh=cube.mesh;if(!match||!mesh||!mesh.visible||!mesh.geometry)continue;
      mesh.updateWorldMatrix(true,false);mesh.geometry.computeBoundingBox();const box=mesh.geometry.boundingBox;if(!box)continue;
      for(const x of [box.min.x,box.max.x])for(const y of [box.min.y,box.max.y])for(const z of [box.min.z,box.max.z]){
        const v=new THREE.Vector3(x,y,z).applyMatrix4(mesh.matrixWorld).project(cam);count++;
        if(Math.abs(v.x)<=1&&Math.abs(v.y)<=1&&v.z>=-1&&v.z<=1)inside++;
        if(Math.abs(v.x)<=edge&&Math.abs(v.y)<=edge&&v.z>=-1&&v.z<=1)safe++;
      }
    }
    if(!count)return 'Проверка рамки: не найдена видимая геометрия в выбранной кости.';
    return 'Текущий кадр: '+inside+'/'+count+' углов кубов внутри экрана; '+safe+'/'+count+' внутри безопасной зоны. Это приблизительная проверка.';
  }
  function validate(){
    inProject();const g=bone(), out=[];
    out.push('Кость: '+g.name+' · Scope '+g.scope);
    for(const r of roles){
      const a=byRole(r);
      if(!a){out.push('Нет: '+nameFor(r));continue;}
      const b=getAnimator(a,g);
      if(!b||!b.keyframes.length){out.push('Нет кадров: '+a.name);continue;}
      const notes=[];
      for(const ch of channels){const ks=sorted(b,ch);
        if(!ks.length)notes.push('нет '+ch);
        else if(Math.abs(ks[0].time)>0.0001)notes.push(ch+': нет кадра 0');
        if(ch==='scale'&&ks.some(k=>k.data_points.some(p=>['x','y','z'].some(ax=>String(p[ax]).trim()!==''&&Number.isFinite(Number(p[ax]))&&Number(p[ax])<=0))))notes.push('масштаб <= 0');
        if(a.loop==='loop'&&ks.length>1){const end=ks.find(k=>Math.abs(k.time-a.length)<0.0001);
          if(!end||JSON.stringify(point(ks[0]))!==JSON.stringify(point(end)))notes.push(ch+': проверьте стык цикла');}
      }
      out.push((notes.length?'Проверить: ':'Готово: ')+a.name+(notes.length?' — '+notes.join(', '):''));
    }
    out.push(screenCheck(g));
    showResult(out.join('\n'));
  }
  function splitMarkKey(a){return profileKey()+':'+a.name;}
  function marks(a){return cfg.splitMarks?.[splitMarkKey(a)]||{};}
  function setMarks(a,v){cfg.splitMarks={...cfg.splitMarks,[splitMarkKey(a)]:v};save();}
  function duration(a){return Math.max(Number(a.length)||0,Number(a.getMaxLength?.())||0);}
  function roundTime(t){return Math.round(t*10000)/10000;}
  function tk(t){return String(roundTime(t)).replace(/^([0-9]+)$/,'$1.0');}
  function vector(v){
    if(numeric(v))return [v,v,v];
    if(Array.isArray(v)&&v.length===3&&v.every(numeric))return v.slice();
    throw Error('Для разделения нужны числовые линейные кадры.');
  }
  function parseTrack(v){
    if(numeric(v)||Array.isArray(v))return {constant:true,value:vector(v)};
    const frames=Object.entries(v||{}).map(([k,p])=>{
      if(!Number.isFinite(Number(k)))throw Error('Неизвестный формат ключевого кадра.');
      if(p&&typeof p==='object'&&!Array.isArray(p)){
        if(p.lerp_mode&&p.lerp_mode!=='linear')throw Error('Для разделения используйте Linear.');
        if(p.pre!==undefined&&p.post!==undefined&&JSON.stringify(vector(p.pre))!==JSON.stringify(vector(p.post)))throw Error('Разрыв позы pre/post. Разделите вручную.');
        p=p.post??p.pre;
      }
      return [Number(k),vector(p)];
    }).sort((a,b)=>a[0]-b[0]);
    if(!frames.length)throw Error('Пустой канал.');
    return {frames};
  }
  function sampleTrack(track,t){
    if(track.constant)return track.value.slice();
    const f=track.frames;
    if(t<=f[0][0])return f[0][1].slice();
    for(let i=1;i<f.length;i++)if(t<=f[i][0]){
      const [a,p]=f[i-1],[b,q]=f[i];
      return p.map((v,j)=>v+(q[j]-v)*(t-a)/(b-a));
    }
    return f[f.length-1][1].slice();
  }
  function splitAnimation(data,start,end,len){
    if(![start,end,len].every(numeric)||!(start>0&&end>start&&len>end))throw Error('Укажите две границы внутри анимации.');
    if(Object.keys(data).some(k=>!['loop','animation_length','bones'].includes(k)))throw Error('Специальные параметры или события: экспортируйте анимацию целиком.');
    const pieces=[[0,start],[start,end],[end,len]].map(([from,to],i)=>({from,to,out:{...(i===1?{loop:true}:{}),animation_length:roundTime(to-from),bones:{}}}));
    for(const [name,b] of Object.entries(data.bones||{})){
      for(const p of pieces)p.out.bones[name]={};
      for(const [ch,value] of Object.entries(b)){
        if(!channels.includes(ch))throw Error('Неподдерживаемый канал '+ch);
        const track=parseTrack(value),a=sampleTrack(track,start),z=sampleTrack(track,end);
        if(a.some((v,i)=>Math.abs(v-z[i])>0.001))throw Error('Позы не совпадают: '+name+' / '+ch+'. Выберите одинаковые кадры.');
        for(const p of pieces){
          if(track.constant){p.out.bones[name][ch]=value;continue;}
          const result={'0.0':sampleTrack(track,p.from)};
          for(const [t,v] of track.frames)if(t>p.from+0.00005&&t<p.to-0.00005)result[tk(t-p.from)]=v.slice();
          result[tk(p.to-p.from)]=sampleTrack(track,p.to);
          p.out.bones[name][ch]=result;
        }
      }
    }
    return pieces.map(p=>p.out);
  }
  function markBoundary(key){
    inProject();const a=current(),t=roundTime(Number(Timeline.time));
    if(!/\.use_(first|third)$/.test(a.name))throw Error('Выберите анимацию использования.');
    if(!numeric(t)||t<=0||t>=duration(a))throw Error('Выберите время внутри анимации.');
    setMarks(a,{...marks(a),[key]:t,enabled:false});renderPanel();
  }
  function enableSplit(){
    const a=current(),m=marks(a);
    const parts=splitAnimation(compile(a,bone(),true),m.start,m.end,duration(a));
    setMarks(a,{...m,enabled:true});renderPanel();
    showResult('Границы совпадают. Длительности: '+parts.map(p=>p.animation_length+' с').join(' / ')+'. Разделение применяется при экспорте.');
  }
  function exportFile(all){
    inProject();const g=bone();
    const list=all?roles.map(byRole).filter(Boolean):[current()];
    if(!list.length)throw Error('Нет анимаций для экспорта.');
    const data={format_version:'1.8.0',animations:{}};
    for(const a of list){
      const m=marks(a),dataA=compile(a,g,true);
      if(m.enabled){
        const p=splitAnimation(dataA,m.start,m.end,duration(a));
        for(let i=0;i<3;i++)data.animations[a.name+'_'+['start','loop','end'][i]]=p[i];
      }else data.animations[a.name]=dataA;
    }
    Blockbench.export({type:'Bedrock Animation',extensions:['json'],name:itemName()+'.animation',savetype:'text',content:JSON.stringify(data,null,2)});
    message(effectiveProfile(g)?.enabled?'JSON подготовлен с поправкой первого лица.':'JSON подготовлен без калибровки.');
  }
  function showResult(t){const el=panel?.querySelector('.zmp-result');if(el){el.textContent=t;el.hidden=false;}else message(t);}
  function run(fn){try{fn();}catch(e){showResult(e.message||String(e));message(e.message||String(e));}}
  function el(tag,cls,t){const n=document.createElement(tag);if(cls)n.className=cls;if(t!==undefined)n.textContent=t;return n;}
  function button(t,fn,primary=false){const n=el('button',primary?'zmp-button primary':'zmp-button',t);n.type='button';n.onclick=()=>run(fn);return n;}
  function section(parent,title,sub){const s=el('div','zmp-section');s.append(el('div','zmp-label',title));if(sub)s.append(el('div','zmp-muted',sub));parent.append(s);return s;}
  function field(parent,label,key,type,opts){
    const row=el('label','zmp-field');row.append(el('span','',label));
    const input=el(type==='select'?'select':'input','');
    if(type==='select'){for(const [v,t] of Object.entries(opts)){const o=el('option','',t);o.value=v;input.append(o);}input.value=cfg[key];}
    else {input.type=type;if(type==='checkbox')input.checked=!!cfg[key];else input.value=cfg[key]??'';if(type==='number'&&opts){input.min=opts[0];input.max=opts[1];input.step=opts[2]||'any';}}
    input.onchange=()=>{cfg[key]=type==='checkbox'?input.checked:type==='number'?Number(input.value):input.value;save();tick();if(key==='device'||key==='customFov'||key==='itemName'||key==='boneName'||key==='safe'||key==='sharedCalibration')renderPanel();};
    row.append(input);parent.append(row);
  }
  function renderPanel(){
    if(!panel)return;panel.replaceChildren();
    const head=el('div','zmp-head'), brand=el('div','');
    brand.append(el('div','zmp-eyebrow','ZRAZEFINE / STUDIO 4.0'),el('div','zmp-title','Animation Studio'));
    head.append(brand,button('Закрыть',()=>{panel.remove();panel=null;}));panel.append(head);
    const tabs=el('div','zmp-tabs');
    for(const [id,title] of [['animations','Анимации'],['loop','Цикл'],['export','Экспорт'],['settings','Настройки']]){
      const b=button(title,()=>{tab=id;renderPanel();});b.classList.toggle('active',tab===id);tabs.append(b);
    }panel.append(tabs);
    if(typeof Project==='undefined'||!Project||typeof Modes==='undefined'||!Modes.animate){
      panel.append(el('div','zmp-muted','Откройте модель и режим Animate, затем откройте Studio заново.'));
    }else{
      if(tab==='animations'){
      const s=section(panel,'Создание','Выберите вид в верхней панели Blockbench. Нажмите нужную кнопку, затем настройте позу.');
      field(s,'Имя предмета','itemName','text');
      for(let i=0;i<roles.length;i++){const r=roles[i],a=byRole(r);s.append(button((a?'Открыть: ':'Создать: ')+labels[i],()=>selectRole(r)));}
      const q=section(panel,'Редактирование','Для повторения начала выберите нужное время на таймлайне.');
      q.append(button('Повторить начало',repeatStart,true),button('Проверить текущий кадр',()=>{inProject();showResult(screenCheck(bone()));}));
      }else if(tab==='loop'){
      const selected=ac().selected,m=selected?marks(selected):{};
      const loop=section(panel,'Начало / цикл / конец',selected?selected.name:'Выберите анимацию использования.');
      const len=selected?duration(selected):0;
      const valid=typeof m.start==='number'&&typeof m.end==='number'&&m.start>0&&m.end>m.start&&m.end<len;
      const bar=el('div','zmp-segments');
      ['Начало','Цикл','Конец'].forEach((title,i)=>{
        const seg=el('div','zmp-segment'+(i===1?' middle':''),title);
        if(valid){const lengths=[m.start,m.end-m.start,len-m.end];seg.style.flexGrow=String(lengths[i]/len);seg.append(el('small','',lengths[i].toFixed(2)+' с'));}
        bar.append(seg);
      });
      loop.append(bar,el('div','zmp-muted','Выберите время на таймлайне, затем нажмите кнопку границы. Исходные кадры не меняются.'));
      loop.append(button('Начало цикла: '+(m.start??'—'),()=>markBoundary('start')),button('Конец цикла: '+(m.end??'—'),()=>markBoundary('end')),button('Проверить и разделить',enableSplit,true));
      loop.append(el('div','zmp-muted',m.enabled?'Разделение включено при экспорте.':'Экспорт целиком.'));
      loop.append(button('Сбросить разделение',()=>{setMarks(current(),{});renderPanel();}));
      const other=section(panel,'Обычный цикл');
      other.append(button('Повторить начало',repeatStart),button('Замкнуть весь цикл',closeLoop));
      }else if(tab==='export'){
      const exp=section(panel,'Экспорт','Сохраните BBMODEL отдельно. JSON содержит анимации, а не модель.');
      exp.append(button('Экспорт всех готовых анимаций',()=>exportFile(true),true),button('Экспорт выбранной анимации',()=>exportFile(false)));
      exp.append(button('Проверить комплект',validate));
      for(const r of roles){const a=byRole(r);if(a)exp.append(el('div','zmp-muted',a.name+(marks(a).enabled?' — 3 части':' — целиком')));}
      }else if(tab==='settings'){
      panel.append(button(cameraOpen?'Камера — свернуть':'Камера — настройки',()=>{cameraOpen=!cameraOpen;renderPanel();}));
      if(cameraOpen){
        const c=section(panel,'Камера','Только предпросмотр. Сохраняет параметры устройства.');
        field(c,'Экран','device','select',{native:'16:9',iphone:'iPhone 19.5:9',android:'Android 20:9',ipad:'iPad 4:3',tablet:'16:10',custom:'Своё разрешение'});
        if(cfg.device==='custom'){field(c,'Ширина','width','number',[100,10000,1]);field(c,'Высота','height','number',[100,10000,1]);}
        field(c,'Скрыть руки','hideHands','checkbox');field(c,'Безопасная рамка','safe','checkbox');if(cfg.safe)field(c,'Отступ, %','margin','number',[0,20,1]);
        field(c,'Свой вертикальный FOV','customFov','checkbox');if(cfg.customFov)field(c,'FOV','fov','number',[30,110,1]);
      }
      const p=profile();
      let sharedOK=false;try{sharedOK=compatibleRig(bone());}catch(_){}
      const status=p?(p.enabled?'индивидуальная':'отключена'):(cfg.sharedCalibration&&sharedOK?'автоматическая':'без поправок');
      panel.append(button((advancedOpen?'Калибровка — свернуть':'Калибровка — '+status),()=>{advancedOpen=!advancedOpen;renderPanel();}));
      if(advancedOpen){
        const c=section(panel,'Калибровка','Импортируйте JSON уже проверенного удержания того же предмета с той же геометрией и костью. Поправки применяются только при экспорте first / use_first, не к проекту.');
        field(c,'Кость','boneName','text');
        field(c,'Общая калибровка','sharedCalibration','checkbox');
        c.append(el('div','zmp-muted',sharedOK?'Стандартная структура костей найдена. Общая поправка: X +3.5, Y -17, Z +2; масштаб ×1.15.':'Структура костей отличается. Общая поправка не применяется.'));
        c.append(el('div','zmp-muted','Индивидуальный эталон имеет приоритет над общей калибровкой.'));
        c.append(button('Импорт проверенной анимации',referenceCalibration));
        if(p){c.append(el('div','zmp-muted','Эталон: '+p.reference+' · X/Y/Z: '+p.delta.map(v=>v.toFixed(2)).join(' / ')+' · Scale: '+p.scales.map(v=>v.toFixed(2)).join(' / ')));c.append(button(p.enabled?'Отключить калибровку':'Включить калибровку',()=>{setProfile({...p,enabled:!p.enabled});renderPanel();}));}
        if(p)c.append(button('Удалить индивидуальную поправку',()=>{delete cfg.profiles[profileKey()];save();renderPanel();}));
        c.append(el('div','zmp-muted','Общая поправка — экспериментальный стартовый профиль. В редакторе поза не меняется. Проверьте результат в игре.'));
      }
      }
    }
    const result=el('pre','zmp-result');result.hidden=true;panel.append(result);
  }
  function openStudio(){
    if(panel){panel.remove();panel=null;return;}
    panel=el('div','zmp-panel');panel.setAttribute('role','dialog');panel.setAttribute('aria-label','Animation Studio');
    panel.addEventListener('keydown',e=>e.stopPropagation());panel.addEventListener('pointerdown',e=>e.stopPropagation());panel.addEventListener('wheel',e=>e.stopPropagation(),{passive:true});
    document.body.append(panel);renderPanel();
  }
  function studioLoad(){
    css=el('style','');css.textContent=`
.zmp-panel{position:fixed;z-index:90;top:64px;right:12px;width:min(380px,calc(100vw - 24px));max-height:calc(100vh - 86px);overflow:auto;box-sizing:border-box;padding:18px;background:#141414;color:#f5f5f5;border:1px solid #444;border-radius:12px;box-shadow:0 12px 40px #0007;font:13px -apple-system,BlinkMacSystemFont,Arial,sans-serif;overscroll-behavior:contain}
.zmp-panel *{box-sizing:border-box}.zmp-head{display:flex;align-items:center;justify-content:space-between;gap:12px;margin-bottom:16px}.zmp-eyebrow{font-size:10px;letter-spacing:1.6px;color:#a6a6a6}.zmp-title{font-size:21px;font-weight:650;letter-spacing:-.7px;margin-top:3px}.zmp-tabs{display:flex;gap:4px;padding:4px;background:#242424;border-radius:8px;margin-bottom:14px}.zmp-tabs .zmp-button{flex:1;min-width:0;margin:0;padding:8px 3px;text-align:center;border:0;background:transparent;color:#aaa;font-size:11px}.zmp-tabs .active{color:#111;background:#eee}.zmp-section{border-top:1px solid #333;padding:12px 0 4px}.zmp-label{font-size:14px;font-weight:650;margin-bottom:5px}.zmp-muted{font-size:11px;color:#aaa;line-height:1.45;margin-bottom:12px}.zmp-field{display:flex;align-items:center;justify-content:space-between;gap:12px;min-height:36px;margin:3px 0}.zmp-field input:not([type=checkbox]),.zmp-field select{width:140px;padding:7px 8px;border:1px solid #444;border-radius:6px;color:#eee;background:#222;font:inherit}.zmp-field input[type=checkbox]{accent-color:#eee;width:18px;height:18px}.zmp-button{display:block;width:100%;margin:5px 0;padding:9px 10px;border:1px solid #444;border-radius:7px;background:#222;color:#eee;text-align:left;font:inherit;cursor:pointer;min-height:34px}.zmp-head .zmp-button{width:auto;color:#aaa;background:transparent;font-size:11px}.zmp-button:hover{background:#353535}.zmp-button.primary{background:#f2f2f2;color:#111;border-color:#f2f2f2;font-weight:600}.zmp-segments{display:flex;gap:4px;margin:12px 0}.zmp-segment{flex:1;min-width:0;text-align:center;background:#333;border-radius:6px;padding:12px 3px;font-size:11px}.zmp-segment.middle{background:#eee;color:#111}.zmp-segment small{display:block;margin-top:5px;opacity:.8}.zmp-result{white-space:pre-wrap;overflow-wrap:anywhere;line-height:1.6;font:11px monospace;background:#202020;border:1px solid #444;padding:10px;border-radius:7px;margin-top:10px;color:#eee}`;
    document.head.append(css);
  }
  function studioUnload(){if(panel)panel.remove();if(css)css.remove();panel=null;css=null;}
  return {openStudio,studioLoad,studioUnload};
})();
  function openSettings(){studio.openStudio();}
  function handMeshes(){
    if(!Project||Project.multi_file_ruleset!=='bedrock_attachable'||typeof Cube==='undefined')return [];
    const result=[];
    for(const cube of Cube.all){
      let node=cube.parent, arm=null, item=false;
      while(node&&typeof node==='object'){
        if(/^(right|left)item$|^grip$/i.test(node.name||''))item=true;
        if(/^(right|left)arm$/i.test(node.name||''))arm=node;
        node=node.parent;
      }
      if(arm&&!item&&cube.mesh&&(!cube.scope||cube.scope===1||arm.scope===1))result.push(cube.mesh);
    }
    return result;
  }
  const plugin=typeof BBPlugin!=='undefined'?BBPlugin:Plugin;
  plugin.register(ID,{
    title:'ZRAZEFINE Animation Studio',author:'ZRAZEFINE',description:'Tabbed animation tools, repeat opening pose, three-part loop export and mobile calibration.',icon:'smartphone',version:'4.0.0',min_version:'5.1.0',variant:'both',
    onload(){
      read();createOverlay();studio.studioLoad();
      action=new Action(ID+'_open',{name:'ZRAZEFINE Animation Studio',icon:'smartphone',click:openSettings});MenuBar.addAction(action,'tools');
      proto=Preview.prototype;originalRender=proto.render;
      wrappedRender=function(...args){
        if(!cfg.hideHands||!first()||this!==preview()) return originalRender.apply(this,args);
        const hidden=handMeshes().filter(m=>m.visible);
        try{for(const m of hidden)m.visible=false;return originalRender.apply(this,args);}finally{for(const m of hidden)m.visible=true;}
      };proto.render=wrappedRender;
      timer=setInterval(tick,180);tick();Blockbench.showQuickMessage('Animation Studio — Tools → ZRAZEFINE Animation Studio',3500);
    },
    onunload(){studio.studioUnload();clearInterval(timer);restore(false);if(proto&&proto.render===wrappedRender)proto.render=originalRender;if(overlay)overlay.remove();if(dialog)dialog.hide();if(action)action.delete();}
  });
})();
