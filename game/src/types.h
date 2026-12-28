#pragma once
#include "raylib.h"
#include "raymath.h"
#include <vector>

#define VEC(T) std::vector<T>

const int MAP_SIZE = 44;
const float TILE_SIZE = 4.0f;

enum HeroClass {
    CLASS_WARRIOR,
    CLASS_MAGE,
    CLASS_ASSASSIN,
    CLASS_RANGER,
    CLASS_BERSERKER
};

enum EnemyType {
    ENEMY_PHANTOM,
    ENEMY_ARCHER,
    ENEMY_BOMBER,
    ENEMY_GOLEM,
    ENEMY_BOSS
};

enum GameState {
    CLASS_SELECT,
    PLAYING,
    UPGRADE_SELECT,
    GAME_OVER
};

struct BiomeTheme {
    const char* name;
    Color wallTint;
    Color floorTint;
    Color lightColor;
    Color fogColor;
};

struct UpgradeOption {
    int id;
    const char* title;
    const char* desc;
    Color color;
};

struct Player {
    HeroClass heroClass = CLASS_WARRIOR;
    Vector3 pos = { 0 };
    float radius = 0.75f;
    float speed = 10.5f;
    float rotationY = 0.0f;
    float animTime = 0.0f;

    int hp = 120;
    int maxHp = 120;
    int damage = 30;
    int critChance = 15;
    float critMult = 1.6f;
    int lifeStealOnKill = 0;
    int armor = 0;

    float attackRange = 3.8f;
    float attackCooldown = 0.45f;
    float attackTimer = 0.0f;
    float swingTimer = 0.0f;

    float dashCooldown = 1.2f;
    float dashTimer = 0.0f;
    float dashActiveTimer = 0.0f;
    Vector3 dashDir = { 0 };

    float ultCooldown = 7.0f;
    float ultTimer = 0.0f;
    float ultBuffTimer = 0.0f;
};

struct Projectile {
    Vector3 pos;
    Vector3 vel;
    int damage;
    bool isCrit;
    bool piercing;
    bool isArrow;
    bool fromEnemy;
    bool active;
    Color color;
    float life;
};

struct Enemy {
    EnemyType type = ENEMY_PHANTOM;
    Vector3 pos;
    float radius = 0.8f;
    float speed = 5.5f;
    float rotationY = 0.0f;
    float animTime = 0.0f;
    float scale = 1.0f;

    int hp;
    int maxHp;
    int damage;
    float attackCooldown = 1.1f;
    float attackTimer = 0.0f;
    float specialTimer = 3.0f;
    float hitFlash = 0.0f;
    float stunTimer = 0.0f;
    bool active = true;
};

struct Particle {
    Vector3 pos;
    Vector3 vel;
    Color color;
    float size;
    float life;
};

struct FloatingText {
    Vector3 pos;
    int value;
    bool isCrit;
    Color color;
    float life;
};

struct GameWorld {
    VEC(int) map;
    int floorLevel = 1;
    Player player;
    VEC(Enemy) enemies;
    VEC(Projectile) projectiles;
    VEC(Particle) particles;
    VEC(FloatingText) texts;
    VEC(UpgradeOption) currentUpgrades;
    GameState state = CLASS_SELECT;
    float screenShake = 0.0f;
};