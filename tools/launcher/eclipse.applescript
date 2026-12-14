on run
	set proj to "/Volumes/SSDODRI25/bored/godot"
	try
		do shell script "test -d " & quoted form of proj
	on error
		display dialog "Eclipse's drive (SSDODRI25) isn't connected. Plug it in and try again." buttons {"OK"} default button 1 with title "Eclipse" with icon caution
		return
	end try
	-- the game is open when a Godot process runs this project (the ps line itself never
	-- starts with the Godot path, so it can't match)
	set openCount to do shell script "ps -axo command | grep -c '^/opt/homebrew/bin/godot --path /Volumes/SSDODRI25/bored/godot$' || true"
	if openCount is not "0" then
		display notification "Eclipse is already open." with title "Eclipse"
		return
	end if
	do shell script "cd " & quoted form of proj & " && nohup /opt/homebrew/bin/godot --path /Volumes/SSDODRI25/bored/godot < /dev/null > /tmp/eclipse_play.log 2>&1 &"
end run
