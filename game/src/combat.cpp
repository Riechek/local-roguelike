#include "combat.h"
#include "dungeon.h"
#include <cmath>
#include <cstdlib>
#include <algorithm>

Color GetClassColor(HeroClass cls) {
    if (cls == CLASS_WARRIOR) return GOLD;
    if (cls == CLASS_MAGE) return SKYBLUE;
    if (cls == CLASS_ASSASSIN) return VIOLET;
    if (cls == CLASS_RANGER) return LIME;
    return ORANGE;
}

const char* GetClassName(HeroClass cls) {
    if (cls == CLASS_WARRIOR) return "PALADIN";
    if (cls == CLASS_MAGE) return "ARCANIST";
    if (cls == CLASS_ASSASSIN) return "SHADOW";
    if (cls == CLASS_RANGER) return "RANGER";
    return "BERSERKER";
}

void InitPlayerClass(Player& p, HeroClass cls) {
    p = Player();
    p.heroClass = cls;
    if (cls == CLASS_WARRIOR) {
        p.maxHp = 165; p.hp = 165; p.damage = 35; p.speed = 9.8f; p.armor = 3;
        p.attackRange = 4.2f; p.attackCooldown = 0.48f; p.critChance = 15; p.ultCooldown = 7.0f;
    } else if (cls == CLASS_MAGE) {
        p.maxHp = 100; p.hp = 100; p.damage = 28; p.speed = 10.4f;
        p.attackRange = 18.0f; p.attackCooldown = 0.36f; p.critChance = 20; p.ultCooldown = 6.5f;
    } else if (cls == CLASS_ASSASSIN) {
        p.maxHp = 110; p.hp = 110; p.damage = 25; p.speed = 13.0f;
        p.attackRange = 3.4f; p.attackCooldown = 0.24f; p.critChance = 40; p.dashCooldown = 0.85f; p.ultCooldown = 6.0f;
    } else if (cls == CLASS_RANGER) {
        p.maxHp = 115; p.hp = 115; p.damage = 26; p.speed = 11.5f;
        p.attackRange = 22.0f; p.attackCooldown = 0.30f; p.critChance = 28; p.ultCooldown = 6.5f;
    } else if (cls == CLASS_BERSERKER) {
        p.maxHp = 145; p.hp = 145; p.damage = 44; p.speed = 10.8f;
        p.attackRange = 4.0f; p.attackCooldown = 0.44f; p.critChance = 22; p.lifeStealOnKill = 8; p.ultCooldown = 8.0f;
    }
}

// 12 разных карточек улучшений
void RollUpgrades(VEC(UpgradeOption)& choices) {
    VEC(UpgradeOption) pool = {
        { 0,  "TITAN STRENGTH",    "+16 Attack Power",              GOLD },
        { 1,  "AEGIS VITALITY",    "+45 Max HP & Full Heal",        LIME },
        { 2,  "PHANTOM AGILITY",   "+1.6 Speed & Faster Dash",      SKYBLUE },
        { 3,  "DEADLY PRECISION",  "+12% Crit Chance & +0.3x Crit", YELLOW },
        { 4,  "VAMPIRIC EDGE",     "+6 HP Heal on Enemy Kill",      RED },
        { 5,  "HASTE MASTERY",     "-15% Attack & Ult Cooldown",    VIOLET },
        { 6,  "IRON FORTRESS",     "+4 Armor & +25 Max HP",         LIGHTGRAY },
        { 7,  "EXECUTIONER",       "+25 Attack Power (Glass)",      ORANGE },
        { 8,  "ARCANE OVERLOAD",   "-25% Ultimate Cooldown",        SKYBLUE },
        { 9,  "BLINK STEP",        "-25% Dash Cooldown & +1 Speed", VIOLET },
        { 10, "BLOODTHIRST",       "+10 HP on Kill & +8 Damage",    MAROON },
        { 11, "GRANDMASTER",       "+10 DMG, +20 HP, +8% Crit",     GOLD }
    };
    for (int i = (int)pool.size() - 1; i > 0; i--) {
        int j = rand() % (i + 1);
        std::swap(pool.at(i), pool.at(j));
    }
    choices = { pool.at(0), pool.at(1), pool.at(2) };
}

