// Twisted Dusk tree with dark bark, thorn branches and sparse violet foliage.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildTree(a, nature::TreeKind::Dusk); }
FORGE_ASSET("tree_dusk", build);
