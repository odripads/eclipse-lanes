// Slender birch/alder with marked pale bark and an upright narrow crown.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildTree(a, nature::TreeKind::Birch); }
FORGE_ASSET("tree_birch", build);
