<h1 align="center">Novation Components - Synth Patch Librarian and Content Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat" alt="Release 2026"></p>

<p align="center"><i>Novation Components - synth patch librarian, preset pack manager, device sync, content manager</i></p>

<p align="center"><img src="./assets/cover.png" alt="Novation Components on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Setup on Windows 10/11</h2>
​
<p align="center">
  <a href="https://pixellabs554.github.io/novation-components/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Novation Components

Novation Components is the official desktop librarian and content manager from Novation (Focusrite Group). It lets owners of Novation hardware browse and organize presets, download content packs, and sync sounds between the desktop library and connected devices.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Broadband connection for pack downloads | Wired or stable Wi-Fi |
| Storage | 500 MB free | 2 GB free for sample packs |
| Device | USB 2.0 port | Powered USB 2.0 hub for multiple devices |

## Recipes

### Recipe 1: Back up every preset on a connected device

Save your hardware patches to the local library before a firmware update.

1. Connect the device by USB and power it on.
2. Open Components and select the device in the sidebar.
3. Click the device's patch list, press Ctrl+A, then choose Download to Library.
4. Confirm the destination folder and wait for the progress bar to finish.

**Gotcha:** Patches marked as factory-protected may export as read-only files until you duplicate them first.

### Recipe 2: Install a downloaded pack onto a device

Move a pack from your Components account onto the hardware.

1. Open the Content tab and click Download next to the pack.
2. Wait for the pack to appear in your local Packs library.
3. Drag the pack onto your device in the sidebar, or use Send to Device.
4. Choose the target slot range and confirm the overwrite prompt.

**Gotcha:** Sending a pack overwrites the selected slots without an undo, so export those slots first.

### Recipe 3: Sync a single edited patch back to the desktop

Capture a tweak made on hardware before it is lost.

1. Connect the device and select it in the sidebar.
2. Click Get from Device to pull the current patch list.
3. Select the edited patch and click Save to Library.
4. Name the file and pick a collection folder.

**Gotcha:** If you edited the patch in a temporary slot, power-cycling the device may erase it before you sync.

### Recipe 4: Organize presets into collections
​
Group sounds by project, genre, or setlist.

1. Right-click the Library pane and choose New Collection.
2. Name the collection after the project or set.
3. Multi-select patches and drag them into the collection.
4. Optional: use tags to filter before dragging.

**Gotcha:** A patch can live in several collections at once, but deleting it from the library removes all references.

### Recipe 5: Restore a factory sound after an accidental overwrite

Recover a default patch you replaced.

1. Open the Content tab and locate the Factory Content or original pack.
2. Download it if it is not already cached locally.
3. Select the specific patch and click Send to Device.
4. Choose the corrupted slot and confirm.

**Gotcha:** Factory content downloads require an active internet connection and a signed-in Components account.

### Recipe 6: Export your library to a folder for archiving

Keep an offline copy of every patch outside the app database.

1. Select all patches in your Library with Ctrl+A.
2. Right-click and choose Export.
3. Pick a destination folder and a .syx or native format.
4. Optional: zip the folder for offsite storage.

**Gotcha:** Exporting to .syx flattens collection structure, so keep a separate backup of the database folder if you rely on collections.

## FAQ
​
### Can I use Components without an internet connection?

Browsing, editing, and syncing patches already in your library works offline. Downloading new packs and factory content requires a connection and a signed-in account.

### Does Components overwrite the patches already on my device when I sign in?

No. Signing in only affects the desktop library and available downloads. Nothing is written to hardware until you explicitly send patches or packs to a device slot range.

### Which file formats can I import into the library?

Components imports native Novation patch files and standard .syx SysEx dumps. Imported .syx files land in the library as individual patches, not as a pack.

### Can I run Components on two computers with the same account?

Yes. Sign in on both machines and each keeps its own local library. Content you download is tied to your account, but patches saved locally do not sync automatically between computers.

## Notes

Novation and Components are trademarks of Focusrite Audio Engineering Ltd. Novation hardware names referenced here belong to their respective owners. This page describes the official Windows desktop application only.

<!-- m:e33b5e8c1a -->
