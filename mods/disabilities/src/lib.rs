//! Independent, non-medical challenge mechanics. No Java bytecode or original assets.
use mod_api::{
    Flow, Hooks, HostSide, InteractionResult, ItemPart, ItemStack, MenuClickedEvent,
    MenuReplace, PlayerLoggedInEvent, Registrar, RegistrationContext, ServerChatEvent,
    ServerHost, ServerTickEvent, Text, UseItemEvent, LivingEntityUseItemFinishEvent,
    AttachmentCodec, AttachmentType, Compound, Holder, Tag,
    ClientHost, ClientTickPostEvent, RenderGuiPostEvent, CameraShakeEvent,
    ClientChatReceivedEvent, PlayLevelSoundAtPositionEvent, PlayLevelSoundAtEntityEvent,
    CanPlayerSleepEvent, PlayerSwapHandsEvent, ItemTossEvent, RenderArmEvent,
    RenderPlayerPreEvent, RenderLivingPreEvent, HumanoidPart, MovementInputEvent,
    PlayerLoggedOutEvent, PlayerRespawnedEvent, LivingRef, ActiveEffect, PlayerRef, StatType,
    AttributeModifier, AttributeOperation, ModifierLifetime,
    Identifier, ModelRef, ModelInstance, ModelBakingCompletedEvent, StandaloneModelsEvent,
    RenderLevelStage, RenderLevelStageEvent, GuiLayerPostEvent, GuiRenderPostEvent,
    ScreenRenderPostEvent, ScreenMouseButtonPressedPreEvent, ItemTooltipEvent, SoundPlay, SoundSource, ModelPart, EffectCategory,

};
mod commands;
mod run;
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

