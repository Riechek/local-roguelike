use crate::types::*;
use crate::dungeon::get_biome_theme;
use crate::combat::{get_class_color, get_class_name};
use raylib::prelude::*;

pub struct Renderer {
    pub floor_tex: Texture2D,
    pub wall_tex: Texture2D,
    pub wall_model: Model,
    pub floor_model: Model,
}

impl Renderer {
    pub fn new(rl: &mut RaylibHandle) -> Self {
        let floor_img = rl.gen_image_color(128, 128, Color::new(145, 150, 165, 255));
        let mut floor_tex = rl.load_texture_from_image(&floor_img);
        floor_tex.set_filter(rl, TextureFilter::BILINEAR);

        let wall_img = rl.gen_image_color(128, 128, Color::new(155, 160, 175, 255));
        let mut wall_tex = rl.load_texture_from_image(&wall_img);
        wall_tex.set_filter(rl, TextureFilter::BILINEAR);

        let wall_mesh = gen_mesh_cube(TILE_SIZE, 3.8, TILE_SIZE);
        let mut wall_model = rl.load_model_from_mesh(wall_mesh);
        wall_model.set_material_texture(rl, MaterialMapIndex::MATERIAL_MAP_DIFFUSE, wall_tex.clone());

        let floor_mesh = gen_mesh_plane(TILE_SIZE, TILE_SIZE, 1, 1);
        let mut floor_model = rl.load_model_from_mesh(floor_mesh);
        floor_model.set_material_texture(rl, MaterialMapIndex::MATERIAL_MAP_DIFFUSE, floor_tex.clone());

        Self { floor_tex, wall_tex, wall_model, floor_model }
    }
}

pub fn draw_game_world(d: &RaylibDrawHandle, r: &Renderer, w: &GameWorld, cam: Camera3D, cursor_world: Vector3) {
    let biome = get_biome_theme(w.floor_level);
    d.begin_mode_3d(cam, |d| {
        let px = (w.player.pos.x / TILE_SIZE) as i32;
        let pz = (w.player.pos.z / TILE_SIZE) as i32;
        let view_dist = 14;

        for z in (pz - view_dist).max(0)..(pz + view_dist).min(MAP_SIZE) {
            for x in (px - view_dist).max(0)..(px + view_dist).min(MAP_SIZE) {
                let tile = w.map[(z * MAP_SIZE + x) as usize];
                let t_pos = Vector3::new(x as f32 * TILE_SIZE, 0.0, z as f32 * TILE_SIZE);
                if tile == 1 { d.draw_model(&r.wall_model, Vector3::new(t_pos.x, 1.9, t_pos.z), 1.0, biome.wall_tint); } 
                else if tile == 2 { d.draw_model(&r.floor_model, t_pos, 1.0, biome.floor_tint); }
            }
        }

        let aim_col = get_class_color(w.player.hero_class);
        d.draw_cylinder_wires(Vector3::new(cursor_world.x, 0.05, cursor_world.z), 0.65, 0.65, 0.01, 6, aim_col);
        d.draw_line_3d(w.player.pos, Vector3::new(cursor_world.x, 0.08, cursor_world.z), aim_col.fade(0.28));

        let p = &w.player;
        let hover = (p.anim_time * 2.0).sin() * 0.07;
        d.draw_cylinder(Vector3::new(p.pos.x, 0.2, p.pos.z), 0.56, 0.40, 1.42, 18, Color::new(55, 65, 92, 255));
        d.draw_sphere(Vector3::new(p.pos.x, 1.96 + hover, p.pos.z), 0.42, Color::new(225, 230, 240, 255));
        
        for e in &w.enemies {
            if !e.active { continue; }
            let c = if e.hit_flash > 0.0 { Color::WHITE } else { Color::RED };
            d.draw_sphere(Vector3::new(e.pos.x, 1.0, e.pos.z), e.radius, c);
        }

        for proj in &w.projectiles { if proj.active { d.draw_sphere(proj.pos, 0.34, proj.color); } }
        for pt in &w.particles { d.draw_sphere(pt.pos, pt.size * 0.75, pt.color); }
    });
}

