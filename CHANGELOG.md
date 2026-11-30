# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Party: memes from a Discord call.** A new section on the home ring. Connect Discord, turn on "Let friends fire my memes" and stay in a voice call: friends click Join on your Discord profile (or ask to join from their own Party), see your memes with tiny previews and click one to play it on your PC as if you had pressed its shortcut. The sound reaches the call through the Memeboard sound output (pick VB-Cable), and the image is seen if you share your screen.
  - Only people in your voice call can fire, when Discord says who's in it. Each request can be allowed for this call, always, denied or blocked; allowed people are "ask for permission" (asked again in every new call) or "always", and you can switch or forget them any time.
  - Your Discord friends are listed with their avatar and status, who is in your call, and who is sharing a memeboard you can ask to join. You can be in several friends' memeboards at once.
  - Friends need KawaGIIF too. For now Discord limits how many memes can be fired (each meme is one message; previews are sent once per friend).
  - Built on the Discord Social SDK, which is loaded only if its DLL is present: a build without it works as before.
- **Party animation: copies of this meme.** Besides tiny pop-ups of your saved memes at random, a Party can now be made of copies of the meme itself.
- **Bounce settings.** The Bounce animation gets its hop height, hop time and how much it squashes on landing.
- **The version in Settings**, under the side column.
- **Remove green screen.** Memes and placed animations detect a green-screen background on their own and key it out; a checkbox in the meme editor and in the Editor's properties turns it on or off.
- **Sticker outline.** A checkbox beside it draws a white border around the picture's shape, like a sticker.
- **Animated PNG (APNG)**, `.png` or `.apng`: it keeps its animation (the automatic shrink used to flatten big ones to their first frame), animates in the Library on hover and a meme lasts one loop of it.
- **WebM videos**, transparent ones included (VP8, VP9 or AV1), in the Library, the Editor and memes. Their own sound isn't played: a WebM meme takes a sound of its own.

### Changed

- The Library's music mascot is a new drawing, with a calmer sway and fewer, slower notes.
- The meme editor's first block loses its "What it shows and plays" title.

### Fixed

- The Memeboard screen can be previewed in a plain browser again (the browser mock was missing its settings).

## [0.1.3] - 2026-11-23

### Added

- **Memeboard**, a new section on the home ring. A meme pairs an image, GIF or video with a sound, an animation (pop, still, DVD bounce, bounce, shake, cross the screen, fall, or a path you record with the mouse) and a global shortcut.
  - Up to 10 shortcuts, `Ctrl+AltGr+1` … `Ctrl+AltGr+0` by default. Windows and common app shortcuts are refused, and one already taken by another app is flagged instead of failing silently. `Ctrl+AltGr+Backspace` stops everything. Win + a number works too: while a meme has it, it takes over opening that pinned taskbar app, and releasing Win doesn't open the Start menu.
  - The shortcuts are read with a keyboard hook that tells a real Ctrl from AltGr, so AltGr alone still types its character (`|`, `@`, `#`…) and only Ctrl+AltGr plays the meme. While a shortcut is being recorded they are paused, and a combination another meme already has is refused.
  - Cross the screen can come in from a random side and Cross and Fall at a random position, picked anew on each play.
  - Images and sounds can be imported straight from the meme editor, with the button or by dropping files on it.
  - A video can be cut to the part you want, like in a video editor: drag the two ends of a strip of its frames (or the window between them) while a viewer above shows the frame under the end you drag. The part can be played with its sound, and the viewer opens bigger. The meme loops that part, sound included.
  - "Appears at" has an **Exact spot**: a big screen in the monitor's shape opens and a click or a drag puts the meme there, drawn at its real size.
  - A meme card's picture can be seen bigger with the button in its corner.
  - Two more animations: **Party** fills the screen with tiny pop-ups of all your saved memes (5–60), and **Combo** sits in a corner with a fighting-game counter (up to x99) whose pixel-art flames grow every few presses, from a faint glow to blue fire, and die down when you stop.
  - The podium is drawn by hand in the app's colours, with the top memes glowing and sparkling.
  - In Party, videos play too (up to 12 at once; the rest show their poster).
  - In Fall, a meme falls once over the whole time, slower the longer the meme, and never starts over, whatever the animation speed.
  - In Combo, the flame box is always the same size and always inside the screen; the flame drawn in it grows and burns brighter with each tier. The first press pops the meme in, later presses give it a small button-like press, and its Time slider is how long the combo lasts.
  - A meme's plays start over when its image or sound is changed.
  - A meme set to "Add another on top" says so in its editor when "Memes at once" is 1 in the Memeboard settings, since then each press can only replace the last one.
  - The meme editor's pickers are a scrolling grid with the Library's search, sort and tag filter, so a library of hundreds is easy to browse.
  - A meme still plays when Windows has no cursor to report (a locked screen, a Stream Deck press): it shows on the main monitor.
  - A meme lasts as long as its sound (a video uses its own), 20 s at most; the visual loops until the sound ends.
  - Sounds can go to another output, such as a virtual cable (VB-Cable) to play them in a voice chat, or to the speakers and that device at once.
  - 1 meme at a time by default, up to 10 in the settings; a meme that wouldn't fit in the free memory is not played.
  - Cooldown, what pressing again does (restart, stack, ignore), random speed and pitch, and presets to reuse a look and behaviour.
  - A podium of the most played memes.
  - `KawaGIIF.exe --fire-meme "name"` plays a meme from a Stream Deck or a script.
