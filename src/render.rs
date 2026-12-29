use crate::types::*;
use crate::dungeon::get_biome_theme;
use crate::combat::{get_class_color, get_class_name};
use raylib::prelude::*;

pub fn draw_game_world(d: &mut RaylibDrawHandle, w: &GameWorld, cam: Camera3D, cursor_world: Vector3, time: f32) {
    let biome = get_biome_theme(w.floor_level);
    let mut m = d.begin_mode3D(cam);
    
    let px = (w.player.pos.x / TILE_SIZE) as i32;
    let pz = (w.player.pos.z / TILE_SIZE) as i32;
    let view = 14;
    
    for z in (pz - view).max(0)..(pz + view).min(MAP_SIZE) {
        for x in (px - view).max(0)..(px + view).min(MAP_SIZE) {
            let tile = w.map[(z * MAP_SIZE + x) as usize];
            let cx = x as f32 * TILE_SIZE;
            let cz = z as f32 * TILE_SIZE;
            
            if tile == 1 {
                m.draw_cube(Vector3::new(cx, 1.9, cz), TILE_SIZE, 3.8, TILE_SIZE, biome.wall_tint);
                let trim_color = Color::new(
                    (biome.wall_tint.r as f32 * 1.25).min(255.0) as u8,
                    (biome.wall_tint.g as f32 * 1.25).min(255.0) as u8,
                    (biome.wall_tint.b as f32 * 1.25).min(255.0) as u8,
                    255
                );
                m.draw_cube(Vector3::new(cx, 3.85, cz), TILE_SIZE + 0.22, 0.35, TILE_SIZE + 0.22, trim_color);
                if (x * 7 + z * 13) % 11 == 0 {
                    m.draw_cylinder(Vector3::new(cx, 0.0, cz), 0.55, 0.4, 0.6, 8, Color::DARKGRAY);
                    let flame_scale = 0.25 + 0.06 * (time * 15.0 + x as f32).sin();
                    m.draw_sphere(Vector3::new(cx, 4.15, cz), flame_scale, biome.light_color);
                }
            } else if tile == 2 {
                m.draw_cube(Vector3::new(cx, -0.03, cz), TILE_SIZE, 0.06, TILE_SIZE, biome.floor_tint);
            }
        }
    }
    
    let aim_col = get_class_color(w.player.hero_class);
    let aim_rad = if w.player.hero_class == HeroClass::Ranger { 1.25 } else { 0.65 };
    m.draw_cylinder_wires(Vector3::new(cursor_world.x, 0.05, cursor_world.z), aim_rad, aim_rad, 0.01, 6, aim_col);
    m.draw_line_3D(w.player.pos, Vector3::new(cursor_world.x, 0.08, cursor_world.z), aim_col.alpha(0.28));
    
    // Рисуем героя
    let p = &w.player;
    let hover = (p.anim_time * 2.0).sin() * 0.07;
    let aura = if p.ult_buff_timer > 0.0 { Color::RED } else { aim_col };
    let pulse = 0.92 + 0.08 * (p.anim_time * 5.0).sin();
    m.draw_cylinder_wires(Vector3::new(p.pos.x, 0.04, p.pos.z), 0.95 * pulse, 0.95 * pulse, 0.01, 24, aura.alpha(0.85));
    m.draw_cylinder_wires(Vector3::new(p.pos.x, 0.03, p.pos.z), 0.65, 0.65, 0.01, 16, Color::WHITE.alpha(0.45));
    
    match p.hero_class {
        HeroClass::Warrior => {
            m.draw_cylinder(Vector3::new(p.pos.x, 0.2, p.pos.z), 0.56, 0.40, 1.42, 18, Color::new(55, 65, 92, 255));
            m.draw_cylinder(Vector3::new(p.pos.x, 0.85 + hover, p.pos.z), 0.48, 0.48, 0.18, 16, Color::GOLD);
            m.draw_sphere(Vector3::new(p.pos.x, 1.96 + hover, p.pos.z), 0.42, Color::new(225, 230, 240, 255));
            m.draw_cube(Vector3::new(p.pos.x, 1.98 + hover, p.pos.z + 0.36), 0.48, 0.12, 0.14, Color::SKYBLUE);
            m.draw_cylinder(Vector3::new(p.pos.x, 2.28 + hover, p.pos.z), 0.04, 0.26, 0.38, 12, Color::GOLD);
            m.draw_cylinder(Vector3::new(p.pos.x - 0.78, 1.18 + hover, p.pos.z + 0.25), 0.48, 0.48, 0.10, 18, Color::new(35, 80, 175, 255));
            m.draw_cylinder_wires(Vector3::new(p.pos.x - 0.78, 1.18 + hover, p.pos.z + 0.25), 0.50, 0.50, 0.12, 18, Color::GOLD);
            m.draw_cylinder(Vector3::new(p.pos.x + 0.76, 1.32 + hover, p.pos.z + 0.1), 0.07, 0.15, 2.0, 8, Color::RAYWHITE);
            m.draw_cylinder(Vector3::new(p.pos.x + 0.76, 1.32 + hover, p.pos.z + 0.12), 0.38, 0.38, 0.10, 8, Color::GOLD);
        }
        HeroClass::Mage => {
            m.draw_cylinder(Vector3::new(p.pos.x, 0.15 + hover, p.pos.z), 0.68, 0.30, 1.58, 18, Color::new(42, 32, 115, 255));
            m.draw_cylinder_wires(Vector3::new(p.pos.x, 0.18 + hover, p.pos.z), 0.70, 0.32, 1.58, 18, Color::SKYBLUE);
            m.draw_sphere(Vector3::new(p.pos.x, 1.96 + hover, p.pos.z), 0.38, Color::new(245, 210, 180, 255));
            m.draw_cylinder(Vector3::new(p.pos.x, 2.16 + hover, p.pos.z), 0.68, 0.68, 0.05, 18, Color::new(28, 22, 85, 255));
            let recoil = if p.swing_timer > 0.0 { ((1.0 - p.swing_timer / 0.22) * std::f32::consts::PI).sin() * 0.45 } else { 0.0 };
            m.draw_cylinder(Vector3::new(p.pos.x + 0.70, 0.3 + hover, p.pos.z + 0.3 + recoil), 0.06, 0.06, 2.15, 10, Color::new(120, 75, 40, 255));
            m.draw_sphere(Vector3::new(p.pos.x + 0.70, 2.55 + hover, p.pos.z + 0.3 + recoil), 0.25, Color::SKYBLUE);
            m.draw_sphere_wires(Vector3::new(p.pos.x + 0.70, 2.55 + hover, p.pos.z + 0.3 + recoil), 0.36, 8, 8, Color::WHITE);
        }
        HeroClass::Assassin => {
            m.draw_cylinder(Vector3::new(p.pos.x, 0.25, p.pos.z), 0.48, 0.34, 1.46, 16, Color::new(32, 26, 45, 255));
            m.draw_sphere(Vector3::new(p.pos.x, 1.92 + hover, p.pos.z), 0.38, Color::new(48, 36, 65, 255));
            m.draw_sphere(Vector3::new(p.pos.x - 0.14, 1.95 + hover, p.pos.z + 0.34), 0.06, Color::VIOLET);
            m.draw_sphere(Vector3::new(p.pos.x + 0.14, 1.95 + hover, p.pos.z + 0.34), 0.06, Color::VIOLET);
            let slash = if p.swing_timer > 0.0 { ((1.0 - p.swing_timer / 0.22) * std::f32::consts::PI).sin() * 0.95 } else { 0.0 };
            m.draw_cylinder(Vector3::new(p.pos.x - 0.62, 1.2 + hover, p.pos.z + 0.4 + slash), 0.03, 0.11, 1.15, 6, Color::VIOLET);
            m.draw_cylinder(Vector3::new(p.pos.x + 0.62, 1.2 + hover, p.pos.z + 0.4 + slash), 0.03, 0.11, 1.15, 6, Color::VIOLET);
        }
        HeroClass::Ranger => {
            m.draw_cylinder(Vector3::new(p.pos.x, 0.22, p.pos.z), 0.52, 0.38, 1.46, 16, Color::new(28, 85, 45, 255));
            m.draw_sphere(Vector3::new(p.pos.x, 1.92 + hover, p.pos.z), 0.38, Color::new(240, 205, 170, 255));
            m.draw_cylinder(Vector3::new(p.pos.x, 2.08 + hover, p.pos.z), 0.44, 0.36, 0.26, 16, Color::new(22, 68, 32, 255));
            m.draw_cylinder_wires(Vector3::new(p.pos.x, 1.35 + hover, p.pos.z + 0.68), 0.68, 0.68, 0.08, 14, Color::GOLD);
        }
        HeroClass::Berserker => {
            let skin = if p.ult_buff_timer > 0.0 { Color::RED } else { Color::new(195, 130, 100, 255) };
            m.draw_cylinder(Vector3::new(p.pos.x, 0.2, p.pos.z), 0.66, 0.48, 1.50, 16, Color::new(95, 28, 24, 255));
            m.draw_sphere(Vector3::new(p.pos.x, 1.98 + hover, p.pos.z), 0.44, skin);
            m.draw_sphere(Vector3::new(p.pos.x - 0.72, 1.6 + hover, p.pos.z), 0.34, Color::ORANGE);
            m.draw_sphere(Vector3::new(p.pos.x + 0.72, 1.6 + hover, p.pos.z), 0.34, Color::ORANGE);
            m.draw_cylinder(Vector3::new(p.pos.x + 0.82, 1.32 + hover, p.pos.z + 0.1), 0.07, 0.07, 2.05, 8, Color::DARKGRAY);
            m.draw_cube(Vector3::new(p.pos.x + 0.82, 1.32 + hover, p.pos.z + 1.70), 0.12, 1.0, 0.68, Color::ORANGE);
        }
    }
    
    // Рисуем врагов
    for e in &w.enemies {
        if !e.active { continue; }
        if e.enemy_type == EnemyType::Bomber && e.pos.distance_to(w.player.pos) < 6.0 {
            m.draw_cylinder_wires(Vector3::new(e.pos.x, 0.05, e.pos.z), 2.2, 2.2, 0.02, 20, Color::RED.alpha(0.7));
        }
        if e.enemy_type == EnemyType::Boss && e.special_timer < 1.0 {
            let warn_r = (1.0 - e.special_timer) * 6.5;
            m.draw_cylinder_wires(Vector3::new(e.pos.x, 0.06, e.pos.z), warn_r, warn_r, 0.02, 28, Color::ORANGE.alpha(0.85));
        }
        let float_y = if e.enemy_type == EnemyType::Golem || e.enemy_type == EnemyType::Boss { 0.05 } else { 0.25 + (e.anim_time * 3.0).sin() * 0.12 };
        let base_color = if e.hit_flash > 0.0 { Color::WHITE } else {
            match e.enemy_type {
                EnemyType::Phantom => Color::new(130, 20, 45, 255),
                EnemyType::Archer => Color::new(45, 95, 65, 255),
                EnemyType::Bomber => { if ((e.anim_time * 7.0) as i32) % 2 == 0 { Color::ORANGE } else { Color::RED } }
                EnemyType::Golem => Color::new(85, 90, 110, 255),
                EnemyType::Boss => Color::new(95, 15, 35, 255),
            }
        };
        match e.enemy_type {
            EnemyType::Phantom => {
                m.draw_cylinder(Vector3::new(e.pos.x, float_y, e.pos.z), 0.15, 0.55, 1.45, 12, base_color);
                m.draw_sphere(Vector3::new(e.pos.x, float_y + 1.8, e.pos.z), 0.36, Color::new(40, 15, 25, 255));
                m.draw_sphere(Vector3::new(e.pos.x - 0.14, float_y + 1.85, e.pos.z + 0.31), 0.07, Color::ORANGE);
                m.draw_sphere(Vector3::new(e.pos.x + 0.14, float_y + 1.85, e.pos.z + 0.31), 0.07, Color::ORANGE);
                let orbit = e.anim_time * 4.0;
                m.draw_sphere(Vector3::new(orbit.sin() * 0.75, float_y + 1.1, orbit.cos() * 0.75), 0.12, Color::RED);
            }
            EnemyType::Archer => {
                m.draw_cylinder(Vector3::new(e.pos.x, float_y, e.pos.z), 0.42, 0.32, 1.4, 12, base_color);
                m.draw_sphere(Vector3::new(e.pos.x, float_y + 1.75, e.pos.z), 0.34, Color::RAYWHITE);
                m.draw_cylinder_wires(Vector3::new(e.pos.x, float_y + 1.2, e.pos.z + 0.55), 0.55, 0.55, 0.06, 10, Color::GOLD);
            }
            EnemyType::Bomber => {
                m.draw_sphere(Vector3::new(e.pos.x, float_y + 0.85, e.pos.z), 0.65, base_color);
                m.draw_sphere_wires(Vector3::new(e.pos.x, float_y + 0.85, e.pos.z), 0.74, 10, 10, Color::YELLOW);
                m.draw_cylinder(Vector3::new(e.pos.x, float_y + 1.45, e.pos.z), 0.08, 0.08, 0.35, 8, Color::YELLOW);
            }
            EnemyType::Golem => {
                m.draw_cube(Vector3::new(e.pos.x, 1.0, e.pos.z), 1.35, 1.65, 0.95, base_color);
                m.draw_cube_wires(Vector3::new(e.pos.x, 1.0, e.pos.z), 1.38, 1.68, 0.98, Color::SKYBLUE);
                m.draw_cube(Vector3::new(e.pos.x, 2.05, e.pos.z), 0.75, 0.65, 0.75, Color::DARKGRAY);
                m.draw_sphere(Vector3::new(e.pos.x - 0.85, 1.2, e.pos.z + 0.1), 0.38, Color::GRAY);
                m.draw_sphere(Vector3::new(e.pos.x + 0.85, 1.2, e.pos.z + 0.1), 0.38, Color::GRAY);
            }
            EnemyType::Boss => {
                m.draw_cylinder(Vector3::new(e.pos.x, 0.1, e.pos.z), 0.75, 0.55, 1.8, 16, base_color);
                m.draw_cylinder_wires(Vector3::new(e.pos.x, 0.08, e.pos.z), 1.25, 1.25, 0.02, 24, Color::GOLD);
                m.draw_sphere(Vector3::new(e.pos.x, 2.25, e.pos.z), 0.52, Color::new(30, 10, 20, 255));
                m.draw_cylinder(Vector3::new(e.pos.x, 2.75, e.pos.z), 0.45, 0.55, 0.35, 8, Color::GOLD);
                m.draw_sphere(Vector3::new(e.pos.x - 0.95, 1.65, e.pos.z), 0.36, Color::GOLD);
                m.draw_sphere(Vector3::new(e.pos.x + 0.95, 1.65, e.pos.z), 0.36, Color::GOLD);
                m.draw_cylinder(Vector3::new(e.pos.x + 0.95, 0.4, e.pos.z + 0.45), 0.12, 0.12, 2.6, 10, Color::RED);
            }
        }
    }
    
    for proj in &w.projectiles {
        if !proj.active { continue; }
        if proj.is_arrow {
            m.draw_sphere(proj.pos, 0.22, proj.color);
            m.draw_sphere_wires(proj.pos, 0.30, 6, 6, Color::WHITE);
        } else {
            m.draw_sphere(proj.pos, 0.34, proj.color);
            m.draw_sphere_wires(proj.pos, 0.48, 8, 8, Color::WHITE);
        }
    }
    for pt in &w.particles { m.draw_sphere(pt.pos, pt.size * 0.75, pt.color); }
    
    for i in 0..65 {
        let phase = (i as f32 * 0.1) % 6.28;
        let mx = w.player.pos.x + (phase + time * 0.5).sin() * 18.0;
        let mz = w.player.pos.z + (phase * 1.3 + time * 0.4).cos() * 18.0;
        let my = 0.5 + (i as f32 * 0.1) % 6.0;
        m.draw_sphere(Vector3::new(mx, my, mz), 0.05, biome.light_color.alpha(0.55));
    }
    
    drop(m);
}

