class_name LoadingScreen
extends CanvasLayer
## What shows while a match prepares (Battle._load): the painted loading art (Tharvok
## rising from its pit) with a slow push-in, the hero and mode, a progress bar fed by the
## load's stages, and a gameplay tip that changes every few seconds, all in the dark band
## at the foot of the painting. The art was requested on a worker thread by the menu
## (or by Battle for harness runs); `take` only waits if that load is still running.

## Short tips about the rules as the sim runs them (src/sim.rs).
const TIPS: Array[String] = [
	"Land the killing blow on enemy creeps: every last hit pays gold.",
	"Attack your own creeps below half health to deny them: the enemy gets no gold and half the experience.",
	"Towers below half health can be denied too, and then the enemy team gets none of their gold.",
	"Experience is shared by every allied hero nearby, with a bonus for each extra hero.",
	"Attack an enemy hero inside their tower's range and the tower locks onto you. Watch for the red line.",
	"Attack an enemy hero and the enemy creeps near you turn on you for a couple of seconds.",
	"A lane's inner tower can't be hurt while the outer tower in front of it stands.",
	"The enemy core opens once the base tower of any one lane has fallen.",
	"A fallen tower pays every hero on the team, and extra to the hero who lands the last hit.",
	"Ending an enemy's killing streak pays a shutdown bounty on top of the kill.",
	"If a tower or creep lands the final blow, the last enemy hero to hit the victim gets the kill.",
	"Every other hero who hit a fallen enemy in its last ten seconds earns assist gold.",
	"Dying costs gold, and the wait to respawn grows with your level and the match clock.",
	"Buy back to rejoin a fight at once. Buyback then needs four minutes to recharge.",
	"The Gloamwell rises in the river every two minutes. Hold its ring for three seconds to claim it.",
	"The Gloamwell's Favor lasts a minute: harder-hitting spells and faster feet for your whole team.",
	"With both teams inside the Gloamwell's ring, nobody's claim moves. Drive the enemy out.",
	"Groves block sight: each team sees only what its own heroes, creeps and buildings see.",
	"Your fountain heals you fast. The enemy fountain burns heroes who come too close.",
	"Shop at your fountain or while you wait to respawn. You can carry six items.",
	"Upgrades use the parts you already carry, so you only pay for what is missing.",
	"Sold items return half their price.",
	"Items with a use go on keys 1 to 6. A Clearwater Charm washes off roots, silences, slows and poisons.",
	"Tap F1 to centre the camera on your hero; hold it to follow your hero until you let go.",
	"C sends your own courier out with your stash; Shift + C calls it home.",
	"Your ultimate unlocks at level 6, with new ranks at levels 11 and 15.",
	"Creep waves march from both bases every 30 seconds.",
	# The jungle and Tharvok (CAMP_FIRST, CAMP_PERIOD, BOSS_RESPAWN, BOSS_BOUNTY,
	# EMBER_REVIVE, EMBER_LIFE, PEARL_TIME in src/sim.rs).
	"Jungle camps fill at 0:30, then on every minute mark if nobody stands in their spawn box.",
	"Pull a camp out of its box just before the minute mark and a fresh set spawns there: a stack.",
	"Tharvok pays 150 gold to every hero on the team that slays him, and 150 more for the last hit.",
	"Tharvok grows stronger every minute. He rises again 8 to 11 minutes after he falls.",
	"Die holding the Tide Ember and you rise where you fell 5 seconds later. It fades 5 minutes after Tharvok falls.",
	"Tharvok's second fall also leaves a Deep Pearl. Drink it on V to heal to full over 5 seconds; damage breaks it.",
	# The tiers and the Watchlight (UPHILL_MISS, HIGH_GROUND_REVEAL, WARD_LIFE, WARD_STOCK
	# in src/sim.rs, WARD_SIGHT in src/vision.rs).
	"You can't see up onto higher ground, and attacks from below miss one time in four.",
	"Attacking down from high ground shows you to the enemy below for a second.",
	"Press a Watchlight's slot key, then click to plant it. It sees over cliffs and trees for 6 minutes.",
	# The Lodestar Scroll (TP_CHANNEL, cooldown 70 s, src/economy.rs)
	"Press T, then click a friendly tower or your fountain: 3 seconds later a Lodestar Scroll takes you there.",
	"You start with a Lodestar Scroll and get one more each time you die. A stun or any order breaks the read.",
	"The shop holds a few Watchlights per team and restocks one every 90 seconds.",
	"A Watchlight standing in a camp's spawn box stops the camp from filling.",
	"Tharvok's pit is low ground: watch it from the rim, where his blows up at you can miss.",
]
## Seconds each tip stays up, and its fade in and out.
const TIP_TIME := 6.0
const TIP_FADE := 0.4
const DARK := Color(0.01, 0.015, 0.025)
## The tip the next loading screen opens with, so each load shows a new one.
static var _next_tip := -1

var hero := 0
var practice := false
## The load's real progress (0..1), set by Battle._load at each stage; the bar eases to it.
var progress := 0.0
## Shortest time on screen once loaded (interactive play, so the art and a tip register);
## 0 in harness and smoke runs. A key or click once loaded ends it early.
var hold := 0.0
var root: Control
## Text drawn straight onto the art this frame (see Art.say), for the probe.
var said: Array = []
var _tex: Texture2D
var _bar := 0.0
var _t := 0.0
var _tip := 0
var _tip_t := 0.0
var _skipped := false