- MP3, WAV and OGG files in the Library, shown as cassettes in their own tab.

### Changed

- The Library, the editor's Storage panel and the meme pickers show small thumbnails instead of the original files: GIFs and animated WEBPs move only under the pointer, and videos show a poster until hovered. With a large library this cuts the app's memory use a lot.
- The home ring shows only big icons; hovering a sector lights its neon edge, the icon steps inwards and the name flickers on along the edge.
- Filled buttons (Save, Update, Import, Done…) drop the purple-to-pink gradient for the sliders' pen hatch inside a hand-drawn outline: the hatch slides under the pointer and the two strokes meet when pressed.
- The meme editor is tidier: every choice chip is the same size, one gap between every block, the random pitch sits under the sliders of "General configuration", both media pickers are the same height, and the note about a video's sound is gone.
- Shake is calmer: it sways about four times a second instead of eight, by a share of the meme's own size, and low intensities stay subtle.
- The Library's Audio tab has its own chibi: one with headphones that rises from the corner up to mid-torso, sways to the beat and lets music notes float out of the headphones (still when animations are off).
- Imports now read each file's real codec (audio track and first packet, image header, first GIF frame, MP4 tracks) instead of trusting its first bytes, so a renamed or corrupt file is refused.

## [0.1.2] - 2026-10-28

### Fixed

- Updating from the app failed with "the update signature does not specify the version it was signed for". Release 0.1.1 was signed with a Tauri CLI that doesn't record the version, so the updater refused it; this release is signed with CLI 2.12, which does. Install 0.1.2 instead of 0.1.1.

## [0.1.1] - 2026-10-28

### Added

- Import by dragging files from Explorer onto the Library or the editor's Storage panel.
- Import from the editor's Storage panel.
- Rotation slider in the editor, with a reset icon on each slider.
- Ctrl or Shift+click enters selection mode in the Library.

### Changed

- The Library shows at least five cards per row.
- Changing the language no longer reloads the app.
- "Hide as icon" is now "Minimize to tray".
- The control window opens larger, fitted to the monitor.
- Tag manager: icon-only rename and delete buttons, more room for names.
- Oversized PNG, JPEG and WEBP images are shrunk in the background after import.

### Fixed

- Overlays caught clicks a few pixels beyond their visible area; they now only take clicks on the media itself and its handles.
- The sort menu was cut off.
- Undo stayed enabled with nothing to undo.

### Security

- Imported files are checked by content, size and dimensions, both before and after copying; the extension alone is not trusted.
- The app only deletes files inside its own media folder, and only from the control window.

## [0.1.0] - 2026-10-26

### Added

- Place GIF, WEBP, PNG, JPEG, MP4 and SVG files as transparent, always-on-top overlays on the desktop.
- Visual editor: place, drag, resize, nudge and rotate animations, with per-overlay opacity and playback speed.
- Media library: import files, rename them, tag them and filter by tag, type or name.
- The saved desktop layout is restored on launch, and the app can start with Windows.
- English and Spanish interface.
- Custom UI font, text size and control-window zoom.
- Custom loading-screen image and an optional mascot.
- The app checks GitHub for updates at launch: Home shows a card with the new version, and installing it is optional.
- Single instance: launching the app a second time just shows the control panel again.
- No taskbar or Alt+Tab entry; closing the window hides it to the system tray.
- `Ctrl+Alt+Esc` (or `AltGr+Esc`) toggles click-through on every overlay at once: one press makes them clickable, the next one click-through again.

### Fixed

- Launching a second instance crashed with `0xC0000409`; a second launch now just shows the control panel (tauri-plugin-single-instance).
- Overlays fell behind the taskbar after a focus change; they are now raised every 2 s and on every foreground change.
- A thin white strip showed at the top of the overlays on Windows 11 when switching between edit mode and other tabs.

[0.1.3]: https://github.com/purgemebaby/KawaGIIF/releases/tag/v0.1.3
[0.1.2]: https://github.com/purgemebaby/KawaGIIF/releases/tag/v0.1.2
[0.1.1]: https://github.com/purgemebaby/KawaGIIF/releases/tag/v0.1.1
[0.1.0]: https://github.com/purgemebaby/KawaGIIF/releases/tag/v0.1.0