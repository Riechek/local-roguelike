use raylib::prelude::*;

pub const MAP_SIZE: i32 = 44;
pub const TILE_SIZE: f32 = 4.0;

pub fn vadd(a: Vector3, b: Vector3) -> Vector3 { Vector3::new(a.x + b.x, a.y + b.y, a.z + b.z) }
pub fn vsub(a: Vector3, b: Vector3) -> Vector3 { Vector3::new(a.x - b.x, a.y - b.y, a.z - b.z) }
pub fn vscale(a: Vector3, s: f32) -> Vector3 { let mut r = a; r.scale(s); r }
pub fn vnorm(a: Vector3) -> Vector3 { let mut r = a; r.normalize(); r }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HeroClass { Warrior, Mage, Assassin, Ranger, Berserker }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnemyType { Phantom, Archer, Bomber, Golem, Boss }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameState { ClassSelect, Playing, UpgradeSelect, GameOver }

#[derive(Debug, Clone)]
pub struct BiomeTheme { pub name: String, pub wall_tint: Color, pub floor_tint: Color, pub light_color: Color, pub fog_color: Color }
#[derive(Debug, Clone)]
pub struct UpgradeOption { pub id: i32, pub title: String, pub desc: String, pub color: Color }
#[derive(Debug, Clone)]
pub struct Projectile { pub pos: Vector3, pub vel: Vector3, pub damage: i32, pub is_crit: bool, pub piercing: bool, pub is_arrow: bool, pub from_enemy: bool, pub active: bool, pub color: Color, pub life: f32 }
#[derive(Debug, Clone)]
pub struct Particle { pub pos: Vector3, pub vel: Vector3, pub color: Color, pub size: f32, pub life: f32 }
#[derive(Debug, Clone)]
pub struct FloatingText { pub pos: Vector3, pub value: i32, pub is_crit: bool, pub color: Color, pub life: f32 }

#[derive(Debug, Clone)]
pub struct Enemy {
    pub enemy_type: EnemyType, pub pos: Vector3, pub radius: f32, pub speed: f32,
    pub rotation_y: f32, pub anim_time: f32, pub scale: f32, pub hp: i32, pub max_hp: i32,
    pub damage: i32, pub attack_cooldown: f32, pub attack_timer: f32, pub special_timer: f32,
    pub hit_flash: f32, pub stun_timer: f32, pub active: bool,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub hero_class: HeroClass, pub pos: Vector3, pub radius: f32, pub speed: f32,
    pub rotation_y: f32, pub anim_time: f32,
    pub hp: i32, pub max_hp: i32, pub damage: i32, pub crit_chance: i32, pub crit_mult: f32,
    pub life_steal_on_kill: i32, pub armor: i32,
    pub attack_range: f32, pub attack_cooldown: f32, pub attack_timer: f32, pub swing_timer: f32,
    pub dash_cooldown: f32, pub dash_timer: f32, pub dash_active_timer: f32, pub dash_dir: Vector3,
    pub ult_cooldown: f32, pub ult_timer: f32, pub ult_buff_timer: f32,
}
impl Default for Player {
    fn default() -> Self {
        Self { hero_class: HeroClass::Warrior, pos: Vector3::zero(), radius: 0.75, speed: 10.5,
            rotation_y: 0.0, anim_time: 0.0, hp: 120, max_hp: 120, damage: 30, crit_chance: 15,
            crit_mult: 1.6, life_steal_on_kill: 0, armor: 0, attack_range: 3.8, attack_cooldown: 0.45,
            attack_timer: 0.0, swing_timer: 0.0, dash_cooldown: 1.2, dash_timer: 0.0,
            dash_active_timer: 0.0, dash_dir: Vector3::zero(), ult_cooldown: 7.0, ult_timer: 0.0, ult_buff_timer: 0.0 }
    }
}

pub struct GameWorld {
    pub map: Vec<i32>, pub floor_level: i32, pub player: Player,
    pub enemies: Vec<Enemy>, pub projectiles: Vec<Projectile>, pub particles: Vec<Particle>,
    pub texts: Vec<FloatingText>, pub current_upgrades: Vec<UpgradeOption>,
    pub state: GameState, pub screen_shake: f32,
}
impl GameWorld {
    pub fn new() -> Self {
        Self { map: vec![0; (MAP_SIZE * MAP_SIZE) as usize], floor_level: 1, player: Player::default(),
            enemies: Vec::new(), projectiles: Vec::new(), particles: Vec::new(), texts: Vec::new(),
            current_upgrades: Vec::new(), state: GameState::ClassSelect, screen_shake: 0.0 }
    }
}