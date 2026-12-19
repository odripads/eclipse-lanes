# Playing Eclipse online

Up to ten people, each on their own computer, play one match: all on the same side
against the bots, or split any way between **Dawn** and **Dusk**. Bots fill the empty
seats. One player **hosts** and the others **join**. Macs and Windows PCs can play
together.

You need two things:

1. **The same build of Eclipse on every computer.** The game checks this when a friend
   joins. If the builds differ, it says so and names both versions.
2. **Tailscale on every computer** (free). It lets the computers find each other over
   the internet. Most Indonesian home connections share one public address between many
   homes (this is called CGNAT), so a friend can't reach your computer directly.
   Tailscale gets around that.

**Who should host?** The match runs through the host's computer and ends if the host
leaves. Pick the person with the steadiest internet (a cable beats Wi-Fi) and a fast
computer. Nine friends need about 0.4 Mbps of the host's upload, and a short burst of
2 Mbps when someone reconnects.

## 1. Get the game (everyone)

Download the game from the same page at the same time, so you all have the same build:

- Windows PC: `Eclipse-Windows.zip`
- Mac with an Apple chip (M1 or newer): `Eclipse-macOS.zip`

**On a Mac:**

1. Double-click `Eclipse-macOS.zip`, then drag `Eclipse.app` into **Applications**.
2. Open it. macOS says it can't check the app, because the game isn't signed by a
   registered developer. Click **Done**.
3. Open **System Settings**, then **Privacy & Security**, scroll down to the message about
   Eclipse and click **Open Anyway**. You only do this once.

**On Windows:**

1. Right-click `Eclipse-Windows.zip`, choose **Extract All…**, then open the extracted
   `Eclipse-Windows` folder.
2. Keep `Eclipse.exe`, `Eclipse.pck` and `eclipse_godot.dll` together in that folder.
3. Double-click `Eclipse.exe`. If Windows shows **"Windows protected your PC"**, click
   **More info**, then **Run anyway**. The game isn't signed by a publisher, so Windows
   asks once.

## 2. Install Tailscale (everyone)

1. Download Tailscale from <https://tailscale.com/download>: the Mac app on the Mac, the
   Windows app on the PC. Install it and sign in (a Google account works). Everyone
   uses their own account.
2. **Host:** share your computer with your friends. Open
   <https://login.tailscale.com/admin/machines>, open the **⋯** menu next to your computer
   and choose **Share**. On the **Copy invite link** tab, turn on **Reusable link** if you
   have more than one friend, copy the link and send it to them. Send it only to people
   you trust: anyone with the link can connect to your computer through Tailscale.
3. **Friends:** open that link while signed in to Tailscale, and accept. The host's computer
   now shows in your Tailscale app with an address like `100.101.102.103`.

Keep Tailscale switched on (connected) on every computer while you play.

## 3. Host the match

1. Start Eclipse. On the title screen choose **Play Online**, type your name, and click
   **Host a Match**.
2. The room lists this computer's addresses. Send your friends the **gold** one, labelled
   **Tailscale (share this with your friend)**. It starts with `100.`.
3. The line under the addresses is the router's answer to a request to open the game's
   port. On most Indonesian connections it says the provider shares one address
   (CGNAT). That is expected: Tailscale handles it.
4. If macOS asks whether Eclipse may **accept incoming network connections**, click
   **Allow**.
5. Choose your side (**Dawn** or **Dusk**), your hero and the enemy bots' level. When
   everyone is in the list, click **Start the Match**. Nobody can join after that, except
   players who dropped out.

## 4. Join the match

1. Start Eclipse, choose **Play Online**, type your name and click **Join a Match**.
2. Type the host's Tailscale address (`100.x.y.z`). Leave the port as `24680` (the host
   uses that port too). Click **Connect**. The game remembers the address for next time.
3. If **Windows Defender Firewall** asks about Eclipse, tick **both Private networks and
   Public networks**, then click **Allow access**.
4. In the room, choose your side and hero, then wait for the host to start. If the other
   side is full, click it anyway: you swap as soon as someone there clicks yours.

## During the match

- **The ping readout**, at the top right next to the pause button, shows how long a
  message takes to reach the host and come back. For the host, it shows the slowest
  friend's. A green dot means under 90 ms: smooth. Yellow means under 160 ms: fine, though
  orders feel a little late. Red means above 160 ms: laggy.