void ApplyUpgrade(Player& p, int id) {
    if (id == 0) p.damage += 16;
    else if (id == 1) { p.maxHp += 45; p.hp = p.maxHp; }
    else if (id == 2) { p.speed += 1.6f; p.dashCooldown = fmaxf(0.45f, p.dashCooldown * 0.85f); }
    else if (id == 3) { p.critChance = (int)fminf(85, p.critChance + 12); p.critMult += 0.3f; }
    else if (id == 4) { p.lifeStealOnKill += 6; p.hp = (int)fminf((float)p.maxHp, (float)(p.hp + 25)); }
    else if (id == 5) { p.attackCooldown = fmaxf(0.12f, p.attackCooldown * 0.85f); p.ultCooldown = fmaxf(2.5f, p.ultCooldown * 0.85f); }
    else if (id == 6) { p.armor += 4; p.maxHp += 25; p.hp += 25; }
    else if (id == 7) { p.damage += 25; }
    else if (id == 8) { p.ultCooldown = fmaxf(2.0f, p.ultCooldown * 0.75f); }
    else if (id == 9) { p.dashCooldown = fmaxf(0.35f, p.dashCooldown * 0.75f); p.speed += 1.0f; }
    else if (id == 10) { p.lifeStealOnKill += 10; p.damage += 8; }
    else if (id == 11) { p.damage += 10; p.maxHp += 20; p.hp += 20; p.critChance = (int)fminf(85, p.critChance + 8); }
}

static void SpawnParticles(GameWorld& w, Vector3 pos, Color color, int count, float speed) {
    for (int i = 0; i < count; i++) {
        Particle p;
        p.pos = pos;
        float angle = (rand() % 360) * DEG2RAD;
        float up = 1.5f + (rand() % 45) * 0.1f;
        float spd = (0.3f + (rand() % 70) * 0.01f) * speed;
        p.vel = { cosf(angle) * spd, up, sinf(angle) * spd };
        p.color = color;
        p.size = 0.14f + (rand() % 14) * 0.01f;
        p.life = 0.3f + (rand() % 25) * 0.01f;
        w.particles.push_back(p);
    }
}

static void DamagePlayer(GameWorld& w, int rawDamage) {
    if (w.player.dashActiveTimer > 0) return;
    int finalDmg = rawDamage - w.player.armor;
    if (finalDmg < 2) finalDmg = 2;
    w.player.hp -= finalDmg;
    w.screenShake = 0.25f;
    SpawnParticles(w, { w.player.pos.x, 1.3f, w.player.pos.z }, MAROON, 14, 5.0f);
    w.texts.push_back({ { w.player.pos.x, 2.8f, w.player.pos.z }, -finalDmg, false, RED, 0.8f });
    if (w.player.hp <= 0) {
        w.player.hp = 0;
        w.state = GAME_OVER;
    }
}

static void OnEnemyKilled(GameWorld& w, Enemy& e) {
    e.active = false;
    SpawnParticles(w, { e.pos.x, 1.2f, e.pos.z }, ORANGE, (e.type == ENEMY_BOSS) ? 65 : 24, 8.5f);
    if (w.player.lifeStealOnKill > 0 && w.player.hp < w.player.maxHp) {
        int healed = (int)fminf((float)(w.player.maxHp - w.player.hp), (float)w.player.lifeStealOnKill);
        w.player.hp += healed;
        w.texts.push_back({ { w.player.pos.x, 2.8f, w.player.pos.z }, healed, false, LIME, 0.8f });
    }
}

