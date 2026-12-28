#include "render.h"
#include "dungeon.h"
#include "combat.h"
#include "rlgl.h"
#include <cmath>
#include <cstdlib>

static const char* vsCode = R"(
#version 330
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec3 vertexNormal;
in vec4 vertexColor;

out vec3 fragPosition;
out vec2 fragTexCoord;
out vec4 fragColor;
out vec3 fragNormal;

uniform mat4 mvp;
uniform mat4 matModel;
uniform mat4 matNormal;

void main() {
    fragPosition = vec3(matModel * vec4(vertexPosition, 1.0));
    fragTexCoord = vertexTexCoord;
    fragColor = vertexColor;
    fragNormal = normalize(vec3(matNormal * vec4(vertexNormal, 1.0)));
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
)";

static const char* fsCode = R"(
#version 330
in vec3 fragPosition;
in vec2 fragTexCoord;
in vec4 fragColor;
in vec3 fragNormal;

out vec4 finalColor;

uniform sampler2D texture0;
uniform vec4 colDiffuse;
uniform vec3 lightPos;
uniform vec3 viewPos;
uniform vec3 lightColor;
uniform vec3 fogColor;
uniform vec3 projLightPos;
uniform vec3 projLightColor;
uniform float uTime;

void main() {
    vec4 texelColor = texture(texture0, fragTexCoord);
    vec3 baseColor = texelColor.rgb * colDiffuse.rgb * fragColor.rgb;

    vec3 normal = normalize(fragNormal);
    vec3 viewDir = normalize(viewPos - fragPosition);

    // Основной свет от героя с лёгким мерцанием факела
    float flicker = 0.96 + 0.04 * sin(uTime * 14.0 + fragPosition.x);
    vec3 lightDir = normalize(lightPos - fragPosition);
    float dist = length(lightPos - fragPosition);
    float attenuation = 1.0 / (1.0 + 0.010 * dist + 0.0014 * dist * dist);

    vec3 ambient = fogColor * 2.0 + vec3(0.06, 0.07, 0.10);
    float diff = max(dot(normal, lightDir), 0.0);
    vec3 diffuse = lightColor * diff * attenuation * 1.55 * flicker;

    // Блики (Specular)
    vec3 reflectDir = reflect(-lightDir, normal);
    float spec = pow(max(dot(viewDir, reflectDir), 0.0), 28.0);
    vec3 specular = lightColor * 0.55 * spec * attenuation;

    // Вторичный динамический свет от магических снарядов / огня
    vec3 pDir = normalize(projLightPos - fragPosition);
    float pDist = length(projLightPos - fragPosition);
    float pAtt = 1.0 / (1.0 + 0.05 * pDist + 0.02 * pDist * pDist);
    float pDiff = max(dot(normal, pDir), 0.0);
    vec3 projLight = projLightColor * pDiff * pAtt * 1.6;

    // Контровой свет (Fresnel Rim Light) для объёмного силуэта
    float rim = 1.0 - max(dot(viewDir, normal), 0.0);
    rim = smoothstep(0.55, 1.0, rim);
    vec3 rimLight = (lightColor * 0.35 + projLightColor * 0.15) * rim * attenuation;

    // Мягкое затенение у самого пола (Ambient Occlusion)
    float groundAO = smoothstep(-0.1, 1.1, fragPosition.y);
    float aoFactor = mix(0.68, 1.0, groundAO);

    vec3 result = (ambient + diffuse + specular + projLight + rimLight) * baseColor * aoFactor;

    // Глубокий атмосферный туман
    float camDist = length(viewPos - fragPosition);
    float fogFactor = clamp((camDist - 21.0) / 31.0, 0.0, 1.0);
    result = mix(result, fogColor, fogFactor);

    finalColor = vec4(result, texelColor.a * colDiffuse.a * fragColor.a);
}
)";

// Генерация детализированной текстуры каменной кладки
static Image GenStoneBrickImage(int w, int h) {
    Image img = GenImageColor(w, h, { 155, 160, 175, 255 });
    int rows = 4;
    int cols = 4;
    int bh = h / rows;
    int bw = w / cols;

    for (int r = 0; r < rows; r++) {
        int offset = (r % 2 == 0) ? 0 : bw / 2;
        for (int c = -1; c <= cols; c++) {
            int bx = c * bw + offset;
            int by = r * bh;
            unsigned char shade = (unsigned char)(135 + ((r * 17 + c * 31) % 45));
            ImageDrawRectangle(&img, bx + 2, by + 2, bw - 4, bh - 4, { shade, (unsigned char)(shade + 3), (unsigned char)(shade + 10), 255 });
            // Светлая верхняя кромка кирпича
            ImageDrawRectangle(&img, bx + 2, by + 2, bw - 4, 2, { 215, 220, 235, 255 });
            // Тёмная нижняя кромка
            ImageDrawRectangle(&img, bx + 2, by + bh - 4, bw - 4, 2, { 85, 90, 105, 255 });
        }
    }
    return img;
}