const INTERVAL: u32 = 12_000;
const MENU_SLOTS: usize = 54;
// Vanilla formatting colors used by the source mod's enum, in its exact order.
const HUD_COLORS:[u32;30]=[
    0xff555555,0xffaaaaaa,0xff55ffff,0xffff55ff,0xffaa00aa,0xffffffff,
    0xffffff55,0xff00aa00,0xff5555ff,0xffffaa00,0xffff5555,0xff55ff55,
    0xff00aaaa,0xff0000aa,0xffaa0000,0xffffaa00,0xffffff55,0xff55ffff,
    0xff55ff55,0xff555555,0xffaaaaaa,0xffffffff,0xffffff55,0xffff55ff,
    0xffaa00aa,0xffffaa00,0xff00aaaa,0xffff5555,0xffffffff,0xffaaaaaa,
];
struct Condition { id: &'static str, en: &'static str, ru: &'static str, supported: bool, approximate: bool }
const CONDITIONS: [Condition; 30] = [
    Condition { id: "blind", en: "Blind", ru: "Слепота", supported: true, approximate: false },
    Condition { id: "color_blind", en: "Color Blind", ru: "Дальтонизм", supported: true, approximate: false },
    Condition { id: "deaf", en: "Deaf", ru: "Глухота", supported: true, approximate: true },
    Condition { id: "diabetes", en: "Diabetes", ru: "Диабет", supported: true, approximate: true },
    Condition { id: "schizophrenia", en: "Schizophrenia", ru: "Шизофрения (игровой эффект)", supported: true, approximate: true },
    Condition { id: "mute", en: "Mute", ru: "Немота", supported: true, approximate: false },
    Condition { id: "seizures", en: "Seizures", ru: "Приступы (игровой эффект)", supported: true, approximate: true },
    Condition { id: "cancer", en: "Cancer", ru: "Потеря максимального здоровья", supported: true, approximate: false },
    Condition { id: "ocd", en: "OCD", ru: "ОКР (игровые задания)", supported: true, approximate: true },
    Condition { id: "amputated_offhand", en: "Amputated Offhand", ru: "Нет второй руки", supported: true, approximate: true },
    Condition { id: "amputated_leg", en: "Amputated Leg", ru: "Нет ноги", supported: true, approximate: true },
    Condition { id: "dyslexia", en: "Dyslexia", ru: "Дислексия", supported: true, approximate: true },
    Condition { id: "short", en: "Short", ru: "Низкий рост", supported: true, approximate: false },
    Condition { id: "dementia", en: "Dementia", ru: "Деменция", supported: true, approximate: true },
    Condition { id: "asthma", en: "Asthma", ru: "Астма", supported: true, approximate: true },
    Condition { id: "cerebral_palsy", en: "Cerebral Palsy", ru: "ДЦП (игровой эффект)", supported: true, approximate: true },
    Condition { id: "narcolepsy", en: "Narcolepsy", ru: "Нарколепсия", supported: true, approximate: true },
    Condition { id: "parkinsons", en: "Parkinson's", ru: "Тремор", supported: true, approximate: true },
    Condition { id: "pollen_allergy", en: "Pollen Allergy", ru: "Аллергия на пыльцу", supported: true, approximate: true },
    Condition { id: "insomnia", en: "Insomnia", ru: "Бессонница", supported: true, approximate: false },
    Condition { id: "arthritis", en: "Arthritis", ru: "Артрит", supported: true, approximate: false },
    Condition { id: "brittle_bones", en: "Brittle Bones", ru: "Хрупкие кости", supported: true, approximate: false },
    Condition { id: "adhd", en: "ADHD", ru: "СДВГ", supported: true, approximate: false },
    Condition { id: "tourettes", en: "Tourette's", ru: "Синдром Туретта (игровой эффект)", supported: true, approximate: true },
    Condition { id: "vertigo", en: "Vertigo", ru: "Головокружение", supported: true, approximate: true },
    Condition { id: "prosopagnosia", en: "Prosopagnosia", ru: "Прозопагнозия", supported: true, approximate: true },
    Condition { id: "scoliosis", en: "Scoliosis", ru: "Сколиоз", supported: true, approximate: false },
    Condition { id: "kleptomania", en: "Kleptomania", ru: "Клептомания", supported: true, approximate: true },
    Condition { id: "lactose_intolerance", en: "Lactose Intolerance", ru: "Непереносимость лактозы", supported: true, approximate: true },
    Condition { id: "anosognosia", en: "Anosognosia", ru: "Скрытый список ограничений", supported: true, approximate: false },
];
#[derive(Clone)]
struct State {
    name: String,
    generation: u64,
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
    task_baseline: i32,
    task_target: u32,
    task_progress: u32,
    task_cooldown:u32,
    task_grace:u32,
    task_violated:u32,
    task_punishing:bool,
    task_penalty_ticks:u32,
    task_block:String,
    last_health:Option<f32>,
    episode_guard:u32,
    asthma_damage_ticks:u32,
    cake_baseline:Option<i32>,
    vertigo_ticks:u32,
    vertigo_dir:i32,
    was_crouching: bool,
    was_grounded: bool,
    episode: u32,
    sleep_episode: u32,
    hidden_slots: u64,
    hidden_epoch: u32,
    hidden_items: Vec<Option<String>>,
    excluded: u32,
}
impl State {
    fn new(name: String, uuid: u128) -> Self {
        Self { name, generation: 0, mask: 0, timer: true, interval: INTERVAL, remaining: INTERVAL,
            elapsed: 0, rng: ((uuid ^ (uuid >> 64)) as u64) | 1, ru: false, hud: true,
            motion: false, window: None, applied: 0, cancer_loss: 0, sprint: 0,
            task: 0, task_left: 0, task_baseline: 0, task_target: 0, task_progress: 0,
            task_cooldown:300,task_grace:0,task_violated:0,task_punishing:false,task_penalty_ticks:0,task_block:String::new(),
            last_health:None,episode_guard:0,asthma_damage_ticks:0,cake_baseline:None,vertigo_ticks:0,vertigo_dir:1,
            was_crouching: false, was_grounded: true, episode: 0, sleep_episode: 0,
            hidden_slots:0,hidden_epoch:0,hidden_items:vec![None;36],excluded: 0 }
    }
    fn has(&self, n: usize) -> bool { self.mask & (1u32 << n) != 0 }
    fn toggle(&mut self, n: usize) {
        if CONDITIONS.get(n).is_some_and(|c| c.supported) { self.mask ^= 1u32 << n; }
    }
    fn remove_random(&mut self) {
        let active: Vec<_> = (0..CONDITIONS.len()).filter(|&i| self.has(i)).collect();
        if !active.is_empty() {
            let i = self.random(active.len() as u32) as usize;
            self.mask &= !(1 << active[i]);
        }
    }
    fn random(&mut self, n: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng % u64::from(n.max(1))) as u32
    }
    fn grant(&mut self) -> Option<usize> {
        let options: Vec<_> = (0..CONDITIONS.len())
            .filter(|&n| CONDITIONS[n].supported && !self.has(n) && self.excluded & (1u32<<n)==0).collect();
        if options.is_empty() { return None; }
        let n = options[self.random(options.len() as u32) as usize];
        self.mask |= 1u32 << n; Some(n)
    }
    fn clear_inactive_state(&mut self) {
        if !self.has(7){self.cancer_loss=0;}
        if !self.has(8){self.reset_task();self.task_cooldown=300;self.task_violated=0;}
        if !self.has(14){self.sprint=0;self.asthma_damage_ticks=0;}
        if !self.has(13){self.hidden_slots=0;self.hidden_items.fill(None);}
        if !self.has(6){self.episode=0;}
        if !self.has(16){self.sleep_episode=0;}
        if !self.has(24){self.vertigo_ticks=0;}
    }
    fn reset_task(&mut self){
        self.task=0;self.task_left=0;self.task_progress=0;self.task_target=0;
        self.task_grace=0;self.task_punishing=false;self.task_penalty_ticks=0;
        self.task_baseline=0;self.task_block.clear();
    }
    fn next_task(&mut self){self.reset_task();self.task_cooldown=1200+self.random(2400);}
    // 0=none, 1=deadline, 2=grace, 3=over-count. Return the gameplay
    // consequence independently of host calls so the transitions are testable.
    fn task_tick(&mut self,progress:u32)->u8{
        if self.task==0{return 0;}
        self.task_progress=progress;
        if progress>self.task_target{
            self.next_task();self.task_violated=60;return 3;
        }
        if self.task_grace>0{
            self.task_grace-=1;
            if self.task_grace==0{self.next_task();}
            return 0;
        }
        if progress==self.task_target{
            self.task_left=0;self.task_punishing=false;self.task_grace=60;return 2;
        }
        if self.task_punishing{
            self.task_penalty_ticks+=1;
            if self.task_penalty_ticks>=20{self.task_penalty_ticks=0;return 1;}
        }else if self.task_left>0{
            self.task_left-=1;
            if self.task_left==0{self.task_punishing=true;self.task_penalty_ticks=0;}
        }
        0
    }
    fn title(&self, n: usize) -> &'static str {
        if self.ru { CONDITIONS[n].ru } else { CONDITIONS[n].en }
    }
}
// Independent client timers, tuned to the Java 0.5.0 gameplay reference.
#[derive(Clone,Copy)]
struct ClientFx {
    rng:u64, sleep:u32, move_ticks:u32, move_dir:u8, impulse:u8,
    tremor_ticks:u32, yaw:f32, pitch:f32,
}
impl ClientFx {
    fn new()->Self{Self{rng:0x8e971164b1d6a53f,sleep:0,move_ticks:0,move_dir:0,impulse:255,tremor_ticks:0,yaw:0.0,pitch:0.0}}
    fn roll(&mut self,n:u32)->u32{
        self.rng^=self.rng<<13;self.rng^=self.rng>>7;self.rng^=self.rng<<17;
        (self.rng%u64::from(n.max(1))) as u32
    }
    fn unit(&mut self)->f32{self.roll(1<<24) as f32/(1<<24) as f32}
    fn step(&mut self,mask:u32,playing:bool,frozen:bool)->Option<u8>{
        let active=|i:u32|mask&(1u32<<i)!=0;
        self.impulse=255;
        self.move_ticks=self.move_ticks.saturating_sub(1);
        self.sleep=self.sleep.saturating_sub(1);
        if !active(15){self.move_ticks=0;}
        if !active(16){self.sleep=0;}
        else if self.sleep==0&&playing&&!frozen&&self.roll(4000)==0{self.sleep=90;}
        let mut click=None;
        if active(15)&&playing&&!frozen&&self.sleep==0&&self.roll(140)==0{
            match self.roll(8) as u8{
                a@0..=1=>click=Some(a),
                a@2..=3=>self.impulse=a,
                a=>{self.move_dir=a-4;self.move_ticks=10;}
            }
        }
        if active(17){
            let strong=self.tremor_ticks>0;
            if strong{self.tremor_ticks-=1;}
            else if self.roll(600)==0{self.tremor_ticks=80+self.roll(80);}
            let (dx,dy,mx,my)=if strong{(3.5,2.6,12.0,9.0)}else{(0.7,0.55,10.0,7.0)};
            let nx=self.unit()-0.5;let ny=self.unit()-0.5;
            self.yaw=((self.yaw+nx*dx)*0.995).clamp(-mx,mx);
            self.pitch=((self.pitch+ny*dy)*0.995).clamp(-my,my);
        }else{
            self.tremor_ticks=0;self.yaw*=0.8;self.pitch*=0.8;
            if self.yaw.abs()<0.01{self.yaw=0.0;}
            if self.pitch.abs()<0.01{self.pitch=0.0;}
        }
        click
    }
    fn sleep_alpha(&self)->f32{
        (90u32.saturating_sub(self.sleep).min(self.sleep) as f32/20.0).clamp(0.0,1.0)
    }

}
// The encoded attachment survives saves/respawns and is synchronized to Horizon clients.
// Runtime-only fields (menu id, cached name, and transient application flags) are never serialized.
fn saved_number(data:&Compound,key:&str,default:i32)->i32 {
    match data.get(&key.into()) { Some(Tag::Int(n))=>*n, _=>default }
}
static SAVE:AttachmentType<State>=AttachmentType{
    namespace:"disabilities",name:"state_v2",default:||State::new(String::new(),1),
    codec:Some(AttachmentCodec{
        encode:|s| Ok([
            ("generation".into(),Tag::Long(s.generation as i64)),
            ("rng".into(),Tag::Long(s.rng as i64)),
            ("mask".into(),Tag::Int(s.mask as i32)),("excluded".into(),Tag::Int(s.excluded as i32)),
            ("timer".into(),Tag::Int(s.timer as i32)),("interval".into(),Tag::Int(s.interval as i32)),
            ("remaining".into(),Tag::Int(s.remaining as i32)),("ru".into(),Tag::Int(s.ru as i32)),
            ("hud".into(),Tag::Int(s.hud as i32)),("motion".into(),Tag::Int(s.motion as i32)),
            ("loss".into(),Tag::Int(s.cancer_loss as i32)),("sprint".into(),Tag::Int(s.sprint as i32)),
            ("task".into(),Tag::Int(s.task as i32)),("task_left".into(),Tag::Int(s.task_left as i32)),
            ("task_baseline".into(),Tag::Int(s.task_baseline)),("task_target".into(),Tag::Int(s.task_target as i32)),
            ("task_progress".into(),Tag::Int(s.task_progress as i32)),("episode".into(),Tag::Int(s.episode as i32)),
            ("task_cooldown".into(),Tag::Int(s.task_cooldown as i32)),
            ("task_grace".into(),Tag::Int(s.task_grace as i32)),
            ("task_violated".into(),Tag::Int(s.task_violated as i32)),
            ("task_punishing".into(),Tag::Int(s.task_punishing as i32)),
            ("task_penalty".into(),Tag::Int(s.task_penalty_ticks as i32)),
            ("task_block".into(),Tag::String(s.task_block.as_str().into())),
            ("vertigo_ticks".into(),Tag::Int(s.vertigo_ticks as i32)),
            ("vertigo_dir".into(),Tag::Int(s.vertigo_dir)),
            ("sleep_episode".into(),Tag::Int(s.sleep_episode as i32)),
            ("elapsed".into(),Tag::Int((s.elapsed%2_000_000_000) as i32)),
            ("hidden_slots".into(),Tag::Long(s.hidden_slots as i64)),
            ("hidden_epoch".into(),Tag::Int(s.hidden_epoch as i32))
        ].into()),
        decode:|data| {
            let mut s=State::new(String::new(),1);
            let supported=CONDITIONS.iter().enumerate().fold(0u32,|mask,(i,c)|if c.supported{mask|(1<<i)}else{mask});
            if let Some(Tag::Long(g))=data.get(&"generation".into()){s.generation=*g as u64;}
            s.mask=saved_number(data,"mask",0) as u32 & supported;
            s.excluded=saved_number(data,"excluded",0) as u32 & ((1<<30)-1);
            s.timer=saved_number(data,"timer",1)!=0;
            s.interval=saved_number(data,"interval",INTERVAL as i32).clamp(60,run::MAX_INTERVAL as i32) as u32;
            s.remaining=saved_number(data,"remaining",s.interval as i32).clamp(0,s.interval as i32) as u32;
            s.ru=saved_number(data,"ru",0)!=0;s.hud=saved_number(data,"hud",1)!=0;
            s.motion=saved_number(data,"motion",0)!=0;
            s.cancer_loss=saved_number(data,"loss",0).clamp(0,14) as u32;
            s.sprint=saved_number(data,"sprint",0).clamp(0,200) as u32;
            s.task=saved_number(data,"task",0).clamp(0,4) as u32;
            s.task_left=saved_number(data,"task_left",0).clamp(0,1200) as u32;
            s.task_baseline=saved_number(data,"task_baseline",0).max(0);
            s.task_target=saved_number(data,"task_target",0).clamp(0,32) as u32;
            s.task_progress=saved_number(data,"task_progress",0).clamp(0,32) as u32;
            s.task_cooldown=saved_number(data,"task_cooldown",300).clamp(0,3600) as u32;
            s.task_grace=saved_number(data,"task_grace",0).clamp(0,60) as u32;
            s.task_violated=saved_number(data,"task_violated",0).clamp(0,60) as u32;
            s.task_punishing=saved_number(data,"task_punishing",0)!=0;
            s.task_penalty_ticks=saved_number(data,"task_penalty",0).clamp(0,19) as u32;
            s.task_block=match data.get(&"task_block".into()){Some(Tag::String(v))=>v.to_string_lossy(),_=>String::new()};
            if s.task_block.is_empty(){s.task_block=match s.task{3=>"minecraft:stone".into(),4=>"minecraft:dirt".into(),_=>String::new()};}
            s.vertigo_ticks=saved_number(data,"vertigo_ticks",0).clamp(0,160) as u32;
            s.vertigo_dir=if saved_number(data,"vertigo_dir",1)<0{-1}else{1};
            s.episode=saved_number(data,"episode",0).clamp(0,100) as u32;
            s.sleep_episode=saved_number(data,"sleep_episode",0).clamp(0,80) as u32;
            if !s.has(6){s.episode=0;}
            if !s.has(16){s.sleep_episode=0;}
            if let Some(Tag::Long(n))=data.get(&"rng".into()){s.rng=(*n as u64).max(1);}
            s.elapsed=saved_number(data,"elapsed",0).max(0) as u32;
            s.hidden_slots=match data.get(&"hidden_slots".into()){Some(Tag::Long(n))=>*n as u64&((1u64<<36)-1),_=>0};
            s.hidden_epoch=saved_number(data,"hidden_epoch",0) as u32;
            Ok(s)
        },
    }),copy_on_death:true,sync:true,
};
fn persist(host:&mut dyn ServerHost,id:u128,s:&State){
    let _=SAVE.set(host,Holder::Player(id),s.clone());
}
static REMOTE_MASKS:LazyLock<Mutex<BTreeMap<String,u32>>>=LazyLock::new(Default::default);
static CLIENT:LazyLock<Mutex<Option<State>>>=LazyLock::new(||Mutex::new(None));
static CLIENT_TICKS:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
static HUD_TOGGLED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static HAD_TREMOR:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
const PHANTOM_SOUNDS:[&str;9]=["minecraft:block.grass.step","minecraft:block.stone.step","minecraft:block.wood.step","minecraft:block.gravel.step","minecraft:entity.zombie.ambient","minecraft:entity.skeleton.ambient","minecraft:entity.spider.ambient","minecraft:entity.enderman.ambient","minecraft:entity.creeper.primed"];
static DEAF_MUFFLE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static CLIENT_FX:LazyLock<Mutex<ClientFx>>=LazyLock::new(||Mutex::new(ClientFx::new()));
static STEVE_MODEL:Mutex<Option<ModelPart>>=Mutex::new(None);
fn client_fx()->ClientFx{CLIENT_FX.lock().map(|f|*f).unwrap_or_else(|_|ClientFx::new())}
static SHADOW_MODEL:Mutex<Option<ModelRef>>=Mutex::new(None);
static FIGURE_MODEL:Mutex<Option<ModelRef>>=Mutex::new(None);
const FIGURE_PARTS:[&str;6]=["disabilities:block/figure_head","disabilities:block/figure_body","disabilities:block/figure_right_arm","disabilities:block/figure_left_arm","disabilities:block/figure_right_leg","disabilities:block/figure_left_leg"];
static FIGURE_MODELS:Mutex<[Option<ModelRef>;6]>=Mutex::new([None;6]);
#[derive(Default)]
struct Apparition { position:Option<[f64;3]>, age:u32, rng:u64 }
static APPARITION:LazyLock<Mutex<Apparition>>=LazyLock::new(||Mutex::new(Apparition{rng:0x9e3779b97f4a7c15,..Apparition::default()}));
impl Apparition{
    fn next(&mut self,n:u64)->u64{
        self.rng^=self.rng<<13;self.rng^=self.rng>>7;self.rng^=self.rng<<17;self.rng%n
    }
    fn update(&mut self,host:&dyn ClientHost,enabled:bool){
        if !enabled{self.position=None;self.age=0;return;}
        if host.is_paused(){return;}
        let Some(camera)=host.camera()else{self.position=None;return;};
        let yaw=camera.yaw as f64*std::f64::consts::PI/180.0;
        let pitch=camera.pitch as f64*std::f64::consts::PI/180.0;
        let view=[-yaw.sin()*pitch.cos(),-pitch.sin(),yaw.cos()*pitch.cos()];
        if let Some(pos)=self.position{
            self.age+=1;
            let d=[pos[0]-camera.position[0],pos[1]+0.9-camera.position[1],pos[2]-camera.position[2]];
            let len=(d[0]*d[0]+d[1]*d[1]+d[2]*d[2]).sqrt();
            if len<0.001||self.age>160||(d[0]*view[0]+d[1]*view[1]+d[2]*view[2])/len>0.55{self.position=None;}
            return;
        }
        if self.next(180)!=0{return;}
        let side=if self.next(2)==0{-1.0}else{1.0};
        let angle=yaw+side*(70.0+self.next(90) as f64).to_radians();
        let range=5.0+self.next(6) as f64;
        let x=camera.position[0]-angle.sin()*range;
        let z=camera.position[2]+angle.cos()*range;
        let start=(camera.position[1]-1.62).floor() as i32;
        // Only use a position that has a floor in the current client world.
        for dy in ( -8..=4).rev(){
            let y=start+dy;
            let floor=host.block_collision([x.floor() as i32,y-1,z.floor() as i32]);
            let feet=host.block_collision([x.floor() as i32,y,z.floor() as i32]);
            let head=host.block_collision([x.floor() as i32,y+1,z.floor() as i32]);
            if !floor.is_empty()&&feet.is_empty()&&head.is_empty(){
                self.position=Some([x-0.5,y as f64,z-0.5]);self.age=0;break;
            }
        }
    }
}

