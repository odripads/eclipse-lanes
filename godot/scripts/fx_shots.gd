extends "res://scripts/fx_spells.gd"
## What each ranged hero's basic attack throws: small, quick to read, its own outline. Built
## once per pooled shot node, nose along +z.

## The ranged heroes, in the order of Fx.LOOKS after its four general looks.
const RANGED := [0, 2, 5, 6, 8, 9, 12, 13, 14, 15]

func shot(hero: int, root: Node3D) -> void:
	var one := Vector3.ONE
	match hero:
		0:     # Windra: a long feathered arrow, a curl of wind off its fletching
			body(root, "arrow", Vector3.ZERO, Basis.from_scale(Vector3(1.7, 1.7, 1.25)), {glow = 0.15})
			body(root, "helix", Vector3(0, 0, -2.2), Basis.from_scale(Vector3(0.28, 0.28, 1.6)), {look = Kit.RIBBON, tint = Color(0.5, 0.85, 0.6), tint2 = Color.WHITE})
		2:     # Rylith: a six-sided splinter of ice, two chips riding with it
			body(root, "ice", Vector3(0, 0, -0.7), Basis(Vector3.RIGHT, PI * 0.5).scaled(one * 1.0) * Basis.from_scale(Vector3(1.7, 1.5, 1.7)), {glow = 0.35})
			for s: float in [-1.0, 1.0]:
				body(root, "ice", Vector3(s * 0.28, 0.05, -0.95), Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(0.8, 0.7, 0.8)), {glow = 0.35})
			body(root, "comet", Vector3(0, 0, -0.4), Basis.from_scale(Vector3(0.4, 0.4, 1.4)), {look = Kit.RIBBON, tint = Color(0.45, 0.7, 1.0), tint2 = Color.WHITE})
		5:     # Embra: a live coal, its flame blown back
			body(root, "rock", Vector3.ZERO, Basis.from_scale(one * 0.5), {tint = Color(1.0, 0.45, 0.1), glow = 1.6})
			for k in 3:
				var a := TAU * k / 3.0 + 0.5
				var d := Vector3(cos(a) * 0.22, sin(a) * 0.22, -1.0).normalized()
				body(root, "flame", Vector3(0, 0, 0.28), Basis(Vector3.RIGHT, d, Vector3.RIGHT.cross(d)) * Basis.from_scale(Vector3(0.75, 1.5, 1.0)), {look = Kit.FLAME, tint = Color(1.0, 0.42, 0.08), tint2 = Color(1.0, 0.82, 0.3)})
		6:     # Sylvarch: a spinning pair of leaves round a thorn
			var spin := _turner(root, 11.0)
			body(spin, "leaf", Vector3(0, 0.05, -0.55), Basis.from_scale(Vector3(1.5, 1.2, 1.1)), {tint = Color(0.6, 0.95, 0.35), glow = 0.2})
			body(spin, "leaf", Vector3(0, -0.05, -0.55), Basis(Vector3.BACK, PI) * Basis.from_scale(Vector3(1.5, 1.2, 1.1)), {tint = Color(0.42, 0.75, 0.25), glow = 0.2})
			body(root, "tusk", Vector3(0, 0, -0.3), Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(0.6, 1.2, 0.6)), {tint = Color(0.75, 0.55, 0.35)})
		8:     # Malvessa: a little skull trailing green ghost fire
			facing(root, "skull", 1.2, {glow = 0.3})
			body(root, "comet", Vector3(0, 0, 0.05), Basis.from_scale(Vector3(0.95, 0.95, 1.9)), {look = Kit.RIBBON, tint = Color(0.12, 0.55, 0.22), tint2 = Color(0.8, 1.0, 0.7)})
		9:     # Kardun: a brass shell with tracer behind it
			body(root, "shell", Vector3.ZERO, Basis.from_scale(Vector3(1.15, 1.15, 1.15)), {tint = Color(1.0, 0.85, 0.5), glow = 0.2})
			body(root, "drop", Vector3(0, 0, -0.4), Basis(Vector3.RIGHT, -PI * 0.5) * Basis.from_scale(Vector3(0.9, 2.6, 0.9)), {look = Kit.LIGHT, tint = Color(1.0, 0.6, 0.2), tint2 = Color(1.0, 0.95, 0.7)})
			body(root, "puff", Vector3(0, 0, -1.6), Basis.from_scale(one * 0.7), {look = Kit.SMOKE, tint = Color(0.6, 0.56, 0.54), tint2 = Color(0.25, 0.22, 0.22)})
		12:    # Vitrael: slivers of rose glass turning about one line
			var spin := _turner(root, 8.0)
			for k in 2:   # crossed, so one of them always shows its face
				body(spin, "sliver", Vector3(0, 0, 0.1), Basis(Vector3.BACK, k * PI * 0.5) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(Vector3(1.3, 1.9, 1.3)), {look = Kit.GLASS, tint = Color(1.0, 0.4, 0.66), tint2 = Color(1.0, 0.92, 0.75)})
			body(spin, "sliver", Vector3(0.12, 0.1, -0.75), Basis(Vector3.BACK, 1.6) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(one * 0.85), {look = Kit.GLASS, tint = Color(0.7, 0.72, 1.0), tint2 = Color(1.0, 0.92, 0.75)})
			body(spin, "sliver", Vector3(-0.12, -0.05, -1.35), Basis(Vector3.BACK, 3.0) * Basis(Vector3.RIGHT, PI * 0.5) * Basis.from_scale(one * 0.55), {look = Kit.GLASS, tint = Color(1.0, 0.85, 0.5), tint2 = Color(1.0, 0.92, 0.75)})
		13:    # Dazelle: a struck note, ripples of its sound behind it
			body(root, "note", Vector3(0, -0.6, 0), Basis(Vector3.UP, PI * 0.5) * Basis.from_scale(one * 1.35), {glow = 0.5})
			for k in 2:
				body(root, "arcwall", Vector3(0, -0.4, -1.1 - 0.45 * k), Basis.from_scale(Vector3(0.75 - 0.18 * k, 0.8 - 0.15 * k, 0.6)), {look = Kit.SOUND, tint = Color(0.9, 0.62, 0.22), tint2 = Color(1.0, 0.97, 0.85), r = v4(1.0, 0.0)})
		14:    # Bramgar: a spirit of the wild: a bear's head of green light, leaves in its wake
			body(root, "bear", Vector3.ZERO, Basis.from_scale(one * 0.95), {look = Kit.GHOST, tint = Color(0.4, 0.85, 0.35), tint2 = Color(0.95, 1.0, 0.75)})
			body(root, "comet", Vector3(0, 0, 0.1), Basis.from_scale(Vector3(0.9, 0.9, 1.8)), {look = Kit.RIBBON, tint = Color(0.2, 0.5, 0.2), tint2 = Color(0.8, 1.0, 0.6)})
			var spin := _turner(root, 7.0)
			for k in 2:
				body(spin, "autumn", Vector3((1 - 2 * k) * 0.4, 0, -1.2 - 0.3 * k), Basis(Vector3.RIGHT, 0.8) * Basis.from_scale(one * 0.6), {tint = Color(1.0, 0.56, 0.2)})
		15:    # Vespera: one soul, its tail curling after it
			body(root, "wisp", Vector3.ZERO, Basis.from_scale(one * 1.5), {look = Kit.GHOST, tint = Color(0.45, 0.6, 1.0), tint2 = Color(0.85, 1.0, 1.0)})
			body(root, "puff", Vector3(0, 0, 0.2), Basis.from_scale(one * 1.1), {look = Kit.GLOW, tint = Color(0.3, 0.45, 0.7)})

static func _turner(root: Node3D, about_z: float) -> Node3D:
	var n := Node3D.new()
	n.set_meta("turns", Vector3(0, 0, about_z))
	root.add_child(n)
	return n