- **Why orders wait.** Every computer runs the whole match and must step it identically.
  So an order (a click, a spell, a purchase) takes effect a moment later on all of them at
  once: about half the ping plus a little, 67 to 200 ms. Below about 100 ms of ping you
  won't notice. With five players or more, the slowest quarter of the lines don't set the
  pace for everyone: those players feel a little more delay themselves.
- **"Waiting for <name>"** means that computer fell behind. The match waits for it, at
  most 2.5 seconds (5 seconds with two or three players), then carries on. Someone who
  keeps falling behind is waited for less and less, so one bad connection can't keep
  stopping the match. Their computer catches up quickly behind a **Catching up with the
  match** screen.
- **Esc.** The host's Esc pauses the match for everyone. Anyone else's Esc opens the menu
  while the match goes on.
- **Fortify** is shared by the whole side. With two or more people on it, the bots leave it
  to you.
- **Pings** (Alt+click) and the **chat wheel** reach your own team only.
- **F9** still records the screen on the Mac, as usual.

## If someone drops

- If a player chooses **Leave the Match**, a bot takes over their hero straight away. If
  their connection goes dead, that takes 5 to 10 seconds.
- To come back, click **Rejoin the Match** on the **Disconnected** screen. You can also go
  to Play Online, then Join, with the same address. The game fast-forwards to the
  present and gives the hero back.
- If the host leaves, the match ends for everyone and shows **Host Left**.

## Troubleshooting

**"Couldn't reach … on port 24680" or "No answer from …"**
- Check that Tailscale is switched on and signed in on both computers, and that the
  friend's Tailscale app lists the host's computer.
- Check that the host is in the room (**Host a Match**) and that the friend typed the
  host's **Tailscale** address (`100.…`), not a `192.168.…` one.
- **Windows firewall:** open Control Panel, then **Windows Defender Firewall**, then
  **Allow an app or feature through Windows Defender Firewall**. Click **Change
  settings**, find Eclipse, and tick **Private** and **Public**.
- **Mac firewall:** open System Settings, then **Network**, then **Firewall**, then
  **Options…**. Set Eclipse to **Allow incoming connections**.

**"Different versions of Eclipse"**: the two computers have different builds. Everyone
downloads the game again from the same page and plays the new build. The bottom line of the Play Online screen shows your build, so you can compare.

**The ping stays red.** Tailscale may be relaying the traffic instead of connecting the
two computers directly. Open Terminal (Mac) or Command Prompt (Windows) and type
`tailscale ping 100.x.y.z` (the other computer's address). If it says "via DERP", the
traffic is relayed, which is slower. Restarting Tailscale on both computers often gets a
direct connection. Avoid big downloads or video calls while you play.

**"A match is under way"**: you can join only while the host is in the room. You can
also rejoin a match you were already in.

**"Out of Sync"** or **"Your game fell out of step"**: the computers worked out different
results. With three players or more, only the odd one out is dropped, and can click
**Rejoin the Match** to replay it and carry on. It's a bug in Eclipse, not your
connection. Please report it with the host's and that player's log files: on the Mac in
`~/Library/Application Support/Godot/app_userdata/`, on Windows in
`%APPDATA%\Godot\app_userdata\`, in the folder named after Eclipse, under `logs`.

## How it works (for the curious)

Every computer runs the same simulation. Only the players' orders travel, as small
commands. The host collects them and sends everyone the list of orders for each sim tick
a few ticks ahead, and no computer steps past the last tick the host has handed out. So
all of them apply the same orders at the same tick and stay identical. Every second, each
computer sends the host a fingerprint (a hash) of the whole match state, and the host
compares them. The sim uses the same math library on the Mac and on Windows, so every
machine computes bit-identical results. Turns and orders are sent twice, so one lost
packet doesn't hold anyone up.

Two tests play real matches between copies of the game on one machine, over simulated
home lines:

- `sh godot/tools/nettest.sh`: two players, 40 ms each way, ±15 ms jitter, 1% loss. It
  prints `NETTEST PASSED`.
- `sh godot/tools/nettest10.sh`: ten players on lines from 8 to 90 ms each way with up to
  3% loss. During the match players freeze, crash, load slowly, lose their line, rejoin
  and quit. It prints `NETTEST10 PASSED`.