// Генерация текстуры плитки пола с фасками и трещинами
static Image GenDungeonTileImage(int w, int h) {
    Image img = GenImageColor(w, h, { 145, 150, 165, 255 });
    int half = w / 2;
    for (int y = 0; y < 2; y++) {
        for (int x = 0; x < 2; x++) {
            int px = x * half;
            int py = y * half;
            unsigned char base = ((x + y) % 2 == 0) ? 185 : 168;
            ImageDrawRectangle(&img, px + 2, py + 2, half - 4, half - 4, { base, (unsigned char)(base + 4), (unsigned char)(base + 12), 255 });
            ImageDrawRectangle(&img, px + 3, py + 3, half - 6, 1, { 215, 220, 235, 255 });
            ImageDrawRectangle(&img, px + 3, py + half - 4, half - 6, 1, { 215, 220, 235, 255 });
            ImageDrawRectangle(&img, px + 3, py + 3, 1, half - 6, { 215, 220, 235, 255 });
            ImageDrawRectangle(&img, px + half - 4, py + 3, 1, half - 6, { 215, 220, 235, 255 });

        }
    }
    return img;
}


void InitRenderer(Renderer& r) {
    r.shader = LoadShaderFromMemory(vsCode, fsCode);
    r.lightPosLoc = GetShaderLocation(r.shader, "lightPos");
    r.viewPosLoc = GetShaderLocation(r.shader, "viewPos");
    r.lightColorLoc = GetShaderLocation(r.shader, "lightColor");
    r.fogColorLoc = GetShaderLocation(r.shader, "fogColor");
    r.projLightPosLoc = GetShaderLocation(r.shader, "projLightPos");
    r.projLightColorLoc = GetShaderLocation(r.shader, "projLightColor");
    r.timeLoc = GetShaderLocation(r.shader, "uTime");

    Image floorImg = GenDungeonTileImage(128, 128);
    r.floorTex = LoadTextureFromImage(floorImg);
    SetTextureFilter(r.floorTex, TEXTURE_FILTER_BILINEAR);
    UnloadImage(floorImg);

    Image wallImg = GenStoneBrickImage(128, 128);
    r.wallTex = LoadTextureFromImage(wallImg);
    SetTextureFilter(r.wallTex, TEXTURE_FILTER_BILINEAR);
    UnloadImage(wallImg);

    r.wallModel = LoadModelFromMesh(GenMeshCube(TILE_SIZE, 3.8f, TILE_SIZE));
    r.wallModel.materials->maps->texture = r.wallTex;
    r.wallModel.materials->shader = r.shader;

    r.trimModel = LoadModelFromMesh(GenMeshCube(TILE_SIZE + 0.22f, 0.35f, TILE_SIZE + 0.22f));
    r.trimModel.materials->maps->texture = r.wallTex;
    r.trimModel.materials->shader = r.shader;

    r.floorModel = LoadModelFromMesh(GenMeshPlane(TILE_SIZE, TILE_SIZE, 1, 1));
    r.floorModel.materials->maps->texture = r.floorTex;
    r.floorModel.materials->shader = r.shader;

    r.motes.clear();
    for (int i = 0; i < 65; i++) {
        AmbientMote m;
        m.pos = { (float)(rand() % 160), 0.5f + (rand() % 60) * 0.1f, (float)(rand() % 160) };
        m.speed = 0.6f + (rand() % 100) * 0.01f;
        m.phase = (rand() % 628) * 0.01f;
        m.size = 0.05f + (rand() % 6) * 0.01f;
        r.motes.push_back(m);
    }
}

void UnloadRenderer(Renderer& r) {
    UnloadModel(r.wallModel);
    UnloadModel(r.trimModel);
    UnloadModel(r.floorModel);
    UnloadTexture(r.wallTex);
    UnloadTexture(r.floorTex);
    UnloadShader(r.shader);
}

// Рисует светящийся 3D-шлейф взмаха оружия
static void DrawSlashArc(Vector3 pos, float rotY, float range, Color col, float progress) {
    if (progress <= 0.0f || progress >= 1.0f) return;
    rlPushMatrix();
    rlTranslatef(pos.x, pos.y + 1.15f, pos.z);
    rlRotatef(rotY * RAD2DEG, 0.0f, 1.0f, 0.0f);

    float alpha = sinf(progress * PI);
    Color core = Fade(WHITE, alpha * 0.9f);
    Color edge = Fade(col, alpha * 0.75f);

    int segments = 14;
    float startAng = -75.0f * DEG2RAD;
    float sweep = 150.0f * DEG2RAD * fminf(1.0f, progress * 1.4f);
    float innerR = range * 0.45f;
    float outerR = range * 1.05f;

    rlDisableBackfaceCulling();
    rlBegin(RL_TRIANGLES);
    for (int i = 0; i < segments; i++) {
        float a0 = startAng + (sweep * i) / segments;
        float a1 = startAng + (sweep * (i + 1)) / segments;

        Vector3 p0In  = { sinf(a0) * innerR, 0.0f, cosf(a0) * innerR };
        Vector3 p0Out = { sinf(a0) * outerR, 0.05f, cosf(a0) * outerR };
        Vector3 p1In  = { sinf(a1) * innerR, 0.0f, cosf(a1) * innerR };
        Vector3 p1Out = { sinf(a1) * outerR, 0.05f, cosf(a1) * outerR };

        rlColor4ub(edge.r, edge.g, edge.b, edge.a);
        rlVertex3f(p0Out.x, p0Out.y, p0Out.z);
        rlVertex3f(p1Out.x, p1Out.y, p1Out.z);
        rlColor4ub(core.r, core.g, core.b, core.a);
        rlVertex3f(p0In.x, p0In.y, p0In.z);

        rlColor4ub(edge.r, edge.g, edge.b, edge.a);
        rlVertex3f(p1Out.x, p1Out.y, p1Out.z);
        rlColor4ub(core.r, core.g, core.b, core.a);
        rlVertex3f(p1In.x, p1In.y, p1In.z);
        rlVertex3f(p0In.x, p0In.y, p0In.z);
    }
    rlEnd();
    rlEnableBackfaceCulling();
    rlPopMatrix();
}

