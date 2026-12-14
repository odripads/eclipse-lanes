on run
	set proj to "/Volumes/SSDODRI25/bored/godot"
	try
		do shell script "test -d " & quoted form of proj
	on error
		display dialog "Eclipse's drive (SSDODRI25) isn't connected. Plug it in and try again." buttons {"OK"} default button 1 with title "Eclipse" with icon caution
		return
	end try
	-- the game is open when a Godot process runs this project (grep's own ps line starts
	-- with "grep", so it can't match)
	set openCount to do shell script "ps -axo command | grep -c '^/[^ ]*[Gg]odot --path /Volumes/SSDODRI25/bored/godot$' || true"
	if openCount is not "0" then
		display notification "Eclipse is already open." with title "Eclipse"
		return
	end if
	-- launched through Launch Services as Godot.app (signed by its developers), so macOS's
	-- Screen Recording permission for the in-game recorder belongs to Godot and survives
	-- rebuilds of this launcher
	do shell script "open -n -a /Applications/Godot.app --stdout /tmp/eclipse_play.log --stderr /tmp/eclipse_play.log --args --path " & quoted form of proj
end run
