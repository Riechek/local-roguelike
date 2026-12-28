use crate::types::*;
use crate::dungeon::{get_biome_theme, check_wall_collision};
use rand::Rng;
use raylib::prelude::*;

pub fn get_class_color(cls: HeroClass) -> Color {
    match cls { HeroClass::Warrior => Color::GOLD, HeroClass::Mage => Color::SKYBLUE, HeroClass::Assassin => Color::VIOLET, HeroClass::Ranger => Color::LIME, HeroClass::Berserker => Color::ORANGE }
}

pub fn get_class_name(cls: HeroClass) -> &'static str {
    match cls { HeroClass::Warrior => "PALADIN", HeroClass::Mage => "ARCANIST", HeroClass::Assassin => "SHADOW", HeroClass::Ranger => "RANGER", HeroClass::Berserker => "BERSERKER" }
}

pub fn init_player_class(p: &mut Player, cls: HeroClass) {
    *p = Player::default();
    p.hero_class = cls;
    match cls {
        HeroClass::Warrior => { p.max_hp = 165; p.hp = 165; p.damage = 35; p.speed = 9.8; p.armor = 3; p.attack_range = 4.2; p.attack_cooldown = 0.48; p.crit_chance = 15; p.ult_cooldown = 7.0; }
        HeroClass::Mage => { p.max_hp = 100; p.hp = 100; p.damage = 28; p.speed = 10.4; p.attack_range = 18.0; p.attack_cooldown = 0.36; p.crit_chance = 20; p.ult_cooldown = 6.5; }
        HeroClass::Assassin => { p.max_hp = 110; p.hp = 110; p.damage = 25; p.speed = 13.0; p.attack_range = 3.4; p.attack_cooldown = 0.24; p.crit_chance = 40; p.dash_cooldown = 0.85; p.ult_cooldown = 6.0; }
        HeroClass::Ranger => { p.max_hp = 115; p.hp = 115; p.damage = 26; p.speed = 11.5; p.attack_range = 22.0; p.attack_cooldown = 0.30; p.crit_chance = 28; p.ult_cooldown = 6.5; }
        HeroClass::Berserker => { p.max_hp = 145; p.hp = 145; p.damage = 44; p.speed = 10.8; p.attack_range = 4.0; p.attack_cooldown = 0.44; p.crit_chance = 22; p.life_steal_on_kill = 8; p.ult_cooldown = 8.0; }
    }
}

pub fn roll_upgrades(choices: &mut Vec<UpgradeOption>) {
    let pool = vec![
        UpgradeOption { id: 0, title: "TITAN STRENGTH".into(), desc: "+16 Attack Power".into(), color: Color::GOLD },
        UpgradeOption { id: 1, title: "AEGIS VITALITY".into(), desc: "+45 Max HP & Full Heal".into(), color: Color::LIME },
        UpgradeOption { id: 2, title: "PHANTOM AGILITY".into(), desc: "+1.6 Speed & Faster Dash".into(), color: Color::SKYBLUE },
        UpgradeOption { id: 3, title: "DEADLY PRECISION".into(), desc: "+12% Crit Chance & +0.3x Crit".into(), color: Color::YELLOW },
        UpgradeOption { id: 4, title: "VAMPIRIC EDGE".into(), desc: "+6 HP Heal on Enemy Kill".into(), color: Color::RED },
        UpgradeOption { id: 5, title: "HASTE MASTERY".into(), desc: "-15% Attack & Ult Cooldown".into(), color: Color::VIOLET },
    ];
    let mut rng = rand::thread_rng();
    let mut shuffled = pool;
    shuffled.shuffle(&mut rng);
    choices.clear();
    choices.extend_from_slice(&shuffled[..3]);
}

pub fn apply_upgrade(p: &mut Player, id: i32) {
    match id {
        0 => p.damage += 16,
        1 => { p.max_hp += 45; p.hp = p.max_hp; }
        2 => { p.speed += 1.6; p.dash_cooldown = 0.45f32.max(p.dash_cooldown * 0.85); }
        3 => { p.crit_chance = 85.min(p.crit_chance + 12); p.crit_mult += 0.3; }
        4 => { p.life_steal_on_kill += 6; p.hp = p.max_hp.min(p.hp + 25); }
        5 => { p.attack_cooldown = 0.12f32.max(p.attack_cooldown * 0.85); p.ult_cooldown = 2.5f32.max(p.ult_cooldown * 0.85); }
        _ => {}
    }
}

