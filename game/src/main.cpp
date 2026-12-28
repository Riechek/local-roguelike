#include "types.h"
#include "dungeon.h"
#include "combat.h"
#include "render.h"
#include <cstdlib>
#include <ctime>
#include <cmath>

int main() {
    srand((unsigned int)time(NULL));
    SetConfigFlags(FLAG_MSAA_4X_HINT | FLAG_WINDOW_RESIZABLE);
    InitWindow(1280, 720, "3D Shadow Dungeon - Biomes, Rooms & Bosses");
    SetTargetFPS(60);

    Renderer renderer;
    InitRenderer(renderer);

    GameWorld world;
    world.floorLevel = 1;
    world.state = CLASS_SELECT;

    Camera3D camera = { 0 };
    camera.up = { 0.0f, 1.0f, 0.0f };
    camera.fovy = 45.0f;
    camera.projection = CAMERA_PERSPECTIVE;
    float camAngle = 0.0f;
    Vector3 cursorWorldPos = { 0 };

    while (!WindowShouldClose()) {
        float dt = GetFrameTime();
        if (dt > 0.05f) dt = 0.05f;

        if (world.state == CLASS_SELECT) {
            HeroClass chosen = CLASS_WARRIOR;
            bool picked = false;
            if (IsKeyPressed(KEY_ONE))   { chosen = CLASS_WARRIOR;   picked = true; }
            if (IsKeyPressed(KEY_TWO))   { chosen = CLASS_MAGE;      picked = true; }
            if (IsKeyPressed(KEY_THREE)) { chosen = CLASS_ASSASSIN;  picked = true; }
            if (IsKeyPressed(KEY_FOUR))  { chosen = CLASS_RANGER;    picked = true; }
            if (IsKeyPressed(KEY_FIVE))  { chosen = CLASS_BERSERKER; picked = true; }

            if (picked) {
                InitPlayerClass(world.player, chosen);
                GenerateDungeonFloor(world);
                world.state = PLAYING;
            }
        }
        else if (world.state == PLAYING) {
            if (IsKeyDown(KEY_Q)) camAngle -= 2.2f * dt;
            if (IsKeyDown(KEY_E)) camAngle += 2.2f * dt;

            camera.position = {
                world.player.pos.x + sinf(camAngle) * 16.0f,
                world.player.pos.y + 17.0f,
                world.player.pos.z + cosf(camAngle) * 16.0f
            };
            camera.target = { world.player.pos.x, world.player.pos.y + 1.0f, world.player.pos.z };

            Ray mouseRay = GetScreenToWorldRay(GetMousePosition(), camera);
            if (fabsf(mouseRay.direction.y) > 0.001f) {
                float t = -mouseRay.position.y / mouseRay.direction.y;
                if (t > 0.0f) {
                    cursorWorldPos = Vector3Add(mouseRay.position, Vector3Scale(mouseRay.direction, t));
                }
            }

            UpdateGameWorld(world, dt, camAngle, cursorWorldPos);
        }
        else if (world.state == UPGRADE_SELECT) {
            int chosenIdx = -1;
            if (IsKeyPressed(KEY_ONE))   chosenIdx = 0;
            if (IsKeyPressed(KEY_TWO))   chosenIdx = 1;
            if (IsKeyPressed(KEY_THREE)) chosenIdx = 2;

            if (chosenIdx != -1) {
                ApplyUpgrade(world.player, world.currentUpgrades.at(chosenIdx).id);
                world.floorLevel++;
                GenerateDungeonFloor(world);
                world.state = PLAYING;
            }
        }
        else if (world.state == GAME_OVER && IsKeyPressed(KEY_R)) {
            world.floorLevel = 1;
            world.particles.clear();
            world.texts.clear();
            world.state = CLASS_SELECT;
        }

        if (world.screenShake > 0) {
            camera.position.x += ((rand() % 100) / 50.0f - 1.0f) * world.screenShake;
            camera.position.y += ((rand() % 100) / 50.0f - 1.0f) * world.screenShake;
        }

        BiomeTheme biome = GetBiomeTheme(world.floorLevel);
        BeginDrawing();
        ClearBackground(biome.fogColor);

        if (world.state != CLASS_SELECT) {
            DrawGameWorld(renderer, world, camera, cursorWorldPos);
        }
        DrawGameUI(world, camera);

        EndDrawing();
    }

    UnloadRenderer(renderer);
    CloseWindow();
    return 0;
}