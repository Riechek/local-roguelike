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
    let renderer = Renderer::new(&mut rl);
    let mut world = GameWorld::new();
    world.floor_level = 1;
    world.state = GameState::ClassSelect;

    let mut camera = Camera3D::new(
        Vector3::new(0.0, 17.0, 16.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        45.0,
        CameraProjection::CAMERA_PERSPECTIVE,
    );
    let mut cam_angle = 0.0f32;
    let mut cursor_world_pos = Vector3::zero();

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.05);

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

            let mouse_ray = rl.get_screen_to_world_ray(rl.get_mouse_position(), camera);
            if mouse_ray.direction.y.abs() > 0.001 {
                let t = -mouse_ray.position.y / mouse_ray.direction.y;
                if t > 0.0 { cursor_world_pos = mouse_ray.position + mouse_ray.direction * t; }
            }
            update_game_world(&mut rl, &mut world, dt, cam_angle, cursor_world_pos);
        } else if world.state == GameState::UpgradeSelect {
            let mut chosen_idx = -1;
            if rl.is_key_pressed(KeyboardKey::KEY_ONE) { chosen_idx = 0; }
            if rl.is_key_pressed(KeyboardKey::KEY_TWO) { chosen_idx = 1; }
            if rl.is_key_pressed(KeyboardKey::KEY_THREE) { chosen_idx = 2; }

            if chosen_idx != -1 {
                if let Some(upgrade) = world.current_upgrades.get(chosen_idx as usize) {
                    apply_upgrade(&mut world.player, upgrade.id);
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
            let shake_x = (rand::random::<f32>() * 2.0 - 1.0) * world.screen_shake;
            let shake_y = (rand::random::<f32>() * 2.0 - 1.0) * world.screen_shake;
            camera.position.x += shake_x;
            camera.position.y += shake_y;
        }

        let biome = get_biome_theme(world.floor_level);
        let d = thread.begin_drawing(&mut rl);
        d.clear_background(biome.fog_color);

        if world.state != GameState::ClassSelect {
            draw_game_world(&d, &renderer, &world, camera, cursor_world_pos);
        }
        draw_game_ui(&d, &world, camera);
    }
}