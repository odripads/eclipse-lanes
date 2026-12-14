on run
	set proj to "/Volumes/SSDODRI25/bored/godot"
	try
		do shell script "test -d " & quoted form of proj
	on error
		display dialog "Eclipse's drive (SSDODRI25) isn't connected. Plug it in and try again." buttons {"OK"} default button 1 with title "Eclipse" with icon caution
		return
	end try
	set running to true
	try
		do shell script "pgrep -f 'godot --path /Volumes/SSDODRI25/bored/godot$'"
	on error
		set running to false
	end try
	if running then
		display notification "Eclipse is already open." with title "Eclipse"
	else
		do shell script "cd " & quoted form of proj & " && /opt/homebrew/bin/godot --path /Volumes/SSDODRI25/bored/godot > /tmp/eclipse_play.log 2>&1 &"
	end if
end run