static void DrawHeroModel(const Player& p, float swingProgress, float time) {
    rlPushMatrix();
    rlTranslatef(p.pos.x, p.pos.y, p.pos.z);

    // Двойное магическое кольцо под героем
    Color aura = (p.ultBuffTimer > 0) ? RED : GetClassColor(p.heroClass);
    float pulse = 0.92f + 0.08f * sinf(time * 5.0f);
    DrawCylinderWires({ 0.0f, 0.04f, 0.0f }, 0.95f * pulse, 0.95f * pulse, 0.01f, 24, Fade(aura, 0.85f));
    DrawCylinderWires({ 0.0f, 0.03f, 0.0f }, 0.65f, 0.65f, 0.01f, 16, Fade(WHITE, 0.45f));

    rlRotatef(p.rotationY * RAD2DEG, 0.0f, 1.0f, 0.0f);
    float hover = sinf(p.animTime * 2.0f) * 0.07f;

    if (p.heroClass == CLASS_WARRIOR) {
        // Паладин в латах с плащом, щитом и сияющим мечом
        DrawCylinder({ 0.0f, 0.2f, 0.0f }, 0.56f, 0.40f, 1.42f, 18, { 55, 65, 92, 255 });
        DrawCylinder({ 0.0f, 0.85f + hover, 0.0f }, 0.48f, 0.48f, 0.18f, 16, GOLD); // Пояс
        DrawSphere({ 0.0f, 1.96f + hover, 0.0f }, 0.42f, { 225, 230, 240, 255 });
        DrawCube({ 0.0f, 1.98f + hover, 0.36f }, 0.48f, 0.12f, 0.14f, SKYBLUE); // Забрало
        DrawCylinder({ 0.0f, 2.28f + hover, 0.0f }, 0.04f, 0.26f, 0.38f, 12, GOLD);
        DrawSphere({ -0.64f, 1.56f + hover, 0.0f }, 0.30f, GOLD);
        DrawSphere({  0.64f, 1.56f + hover, 0.0f }, 0.30f, GOLD);
        // Щит с золотой окантовкой
        DrawCylinder({ -0.78f, 1.18f + hover, 0.25f }, 0.48f, 0.48f, 0.10f, 18, { 35, 80, 175, 255 });
DrawCylinderWires({ -0.78f, 1.18f + hover, 0.25f }, 0.50f, 0.50f, 0.12f, 18, GOLD);
rlPushMatrix();
rlTranslatef(0.76f, 1.32f + hover, 0.1f);
float angle = (swingProgress > 0.0f) ? (-90.0f + swingProgress * 180.0f) : -25.0f;
rlRotatef(angle, 1.0f, 0.0f, 0.0f);
DrawCylinder({ 0.0f, 0.0f, 0.95f }, 0.07f, 0.15f, 2.0f, 8, RAYWHITE);
DrawCylinder({ 0.0f, 0.0f, 0.12f }, 0.38f, 0.38f, 0.10f, 8, GOLD);
rlPopMatrix();
} else if (p.heroClass == CLASS_MAGE) {
// Арканист с парящими кристаллами и посохом
DrawCylinder({ 0.0f, 0.15f + hover, 0.0f }, 0.68f, 0.30f, 1.58f, 18, { 42, 32, 115, 255 });
DrawCylinderWires({ 0.0f, 0.18f + hover, 0.0f }, 0.70f, 0.32f, 1.58f, 18, SKYBLUE);
DrawSphere({ 0.0f, 1.96f + hover, 0.0f }, 0.38f, { 245, 210, 180, 255 });
DrawCylinder({ 0.0f, 2.16f + hover, 0.0f }, 0.68f, 0.68f, 0.05f, 18, { 28, 22, 85, 255 });
DrawCylinder({ 0.0f, 2.20f + hover, 0.0f }, 0.38f, 0.02f, 0.88f, 18, { 55, 45, 145, 255 });
float recoil = (swingProgress > 0.0f) ? sinf(swingProgress * PI) * 0.45f : 0.0f;
DrawCylinder({ 0.70f, 0.3f + hover, 0.3f + recoil }, 0.06f, 0.06f, 2.15f, 10, { 120, 75, 40, 255 });
DrawSphere({ 0.70f, 2.55f + hover, 0.3f + recoil }, 0.25f, SKYBLUE);
DrawSphereWires({ 0.70f, 2.55f + hover, 0.3f + recoil }, 0.36f, 8, 8, WHITE);
} else if (p.heroClass == CLASS_ASSASSIN) {
// Тень с капюшоном и парными клинками
DrawCylinder({ 0.0f, 0.25f, 0.0f }, 0.48f, 0.34f, 1.46f, 16, { 32, 26, 45, 255 });
DrawSphere({ 0.0f, 1.92f + hover, 0.0f }, 0.38f, { 48, 36, 65, 255 });
DrawSphere({ -0.14f, 1.95f + hover, 0.34f }, 0.06f, VIOLET);
DrawSphere({  0.14f, 1.95f + hover, 0.34f }, 0.06f, VIOLET);
float slash = (swingProgress > 0.0f) ? sinf(swingProgress * PI) * 0.95f : 0.0f;
DrawCylinder({ -0.62f, 1.2f + hover, 0.4f + slash }, 0.03f, 0.11f, 1.15f, 6, VIOLET);
DrawCylinder({  0.62f, 1.2f + hover, 0.4f + slash }, 0.03f, 0.11f, 1.15f, 6, VIOLET);
} else if (p.heroClass == CLASS_RANGER) {
// Следопыт с луком и колчаном
DrawCylinder({ 0.0f, 0.22f, 0.0f }, 0.52f, 0.38f, 1.46f, 16, { 28, 85, 45, 255 });
DrawSphere({ 0.0f, 1.92f + hover, 0.0f }, 0.38f, { 240, 205, 170, 255 });
DrawCylinder({ 0.0f, 2.08f + hover, 0.0f }, 0.44f, 0.36f, 0.26f, 16, { 22, 68, 32, 255 });
DrawCylinderWires({ 0.0f, 1.35f + hover, 0.68f }, 0.68f, 0.68f, 0.08f, 14, GOLD);
} else {
// Берсерк с боевым топором и аурой ярости
Color skin = (p.ultBuffTimer > 0) ? RED : Color{ 195, 130, 100, 255 };
DrawCylinder({ 0.0f, 0.2f, 0.0f }, 0.66f, 0.48f, 1.50f, 16, { 95, 28, 24, 255 });
DrawSphere({ 0.0f, 1.98f + hover, 0.0f }, 0.44f, skin);
DrawSphere({ -0.72f, 1.6f + hover, 0.0f }, 0.34f, ORANGE);
DrawSphere({  0.72f, 1.6f + hover, 0.0f }, 0.34f, ORANGE);
rlPushMatrix();
rlTranslatef(0.82f, 1.32f + hover, 0.1f);
float angle = (swingProgress > 0.0f) ? (-95.0f + swingProgress * 190.0f) : -30.0f;
rlRotatef(angle, 1.0f, 0.0f, 0.0f);
DrawCylinder({ 0.0f, 0.0f, 0.95f }, 0.07f, 0.07f, 2.05f, 8, DARKGRAY);
DrawCube({ 0.0f, 0.0f, 1.70f }, 0.12f, 1.0f, 0.68f, ORANGE);
rlPopMatrix();
}
rlPopMatrix();
}
static void DrawEnemyModel(const Enemy& e, Vector3 playerPos) {
// Телеграф опасности на земле перед взрывом Бомбера или ультой Босса
if (e.type == ENEMY_BOMBER && Vector3Distance(e.pos, playerPos) < 6.0f) {
DrawCylinderWires({ e.pos.x, 0.05f, e.pos.z }, 2.2f, 2.2f, 0.02f, 20, Fade(RED, 0.7f));
}
if (e.type == ENEMY_BOSS && e.specialTimer < 1.0f) {
float warnR = (1.0f - e.specialTimer) * 6.5f;
DrawCylinderWires({ e.pos.x, 0.06f, e.pos.z }, warnR, warnR, 0.02f, 28, Fade(ORANGE, 0.85f));
}
rlPushMatrix();
rlTranslatef(e.pos.x, e.pos.y, e.pos.z);
rlRotatef(e.rotationY * RAD2DEG, 0.0f, 1.0f, 0.0f);
rlScalef(e.scale, e.scale, e.scale);
float floatY = (e.type == ENEMY_GOLEM || e.type == ENEMY_BOSS) ? 0.05f : (0.25f + sinf(e.animTime * 3.0f) * 0.12f);
Color flash = WHITE;
if (e.type == ENEMY_PHANTOM) {
Color c = (e.hitFlash > 0) ? flash : (e.stunTimer > 0 ? SKYBLUE : Color{ 130, 20, 45, 255 });
DrawCylinder({ 0.0f, floatY, 0.0f }, 0.15f, 0.55f, 1.45f, 12, c);
DrawSphere({ 0.0f, floatY + 1.8f, 0.0f }, 0.36f, { 40, 15, 25, 255 });
DrawSphere({ -0.14f, floatY + 1.85f, 0.31f }, 0.07f, ORANGE);
DrawSphere({  0.14f, floatY + 1.85f, 0.31f }, 0.07f, ORANGE);
DrawSphere({ sinf(e.animTime * 4.0f) * 0.75f, floatY + 1.1f, cosf(e.animTime * 4.0f) * 0.75f }, 0.12f, RED);
} else if (e.type == ENEMY_ARCHER) {
Color c = (e.hitFlash > 0) ? flash : (e.stunTimer > 0 ? SKYBLUE : Color{ 45, 95, 65, 255 });
DrawCylinder({ 0.0f, floatY, 0.0f }, 0.42f, 0.32f, 1.4f, 12, c);
DrawSphere({ 0.0f, floatY + 1.75f, 0.0f }, 0.34f, RAYWHITE);
DrawCylinderWires({ 0.0f, floatY + 1.2f, 0.55f }, 0.55f, 0.55f, 0.06f, 10, GOLD);
} else if (e.type == ENEMY_BOMBER) {
bool blink = ((int)(e.animTime * 7.0f) % 2 == 0);
Color c = (e.hitFlash > 0) ? flash : (blink ? ORANGE : RED);
DrawSphere({ 0.0f, floatY + 0.85f, 0.0f }, 0.65f, c);
DrawSphereWires({ 0.0f, floatY + 0.85f, 0.0f }, 0.74f, 10, 10, YELLOW);
DrawCylinder({ 0.0f, floatY + 1.45f, 0.0f }, 0.08f, 0.08f, 0.35f, 8, YELLOW);
} else if (e.type == ENEMY_GOLEM) {
Color c = (e.hitFlash > 0) ? flash : (e.stunTimer > 0 ? SKYBLUE : Color{ 85, 90, 110, 255 });
DrawCube({ 0.0f, 1.0f, 0.0f }, 1.35f, 1.65f, 0.95f, c);
DrawCubeWires({ 0.0f, 1.0f, 0.0f }, 1.38f, 1.68f, 0.98f, SKYBLUE);
DrawCube({ 0.0f, 2.05f, 0.0f }, 0.75f, 0.65f, 0.75f, DARKGRAY);
DrawSphere({ -0.85f, 1.2f, 0.1f }, 0.38f, GRAY);
DrawSphere({  0.85f, 1.2f, 0.1f }, 0.38f, GRAY);
} else if (e.type == ENEMY_BOSS) {
Color c = (e.hitFlash > 0) ? flash : (e.stunTimer > 0 ? SKYBLUE : Color{ 95, 15, 35, 255 });
DrawCylinder({ 0.0f, 0.1f, 0.0f }, 0.75f, 0.55f, 1.8f, 16, c);
DrawCylinderWires({ 0.0f, 0.08f, 0.0f }, 1.25f, 1.25f, 0.02f, 24, GOLD);
DrawSphere({ 0.0f, 2.25f, 0.0f }, 0.52f, { 30, 10, 20, 255 });
DrawCylinder({ 0.0f, 2.75f, 0.0f }, 0.45f, 0.55f, 0.35f, 8, GOLD);
DrawSphere({ -0.95f, 1.65f, 0.0f }, 0.36f, GOLD);
DrawSphere({  0.95f, 1.65f, 0.0f }, 0.36f, GOLD);
DrawCylinder({ 0.95f, 0.4f, 0.45f }, 0.12f, 0.12f, 2.6f, 10, RED);
}
rlPopMatrix();
}
void DrawGameWorld(const Renderer& r, const GameWorld& w, const Camera3D& cam, Vector3 cursorWorld) {
float dt = GetFrameTime();
r.visualTime += dt;
// Призрачный след при рывке (Dash)
if (w.player.dashActiveTimer > 0.0f) {
DashGhost g = { w.player.pos, w.player.rotationY, w.player.heroClass, 0.65f };
r.ghosts.push_back(g);
}
for (int i = (int)r.ghosts.size() - 1; i >= 0; i--) {
r.ghosts.at(i).alpha -= dt * 3.2f;
if (r.ghosts.at(i).alpha <= 0.0f) r.ghosts.erase(r.ghosts.begin() + i);
}
BiomeTheme biome = GetBiomeTheme(w.floorLevel);
// Ищем ближайший активный снаряд для динамического освещения
Vector3 projLightPos = { w.player.pos.x, -50.0f, w.player.pos.z };
Vector3 projLightCol = { 0.0f, 0.0f, 0.0f };
for (const auto& proj : w.projectiles) {
if (proj.active) {
projLightPos = proj.pos;
projLightCol = { proj.color.r / 255.0f, proj.color.g / 255.0f, proj.color.b / 255.0f };
break;
}
}
Vector3 lightPos = { w.player.pos.x, w.player.pos.y + 5.2f, w.player.pos.z };
Vector3 viewPos = cam.position;
Vector3 lightCol = { biome.lightColor.r / 255.0f, biome.lightColor.g / 255.0f, biome.lightColor.b / 255.0f };
Vector3 fogCol = { biome.fogColor.r / 255.0f, biome.fogColor.g / 255.0f, biome.fogColor.b / 255.0f };
SetShaderValue(r.shader, r.lightPosLoc, &lightPos, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.viewPosLoc, &viewPos, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.lightColorLoc, &lightCol, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.fogColorLoc, &fogCol, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.projLightPosLoc, &projLightPos, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.projLightColorLoc, &projLightCol, SHADER_UNIFORM_VEC3);
SetShaderValue(r.shader, r.timeLoc, &r.visualTime, SHADER_UNIFORM_FLOAT);
BeginMode3D(cam);
int px = (int)(w.player.pos.x / TILE_SIZE);
int pz = (int)(w.player.pos.z / TILE_SIZE);
int viewDist = 14;
for (int z = pz - viewDist; z <= pz + viewDist; z++) {
for (int x = px - viewDist; x <= px + viewDist; x++) {
if (x < 0 || x >= MAP_SIZE || z < 0 || z >= MAP_SIZE) continue;
int tile = w.map.at(z * MAP_SIZE + x);
Vector3 tPos = { x * TILE_SIZE, 0.0f, z * TILE_SIZE };
if (tile == 1) {
DrawModel(r.wallModel, { tPos.x, 1.9f, tPos.z }, 1.0f, biome.wallTint);
// Верхний карниз стены для объёмного силуэта
DrawModel(r.trimModel, { tPos.x, 3.85f, tPos.z }, 1.0f, ColorBrightness(biome.wallTint, 0.25f));
// Декоративные жаровни с живым огнём на некоторых стенах
if ((x * 7 + z * 13) % 11 == 0) {
DrawCylinder({ tPos.x, 0.0f, tPos.z }, 0.55f, 0.4f, 0.6f, 8, DARKGRAY);
float flameScale = 0.25f + 0.06f * sinf(r.visualTime * 15.0f + x);
DrawSphere({ tPos.x, 4.15f, tPos.z }, flameScale, biome.lightColor);
}
} else if (tile == 2) {
DrawModel(r.floorModel, tPos, 1.0f, biome.floorTint);
}
}
}
// Призрачные силуэты после рывка
for (const auto& g : r.ghosts) {
Color gc = Fade(GetClassColor(g.heroClass), g.alpha * 0.55f);
DrawCylinder({ g.pos.x, 0.2f, g.pos.z }, 0.5f, 0.35f, 1.6f, 12, gc);
}
// Прицел на земле под курсором
Color aimCol = GetClassColor(w.player.heroClass);
float aimRad = (w.player.heroClass == CLASS_RANGER) ? 1.25f : 0.65f;
float spin = r.visualTime * 90.0f;
rlPushMatrix();
rlTranslatef(cursorWorld.x, 0.05f, cursorWorld.z);
rlRotatef(spin, 0.0f, 1.0f, 0.0f);
DrawCylinderWires({ 0.0f, 0.0f, 0.0f }, aimRad, aimRad, 0.01f, 6, aimCol);
rlPopMatrix();
DrawLine3D({ w.player.pos.x, 0.08f, w.player.pos.z }, { cursorWorld.x, 0.08f, cursorWorld.z }, Fade(aimCol, 0.28f));
// 3D-шлейф взмаха мечом/топором/кинжалами
float swingProg = (w.player.swingTimer > 0) ? (1.0f - w.player.swingTimer / 0.22f) : 0.0f;
if (w.player.swingTimer > 0 && w.player.heroClass != CLASS_MAGE && w.player.heroClass != CLASS_RANGER) {
DrawSlashArc(w.player.pos, w.player.rotationY, w.player.attackRange, aimCol, swingProg);
}
DrawHeroModel(w.player, swingProg, r.visualTime);
for (const auto& e : w.enemies) {
if (e.active) DrawEnemyModel(e, w.player.pos);
}
for (const auto& proj : w.projectiles) {
if (!proj.active) continue;
if (proj.isArrow) {
DrawSphere(proj.pos, 0.22f, proj.color);
DrawSphereWires(proj.pos, 0.30f, 6, 6, WHITE);
} else {
DrawSphere(proj.pos, 0.34f, proj.color);
DrawSphereWires(proj.pos, 0.48f, 8, 8, WHITE);
}
}
for (const auto& pt : w.particles) {
DrawSphere(pt.pos, pt.size * 0.75f, pt.color);
}
// Атмосферные частицы биома в воздухе
for (auto& m : r.motes) {
m.pos.y += m.speed * dt;
if (m.pos.y > 6.5f) m.pos.y = 0.4f;
float mx = w.player.pos.x + sinf(m.phase + r.visualTime * 0.5f) * 18.0f;
float mz = w.player.pos.z + cosf(m.phase * 1.3f + r.visualTime * 0.4f) * 18.0f;
DrawSphere({ mx, m.pos.y, mz }, m.size, Fade(biome.lightColor, 0.55f));
}
EndMode3D();
}
static void DrawMinimap(const GameWorld& w, int sw) {
int cell = 3;
int actualSize = cell * MAP_SIZE;
int ox = sw - actualSize - 24;
int oy = 24;
DrawRectangle(ox - 6, oy - 6, actualSize + 12, actualSize + 12, { 8, 10, 18, 225 });
DrawRectangleLines(ox - 6, oy - 6, actualSize + 12, actualSize + 12, Fade(GOLD, 0.8f));
for (int z = 0; z < MAP_SIZE; z++) {
for (int x = 0; x < MAP_SIZE; x++) {
int t = w.map.at(z * MAP_SIZE + x);
if (t == 2) {
DrawRectangle(ox + x * cell, oy + z * cell, cell, cell, { 65, 72, 95, 255 });
}
}
}
for (const auto& e : w.enemies) {
if (!e.active) continue;
int ex = (int)(e.pos.x / TILE_SIZE);
int ez = (int)(e.pos.z / TILE_SIZE);
Color ec = (e.type == ENEMY_BOSS) ? GOLD : RED;
int sz = (e.type == ENEMY_BOSS) ? cell + 2 : cell;
DrawRectangle(ox + ex * cell, oy + ez * cell, sz, sz, ec);
}
int px = (int)(w.player.pos.x / TILE_SIZE);
int pz = (int)(w.player.pos.z / TILE_SIZE);
DrawRectangle(ox + px * cell, oy + pz * cell, cell + 1, cell + 1, LIME);
}
void DrawGameUI(const GameWorld& w, const Camera3D& cam) {
int sw = GetScreenWidth();
int sh = GetScreenHeight();
BiomeTheme biome = GetBiomeTheme(w.floorLevel);
if (w.state == CLASS_SELECT) {
DrawRectangleGradientV(0, 0, sw, sh, { 14, 16, 28, 255 }, { 6, 6, 12, 255 });
DrawText("SHADOW DUNGEON", sw / 2 - 195, 42, 42, GOLD);
DrawText("CHOOSE YOUR HERO CLASS", sw / 2 - 155, 92, 22, LIGHTGRAY);
VEC(const char*) titles = { "[1] PALADIN", "[2] ARCANIST", "[3] SHADOW", "[4] RANGER", "[5] BERSERKER" };
VEC(const char*) stats  = { "HP 165 | DMG 35", "HP 100 | DMG 28", "HP 110 | DMG 25", "HP 115 | DMG 26", "HP 145 | DMG 44" };
VEC(const char*) line1  = { "Wide Greatsword", "Ranged Magic Orbs", "40% Crit Chance", "Piercing Arrows", "Heavy Battleaxe" };
VEC(const char*) line2  = { "Ult [F]: Holy Nova", "Ult [F]: 9-Orb Fan", "Ult [F]: Blade Ring", "Ult [F]: Arrow Rain", "Ult [F]: Blood Rage" };
VEC(Color) cols = { GOLD, SKYBLUE, VIOLET, LIME, ORANGE };
int cardW = 225, gap = 18, startX = sw / 2 - (cardW * 5 + gap * 4) / 2;
for (int i = 0; i < 5; i++) {
int cx = startX + i * (cardW + gap);
DrawRectangleGradientV(cx, 155, cardW, 350, { 26, 30, 48, 255 }, { 14, 16, 26, 255 });
DrawRectangleLines(cx, 155, cardW, 350, cols.at(i));
DrawRectangle(cx, 155, cardW, 6, cols.at(i));
DrawText(titles.at(i), cx + 22, 185, 22, cols.at(i));
DrawText(stats.at(i),  cx + 22, 235, 18, WHITE);
DrawRectangle(cx + 22, 268, cardW - 44, 1, Fade(cols.at(i), 0.4f));
DrawText(line1.at(i),  cx + 22, 290, 16, LIGHTGRAY);
DrawText(line2.at(i),  cx + 22, 330, 16, cols.at(i));
}
DrawText("Press [1] - [5] to enter the Dungeon", sw / 2 - 205, 555, 22, GOLD);
return;
}
// Виньетка по краям экрана (краснеет при низком HP)
float hpRatio = (float)w.player.hp / (float)w.player.maxHp;
Color vigCol = (hpRatio < 0.3f) ? Fade(RED, 0.25f) : Fade(BLACK, 0.35f);
DrawRectangleGradientV(0, 0, sw, 65, vigCol, BLANK);
DrawRectangleGradientV(0, sh - 65, sw, 65, BLANK, vigCol);
const Enemy* activeBoss = nullptr;
for (const auto& e : w.enemies) {
if (!e.active) continue;
if (e.type == ENEMY_BOSS) {
activeBoss = &e;
continue;
}
Vector2 sp = GetWorldToScreen({ e.pos.x, 3.0f * e.scale, e.pos.z }, cam);
DrawRectangle((int)sp.x - 27, (int)sp.y - 1, 54, 7, BLACK);
DrawRectangle((int)sp.x - 26, (int)sp.y, (int)(52 * ((float)e.hp / e.maxHp)), 5, RED);
}
for (const auto& t : w.texts) {
Vector2 sp = GetWorldToScreen(t.pos, cam);
if (t.isCrit) {
DrawText(TextFormat("%d!", t.value), (int)sp.x - 15, (int)sp.y + 1, 27, BLACK);
DrawText(TextFormat("%d!", t.value), (int)sp.x - 16, (int)sp.y, 27, YELLOW);
} else {
DrawText(TextFormat("%+d", t.value), (int)sp.x - 11, (int)sp.y + 1, 20, BLACK);
DrawText(TextFormat("%+d", t.value), (int)sp.x - 12, (int)sp.y, 20, t.color);
}
}
if (activeBoss != nullptr) {
int bw = 540;
int bx = sw / 2 - bw / 2;
DrawRectangleGradientV(bx - 6, 18, bw + 12, 46, { 25, 12, 22, 235 }, { 12, 8, 14, 235 });
DrawRectangleLines(bx - 6, 18, bw + 12, 46, GOLD);
DrawText("ABYSSAL OVERLORD", bx + 165, 23, 18, GOLD);
DrawRectangle(bx, 45, bw, 12, DARKGRAY);
DrawRectangleGradientH(bx, 45, (int)(bw * ((float)activeBoss->hp / activeBoss->maxHp)), 12, MAROON, RED);
}
// Стильный HUD слева сверху
Color aimCol = GetClassColor(w.player.heroClass);
DrawRectangleGradientV(20, 20, 350, 162, { 16, 18, 30, 230 }, { 10, 12, 20, 230 });
DrawRectangleLines(20, 20, 350, 162, Fade(aimCol, 0.85f));
DrawRectangle(20, 20, 4, 162, aimCol);
DrawText(TextFormat("FLOOR %d  |  %s", w.floorLevel, biome.name), 36, 28, 16, biome.lightColor);
DrawText(TextFormat("%s", GetClassName(w.player.heroClass)), 36, 48, 20, aimCol);
// Полоска HP с плавным белым шлейфом урона
DrawRectangle(36, 76, 316, 20, { 25, 25, 35, 255 });
DrawRectangle(36, 76, (int)(316.0f * hpRatio), 20, LIME);
DrawRectangleLines(36, 76, 316, 20, Fade(WHITE, 0.3f));
DrawText(TextFormat("HP  %d / %d", w.player.hp, w.player.maxHp), 44, 78, 15, BLACK);
float dashReady = 1.0f - Clamp(w.player.dashTimer / w.player.dashCooldown, 0.0f, 1.0f);
DrawRectangle(36, 104, 152, 10, DARKGRAY);
DrawRectangle(36, 104, (int)(152.0f * dashReady), 10, SKYBLUE);
DrawText("DASH [SHIFT]", 36, 118, 12, LIGHTGRAY);
float ultReady = 1.0f - Clamp(w.player.ultTimer / w.player.ultCooldown, 0.0f, 1.0f);
DrawRectangle(200, 104, 152, 10, DARKGRAY);
DrawRectangle(200, 104, (int)(152.0f * ultReady), 10, GOLD);
DrawText(ultReady >= 1.0f ? "ULT READY [F]" : "ULTIMATE [F]", 200, 118, 12, ultReady >= 1.0f ? GOLD : LIGHTGRAY);
DrawText(TextFormat("DMG: %d  |  ARM: %d  |  CRIT: %d%%  |  VAMP: +%d", w.player.damage, w.player.armor, w.player.critChance, w.player.lifeStealOnKill), 36, 148, 13, WHITE);
DrawMinimap(w, sw);
DrawText("WASD: Move  |  Cursor: Aim  |  LMB: Attack  |  Shift/RMB: Dash  |  F: Ultimate  |  Q/E: Rotate", 20, sh - 28, 16, LIGHTGRAY);
if (w.state == UPGRADE_SELECT) {
DrawRectangle(0, 0, sw, sh, { 4, 6, 12, 215 });
DrawText("FLOOR CLEARED! CHOOSE A BLESSING:", sw / 2 - 265, 105, 30, GOLD);
int cardW = 290, gap = 28, startX = sw / 2 - (cardW * 3 + gap * 2) / 2;
for (int i = 0; i < 3; i++) {
int cx = startX + i * (cardW + gap);
Color c = w.currentUpgrades.at(i).color;
DrawRectangleGradientV(cx, 195, cardW, 260, { 26, 30, 48, 255 }, { 14, 16, 26, 255 });
DrawRectangleLines(cx, 195, cardW, 260, c);
DrawRectangle(cx, 195, cardW, 6, c);
DrawText(TextFormat("[%d]", i + 1), cx + 128, 220, 28, c);
DrawText(w.currentUpgrades.at(i).title, cx + 22, 275, 20, c);
DrawText(w.currentUpgrades.at(i).desc, cx + 22, 325, 17, WHITE);
}
} else if (w.state == GAME_OVER) {
DrawRectangle(0, 0, sw, sh, { 60, 0, 8, 205 });
DrawText("YOU DIED", sw / 2 - 110, sh / 2 - 60, 48, WHITE);
DrawText(TextFormat("Reached Floor: %d", w.floorLevel), sw / 2 - 105, sh / 2 + 5, 24, LIGHTGRAY);
DrawText("Press [R] to Choose Class & Restart", sw / 2 - 195, sh / 2 + 50, 24, GOLD);
}
}