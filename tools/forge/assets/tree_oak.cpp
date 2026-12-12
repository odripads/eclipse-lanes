// Broad oak with a branching trunk and seven layered leaf crowns.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildTree(a, nature::TreeKind::Oak); }
FORGE_ASSET("tree_oak", build);
