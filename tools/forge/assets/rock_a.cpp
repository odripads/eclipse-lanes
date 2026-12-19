// Broad weathered boulder with a fractured face and mossy top.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildRock(a, 0); }
FORGE_ASSET("rock_a", build);
