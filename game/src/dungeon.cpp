#include "dungeon.h"
#include <cstdlib>
#include <cmath>

struct RoomRect {
    int x, z, w, h;
    int cx() const { return x + w / 2; }
    int cz() const { return z + h / 2; }
};

BiomeTheme GetBiomeTheme(int floorLevel) {
    int stage = ((floorLevel - 1) / 3) % 4;
    if (stage == 0) {
        return { "ANCIENT CRYPT", { 135, 140, 165, 255 }, { 190, 195, 210, 255 }, { 255, 215, 165, 255 }, { 12, 13, 22, 255 } };
    } else if (stage == 1) {
        return { "INFERNAL CATACOMBS", { 175, 85, 75, 255 }, { 145, 95, 90, 255 }, { 255, 150, 90, 255 }, { 26, 10, 10, 255 } };
    } else if (stage == 2) {
        return { "FROST CITADEL", { 120, 175, 220, 255 }, { 165, 205, 235, 255 }, { 165, 220, 255, 255 }, { 10, 18, 30, 255 } };
    }
    return { "VOID SANCTUM", { 145, 105, 190, 255 }, { 130, 110, 160, 255 }, { 215, 155, 255, 255 }, { 16, 10, 26, 255 } };
}

static void CarveHCorridor(VEC(int)& map, int x1, int x2, int z) {
    int start = (x1 < x2) ? x1 : x2;
    int end = (x1 > x2) ? x1 : x2;
    for (int x = start; x <= end; x++) {
        for (int dz = -1; dz <= 1; dz++) {
            int nz = z + dz;
            if (nz > 1 && nz < MAP_SIZE - 2 && x > 1 && x < MAP_SIZE - 2) {
                map.at(nz * MAP_SIZE + x) = 2;
            }
        }
    }
}

static void CarveVCorridor(VEC(int)& map, int z1, int z2, int x) {
    int start = (z1 < z2) ? z1 : z2;
    int end = (z1 > z2) ? z1 : z2;
    for (int z = start; z <= end; z++) {
        for (int dx = -1; dx <= 1; dx++) {
            int nx = x + dx;
            if (z > 1 && z < MAP_SIZE - 2 && nx > 1 && nx < MAP_SIZE - 2) {
                map.at(z * MAP_SIZE + nx) = 2;
            }
        }
    }
}

static Enemy CreateEnemy(EnemyType type, Vector3 pos, int floorLevel) {
    Enemy e;
    e.type = type;
    e.pos = pos;
    e.active = true;

    if (type == ENEMY_PHANTOM) {
        e.maxHp = 45 + floorLevel * 18;
        e.damage = 9 + floorLevel * 3;
        e.speed = 5.8f + fminf(2.5f, floorLevel * 0.2f);
        e.radius = 0.75f;
        e.scale = 1.0f;
    } else if (type == ENEMY_ARCHER) {
        e.maxHp = 38 + floorLevel * 14;
        e.damage = 11 + floorLevel * 3;
        e.speed = 4.6f;
        e.attackCooldown = 1.8f;
        e.radius = 0.75f;
        e.scale = 0.95f;
    } else if (type == ENEMY_BOMBER) {
        e.maxHp = 28 + floorLevel * 10;
        e.damage = 22 + floorLevel * 5;
        e.speed = 8.4f;
        e.radius = 0.65f;
        e.scale = 0.85f;
    } else if (type == ENEMY_GOLEM) {
        e.maxHp = 110 + floorLevel * 38;
        e.damage = 16 + floorLevel * 4;
        e.speed = 3.4f;
        e.attackCooldown = 1.5f;
        e.radius = 1.05f;
        e.scale = 1.35f;
    } else if (type == ENEMY_BOSS) {
        e.maxHp = 380 + floorLevel * 95;
        e.damage = 20 + floorLevel * 4;
        e.speed = 4.8f;
        e.attackCooldown = 1.2f;
        e.specialTimer = 3.2f;
        e.radius = 1.45f;
        e.scale = 1.85f;
    }
    e.hp = e.maxHp;
    return e;
}

