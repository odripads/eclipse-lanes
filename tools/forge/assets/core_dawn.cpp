// Dawn core: a white-gold sanctuary with a floating sun crystal.
#include "kit_nature.h"

static void build(Asset& a) { nature::buildCore(a, false); }
FORGE_ASSET("core_dawn", build);
