use crate::types::*;
use crate::dungeon::check_wall_collision;
use rand::seq::SliceRandom;
use rand::Rng;
use raylib::prelude::*;

pub fn get_class_color(cls: HeroClass) -> Color {
    match cls { HeroClass::Warrior => Color::GOLD, HeroClass::Mage => Color::SKYBLUE, HeroClass::Assassin => Color::VIOLET, HeroClass::Ranger => Color::LIME, HeroClass::Berserker => Color::ORANGE }
}
pub fn get_class_name(cls: HeroClass) -> &'static str {
    match cls { HeroClass::Warrior => "PALADIN", HeroClass::Mage => "ARCANIST", HeroClass::Assassin => "SHADOW", HeroClass::Ranger => "RANGER", HeroClass::Berserker => "BERSERKER" }
}
pub fn init_player_class(p: &mut Player, cls: HeroClass) {
    *p = Player::default(); p.hero_class = cls;
    match cls {
        HeroClass::Warrior => { p.max_hp = 165; p.hp = 165; p.damage = 35; p.speed = 9.8; p.armor = 3; p.attack_range = 4.2; p.attack_cooldown = 0.48; p.crit_chance = 15; p.ult_cooldown = 7.0; }
        HeroClass::Mage => { p.max_hp = 100; p.hp = 100; p.damage = 28; p.speed = 10.4; p.attack_range = 18.0; p.attack_cooldown = 0.36; p.crit_chance = 20; p.ult_cooldown = 6.5; }
        HeroClass::Assassin => { p.max_hp = 110; p.hp = 110; p.damage = 25; p.speed = 13.0; p.attack_range = 3.4; p.attack_cooldown = 0.24; p.crit_chance = 40; p.dash_cooldown = 0.85; p.ult_cooldown = 6.0; }
        HeroClass::Ranger => { p.max_hp = 115; p.hp = 115; p.damage = 26; p.speed = 11.5; p.attack_range = 22.0; p.attack_cooldown = 0.30; p.crit_chance = 28; p.ult_cooldown = 6.5; }
        HeroClass::Berserker => { p.max_hp = 145; p.hp = 145; p.damage = 44; p.speed = 10.8; p.attack_range = 4.0; p.attack_cooldown = 0.44; p.crit_chance = 22; p.life_steal_on_kill = 8; p.ult_cooldown = 8.0; }
    }
}
pub fn roll_upgrades(choices: &mut Vec<UpgradeOption>) {
    let mut pool = vec![
        UpgradeOption { id: 0, title: "TITAN STRENGTH".into(), desc: "+16 Attack Power".into(), color: Color::GOLD },
        UpgradeOption { id: 1, title: "AEGIS VITALITY".into(), desc: "+45 Max HP & Full Heal".into(), color: Color::LIME },
        UpgradeOption { id: 2, title: "PHANTOM AGILITY".into(), desc: "+1.6 Speed & Faster Dash".into(), color: Color::SKYBLUE },
        UpgradeOption { id: 3, title: "DEADLY PRECISION".into(), desc: "+12% Crit Chance & +0.3x Crit".into(), color: Color::YELLOW },
        UpgradeOption { id: 4, title: "VAMPIRIC EDGE".into(), desc: "+6 HP Heal on Enemy Kill".into(), color: Color::RED },
        UpgradeOption { id: 5, title: "HASTE MASTERY".into(), desc: "-15% Attack & Ult Cooldown".into(), color: Color::VIOLET },
    ];
    let mut rng = rand::thread_rng();
    pool.shuffle(&mut rng);
    choices.clear(); choices.extend_from_slice(&pool[..3]);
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

fn spawn_particles(parts: &mut Vec<Particle>, pos: Vector3, color: Color, count: i32, speed: f32) {
    let mut rng = rand::thread_rng();
    for _ in 0..count {
        let angle = rng.gen_range(0..360) as f32 * std::f32::consts::PI / 180.0;
        let up = 1.5 + (rng.gen_range(0..45) as f32) * 0.1;
        let spd = (0.3 + (rng.gen_range(0..70) as f32) * 0.01) * speed;
        parts.push(Particle { pos, vel: Vector3::new(angle.cos() * spd, up, angle.sin() * spd), color, size: 0.14 + (rng.gen_range(0..14) as f32) * 0.01, life: 0.3 + (rng.gen_range(0..25) as f32) * 0.01 });
    }
}
fn hurt_player(player: &mut Player, parts: &mut Vec<Particle>, texts: &mut Vec<FloatingText>, state: &mut GameState, shake: &mut f32, raw: i32) {
    if player.dash_active_timer > 0.0 { return; }
    let dmg = (raw - player.armor).max(2);
    player.hp -= dmg; *shake = 0.25;
    spawn_particles(parts, Vector3::new(player.pos.x, 1.3, player.pos.z), Color::new(160,50,50,255), 14, 5.0);
    texts.push(FloatingText { pos: Vector3::new(player.pos.x, 2.8, player.pos.z), value: -dmg, is_crit: false, color: Color::RED, life: 0.8 });
    if player.hp <= 0 { player.hp = 0; *state = GameState::GameOver; }
}
fn kill_enemy(e: &mut Enemy, parts: &mut Vec<Particle>, texts: &mut Vec<FloatingText>, player: &mut Player) {
    e.active = false;
    let count = if e.enemy_type == EnemyType::Boss { 65 } else { 24 };
    spawn_particles(parts, Vector3::new(e.pos.x, 1.2, e.pos.z), Color::ORANGE, count, 8.5);
    if player.life_steal_on_kill > 0 && player.hp < player.max_hp {
        let healed = (player.max_hp - player.hp).min(player.life_steal_on_kill);
        player.hp += healed;
        texts.push(FloatingText { pos: Vector3::new(player.pos.x, 2.8, player.pos.z), value: healed, is_crit: false, color: Color::LIME, life: 0.8 });
    }
}

pub fn update_game_world(rl: &mut RaylibHandle, w: &mut GameWorld, dt: f32, cam_angle: f32, cursor_world: Vector3) {
    if w.screen_shake > 0.0 { w.screen_shake -= dt * 2.5; }

    let look_dir = vsub(cursor_world, w.player.pos);
    if look_dir.length() > 0.1 { w.player.rotation_y = look_dir.x.atan2(look_dir.z); }

    if w.player.attack_timer > 0.0 { w.player.attack_timer -= dt; }
    if w.player.swing_timer > 0.0 { w.player.swing_timer -= dt; }
    if w.player.dash_timer > 0.0 { w.player.dash_timer -= dt; }
    if w.player.ult_timer > 0.0 { w.player.ult_timer -= dt; }
    if w.player.ult_buff_timer > 0.0 { w.player.ult_buff_timer -= dt; }
    w.player.anim_time += dt * 4.0;

    let mut move_dir = Vector3::zero();
    if rl.is_key_down(KeyboardKey::KEY_W) { move_dir.z -= 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_S) { move_dir.z += 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_A) { move_dir.x -= 1.0; }
    if rl.is_key_down(KeyboardKey::KEY_D) { move_dir.x += 1.0; }
    let mut final_move = Vector3::zero();
    if move_dir.length() > 0.0 {
        let md = vnorm(move_dir);
        let s = cam_angle.sin(); let c = cam_angle.cos();
        final_move = Vector3::new(md.x * c + md.z * s, 0.0, -md.x * s + md.z * c);
        w.player.anim_time += dt * 8.0;
    }

    let class_col = get_class_color(w.player.hero_class);
    let dash_ready = w.player.dash_timer <= 0.0;
    let dash_cd = w.player.dash_cooldown;
    if (rl.is_key_pressed(KeyboardKey::KEY_LEFT_SHIFT) || rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT)) && dash_ready {
        w.player.dash_timer = dash_cd; w.player.dash_active_timer = 0.16;
        let forward = Vector3::new(w.player.rotation_y.sin(), 0.0, w.player.rotation_y.cos());
        w.player.dash_dir = if final_move.length() > 0.0 { final_move } else { forward };
        spawn_particles(&mut w.particles, Vector3::new(w.player.pos.x, 0.6, w.player.pos.z), class_col, 16, 4.5);
    }

    if rl.is_key_pressed(KeyboardKey::KEY_F) && w.player.ult_timer <= 0.0 {
        w.player.ult_timer = w.player.ult_cooldown; w.screen_shake = 0.35;
        match w.player.hero_class {
            HeroClass::Warrior => {
                w.player.hp = w.player.max_hp.min(w.player.hp + 35);
                spawn_particles(&mut w.particles, Vector3::new(w.player.pos.x, 1.0, w.player.pos.z), Color::GOLD, 45, 10.0);
                let dmg = (w.player.damage as f32 * 1.9) as i32;
                for e in &mut w.enemies { if !e.active { continue; } if w.player.pos.distance_to(e.pos) <= 7.8 { e.hp -= dmg; e.stun_timer = 2.2; e.hit_flash = 0.2; if e.hp <= 0 { kill_enemy(e, &mut w.particles, &mut w.texts, &mut w.player); } } }
            }
            HeroClass::Mage => {
                let d = (w.player.damage as f32 * 1.15) as i32;
                for k in -4..=4 {
                    let ang = w.player.rotation_y + k as f32 * 0.12;
                    let dir = Vector3::new(ang.sin(), 0.0, ang.cos());
                    w.projectiles.push(Projectile { pos: vadd(vadd(w.player.pos, vscale(dir, 1.0)), Vector3::new(0.0,1.3,0.0)), vel: vscale(dir, 24.0), damage: d, is_crit: true, piercing: false, is_arrow: false, from_enemy: false, active: true, color: Color::SKYBLUE, life: 1.3 });
                }
            }
            HeroClass::Ranger => {
                spawn_particles(&mut w.particles, Vector3::new(cursor_world.x, 1.5, cursor_world.z), Color::LIME, 50, 9.0);
                let dmg = (w.player.damage as f32 * 2.3) as i32;
                for e in &mut w.enemies { if !e.active { continue; } if cursor_world.distance_to(e.pos) <= 5.8 { e.hp -= dmg; e.hit_flash = 0.2; if e.hp <= 0 { kill_enemy(e, &mut w.particles, &mut w.texts, &mut w.player); } } }
            }
            _ => { w.player.ult_buff_timer = 4.2; spawn_particles(&mut w.particles, Vector3::new(w.player.pos.x, 1.2, w.player.pos.z), Color::RED, 35, 7.0); }
        }
    }

    let buff_mult = if w.player.ult_buff_timer > 0.0 { 1.5 } else { 1.0 };
    let current_speed = if w.player.dash_active_timer > 0.0 { w.player.speed * 2.8 } else { w.player.speed * buff_mult };
    let move_vec = if w.player.dash_active_timer > 0.0 { w.player.dash_dir } else { final_move };
    if w.player.dash_active_timer > 0.0 { w.player.dash_active_timer -= dt; }
    if move_vec.length() > 0.0 {
        let nx = Vector3::new(w.player.pos.x + move_vec.x * current_speed * dt, 0.0, w.player.pos.z);
        if !check_wall_collision(nx, w.player.radius, &w.map) { w.player.pos.x = nx.x; }
        let nz = Vector3::new(w.player.pos.x, 0.0, w.player.pos.z + move_vec.z * current_speed * dt);
        if !check_wall_collision(nz, w.player.radius, &w.map) { w.player.pos.z = nz.z; }
    }

    let cd_mult = if w.player.ult_buff_timer > 0.0 { 0.5 } else { 1.0 };
    if (rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) || rl.is_key_down(KeyboardKey::KEY_SPACE)) && w.player.attack_timer <= 0.0 {
        w.player.attack_timer = w.player.attack_cooldown * cd_mult; w.player.swing_timer = 0.22;
        let forward = Vector3::new(w.player.rotation_y.sin(), 0.0, w.player.rotation_y.cos());
        if w.player.hero_class == HeroClass::Mage || w.player.hero_class == HeroClass::Ranger {
            let mut rng = rand::thread_rng();
            let is_crit = rng.gen_range(0..100) < w.player.crit_chance;
            let dmg = if is_crit { (w.player.damage as f32 * w.player.crit_mult) as i32 } else { w.player.damage };
            let speed = if w.player.hero_class == HeroClass::Ranger { 30.0 } else { 22.0 };
            let piercing = w.player.hero_class == HeroClass::Ranger;
            w.projectiles.push(Projectile { pos: vadd(vadd(w.player.pos, vscale(forward, 1.0)), Vector3::new(0.0,1.3,0.0)), vel: vscale(forward, speed), damage: dmg, is_crit, piercing, is_arrow: piercing, from_enemy: false, active: true, color: if is_crit { Color::YELLOW } else { class_col }, life: 1.25 });
        } else {
            let hit_center = vadd(w.player.pos, vscale(forward, 1.8));
            spawn_particles(&mut w.particles, Vector3::new(hit_center.x, 1.2, hit_center.z), class_col, 10, 5.0);
            let ar = w.player.attack_range;
            for e in &mut w.enemies {
                if !e.active { continue; }
                if hit_center.distance_to(e.pos) <= ar + e.radius * 0.5 {
                    let mut rng = rand::thread_rng();
                    let is_crit = rng.gen_range(0..100) < w.player.crit_chance;
                    let dmg = if is_crit { (w.player.damage as f32 * w.player.crit_mult) as i32 } else { w.player.damage };
                    e.hp -= dmg; e.hit_flash = 0.14; w.screen_shake = 0.16;
                    spawn_particles(&mut w.particles, Vector3::new(e.pos.x, 1.3, e.pos.z), Color::RED, 14, 6.0);
                    if e.enemy_type != EnemyType::Boss && e.enemy_type != EnemyType::Golem {
                        let kb = vadd(e.pos, vscale(forward, 1.4));
                        if !check_wall_collision(kb, e.radius, &w.map) { e.pos = kb; }
                    }
                    if e.hp <= 0 { kill_enemy(e, &mut w.particles, &mut w.texts, &mut w.player); }
                }
            }
        }
    }

    for proj in &mut w.projectiles {
        if !proj.active { continue; }
        proj.pos = vadd(proj.pos, vscale(proj.vel, dt)); proj.life -= dt;
        if proj.life <= 0.0 || check_wall_collision(proj.pos, 0.25, &w.map) { proj.active = false; spawn_particles(&mut w.particles, proj.pos, proj.color, 8, 4.0); continue; }
        if proj.from_enemy {
            let pp = Vector3::new(w.player.pos.x, 0.0, w.player.pos.z);
            if proj.pos.distance_to(pp) <= w.player.radius + 0.35 { proj.active = false; hurt_player(&mut w.player, &mut w.particles, &mut w.texts, &mut w.state, &mut w.screen_shake, proj.damage); }
        } else {
            for e in &mut w.enemies {
                if !e.active { continue; }
                let ep = Vector3::new(e.pos.x, 0.0, e.pos.z);
                if proj.pos.distance_to(ep) <= e.radius + 0.45 {
                    e.hp -= proj.damage; e.hit_flash = 0.14; if !proj.piercing { proj.active = false; }
                    w.screen_shake = 0.12;
                    spawn_particles(&mut w.particles, proj.pos, proj.color, 14, 6.0);
                    w.texts.push(FloatingText { pos: Vector3::new(e.pos.x, 2.8, e.pos.z), value: proj.damage, is_crit: proj.is_crit, color: if proj.is_crit { Color::YELLOW } else { proj.color }, life: 0.8 });
                    if e.hp <= 0 { kill_enemy(e, &mut w.particles, &mut w.texts, &mut w.player); }
                    if !proj.piercing { break; }
                }
            }
        }
    }

    let mut alive = 0;
    for e in &mut w.enemies {
        if !e.active { continue; }
        alive += 1;
        e.anim_time += dt * 2.5;
        if e.attack_timer > 0.0 { e.attack_timer -= dt; }
        if e.hit_flash > 0.0 { e.hit_flash -= dt; }
        if e.stun_timer > 0.0 { e.stun_timer -= dt; continue; }
        let dist = e.pos.distance_to(w.player.pos);
        if dist > 28.0 { continue; }
        let to_player = vnorm(vsub(w.player.pos, e.pos));
        e.rotation_y = to_player.x.atan2(to_player.z);

        match e.enemy_type {
            EnemyType::Archer => {
                if dist > 11.5 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 {
                    e.attack_timer = e.attack_cooldown;
                    w.projectiles.push(Projectile { pos: vadd(vadd(e.pos, vscale(to_player, 1.0)), Vector3::new(0.0,1.3,0.0)), vel: vscale(to_player, 15.0), damage: e.damage, is_crit: false, piercing: false, is_arrow: true, from_enemy: true, active: true, color: Color::ORANGE, life: 1.8 });
                }
            }
            EnemyType::Bomber => {
                if dist > 1.8 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else { e.active = false; spawn_particles(&mut w.particles, Vector3::new(e.pos.x, 1.2, e.pos.z), Color::RED, 38, 10.0); hurt_player(&mut w.player, &mut w.particles, &mut w.texts, &mut w.state, &mut w.screen_shake, e.damage); }
            }
            EnemyType::Boss => {
                e.special_timer -= dt;
                if e.special_timer <= 0.0 {
                    e.special_timer = 3.5;
                    for k in 0..12 { let ang = k as f32 * (2.0 * std::f32::consts::PI / 12.0) + e.anim_time; let dir = Vector3::new(ang.sin(), 0.0, ang.cos()); w.projectiles.push(Projectile { pos: vadd(vadd(e.pos, vscale(dir, 1.4)), Vector3::new(0.0,1.4,0.0)), vel: vscale(dir, 14.0), damage: e.damage, is_crit: false, piercing: false, is_arrow: false, from_enemy: true, active: true, color: Color::RED, life: 2.2 }); }
                }
                if dist > 2.4 {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 { e.attack_timer = e.attack_cooldown; hurt_player(&mut w.player, &mut w.particles, &mut w.texts, &mut w.state, &mut w.screen_shake, e.damage); }
            }
            _ => {
                let stop = e.radius + w.player.radius + 0.35;
                if dist > stop {
                    let nx = Vector3::new(e.pos.x + to_player.x * e.speed * dt, 0.0, e.pos.z); if !check_wall_collision(nx, e.radius, &w.map) { e.pos.x = nx.x; }
                    let nz = Vector3::new(e.pos.x, 0.0, e.pos.z + to_player.z * e.speed * dt); if !check_wall_collision(nz, e.radius, &w.map) { e.pos.z = nz.z; }
                } else if e.attack_timer <= 0.0 { e.attack_timer = e.attack_cooldown; hurt_player(&mut w.player, &mut w.particles, &mut w.texts, &mut w.state, &mut w.screen_shake, e.damage); }
            }
        }
    }

    if alive == 0 { roll_upgrades(&mut w.current_upgrades); w.state = GameState::UpgradeSelect; }

    w.particles.retain_mut(|pt| { pt.pos = vadd(pt.pos, vscale(pt.vel, dt)); pt.vel.y -= 14.0 * dt; pt.life -= dt; pt.life > 0.0 });
    w.texts.retain_mut(|t| { t.pos.y += 1.8 * dt; t.life -= dt; t.life > 0.0 });
}