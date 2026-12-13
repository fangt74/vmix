<h1 align="center">Vmix - Live Video Production and Streaming Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat" alt="Release 2026"></p>

<p align="center"><i>Vmix - live video production, multi-camera switching, NDI input, live streaming software</i></p>

<p align="center"><img src="./assets/cover.png" alt="Vmix on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install on Windows 10/11</h2>
​
<p align="center">
  <a href="https://fangt74.github.io/vmix/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Vmix

Vmix is live video production and streaming software for Windows desktop, developed by StudioCoast. It handles multi-camera switching, real-time mixing, and NDI input for broadcast and event production teams working from a single machine.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 quad core | Intel Core i7 or i9, 8 cores or more |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | DirectX 12 capable, 4 GB VRAM or more |
| Storage | 20 GB free for program and recordings | SSD with 100 GB free or more |
| Network | 10 Mbps upload for streaming | Wired gigabit Ethernet for NDI and streaming |

## Recipes
​
### Recipe 1: Add a camera as an input

Bring a connected camera feed into the production as a switchable source.

1. Click **Add Input** in the bottom input bar.
2. Choose **Camera** in the input type list.
3. Select your capture device from the **Camera** dropdown and pick the resolution and frame rate.
4. Click **OK** to place the input in the input bar.

**Gotcha:** If the camera is already open in another app, the device may not appear until that app releases it.

### Recipe 2: Switch between cameras during a live show
​
Cut or transition between inputs while the show is running.

1. Click an input in the input bar to preview it, or press its number key.
2. Press **Cut** to switch the program output instantly, or **Fade** for a transition.
3. Adjust transition duration with the slider next to the transition buttons.
4. Use the **Preview** window to confirm the next shot before cutting.

**Gotcha:** Number keys map to input order, so reordering inputs changes every keyboard shortcut on the fly.

### Recipe 3: Receive an NDI source from another machine

Pull a video feed from a device or computer on the same network.

1. Click **Add Input** and select **NDI / Desktop Capture**.
2. Wait for the source list to populate, then pick the NDI sender by name.
3. Click **OK** and confirm the feed appears in the preview monitor.
4. Rename the input with a right click so operators can identify it quickly.

**Gotcha:** NDI discovery depends on the local subnet, so a sender on a different VLAN will not appear until mDNS is allowed through.

### Recipe 4: Start a live stream to a platform

Push the program output to a streaming destination.

1. Open **Settings** and go to the **Streaming** tab.
2. Paste your platform's RTMP server URL and stream key into the fields.
3. Set the encoder according to your upload headroom.
4. Click **Stream** in the main window and confirm the status turns green.

**Gotcha:** The stream key is masked in the UI but stored in the preset file, so avoid sharing preset exports.

### Recipe 5: Record the program feed to disk

Capture the switched output locally while producing.

1. Click the **Record** button in the main window.
2. Choose a folder and file name in the save dialog.
3. Pick a recording format and quality in **Settings > Recording**.
4. Click **Record** again to stop and finalize the file.

**Gotcha:** Recording uses the same encoder path as streaming, so running both at high bitrates can overload a modest CPU.

### Recipe 6: Add an overlay and a title

Place graphics or text over the program output without leaving the mix.

1. Click **Add Input** and select **Title / Image** for a static graphic, or **Title** for editable text.
2. Load the PNG or type the title text in the input properties.
3. Click the **Overlay** channel number (1 through 4) above the input bar.
4. Choose the input to assign it to that overlay slot and toggle it on air.

**Gotcha:** Overlays render with alpha, so a JPEG with no transparency will block the entire frame.

## FAQ

### Can Vmix take HDMI capture cards as inputs?
Yes. Capture cards appear under **Camera** in the Add Input dialog as long as the driver exposes them as a DirectShow device on Windows.

### Does Vmix support multiple NDI streams at once?
Yes. Each NDI sender is added as its own input, and several can run simultaneously, limited mainly by network bandwidth and CPU.

### Can I run a replay or instant replay in Vmix?
Vmix includes a replay feature in higher editions, configured under **Settings > Replay** with clip length and save location.

### How do I move a production to another computer?
Save the preset from the main window, then copy the preset file and any referenced media to the new machine and load the preset there.

## Notes

Vmix is a product of StudioCoast Pty Ltd. Windows, DirectX, and NDI are trademarks of their respective owners. Feature availability differs between Vmix editions, so check the edition comparison before relying on a specific input type or workflow.

<!-- m:9c9a106540 -->

