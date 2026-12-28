use crate::types::*;
use rand::Rng;

pub fn get_biome_theme(floor_level: i32) -> BiomeTheme {
    let stage = ((floor_level - 1) / 3) % 4;
    match stage {
        0 => BiomeTheme { name: "ANCIENT CRYPT".into(), wall_tint: Color::new(135, 140, 165, 255), floor_tint: Color::new(190, 195, 210, 255), light_color: Color::new(255, 215, 165, 255), fog_color: Color::new(12, 13, 22, 255) },
        1 => BiomeTheme { name: "INFERNAL CATACOMBS".into(), wall_tint: Color::new(175, 85, 75, 255), floor_tint: Color::new(145, 95, 90, 255), light_color: Color::new(255, 150, 90, 255), fog_color: Color::new(26, 10, 10, 255) },
        2 => BiomeTheme { name: "FROST CITADEL".into(), wall_tint: Color::new(120, 175, 220, 255), floor_tint: Color::new(165, 205, 235, 255), light_color: Color::new(165, 220, 255, 255), fog_color: Color::new(10, 18, 30, 255) },
        _ => BiomeTheme { name: "VOID SANCTUM".into(), wall_tint: Color::new(145, 105, 190, 255), floor_tint: Color::new(130, 110, 160, 255), light_color: Color::new(215, 155, 255, 255), fog_color: Color::new(16, 10, 26, 255) },
    }
}

pub fn check_wall_collision(pos: Vector3, radius: f32, map: &[i32]) -> bool {
    let min_x = ((pos.x - radius + TILE_SIZE / 2.0) / TILE_SIZE) as i32;
    let max_x = ((pos.x + radius + TILE_SIZE / 2.0) / TILE_SIZE) as i32;
    let min_z = ((pos.z - radius + TILE_SIZE / 2.0) / TILE_SIZE) as i32;
    let max_z = ((pos.z + radius + TILE_SIZE / 2.0) / TILE_SIZE) as i32;

    for z in min_z..=max_z {
        for x in min_x..=max_x {
            if x >= 0 && x < MAP_SIZE && z >= 0 && z < MAP_SIZE {
                let tile = map[(z * MAP_SIZE + x) as usize];
                if tile == 1 || tile == 0 {
                    let closest_x = pos.x.clamp(x as f32 * TILE_SIZE - TILE_SIZE / 2.0, x as f32 * TILE_SIZE + TILE_SIZE / 2.0);
                    let closest_z = pos.z.clamp(z as f32 * TILE_SIZE - TILE_SIZE / 2.0, z as f32 * TILE_SIZE + TILE_SIZE / 2.0);
                    let dx = pos.x - closest_x;
                    let dz = pos.z - closest_z;
                    if (dx * dx + dz * dz) < (radius * radius) { return true; }
                }
            }
        }
    }
    false
}