void UpdateGameWorld(GameWorld& w, float dt, float camAngle, Vector3 cursorWorld) {
    Player& p = w.player;
    if (w.screenShake > 0) w.screenShake -= dt * 2.5f;

    Vector3 lookDir = Vector3Subtract(cursorWorld, p.pos);
    if (Vector3Length(lookDir) > 0.1f) p.rotationY = atan2f(lookDir.x, lookDir.z);

    if (p.attackTimer > 0) p.attackTimer -= dt;
    if (p.swingTimer > 0) p.swingTimer -= dt;
    if (p.dashTimer > 0) p.dashTimer -= dt;
    if (p.ultTimer > 0) p.ultTimer -= dt;
    if (p.ultBuffTimer > 0) p.ultBuffTimer -= dt;
    p.animTime += dt * 4.0f;

    Vector3 moveDir = { 0 };
    if (IsKeyDown(KEY_W)) moveDir.z -= 1.0f;
    if (IsKeyDown(KEY_S)) moveDir.z += 1.0f;
    if (IsKeyDown(KEY_A)) moveDir.x -= 1.0f;
    if (IsKeyDown(KEY_D)) moveDir.x += 1.0f;

    Vector3 finalMove = { 0 };
    if (Vector3Length(moveDir) > 0) {
        moveDir = Vector3Normalize(moveDir);
        float s = sinf(camAngle), c = cosf(camAngle);
        finalMove = { moveDir.x * c + moveDir.z * s, 0.0f, -moveDir.x * s + moveDir.z * c };
        p.animTime += dt * 8.0f;
    }

    Color classCol = GetClassColor(p.heroClass);

    if ((IsKeyPressed(KEY_LEFT_SHIFT) || IsMouseButtonPressed(MOUSE_BUTTON_RIGHT)) && p.dashTimer <= 0) {
        p.dashTimer = p.dashCooldown;
        p.dashActiveTimer = 0.16f;
        Vector3 forward = { sinf(p.rotationY), 0.0f, cosf(p.rotationY) };
        p.dashDir = (Vector3Length(finalMove) > 0) ? finalMove : forward;
        SpawnParticles(w, { p.pos.x, 0.6f, p.pos.z }, classCol, 16, 4.5f);
    }

    // Ультимейты на клавишу F
    if (IsKeyPressed(KEY_F) && p.ultTimer <= 0) {
        p.ultTimer = p.ultCooldown;
        w.screenShake = 0.35f;
        if (p.heroClass == CLASS_WARRIOR) {
            p.hp = (int)fminf((float)p.maxHp, (float)(p.hp + 35));
            w.texts.push_back({ { p.pos.x, 2.8f, p.pos.z }, 35, false, LIME, 0.9f });
            SpawnParticles(w, { p.pos.x, 1.0f, p.pos.z }, GOLD, 45, 10.0f);
            for (auto& e : w.enemies) {
                if (!e.active) continue;
                if (Vector3Distance(p.pos, e.pos) <= 7.8f) {
                    int dmg = (int)(p.damage * 1.9f);
                    e.hp -= dmg; e.stunTimer = 2.2f; e.hitFlash = 0.2f;
                    w.texts.push_back({ { e.pos.x, 2.8f, e.pos.z }, dmg, true, GOLD, 0.9f });
                    if (e.hp <= 0) OnEnemyKilled(w, e);
                }
            }
        } else if (p.heroClass == CLASS_MAGE) {
            for (int k = -4; k <= 4; k++) {
                float ang = p.rotationY + k * 0.12f;
                Vector3 dir = { sinf(ang), 0.0f, cosf(ang) };
                w.projectiles.push_back({ { p.pos.x + dir.x, 1.3f, p.pos.z + dir.z }, Vector3Scale(dir, 24.0f), (int)(p.damage * 1.15f), true, false, false, false, true, SKYBLUE, 1.3f });
            }
        } else if (p.heroClass == CLASS_ASSASSIN) {
            p.dashTimer = 0.0f;
            for (int k = 0; k < 12; k++) {
                float ang = k * (2.0f * PI / 12.0f);
                Vector3 dir = { sinf(ang), 0.0f, cosf(ang) };
                w.projectiles.push_back({ { p.pos.x + dir.x, 1.2f, p.pos.z + dir.z }, Vector3Scale(dir, 26.0f), (int)(p.damage * 1.45f), true, false, true, false, true, VIOLET, 0.95f });
            }
        } else if (p.heroClass == CLASS_RANGER) {
            SpawnParticles(w, { cursorWorld.x, 1.5f, cursorWorld.z }, LIME, 50, 9.0f);
            for (auto& e : w.enemies) {
                if (!e.active) continue;
                if (Vector3Distance(cursorWorld, e.pos) <= 5.8f) {
                    int dmg = (int)(p.damage * 2.3f);
                    e.hp -= dmg; e.hitFlash = 0.2f;
                    w.texts.push_back({ { e.pos.x, 2.8f, e.pos.z }, dmg, true, LIME, 0.9f });
                    if (e.hp <= 0) OnEnemyKilled(w, e);
                }
            }
        } else {
            p.ultBuffTimer = 4.2f;
            SpawnParticles(w, { p.pos.x, 1.2f, p.pos.z }, RED, 35, 7.0f);
        }
    }

    float buffMult = (p.ultBuffTimer > 0) ? 1.5f : 1.0f;
    float currentSpeed = (p.dashActiveTimer > 0) ? (p.speed * 2.8f) : (p.speed * buffMult);
    Vector3 moveVec = (p.dashActiveTimer > 0) ? p.dashDir : finalMove;
    if (p.dashActiveTimer > 0) p.dashActiveTimer -= dt;

    if (Vector3Length(moveVec) > 0) {
        Vector3 nextX = { p.pos.x + moveVec.x * currentSpeed * dt, 0.0f, p.pos.z };
if (!CheckWallCollision(nextX, p.radius, w.map)) p.pos.x = nextX.x;
Vector3 nextZ = { p.pos.x, 0.0f, p.pos.z + moveVec.z * currentSpeed * dt };
if (!CheckWallCollision(nextZ, p.radius, w.map)) p.pos.z = nextZ.z;
}
// Основная атака игрока
float cdMult = (p.ultBuffTimer > 0) ? 0.5f : 1.0f;
if ((IsMouseButtonDown(MOUSE_BUTTON_LEFT) || IsKeyDown(KEY_SPACE)) && p.attackTimer <= 0) {
p.attackTimer = p.attackCooldown * cdMult;
p.swingTimer = 0.22f;
Vector3 forward = { sinf(p.rotationY), 0.0f, cosf(p.rotationY) };
if (p.heroClass == CLASS_MAGE || p.heroClass == CLASS_RANGER) {
bool isCrit = (rand() % 100 < p.critChance);
int dmg = isCrit ? (int)(p.damage * p.critMult) : p.damage;
Vector3 pPos = { p.pos.x + forward.x, 1.3f, p.pos.z + forward.z };
Color projCol = isCrit ? YELLOW : classCol;
w.projectiles.push_back({ pPos, Vector3Scale(forward, (p.heroClass == CLASS_RANGER) ? 30.0f : 22.0f), dmg, isCrit, (p.heroClass == CLASS_RANGER), (p.heroClass == CLASS_RANGER), false, true, projCol, 1.25f });
SpawnParticles(w, pPos, classCol, 5, 3.0f);
} else {
Vector3 hitCenter = Vector3Add(p.pos, Vector3Scale(forward, 1.8f));
SpawnParticles(w, { hitCenter.x, 1.2f, hitCenter.z }, classCol, 10, 5.0f);
for (auto& e : w.enemies) {
if (!e.active) continue;
if (Vector3Distance(hitCenter, e.pos) <= p.attackRange + e.radius * 0.5f) {
bool isCrit = (rand() % 100 < p.critChance);
int dmg = isCrit ? (int)(p.damage * p.critMult) : p.damage;
e.hp -= dmg; e.hitFlash = 0.14f; w.screenShake = 0.16f;
SpawnParticles(w, { e.pos.x, 1.3f, e.pos.z }, RED, 14, 6.0f);
Color hitCol = isCrit ? YELLOW : WHITE;
w.texts.push_back({ { e.pos.x, 2.8f, e.pos.z }, dmg, isCrit, hitCol, 0.8f });
if (e.type != ENEMY_BOSS && e.type != ENEMY_GOLEM) {
Vector3 kbPos = Vector3Add(e.pos, Vector3Scale(forward, 1.4f));
if (!CheckWallCollision(kbPos, e.radius, w.map)) e.pos = kbPos;
}
if (e.hp <= 0) OnEnemyKilled(w, e);
}
}
}
}
// Снаряды (игрока и врагов)
for (auto& proj : w.projectiles) {
if (!proj.active) continue;
proj.pos = Vector3Add(proj.pos, Vector3Scale(proj.vel, dt));
proj.life -= dt;
if (proj.life <= 0 || CheckWallCollision(proj.pos, 0.25f, w.map)) {
proj.active = false;
SpawnParticles(w, proj.pos, proj.color, 8, 4.0f);
continue;
}
if (proj.fromEnemy) {
if (Vector3Distance({ proj.pos.x, 0.0f, proj.pos.z }, p.pos) <= p.radius + 0.35f) {
proj.active = false;
DamagePlayer(w, proj.damage);
}
} else {
for (auto& e : w.enemies) {
if (!e.active) continue;
if (Vector3Distance({ proj.pos.x, 0.0f, proj.pos.z }, e.pos) <= e.radius + 0.45f) {
e.hp -= proj.damage; e.hitFlash = 0.14f;
if (!proj.piercing) proj.active = false;
w.screenShake = 0.12f;
SpawnParticles(w, proj.pos, proj.color, 14, 6.0f);
Color txtCol = proj.isCrit ? YELLOW : proj.color;
w.texts.push_back({ { e.pos.x, 2.8f, e.pos.z }, proj.damage, proj.isCrit, txtCol, 0.8f });
if (e.hp <= 0) OnEnemyKilled(w, e);
if (!proj.piercing) break;
}
}
}
}
// ИИ разных архетипов врагов и Босса
int aliveCount = 0;
for (auto& e : w.enemies) {
if (!e.active) continue;
aliveCount++;
e.animTime += dt * 2.5f;
if (e.attackTimer > 0) e.attackTimer -= dt;
if (e.hitFlash > 0) e.hitFlash -= dt;
if (e.stunTimer > 0) { e.stunTimer -= dt; continue; }
float dist = Vector3Distance(e.pos, p.pos);
if (dist > 28.0f) continue; // Агрятся, когда игрок подходит ближе
Vector3 toPlayer = Vector3Normalize(Vector3Subtract(p.pos, e.pos));
e.rotationY = atan2f(toPlayer.x, toPlayer.z);
if (e.type == ENEMY_ARCHER) {
if (dist > 11.5f) {
Vector3 nextX = { e.pos.x + toPlayer.x * e.speed * dt, 0.0f, e.pos.z };
if (!CheckWallCollision(nextX, e.radius, w.map)) e.pos.x = nextX.x;
Vector3 nextZ = { e.pos.x, 0.0f, e.pos.z + toPlayer.z * e.speed * dt };
if (!CheckWallCollision(nextZ, e.radius, w.map)) e.pos.z = nextZ.z;
} else if (e.attackTimer <= 0) {
e.attackTimer = e.attackCooldown;
Vector3 sPos = { e.pos.x + toPlayer.x, 1.3f, e.pos.z + toPlayer.z };
w.projectiles.push_back({ sPos, Vector3Scale(toPlayer, 15.0f), e.damage, false, false, true, true, true, ORANGE, 1.8f });
}
} else if (e.type == ENEMY_BOMBER) {
if (dist > 1.8f) {
Vector3 nextX = { e.pos.x + toPlayer.x * e.speed * dt, 0.0f, e.pos.z };
if (!CheckWallCollision(nextX, e.radius, w.map)) e.pos.x = nextX.x;
Vector3 nextZ = { e.pos.x, 0.0f, e.pos.z + toPlayer.z * e.speed * dt };
if (!CheckWallCollision(nextZ, e.radius, w.map)) e.pos.z = nextZ.z;
} else {
// Взрыв камикадзе!
e.active = false;
SpawnParticles(w, { e.pos.x, 1.2f, e.pos.z }, RED, 38, 10.0f);
DamagePlayer(w, e.damage);
}
} else if (e.type == ENEMY_BOSS) {
e.specialTimer -= dt;
if (e.specialTimer <= 0) {
e.specialTimer = 3.5f;
// Босс выпускает кольцо из 12 огненных шаров
for (int k = 0; k < 12; k++) {
float ang = k * (2.0f * PI / 12.0f) + e.animTime;
Vector3 dir = { sinf(ang), 0.0f, cosf(ang) };
w.projectiles.push_back({ { e.pos.x + dir.x * 1.4f, 1.4f, e.pos.z + dir.z * 1.4f }, Vector3Scale(dir, 14.0f), e.damage, false, false, false, true, true, RED, 2.2f });
}
}
if (dist > 2.4f) {
Vector3 nextX = { e.pos.x + toPlayer.x * e.speed * dt, 0.0f, e.pos.z };
if (!CheckWallCollision(nextX, e.radius, w.map)) e.pos.x = nextX.x;
Vector3 nextZ = { e.pos.x, 0.0f, e.pos.z + toPlayer.z * e.speed * dt };
if (!CheckWallCollision(nextZ, e.radius, w.map)) e.pos.z = nextZ.z;
} else if (e.attackTimer <= 0) {
e.attackTimer = e.attackCooldown;
DamagePlayer(w, e.damage);
}
} else {
// Фантом и Голем
float stopDist = e.radius + p.radius + 0.35f;
if (dist > stopDist) {
Vector3 nextX = { e.pos.x + toPlayer.x * e.speed * dt, 0.0f, e.pos.z };
if (!CheckWallCollision(nextX, e.radius, w.map)) e.pos.x = nextX.x;
Vector3 nextZ = { e.pos.x, 0.0f, e.pos.z + toPlayer.z * e.speed * dt };
if (!CheckWallCollision(nextZ, e.radius, w.map)) e.pos.z = nextZ.z;
} else if (e.attackTimer <= 0) {
e.attackTimer = e.attackCooldown;
DamagePlayer(w, e.damage);
}
}
}
if (aliveCount == 0) {
RollUpgrades(w.currentUpgrades);
w.state = UPGRADE_SELECT;
}
for (int i = (int)w.particles.size() - 1; i >= 0; i--) {
w.particles.at(i).pos = Vector3Add(w.particles.at(i).pos, Vector3Scale(w.particles.at(i).vel, dt));
w.particles.at(i).vel.y -= 14.0f * dt;
w.particles.at(i).life -= dt;
if (w.particles.at(i).life <= 0) w.particles.erase(w.particles.begin() + i);
}
for (int i = (int)w.texts.size() - 1; i >= 0; i--) {
w.texts.at(i).pos.y += 1.8f * dt;
w.texts.at(i).life -= dt;
if (w.texts.at(i).life <= 0) w.texts.erase(w.texts.begin() + i);
}
}