pub fn draw_game_ui(d: &mut RaylibDrawHandle, w: &GameWorld, cam: Camera3D, screen_texts: &[(f32, f32, String, Color, i32)]) {
    let sw = d.get_screen_width() as i32;
    let sh = d.get_screen_height() as i32;
    if w.state == GameState::ClassSelect {
        d.draw_rectangle_gradient_v(0, 0, sw, sh, Color::new(14,16,28,255), Color::new(6,6,12,255));
        d.draw_text("SHADOW DUNGEON", sw / 2 - 195, 42, 42, Color::GOLD);
        d.draw_text("CHOOSE YOUR HERO CLASS", sw / 2 - 155, 92, 22, Color::LIGHTGRAY);
        let classes = [
            ("[1] PALADIN","HP 165 | DMG 35","Wide Greatsword","Ult [F]: Holy Nova",Color::GOLD),
            ("[2] ARCANIST","HP 100 | DMG 28","Ranged Magic Orbs","Ult [F]: 9-Orb Fan",Color::SKYBLUE),
            ("[3] SHADOW","HP 110 | DMG 25","40% Crit Chance","Ult [F]: Blade Ring",Color::VIOLET),
            ("[4] RANGER","HP 115 | DMG 26","Piercing Arrows","Ult [F]: Arrow Rain",Color::LIME),
            ("[5] BERSERKER","HP 145 | DMG 44","Heavy Battleaxe","Ult [F]: Blood Rage",Color::ORANGE),
        ];
        let cw = 225; let gap = 18; let sx = sw / 2 - (cw * 5 + gap * 4) / 2;
        for (i, (t, st, l1, l2, col)) in classes.iter().enumerate() {
            let cx = sx + i as i32 * (cw + gap);
            d.draw_rectangle_gradient_v(cx, 155, cw, 350, Color::new(26,30,48,255), Color::new(14,16,26,255));
            d.draw_rectangle_lines(cx, 155, cw, 350, *col);
            d.draw_rectangle(cx, 155, cw, 6, *col);
            d.draw_text(t, cx + 22, 185, 22, *col);
            d.draw_text(st, cx + 22, 235, 18, Color::WHITE);
            d.draw_rectangle(cx + 22, 268, cw - 44, 1, col.alpha(0.4));
            d.draw_text(l1, cx + 22, 290, 16, Color::LIGHTGRAY);
            d.draw_text(l2, cx + 22, 330, 16, *col);
        }
        d.draw_text("Press [1] - [5] to enter the Dungeon", sw / 2 - 205, 555, 22, Color::GOLD);
        return;
    }
    let hp_ratio = w.player.hp as f32 / w.player.max_hp as f32;
    let vig_col = if hp_ratio < 0.3 { Color::RED.alpha(0.25) } else { Color::BLACK.alpha(0.35) };
    d.draw_rectangle_gradient_v(0, 0, sw, 65, vig_col, Color::BLANK);
    d.draw_rectangle_gradient_v(0, sh - 65, sw, 65, Color::BLANK, vig_col);
    let mut active_boss: Option<&Enemy> = None;
    for e in &w.enemies {
        if !e.active { continue; }
        if e.enemy_type == EnemyType::Boss { active_boss = Some(e); continue; }
        let sp = d.get_world_to_screen(Vector3::new(e.pos.x, 3.0 * e.scale, e.pos.z), cam);
        d.draw_rectangle(sp.x as i32 - 27, sp.y as i32 - 1, 54, 7, Color::BLACK);
        d.draw_rectangle(sp.x as i32 - 26, sp.y as i32, (52.0 * (e.hp as f32 / e.max_hp as f32)) as i32, 5, Color::RED);
    }
    for (sx, sy, txt, col, size) in screen_texts { d.draw_text(txt, *sx as i32 - 12, *sy as i32, *size, *col); }
    if let Some(boss) = active_boss {
        let bw = 540; let bx = sw / 2 - bw / 2;
        d.draw_rectangle_gradient_v(bx - 6, 18, bw + 12, 46, Color::new(25,12,22,235), Color::new(12,8,14,235));
        d.draw_rectangle_lines(bx - 6, 18, bw + 12, 46, Color::GOLD);
        d.draw_text("ABYSSAL OVERLORD", bx + 165, 23, 18, Color::GOLD);
        d.draw_rectangle(bx, 45, bw, 12, Color::DARKGRAY);
        d.draw_rectangle_gradient_h(bx, 45, (bw as f32 * (boss.hp as f32 / boss.max_hp as f32)) as i32, 12, Color::new(128,0,0,255), Color::RED);
    }
    let aim_col = get_class_color(w.player.hero_class);
    d.draw_rectangle_gradient_v(20, 20, 350, 162, Color::new(16,18,30,230), Color::new(10,12,20,230));
    d.draw_rectangle_lines(20, 20, 350, 162, aim_col.alpha(0.85));
    d.draw_rectangle(20, 20, 4, 162, aim_col);
    let biome = get_biome_theme(w.floor_level);
    d.draw_text(&format!("FLOOR {}  |  {}", w.floor_level, biome.name), 36, 28, 16, biome.light_color);
    d.draw_text(get_class_name(w.player.hero_class), 36, 48, 20, aim_col);
    d.draw_rectangle(36, 76, 316, 20, Color::new(25,25,35,255));
    d.draw_rectangle(36, 76, (316.0 * hp_ratio) as i32, 20, Color::LIME);
    d.draw_rectangle_lines(36, 76, 316, 20, Color::WHITE.alpha(0.3));
    d.draw_text(&format!("HP  {} / {}", w.player.hp, w.player.max_hp), 44, 78, 15, Color::BLACK);
    let dash_ready = 1.0 - (w.player.dash_timer / w.player.dash_cooldown).clamp(0.0, 1.0);
    d.draw_rectangle(36, 104, 152, 10, Color::DARKGRAY);
    d.draw_rectangle(36, 104, (152.0 * dash_ready) as i32, 10, Color::SKYBLUE);
    d.draw_text("DASH [SHIFT]", 36, 118, 12, Color::LIGHTGRAY);
    let ult_ready = 1.0 - (w.player.ult_timer / w.player.ult_cooldown).clamp(0.0, 1.0);
    d.draw_rectangle(200, 104, 152, 10, Color::DARKGRAY);
    d.draw_rectangle(200, 104, (152.0 * ult_ready) as i32, 10, Color::GOLD);
    d.draw_text(if ult_ready >= 1.0 { "ULT READY [F]" } else { "ULTIMATE [F]" }, 200, 118, 12, if ult_ready >= 1.0 { Color::GOLD } else { Color::LIGHTGRAY });
    d.draw_text(&format!("DMG: {}  |  ARM: {}  |  CRIT: {}%  |  VAMP: +{}", w.player.damage, w.player.armor, w.player.crit_chance, w.player.life_steal_on_kill), 36, 148, 13, Color::WHITE);
    draw_minimap(d, w, sw);
    d.draw_text("WASD: Move | LMB: Attack | Shift: Dash | F: Ult | Q/E: Rotate", 20, sh - 28, 16, Color::LIGHTGRAY);
    if w.state == GameState::UpgradeSelect {
        d.draw_rectangle(0, 0, sw, sh, Color::new(4,6,12,215));
        d.draw_text("FLOOR CLEARED! CHOOSE A BLESSING:", sw / 2 - 265, 105, 30, Color::GOLD);
        let cw = 290; let gap = 28; let sx = sw / 2 - (cw * 3 + gap * 2) / 2;
        for (i, up) in w.current_upgrades.iter().enumerate() {
            let cx = sx + i as i32 * (cw + gap);
            d.draw_rectangle_gradient_v(cx, 195, cw, 260, Color::new(26,30,48,255), Color::new(14,16,26,255));
            d.draw_rectangle_lines(cx, 195, cw, 260, up.color);
            d.draw_rectangle(cx, 195, cw, 6, up.color);
            d.draw_text(&format!("[{}]", i + 1), cx + 128, 220, 28, up.color);
            d.draw_text(&up.title, cx + 22, 275, 20, up.color);
            d.draw_text(&up.desc, cx + 22, 325, 17, Color::WHITE);
        }
    } else if w.state == GameState::GameOver {
        d.draw_rectangle(0, 0, sw, sh, Color::new(60,0,8,205));
        d.draw_text("YOU DIED", sw / 2 - 110, sh / 2 - 60, 48, Color::WHITE);
        d.draw_text(&format!("Reached Floor: {}", w.floor_level), sw / 2 - 105, sh / 2 + 5, 24, Color::LIGHTGRAY);
        d.draw_text("Press [R] to Choose Class & Restart", sw / 2 - 195, sh / 2 + 50, 24, Color::GOLD);
    }
}

