// Dusk core: an obsidian thorn altar with a floating violet-red crystal.
#include "kit_nature.h"

static void build(Asset& a) { nature::buildCore(a, true); }
FORGE_ASSET("core_dusk", build);