pub fn draw_game_ui(d: &RaylibDrawHandle, w: &GameWorld, cam: Camera3D) {
    let sw = d.get_screen_width() as i32;
    let sh = d.get_screen_height() as i32;

    if w.state == GameState::ClassSelect {
        d.draw_rectangle_gradient_v(0, 0, sw, sh, Color::new(14, 16, 28, 255), Color::new(6, 6, 12, 255));
        d.draw_text("SHADOW DUNGEON", sw / 2 - 195, 42, 42, Color::GOLD);
        d.draw_text("CHOOSE YOUR HERO CLASS", sw / 2 - 155, 92, 22, Color::LIGHTGRAY);
        let classes = [("[1] PALADIN", "HP 165 | DMG 35", "Wide Greatsword", "Ult [F]: Holy Nova", Color::GOLD), ("[2] ARCANIST", "HP 100 | DMG 28", "Ranged Magic Orbs", "Ult [F]: 9-Orb Fan", Color::SKYBLUE), ("[3] SHADOW", "HP 110 | DMG 25", "40% Crit Chance", "Ult [F]: Blade Ring", Color::VIOLET), ("[4] RANGER", "HP 115 | DMG 26", "Piercing Arrows", "Ult [F]: Arrow Rain", Color::LIME), ("[5] BERSERKER", "HP 145 | DMG 44", "Heavy Battleaxe", "Ult [F]: Blood Rage", Color::ORANGE)];
        let card_w = 225; let gap = 18; let start_x = sw / 2 - (card_w * 5 + gap * 4) / 2;
        for (i, (title, stats, line1, line2, col)) in classes.iter().enumerate() {
            let cx = start_x + i as i32 * (card_w + gap);
            d.draw_rectangle_gradient_v(cx, 155, card_w, 350, Color::new(26, 30, 48, 255), Color::new(14, 16, 26, 255));
            d.draw_rectangle_lines(cx, 155, card_w, 350, *col);
            d.draw_text(title, cx + 22, 185, 22, *col);
            d.draw_text(stats, cx + 22, 235, 18, Color::WHITE);
            d.draw_text(line1, cx + 22, 290, 16, Color::LIGHTGRAY);
            d.draw_text(line2, cx + 22, 330, 16, *col);
        }
        d.draw_text("Press [1] - [5] to enter the Dungeon", sw / 2 - 205, 555, 22, Color::GOLD);
        return;
    }

    let hp_ratio = w.player.hp as f32 / w.player.max_hp as f32;
    let aim_col = get_class_color(w.player.hero_class);
    d.draw_rectangle_gradient_v(20, 20, 350, 162, Color::new(16, 18, 30, 230), Color::new(10, 12, 20, 230));
    d.draw_rectangle_lines(20, 20, 350, 162, aim_col.fade(0.85));
    
    let biome = get_biome_theme(w.floor_level);
    d.draw_text(&format!("FLOOR {}  |  {}", w.floor_level, biome.name), 36, 28, 16, biome.light_color);
    d.draw_text(get_class_name(w.player.hero_class), 36, 48, 20, aim_col);
    
    d.draw_rectangle(36, 76, 316, 20, Color::new(25, 25, 35, 255));
    d.draw_rectangle(36, 76, (316.0 * hp_ratio) as i32, 20, Color::LIME);
    d.draw_text(&format!("HP  {} / {}", w.player.hp, w.player.max_hp), 44, 78, 15, Color::BLACK);
    
    let dash_ready = 1.0 - (w.player.dash_timer / w.player.dash_cooldown).clamp(0.0, 1.0);
    d.draw_rectangle(36, 104, 152, 10, Color::DARKGRAY);
    d.draw_rectangle(36, 104, (152.0 * dash_ready) as i32, 10, Color::SKYBLUE);
    d.draw_text("DASH [SHIFT]", 36, 118, 12, Color::LIGHTGRAY);
    
    let ult_ready = 1.0 - (w.player.ult_timer / w.player.ult_cooldown).clamp(0.0, 1.0);
    d.draw_rectangle(200, 104, 152, 10, Color::DARKGRAY);
    d.draw_rectangle(200, 104, (152.0 * ult_ready) as i32, 10, Color::GOLD);
    d.draw_text(if ult_ready >= 1.0 { "ULT READY [F]" } else { "ULTIMATE [F]" }, 200, 118, 12, if ult_ready >= 1.0 { Color::GOLD } else { Color::LIGHTGRAY });
    d.draw_text(&format!("DMG: {}  |  ARM: {}  |  CRIT: {}%", w.player.damage, w.player.armor, w.player.crit_chance), 36, 148, 13, Color::WHITE);

    for t in &w.texts {
        let sp = d.get_world_to_screen(t.pos, cam);
        let val_str = if t.is_crit { format!("{}!", t.value) } else { format!("{:+}", t.value) };
        let size = if t.is_crit { 27 } else { 20 };
        let col = if t.is_crit { Color::YELLOW } else { t.color };
        d.draw_text(&val_str, sp.x as i32 - 12, sp.y as i32, size, col);
    }

    d.draw_text("WASD: Move | LMB: Attack | Shift: Dash | F: Ult | Q/E: Rotate", 20, sh - 28, 16, Color::LIGHTGRAY);

    if w.state == GameState::UpgradeSelect {
        d.draw_rectangle(0, 0, sw, sh, Color::new(4, 6, 12, 215));
        d.draw_text("FLOOR CLEARED! CHOOSE A BLESSING:", sw / 2 - 265, 105, 30, Color::GOLD);
        let card_w = 290; let gap = 28; let start_x = sw / 2 - (card_w * 3 + gap * 2) / 2;
        for (i, up) in w.current_upgrades.iter().enumerate() {
            let cx = start_x + i as i32 * (card_w + gap);
            d.draw_rectangle_gradient_v(cx, 195, card_w, 260, Color::new(26, 30, 48, 255), Color::new(14, 16, 26, 255));
            d.draw_rectangle_lines(cx, 195, card_w, 260, up.color);
            d.draw_text(&format!("[{}]", i + 1), cx + 128, 220, 28, up.color);
            d.draw_text(&up.title, cx + 22, 275, 20, up.color);
            d.draw_text(&up.desc, cx + 22, 325, 17, Color::WHITE);
        }
    } else if w.state == GameState::GameOver {
        d.draw_rectangle(0, 0, sw, sh, Color::new(60, 0, 8, 205));
        d.draw_text("YOU DIED", sw / 2 - 110, sh / 2 - 60, 48, Color::WHITE);
        d.draw_text(&format!("Reached Floor: {}", w.floor_level), sw / 2 - 105, sh / 2 + 5, 24, Color::LIGHTGRAY);
        d.draw_text("Press [R] to Choose Class & Restart", sw / 2 - 195, sh / 2 + 50, 24, Color::GOLD);
    }
}