fn draw_minimap(d: &mut RaylibDrawHandle, w: &GameWorld, sw: i32) {
    let cell = 3;
    let actual_size = cell * MAP_SIZE;
    let ox = sw - actual_size - 24;
    let oy = 24;
    d.draw_rectangle(ox - 6, oy - 6, actual_size + 12, actual_size + 12, Color::new(8,10,18,225));
    d.draw_rectangle_lines(ox - 6, oy - 6, actual_size + 12, actual_size + 12, Color::GOLD.alpha(0.8));
    for z in 0..MAP_SIZE { for x in 0..MAP_SIZE {
        let t = w.map[(z * MAP_SIZE + x) as usize];
        if t == 2 { d.draw_rectangle(ox + x * cell, oy + z * cell, cell, cell, Color::new(65,72,95,255)); }
    }}
    for e in &w.enemies {
        if !e.active { continue; }
        let ex = (e.pos.x / TILE_SIZE) as i32;
        let ez = (e.pos.z / TILE_SIZE) as i32;
        let ec = if e.enemy_type == EnemyType::Boss { Color::GOLD } else { Color::RED };
        let sz = if e.enemy_type == EnemyType::Boss { cell + 2 } else { cell };
        d.draw_rectangle(ox + ex * cell, oy + ez * cell, sz, sz, ec);
    }
    let px = (w.player.pos.x / TILE_SIZE) as i32;
    let pz = (w.player.pos.z / TILE_SIZE) as i32;
    d.draw_rectangle(ox + px * cell, oy + pz * cell, cell + 1, cell + 1, Color::LIME);
}