pub fn generate_dungeon_floor(w: &mut GameWorld) {
    w.enemies.clear();
    w.projectiles.clear();
    w.map = vec![0; (MAP_SIZE * MAP_SIZE) as usize];

    let mut rooms = Vec::new();
    let is_boss_floor = w.floor_level % 5 == 0;
    let target_rooms = if is_boss_floor { 2 } else { 5 + (w.floor_level % 3) };
    let mut rng = rand::thread_rng();

    for _attempt in 0..80 {
        if rooms.len() >= target_rooms as usize { break; }
        
        let (rw, rh) = if is_boss_floor && rooms.len() == 1 { (13, 13) } else { (6 + rng.gen_range(0..5), 6 + rng.gen_range(0..5)) };
        let rx = 3 + rng.gen_range(0..(MAP_SIZE - rw - 6));
        let rz = 3 + rng.gen_range(0..(MAP_SIZE - rh - 6));

        let mut overlap = false;
        for other in &rooms {
            if rx - 2 < other.x + other.w && rx + rw + 2 > other.x && rz - 2 < other.z + other.h && rz + rh + 2 > other.z {
                overlap = true; break;
            }
        }
        if overlap { continue; }

        for z in rz..rz + rh {
            for x in rx..rx + rw {
                w.map[(z * MAP_SIZE + x) as usize] = 2;
            }
        }

        if let Some(prev) = rooms.last() {
            let (cx1, cz1, cx2, cz2) = (prev.x + prev.w / 2, prev.z + prev.h / 2, rx + rw / 2, rz + rh / 2);
            if rng.gen_bool(0.5) {
                carve_h_corridor(&mut w.map, cx1, cx2, cz1);
                carve_v_corridor(&mut w.map, cz1, cz2, cx2);
            } else {
                carve_v_corridor(&mut w.map, cz1, cz2, cx1);
                carve_h_corridor(&mut w.map, cx1, cx2, cz2);
            }
        }
        rooms.push(RoomRect { x: rx, z: rz, w: rw, h: rh });
    }

    for z in 1..MAP_SIZE - 1 {
        for x in 1..MAP_SIZE - 1 {
            if w.map[(z * MAP_SIZE + x) as usize] == 0 {
                let mut near_floor = false;
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        if w.map[((z + dz) * MAP_SIZE + (x + dx)) as usize] == 2 { near_floor = true; }
                    }
                }
                if near_floor { w.map[(z * MAP_SIZE + x) as usize] = 1; }
            }
        }
    }

    let start_room = &rooms[0];
    w.player.pos = Vector3::new(start_room.cx() as f32 * TILE_SIZE, 0.0, start_room.cz() as f32 * TILE_SIZE);

    if is_boss_floor && rooms.len() >= 2 {
        let boss_room = &rooms[1];
        w.enemies.push(create_enemy(EnemyType::Boss, Vector3::new(boss_room.cx() as f32 * TILE_SIZE, 0.0, boss_room.cz() as f32 * TILE_SIZE), w.floor_level));
    } else {
        for rm in rooms.iter().skip(1) {
            let count = 2 + rng.gen_range(0..3) + (w.floor_level / 3);
            for _ in 0..count {
                let ex = rm.x + 1 + rng.gen_range(0..(rm.w - 2));
                let ez = rm.z + 1 + rng.gen_range(0..(rm.h - 2));
                let roll = rng.gen_range(0..100);
                let t = if roll < 35 { EnemyType::Phantom } else if roll < 62 { EnemyType::Archer } else if roll < 82 { EnemyType::Bomber } else { EnemyType::Golem };
                w.enemies.push(create_enemy(t, Vector3::new(ex as f32 * TILE_SIZE, 0.0, ez as f32 * TILE_SIZE), w.floor_level));
            }
        }
    }
}

struct RoomRect { x: i32, z: i32, w: i32, h: i32 }
impl RoomRect { fn cx(&self) -> i32 { self.x + self.w / 2 } fn cz(&self) -> i32 { self.z + self.h / 2 } }

fn carve_h_corridor(map: &mut Vec<i32>, x1: i32, x2: i32, z: i32) {
    for x in x1.min(x2)..=x1.max(x2) {
        for dz in -1..=1 {
            let nz = z + dz;
            if nz > 1 && nz < MAP_SIZE - 2 && x > 1 && x < MAP_SIZE - 2 { map[(nz * MAP_SIZE + x) as usize] = 2; }
        }
    }
}

fn carve_v_corridor(map: &mut Vec<i32>, z1: i32, z2: i32, x: i32) {
    for z in z1.min(z2)..=z1.max(z2) {
        for dx in -1..=1 {
            let nx = x + dx;
            if z > 1 && z < MAP_SIZE - 2 && nx > 1 && nx < MAP_SIZE - 2 { map[(z * MAP_SIZE + nx) as usize] = 2; }
        }
    }
}

fn create_enemy(t: EnemyType, pos: Vector3, floor: i32) -> Enemy {
    let mut e = Enemy { enemy_type: t, pos, radius: 0.8, speed: 5.5, rotation_y: 0.0, anim_time: 0.0, scale: 1.0, hp: 0, max_hp: 0, damage: 0, attack_cooldown: 1.1, attack_timer: 0.0, special_timer: 3.0, hit_flash: 0.0, stun_timer: 0.0, active: true };
    match t {
        EnemyType::Phantom => { e.max_hp = 45 + floor * 18; e.damage = 9 + floor * 3; e.speed = 5.8 + (2.5f32.min(floor as f32 * 0.2)); e.radius = 0.75; }
        EnemyType::Archer => { e.max_hp = 38 + floor * 14; e.damage = 11 + floor * 3; e.speed = 4.6; e.attack_cooldown = 1.8; e.radius = 0.75; e.scale = 0.95; }
        EnemyType::Bomber => { e.max_hp = 28 + floor * 10; e.damage = 22 + floor * 5; e.speed = 8.4; e.radius = 0.65; e.scale = 0.85; }
        EnemyType::Golem => { e.max_hp = 110 + floor * 38; e.damage = 16 + floor * 4; e.speed = 3.4; e.attack_cooldown = 1.5; e.radius = 1.05; e.scale = 1.35; }
        EnemyType::Boss => { e.max_hp = 380 + floor * 95; e.damage = 20 + floor * 4; e.speed = 4.8; e.attack_cooldown = 1.2; e.special_timer = 3.2; e.radius = 1.45; e.scale = 1.85; }
    }
    e.hp = e.max_hp;
    e
}