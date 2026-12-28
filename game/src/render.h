#pragma once
#include "types.h"

struct AmbientMote {
    Vector3 pos;
    float speed;
    float phase;
    float size;
};

struct DashGhost {
    Vector3 pos;
    float rotationY;
    HeroClass heroClass;
    float alpha;
};

struct Renderer {
    Shader shader;
    int lightPosLoc;
    int viewPosLoc;
    int lightColorLoc;
    int fogColorLoc;
    int projLightPosLoc;
    int projLightColorLoc;
    int timeLoc;

    Texture2D floorTex;
    Texture2D wallTex;
    Model wallModel;
    Model trimModel;
    Model floorModel;

    mutable float visualTime = 0.0f;
    mutable float delayedHpRatio = 1.0f;
    mutable float lastDashTimer = 0.0f;
    mutable VEC(AmbientMote) motes;
    mutable VEC(DashGhost) ghosts;
};

void InitRenderer(Renderer& r);
void UnloadRenderer(Renderer& r);
void DrawGameWorld(const Renderer& r, const GameWorld& w, const Camera3D& cam, Vector3 cursorWorld);
void DrawGameUI(const GameWorld& w, const Camera3D& cam);
