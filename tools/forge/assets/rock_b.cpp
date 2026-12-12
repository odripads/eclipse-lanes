// Tall angular boulder with a companion fragment and dark fissure.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildRock(a, 1); }
FORGE_ASSET("rock_b", build);
