# ReelForge

A lightweight timeline video editor for Windows, written in Rust. Layout is as follows: media bin on the left, preview in the centre, properties on the right, a full-width multi-track timeline along the bottom, and Export top-right.

## Build

1. Install Rust (MSVC toolchain): https://rustup.rs
2. CD into the folder that you have unzipped ReelForge in.
3. ```cargo build --release```
4. Download an FFmpeg **full** build for Windows (version **7.1 or newer**, e.g. gyan.dev "full" or BtbN GPL build) and copy `ffmpeg.exe` and `ffprobe.exe` next to `target\release\reelforge.exe` (or put them on `PATH`).

The finished program is in the following folder: `target\release\reelforge.exe`.

The release build uses full link-time optimisation, so the last step (compiling ReelForge itself) can take 5 to 15 minutes on one CPU core with little output. For quicker test builds use `cargo build --profile fast`; the program is then in `target\fast\` (copy ffmpeg there too).

## How it works

- UI: `egui`/`eframe` (GPU-rendered, small binary, no web runtime).
- Media decoding, preview frames, recording and final encoding: the FFmpeg executables, so every codec FFmpeg supports is supported (H.264, HEVC, VP8/9, AV1, ProRes, MPEG-2/4, DNxHD, MP3, AAC, Opus, Vorbis, FLAC, WAV, PNG, JPEG, WebP, GIF, BMP, TIFF, ...).
- The Rust side owns the project model, timeline editing, undo/redo and building the FFmpeg filter graph. Preview playback, paused preview and export all use the same filter graph, so what you see matches what you render.

## Features

### Editing
- **Import:** file dialog, multi-select, or drag files onto the window. Video, audio and images.
- **Timeline:** multiple tracks (higher track = on top), drag clips from the bin, move, trim edges, split, delete, snapping, mute/hide per track, zoom (Ctrl+wheel or the Zoom slider), and a **horizontal scrollbar** above the tracks: drag the thumb or click the bar to jump anywhere on the timeline (a red tick shows the playhead). Shift+wheel also scrolls. Zoom out far enough to see about six hours across the timeline.
  - **Select several clips:** drag a box on empty timeline space to select every clip it touches (hold Shift to add to the selection), or Shift+click clips. Drag any selected clip to move them all together (they keep their spacing, and stop at unselected clips instead of overlapping), or press Delete to remove them all.
- **Track collision rules:**
  - Clips on the **same track never overlap**. Dragging a clip onto another slides it to the nearest free spot, trimming stops at the neighbouring clip, and dropping from the media bin lands in the nearest gap.
  - Clips on **different tracks can overlap freely**. They are layered (upper track on top) and their audio is mixed.
- **Per-clip volume** (0-200%) and **audio fade in / fade out**.
- **Canvas presets** (16:9, 9:16, 1:1, 4:3) and frame rate.
- **Playhead snapping:** while you drag the playhead along the ruler it is pulled onto the start or end of any clip (and the timeline start) when it comes within about 20 pixels. A gold marker shows what it snapped to. Hold **Alt** to scrub freely. When you trim a clip's edge, it likewise snaps (about 10 pixels) to the playhead and to other clips' edges, so you can park the playhead on one clip's end and trim another clip to match its length.
- **Save / open projects** (`.rforge`, JSON). The window title shows the project name and a `*` while there are unsaved changes.
- **Unsaved-changes prompt:** closing the window (X, Alt+F4, or File > Exit) with unsaved changes asks whether to Save, Don't save, or Cancel. If the project is already saved, it closes straight away. Cancelling the save dialog keeps the program open.

### Titles
- `+ Title` adds a text clip on the top track. Edit text, font (Segoe UI, Arial, Georgia, Impact, Consolas), size, colour and position (center / lower third / top).
- **Drag the title on the preview** to place it anywhere.
- **Resizable text box:** set Box width / Box height (0 = fit to text), or drag the corner handle on the preview. Text wraps inside a fixed-width box.
- **Solid background:** pick any colour (colour picker or quick swatches) and an opacity from 0-100%. 100% gives a solid box.

### Transitions, effects and animation
- **Transitions** (per clip, in and out): fade, slide left/right/up/down, zoom. Shown as ramps on the clip.
- **Effects** (stackable per clip): colour adjustment, blur, sharpen, grayscale, sepia, invert, vignette, flip H/V, chroma key (green screen), **zoom in / zoom out**.
- **Keyframes:** opacity, scale, position X/Y. Move the playhead over a clip, click `+ Keyframe at playhead`, set the value. Keyframes show as diamonds on the clip and blend linearly.

### Freeze frame, speed and reverse, zoom
- **Freeze frame** (Edit menu, **F**, or the *Freeze frame* section in Properties): park the playhead on a video clip and set how long to hold. The clip is split at the playhead and that single picture is held for the chosen time, so the video looks paused. Later clips on the same track move right to make room. The hold is silent and shows in teal on the timeline. Drag its edges or set its Duration to change the length.
- **Speed and direction** (*Speed & direction* in Properties, video and audio clips):
  - **Speed** slider 0.1x to 16x (plus 0.25x / 0.5x / 1x / 2x / 4x buttons) for the whole clip. The clip gets shorter or longer on the timeline and later clips on the track move with it. Audio is retimed along with the picture (pitch is preserved).
  - **Reverse** plays the clip backwards, audio included.
  - **Change speed between two points:** set From and To (type a time or press *Playhead*), pick a speed and press *Apply to range*. The clip is split at both points and only the part in between changes speed, so you can slow down one moment or speed through a boring stretch. Trimming, splitting and snapping all understand speed and reverse. Timeline labels show `2x`, `0.5x` and `(rev)`.
- **Zoom** (*Effects > + Add effect > Zoom in / Zoom out*): zooms smoothly across the whole clip. Set the Start and End zoom (0.25x to 4x), the Focus X / Y point that stays fixed on screen (0.5 / 0.5 is the centre), and whether the start and end are eased. To zoom in during only part of a video, split the clip first and add Zoom to the piece you want.

### Professional editing tools
- **Edits:** *Properties > Edit tools* has **slip** (change which part of the source plays), **slide** (move a clip while its neighbours absorb the change) and **roll** (move the cut between two touching clips), nudged by a frame or a second. Also **ripple delete** (Shift+Del), **lift** / **extract** the in-out range (Q / W), **extend edit** to the playhead (E), and **insert** / **overwrite** the selected media at the playhead (, and .).
- **In / out points and markers:** I and O set the range (shown as a blue band on the ruler), Alt+X clears it. M drops a marker, Shift+Left/Right jump between markers, and *Mark > Markers list* renames or moves them. Markers and in/out points are snap targets. Export can render only the in-out range.
- **Source monitor** (Y): scrub any clip in the bin, mark a part with Set in / Set out, and insert or overwrite just that part.
- **Jog / shuttle:** L plays, and pressing it again doubles the speed (up to 8x); J halves it while playing, or steps back 1 s when stopped; K pauses.
- **Audio:** per-clip pan, 3-band equaliser, compressor, noise reduction, de-esser, reverb, echo and loudness normalisation (*Properties > Audio effects*), a gain readout in dB, fades, **crossfade into the next clip**, **waveforms** on audio clips, audio-level keyframes, a **loudness meter** (Tools; LUFS, range and true peak) and optional loudness normalisation to a LUFS target on export.
- **Colour:** lift / gamma / gain, temperature and tint, **LUT import** (.cube, .3dl and more), HSL secondary grading by colour band, curve presets, and **video scopes** (U): waveform, RGB parade, vectorscope, histogram.
- **Compositing and effects:** blend modes (multiply, screen, overlay and more), soft-edged rectangle / ellipse masks, glow, lens distortion, rotate, pixelate, film grain, denoise and stabilise (needs an FFmpeg build with vidstab). Keyframes have easing (linear, in, out, in-out, hold), and also cover audio level.
- **Speed ramps:** besides range speed, ramp smoothly between two speeds across a range, with a choice of velocity curve (linear, smooth, fast start, slow start), plus optional frame interpolation for smoother slow motion.
- **Chroma key** now has **spill suppression** to remove the green / blue tint left on edges and hair.
- **Text and clip animation presets:** *Animation (keyframes) > Animation presets...* applies fade in, fade in and out, slide up, slide in from left, pop, zoom-out reveal, drop in or slow drift as ordinary keyframes you can then edit. Works on titles and any other clip.
- **Motion tracking:** select a video clip, open *Motion tracking*, click *Pick on preview* and click the spot to follow, put the playhead where the spot is, then press *Track from playhead*. When it finishes (a yellow path shows on the preview), choose a title or another clip and press *Attach clip to track*: it is centred on the point with position keyframes that follow it. Tracking runs on low-resolution frames in the background (up to 60 s at a time), and tracks the raw picture, so it works best on high-contrast spots that stay visible and on clips without zoom or scale keyframes.
- **Media management:**
  - **Bins:** give media a bin name (the *Bin* box under the search field) or right-click > *Move to bin*. The list groups by bin, and a bin collapses when you click its heading. Search matches name, tag or bin.
  - **Details:** select an item to see its path, resolution, frame rate, bitrate, file size, codecs and modified date.
  - **LUT on import:** the `...` menu next to *+ Import* has *Import with LUT...*, and right-click > *Set automatic LUT...* works on existing media. New clips made from that media get the LUT effect automatically.
  - **Proxy files** for smooth preview (Tools > Generate proxies; View > Use proxies; export always uses the originals), and relink for missing media.
  - **Check and back up:** *Tools > Check media files* flags missing or changed files. *Back up and verify media...* copies every file into a folder and compares each copy byte for byte, writing `backup_log.csv`.
  - **Ingest log:** every import is recorded in the project (name, path, type, duration, size, time). *Tools > Export ingest log (CSV)...* saves it.
  - **Effect presets:** save a clip's effect stack by name and add it to any clip from *Effects > Effect presets...* (stored in `%APPDATA%\ReelForge\config.json`).
- **Interchange and subtitles:** export a CMX3600 **EDL**; import / edit / export **SRT subtitles**, burned into the picture on export and/or written as a sidecar .srt.
- **Customisation:** every command has a **rebindable shortcut** (Tools > Keyboard shortcuts), **macros** record and replay command sequences, and *View > Workspaces* (Editing, Color, Audio, Timeline focus) show or hide panels and scopes. Settings are saved in `%APPDATA%\ReelForge\config.json`.

### Advanced and large items (v0.8)
- **Multicam** (*Tools > Multicam...*): put each camera on its own track, select a clip and press *Add selected clip as angle*. *Sync by audio* lines the angles up by their sound (FFT cross-correlation of the first 90 s; it refuses a match it is not confident about). *Cut to this angle* switches to that camera at the playhead on a "Program" track, like live switching; later cuts overwrite the remainder. The camera tracks are muted so the program carries the sound. Angle clips must be plain (not retimed).
- **Particle generators** (*Effects*/add menu): snow, rain, sparks, confetti and fireflies as a clip you can drop on top of anything. Frames are computed from a seed so any frame renders on its own; they are drawn at reduced size and scaled up.
- **3D rotate (perspective):** an effect with tilt (X), turn (Y), roll (Z) and perspective. It flattens the layer onto a turned plane; it is not a real 3D scene.
- **Planar tracking / corner pin** (*Tools > Planar track (corner pin)...*): follow four corners with the point tracker and pin a layer onto a moving flat surface (screen replacement).
- **Interchange:** export **Final Cut Pro 7 XML** (readable by Premiere Pro, DaVinci Resolve, Final Cut) and **OpenTimelineIO**; import clip positions back from FCP7 XML. EXR, DPX, DNG, TGA and JP2 are accepted as media where your FFmpeg build can decode them.
- **Render farm** (*Tools > Render farm...*): several computers share one folder (network share or synced folder). *Submit* splits the timeline into frame-aligned parts with your current export settings; every machine with *Work for the render farm* ticked renders waiting parts while ReelForge is open and idle; the machine that submitted the job joins the finished parts into your chosen file without re-encoding. Parts are claimed with an atomic lock file so two machines never render the same part, and failed parts can be retried. Every machine must open your media at the same path (keep it on the shared drive). Fades and transitions that straddle a part boundary are cut there.
- **Camera RAW via your own converter** (*Tools > RAW converter...*): `.braw`, `.r3d`, `.ari`, `.crm`, `.nev`, `.rmf` and `.cine` files are converted on import by the command-line tool you configure (REDline, the Blackmagic RAW tools, ARRI Reference Tool and so on, using `{in}` and `{out}`), then edited as ordinary media. ReelForge does not decode RAW itself and ships no converter.
- **Watch folders** (*Tools > Watch folders...*): new media dropped in a folder is imported automatically, and `.rforge` projects dropped in another are rendered with a chosen preset once the file has stopped changing. Works only while ReelForge is open.
- **Project locking and version history:** opening a project writes a `<project>.lock` file naming who has it open; a second person is warned, and saving over a newer file on disk goes to a conflict copy instead of overwriting. *Tools > Version history...* saves named snapshots next to the project and restores them.

### Preview
- Real-time playback with audio (Space).
- **Preview quality selector** next to the transport controls: Draft 360p, Standard 540p, **High 720p (default)**, Full HD 1080p. Higher settings use Lanczos scaling and accurate colour conversion for a sharper picture. If playback stutters on a slower PC, drop to a lower setting. Export is not affected by this setting.

### Recording (Record menu)
Both recorders offer the same encoding options as Export: container, resolution, frame rate, video codec (including NVENC / AMF / QSV hardware encoders), bitrate or constant quality, encoder speed, audio codec and audio bitrate.

- **Record screen:**
  - Capture the entire desktop, a region (X / Y / width / height), or a single window (by its exact title bar text).
  - Optional mouse cursor, any **microphone / input device**, and any **output device's sound** (everything Windows plays through it); both are mixed when both are chosen.
  - Resolution can be **Native** or 480p-2160p. Recordings are only ever scaled **down**, never up.
  - A 3-second countdown starts the recording. ReelForge can minimise itself while recording; restore it from the taskbar and press **Stop**.
  - MP4/MOV recordings are written as fragmented MP4, so a crash or power loss still leaves a playable picture file. When sound is recorded the picture is saved first (as `<name>__picture`) and the sound is added when you stop; if that final step fails the picture file is kept.
- **Record voice:** pick a microphone and an audio codec (AAC, MP3, Opus, Vorbis, FLAC, WAV) and bitrate.
- Files are auto-named in `Videos\ReelForge Recordings` unless you choose a location. Finished recordings are imported into the media bin and, optionally, added to the timeline at the playhead.

### Export
MP4 / MKV / MOV / WebM; H.264, H.265, VP9, AV1, ProRes, plus NVENC / AMF / QSV hardware encoders; AAC, MP3, Opus, Vorbis, FLAC, PCM. Resolutions 480p to 2160p (4K) or a **custom width x height**, frame rate, video bitrate (or constant quality), audio bitrate, encoder speed, size estimate, progress bar, cancel. Tick **No audio** to render a silent video with no audio track.

- **Export presets:** pick YouTube 1080p / 4K, Instagram / TikTok, X / Twitter, Vimeo, small file, Web (WebM VP9), Broadcast (1080p25, -23 LUFS) or Archive (ProRes). A preset sets format, size, frame rate, codec, bitrate and loudness target. Use **Save as preset** to keep your own (stored in `%APPDATA%\ReelForge\config.json`). For vertical platforms, set the canvas to 9:16 first.
- **Render time estimate:** while exporting you see the elapsed time and an estimate of the time left. When it finishes, ReelForge reports how long it took and remembers how fast your PC rendered. The next time you open the Export window it shows an estimated render time scaled to the chosen resolution, frame rate and length. It is a guide only: codec, effects and hardware encoders change real speed.
- **Batch export:** tick several presets, choose a folder and press *Export*. ReelForge renders them one after another, named `<project>_<preset>.<ext>`, with a "file 2 of 5" progress label. Cancelling or an error stops the rest of the queue.

## Shortcuts

| Key | Action |
|---|---|
| Space | Play / pause |
| S | Split at playhead |
| F | Freeze frame at playhead |
| I / O | Set in / out point (Alt+X clears) |
| M | Add marker (Shift+Left / Right: previous / next) |
| Shift+Del | Ripple delete |
| Q / W | Lift / extract in-out range |
| E | Extend edit to playhead |
| , / . | Insert / overwrite selected media |
| J / K / L | Shuttle slower / pause / faster |
| Y / U | Source monitor / video scopes |
| Del | Delete selected clip(s) |
| Left / Right | Step one frame |
| Home / End | Jump to start / end |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+I / Ctrl+O / Ctrl+S / Ctrl+E | Import / open / save / export |
| Alt (while dragging the playhead) | Turn off snapping |

## Screenshots

<img width="1920" height="1054" alt="RF2" src="https://github.com/user-attachments/assets/2ef8a94a-b44a-4712-b60b-d69b81296c65" />

<img width="196" height="400" alt="rf3" src="https://github.com/user-attachments/assets/d4a377c4-96c2-45a0-a1b3-dcd559328cc0" />

<img width="246" height="271" alt="rf4" src="https://github.com/user-attachments/assets/1b462f67-9de2-4396-adcd-cf2618e9284a" />

<img width="359" height="444" alt="RF5" src="https://github.com/user-attachments/assets/274e9e59-f387-49c3-8f2f-402ad50d3832" />

## Known limitations (v0.8)

- **This code has not been compiled or run on Windows by its author.** The FFmpeg commands it generates (export, preview, titles, recordings) were tested against FFmpeg 6.1 on Linux with synthetic inputs; the egui interface and the Windows capture devices (`gdigrab`, DirectShow) have not. Expect to fix a few compile errors on the first build.
- Screen recording uses FFmpeg's `gdigrab` for the picture, so it works on Windows only. Sound is captured separately through Windows audio (WASAPI): the *Microphone* list shows every input device, and *System audio (output)* lists every output device (speakers, headphones, HDMI, Bluetooth, virtual cables) and records whatever Windows plays through it, so no "Stereo Mix" is needed. The sound and picture are joined when you stop, which can take a few seconds. Their start times can differ by a fraction of a second, so check the first clap or click and use *Sound timing* (ms) to correct it. Protected audio (some DRM streams) may record as silence. This sound capture has not been run on real hardware.
- ReelForge's own window is captured if you do not minimise it while recording a desktop or region.
- Preview playback streams from FFmpeg with mixed audio through `rodio`. Audio and video start together but are not sample-locked, so expect small drift on long playbacks. Full HD preview can drop frames on slower machines.
- Editing, seeking or stepping while playing stops playback.
- The unsaved-changes prompt covers closing the program only. File > New and File > Open replace the current project without asking. Undoing back to the saved state still counts as changed.
- **Speed / reverse / freeze:** changing a clip's length ripples later clips on the *same track only*. Audio on another track is not moved, so a sped-up video with separate voice-over can drift out of sync; keep them on one track or retime both. Reverse buffers every frame of the clip in memory, so use it on short clips (a few seconds to a minute, less at 4K), and the paused preview of a long reversed clip can be slow. Freeze frames are silent. Images and titles cannot be sped up (their length is set directly).
- **Zoom** uses the first Zoom effect on a clip. Zooming in past 1x crops the picture; zooming out below 1x or moving the focus to an edge can reveal black background. The zoom is applied after other effects, and combines (multiplies) with scale keyframes.
- **Not included:** AAF export or import; DCP and IMF packaging (they need JPEG 2000 MXF wrapping to SMPTE rules that FFmpeg does not produce, so any file I generated could not be trusted to play in a cinema server); a true 3D scene with camera solve (the 3D effect is a flat plane, tracking is 2D); cloud sync, shared libraries and live collaboration (locking, version history and the render farm work on a shared or synced folder only). Retiming beyond FFmpeg's frame interpolation is also not included.
- Shuttle playback keyframes and subtitles keep their normal timing, so they appear slightly off while playing at other than 1x. Audio is sped up with the picture.
- Proxies are for preview only. Loudness measurement and range export use the originals.
- Keyframe times are relative to the clip start. Trimming a clip's left edge does not shift them. Splitting a clip keeps animation continuous.
- Starting playback in the middle of a fade/zoom-in skips that transition's ramp for that session.
- Title fonts are loaded from `C:\Windows\Fonts`. Titles are written to temp files, so a user name containing an apostrophe in the temp path can break title rendering.
- The title box outline on the preview is an estimate of the text size; FFmpeg does the real layout. Wrapping inside a fixed-width box uses an average character width, so line breaks can differ slightly from a true font measurement.
- Opacity keyframes use FFmpeg's `geq` filter, which is slow at 4K. Prefer a fade transition when you only need a fade.
- No audio transitions or effects beyond fades; no on-canvas dragging of clips.
- **Very large timelines:** Windows limits a command line to 32,767 characters. ReelForge moves the filter graph into a file, and if hundreds of clips still do not fit, export is rendered in sections and joined (fades and transitions that straddle a section boundary are cut there). Playback of such a timeline plays as much as fits, then stops.
- A custom export size with a different shape from the project fits the picture inside with black bars; the preview still shows the project's own shape.
- **Render farm and RAW converter** are new and untested on real networks and real RAW tools. Joined farm renders can have a tiny audio discontinuity at part boundaries. A part left in 'rendering' because a machine was switched off needs its `.claim` file deleted by hand.
- **Multicam sync** needs the cameras to have recorded the same sound; it compares from the start of each source file. Particle and watch-folder features are new and have had little real-world use.
- Export builds one FFmpeg command; very large timelines (hundreds of clips) can hit the Windows command-line length limit.
- Bundling FFmpeg builds with x264/x265 makes your distribution subject to the GPL.
