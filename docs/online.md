# Playing Eclipse online

Two people, each on their own computer, play one match: on the same side against the
bots, or on opposite sides with bots filling the other seats. One player **hosts** and the
other **joins**. A Mac and a Windows PC can play together, for example a host in Medan
and a friend in Jakarta.

You need two things:

1. **The same build of Eclipse on both computers.** The game checks this when your friend
   joins. If the builds differ, it says so and names both versions.
2. **Tailscale on both computers** (free). It lets the two computers find each other
   over the internet. Most Indonesian home connections share one public address between
   many homes (this is called CGNAT), so a friend can't reach your computer directly.
   Tailscale gets around that.

## 1. Get the game to your friend

The host makes both builds on the Mac, from the current code:

```sh
sh godot/tools/package_friend_build.sh
```

This takes a while: it builds the game twice and exports it. It writes two files to
`/Volumes/SSDODRI25/eclipse-builds/`:

- `Eclipse-Windows.zip`: send this to your friend (Google Drive, WeTransfer or similar;
  it is large).
- `Eclipse-macOS.zip`: this is your copy. Unzip it and play `Eclipse.app`. The two zips
  are the same build. A copy you build later from changed code won't match your
  friend's.

**Your friend, on Windows:**

1. Right-click `Eclipse-Windows.zip`, choose **Extract All…**, then open the extracted
   `Eclipse-Windows` folder.
2. Keep `Eclipse.exe`, `Eclipse.pck` and `eclipse_godot.dll` together in that folder.
3. Double-click `Eclipse.exe`. If Windows shows **"Windows protected your PC"**, click
   **More info**, then **Run anyway**. The game isn't signed by a publisher, so Windows
   asks once.

## 2. Install Tailscale (both of you)

1. Download Tailscale from <https://tailscale.com/download>: the Mac app on the Mac, the
   Windows app on the PC. Install it and sign in (a Google account works). Each of you
   uses your own account.
2. **Host:** share your Mac with your friend. Open <https://login.tailscale.com/admin/machines>,
   click the **⋯** menu next to your Mac, choose **Share…**, and send your friend the link.
3. **Friend:** open that link while signed in to Tailscale, and accept. The host's Mac now
   shows in your Tailscale app with an address like `100.101.102.103`.

Keep Tailscale switched on (connected) on both computers while you play.

## 3. Host the match (Mac)

1. Start Eclipse. On the title screen choose **Play Online**, type your name, and click
   **Host a Match**.
2. The room lists this Mac's addresses. Send your friend the **gold** one, labelled
   **Tailscale (share this with your friend)**. It starts with `100.`.
3. The line under the addresses is the router's answer to a request to open the game's
   port. On most Indonesian connections it says the provider shares one address
   (CGNAT). That is expected: Tailscale handles it.
4. If macOS asks whether Eclipse may **accept incoming network connections**, click
   **Allow**.
5. Choose your side (**Dawn** or **Dusk**), your hero and the enemy bots' level. When
   your friend shows up in the list, click **Start the Match**.

## 4. Join the match (Windows)

1. Start Eclipse, choose **Play Online**, type your name and click **Join a Match**.
2. Type the host's Tailscale address (`100.x.y.z`). Leave the port as `24680` (the host
   uses that port too). Click **Connect**. The game remembers the address for next time.
3. If **Windows Defender Firewall** asks about Eclipse, tick **both Private networks and
   Public networks**, then click **Allow access**.
4. In the room, choose your side and hero, then wait for the host to start.

## During the match

- **The ping readout**, at the top right next to the pause button, shows how long a
  message takes to reach the host and come back. For the host, it shows the slowest
  friend. A green dot means under 90 ms: smooth. Yellow means under 160 ms: fine, though
  orders feel a little late. Red means above 160 ms: laggy.
- **Why orders wait.** Both computers run the whole match and must step it identically.
  So an order (a click, a spell, a purchase) takes effect a moment later on both
  computers at once: about half the ping plus a little, 67 to 200 ms. Below about
  100 ms of ping you won't notice.
- **"Waiting for <name>"** means one computer fell behind. The match waits for it, up to
  5 seconds, then carries on. The slow computer catches up quickly behind a **Catching up
  with the match** screen.
- **Esc.** The host's Esc pauses the match for both players. The guest's Esc opens the
  menu while the match goes on.
- **Pings** (Alt+click) and the **chat wheel** reach your own team only.
- **F9** still records the screen on the Mac, as usual.

## If someone drops

- If the guest's connection drops, or the guest chooses **Leave the Match**, a bot takes
  over their hero straight away.
- To come back, click **Rejoin the Match** on the **Disconnected** screen. You can also go
  to Play Online, then Join, with the same address. The game fast-forwards to the
  present and gives the hero back.
- If the host leaves, the match ends for everyone and shows **Host Left**.

## Troubleshooting

**"Couldn't reach … on port 24680" or "No answer from …"**
- Check that Tailscale is switched on and signed in on both computers, and that the
  friend's Tailscale app lists the host's Mac.
- Check that the host is in the room (**Host a Match**) and that the friend typed the
  host's **Tailscale** address (`100.…`), not a `192.168.…` one.
- **Windows firewall:** open Control Panel, then **Windows Defender Firewall**, then
  **Allow an app or feature through Windows Defender Firewall**. Click **Change
  settings**, find Eclipse, and tick **Private** and **Public**.
- **Mac firewall:** open System Settings, then **Network**, then **Firewall**, then
  **Options…**. Set Eclipse to **Allow incoming connections**.

**"Different versions of Eclipse"**: the two computers have different builds. The host
runs `package_friend_build.sh` again and sends the new Windows zip, and both play the new
build. The bottom line of the Play Online screen shows your build, so you can compare.

**The ping stays red.** Tailscale may be relaying the traffic instead of connecting the
two computers directly. Open Terminal (Mac) or Command Prompt (Windows) and type
`tailscale ping 100.x.y.z` (the other computer's address). If it says "via DERP", the
traffic is relayed, which is slower. Restarting Tailscale on both computers often gets a
direct connection. Avoid big downloads or video calls while you play.

**"A match is under way"**: you can join only while the host is in the room. You can
also rejoin a match you were already in.

**"Out of Sync"**: the two computers worked out different results. That is a bug in
Eclipse, not your connection. Please report it with both players' log files: on the Mac in
`~/Library/Application Support/Godot/app_userdata/`, on Windows in
`%APPDATA%\Godot\app_userdata\`, in the folder named after Eclipse, under `logs`.

## How it works (for the curious)

Both computers run the same simulation. Only the players' orders travel, as small
commands. The host collects them and sends everyone the list of orders for each sim
tick a few ticks ahead, and no computer steps past the last tick the host has handed
out. So both computers apply the same orders at the same tick and stay identical. Every
second, each computer sends the host a fingerprint (a hash) of the whole match state,
and the host compares them. Any difference stops the match and says so, rather than
letting it drift. The sim uses the same math library on the Mac and on Windows, so
both machines compute bit-identical results.

The two-process test plays a match between two copies of the game on one machine, with
a simulated Medan–Jakarta line (40 ms each way, ±15 ms jitter, 1% loss):
`sh godot/tools/nettest.sh` (it prints `NETTEST PASSED`).
