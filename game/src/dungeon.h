#pragma once
#include "types.h"

BiomeTheme GetBiomeTheme(int floorLevel);
void GenerateDungeonFloor(GameWorld& w);
bool CheckWallCollision(Vector3 pos, float radius, const VEC(int)& map);