fn random_word(host:&dyn ClientHost,fx:&mut ClientFx)->Option<String>{
    // Resolve only the chosen registry key. Item names also cover block items.
    let level=host.local_player()?.level(host)?;
    macro_rules! pick_key { ($keys:expr)=>{{
        let keys=$keys; keys.get(fx.roll(keys.len() as u32) as usize)?.id(host)
    }}}
    let group=fx.roll(6);
    let (kind,id)=match group{
        0=>("block",pick_key!(host.block_keys())),
        1=>("entity",pick_key!(host.entity_type_keys())),
        2|3=>{
            let (registry,kind)=if group==3{("minecraft:worldgen/biome","biome")}else{("minecraft:mob_effect","effect")};
            let ids=level.datapack_entries(host,registry).unwrap_or_default();
            if let Some(id)=ids.get(fx.roll(ids.len() as u32) as usize){(kind,id.clone())}else{("item",pick_key!(host.item_keys()))}
        }
        4=>("enchantment",pick_key!(host.enchantment_keys())),
        _=>("item",pick_key!(host.item_keys())),
    };
    let (ns,path)=id.split_once(':')?;
    let key=format!("{kind}.{ns}.{}",path.replace('/',"."));
    let word=host.translate(&key).filter(|s|s!=&key)
        .unwrap_or_else(||path.replace(['_','/']," "));
    let mut chars=word.trim().chars();
    let first=chars.next()?;
    // The host treats a leading slash as a command; registry names are chat only.
    if first=='/' {return None;}
    Some(first.to_uppercase().collect::<String>()+chars.as_str())
}
fn client()->Option<State>{CLIENT.lock().ok()?.clone()}
fn client_has(n:usize)->bool{client().is_some_and(|s|s.has(n))}
static STATES: LazyLock<Mutex<BTreeMap<u128, State>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
fn snapshot(id: u128) -> Option<State> { STATES.lock().ok()?.get(&id).cloned() }
fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn state_for(host: &mut dyn ServerHost, uuid: u128) -> Option<State> {
    if let Some(s) = snapshot(uuid) { return Some(s); }
    let player = host.player(uuid)?;
    let name = player.name(host)?;
    if !valid_name(&name) { return None; }
    let mut loaded=SAVE.get_existing(host,Holder::Player(uuid)).ok().flatten().unwrap_or_else(||State::new(name.clone(),uuid));
    loaded.name=name;
    let clock = *run::CLOCK.lock().unwrap().get_or_insert_with(||run::Clock::from_player(&loaded));
    clock.copy_to(&mut loaded);
    if loaded.rng==1 {loaded.rng=((uuid^(uuid>>64)) as u64)|1;}
    // Hidden slot identities are session-local. Do not retain obsolete masks on reconnect.
    loaded.hidden_slots=0;loaded.hidden_epoch=loaded.hidden_epoch.wrapping_add(1);
    loaded.applied=0;loaded.window=None;
    let mut states=STATES.lock().ok()?;
    Some(states.entry(uuid).or_insert(loaded).clone())
}
fn say(host: &mut dyn ServerHost, id: u128, text: impl Into<String>) {
    if let Some(p) = host.player(id) { let _ = p.tell(host, Text::literal(text.into())); }
}
fn run(host: &mut dyn ServerHost, cmd: String) -> bool { host.commands().run_command(&cmd) }
fn effect(host: &mut dyn ServerHost, name: &str, id: &str, seconds: u32, amplifier: u32) {
    let Some(p)=host.players().player_by_name(name) else{return;};
    let Some(key)=host.effect_key(&format!("minecraft:{id}")) else{return;};
    // Keep visual effect hidden where the original uses a hidden status.
    let shown=id!="blindness";
    let active=ActiveEffect::new(key,(seconds*20) as i32,amplifier as i32,false,shown,shown);
    let _=LivingRef::new(p.entity()).add_effect(host,&active);
}
fn attr(host: &mut dyn ServerHost, name: &str, attr: &str, key: &str, amount: f64, op: &str, on: bool) {
    let Some(p)=host.players().player_by_name(name)else{return;};
    let living=LivingRef::new(p.entity());
    let Ok(id)=mod_api::Identifier::from_parts("disabilities",key) else{return;};
    let attribute=format!("minecraft:{attr}");
    if on {
        let op=match op{"add_multiplied_total"=>AttributeOperation::AddMultipliedTotal,"add_multiplied_base"=>AttributeOperation::AddMultipliedBase,_=>AttributeOperation::AddValue};
        let _=living.replace_attribute_modifier(host,&attribute,AttributeModifier::new(id,amount,op),ModifierLifetime::Transient);
    }else{
        let _=living.remove_attribute_modifier(host,&attribute,&id);
    }
}
fn grayscale(host:&mut dyn ServerHost,s:&State){
    // Use the existing vanilla 26.3 server post-effect route. Never clear another pack's effects.
    let action=if s.has(1){"add"}else{"remove"};
    let _=run(host,format!("posteffect {action} {} disabilities:grayscale",s.name));
}
fn modifiers(host: &mut dyn ServerHost, s: &State, old: u32) {
    let changed = s.mask ^ old;
    let n = &s.name;
    // Original uses zero movement-speed multiplier; the modifier is transient.

    if changed & (1<<10) != 0 { attr(host,n,"movement_speed","leg",-1.0,"add_multiplied_total",s.has(10)); }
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
    if changed & (1<<7) != 0 { attr(host,n,"max_health","health_loss",-(s.cancer_loss as f64),"add_value",s.has(7)&&s.cancer_loss>0); }
}
fn item(host: &dyn ServerHost, id: &str, label: &str) -> Option<ItemStack> {
    // All labels are controlled literals (the only substitutions are booleans and integers).
    let escaped = label.replace('\\', "\\\\").replace('"', "\\\"");
    host.item_from_snbt(&format!(r#"{{id:"minecraft:{id}",count:1,components:{{"minecraft:custom_name":{{text:"{escaped}",italic:false}}}}}}"#))
}
fn menu_items(host: &dyn ServerHost, s: &State) -> Vec<Option<ItemStack>> {
    let mut result = vec![None; MENU_SLOTS];
    for (n,c) in CONDITIONS.iter().enumerate() {
        let hidden=s.has(29)&&n!=29;
        let (icon,status) = if hidden {("gray_dye",if s.ru {"Скрыто"} else {"Hidden"})} else if !c.supported { ("gray_dye", if s.ru {"Не перенесено"} else {"Not ported"}) }
            else if s.excluded & (1<<n)!=0 { ("yellow_dye", if s.ru {"Исключено"} else {"Excluded"}) }
            else if s.has(n) { ("lime_dye", if s.ru {"Вкл."} else {"On"}) }
            else { ("red_dye", if s.ru {"Выкл."} else {"Off"}) };
        if hidden { result[n] = item(host,icon,status); continue; }
        let suffix = if c.approximate { " ~" } else { "" };
        result[n] = item(host,icon,&format!("{}: {status}{suffix}", s.title(n)));
    }
    result[36] = item(host,"clock",&format!("{}: {} • {}:{:02}",if s.ru {"Таймер"} else {"Timer"},if s.timer {"ON"} else {"OFF"},s.remaining/1200,(s.remaining/20)%60));
    result[37] = item(host,"redstone",&format!("- 1 min ({})",s.interval/1200));
    result[38] = item(host,"glowstone_dust",&format!("+ 1 min ({})",s.interval/1200));
    result[39] = item(host,"ender_pearl",if s.ru {"Случайное ограничение"} else {"Random challenge"});
    result[40] = item(host,"paper",if s.ru {"HUD"} else {"HUD"});
    result[41] = item(host,"feather",&format!("Motion FX: {}",if s.motion {"ON"} else {"OFF"}));
    result[42] = item(host,"book",if s.ru {"Language: RU"} else {"Language: EN"});
    result[43] = item(host,"gold_ingot",if s.ru {"Исключения: правый клик по ограничению"} else {"Random pool: right click a condition"});
    result[45] = item(host,"milk_bucket",if s.ru {"Удалить случайное"} else {"Remove random"});
    result[46] = item(host,"emerald",if s.ru {"Включить все доступные"} else {"Enable available"});
    result[47] = item(host,"compass",if s.ru {"Сбросить исключения"} else {"Clear exclusions"});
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
    if slot==53 {
        if let Ok(mut states)=STATES.lock(){if let Some(st)=states.get_mut(&id){st.window=None;}}
        host.close_menu(id); return;
    }
    let mut next=before.clone();
    match slot {
        0..=29 => next.toggle(slot),
        36..=38 => {
            if host.player(id).and_then(|p|p.permission_level(host)).unwrap_or(0) < 2 { return; }
            let mut clock = run::Clock::from_player(&next);
            match slot {
                36 => clock.enabled = !clock.enabled,
                37 => {clock.interval = clock.interval.saturating_sub(1200).max(60);clock.remaining = clock.interval;},
                _ => {clock.interval = (clock.interval+1200).min(run::MAX_INTERVAL);clock.remaining = clock.interval;},
            }
            update_clock(host,clock);
            return;
        },
        39 => {next.grant();},
        40 => next.hud=!next.hud,
        41 => next.motion=!next.motion,
        42 => next.ru=!next.ru,
        44 => {next.mask=0;next.cancer_loss=0;next.task_left=0;next.sprint=0;next.episode=0;},
        45 => next.remove_random(),
        46 => {for (n,c) in CONDITIONS.iter().enumerate(){if c.supported&&next.excluded&(1<<n)==0{next.mask|=1<<n;}}},
        47 => next.excluded=0,
        _ => return,
    }
    commit_change(host,id,next,before.mask);
}
fn update_clock(host: &mut dyn ServerHost, clock:run::Clock) {
    *run::CLOCK.lock().unwrap()=Some(clock);
    run::save(host,clock);
    for p in host.players().server_players(){
        if let Some(mut s)=state_for(host,p.uuid()){
            let old=s.mask;
            clock.copy_to(&mut s);
            commit_change(host,p.uuid(),s,old);
        }
    }
}
fn commit_change(host:&mut dyn ServerHost,id:u128, mut next: State, old:u32) {
    next.clear_inactive_state();
    // Save first, and let the next tick retry transient attributes if the host refused them.
    next.applied=next.mask;
    if let Ok(mut states)=STATES.lock(){states.insert(id,next.clone());}
    persist(host,id,&next);
    modifiers(host,&next,old);
    if (old ^ next.mask) & (1<<1) != 0{grayscale(host,&next);}
    if old & (1<<14) != 0 && !next.has(14){
        if let Some(p)=host.player(id){
            let e=p.entity();
            if e.is_in_water(host)!=Some(true){let max=e.max_air_supply(host).unwrap_or(300);let _=e.set_air_supply(host,max);}
        }
    }
    refresh(host,id);
}
fn task_segments(s:&State)->[(String,u32);4]{
    let label=match (s.ru,s.task){
        (true,1)=>"Присядь",(true,2)=>"Прыгни",(true,3)=>"Добудь камень",(true,4)=>"Поставь землю",
        (false,1)=>"Crouch",(false,2)=>"Jump",(false,3)=>"Mine stone",(false,4)=>"Place dirt",_=>"—",
    };
    let block=s.task_block.strip_prefix("minecraft:").unwrap_or(&s.task_block).replace('_'," ");
    let label=if s.task>=3&&!block.is_empty(){format!("{} {}",if s.task==3{if s.ru{"Добудь"}else{"Mine"}}else{if s.ru{"Поставь"}else{"Place"}},block)}else{label.to_owned()};
    let count=if s.ru{format!("{label} {} раз",s.task_target)}else{format!("{label} {} times",s.task_target)};
    let seconds=s.task_left.div_ceil(20);
    let deadline=if s.task_punishing{if s.ru{"Время вышло".into()}else{"Time expired".into()}}else if s.ru{format!("урон через {seconds}с")}else{format!("damage in {seconds}s")};
    [
        (if s.ru{"ОКР: ".into()}else{"OCD: ".into()},0xff5555ff),
        (count,0xffffffff),
        (format!(" - {}/{} - ",s.task_progress,s.task_target),0xffaaaaaa),
        (deadline,0xffff5555),
    ]
}
fn task_stat(host:&dyn ServerHost,p:PlayerRef,s:&State)->i32{
    match s.task{
        2=>p.stat(host,StatType::Custom,"minecraft:jump").unwrap_or(0),
        3=>p.stat(host,StatType::Mined,&s.task_block).unwrap_or(0),
        4=>p.stat(host,StatType::Used,&s.task_block).unwrap_or(0),_=>0
    }
}
fn mine_candidate(id:&str)->bool{
    matches!(id.strip_prefix("minecraft:"),Some("netherrack"|"dirt"|"grass_block"|"coarse_dirt"|
        "rooted_dirt"|"sand"|"red_sand"|"gravel"|"soul_sand"|"soul_soil"|"mud"|"clay"|"moss_block"|"snow_block"))
}
fn assign_task(host:&dyn ServerHost,p:PlayerRef,s:&mut State)->bool{
    // Select only tasks the player can perform: block placement from carried
    // block stacks and mining from common blocks in the local loaded area.
    let mut kinds=[1u32,2,3,4];
    for i in (1..4).rev(){let j=s.random((i+1) as u32) as usize;kinds.swap(i,j);}
    for kind in kinds{
        let mut block=String::new();
        let target=match kind{
            1|2=>3+s.random(4),
            4=>{
                let mut counts=BTreeMap::<String,u32>::new();
                if let Some(slots)=p.inventory_slots(host){for (slot,stack) in slots{
                    if slot>=36{continue;}
                    let id=stack.item().id(host);
                    if host.block_key(&id).is_some(){*counts.entry(id).or_default()+=stack.count() as u32;}
                }}
                let choices:Vec<_>=counts.into_iter().filter(|(_,count)|*count>=8).collect();
                if choices.is_empty(){continue;}
                let (id,have)=&choices[s.random(choices.len() as u32) as usize];block=id.clone();
                4+s.random((have-4).min(5))
            }
            3=>{
                let (Some(level),Some(pos))=(p.level(host),p.entity().block_position(host))else{continue;};
                let mut counts=BTreeMap::<String,u32>::new();
                for x in -5..=5{for y in -3..=3{for z in -5..=5{
                    let Some(key)=level.block(host,[pos[0]+x,pos[1]+y,pos[2]+z])else{continue;};
                    let id=key.id(host);
                    if !mine_candidate(&id){continue;}
                    *counts.entry(id).or_default()+=1;
                }}}
                let choices:Vec<_>=counts.into_iter().filter(|(_,count)|*count>=6).collect();
                if choices.is_empty(){continue;}
                let (id,_)=&choices[s.random(choices.len() as u32) as usize];block=id.clone();
                2+s.random(3)
            }
            _=>continue,
        };
        s.task=kind;s.task_block=block;s.task_target=target;s.task_left=200;s.task_progress=0;
        s.task_grace=0;s.task_punishing=false;s.task_penalty_ticks=0;
        s.task_baseline=task_stat(host,p,s);return true;
    }
    false
}
fn offhand(host:&mut dyn ServerHost,id:u128,s:&State){
    if !s.has(9){return;}
    let Some(p)=host.player(id) else{return;};
    let Some(slots)=p.inventory_slots(host) else{return;};
    let Some((_,stack))=slots.iter().find(|(i,_)|*i==40) else{return;};
    let stack=stack.clone();
    let empty=(0..36).find(|i|!slots.iter().any(|(slot,_)|slot==i));
    if let Some(slot)=empty{
        if p.set_inventory_slot(host,40,None).is_ok(){
            if p.set_inventory_slot(host,slot,Some(stack.clone())).is_err(){let _=p.set_inventory_slot(host,40,Some(stack));}
        }
    }else if !s.has(27) && p.set_inventory_slot(host,40,None).is_ok(){
        match p.drop_stack(host,stack.clone(),false){
            Ok(None)=>{},_=>{let _=p.set_inventory_slot(host,40,Some(stack));}
        }
    }
}
fn shuffle_inventory(host:&mut dyn ServerHost,p:PlayerRef,s:&mut State){
    let Some(slots)=p.inventory_slots(host)else{return;};
    let occupied:Vec<u32>=slots.iter().filter(|(i,v)|*i<36&&v.item().id(host)!="disabilities:controller").map(|(i,_)|*i).collect();
    if occupied.is_empty(){return;}
    let a=occupied[s.random(occupied.len() as u32) as usize];
    let sa=slots.iter().find(|(i,_)|*i==a).map(|(_,x)|x.clone());
    let Some(first)=sa.clone()else{return;};
    let different:Vec<_>=occupied.into_iter().filter(|i|*i!=a&&slots.iter().any(|(slot,v)|slot==i&&(!v.is_stackable_with(&first)||v.count()!=first.count()))).collect();
    let empty:Vec<u32>=(0..36).filter(|i|!slots.iter().any(|(j,_)|j==i)).collect();
    let pool=if !different.is_empty()&&(empty.is_empty()||s.random(2)==0){&different}else{&empty};
    if pool.is_empty(){return;}
    let b=pool[s.random(pool.len() as u32) as usize];
    let sb=slots.iter().find(|(i,_)|*i==b).map(|(_,x)|x.clone());
    if p.set_inventory_slot(host,a,sb.clone()).is_ok(){
        if p.set_inventory_slot(host,b,sa.clone()).is_err(){let _=p.set_inventory_slot(host,a,sa);}
        else{
            s.hidden_epoch=s.hidden_epoch.wrapping_add(1);
            for (slot,value) in [(a,sb),(b,sa)]{
                s.hidden_items[slot as usize]=value.as_ref().map(|v|v.item().id(host));
                if value.is_some(){s.hidden_slots|=1u64<<slot;}else{s.hidden_slots&=!(1u64<<slot);}
            }
        }
    }
}
fn prune_hidden(host:&dyn ServerHost,p:PlayerRef,s:&mut State){
    if !s.has(13){s.hidden_slots=0;return;}
    let Some(slots)=p.inventory_slots(host)else{return;};
    let selected=p.selected_slot(host).unwrap_or(0);
    for i in 0..36{
        if s.hidden_slots&(1u64<<i)==0{continue;}
        let current=slots.iter().find(|(j,_)|*j as usize==i).map(|(_,v)|v.item().id(host));
        if i==selected||current.is_none()||current!=s.hidden_items[i]{s.hidden_slots&=!(1u64<<i);s.hidden_items[i]=None;}
    }
}
static REVEALED:Mutex<(u32,u64)>=Mutex::new((0,0));
static FULL_GUI_HEIGHT:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
fn hidden_client(s:&State)->u64{
    if !s.has(13){return 0;}
    let Ok(mut r)=REVEALED.lock()else{return s.hidden_slots;};
    if r.0!=s.hidden_epoch{*r=(s.hidden_epoch,0);}
    s.hidden_slots&!r.1
}
fn reveal_client(s:&State,slot:usize){
    if slot>=36{return;}
    if let Ok(mut r)=REVEALED.lock(){
        if r.0!=s.hidden_epoch{*r=(s.hidden_epoch,0);}
        r.1|=1u64<<slot;
    }
}
// The supported vanilla screen mapping is independent of panel size or mobile GUI scale.
fn player_slot(menu:Option<&str>,total:usize,index:usize)->Option<usize>{
    if menu.is_none()||menu==Some("inventory"){
        return match index{9..=35=>Some(index),36..=44=>Some(index-36),_=>None};
    }
    // All supported container menus append the 27 storage slots then nine hotbar slots.
    let offset=total.checked_sub(36)?;
    let index=index.checked_sub(offset)?;
    match index{0..=26=>Some(index+9),27..=35=>Some(index-27),_=>None}
}
fn inventory_boxes(host:&dyn ClientHost,kind:Option<&str>)->Vec<(usize,[f32;4])>{
    let Some(p)=host.local_player()else{return vec![];};
    let Some(menu)=p.container_menu(host)else{return vec![];};
    let Some(boxes)=menu.slot_boxes(host)else{return vec![];};
    let total=boxes.len();
    boxes.into_iter().enumerate().filter_map(|(i,b)|Some((player_slot(kind,total,i)?,b?))).collect()
}
// Match the luminance of the scene post-effect for this mod's own HUD text.
fn hud_color(argb:u32,gray:bool)->u32{
    if !gray{return argb;}
    let r=(argb>>16)&255;let g=(argb>>8)&255;let b=argb&255;
    let v=(2126*r+7152*g+722*b+5000)/10000;
    (argb&0xff000000)|(v<<16)|(v<<8)|v
}
fn sugar_damage(item:&str)->u32{
    match item.strip_prefix("minecraft:").unwrap_or(item){
        "honey_bottle"|"cookie"|"pumpkin_pie"=>20,
        "apple"|"golden_apple"|"enchanted_golden_apple"|"melon_slice"|"chorus_fruit"|"beetroot"=>10,
        "carrot"|"golden_carrot"|"sweet_berries"|"glow_berries"|"bread"|"milk_bucket"|"beetroot_soup"|"rabbit_stew"=>4,
        "potato"|"baked_potato"|"poisonous_potato"|"mushroom_stew"|"suspicious_stew"|"dried_kelp"=>1,_=>0
    }
}
fn tick_player(host:&mut dyn ServerHost,id:u128,clock:run::Clock,due:bool){
    let Some(p)=host.player(id)else{return;};
    let Some(mut s)=state_for(host,id)else{return;};
    if !valid_name(&s.name){return;}
    clock.copy_to(&mut s);
    s.elapsed=s.elapsed.wrapping_add(1);
    let start_hidden=s.hidden_slots;
    let old_episode=s.episode>0;
    let granted=if due{s.grant()}else{None};
    if let Some(n)=granted{if !s.has(29){say(host,id,format!("+ {}",s.title(n)));}}
    let entity=p.entity();
    let crouching=entity.is_crouching(host).unwrap_or(false);
    let sprinting=entity.is_sprinting(host).unwrap_or(false);
    let grounded=entity.on_ground(host).unwrap_or(true);
    let protected=p.is_creative(host)==Some(true)||p.is_spectator(host)==Some(true);
    let name=s.name.clone();
    let old=s.applied;
    s.applied=s.mask;
    let t=s.elapsed;
    // Continuous effects expire on their own when the challenge is removed.
    if s.has(0){effect(host,&name,"blindness",2,0);}
    if s.has(7) && s.random(2700)==0 {
        s.cancer_loss=(s.cancer_loss+1).min(14);
        attr(host,&name,"max_health","health_loss",-(s.cancer_loss as f64),"add_value",true);
    }
    // The apparition is client-only world geometry, not an actual mob or smoke particles.
    let living=LivingRef::new(entity);
    let hp=living.health(host).unwrap_or(20.0);
    let damage=s.last_health.map_or(0.0,|previous|(previous-hp).max(0.0));
    s.last_health=Some(hp);
    s.clear_inactive_state();
    s.episode_guard=s.episode_guard.saturating_sub(1);
    // Compare the trigger set against the original: damage, hunger or a harmful game effect.
    if hp<=0.0{s.episode=0;s.episode_guard=100;}
    else if s.has(6)&&s.episode_guard==0{
        if s.episode>0{
            if s.episode%12==0 {let _=entity.hurt(host,"disabilities:seizure",2.0,None,None);}
            s.episode-=1;
        }else{
            let hungry=p.food(host).is_some_and(|f|f.level<10);
            let harmful=living.effects(host).is_some_and(|effects|effects.iter().any(|e|e.show_icon && e.id.category(host)==Some(EffectCategory::Harmful)));
            if (damage>4.0&&s.random(2)==0)||((hungry||harmful)&&s.random(200)==0){s.episode=80;}
        }
    }
    s.sleep_episode=0;
    if s.has(8){
        s.task_violated=s.task_violated.saturating_sub(1);
        if hp<=0.0{if s.task!=0{s.reset_task();s.task_cooldown=600;}}
        else if s.task==0{
            if s.task_cooldown>0{s.task_cooldown-=1;}
            else if !assign_task(host,p,&mut s){s.task_cooldown=200;}
        }else{
            let progress=if s.task==1{s.task_progress+u32::from(crouching&&!s.was_crouching)}
                else{task_stat(host,p,&s).saturating_sub(s.task_baseline).max(0) as u32};
            let result=s.task_tick(progress);
            if result==1||result==3{
                let (kind,amount)=if result==3{("disabilities:ocd_overdid",10.0)}else{("disabilities:ocd",2.0)};
                let _=entity.hurt(host,kind,amount,None,None);
            }
        }
    }
    s.was_crouching=crouching;
    if s.has(14)&&!protected {
        let max_air=entity.max_air_supply(host).unwrap_or(300).max(1);
        if entity.eye_fluid(host).flatten().is_some_and(|f|f=="minecraft:water"){
            let air=entity.air_supply(host).unwrap_or(max_air).clamp(0,max_air);
            s.sprint=((max_air-air) as u32*200/max_air as u32).min(200);s.asthma_damage_ticks=0;
        }else{
            // The original drains a full air meter in ten seconds and recovers at the same rate.
            if sprinting{s.sprint=(s.sprint+1).min(200);}
            else{s.sprint=s.sprint.saturating_sub(1);}
            let air=(max_air as f64*(1.0-s.sprint as f64/200.0)).round() as i32;
            let _=entity.set_air_supply(host,air);
            if s.sprint>=200{s.asthma_damage_ticks+=1;if s.asthma_damage_ticks>=20{s.asthma_damage_ticks=0;let _=entity.hurt(host,"disabilities:asthma",2.0,None,None);}}
            else{s.asthma_damage_ticks=0;}
        }
    }
    if s.has(9)&&t%2==0{offhand(host,id,&s);}
    if s.has(13){
        if s.random(1200)==0{shuffle_inventory(host,p,&mut s);}
        if s.hidden_slots!=0{prune_hidden(host,p,&mut s);}
    }else{s.hidden_slots=0;}
    s.was_grounded=grounded;
    if s.has(18) && t%10==0 {
        // Read loaded blocks directly instead of recursively executing dozens of commands.
        if let (Some(level),Some(pos))=(p.level(host),entity.block_position(host)){
            let mut found=false;
            'pollen: for x in -2..=2{for y in -2..=2{for z in -2..=2{
                if let Some(block)=level.block(host,[pos[0]+x,pos[1]+y,pos[2]+z]){
                    if host.block_in_tag(block,"minecraft:flowers")==Some(true){found=true;break 'pollen;}
                }
            }}}
            if !found{if let Some(bounds)=entity.bounding_box(host){
                let min=bounds[0].map(|v|v-2.0);let max=bounds[1].map(|v|v+2.0);
                found=level.entities_in(host,min,max).is_some_and(|es|es.iter().any(|e|e.kind(host).is_some_and(|k|k.id(host)=="minecraft:bee") && e.nbt(host).is_some_and(|data|matches!(data.get(&"HasNectar".into()),Some(Tag::Byte(1)|Tag::Int(1))))));
            }}
            if found{effect(host,&name,"poison",5,0);}
        }
    }
    if s.has(24)&&s.motion{
        if s.vertigo_ticks>0{s.vertigo_ticks-=1;effect(host,&name,"nausea",5,0);}
        else if s.random(1500)==0{s.vertigo_ticks=160;s.vertigo_dir=if s.random(2)==0{-1}else{1};}
    }else{s.vertigo_ticks=0;}
    if s.has(3)||s.has(28){
        let cake=p.stat(host,StatType::Custom,"minecraft:eat_cake_slice").unwrap_or(0);
        let ate_cake=s.cake_baseline.is_some_and(|before|cake>before);
        s.cake_baseline=Some(cake);
        if ate_cake{
            if s.has(3){let _=entity.hurt(host,"disabilities:diabetes",20.0,None,None);}
            if s.has(28){let _=entity.hurt(host,"disabilities:lactose",f32::MAX,None,None);}
        }
    }else{s.cake_baseline=None;}
    // Refresh persisted/visible state after the effects and retry transient modifiers periodically.
    let previous=if t%100==0{!s.mask}else{old};
    modifiers(host,&s,previous);
    if (s.mask^old)&(1<<1)!=0{grayscale(host,&s);}
    let sync=t%20==0||granted.is_some()||start_hidden!=s.hidden_slots||old_episode!= (s.episode>0);
    if sync{persist(host,id,&s);}
    let menu_open=sync&&s.window.is_some();
    if let Ok(mut states)=STATES.lock(){states.insert(id,s);}
    // Keep the menu countdown in sync, not only when a new challenge is granted.
    if menu_open{refresh(host,id);}
}
fn draw_list(host:&dyn ClientHost,draw:&mut dyn mod_api::DrawContext,s:&State,mouse:Option<[f32;2]>) {
        if host.hud_mode()!=mod_api::HudMode::AllVisible || s.hud==HUD_TOGGLED.load(std::sync::atomic::Ordering::Relaxed){return;}
        let mut hovered=None;
            let count=if s.has(29){"?".to_owned()}else{s.mask.count_ones().to_string()};
            let heading=if s.ru{"Ограничения"}else{"Disabilities"};
            draw.text(heading,[4.0,4.0],hud_color(0xffff5555,s.has(1)),true);
            draw.text(heading,[5.0,4.0],hud_color(0xffff5555,s.has(1)),true);
            let heading_w=draw.text_width(heading)+3.0;
            draw.text(&format!("({count})"),[4.0+heading_w,4.0],hud_color(0xffaaaaaa,s.has(1)),true);
            let mut y=16.0;
            if !s.has(29){
                for n in 0..30{if s.has(n){
                    let label=format!("• {}",s.title(n));
                    draw.text(&label,[4.0,y],hud_color(HUD_COLORS[n],s.has(1)),true);
                    if mouse.is_some_and(|[x,my]|my>=y-1.0&&my<y+9.0&&x>=4.0&&x<=4.0+draw.text_width(&label)){
                        hovered=Some(n);
                    }
                    y+=10.0;
                }}
            }
            if !s.has(29)&&s.mask.count_ones()==30{
                draw.text(if s.ru{"Все получены"}else{"All acquired"},[4.0,y+2.0],hud_color(0xff555555,s.has(1)),true);
            }else if !s.timer{
                draw.text(if s.ru{"Таймер выключен"}else{"Timer off"},[4.0,y+2.0],hud_color(0xff555555,s.has(1)),true);
            }else{
                let seconds=s.remaining/20;
                let prefix=if s.ru{"Следующее через "}else{"Next in "};
                draw.text(prefix,[4.0,y+2.0],hud_color(0xffaaaaaa,s.has(1)),true);
                let px=4.0+draw.text_width(prefix);
                draw.text(&format!("{}:{:02}",seconds/60,seconds%60),[px,y+2.0],hud_color(0xffffffff,s.has(1)),true);
            }

    if let (Some(n),Some(pos))=(hovered,mouse){
        let key=format!("disabilities.description.{}",CONDITIONS[n].id);
        let description=host.translate(&key).unwrap_or_default();
        let mut lines=vec![Text::literal(s.title(n))];
        let mut line=String::new();
        for word in description.split_whitespace(){
            let candidate=if line.is_empty(){word.to_owned()}else{format!("{line} {word}")};
            if draw.text_width(&candidate)>180.0&&!line.is_empty(){lines.push(Text::literal(line));line=word.to_owned();}
            else{line=candidate;}
        }
        if !line.is_empty(){lines.push(Text::literal(line));}
        let _=draw.gui_tooltip(&lines,pos);
    }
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
        r.register_key_mapping(mod_api::KeyRegistration::new("toggle_list","key.keyboard.5").label("key.disabilities.toggle_list"));
        let key=r.item_key("disabilities:controller");r.item_part(key,Controller);
    }
    fn player_logged_in(&self,host:&mut dyn ServerHost,event:&mut PlayerLoggedInEvent<'_>) {
        let name=event.name.to_string();
        if !valid_name(&name){return;}
        if let Ok(mut states)=STATES.lock(){states.remove(&event.player);}
        if let Some(mut s)=state_for(host,event.player){modifiers(host,&s,!s.mask);grayscale(host,&s);s.applied=s.mask;persist(host,event.player,&s);if let Ok(mut states)=STATES.lock(){states.insert(event.player,s);}}
        let _=run(host,format!("execute unless items entity {name} hotbar.* disabilities:controller unless items entity {name} inventory.* disabilities:controller unless items entity {name} weapon.offhand disabilities:controller run give {name} disabilities:controller"));
    }
    fn server_tick(&self,host:&mut dyn ServerHost,event:&mut ServerTickEvent<'_>){
        if !matches!(event.phase,mod_api::ServerTickPhase::ServerTickEnd{..}){return;}
        let players=host.players().server_players();
        let Some(first)=players.first() else{return};
        if run::CLOCK.lock().unwrap().is_none(){let _=state_for(host,first.uuid());}
        let (clock,due)={
            let mut guard=run::CLOCK.lock().unwrap();
            let clock=guard.get_or_insert_with(Default::default);
            let due=clock.tick(true);
            (*clock,due)
        };
        if due||clock.enabled&&clock.remaining%400==0{run::save(host,clock);}
        for p in players{tick_player(host,p.uuid(),clock,due);}
    }
    fn server_started(&self,host:&mut dyn ServerHost,_:&mut mod_api::ServerStartedEvent){
        STATES.lock().unwrap().clear();
        run::load(host);
    }
    fn server_stopping(&self,host:&mut dyn ServerHost,_:&mut mod_api::ServerStoppingEvent){
        let clock=*run::CLOCK.lock().unwrap();
        if let Some(clock)=clock{run::save(host,clock);}
        let players=STATES.lock().unwrap().clone();
        for (id,s) in players{persist(host,id,&s);}
    }
    fn register_commands(&self,_:&mut dyn ServerHost,event:&mut mod_api::RegisterCommandsEvent<'_>){
        commands::register(event);
    }
    fn run_mod_command(&self,host:&mut dyn ServerHost,event:&mut mod_api::RunModCommandEvent<'_>)->Flow{
        commands::execute(host,event)
    }
    fn menu_clicked(&self,host:&mut dyn ServerHost,event:&mut MenuClickedEvent){
        if event.slot<0 || event.slot>=MENU_SLOTS as i32{return;}
        let Some(s)=snapshot(event.uuid) else{return;};
        if s.window!=Some(event.window){return;}
        if event.slot<30 && event.button==1{
            let mut next=s.clone();next.excluded^=1u32<<(event.slot as u32);
            if let Ok(mut states)=STATES.lock(){states.insert(event.uuid,next.clone());}
            persist(host,event.uuid,&next);refresh(host,event.uuid);
        }else{apply_slot(host,event.uuid,event.slot as usize);}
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
        let Some(s)=snapshot(p.uuid()) else{return;};
        let item=event.stack.item().id(host);
        if s.has(3){let amount=sugar_damage(item.as_ref());if amount>0{let _=p.entity().hurt(host,"disabilities:diabetes",amount as f32,None,None);}}
        if s.has(28)&&item=="minecraft:milk_bucket"{let _=p.entity().hurt(host,"disabilities:lactose",f32::MAX,None,None);}
    }
    fn player_logged_out(&self,host:&mut dyn ServerHost,event:&mut PlayerLoggedOutEvent<'_>){
        let saved=STATES.lock().ok().and_then(|mut states|states.remove(&event.player));
        if let Some(s)=saved{persist(host,event.player,&s);}
    }
    fn player_respawned(&self,host:&mut dyn ServerHost,event:&mut PlayerRespawnedEvent<'_>){
        if let Some(mut s)=state_for(host,event.player){modifiers(host,&s,!s.mask);grayscale(host,&s);s.applied=s.mask;s.episode=0;s.sleep_episode=0;s.episode_guard=100;s.last_health=None;s.cake_baseline=None;persist(host,event.player,&s);if let Ok(mut states)=STATES.lock(){states.insert(event.player,s);}}
    }
    fn can_player_sleep(&self,_host:&mut dyn ServerHost,event:&mut CanPlayerSleepEvent<'_>){
        if snapshot(event.player).is_some_and(|s|s.has(19)){*event.problem=Some("other_problem".into());}
    }
    fn player_swap_hands(&self,_host:&mut dyn ServerHost,event:&mut PlayerSwapHandsEvent<'_>)->Flow{
        if snapshot(event.player).is_some_and(|s|s.has(9)){Flow::Cancel}else{Flow::Continue}
    }
    fn item_toss(&self,host:&mut dyn ServerHost,event:&mut ItemTossEvent)->Flow{
        if !snapshot(event.player).is_some_and(|s|s.has(27)){return Flow::Continue;}
        let Some(p)=host.player(event.player)else{return Flow::Continue;};
        let Some(stack)=event.item.stack(host)else{return Flow::Continue;};
        let Some(slots)=p.inventory_slots(host)else{return Flow::Continue;};
        // Cancel only AFTER successfully restoring the stack. If the inventory is full,
        // leave the item entity alone; the challenge must never delete an item.
        for (slot,old) in &slots{
            if *slot>=36 || !old.is_stackable_with(&stack){continue;}
            let mut merged=old.clone();
            let cap=host.max_stack_size(old.item()).unwrap_or(64);
            if old.count().saturating_add(stack.count())<=cap&&merged.grow(stack.count()).is_ok()&&p.set_inventory_slot(host,*slot,Some(merged)).is_ok(){return Flow::Cancel;}
        }
        if let Some(slot)=(0..36).find(|i|!slots.iter().any(|(j,_)|i==j)){
            if p.set_inventory_slot(host,slot,Some(stack)).is_ok(){return Flow::Cancel;}
        }
        Flow::Continue
    }
    fn client_tick_post(&self,host:&mut dyn ClientHost,_:&mut ClientTickPostEvent){
        let tick=CLIENT_TICKS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
        if tick%20==0{
            let mut masks=BTreeMap::new();
            if let Some(list)=host.client_session().client_tab_list(){for entry in list.entries{
                if let Ok(Some(state))=SAVE.get_existing(host,Holder::Player(entry.uuid)){masks.insert(entry.name,state.mask);}
            }}
            *REMOTE_MASKS.lock().unwrap()=masks;
        }
        let state=if let Some(p)=host.local_player(){
            // The integrated server and client share the mod instance. Prefer the
            // latest authoritative state over a stale client attachment copy.
            let shared=snapshot(p.uuid());
            let synced=SAVE.get_existing(host,Holder::Player(p.uuid())).ok().flatten();
            match (shared,synced){
                (Some(a),Some(b))=>Some(if a.elapsed>=b.elapsed{a}else{b}),
                (Some(a),None)=>Some(a),(None,b)=>b,
            }
        }else{None};
        if state.is_none(){HUD_TOGGLED.store(false,std::sync::atomic::Ordering::Relaxed);}
        while host.consume_click("disabilities","toggle_list"){HUD_TOGGLED.fetch_xor(true,std::sync::atomic::Ordering::Relaxed);}
        if let Some(s)=state.as_ref(){
            if let Some(slot)=host.local_player().and_then(|p|p.selected_slot(host)){reveal_client(s,slot);}
        }else if let Ok(mut r)=REVEALED.lock(){*r=(0,0);}
        // Refresh the mixer-wide mute: this also covers UI, already-playing sounds and music.
        let deaf=state.as_ref().is_some_and(|s|s.has(2));
        let was_deaf=DEAF_MUFFLE.swap(deaf,std::sync::atomic::Ordering::Relaxed);
        if deaf{let _=host.muffle_sounds(1.0,0.0,40,&PHANTOM_SOUNDS);}
        else if was_deaf{let _=host.muffle_sounds(0.0,0.0,0,&[]);}
        let mut rotation=[0.0;2];
        let mut word=None;
        let mut action=None;
        let mut hotbar=None;
        let mut phantom_sound=None;
        if let Ok(mut fx)=CLIENT_FX.lock(){
            if let Some(s)=state.as_ref(){
                if !host.is_paused(){
                    if s.has(23){
                        if s.motion && fx.roll(350)==0{
                            let angle=fx.unit()*std::f32::consts::TAU;
                            rotation=[angle.cos()*15.0,angle.sin()*15.0];
                        }
                        if !s.has(5)&&host.playing()&&fx.roll(800)==0 {word=random_word(host,&mut fx);}
                    }
                    if s.motion&&s.vertigo_ticks>0{rotation[0]+=0.25*s.vertigo_dir as f32;}
                    action=fx.step(s.mask,host.playing(),s.episode>0);
                    if s.has(22)&&host.playing()&&fx.roll(300)==0{hotbar=Some(fx.roll(9));}
                    if s.has(4)&&fx.roll(120)==0{
                        let angle=fx.unit() as f64*std::f64::consts::TAU;
                        let radius=3.0+6.0*fx.unit() as f64;
                        let dy=2.0*fx.unit() as f64-0.5;
                        let group=fx.roll(10);
                        let index=if group<4{fx.roll(4) as usize}else if group<8{4+fx.roll(4) as usize}else{8};
                        if let Some(pos)=host.local_player().and_then(|p|p.entity().position(host)){
                            phantom_sound=Some(SoundPlay::at(PHANTOM_SOUNDS[index],SoundSource::Voice,[pos[0]+radius*angle.cos(),pos[1]+dy,pos[2]+radius*angle.sin()]).with_volume(0.9).with_pitch(0.9+0.2*fx.unit()));
                        }
                    }
                }
            }else{*fx=ClientFx::new();}
        }
        let fx=client_fx();
        if fx.yaw!=0.0 || fx.pitch!=0.0 || HAD_TREMOR.swap(false,std::sync::atomic::Ordering::Relaxed) {
            let _=host.set_crosshair_offset(fx.yaw,fx.pitch);
            HAD_TREMOR.store(fx.yaw!=0.0 || fx.pitch!=0.0,std::sync::atomic::Ordering::Relaxed);
        }
        if let Some(word)=word{let _=host.send_chat(&word);}
        if rotation!=[0.0;2]{
            if let Some([yaw,pitch])=host.local_player().and_then(|p|p.entity().rotation(host)){
                let _=host.set_local_rotation(yaw+rotation[0],(pitch+rotation[1]).clamp(-90.0,90.0));
            }
        }
        if let Some(sound)=phantom_sound{let _=host.play_local_sound(&sound,0);}
        if let Some(a)=action{let _=host.click_mapping(if a==0{"key.attack"}else{"key.use"});}
        if let Some(slot)=hotbar{let _=host.select_hotbar_slot(slot as u8);}
        let apparition=state.as_ref().is_some_and(|s|s.has(4));
        if let Ok(mut a)=APPARITION.lock(){a.update(host,apparition);}
        if let Ok(mut value)=CLIENT.lock(){*value=state;}
    }
    fn play_level_sound_at_position(&self,host:HostSide<'_>,_:&mut PlayLevelSoundAtPositionEvent<'_>)->Flow{
        if matches!(host,HostSide::Client(_))&&client_has(2){Flow::Cancel}else{Flow::Continue}
    }
    fn play_level_sound_at_entity(&self,host:HostSide<'_>,_:&mut PlayLevelSoundAtEntityEvent<'_>)->Flow{
        if matches!(host,HostSide::Client(_))&&client_has(2){Flow::Cancel}else{Flow::Continue}
    }
    fn item_tooltip(&self,host:&dyn ClientHost,event:&mut ItemTooltipEvent<'_>){
        if client_has(11)&&event.stack.item().id(host)!="disabilities:controller"{
            for (line,_) in event.lines.iter_mut(){line.style.obfuscated=Some(true);}
        }
    }
    fn client_chat_received(&self,_host:&mut dyn ClientHost,event:&mut ClientChatReceivedEvent<'_>)->Flow{
        if !event.system && client_has(11){event.message.style.obfuscated=Some(true);}
        Flow::Continue
    }
    fn movement_input(&self,_host:&dyn ClientHost,event:&mut MovementInputEvent){
        let Some(s)=client()else{return;};

        // A missing leg is a hopping challenge rather than a total movement lock.
        let grounded_leg_lock=s.has(10)&&!event.jump&&_host.local_player().is_some_and(|p|p.entity().on_ground(_host)==Some(true));
        if grounded_leg_lock{
            event.forward=0.0;event.strafe=0.0;event.sprint=false;
            event.forward_key=false;event.backward_key=false;event.left_key=false;event.right_key=false;
        }
        let fx=client_fx();
        if s.episode>0||fx.sleep>0{
            event.forward=0.0;event.strafe=0.0;event.jump=false;event.sprint=false;
            event.forward_key=false;event.backward_key=false;event.left_key=false;event.right_key=false;
        }else if s.has(15){
            if fx.impulse==2{event.jump=true;}
            if fx.impulse==3{event.sneak=true;}
            if fx.move_ticks>0&&!grounded_leg_lock{
                match fx.move_dir{0=>event.forward_key=true,1=>event.backward_key=true,2=>event.left_key=true,_=>event.right_key=true}
            }
        }
    }
    fn camera_shake(&self,_host:&dyn ClientHost,event:&mut CameraShakeEvent<'_>){
        let Some(s)=client()else{return;};
        if s.motion&&s.has(26){event.shake.roll+=7.0;}
        if s.motion&&s.has(24)&&s.vertigo_ticks>0{event.shake.roll+=(s.vertigo_ticks as f32*0.08).sin()*35.0;}
    }
    fn compute_fov_modifier(&self,_:&dyn ClientHost,event:&mut mod_api::ComputeFovModifierEvent<'_>){
        if client_has(10){event.modifier=1.0;}
    }
    fn render_arm(&self,host:&dyn ClientHost,event:&mut RenderArmEvent<'_>)->Flow{
        if event.left!=host.gui_options().main_hand_left&&client_has(9){Flow::Cancel}else{Flow::Continue}
    }
    fn render_player_pre(&self,host:&dyn ClientHost,event:&mut RenderPlayerPreEvent<'_>)->Flow{
        let mask=if event.who.local{client().map(|s|s.mask).unwrap_or(0)}
            else{REMOTE_MASKS.lock().unwrap().get(event.who.name).copied().unwrap_or(0)};
        if mask & (1<<9)!=0{
            let left=event.who.local && host.gui_options().main_hand_left;
            event.hidden.hide(if left{HumanoidPart::RightArm}else{HumanoidPart::LeftArm});
        }
        if mask & (1<<10)!=0 {event.hidden.hide(HumanoidPart::RightLeg);}
        Flow::Continue
    }
    fn standalone_models(&self,_:&RegistrationContext,event:&mut StandaloneModelsEvent<'_>){
        event.models.push("disabilities:block/shadow".into());
        event.models.push("disabilities:block/figure".into());
        for name in FIGURE_PARTS{event.models.push(name.into());}
    }
    fn model_baking_completed(&self,host:&mut dyn ClientHost,_:&mut ModelBakingCompletedEvent){
        if let Ok(mut slot)=STEVE_MODEL.lock(){*slot=host.bake_layer("minecraft:player#main");}
        let assets=host.render_assets();
        if let Ok(mut slot)=SHADOW_MODEL.lock(){*slot=Identifier::parse("disabilities:block/shadow").ok().and_then(|id|assets.model(&id).ok());}
        if let Ok(mut slot)=FIGURE_MODEL.lock(){*slot=Identifier::parse("disabilities:block/figure").ok().and_then(|id|assets.model(&id).ok());}
        if let Ok(mut slots)=FIGURE_MODELS.lock(){*slots=FIGURE_PARTS.map(|name|Identifier::parse(name).ok().and_then(|id|assets.model(&id).ok()));}
    }
    fn render_level_stage(&self,_:&dyn ClientHost,event:&mut RenderLevelStageEvent<'_>){
        if event.stage!=RenderLevelStage::AfterLevel{return;}
        if !client_has(4){return;}
        let model=SHADOW_MODEL.lock().ok().and_then(|v|*v);
        let pos=APPARITION.lock().ok().and_then(|a|a.position);
        if let (Some(model),Some(pos))=(model,pos){
            let _=event.draw.draw_model_instances(model,&[ModelInstance::at(pos,0xff080808)]);
        }
    }
    fn render_living_pre(&self,_host:&dyn ClientHost,event:&mut RenderLivingPreEvent<'_>)->Flow{
        if !client_has(25)||event.entity.kind=="minecraft:player"{return Flow::Continue;}
        // Use the game's own wide player layer and Steve texture when available.
        // Fall back to the packaged independent model only if this renderer cannot resolve them.
        if let Some(mut steve)=STEVE_MODEL.lock().ok().and_then(|p|p.clone()){
            let swing=(event.entity.walk_position*0.6662).cos()*event.entity.walk_speed*1.4;
            if let Some(head)=steve.get_child_mut("head"){head.x_rot=event.entity.pitch.to_radians();head.y_rot=event.entity.head_yaw.to_radians();}
            for (name,angle) in [("right_arm",-swing),("left_arm",swing),("right_leg",swing),("left_leg",-swing)]{
                if let Some(part)=steve.get_child_mut(name){part.x_rot=angle;}
            }
            event.draw.push();
            event.draw.scale([1.0,-1.0,-1.0]);
            event.draw.translate([0.0,-1.501,0.0]);
            let rendered=event.draw.model_part(&steve,"entity/player/wide/steve",0xffffff);
            event.draw.pop();
            if rendered{return Flow::Cancel;}
        }
        let Some(model)=FIGURE_MODEL.lock().ok().and_then(|v|*v)else{return Flow::Continue;};
        let parts=FIGURE_MODELS.lock().ok().map(|p|*p).unwrap_or([None;6]);
        event.draw.push();
        if event.entity.baby{event.draw.scale([0.5;3]);}
        if event.entity.death_time>0{let a=(((event.entity.death_time as f32+event.entity.partial)/20.0).clamp(0.0,1.0)).sqrt()*90.0;event.draw.rotate_about([0.0,0.0,1.0],a,[0.0,0.0,0.0]);}
        event.draw.translate([-0.5,0.0,-0.5]);
        let tint=if event.entity.hurt_time>0{0xffff8888}else{0xffffffff};
        let drawn=if parts.iter().all(Option::is_some){
            // Use the source mob’s interpolated walk cycle, not an idle animation clock.
            let swing=(event.entity.walk_position*0.6662).cos()*event.entity.walk_speed*1.4*180.0/std::f32::consts::PI;
            let pivots=[[0.5,1.5,0.5],[0.5,0.75,0.5],[0.125,1.5,0.5],[0.875,1.5,0.5],[0.375,0.75,0.5],[0.625,0.75,0.5]];
            let angles=[event.entity.pitch,0.0,-swing,swing,swing,-swing];
            let mut ok=true;
            for i in 0..6{if let Some(part)=parts[i]{
                event.draw.push();
                if i==0{event.draw.rotate_about([0.0,1.0,0.0],-event.entity.head_yaw,pivots[i]);}
                event.draw.rotate_about([1.0,0.0,0.0],angles[i],pivots[i]);
                ok &= event.draw.model(part,tint).is_ok();
                event.draw.pop();
            }}
            ok
        }else{event.draw.model(model,tint).is_ok()};
        event.draw.pop();
        if drawn{Flow::Cancel}else{Flow::Continue}
    }
    fn screen_render_post(&self,host:&dyn ClientHost,event:&mut ScreenRenderPostEvent<'_>){
        let Some(s)=client()else{return;};
        let mask=hidden_client(&s);
        if event.screen.id!="inventory"{return;}
        if mask!=0{
        for (i,[x,y,w,h]) in inventory_boxes(host,event.screen.menu){
            if mask&(1u64<<i)!=0{
                // Paint the empty interior only, leaving the slot frame and layout intact.
                event.draw.fill([x,y,w,h],0xff8b8b8b);
            }
        }
        }
        draw_list(host,event.draw,&s,Some(event.screen.mouse));
    }
    fn screen_mouse_button_pressed_pre(&self,host:&dyn ClientHost,event:&mut ScreenMouseButtonPressedPreEvent<'_>)->Flow{
        let Some(s)=client()else{return Flow::Continue;};
        if !s.has(13)||event.screen.id!="inventory"{return Flow::Continue;}
        let [mx,my]=event.screen.mouse;
        for (i,[x,y,w,h]) in inventory_boxes(host,event.screen.menu){
            if mx>=x&&mx<x+w&&my>=y&&my<y+h{reveal_client(&s,i);break;}
        }
        // The real click still goes to Minecraft; only its client-side hiding mask is changed.
        Flow::Continue
    }
    fn gui_render_post(&self,_host:&dyn ClientHost,event:&mut GuiRenderPostEvent<'_>){
        let [_,h]=event.batch.size();
        FULL_GUI_HEIGHT.store(h.to_bits(),std::sync::atomic::Ordering::Relaxed);
    }
    fn gui_layer_post(&self,_host:&dyn ClientHost,event:&mut GuiLayerPostEvent<'_>){
        if event.layer!="minecraft:hotbar"{return;}
        let Some(s)=client()else{return;};
        let mask=hidden_client(&s);
        if mask&511==0{return;}
        let [w,h]=event.draw.size();
        let full=f32::from_bits(FULL_GUI_HEIGHT.load(std::sync::atomic::Ordering::Relaxed));
        let full=if full>=h&&full-h<=66.0{full}else{h};
        let zoom=(1.0+(full-h)/22.0).clamp(1.0,4.0);
        let x=(w/zoom/2.0).floor()-91.0;
        let y=(full/zoom).floor()-22.0;
        for i in 0..9{
            if mask&(1<<i)==0{continue;}
            let dx=3.0+20.0*i as f32;
            // Sample the vanilla empty slot texture, scaled to the current mobile hotbar.
            let _=event.draw.sprite("hud/hotbar",[dx,3.0,16.0,16.0],[(x+dx)*zoom,(y+3.0)*zoom,16.0*zoom,16.0*zoom],None);
        }
    }
    fn render_gui_post(&self,host:&dyn ClientHost,event:&mut RenderGuiPostEvent<'_>){
        let Some(s)=client()else{return;};
        let [w,h]=event.draw.size();
        // Smooth fade instead of an abrupt opaque rectangle.
        if s.has(16)&&client_fx().sleep>0{
            let a=(client_fx().sleep_alpha()*255.0) as u32;
            event.draw.fill([0.0,0.0,w,h],a<<24);
        }
        if host.observed_screen_id().is_none_or(|screen|screen.id!="inventory"){
            draw_list(host,event.draw,&s,None);
        }
        // OCD is separate from the list and appears centered 68 pixels above the bottom.
        if s.has(8)&&(s.task_violated>0||s.task_grace>0){
            let violated=s.task_violated>0;
            let line=match (s.ru,violated){(true,true)=>"Задание нарушено",(true,false)=>"Задание выполнено",(false,true)=>"OCD violated",(false,false)=>"OCD satisfied"};
            event.draw.text(line,[((w-event.draw.text_width(line))*0.5).max(0.0),(h-68.0).max(0.0)],hud_color(if violated{0xffaa0000}else{0xff55ff55},s.has(1)),true);
        }else if s.has(8)&&(s.task_left>0||s.task_punishing){
            let parts=task_segments(&s);
            let line_width: f32=parts.iter().map(|(label,_)|event.draw.text_width(label)).sum();
            let mut x=((w-line_width)*0.5).max(0.0);
            let y=(h-68.0).max(0.0);
            for (label,color) in parts {
                event.draw.text(&label,[x,y],hud_color(color,s.has(1)),true);
                x+=event.draw.text_width(&label);
            }
        }

    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn random_pool_excludes_pending_and_duplicates(){
        let mut s=State::new("Tester".into(),1);let mut n=0;
        s.excluded=1<<2;
        while let Some(i)=s.grant(){assert!(CONDITIONS[i].supported);assert_ne!(i,2);n+=1;}
        assert_eq!(n,CONDITIONS.iter().filter(|c|c.supported).count()-1);assert!(s.grant().is_none());assert!(!s.has(2));
    }
    #[test] fn clock_runs_and_grants_at_the_boundary(){
        let mut clock=run::Clock::default();
        assert!(clock.set_minutes(0.05));
        for _ in 0..59 {assert!(!clock.tick(true));}
        assert!(!clock.tick(false));
        clock.enabled=false;
        assert!(!clock.tick(true));
        clock.enabled=true;
        let mut late=State::new("Late".into(),3);
        clock.copy_to(&mut late);
        assert_eq!(late.remaining,1);
        assert!(clock.tick(true));assert_eq!(clock.remaining,60);
        assert!(!clock.set_minutes(721.0));
    }
    #[test] fn all_thirty_can_be_enabled(){
        let mut s=State::new("Tester".into(),2);
        for i in 0..30{s.toggle(i);assert!(s.has(i));}
        assert_eq!(s.mask.count_ones(),30);
    }
    #[test] fn removing_challenges_clears_only_their_own_state(){
        let mut s=State::new("Tester".into(),2);
        s.toggle(6);s.toggle(16);s.episode=100;s.sleep_episode=80;
        s.toggle(6);s.clear_inactive_state();assert_eq!(s.episode,0);assert_eq!(s.sleep_episode,80);
        s.toggle(16);s.clear_inactive_state();assert_eq!(s.sleep_episode,0);
        s.toggle(8);s.task_left=600;s.task_target=4;s.task_progress=2;
        s.toggle(8);s.clear_inactive_state();assert_eq!((s.task_left,s.task_target,s.task_progress),(0,0,0));
    }
    #[test] fn grayscale_hud_preserves_alpha_and_neutral_colors(){
        assert_eq!(hud_color(0x80ff0000,false),0x80ff0000);
        assert_eq!(hud_color(0x80ff0000,true),0x80363636);
        assert_eq!(hud_color(0xffaaaaaa,true),0xffaaaaaa);
    }
    #[test] fn task_hud_displays_target_progress_and_rounded_deadline(){
        let mut s=State::new("Tester".into(),2);
        s.task=1;s.task_target=6;s.task_progress=2;s.task_left=81;
        let parts=task_segments(&s);
        assert!(parts[1].0.contains("6"));
        assert!(parts[2].0.contains("2/6"));
        assert!(parts[3].0.contains("5s"));
        assert_eq!(parts[0].1,0xff5555ff);
        assert_eq!(parts[3].1,0xffff5555);
        s.ru=true;
        let ru=task_segments(&s);
        assert!(ru[3].0.contains("5с"));
    }
    #[test] fn client_timing_and_projection_are_bounded(){
        let mut f=ClientFx::new();
        f.sleep=90;assert_eq!(f.sleep_alpha(),0.0);
        f.sleep=70;assert_eq!(f.sleep_alpha(),1.0);
        f.sleep=10;assert_eq!(f.sleep_alpha(),0.5);
        f.yaw=5.0;f.pitch=-3.0;
        for _ in 0..10000{f.step(1<<17,true,false);assert!(f.yaw.abs()<=12.0&&f.pitch.abs()<=9.0);}
        f.step(0,true,false);assert_eq!(f.sleep,0);
    }
    #[test] fn task_state_has_deadline_grace_and_overcount(){
        let mut s=State::new("Tester".into(),2);
        s.task=1;s.task_target=3;s.task_left=1;
        assert_eq!(s.task_tick(2),0);assert!(s.task_punishing);
        for _ in 0..19{assert_eq!(s.task_tick(2),0);}
        assert_eq!(s.task_tick(2),1);
        assert_eq!(s.task_tick(3),2);assert_eq!(s.task_grace,60);
        assert_eq!(s.task_tick(4),3);assert_eq!(s.task_violated,60);
        assert!((1200..3600).contains(&s.task_cooldown));
    }
    #[test] fn inventory_mapping(){
        assert_eq!(player_slot(None,46,9),Some(9));
        assert_eq!(player_slot(None,46,36),Some(0));
        assert_eq!(player_slot(Some("minecraft:generic_9x3"),63,27),Some(9));
        assert_eq!(player_slot(Some("minecraft:generic_9x3"),63,54),Some(0));
        assert_eq!(player_slot(Some("minecraft:generic_9x3"),63,2),None);
    }
}
