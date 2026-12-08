/* ZRAZEFINE Mobile Preview — Blockbench 5.1+ (web & desktop). MIT. */
(function () {
  'use strict';
  const ID = 'zrazefine_mobile_preview';
  const defaults = { device: 'iphone', width: 2532, height: 1170, customFov: false, fov: 70, hideHands: true, safe: true, margin: 5 };
  const ratios = { native: 16/9, iphone: 19.5/9, android: 20/9, ipad: 4/3, tablet: 16/10 };
  let cfg = {...defaults}, action, timer, overlay, safeFrame, badge, active, originalRender, wrappedRender, proto, dialog;
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Math.abs(a-b) < 0.00001;
  function read() { try { const saved = JSON.parse(localStorage.getItem(ID) || '{}'); if (saved && typeof saved === 'object') cfg = {...defaults,...saved}; } catch (_) {} }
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
    safeFrame=document.createElement('div'); safeFrame.style.cssText='position:absolute;box-sizing:border-box;border:1px dashed rgba(125,220,172,.92);pointer-events:none;'; overlay.appendChild(safeFrame);
    badge=document.createElement('button'); badge.type='button'; badge.title='Настройки Mobile Preview'; badge.style.cssText='position:absolute;right:8px;top:8px;pointer-events:auto;background:#202124e8;color:#fff;border:1px solid #73777f;border-radius:5px;padding:5px 9px;font:12px sans-serif;cursor:pointer;white-space:nowrap;';
    badge.addEventListener('pointerdown', e=>e.stopPropagation()); badge.addEventListener('click', e=>{e.stopPropagation();openSettings();}); overlay.appendChild(badge);document.body.appendChild(overlay);
  }
  function updateOverlay(p) {
    if (!overlay) return;
    const r=p.canvas.getBoundingClientRect(); if (!r.width || !r.height) {overlay.style.display='none';return;}
    Object.assign(overlay.style,{display:'block',left:r.left+'px',top:r.top+'px',width:r.width+'px',height:r.height+'px'});
    safeFrame.style.display=cfg.safe?'block':'none'; safeFrame.style.inset=Math.max(0,Math.min(20,Number(cfg.margin)||0))+'%';
    const labels={native:'16:9',iphone:'iPhone 19.5:9',android:'Android 20:9',ipad:'iPad 4:3',tablet:'Tablet 16:10',custom:cfg.width+'×'+cfg.height};
    badge.textContent=(labels[cfg.device]||'16:9')+'  ⚙';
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
  function openSettings() {
    if (!first()) Blockbench.showQuickMessage('Сначала: Animate → Item 1st Person',3000);
    if (dialog) {dialog.show();return;}
    dialog=new Dialog(ID+'_settings',{
      title:'ZRAZEFINE — Mobile Preview',width:440,
      form:{
        device:{label:'Экран',type:'select',value:cfg.device,options:{native:'16:9 — стандарт',iphone:'19.5:9 — iPhone',android:'20:9 — Android',ipad:'4:3 — iPad',tablet:'16:10 — планшет',custom:'Своё разрешение'}},
        width:{label:'Ширина (px)',type:'number',value:cfg.width,min:100,max:10000,condition:r=>r.device==='custom'},
        height:{label:'Высота (px)',type:'number',value:cfg.height,min:100,max:10000,condition:r=>r.device==='custom'},
        customFov:{label:'Свой вертикальный FOV',type:'checkbox',value:cfg.customFov},
        fov:{label:'FOV (градусы)',type:'number',min:30,max:110,value:cfg.fov,condition:r=>r.customFov},
        hideHands:{label:'Скрыть руки игрока',type:'checkbox',value:cfg.hideHands},
        safe:{label:'Показать безопасную рамку',type:'checkbox',value:cfg.safe},
        margin:{label:'Отступ рамки (%)',type:'number',min:0,max:20,value:cfg.margin,condition:r=>r.safe}
      },
      onConfirm(r){cfg={...cfg,...r};save();this.hide();dialog=null;tick();Blockbench.showQuickMessage('Mobile Preview: настройки применены');},
      onCancel(){this.hide();dialog=null;}
    });dialog.show();
  }
  function handMeshes() {
    if (!Project || Project.multi_file_ruleset!=='bedrock_attachable' || typeof Group==='undefined')return [];
    const meshes=[];
    for (const g of Group.all) {
      if (g.scope!==1 || !/^(right|left)arm$/i.test(g.name) || !g.mesh)continue;
      for(const child of g.mesh.children) if(child.type==='cube') meshes.push(child);
    }
    return meshes;
  }
  const plugin=typeof BBPlugin!=='undefined'?BBPlugin:Plugin;
  plugin.register(ID,{
    title:'ZRAZEFINE Mobile Preview',author:'ZRAZEFINE',description:'Mobile aspect ratios, FOV, safe frame and reference hand visibility for Bedrock first-person animation.',icon:'smartphone',version:'1.0.0',min_version:'5.1.0',variant:'both',
    onload(){
      read();createOverlay();
      action=new Action(ID+'_open',{name:'ZRAZEFINE Mobile Preview',icon:'smartphone',click:openSettings});MenuBar.addAction(action,'tools');
      proto=Preview.prototype;originalRender=proto.render;
      wrappedRender=function(...args){
        if(!cfg.hideHands||!first()||this!==preview()) return originalRender.apply(this,args);
        const hidden=handMeshes().filter(m=>m.visible);
        try{for(const m of hidden)m.visible=false;return originalRender.apply(this,args);}finally{for(const m of hidden)m.visible=true;}
      };proto.render=wrappedRender;
      timer=setInterval(tick,180);tick();Blockbench.showQuickMessage('Mobile Preview — Tools → ZRAZEFINE Mobile Preview',3500);
    },
    onunload(){clearInterval(timer);restore(false);if(proto&&proto.render===wrappedRender)proto.render=originalRender;if(overlay)overlay.remove();if(dialog)dialog.hide();if(action)action.delete();}
  });
})();
