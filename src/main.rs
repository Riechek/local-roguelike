mod types;
mod dungeon;
mod combat;
mod render;

use raylib::prelude::*;
use types::*;
use dungeon::*;
use combat::*;
use render::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("3D Shadow Dungeon - Rust Edition")
        .msaa_4x()
        .resizable()
        .build();

    rl.set_target_fps(60);

    let mut world = GameWorld::new();
    world.state = GameState::ClassSelect;

    let mut camera = Camera3D::perspective(
        Vector3::new(0.0, 17.0, 16.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        45.0,
    );
    let mut cam_angle = 0.0f32;
    let mut cursor_world_pos = Vector3::zero();
    let start = std::time::Instant::now();

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.05);
        let time = start.elapsed().as_secs_f32();

        if world.state == GameState::ClassSelect {
            let mut chosen = HeroClass::Warrior;
            let mut picked = false;
            if rl.is_key_pressed(KeyboardKey::KEY_ONE) { chosen = HeroClass::Warrior; picked = true; }
            if rl.is_key_pressed(KeyboardKey::KEY_TWO) { chosen = HeroClass::Mage; picked = true; }
            if rl.is_key_pressed(KeyboardKey::KEY_THREE) { chosen = HeroClass::Assassin; picked = true; }
            if rl.is_key_pressed(KeyboardKey::KEY_FOUR) { chosen = HeroClass::Ranger; picked = true; }
            if rl.is_key_pressed(KeyboardKey::KEY_FIVE) { chosen = HeroClass::Berserker; picked = true; }
            if picked {
                init_player_class(&mut world.player, chosen);
                generate_dungeon_floor(&mut world);
                world.state = GameState::Playing;
            }
        } else if world.state == GameState::Playing {
            if rl.is_key_down(KeyboardKey::KEY_Q) { cam_angle -= 2.2 * dt; }
            if rl.is_key_down(KeyboardKey::KEY_E) { cam_angle += 2.2 * dt; }
            camera.position = Vector3::new(
                world.player.pos.x + cam_angle.sin() * 16.0,
                world.player.pos.y + 17.0,
                world.player.pos.z + cam_angle.cos() * 16.0,
            );
            camera.target = Vector3::new(world.player.pos.x, world.player.pos.y + 1.0, world.player.pos.z);
            let ray = rl.get_screen_to_world_ray(rl.get_mouse_position(), camera);
            if ray.direction.y.abs() > 0.001 {
                let t = -ray.position.y / ray.direction.y;
                if t > 0.0 { cursor_world_pos = vadd(ray.position, vscale(ray.direction, t)); }
            }
            update_game_world(&mut rl, &mut world, dt, cam_angle, cursor_world_pos);
        } else if world.state == GameState::UpgradeSelect {
            let mut idx: i32 = -1;
            if rl.is_key_pressed(KeyboardKey::KEY_ONE) { idx = 0; }
            if rl.is_key_pressed(KeyboardKey::KEY_TWO) { idx = 1; }
            if rl.is_key_pressed(KeyboardKey::KEY_THREE) { idx = 2; }
            if idx != -1 {
                if let Some(up) = world.current_upgrades.get(idx as usize) {
                    apply_upgrade(&mut world.player, up.id);
                }
                world.floor_level += 1;
                generate_dungeon_floor(&mut world);
                world.state = GameState::Playing;
            }
        } else if world.state == GameState::GameOver && rl.is_key_pressed(KeyboardKey::KEY_R) {
            world.floor_level = 1;
            world.particles.clear();
            world.texts.clear();
            world.state = GameState::ClassSelect;
        }

        if world.screen_shake > 0.0 {
            camera.position.x += (rand::random::<f32>() * 2.0 - 1.0) * world.screen_shake;
            camera.position.y += (rand::random::<f32>() * 2.0 - 1.0) * world.screen_shake;
        }

        let mut screen_texts: Vec<(f32, f32, String, Color, i32)> = Vec::new();
        for t in &world.texts {
            let sp = rl.get_world_to_screen(t.pos, camera);
            let txt = if t.is_crit { format!("{}!", t.value) } else { format!("{:+}", t.value) };
            let size = if t.is_crit { 27 } else { 20 };
            let col = if t.is_crit { Color::YELLOW } else { t.color };
            screen_texts.push((sp.x, sp.y, txt, col, size));
        }

        let biome = get_biome_theme(world.floor_level);
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(biome.fog_color);

        if world.state != GameState::ClassSelect {
            draw_game_world(&mut d, &world, camera, cursor_world_pos, time);
        }
        draw_game_ui(&mut d, &world, camera, &screen_texts);
    }
}