func setup(h: int, practice_mode: bool, min_seconds := 0.0) -> void:
	hero = h
	practice = practice_mode
	hold = min_seconds
	layer = 50
	_tex = Art.take(Art.LOADING)
	if _next_tip < 0:
		_next_tip = randi() % TIPS.size()
	_tip = _next_tip
	_next_tip = (_next_tip + 1) % TIPS.size()
	root = Control.new()
	root.set_anchors_preset(Control.PRESET_FULL_RECT)
	root.mouse_filter = Control.MOUSE_FILTER_STOP
	root.draw.connect(_draw)
	add_child(root)

## True once the load has finished and the screen may go (see `hold`).
func finished() -> bool:
	if progress < 1.0:
		return false
	return hold <= 0.0 or (_bar >= 0.999 and (_t >= hold or _skipped))

func tip() -> String:
	return TIPS[_tip]

func _process(dt: float) -> void:
	_t += dt
	# ease toward the real progress, but cover at least a whole bar a second so it never crawls
	_bar = move_toward(_bar, progress, maxf(dt * 1.0, (progress - _bar) * (1.0 - exp(-5.0 * dt))))
	_tip_t += dt
	if _tip_t >= TIP_TIME:
		_tip_t = 0.0
		_tip = _next_tip
		_next_tip = (_next_tip + 1) % TIPS.size()
	root.queue_redraw()

func _input(e: InputEvent) -> void:
	var press: bool = (e is InputEventKey and e.pressed and not e.echo) or (e is InputEventMouseButton and e.pressed)
	if press and progress >= 1.0:
		_skipped = true
	if press or e is InputEventMouseMotion:
		get_viewport().set_input_as_handled()

## The scrims under the loading screen's text: [axis, from, to, colour, alpha, alpha].
static func scrims(vp: Vector2) -> Array:
	return [
		[1, vp.y - 330.0, vp.y - 175.0, DARK, 0.0, 0.84],
	]

func _draw() -> void:
	var vp := root.get_viewport_rect().size
	var full := Rect2(Vector2.ZERO, vp)
	said.clear()
	root.draw_rect(full, DARK)
	if _tex:
		# a slow push-in toward Tharvok and the heroes, 2% over 20 s
		var push := 1.0 + 0.02 * smoothstep(0.0, 20.0, _t)
		Art.cover(root, _tex, full, push, Vector2(0.5, 0.4))
	Art.vignette(root, full, 0.5)
	for s in scrims(vp):
		Art.band(root, full, s[0], s[1], s[2], s[3], s[4], s[5])
	var x := 120.0
	var end := vp.x - 120.0
	# the hero and the mode
	var title := Defs.HEROES[hero].to_upper()
	Art.say(root, said, title, Vector2(x, vp.y - 146), 42, Defs.GOLD, Ui.display(), 4)
	var nw := Ui.width_of(title, 42, Ui.display())
	Art.say(root, said, Defs.TITLES[hero], Vector2(x + nw + 20, vp.y - 148), 22, Defs.LIGHT, null, 2)
	var mode := "Practice pace" if practice else "Standard"
	Art.say(root, said, mode, Vector2(end - Ui.width_of(mode, 19, Ui.bold()), vp.y - 148), 19, Defs.SOFT, Ui.bold(), 2)
	# progress
	var bar := Rect2(x, vp.y - 124, end - x, 8)
	root.draw_rect(bar.grow(2), Color(0, 0, 0, 0.6))
	root.draw_rect(bar, Color(0.1, 0.13, 0.16, 0.9))
	var fill := Rect2(bar.position, Vector2(bar.size.x * clampf(_bar, 0.0, 1.0), bar.size.y))
	root.draw_rect(fill, Defs.GOLD_DEEP)
	root.draw_rect(Rect2(fill.position, Vector2(fill.size.x, 3)), Color(Defs.GOLD, 0.9))
	if _bar < 0.999 and fill.size.x > 2.0:
		var head := Vector2(fill.end.x, bar.get_center().y)
		root.draw_circle(head, 9.0, Color(Defs.GOLD, 0.25))
		root.draw_circle(head, 4.0, Color(Defs.LIGHT, 0.85))
	var status := "Preparing the Vale…" if progress < 1.0 else "The Vale awaits"
	Art.say(root, said, status, Vector2(x, vp.y - 88), 18, Defs.SOFT, null, 2)
	var pct := "%d%%" % roundi(clampf(_bar, 0.0, 1.0) * 100.0)
	Art.say(root, said, pct, Vector2(end - Ui.width_of(pct, 18, Ui.bold()), vp.y - 88), 18, Defs.GOLD, Ui.bold(), 2)
	# the tip, fading between tips
	var a := clampf(minf(_tip_t, TIP_TIME - _tip_t) / TIP_FADE, 0.0, 1.0)
	if _tip_t < TIP_FADE and _t < TIP_FADE:
		a = 1.0  # the first tip is there from the first frame
	Art.say(root, said, "T I P", Vector2(x, vp.y - 40), 16, Color(Defs.GOLD, a), Ui.bold(), 2)
	Art.say(root, said, TIPS[_tip], Vector2(x + 64, vp.y - 40), 23, Color(Defs.LIGHT, a), null, 2)