fn spawn_particles(w: &mut GameWorld, pos: Vector3, color: Color, count: i32, speed: f32) {
    let mut rng = rand::thread_rng();
    for _ in 0..count {
        let angle = rng.gen_range(0..360) as f32 * std::f32::consts::PI / 180.0;
        let up = 1.5 + (rng.gen_range(0..45) as f32) * 0.1;
        let spd = (0.3 + (rng.gen_range(0..70) as f32) * 0.01) * speed;
        w.particles.push(Particle { pos, vel: Vector3::new(angle.cos() * spd, up, angle.sin() * spd), color, size: 0.14 + (rng.gen_range(0..14) as f32) * 0.01, life: 0.3 + (rng.gen_range(0..25) as f32) * 0.01 });
    }
}

fn damage_player(w: &mut GameWorld, raw_damage: i32) {
    if w.player.dash_active_timer > 0.0 { return; }
    let final_dmg = (raw_damage - w.player.armor).max(2);
    w.player.hp -= final_dmg;
    w.screen_shake = 0.25;
    spawn_particles(w, Vector3::new(w.player.pos.x, 1.3, w.player.pos.z), Color::new(160, 50, 50, 255), 14, 5.0);
    w.texts.push(FloatingText { pos: Vector3::new(w.player.pos.x, 2.8, w.player.pos.z), value: -final_dmg, is_crit: false, color: Color::RED, life: 0.8 });
    if w.player.hp <= 0 { w.player.hp = 0; w.state = GameState::GameOver; }
}

fn on_enemy_killed(w: &mut GameWorld, e: &mut Enemy) {
    e.active = false;
    let count = if e.enemy_type == EnemyType::Boss { 65 } else { 24 };
    spawn_particles(w, Vector3::new(e.pos.x, 1.2, e.pos.z), Color::ORANGE, count, 8.5);
    if w.player.life_steal_on_kill > 0 && w.player.hp < w.player.max_hp {
        let healed = (w.player.max_hp - w.player.hp).min(w.player.life_steal_on_kill);
        w.player.hp += healed;
        w.texts.push(FloatingText { pos: Vector3::new(w.player.pos.x, 2.8, w.player.pos.z), value: healed, is_crit: false, color: Color::LIME, life: 0.8 });
    }
}

