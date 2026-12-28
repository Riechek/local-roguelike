#pragma once
#include "types.h"

Color GetClassColor(HeroClass cls);
const char* GetClassName(HeroClass cls);
void InitPlayerClass(Player& p, HeroClass cls);
void RollUpgrades(VEC(UpgradeOption)& choices);
void ApplyUpgrade(Player& p, int id);
void UpdateGameWorld(GameWorld& w, float dt, float camAngle, Vector3 cursorWorld);
