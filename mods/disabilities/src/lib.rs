//! Independent, non-medical challenge mechanics. No Java bytecode or original assets.
use mod_api::{
    Flow, Hooks, HostSide, InteractionResult, ItemPart, ItemStack, MenuClickedEvent,
    MenuReplace, PlayerLoggedInEvent, Registrar, RegistrationContext, ServerChatEvent,
    ServerHost, ServerTickEvent, Text, UseItemEvent, LivingEntityUseItemFinishEvent,
};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

const INTERVAL: u32 = 12_000;
const MENU_SLOTS: usize = 54;
struct Condition { id: &'static str, en: &'static str, ru: &'static str, supported: bool, approximate: bool }
const CONDITIONS: [Condition; 30] = [
    Condition { id: "blind", en: "Blindness", ru: "Слепота", supported: true, approximate: false },
    Condition { id: "color_blind", en: "Color blindness", ru: "Дальтонизм", supported: false, approximate: false },
    Condition { id: "deaf", en: "Deafness", ru: "Глухота", supported: false, approximate: false },
    Condition { id: "diabetes", en: "Diabetes", ru: "Диабет", supported: true, approximate: true },
    Condition { id: "schizophrenia", en: "Hallucination challenge", ru: "Шизофрения (игровой эффект)", supported: true, approximate: true },
    Condition { id: "mute", en: "Mute", ru: "Немота", supported: true, approximate: false },
    Condition { id: "seizures", en: "Seizure challenge", ru: "Приступы (игровой эффект)", supported: true, approximate: true },
    Condition { id: "cancer", en: "Maximum health loss", ru: "Потеря максимального здоровья", supported: true, approximate: false },
    Condition { id: "ocd", en: "Compulsion tasks", ru: "ОКР (игровые задания)", supported: true, approximate: true },
    Condition { id: "amputated_offhand", en: "Missing offhand", ru: "Нет второй руки", supported: false, approximate: false },
    Condition { id: "amputated_leg", en: "Missing leg", ru: "Нет ноги", supported: true, approximate: true },
    Condition { id: "dyslexia", en: "Dyslexia", ru: "Дислексия", supported: false, approximate: false },
    Condition { id: "short", en: "Short", ru: "Низкий рост", supported: true, approximate: false },
    Condition { id: "dementia", en: "Memory challenge", ru: "Деменция", supported: false, approximate: false },
    Condition { id: "asthma", en: "Asthma", ru: "Астма", supported: true, approximate: true },
    Condition { id: "cerebral_palsy", en: "Movement challenge", ru: "ДЦП (игровой эффект)", supported: true, approximate: true },
    Condition { id: "narcolepsy", en: "Narcolepsy", ru: "Нарколепсия", supported: true, approximate: true },
    Condition { id: "parkinsons", en: "Tremor challenge", ru: "Тремор", supported: true, approximate: true },
    Condition { id: "pollen_allergy", en: "Pollen allergy", ru: "Аллергия на пыльцу", supported: true, approximate: true },
    Condition { id: "insomnia", en: "Insomnia", ru: "Бессонница", supported: false, approximate: false },
    Condition { id: "arthritis", en: "Arthritis", ru: "Артрит", supported: true, approximate: false },
    Condition { id: "brittle_bones", en: "Brittle bones", ru: "Хрупкие кости", supported: true, approximate: false },
    Condition { id: "adhd", en: "Random hotbar slot", ru: "СДВГ", supported: true, approximate: false },
    Condition { id: "tourettes", en: "Random tic challenge", ru: "Синдром Туретта (игровой эффект)", supported: true, approximate: true },
    Condition { id: "vertigo", en: "Vertigo", ru: "Головокружение", supported: true, approximate: true },
    Condition { id: "prosopagnosia", en: "Prosopagnosia", ru: "Прозопагнозия", supported: false, approximate: false },
    Condition { id: "scoliosis", en: "Scoliosis", ru: "Сколиоз", supported: false, approximate: false },
    Condition { id: "kleptomania", en: "Kleptomania", ru: "Клептомания", supported: false, approximate: false },
    Condition { id: "lactose_intolerance", en: "Lactose intolerance", ru: "Непереносимость лактозы", supported: true, approximate: true },
    Condition { id: "anosognosia", en: "Hidden condition list", ru: "Скрытый список ограничений", supported: true, approximate: false },
];
#[derive(Clone)]
struct State {
    name: String,
    mask: u32,
    timer: bool,
    interval: u32,
    remaining: u32,
    elapsed: u32,
    rng: u64,
    ru: bool,
    hud: bool,
    motion: bool,
    window: Option<i32>,
    applied: u32,
    cancer_loss: u32,
    sprint: u32,
    task: u32,
    task_left: u32,
}
impl State {
    fn new(name: String, uuid: u128) -> Self {
        Self { name, mask: 0, timer: true, interval: INTERVAL, remaining: INTERVAL,
            elapsed: 0, rng: ((uuid ^ (uuid >> 64)) as u64) | 1, ru: false, hud: true,
            motion: false, window: None, applied: 0, cancer_loss: 0, sprint: 0,
            task: 0, task_left: 0 }
    }
    fn has(&self, n: usize) -> bool { self.mask & (1u32 << n) != 0 }
    fn toggle(&mut self, n: usize) {
        if CONDITIONS.get(n).is_some_and(|c| c.supported) { self.mask ^= 1u32 << n; }
    }
    fn random(&mut self, n: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % u64::from(n.max(1))) as u32
    }
    fn grant(&mut self) -> Option<usize> {
        let options: Vec<_> = (0..CONDITIONS.len())
            .filter(|&n| CONDITIONS[n].supported && !self.has(n)).collect();
        if options.is_empty() { return None; }
        let n = options[self.random(options.len() as u32) as usize];
        self.mask |= 1u32 << n; Some(n)
    }
    fn title(&self, n: usize) -> &'static str {
        if self.ru { CONDITIONS[n].ru } else { CONDITIONS[n].en }
    }
}
static STATES: LazyLock<Mutex<BTreeMap<u128, State>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
fn snapshot(id: u128) -> Option<State> { STATES.lock().ok()?.get(&id).cloned() }
fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn state_for(host: &dyn ServerHost, uuid: u128) -> Option<State> {
    if let Some(s) = snapshot(uuid) { return Some(s); }
    let player = host.player(uuid)?;
    let name = player.name(host)?;
    if !valid_name(&name) { return None; }
    let mut states = STATES.lock().ok()?;
    Some(states.entry(uuid).or_insert_with(|| State::new(name, uuid)).clone())
}
fn say(host: &mut dyn ServerHost, id: u128, text: impl Into<String>) {
    if let Some(p) = host.player(id) { let _ = p.tell(host, Text::literal(text.into())); }
}
fn run(host: &mut dyn ServerHost, cmd: String) -> bool { host.commands().run_command(&cmd) }
fn effect(host: &mut dyn ServerHost, name: &str, id: &str, seconds: u32, amplifier: u32) {
    let _ = run(host, format!("effect give {name} minecraft:{id} {seconds} {amplifier} true"));
}
fn attr(host: &mut dyn ServerHost, name: &str, attr: &str, key: &str, amount: f64, op: &str, on: bool) {
    let _ = run(host, format!("attribute {name} minecraft:{attr} modifier remove disabilities:{key}"));
    if on {
        let _ = run(host, format!("attribute {name} minecraft:{attr} modifier add disabilities:{key} {amount} {op}"));
    }
}
fn modifiers(host: &mut dyn ServerHost, s: &State, old: u32) {
    let changed = s.mask ^ old;
    let n = &s.name;
    if changed & (1<<10) != 0 { attr(host,n,"movement_speed","leg",-0.65,"add_multiplied_total",s.has(10)); }
    if changed & (1<<12) != 0 {
        attr(host,n,"scale","short_scale",-0.1667,"add_value",s.has(12));
        attr(host,n,"block_interaction_range","short_block",-0.5,"add_value",s.has(12));
        attr(host,n,"entity_interaction_range","short_entity",-0.5,"add_value",s.has(12));
    }
    if changed & (1<<20) != 0 {
        attr(host,n,"attack_speed","arthritis_attack",-0.4,"add_multiplied_total",s.has(20));
        attr(host,n,"block_break_speed","arthritis_mine",-0.4,"add_multiplied_total",s.has(20));
    }
    if changed & (1<<21) != 0 {
        attr(host,n,"fall_damage_multiplier","brittle_mult",1.0,"add_multiplied_total",s.has(21));
        attr(host,n,"safe_fall_distance","brittle_safe",-1.5,"add_value",s.has(21));
    }
    if changed & (1<<7) != 0 && !s.has(7) { attr(host,n,"max_health","health_loss",0.0,"add_value",false); }
}
fn item(host: &dyn ServerHost, id: &str, label: &str) -> Option<ItemStack> {
    // All labels are controlled literals (the only substitutions are booleans and integers).
    let escaped = label.replace('\\', "\\\\").replace('"', "\\\"");
    host.item_from_snbt(&format!(r#"{{id:"minecraft:{id}",count:1,components:{{"minecraft:custom_name":{{text:"{escaped}",italic:false}}}}}}"#))
}
fn menu_items(host: &dyn ServerHost, s: &State) -> Vec<Option<ItemStack>> {
    let mut result = vec![None; MENU_SLOTS];
    for (n,c) in CONDITIONS.iter().enumerate() {
        let (icon,status) = if !c.supported { ("gray_dye", if s.ru {"Не перенесено"} else {"Not ported"}) }
            else if s.has(n) { ("lime_dye", if s.ru {"Вкл."} else {"On"}) }
            else { ("red_dye", if s.ru {"Выкл."} else {"Off"}) };
        let suffix = if c.approximate { " ~" } else { "" };
        result[n] = item(host,icon,&format!("{}: {status}{suffix}", s.title(n)));
    }
    result[36] = item(host,"clock",&format!("{}: {}",if s.ru {"Таймер"} else {"Timer"},if s.timer {"ON"} else {"OFF"}));
    result[37] = item(host,"redstone",&format!("- 1 min ({})",s.interval/1200));
    result[38] = item(host,"glowstone_dust",&format!("+ 1 min ({})",s.interval/1200));
    result[39] = item(host,"ender_pearl",if s.ru {"Случайное ограничение"} else {"Random challenge"});
    result[40] = item(host,"paper",if s.ru {"HUD"} else {"HUD"});
    result[41] = item(host,"feather",&format!("Motion FX: {}",if s.motion {"ON"} else {"OFF"}));
    result[42] = item(host,"book",if s.ru {"Language: RU"} else {"Language: EN"});
    result[44] = item(host,"barrier",if s.ru {"Убрать все ограничения"} else {"Clear all challenges"});
    result[53] = item(host,"oak_door",if s.ru {"Закрыть"} else {"Close"});
    result
}
fn open(host: &mut dyn ServerHost, uuid: u128) {
    let Some(s) = state_for(host,uuid) else { return; };
    let items = menu_items(host,&s);
    let title = Text::literal(if s.ru {"Ограничения • ZRAZEFINE"} else {"Disabilities • ZRAZEFINE"});
    if let Ok(Some(window)) = host.open_menu(uuid,6,title,items,MenuReplace::InPlace) {
        if let Ok(mut states) = STATES.lock() { if let Some(st) = states.get_mut(&uuid) { st.window=Some(window); } }
    }
}
fn refresh(host: &mut dyn ServerHost, id: u128) {
    let Some(s)=snapshot(id) else { return; };
    let Some(w)=s.window else { return; };
    let items=menu_items(host,&s);
    let _=host.menu_set_items(id,w,items);
}
fn apply_slot(host: &mut dyn ServerHost,id:u128,slot:usize) {
    let Some(before)=snapshot(id) else {return;};
    if slot==53 { host.close_menu(id); return; }
    let mut next=before.clone();
    match slot {
        0..=29 => next.toggle(slot),
        36 => next.timer=!next.timer,
        37 => {next.interval=next.interval.saturating_sub(1200).max(1200);next.remaining=next.interval;},
        38 => {next.interval=(next.interval+1200).min(72_000);next.remaining=next.interval;},
        39 => {next.grant();},
        40 => next.hud=!next.hud,
        41 => next.motion=!next.motion,
        42 => next.ru=!next.ru,
        44 => {next.mask=0;next.cancer_loss=0;next.task_left=0;next.sprint=0;},
        _ => return,
    }
    if !next.has(7) { next.cancer_loss=0; }
    if !next.has(8) { next.task_left=0; }
    if !next.has(14) { next.sprint=0; }
    next.applied=next.mask;
    if let Ok(mut states)=STATES.lock(){states.insert(id,next.clone());}
    modifiers(host,&next,before.mask);
    refresh(host,id);
}
fn status(host:&mut dyn ServerHost,id:u128,s:&State){
    if !s.hud || s.has(29) {return;}
    let time=s.remaining/20;
    let active=s.mask.count_ones();
    let line=if s.timer {
        format!("Disabilities: {active}  |  {:02}:{:02}",time/60,time%60)
    } else {format!("Disabilities: {active}  |  Timer off")};
    let text=if s.has(8) && s.task_left>0 {
        format!("{line} | Crouch: {}s",s.task_left/20)
    } else {line};
    if let Some(p)=host.player(id){let _=p.action_bar(host,Text::literal(text));}
}
fn test_pose(host:&mut dyn ServerHost,name:&str,predicate:&str)->bool {
    run(host,format!("execute if entity @a[name={name},predicate=disabilities:{predicate}]"))
}
fn tick_player(host:&mut dyn ServerHost,id:u128){
    if host.player(id).is_none(){return;}
    let Some(mut s)=snapshot(id) else {return;};
    if !valid_name(&s.name){return;}
    s.elapsed=s.elapsed.wrapping_add(20);
    if s.timer && s.remaining<=20 {
        s.remaining=s.interval;
        if let Some(n)=s.grant(){
            if !s.has(29){say(host,id,format!("+ {}",s.title(n)));}
        }
    } else if s.timer {s.remaining-=20;}
    let name=s.name.clone();
    let old=s.applied;
    s.applied=s.mask;
    let t=s.elapsed;
    // Continuous effects expire on their own when the challenge is removed.
    if s.has(0){effect(host,&name,"blindness",2,0);}
    if s.has(7) && t%1200==0 {
        s.cancer_loss=(s.cancer_loss+1).min(16);
        attr(host,&name,"max_health","health_loss",-(s.cancer_loss as f64),"add_value",true);
    }
    if s.has(4) && s.random(100)<3 {
        let _=run(host,format!("execute as {name} at @s run playsound minecraft:ambient.cave master @s ~ ~ ~ 0.25 1"));
        let _=run(host,format!("execute as {name} at @s run particle minecraft:smoke ^ ^1 ^3 0.15 0.2 0.15 0.01 8 normal @s"));
    }
    if s.has(6) && s.random(160)==0 {
        effect(host,&name,"slowness",3,2);effect(host,&name,"weakness",3,0);
    }
    if s.has(8) {
        if s.task_left==0 && s.random(90)==0 {s.task=1;s.task_left=200;}
        if s.task_left>0 {
            if test_pose(host,&name,"crouching"){s.task_left=0;}
            else {s.task_left=s.task_left.saturating_sub(20);if s.task_left==0 {effect(host,&name,"weakness",5,0);}}
        }
    }
    if s.has(14) {
        if test_pose(host,&name,"sprinting"){s.sprint=(s.sprint+20).min(200);}
        else{s.sprint=s.sprint.saturating_sub(40);}
        if s.sprint>=100 {effect(host,&name,"slowness",2,1);effect(host,&name,"weakness",2,0);}
    }
    if s.has(16) && s.random(100)==0 {effect(host,&name,"slowness",3,4);effect(host,&name,"weakness",3,0);}
    if s.has(18) && t%40==0 {
        for (x,z) in [(0,0),(1,0),(-1,0),(0,1),(0,-1)] {
            if run(host,format!("execute as {name} at @s if block ~{x} ~ ~{z} #minecraft:flowers run effect give @s minecraft:poison 3 0 true")){break;}
        }
    }
    if s.has(22) && s.random(20)==0 {
        let slot=s.random(9) as usize;
        if let Some(p)=host.player(id){let _=p.set_selected_slot(host,slot);}
    }
    if s.motion {
        let shake=(s.has(15)&&s.random(25)==0)||(s.has(17)&&s.random(3)==0)||(s.has(23)&&s.random(60)==0);
        if shake {let yaw=s.random(5) as i32-2;let _=run(host,format!("execute as {name} at @s run tp @s ~ ~ ~ ~{yaw} ~"));}
        if s.has(24)&&s.random(100)==0{effect(host,&name,"nausea",5,0);}
    }
    if s.has(23)&&s.random(100)==0 {say(host,id,"[Challenge] Random tic");}
    modifiers(host,&s,old);
    status(host,id,&s);
    if let Ok(mut states)=STATES.lock(){states.insert(id,s);}
}
#[derive(Default)]
struct Mod;
struct Controller;
#[mod_api::horizon_part]
impl ItemPart for Controller {
    fn use_item(&self,host:HostSide<'_>,event:&mut UseItemEvent<'_>)->Option<InteractionResult>{
        if let HostSide::Server(host)=host {open(host,event.player);}
        Some(InteractionResult::Consume)
    }
}
#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self,r:&mut dyn Registrar,_:&RegistrationContext) {
        let key=r.item_key("disabilities:controller");r.item_part(key,Controller);
    }
    fn player_logged_in(&self,host:&mut dyn ServerHost,event:&mut PlayerLoggedInEvent<'_>) {
        let name=event.name.to_string();
        if !valid_name(&name){return;}
        if let Ok(mut states)=STATES.lock(){states.insert(event.player,State::new(name.clone(),event.player));}
        // Clear our own stale attribute IDs left by a previous interrupted session.
        if let Some(s)=snapshot(event.player){modifiers(host,&s,u32::MAX);}
        let _=run(host,format!("execute unless items entity {name} hotbar.* disabilities:controller unless items entity {name} inventory.* disabilities:controller unless items entity {name} weapon.offhand disabilities:controller run give {name} disabilities:controller"));
    }
    fn server_tick(&self,host:&mut dyn ServerHost,event:&mut ServerTickEvent<'_>){
        if !matches!(event.phase,mod_api::ServerTickPhase::ServerTickEnd{..}){return;}
        use std::sync::atomic::{AtomicU32,Ordering};
        static TICKS:AtomicU32=AtomicU32::new(0);
        if TICKS.fetch_add(1,Ordering::Relaxed)%20!=0{return;}
        let ids:Vec<_>=STATES.lock().map(|s|s.keys().copied().collect()).unwrap_or_default();
        for id in ids{tick_player(host,id);}
    }
    fn menu_clicked(&self,host:&mut dyn ServerHost,event:&mut MenuClickedEvent<'_>){
        if event.slot<0 || event.slot>=MENU_SLOTS as i32{return;}
        let Some(s)=snapshot(event.uuid) else{return;};
        if s.window!=Some(event.window){return;}
        apply_slot(host,event.uuid,event.slot as usize);
    }
    fn server_chat(&self,host:&mut dyn ServerHost,event:&mut ServerChatEvent<'_>)->Flow{
        let text=event.raw_text.trim();
        if text==".dis" || text==".disabilities"{open(host,event.player);return Flow::Cancel;}
        if text==".dis help"{
            say(host,event.player,".dis — open menu; .dis list — list active; .dis random — random; .dis clear — clear; .dis toggle <id>.");
            return Flow::Cancel;
        }
        if text==".dis list"{
            if let Some(s)=snapshot(event.player){
                let names:Vec<_>=(0..CONDITIONS.len()).filter(|&n|s.has(n)).map(|n|s.title(n)).collect();
                say(host,event.player,if s.has(29){"Condition list hidden".to_owned()}else if names.is_empty(){"No active conditions".to_owned()}else{names.join(", ")});
            }
            return Flow::Cancel;
        }
        if text==".dis random"{apply_slot(host,event.player,39);return Flow::Cancel;}
        if text==".dis clear"{apply_slot(host,event.player,44);return Flow::Cancel;}
        if let Some(key)=text.strip_prefix(".dis toggle "){
            if let Some(n)=CONDITIONS.iter().position(|c|c.id==key){
                if CONDITIONS[n].supported{apply_slot(host,event.player,n);}
                else{say(host,event.player,"This mechanic is not ported yet.");}
            }else{say(host,event.player,"Unknown challenge id");}
            return Flow::Cancel;
        }
        if snapshot(event.player).is_some_and(|s|s.has(5)){say(host,event.player,"Chat disabled by the active challenge.");return Flow::Cancel;}
        Flow::Continue
    }
    fn living_entity_use_item_finish(&self,host:HostSide<'_>,event:&mut LivingEntityUseItemFinishEvent<'_>){
        let HostSide::Server(host)=host else{return;};
        if event.entity.is_some(){return;}
        let Some(p)=host.players().acting_player() else{return;};
        let Some(name)=p.name(host) else{return;};
        let Some(s)=STATES.lock().ok().and_then(|states|states.values().find(|s|s.name==name).cloned()) else{return;};
        let item=event.stack.item().id(host);
        if s.has(3)&&matches!(item.as_ref(),"minecraft:cookie"|"minecraft:pumpkin_pie"|"minecraft:honey_bottle"|"minecraft:sweet_berries"|"minecraft:glow_berries"|"minecraft:cake"){
            let _=run(host,format!("damage {name} 2 minecraft:generic"));
        }
        if s.has(28)&&item=="minecraft:milk_bucket"{let _=run(host,format!("damage {name} 1000 minecraft:generic"));}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn random_pool_excludes_pending_and_duplicates(){
        let mut s=State::new("Tester".into(),1);let mut n=0;
        while let Some(i)=s.grant(){assert!(CONDITIONS[i].supported);n+=1;}
        assert_eq!(n,CONDITIONS.iter().filter(|c|c.supported).count());assert!(s.grant().is_none());
    }
    #[test] fn unsupported_is_not_enabled(){
        let mut s=State::new("Tester".into(),2);s.toggle(1);assert!(!s.has(1));s.toggle(0);assert!(s.has(0));s.toggle(0);assert!(!s.has(0));
    }
}