pub fn update_game_world(rl: &mut RaylibHandle, w: &mut GameWorld, dt: f32, cam_angle: f32, cursor_world: Vector3) {
    let p = &mut w.player;
    if w.screen_shake > 0.0 { w.screen_shake -= dt * 2.5; }
    let look_dir = cursor_world - p.pos;
    if look_dir.length() > 0.1 { p.rotation_y = look_dir.x.atan2(look_dir.z); }

    if p.attack_timer > 0.0 { p.attack_timer -= dt; }
    if p.swing_timer > 0.0 { p.swing_timer -= dt; }
    if p.dash_timer > 0.0 { p.dash_timer -= dt; }
    if p.ult_timer > 0.0 { p.ult_timer -= dt; }
    if p.ult_buff_timer > 0.0 { p.ult_buff_timer -= dt; }
    p.anim_time += dt * 4.0;

    let mut move_dir = Vector3::zero();
    if rl.is_key_down(KeyboardKey::KEY_W) { move_dir.z -= 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_S) { move_dir.z += 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_A) { move_dir.x -= 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_D) { move_dir.x += 1.0; }

    let mut final_move = Vector3::zero();
    if move_dir.length() > 0.0 {
        move_dir = move_dir.normalize();
        let s = cam_angle.sin(); let c = cam_angle.cos();
        final_move = Vector3::new(move_dir.x * c + move_dir.z * s, 0.0, -move_dir.x * s + move_dir.z * c);
        p.anim_time += dt * 8.0;
    }

    let class_col = get_class_color(p.hero_class);
    if (rl.is_key_pressed(KeyboardKey::KEY_LEFT_SHIFT) || rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT)) && p.dash_timer <= 0.0 {
        p.dash_timer = p.dash_cooldown; p.dash_active_timer = 0.16;
        let forward = Vector3::new(p.rotation_y.sin(), 0.0, p.rotation_y.cos());
        p.dash_dir = if final_move.length() > 0.0 { final_move } else { forward };
        spawn_particles(w, Vector3::new(p.pos.x, 0.6, p.pos.z), class_col, 16, 4.5);
    }

    if rl.is_key_pressed(KeyboardKey::KEY_F) && p.ult_timer <= 0.0 {
        p.ult_timer = p.ult_cooldown; w.screen_shake = 0.35;
        match p.hero_class {
            HeroClass::Warrior => {
                p.hp = p.max_hp.min(p.hp + 35);
                spawn_particles(w, Vector3::new(p.pos.x, 1.0, p.pos.z), Color::GOLD, 45, 10.0);
                for e in &mut w.enemies { if !e.active { continue; } if p.pos.distance(e.pos) <= 7.8 { let dmg = (p.damage as f32 * 1.9) as i32; e.hp -= dmg; e.stun_timer = 2.2; e.hit_flash = 0.2; if e.hp <= 0 { on_enemy_killed(w, e); } } }
            },
            HeroClass::Mage => {
                for k in -4..=4 { let ang = p.rotation_y + k as f32 * 0.12; let dir = Vector3::new(ang.sin(), 0.0, ang.cos()); w.projectiles.push(Projectile { pos: p.pos + dir * 1.0 + Vector3::new(0.0, 1.3, 0.0), vel: dir * 24.0, damage: (p.damage as f32 * 1.15) as i32, is_crit: true, piercing: false, is_arrow: false, from_enemy: false, active: true, color: Color::SKYBLUE, life: 1.3 }); }
            },
            HeroClass::Ranger => {
                spawn_particles(w, Vector3::new(cursor_world.x, 1.5, cursor_world.z), Color::LIME, 50, 9.0);
                for e in &mut w.enemies { if !e.active { continue; } if cursor_world.distance(e.pos) <= 5.8 { let dmg = (p.damage as f32 * 2.3) as i32; e.hp -= dmg; e.hit_flash = 0.2; if e.hp <= 0 { on_enemy_killed(w, e); } } }
            },
            _ => { p.ult_buff_timer = 4.2; spawn_particles(w, Vector3::new(p.pos.x, 1.2, p.pos.z), Color::RED, 35, 7.0); }
        }
    }

    let buff_mult = if p.ult_buff_timer > 0.0 { 1.5 } else { 1.0 };
    let current_speed = if p.dash_active_timer > 0.0 { p.speed * 2.8 } else { p.speed * buff_mult };
    let move_vec = if p.dash_active_timer > 0.0 { p.dash_dir } else { final_move };
    if p.dash_active_timer > 0.0 { p.dash_active_timer -= dt; }

    if move_vec.length() > 0.0 {
        let next_x = Vector3::new(p.pos.x + move_vec.x * current_speed * dt, 0.0, p.pos.z);
        if !check_wall_collision(next_x, p.radius, &w.map) { p.pos.x = next_x.x; }
        let next_z = Vector3::new(p.pos.x, 0.0, p.pos.z + move_vec.z * current_speed * dt);
        if !check_wall_collision(next_z, p.radius, &w.map) { p.pos.z = next_z.z; }
    }

    let cd_mult = if p.ult_buff_timer > 0.0 { 0.5 } else { 1.0 };
    if (rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) || rl.is_key_down(KeyboardKey::KEY_SPACE)) && p.attack_timer <= 0.0 {
        p.attack_timer = p.attack_cooldown * cd_mult; p.swing_timer = 0.22;
        let forward = Vector3::new(p.rotation_y.sin(), 0.0, p.rotation_y.cos());
        if p.hero_class == HeroClass::Mage || p.hero_class == HeroClass::Ranger {
            let mut rng = rand::thread_rng();
            let is_crit = rng.gen_range(0..100) < p.crit_chance;
            let dmg = if is_crit { (p.damage as f32 * p.crit_mult) as i32 } else { p.damage };
            let p_pos = p.pos + forward * 1.0 + Vector3::new(0.0, 1.3, 0.0);
            let speed = if p.hero_class == HeroClass::Ranger { 30.0 } else { 22.0 };
            w.projectiles.push(Projectile { pos: p_pos, vel: forward * speed, damage: dmg, is_crit, piercing: p.hero_class == HeroClass::Ranger, is_arrow: p.hero_class == HeroClass::Ranger, from_enemy: false, active: true, color: if is_crit { Color::YELLOW } else { class_col }, life: 1.25 });
        } else {
            let hit_center = p.pos + forward * 1.8;
            spawn_particles(w, Vector3::new(hit_center.x, 1.2, hit_center.z), class_col, 10, 5.0);
            for e in &mut w.enemies {
                if !e.active { continue; }
                if hit_center.distance(e.pos) <= p.attack_range + e.radius * 0.5 {
                    let mut rng = rand::thread_rng();
                    let is_crit = rng.gen_range(0..100) < p.crit_chance;
                    let dmg = if is_crit { (p.damage as f32 * p.crit_mult) as i32 } else { p.damage };
                    e.hp -= dmg; e.hit_flash = 0.14; w.screen_shake = 0.16;
                    spawn_particles(w, Vector3::new(e.pos.x, 1.3, e.pos.z), Color::RED, 14, 6.0);
                    if e.enemy_type != EnemyType::Boss && e.enemy_type != EnemyType::Golem {
                        let kb_pos = e.pos + forward * 1.4;
                        if !check_wall_collision(kb_pos, e.radius, &w.map) { e.pos = kb_pos; }
                    }
                    if e.hp <= 0 { on_enemy_killed(w, e); }
                }
            }
        }
    }

    for proj in &mut w.projectiles {
        if !proj.active { continue; }
        proj.pos += proj.vel * dt; proj.life -= dt;
        if proj.life <= 0.0 || check_wall_collision(proj.pos, 0.25, &w.map) { proj.active = false; spawn_particles(w, proj.pos, proj.color, 8, 4.0); continue; }
        if proj.from_enemy {
            if proj.pos.distance(Vector3::new(p.pos.x, 0.0, p.pos.z)) <= p.radius + 0.35 { proj.active = false; damage_player(w, proj.damage); }
        } else {
            for e in &mut w.enemies {
                if !e.active { continue; }
                if proj.pos.distance(Vector3::new(e.pos.x, 0.0, e.pos.z)) <= e.radius + 0.45 {
                    e.hp -= proj.damage; e.hit_flash = 0.14; if !proj.piercing { proj.active = false; }
                    if e.hp <= 0 { on_enemy_killed(w, e); }
                    if !proj.piercing { break; }
                }
            }
        }
    }

    let mut alive_count = 0;
    for e in &mut w.enemies {
        if !e.active { continue; }
        alive_count += 1;
        if e.stun_timer > 0.0 { e.stun_timer -= dt; continue; }
        let dist = e.pos.distance(p.pos);
        if dist > 28.0 { continue; }
        let to_player = (p.pos - e.pos).normalize();
        e.rotation_y = to_player.x.atan2(to_player.z);
        if e.attack_timer > 0.0 { e.attack_timer -= dt; }
        
        match e.enemy_type {
            EnemyType::Archer => {
                if dist > 11.5 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 { e.attack_timer = e.attack_cooldown; w.projectiles.push(Projectile { pos: e.pos + to_player * 1.0 + Vector3::new(0.0, 1.3, 0.0), vel: to_player * 15.0, damage: e.damage, is_crit: false, piercing: false, is_arrow: true, from_enemy: true, active: true, color: Color::ORANGE, life: 1.8 }); }
            },
            EnemyType::Bomber => {
                if dist > 1.8 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else { e.active = false; spawn_particles(w, Vector3::new(e.pos.x, 1.2, e.pos.z), Color::RED, 38, 10.0); damage_player(w, e.damage); }
            },
            EnemyType::Boss => {
                e.special_timer -= dt;
                if e.special_timer <= 0.0 { e.special_timer = 3.5; for k in 0..12 { let ang = k as f32 * (2.0 * std::f32::consts::PI / 12.0) + e.anim_time; let dir = Vector3::new(ang.sin(), 0.0, ang.cos()); w.projectiles.push(Projectile { pos: e.pos + dir * 1.4 + Vector3::new(0.0, 1.4, 0.0), vel: dir * 14.0, damage: e.damage, is_crit: false, piercing: false, is_arrow: false, from_enemy: true, active: true, color: Color::RED, life: 2.2 }); } }
                if dist > 2.4 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 { e.attack_timer = e.attack_cooldown; damage_player(w, e.damage); }
            },
            _ => {
                let stop_dist = e.radius + p.radius + 0.35;
                if dist > stop_dist {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 { e.attack_timer = e.attack_cooldown; damage_player(w, e.damage); }
            }
        }
    }

    if alive_count == 0 { roll_upgrades(&mut w.current_upgrades); w.state = GameState::UpgradeSelect; }
    w.particles.retain_mut(|pt| { pt.pos += pt.vel * dt; pt.vel.y -= 14.0 * dt; pt.life -= dt; pt.life > 0.0 });
    w.texts.retain_mut(|t| { t.pos.y += 1.8 * dt; t.life -= dt; t.life > 0.0 });
}