void GenerateDungeonFloor(GameWorld& w) {
    w.enemies.clear();
    w.projectiles.clear();
    w.map.assign(MAP_SIZE * MAP_SIZE, 0);

    VEC(RoomRect) rooms;
    bool isBossFloor = (w.floorLevel % 5 == 0);
    int targetRooms = isBossFloor ? 2 : (5 + (w.floorLevel % 3));

    for (int attempt = 0; attempt < 80 && (int)rooms.size() < targetRooms; attempt++) {
        RoomRect r;
        if (isBossFloor && rooms.size() == 1) {
            r.w = 13; r.h = 13;
        } else {
            r.w = 6 + rand() % 5;
            r.h = 6 + rand() % 5;
        }
        r.x = 3 + rand() % (MAP_SIZE - r.w - 6);
        r.z = 3 + rand() % (MAP_SIZE - r.h - 6);

        bool overlap = false;
        for (const auto& other : rooms) {
            if (r.x - 2 < other.x + other.w && r.x + r.w + 2 > other.x &&
                r.z - 2 < other.z + other.h && r.z + r.h + 2 > other.z) {
                overlap = true;
                break;
            }
        }
        if (overlap) continue;

        for (int z = r.z; z < r.z + r.h; z++) {
            for (int x = r.x; x < r.x + r.w; x++) {
                w.map.at(z * MAP_SIZE + x) = 2;
            }
        }

        if (!rooms.empty()) {
            RoomRect prev = rooms.back();
            if (rand() % 2 == 0) {
                CarveHCorridor(w.map, prev.cx(), r.cx(), prev.cz());
                CarveVCorridor(w.map, prev.cz(), r.cz(), r.cx());
            } else {
                CarveVCorridor(w.map, prev.cz(), r.cz(), prev.cx());
                CarveHCorridor(w.map, prev.cx(), r.cx(), r.cz());
            }
        }
        rooms.push_back(r);
    }

    // Ставим стены (1) вокруг всех тайлов пола (2)
    for (int z = 1; z < MAP_SIZE - 1; z++) {
        for (int x = 1; x < MAP_SIZE - 1; x++) {
            if (w.map.at(z * MAP_SIZE + x) == 0) {
                bool nearFloor = false;
                for (int dz = -1; dz <= 1; dz++) {
                    for (int dx = -1; dx <= 1; dx++) {
                        if (w.map.at((z + dz) * MAP_SIZE + (x + dx)) == 2) nearFloor = true;
                    }
                }
                if (nearFloor) w.map.at(z * MAP_SIZE + x) = 1;
            }
        }
    }

    // Игрок появляется в первой комнате
    RoomRect startRoom = rooms.at(0);
    w.player.pos = { startRoom.cx() * TILE_SIZE, 0.0f, startRoom.cz() * TILE_SIZE };

    if (isBossFloor && rooms.size() >= 2) {
        RoomRect bossRoom = rooms.back();
        w.enemies.push_back(CreateEnemy(ENEMY_BOSS, { bossRoom.cx() * TILE_SIZE, 0.0f, bossRoom.cz() * TILE_SIZE }, w.floorLevel));
        w.enemies.push_back(CreateEnemy(ENEMY_ARCHER, { (bossRoom.x + 2) * TILE_SIZE, 0.0f, (bossRoom.z + 2) * TILE_SIZE }, w.floorLevel));
        w.enemies.push_back(CreateEnemy(ENEMY_ARCHER, { (bossRoom.x + bossRoom.w - 3) * TILE_SIZE, 0.0f, (bossRoom.z + 2) * TILE_SIZE }, w.floorLevel));
    } else {
        for (size_t i = 1; i < rooms.size(); i++) {
            RoomRect rm = rooms.at(i);
            int count = 2 + rand() % 3 + (w.floorLevel / 3);
            for (int k = 0; k < count; k++) {
                int ex = rm.x + 1 + rand() % (rm.w - 2);
                int ez = rm.z + 1 + rand() % (rm.h - 2);
                int roll = rand() % 100;
                EnemyType t = ENEMY_PHANTOM;
                if (roll < 35) t = ENEMY_PHANTOM;
                else if (roll < 62) t = ENEMY_ARCHER;
                else if (roll < 82) t = ENEMY_BOMBER;
                else t = ENEMY_GOLEM;

                w.enemies.push_back(CreateEnemy(t, { ex * TILE_SIZE, 0.0f, ez * TILE_SIZE }, w.floorLevel));
            }
        }
    }
}

bool CheckWallCollision(Vector3 pos, float radius, const VEC(int)& map) {
    int minX = (int)((pos.x - radius + TILE_SIZE / 2) / TILE_SIZE);
    int maxX = (int)((pos.x + radius + TILE_SIZE / 2) / TILE_SIZE);
    int minZ = (int)((pos.z - radius + TILE_SIZE / 2) / TILE_SIZE);
    int maxZ = (int)((pos.z + radius + TILE_SIZE / 2) / TILE_SIZE);

    for (int z = minZ; z <= maxZ; z++) {
        for (int x = minX; x <= maxX; x++) {
            if (x >= 0 && x < MAP_SIZE && z >= 0 && z < MAP_SIZE) {
                int tile = map.at(z * MAP_SIZE + x);
                if (tile == 1 || tile == 0) {
                    float closestX = Clamp(pos.x, x * TILE_SIZE - TILE_SIZE / 2, x * TILE_SIZE + TILE_SIZE / 2);
                    float closestZ = Clamp(pos.z, z * TILE_SIZE - TILE_SIZE / 2, z * TILE_SIZE + TILE_SIZE / 2);
                    float dx = pos.x - closestX, dz = pos.z - closestZ;
                    if ((dx * dx + dz * dz) < (radius * radius)) return true;
                }
            }
        }
    }
    return false;
}
