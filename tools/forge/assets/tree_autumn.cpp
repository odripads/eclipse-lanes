// Broad autumn tree with ochre, gold and russet leaf crowns.
#include "kit_nature.h"
static void build(Asset& a) { nature::buildTree(a, nature::TreeKind::Autumn); }
FORGE_ASSET("tree_autumn", build);
