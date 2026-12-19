extends SceneTree
## Prints the online build id (SimBridge.build_id) as "BUILD_ID <id>":
## tools/package_friend_build.sh names it in the zips, so two players can tell they hold
## the same build before they try to play.
##   godot --headless --path godot -s tools/build_id.gd

func _init() -> void:
	call_deferred("_run")

func _run() -> void:
	print("BUILD_ID %s" % SimBridge.build_id())
	quit()
