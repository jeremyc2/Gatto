# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Upgrade GPUI Kit to 1.2.0 and GPUI to 0.3.0. Open windows asynchronously and
  queue startup actions while the main window opens. Building Gatto now requires
  Rust 1.101 or newer.

## [0.24.10] - 2026-11-28

### Changed

- Update GPUI Kit from 0.9.1 to 0.11.0 and its compatible GPUI backend to 0.3.14.
  Adapt cached image-editor and Rooftops geometry to the new vector path API.
- Update Tokio from 1.53.3 to 1.54.1 for the Windows upload runtime and shared
  dependency graph.
- Update the test-only JSON Schema validator from 0.61.0 to 0.61.2.
- Update UUID generation and serialization from uuid 1.29.2 to 1.29.3.
- Update anyhow from 1.0.104 to 1.0.105 for error handling fixes.

## [0.24.9] - 2026-11-22

### Changed

- Rebuild the website’s portal finale as a Canvas 2D shot that plays when fully
  visible. The sandstone seam cracks open, a ring of sparks reveals Rooftops,
  and the jetpack cat flies straight out toward the viewer with a flickering
  pixel-art flame. The sparks gather into a continuous gold and orange rim that
  stays active after arrival. Activating the portal banks the cat into a rear
  view. It slows to a hover beyond the opening while the camera draws level and
  looks ahead into Rooftops’ harbor, where the title and menu fade in.
- Redraw the flying jetpack cat in the portal and macOS header in a stretched
  flying pose. Its turn is now rendered from one model, so the limbs, harness,
  side-by-side thrusters and flames stay consistent from every angle, and the
  sprite scales without shimmering seams.
- Remove the website portal's static still image; without Canvas, the portal
  link still opens Rooftops.
- Keep the Rooftops main-menu buttons in place when they fit on screen; they
  scroll only on very short windows.
- Add a compact footer control for System, Light, and Dark appearance.

## [0.24.8] - 2026-11-21

### Added

- Port Gatto Rooftops to the website on its own `/rooftops/` page with a split
  bundle so the main page stays lightweight, linked directly from the website's
  portal cat in place of the coming-soon notice. Includes Canvas 2D rendering
  for all three neighborhoods and the harbor fly-through, procedural Web Audio
  music and sound effects, eight achievements, a 30 Hz ghost replay,
  downloadable PNG scorecards, and `localStorage` persistence.
- Add mobile support for web Rooftops with an opaque landscape and full-screen
  gate (with an animated rotate-device icon), symmetrical translucent touch
  joystick and Jump controls, safe-area inset handling across modern iPhone and
  Android sizes, and larger mobile sprites for the cat, jetpack, coins, and
  enemies.
- Add a `--fast` flag to `bun deploy:web` to deploy the website without
  re-running asset refreshes or checks.

### Changed

- Close the Rooftops Options and Achievements modals when clicking or tapping
  outside them in both the native app and the web version.
- Migrate the website frontend to Solid 2 and ReactiveScript.

### Fixed

- Extend the web Rooftops harbor bridge, shoreline, skyline, traffic, and water
  bands edge-to-edge on ultrawide mobile viewports without clipping or patchy
  water seams.
- Draw Rooftops checkpoint and home buildings behind coins and raise checkpoint
  doorway coins so they clear building roofs cleanly while remaining reachable
  on a jump.
- Use exact canvas pixel scaling on web Rooftops so fractional-DPR mobile
  screens and orientation or full-screen changes stay crisp without cropped
  margins.

- Show release progress immediately and collect the version and notes before
  fetching Git history, preparing the updater, or building video encoders.
- Replace Gatto's direct Chrono dependency with native Windows timestamp
  conversion so the release dependency audit passes its unmaintained-crate check.

## [0.24.7] - 2026-11-16

### Added

- Fly over the harbor, beneath the bridge, and up toward the Brownstones
  rooftops when starting Rooftops. The crescent sits clear of the menu title and
  grows to 130% of its in-level diameter as staggered rooftops
  and chimney stacks emerge from the haze. Bridge vehicles have detailed fronts,
  rears, and round tires. Harbor boats have deck fittings, and the tug gives
  off soft steam. The climb slows over a neighborhood lawn with mixed trees,
  flower beds along the center path, a soccer field, and a half court.
  Plantings and sports fixtures fade in as their footings come into view.
  The same window layouts and rooftop silhouettes carry from the menu into
  the fly-through. More skyline rows emerge as the camera approaches, and
  the final upward tilt continues into the fade.

### Fixed

- Keep the Rooftops main menu music playing while Achievements is open.

## [0.24.6] - 2026-11-15

### Added

- Play Rooftops music and sound effects on Windows through native audio.
- Add a harbor main menu with its own procedural score and shared volume controls.
- Add eight illustrated Rooftops achievements and save earned medals across runs.
- Add the Empire State and Chrysler buildings, bridge traffic, a tugboat, a
  sailboat, and a cursor-driven camera to the Rooftops harbor. Return to the
  harbor from the pause panel.
- Open the fastest saved Rooftops scorecard from the main menu or App
  preferences. Return from either scorecard with **Main menu**. Reveal Rooftops
  preferences on discovery and hide them on reset.

### Changed

- Stack the Rooftops menu buttons at an equal width and label the saved card
  **Scorecard**. Use bats in SoHo and keep the owls in Midtown.
- Keep outlined Rooftops buttons translucent on hover with fully opaque text.
  Redraw the achievement medals with gold seals and clearer unlocked states.
- Remove Exit from the Rooftops scorecard.
- Slow the Rooftops tugboat and extend its route between the bridge piers.
- Show the neighborhood above the held clock. On the first movement or jump
  in each level, make the running clock prominent. Name the levels Brownstones,
  SoHo, and Midtown.
- Integrate the workspace header and App preferences with the Windows caption
  controls, and use Gatto's dark colors for native utility window title bars.
  Increase the Windows uploader's default and minimum widths.

### Fixed

- Keep Rooftops stars in place when resizing, connect the ferry wake to its stern,
  and continue apartment windows through the bottom of tall game windows.
- Center and evenly space background window grids in Rooftops.
- Seat the harbor bridge cables on the towers and align traffic with the two
  roadway arches beneath the raised promenade. Give the piers solid stone
  foundations with shading that follows the waterline.
- Join the bridge towers, stone bases, and steel deck at shared corners. Carry
  the masonry into the arches and connect the diagonal bracing at each pier.
  Keep the sloped footing visible under the tower legs and the
  pavement visible under vehicles through both arches.
- Give harbor boats room to pass the bridge and add a waterfront with a
  seawall and docks below the skyline. Give the landmark buildings street-level
  entrances behind the quay.
- Scale the harbor menu as one composition when resizing so landmark floors
  and their entrances stay intact. Refine the bridge bearings and move the
  landmarks farther inland.
- Reduce repeated facade, resident, and cat drawing work during play and respawns.

## [0.24.5] - 2026-11-14

### Added

- Add a Windows 11 x64 preview with a per-user installer, tray, global clipboard
  hotkey, start at login, Explorer and `gatto://` integration, a Windows updates
  link, software H.264/AAC compression, and Rooftops PNG score export.
- Require a GitHub account or organization before adding media. Import attempts
  during setup show a notification.
- Put the GitHub account or organization first in App preferences and focus the
  field when opening preferences during setup.

## [0.24.4] - 2026-11-12

### Fixed

- Dependabot updates

## [0.24.3] - 2026-11-08

### Changed

- Align the compression Cancel button to the right beneath the progress bar.

## [0.24.2] - 2026-11-08

### Changed

- Allow dragging the window from the workspace's existing top border and header
  padding, without changing its appearance or layout.
- Cap the base font size slider and GitHub account/organization input widths in
  App preferences so they stay compact on wide windows.
- Put the workspace title and repository picker above a full-width utility
  button row beside the mascot, and balance the title vertically with the
  picker while preserving space for accents.
- Allow adding photos and videos while compression runs. New files join the
  ordered import queue, with a waiting-file count in the progress card.

## [0.24.1] - 2026-11-08

### Changed

- Allow changing video compression mode while a video is compressing; the new
  mode applies to future videos.
- Shorten the upload cancellation button label to “Cancel”.

## [0.24.0] - 2026-11-08

### Added

- Add compression preferences for Quality H.264, smaller AV1 files, and fast
  hardware H.264, with a compact encoding tradeoff matrix.

### Changed

- Use sentence case consistently for app controls, menus and headings, and match
  their names in the current documentation while preserving proper names.
- Rename Interface size to Base font size and remove its description in Preferences.
- Remove the separate bundled ffprobe executable. The encoder helper now supplies
  the metadata required for compression and validation through a compact reader.
- Replace the Add from Clipboard shortcut toggle and preset with Record,
  saved keycaps and Reset, with contextual modifier validation.
- Move video compression labels beside upload status, distinguish H.264 Fast
  from Quality, and remove the external-player tooltip.
- Simplify Preferences, display global shortcuts as keycaps, and move video help
  to a compact info popover with encoding tradeoffs.
- Keep attachment title, size and format on one line, remember the compression
  mode, and show overall compression progress without attempt or percentage text.
- Default video compression to two-pass software H.264 for clearer screen text
  and opening frames. Bundle file-only codec helpers and their license notices;
  publish their corresponding source with releases.

## [0.23.3] - 2026-11-06

### Changed

- Wrap long project names onto multiple lines in the Projects sidebar.

## [0.23.2] - 2026-11-05

### Changed

- Move the Projects heading, search field, and list closer to the macOS window buttons.
- Shorten the Projects sidebar search placeholder to “Search”.

## [0.23.1] - 2026-11-05

### Changed

- Update the desktop UI toolkit to GPUI Kit 0.9.0 and GPUI 0.3.11.

## [0.23.0] - 2026-11-05

### Added

- Add a live Interface size slider in App Preferences with five stops from
  16 pt to 24 pt. Use Command+= and Command+− to step through them.

### Changed

- Open the main window at its minimum height and wide enough for the project
  header to fit on one row. Reduce the gap around the workspace panel and the
  padding inside it.
- Match the upload destination dropdown to the Pinned repositories picker in
  App Preferences. Place it on the right side of the project header and wrap it
  to the left side of a second row when space is tight. Move it into the title
  bar when the sidebar is collapsed.
- Use tighter spacing, smaller text, and smaller corners for desktop buttons,
  search fields, and repository pickers.
- Tighten the line spacing of the Scratchpad and project titles so they sit
  closer to the top of the workspace header.
- Give text fields and searchable dropdowns more vertical room.
- Bring the App Preferences heading closer to the title bar.
- Capture desktop walkthrough screenshots at 18 pt for readability.

### Fixed

- Spell Gatto correctly in the About menu item.

## [0.22.8] - 2026-11-05

### Changed

- Move About from App Preferences to the Gatto menu. The native dialog shows
  the version, commit, lead developer, and repository, with Copy as the default
  button.
- Show the installed version when a manual update check finds no update.

## [0.22.7] - 2026-11-05

### Fixed

- Keep recent projects available in the Dock menu after closing the last window.

## [0.22.6] - 2026-11-05

### Changed

- Place the native window controls above the Projects sidebar. The workspace
  sits in a rounded panel with the sidebar open and fills the window when it
  closes. Use even padding around the workspace content, Upload button, and
  sidebar.

## [0.22.5] - 2026-11-05

### Changed

- Pin and unpin multiple repositories from one searchable Preferences picker.
- New projects inherit the repository selected when opening Create Project.
- Release confirmations accept a single keypress. Use `--accept-all` or
  `--yes` to approve all yes/no prompts.
- Inset the divider between Upload and its options arrow and soften it when
  disabled. Use lighter fills for button hover feedback.

## [0.22.4] - 2026-10-31

### Changed

- Remove retired website prototypes, generated concept sheets and intermediate
  artwork; keep current exports, all Aseprite masters and their artwork guides.

- Redraw the installer scene, repeating portal paper and baby-kitten gold coin
  in layered Aseprite masters. Keep the installer layout, give its anime cat
  cyan/violet eyes, the original-inspired ears, smile and reaching pose, and
  a silver-lavender jetpack with oversized merged exhaust. Export the pixel
  artwork automatically with the other saved masters.

## [0.22.3] - 2026-10-30

### Changed

- Update GPUI Kit to 0.8.1 with its compatible GPUI 0.3.10 backend, UUID to
  1.29.0, and SHA-2 to 0.11.1.

### Fixed

- Keep the image editor's save-before-closing dialog visible in generated
  screenshots by capturing it without entrance animation and checking its pixels.

## [0.22.2] - 2026-10-30

### Fixed

- Use Bun's image API and native macOS image tools for artwork exports, removing
  the ImageMagick and separate WebP-tool installation requirements.
- Automatically export artwork, compile app icons, regenerate documentation and
  website screenshots, and render a framed installer preview before releases and
  website deployments. Stop either workflow if refreshing assets fails.
- Give every screenshot embedded in Markdown the same rounded white frame,
  including the installer preview and scorecard.
- Fit the preferences screenshot to the full settings page and check for clipping
  when generating captures.

## [0.22.1] - 2026-10-30

### Changed

- Hide the selected/total attachment count when no attachments are selected.
- Show **Copy all uploaded** only when more than one attachment is uploaded.

## [0.22.0] - 2026-10-30

### Changed

- Rewrite the walkthrough as a short guide to the main workflows, leaving
  implementation details and exhaustive control descriptions out.
- Replace a conflicting Scratchpad destination during migration instead of
  creating a recovered project folder.
- Use an image-with-a-plus icon for **Clone** to distinguish it from **Copy**.
- Simplify project creation errors to say **Could not create project**, retaining
  the guidance to choose another name if it already exists.
- Make populated comparison slots fit their attachment cards and resize the window
  to fit. Brighten backgrounds and borders on button and checkbox hover. Rename
  attachment copy tooltips to **Copy**, regardless of output format.
- Rename **Copy all** to **Copy all uploaded**, match it to the compact icon buttons,
  and show Command+C in its tooltip.
  Add a copy icon for selections containing only uploaded items. Replace the upload
  button with a divided control whose main area runs the remembered action and
  whose shaded chevron opens an upward menu. Both respond independently to hover.
  Menu choices run immediately and remember **Upload** or **Upload and copy** globally; the latter copies only
  the new batch's successful uploads.
- Rename Quick Copy to **Add from Clipboard**. It saves a draft in the background
  and always shows a system notification. The notification's **Upload and copy**
  button operates on that saved item. **Automatically copy "Add from clipboard"**
  opts into uploading and copying automatically; it is off by default.
- Remove the separate Draft from Clipboard menu action and URL. Keep focused
  Command+V paste, and rename the background URL to `gatto://add-from-clipboard`.
- Group attachments that need uploading (including edited images) above completed
  uploads, separated by a divider without section labels. Keep manual order within groups.
- Rename attachment folders to `media`, migrating existing `gatto-media` folders
  when projects are opened.
- Replace the selection overflow menu with combine, move, and remove icon buttons
  and tooltips. Use an unlabeled select-all checkbox and put the selected/total attachment count
  at the right with “selected.” Show the number of pending attachments in the
  upload button, independently of selection. Hide unavailable actions. **Combine into side-by-side comparison**
  appears for exactly two selected PNG, JPEG, or WebP images that are not already
  comparisons, combines them in
  attachment order, and keeps the originals.
- Rename project manifests to `project.json`, automatically migrating existing
  `gatto-project.json` files when projects are loaded.
- Select **Use for "Add from Clipboard"** from a project's sidebar menu to save clipboard
  items there. A star marks that project and keeps it first, above other pinned
  projects. **Stop using for "Add from Clipboard"** falls back to Scratchpad. Add from Clipboard is
  available without a repository selection; uploading requires a repository.
- Add project pinning and a Primary section for pinned projects and the project
  used for Add from Clipboard, with a divider in the sidebar. Show
  project names without the “Project:” heading prefix. Keep pinned projects'
  folder icons, pin icons in menu actions, and Scratchpad's fixed footer button
  outside the project list. Use a stronger divider between pinned and unpinned projects.
- Move Scratchpad into the reserved `projects/Scratchpad` folder, preserving its
  media and metadata. Store repository selections only in project manifests and
  migrate away from global `last_repository` and `last_repository_id` preferences.
- Add a settings format version and validate persisted settings, project manifests,
  and annotation sidecars against their JSON schemas in tests. Tighten UUID-based
  media paths and document defaults and format version compatibility.

## [0.21.0] - 2026-10-29

### Added

- A top-right Rooftops gear opens options for music, sound effects, the ghost
  cat and animations. It holds play, transitions and timers until Continue or
  Escape, and saves choices with the existing CBOR game data.
- A synthesized nighttime Rooftops soundtrack with soft keys, bass, light
  percussion and pads, longer evolving arrangements, and different tempos and
  voicings for each neighborhood. Add synthesized gameplay and arrival cues,
  independent music/effect volume sliders, a separate celesta scorecard theme,
  and native macOS audio output. Keep effects to the intro thruster, the cat's
  Visual Effect death patch (a distorted stab and low rumble), synthesized coin
  impacts/ringing modeled on the supplied reference, and apartment shutters.
  Play shutters only when the windows below the cat open; checkpoint-house
  relighting and level slides stay silent. Audition music while dragging
  its handle/track, and play one volume-preview beep on final effects-slider
  release only when the volume changed, without advancing gameplay. A zero effects volume stays silent.

### Changed

- Raise the Rooftops coin cue by about 3 dB relative to the other sound effects.
- Remove outer Rooftops form borders while retaining slider-handle highlights;
  fix endpoint borders cutting into handles. Render the respawning cat's body as
  one translucent silhouette so overlapping parts do not appear darker.
- Move audio device lifecycle off the drawing thread, debounce preference saves
  without waiting on disk I/O, and cache static facade/scorecard geometry.
- Give each Rooftops level a distinct New York neighborhood appearance:
  brownstone and red brick, green-gray cast-iron lofts, then pale stone towers
  with Deco details. Vary masonry, cornices, window surrounds and shutter
  materials while keeping the large rooms, residents and difficulty progression.
  Shared buildings retain their earlier neighborhood during level handoffs.
- Keep Rooftops' first building dark until the cat touches down in the jetpack
  opening; skipping the opening lights it immediately. Remove checkpoint
  lanterns from the first roof and from the houses at level boundaries.
- Carry each Rooftops destination into the next level as the starting building,
  keeping its lit apartments and rooftop props. The cat settles inside the
  doorway, the shelter lights go out, and animated Zs show it sleeping. Space
  pans the building left to reveal the next course, then relights the shelter
  and wakes the cat. Movement keys skip the transition; it pauses with focus
  loss and does not count toward the race or ghost clock.
- Give the final Rooftops destination a larger home with a pitched roof,
  chimney, separate side door, and flowering planters. Its large, unobstructed
  picture window shows the cat sleeping inside on a cushion in the “Home at
  last” results screen and downloaded scorecard. Extend every rooftop doorway
  frame down to the floor. Match checkpoint house colors to their neighborhood
  and remove floating handles from open doorways.
- Keep saved Rooftops best times and completion status while retiring ghosts
  recorded on the earlier course geometry.

### Fixed

- Restore Rooftops game focus and clear options/audio state on close so reopening
  after closing Options shows the cat and accepts movement again.
- Exclude volume labels and outer padding from pointer auditions. Keep music
  preview available over the handle ends and track; keep effects silent during
  adjustment and on unchanged releases.

## [0.20.8] - 2026-10-28

### Fixed

- Dismiss Rooftops opening messages and control hints on the first gameplay
  input. Keep the next-level prompt visible until Space advances the level.

- Mark Rooftops gameplay screenshot scenes as started so opening instructions
  do not appear over a run in progress. Regenerate the first game screenshot.

## [0.20.7] - 2026-10-28

### Added

- A short Rooftops opening: the cat's jetpack runs out of fuel, it lands, and
  leaves the empty pack behind to head home on foot. The opening reads
  “Out of fuel and far from home.” Movement skips the opening;
  it does not count toward completion times or ghost replays. Reduce Motion and
  Play again start directly on the roof.

### Changed

- Start the Rooftops clock and ghost only on the first movement or jump input
  of each run. Waiting after landing or choosing Play again does not count;
  standing still after starting still counts.

### Fixed

- Override the website's transitive Seroval dependency to 1.6.11, fixing the
  five reported serialization and deserialization advisories while keeping the
  current Solid version. Keep the dependency audit active for all findings.

## [0.20.6] - 2026-10-28

### Changed

- Add Reset Rooftops to App Preferences after the first completed run. It clears
  the best time and ghost and restarts an open game immediately, then hides until
  Rooftops is completed again. Place it before Reset app, which now removes the
  entire local data folder, including Rooftops progress.

- Show a red Behind or green Ahead distance at the screen edge while the
  Rooftops ghost is out of view. Measure meters along the full horizontal course
  and hide the indicator when the ghost comes back on screen.

- Add a translucent Rooftops ghost that replays the fastest previous completed
  run on the shared total-play clock, including jumps, deaths, and level changes.
  Store the best time and replay together in one CBOR file using Ciborium.

- Replace Rooftops' level dots with crescent, half, and gibbous moon phases.
- Use optically balanced purple coin, skull, and crossed-swords counters without
  labels or frames, and a large floating elapsed clock at the top center.
- Center four labeled statistics on the results and saved scorecard, use a full
  moon, and place the persistent personal best in the footer. Add a clickable
  Play again button while retaining the Space shortcut.
- Unify Rooftops HUD and scorecard icons with a simple coin, a smooth symmetric
  skull, and refined crossed swords. Rename Save score to Download Scorecard.
- Show the saved personal best in the scorecard footer when a run is slower;
  omit it for first runs, ties, and new records. Match the Play again and
  Download Scorecard button styling.
- Add an Exit button immediately to the right of Play again on the Rooftops
  results screen, using the same styling and the normal game-window cleanup.
- Size the results buttons to their labels while keeping matching height and
  padding.

## [0.20.5] - 2026-10-28

### Added

- Clone image attachments from their individual options menu, preserving editable
  annotations in an independent draft. Cloned images and all newly added attachments use
  incrementing filenames such as `photo 2.png` when their names already exist.
- Left-side action icons in all project and attachment ellipsis menus, with
  distinct icons for editing metadata, annotation, and Scratchpad.

### Changed

- Wrap the comparison conversion menu label after "Convert to" instead of
  forcing the action onto one line.

## [0.20.4] - 2026-10-27

### Changed

- Keep compressed videos' original basename, and use an edited attachment title
  for its GitHub upload filename while retaining the file extension when omitted.
  Changing an uploaded video's filename allows re-upload; image title changes
  retain the uploaded asset and update its generated text.

## [0.20.3] - 2026-10-27

### Changed

- Give Scratchpad a descriptive workspace explanation and store missing project
  descriptions as `null` instead of empty strings.

## [0.20.2] - 2026-10-27

### Changed

- Match every app window's native title bar to the project sidebar background,
  with a one-point bottom divider in the sidebar border color.

## [0.20.1] - 2026-10-27

### Changed

- Redraw the app header and website portal cats as a compact black-purple kitten
  with gently bent limbs, broad ankles, fur-covered paw tops, a clean head-to-body join, soft
  purple shading and fur detail, a continuous lavender body and tail outline, visible shoulder straps,
  and two back-mounted thrusters with wide straight blue-violet exhaust and a
  spiky pixel fringe, with matching
  editable Aseprite sources. Remove superseded raster references and use the
  current artwork for image test fixtures and comparison diagnostics.

## [0.20.0] - 2026-10-27

### Added

- Convert a single image attachment to a side-by-side comparison from its options
  menu, choosing which side receives the new image.
- Persistent projects and Scratchpad with portable JSON manifests, UUID attachment
  identities, reusable upload URLs, per-workspace repositories, descriptions,
  timestamps, and storage information.
- Sidebar search and last-updated ordering, pinned Scratchpad and Create Project
  controls, project metadata editing, and immediate deletion.
- Attachment checkboxes, Select All, and menus for editing, annotation, removal,
  and moving one or more attachments to another project or a newly created project.
- A native Help menu and the five most recently updated projects in the Dock menu.
- Default project storage, Delete All Projects, and JSON Schema references
  for project manifests, settings, and editable annotations.

### Changed

- Enlarge the cat portrait in the macOS app icon.
- Persist original image sources and editable annotation JSON in projects and
  Scratchpad. Clean editor visits no longer block workspace switching.
- Edit project names and multiline descriptions in a labeled modal. Creation errors
  stay above the fields without discarding the form. Project refreshes discover new
  folders and remove missing ones. Escape dismisses modals from their fields.
- Store settings under `~/.gatto`, migrate existing preferences, persist Scratchpad
  under `~/.gatto/scratchpad`, and create new project subfolders in `~/.gatto/projects`.
  Reset also removes projects and clears Scratchpad.
- Always append staged attachments; remove the bulk-upload toggle and replacement
  prompt. Quick Copy remains independent of Scratchpad.
- Show Project: name or Scratchpad as the heading. The question mark opens
  workspace information; Help links live in the macOS Help menu.
- Drag full attachment cards to reorder, with live shifts, edge scrolling, and
  Escape cancellation. Use a compact drag indicator over the sidebar and restore
  the full card outside it.
- Skip reloading the current workspace and offer cancellation when active work
  prevents switching.
- Refresh documentation and website screenshots for the project sidebar, with
  compact website framing and thin rounded white borders in Markdown guides.
- Place upload actions side by side and remove redundant cancellation and
  save-dialog explanations from the app.
- Simplify the oversized-video prompt to show the file size and ask about compression
  below the selected 10 MB or 100 MB threshold.
- Use separate attachment Title and Description fields. Titles supply alt text;
  descriptions appear only in copied HTML `data-description` attributes.

### Fixed

- Ignore pending upload authentication and repository-resolution results after
  switching workspaces, preventing uploads of another workspace's attachments.
- Restore saved repository selections only when their owner matches the configured
  account or organization.
- Reject edited comparison geometry with invalid footer bounds instead of crashing
  while opening the project.

## [0.19.1] - 2026-10-26

### Changed

- Replace the flying cat menu bar icon with a monochrome adaptation of the
  favicon's front-facing kitten portrait, following the macOS menu bar appearance.
- Match the Dock, Finder and Applications icon to the colored favicon kitten on
  a cream-to-lavender macOS icon background, including the source-build Dock icon.

## [0.19.0] - 2026-10-26

### Changed

- Use the pixel-art favicon portrait for website link previews and remove the
  former SVG-based social card.
- Use matched Aseprite captures of the orange gardener and a new black-coat
  variant in comparison screenshots, with descriptive captions and no arrow.
- Replace the website’s feature dividers with batch, annotation and comparison
  screenshots using the story video’s rounded corners and canvas edge blend.
  Add the combined comparison editor and its workflow to the walkthrough.
- Reduce empty space in the walkthrough's main-window screenshots with shorter
  windows and a three-file mixed batch showing uploaded, sending, and queued
  attachments.
- Give website text links consistent underlines and page links a small arrow,
  keeping the download badges free of arrows.
  Open external links in a new tab and move GitHub from the footer to a labeled
  SVG icon in the header, without an underline or arrow. Match the footer
  wordmark to the header's spaced green dot, including on phones.

- Replace the app's main-page cat with a separate purple-highlighted pixel-art
  version of the website rocket cat, preserving the header's size and layout.
  Use deep purple fur with muted lavender highlights for the dark interface.
  Adapt the website's original wispy portal ring as detailed Aseprite pixel art,
  keeping the dark center and cat independent. Remove the old ring PNG/WebP.
- Center the Apple logo and outlined “Download for macOS” label together in the
  shared website/README badge, with consistent alignment across renderers.

- Replace the website favicon and README illustration with a matching seated
  pixel-art kitten with upper-left lighting, muzzle-rooted README whiskers and
  clean, whisker-free 16 px and 32 px portraits. Remove obsolete cat exports and
  the temporary review board.
  Redraw the website's flying jetpack cat as a separate layered Aseprite asset,
  with back-mounted rocket barrels and visible colored exhaust with hot cores.

- Replace the apple in walkthrough screenshots with an original, saturated
  pixel-art cat carrying a shovel, with editable Aseprite artwork in the
  repository (#29).
- Brighten the round courtyard cat’s violet eye and slim its tail, with smooth
  bends, a blended hip attachment and pose-dependent lighting. Let the tail
  curl around its haunch, sweep toward and away from the viewer and swing high,
  with foreshortening, depth-aware overlaps and moving shadows. Choreograph
  fewer, slower gestures around the cat’s body and head movements, with quiet
  holds and brief follow-through. Smooth the terminal bend and tuck resting
  wraps closely around its haunch and paw.

- Autoplay the muted website story video on page load and remove its scroll
  seeking code, keeping chapter copy, paw trails and the finale scroll-driven.

- Replace Oxfmt with Bun 1.4.4's built-in formatter, extend formatting and typed
  lint checks to developer scripts, and type-check tests before execution (#28).
- Give the website story video and fallback stills symmetric rounded corners
  matching the download badge, with a subtle inset blend into the page canvas.
- Replace the website's three static story paintings with a detailed courtyard
  animation scrubbed by scrolling, retaining the chapter copy and still-image
  fallbacks. Distinct cat materials, expressive poses and consistent anatomy
  carry the pansy picture into a grounded GitHub box. End just after the final
  blink. Keep editable artwork and model references in one Aseprite master,
  with a direct export workflow that removes its temporary frames.
- Replace the walkthrough’s mascot examples with real application captures and
  focused annotations, including a local-path pixelation example.
- Refresh the website's brief feature copy for videos, annotations, and
  side-by-side comparison; remove the file-format footnote.
- Replace the website headline with “GitHub, illustrated.” and trim repeated
  explanations through the story, feature row, and footer.

### Fixed

- Keep the website video visible during loading and explicitly start muted
  playback after hydration so hidden-media policy does not stall autoplay.

- Serve website video byte ranges through a small Cloudflare Worker so cold-load
  scroll seeking works when the static asset host returns only full files.
- Let the website story video seek while its first frame is still buffering,
  recover on later readiness events, and start eligible downloads before hydration.
- Prevent website chapter text from briefly overlapping during directional
  transitions between copy blocks of different heights.

## [0.18.0] - 2026-10-23

### Added

- Opt-in Rust app benchmarks for image import, editor sessions, annotation
  previews/exports, pixelation, and comparisons, with CPU/memory regression checks.
  See the [measurement record](docs/research/app-performance-2026-10-23.md).

### Changed

- Move upload transport, status-menu ownership and the Finder service to typed
  Rust bindings without changing dependencies or workflows. Enforce desktop and
  updater thread requirements, narrow media codec unsafe operations, and give
  native glyph bitmaps explicit ownership and fallible allocation.
- Annotation exports reuse their compositing layer and skip empty rows, reducing
  CPU work while preserving rendered pixels. Image decoding, comparison creation,
  and preview textures avoid unnecessary pixel-buffer copies.
- Release builds generate the app's code together to reduce executable size,
  retaining existing dependencies and panic handling.

### Fixed

- Reopening a saved image no longer enables Discard or warns about losing
  history when there are no unsaved changes. Saved marks and undo/redo remain
  available for further editing.

## [0.17.7] - 2026-10-23

### Changed

- Custom URLs now match menu wording with `draft-from-clipboard` and
  `app-preferences`. Added `side-by-side-comparison` to open the comparison picker (#27).

## [0.17.6] - 2026-10-23

### Fixed

- **Send to Gatto** resolves Finder file references before importing, preventing
  `Could not inspect /.file/id=…` errors for selected files.

## [0.17.5] - 2026-10-23

### Added

- Finder integration through **Open With → Gatto** and a built-in **Send to Gatto**
  service, with no separate action installation. Opening files stages them for
  review, preserves batch and draft choices, and keeps supported files from mixed
  selections. Upload still requires an explicit click.
- `scripts/build-app.sh` compiles and packages a fresh local `dist/local/Gatto.app`
  without publishing. `scripts/build-dmg.sh` packages that bundle by default and
  prints the finished DMG's absolute path.

### Changed

- File imports consistently protect the current selection while files are being read.
- The image editor's Pen tool uses a freehand scribble icon, matching its drawing
  action. Its label and **P** shortcut are unchanged (#26).

## [0.17.4] - 2026-10-23

### Added

- Place up to 99 numbered walkthrough markers per image with **N**. Crisp vector
  badges use individual palette colors and double-circle borders. A corner drag
  resizes all markers and their numbers together; numbers stay upright. Deletion
  closes numbering gaps, and clones/pastes receive the next numbers. Edit optional
  descriptions in a full-width bottom overlay without moving or zooming the image.
  Only badges are embedded; single and bulk text copying append descriptions as
  numbered lists beneath their images without headings, including blank items
  for markers without descriptions. The ordered-list attachment icon appears
  whenever an image has markers. Editing supports undo/redo, Save, reopening,
  and Discard.

## [0.17.3] - 2026-10-23

### Added

- Open **Side-by-Side Comparison** from the native Advanced menu or menu bar
  icon. A small window stacks Left image above Right image, replacing drop zones
  with removable attachment cards as images are added. Command+V fills the first
  empty side. Adding both images closes the picker and prepares one PNG in the
  main window with an attachment loading spinner, ready for the regular editor.
  Fit the complete comparison, including labels and padding, within 3840 × 2160
  without enlarging small sources. Use high-quality resizing and reduce further
  only when needed to fit 9 MB initially or 9.5 MB after annotations. Preserve
  image proportions, top alignment,
  and a gap between the photos. File selection, dropping, and clipboard paste
  accept PNG, JPEG, and WebP images; GIFs and videos receive a warning.
  Comparison images have editable **Before** and **After** captions below the
  images, without a background, border, or tab shape. Captions share a baseline,
  wrap within independent columns, and accept Shift+Return for new lines.
  Center small images above wider caption columns without upscaling them.
  Double-click to edit with the freeform text tool's native caret and selection,
  keeping the caption anchor and width stable. Protect the caption row from
  annotations and allow pan gestures across it. Stop comparison annotations at
  the image row's lower edge when drawing, moving, resizing, or rotating; include
  stroke thickness, arrow caps, and grouped selections. Active drags bypass
  caption hover hitboxes so they resume immediately above the boundary.
  Caption edits participate in
  undo, redo, Save, and Discard, and appear in the saved PNG. Ordinary images
  keep their normal editor. Combining does not upload or modify either original.

### Changed

- Update GPUI Kit from 0.7.3 to 0.8.0 while retaining the compatible GPUI 0.3.9
  backend and existing features.
- Rename the menu bar action to **Draft from Clipboard**, keeping its **⌘V** shortcut.

## [0.17.2] - 2026-10-22

### Changed

- Separate the upload footer with a full-width divider. Show a denied cursor over
  disabled Upload buttons and a reminder to add an image or video when empty.

## [0.17.1] - 2026-10-22

### Changed

- Update tiny-skia to 0.12, Core Graphics to 0.25, and Core Text to 22 for
  annotation rendering and native text layout.
- Make the image-editing walkthrough easier to follow with short, task-focused
  guidance and screenshots for text, shapes, selection, pixelation, and saving.

### Fixed

- Refresh walkthrough screenshots before reviewing and committing each release;
  stop the release if screenshot generation fails.

## [0.17.0] - 2026-10-22

### Changed

- Rename the menu bar action to **Stage from Clipboard**, keeping its **⌘V** shortcut.

### Fixed

- Keep the latest saved annotations editable after Discard. Restore saved objects
  on the original image while clearing unsaved changes and undo/redo history,
  including across multiple preview images. Reopening still allows moving,
  resizing, editing, and saving those objects; uploaded PNGs contain flat pixels.

- Update Gatto's Cargo.lock version during release preparation, including when
  reusing a prepared release, so locked release checks pass without changing
  dependency pins.

## [0.17.0-beta.1] - 2026-10-22

### Added

- Choose Stable or Beta releases in App Preferences. Beta includes newer stable releases; returning to Stable keeps an installed beta until Stable catches up. Channel changes clear old offers and never install automatically.
- Choose release operations from a numbered menu showing the resulting version
  and channel, including advancing a beta or promoting it to Stable.

- Hold Shift to draw closed shapes with equal width and height or resize corners
  proportionally, including rotated shapes. Keep selection handles active when
  Shift is already held, preserve label minimums, and retain 15-degree Shift rotation.

- Anchor the properties shape menu beside the Shape button, centered on its row
  and kept inside the preview. Tighten floating palette and toolbar spacing and
  enlarge opacity and pixelation slider handles. Join the history bar directly to
  the tool bar with a small right inset, and keep XL labels fully visible.

- Speed up rapid typing by reusing unchanged text outlines and line shaping,
  keeping long words in bounded fragments, and batching visible text drawing.
  Apply the same rendering path to standalone text and shape, arrow, and line labels.

- Show blue wrapping bounds while creating or editing fixed-width text, without
  resize handles. Keep free-form text unboxed while typing, and turn it into a
  fixed-width box when directly resized. Selecting either kind shows its handles.

- Highlight all existing text when opening it for editing or double-clicking
  within an active input, including standalone text and shape/arrow/line labels.
  Typing replaces the selection; arrow keys move to its beginning or end.

- Move objects with their labels when dragging the text, including arrows and
  lines. Transparent shapes pass through blank text-box areas until selected.
  Confirmed Discard closes the preview and clears its editing history.
- Rename Duplicate to Clone, place clones a full selection width to the right,
  and add Command+D. Copy editable selections with Command+C and paste at the
  canvas cursor with Command+V, preserving grouped geometry and styles.
- Narrow the pixelation brush slider to 30–138 screen points, keeping its 64-point
  default and continuous sizing with a paintable minimum.

- Preserve visible shaft beyond both arrow caps when multiline labels grow or
  arrows are shortened, bent, or rotated in a group. Check the full label footprint
  at every angle without shrinking text or moving a fixed opposite endpoint.

- Keep the pixelation brush circle and hover preview at a constant screen size
  while zooming, with new strokes matching the circle and existing strokes fixed
  to the image. Remove dark brush outlines and tile seams during zoomed previews.

- Keep short arrow and line labels on one line, wrap longer labels between words
  using the path length and cap clearance, and preserve manual Enter line breaks.
  Prevent fractional-width rounding from splitting words. Keep enough space for
  text while typing or resizing endpoints, without shrinking its font.

- Move Pixelate to the far right after shape overflow and give it a circular,
  colored icon. Preview mosaic pixels inside the blue brush circle on hover,
  beneath annotations, without changing artwork or history until painting.

- Replace pixelation brush size presets with a continuous slider, matching the
  opacity control. Offer fine control for small brushes with a paintable minimum.

- Simplify selection indicators to blue outlines and blue corner handles with
  black centers. Keep edge resizing and hover cursors active without visible
  midpoint handles, including group selections.

- Standardize app actions around the landing page's outlined neutral buttons and
  purple primary buttons. Match attachment, preference, log, preview, and dialog
  actions; balance Upload's label and icon proportions. Share button sizing and
  confirmation footers while preserving annotation-tool styling.

- Simplify the unsaved-changes dialog with compact, consistently sized buttons:
  Save is primary, Cancel and Discard share a neutral style, and spacing separates
  Discard from the other choices. Shorten the heading and explanation.

- Render text inside closed shapes in white with a black outline regardless of
  the shape color, while keeping standalone text colors selectable.

- Give rectangles and polygon shapes slightly rounded corners. Allow resize
  handles to cross the opposite edge or corner and continue on the other side,
  including rotated objects and groups. Reflect geometry while keeping text
  readable, preserving label minimums, and updating resize cursor direction.

- Calibrate annotation presets once to each image's opening view, including text,
  labels, and click-created shapes. Drawing before and after zooming
  produces matching stroke widths and font sizes. Retain those units when
  resizing the window or reopening saved work. Fit large images into the preview
  without enlarging small images; retain one actual zoom percentage.
- Place default-size closed shapes with a click, including transparent shapes.
  Line clicks place a visible dot with overlapping, draggable endpoints; arrow
  clicks leave the artwork and undo/redo history unchanged.
- Add a native Rust image annotation editor with a tldraw-style bottom toolbar,
  contextual twelve-color palette, outlined text, wrapping and resize handles,
  sixteen closed shapes plus a line, patterned fills, curved arrows with independent caps, pen,
  pixelation, erasing, and undo/redo. Preserve GIF playback as preview-only.
  Save flattened edits, including off-image annotations, then close the preview
  while retaining the original and full history for reopening. Use text-labelled
  Save and Discard actions, disable unavailable actions, show saving progress,
  and offer Save, Discard, and Cancel when exiting with unsaved edits. Discard confirms restoring the
  original and clearing all undo/redo history. Stroke presets use tldraw’s 2/3.5/5/10 size steps.
  Live drawing caches native GPU geometry; PNG rasterization runs in the background.
  Right-click objects to bring them forward/to front or send them backward/to back.
  Move and resize each continuous pen stroke as one object. Give pixelation a
  photo-thumbnail icon.
  Paint pixelation with a circular brush and blue cursor preview, with four brush
  sizes. Strokes stay fixed and can be undone/redone, but cannot be selected,
  moved, resized, or erased.
  Put rectangle and ellipse directly in the bottom toolbar, with the shared
  17-item shape picker above its chevron and beside the shape properties button.
  Add a zoom percentage menu with zoom in/out, actual 100%, and fit commands.
  Keep the preview open on Escape, clearing only focus/selection. Confirm exit
  through the close button or Command+W, discard preview edits/history on exit,
  and reopen from the last applied image.
- Resize objects from selection borders and corners with directional cursors,
  move selected transparent shapes from their interiors, and rotate shapes,
  text, and pen strokes just outside selection corners. Keep rotation consistent
  across preview, hit testing, history, and exported images.
- Rework text using tldraw's documented behavior: fixed text presets, automatic
  or fixed-width standalone text, left/center/right alignment, and shape-label
  top/middle/bottom alignment. Shape labels wrap across padded rectangular bounds,
  grow their hosts, and enforce content minima during resizing rather than
  shrinking or disappearing. Include labels on X boxes and checkboxes.
  Add editable arrow labels with path-relative positioning, dragging, center snap,
  endpoint clearance, and transparent shaft cutouts.
  Use one native glyph layout for editing, hit testing, preview, and export,
  including rotated caret/selection coordinates, native composition, plain-text
  clipboard operations, and local text undo/redo. Remove opaque editing fields
  and editing-only width/padding changes. Preserve one font and plain text.
  Replace generic fill-option icons with swatches showing transparent, soft,
  solid, and hatched fills.
- Add box selection, Shift-click selection, and Command+A, with shared movement,
  proportional resizing, rotation, styling, stacking, duplication, deletion,
  and one-step undo. Keep pixelation fixed and outside object selection.

### Changed

- Give Release channel its own section in App Preferences, including the channel
  dropdown, update check, and update status.
- Replace the app's direct HTTP, menu-bar, global shortcut and dynamic-loader
  dependencies with bounded macOS adapters. Keep upload progress, cancellation,
  safe retry behavior, menu actions and configurable shortcuts.
- Replace Toastify with the website's own accessible notification and use Bun's
  built-in TypeScript checker. Require locked local tools, disable install
  scripts, audit JavaScript dependencies with visible expiring exceptions, and
  run builds before signing credential checks.

- Widen the preview's Save button in both idle and loading states so its spinner
  and full “Saving…” label fit without resizing or truncation.

- Remove Gatto's direct `ttf-parser` dependency and the unused non-macOS annotation
  text fallback. Annotation text continues to use macOS CoreText for layout,
  preview, and PNG export.

### Fixed

- Preserve native color emoji in annotation text and labels, including selection
  and PNG export. Match whole-object opacity between preview and saved images.

- Open image and GIF previews maximized on first use, allow resizing without a
  maximum content size, and preserve the chosen size when reopening the window.
- Leave completed drawings and new text unselected, so palette changes prepare
  the next object without restyling the last one or adding artwork undo steps.
- Hide selection outlines and handles while drawing, preserving selection and
  transform controls for finished objects.
- Orient rotate cursors around all four selection corners and follow object or
  group rotation. Align edge and corner resize cursors to the rotated axes, and
  update cursor direction immediately during a drag.
- Update rotation and directional resize cursors on hover with small outlined
  double-arrow silhouettes, keeping the regular pointer while moving objects.
  Preserve canvas cursor priority over floating element defaults.
- Always highlight one active size preset, including default stroke and brush
  sizes and the closest preset for custom text or stroke sizes.
- Give every shape a darker fill and matching brighter strokes from one palette
  choice. Extend X-box diagonals to the corners and match checkbox proportions
  to the reference, with both symbols following their border's color and dash
  style in the preview and exported image.
- Keep mirrored filled arrow shapes solid where their borders overlap the fill.
- Match rectangle, ellipse, and shape-menu icons to the other tool icons' size
  and proportions.
- Keep object handles and canvas drags moving across floating controls instead
  of freezing until the pointer leaves a menu.
- Keep filled arrowheads solid where their caps overlap the shaft.
- Render pixelation with cached textures, updating only newly painted tiles, to
  avoid rebuilding thousands of mosaic primitives per frame. Apply it only to
  the source image beneath annotations, in both the editor and exported output.
- Highlight selected arrows along their path, with endpoint and bend handles,
  without a bounding rectangle.
- Trim arrow shafts inside filled triangle caps so their rounded ends cannot
  protrude beyond the tip, in both preview and exported output.

## [0.16.3] - 2026-10-20

### Fixed

- Restore Escape navigation from App Preferences when the app-wide Escape action
  is enabled, including focused inputs and cleared control focus. Keep dialog
  dismissal and shortcut-recording cancellation ahead of returning to the main page.

## [0.16.2] - 2026-10-20

### Changed

- Use `diskutil image attach` and `diskutil eject` for installer packaging and
  release-size measurements instead of the deprecated `hdiutil` commands.

## [0.16.1] - 2026-10-20

### Fixed

- Keep every dropped or pasted file when switching an existing attachment to
  bulk upload. Enable bulk upload for multi-file input into an empty draft.
- Close the focused extra window with Escape, including Application logs, image
  previews, and Rooftops, even without a focused control. Preserve the main draft
  and existing dialog and Preferences Escape behavior.

## [0.16.0] - 2026-10-19

### Added

- Add an unchecked **Copy images as Markdown** preference to use
  `![description](URL)` instead of sized HTML image tags across individual copy,
  bulk copy, and Quick Copy, including existing uploads.
- Add an unchecked **Allow videos up to 100 MB** preference for eligible paid
  GitHub plans. Apply it to every import path, Quick Copy, and compression;
  retain the 10 MB image/GIF limit and recheck staged videos before upload.
- Offer Cancel / Compress for oversized video imports. Use native hardware
  H.264/AAC MP4 compression with original resolution, progress, cancellation,
  bounded retries, and strict final size validation. Keep source files unchanged
  and provide recording guidance, including clips under 15 seconds.
- Upload MP4, MOV, and WebM videos through drag/drop, file selection, or copied
  Finder files, including mixed batches and Quick Copy. Open video previews in
  the default macOS video app with its playback and audio controls.
- Play animated GIF frames in the image preview, with their recorded timing,
  pausing when inactive and respecting Reduce Motion.
- Stream attachment uploads with byte progress, queued/waiting states, cancel,
  a five-minute total timeout and 90-second inactivity timeout, and actionable
  network, access, format, size, rate-limit, and server errors.

### Changed

- Default each image/video to 10 MB for Free-plan compatibility. Keep videos as
  private temporary snapshots for stable previews/retries without full-memory
  buffering. Separate copied snippets with blank lines for GitHub video players.
- Copy uploaded images as HTML `<img>` elements by default, with width, height, and alt text
  for GitHub Markdown. Normal, bulk, and Quick Copy uploads use the image's pixel
  dimensions and escape HTML attributes.

### Fixed

- Restore the original gap between the drop zone and attachment previews by
  rendering the compression panel only while a compression job is active.

## [0.15.4] - 2026-10-19

### Added

- Add **App Preferences** with **⌘,** to the Gatto application menu. Show **⌘Q**
  for Quit and **⌘V** for Preview from Clipboard in the cat icon's menu, plus the
  enabled Quick Copy shortcut, which stays in sync with shortcut preferences.

## [0.15.3] - 2026-10-19

### Added

- Add **Gatto → Check for Updates…** to the macOS application menu, with a native
  version prompt, GitHub release link, and Update/Cancel choices. Report when no
  update is available or checking fails; preserve quiet scheduled checks and the
  existing Update controls.

## [0.15.2] - 2026-10-19

### Added

- Press **Escape** in App Preferences to return to the main page, just like **Done**.

## [0.15.1] - 2026-10-19

### Added

- Open App Preferences with **Command+,** while Gatto is focused.

## [0.15.0] - 2026-10-19

### Added

- Add a Homebrew cask that installs Gatto and its GitHub CLI dependency.
- Add quiet update checks while Gatto runs, using Sparkle’s four-hour scheduler.
  A compact Update control downloads, verifies, installs, and restarts only after
  a click, with retry support and protection for active uploads.
- Add linked game-development research covering engines, gameplay, physics,
  assets, NPCs, story structure, and project scope.

### Changed

- Guide version selection and release notes, run release checks, commit and push
  code, verify uploaded assets before publication, and automatically refresh,
  verify, commit, and push the README figures and Homebrew cask. Interrupted
  publication or metadata updates can resume without rebuilding.
- Start at Login now runs quietly in the menu bar without creating a window or
  showing a Dock icon; shortcuts and update checks start independently of the UI.
- Keep the website's Share scene pinned while a final paw trail reaches an
  unnumbered rainbow pawprint marker. Reverse scrolling retraces the trail.
- Adapt website chapter controls and pawprint density to the available width,
  center the tracker on wide screens, and preserve keyboard focus when compact
  controls are hidden.

### Fixed

- Load Bun's types for release scripts in editors and provide a dedicated script
  type check.

## [0.14.0] - 2026-10-17

### Added

- Add a scroll-revealed Gattoverse portal between the website download area and
  footer, with matching torn-paper edges, a watercolor setting, and a jetpack cat
  that approaches and floats. Reduced motion shows a static composition.
- Show a dismissible “Gattoverse mini game coming soon.” notice when the portal
  is activated, with keyboard support and a contrasting notification that slides
  into the top right.

### Fixed

- Keep the website paw trails progressing to each chapter, stop them at the
  selected marker when using chapter controls, and return to normal page scrolling
  as Share arrives. Remove the divider above the chapter tracker.
- Keep website illustrations inside their scenes on wide, shorter screens,
  preventing overlap with the chapter tracker.
- Refine the website cats’ materials, lighting, limbs and tail poses, and correct
  the GitHub tray and picture placement across the story.
- Avoid a Solid development warning when synchronizing the initial story chapter
  and keyboard focus.

## [0.13.0] - 2026-10-17

### Added

- Support repositories owned by personal GitHub accounts as well as organizations.
  App Preferences now accepts a GitHub account/organization login, preserving
  existing organization settings. Changing owners clears the previous selection
  and pins to keep uploads tied to the chosen owner.
- Added the public Gatto website with an illustrated scrolling story, chapter
  navigation, download links, and links to setup, walkthrough, and support guides.
  The story supports fast scrolling, reduced motion, and narrow screens, with
  individual paw prints that adapt to the available space.
- Added a black cat favicon inspired by the website's luminous character, with
  cyan and violet eyes, scalable artwork, browser fallback sizes, and an Apple
  touch icon.
- Added `bun deploy:web` to build and update the existing Cloudflare site using
  the beta `cf` CLI, keeping account configuration in the local environment.

### Changed

- Updated GPUI Kit from 0.7.1 to 0.7.3 and serde_json from 1.0.152 to 1.0.154.
- Replaced the README download link with a badge; the release-size updater keeps
  its target aligned with the measured release.

## [0.12.1] - 2026-10-14

### Added

- Added a Bun/TypeScript release-size updater and documentation maintenance guidance.

### Changed

- Shortened the README around macOS use, key features, and measured release sizes;
  moved setup and developer instructions into linked guides.

## [0.12.0] - 2026-10-14

### Added

- Automatically eject the matching installer disk in the background after Gatto
  launches from Applications, without extra instructions or cleanup prompts.
  Busy or ambiguous disks are left alone; the downloaded DMG is preserved.

### Fixed

- Restore Command+W to close the focused window and Command+Q to quit from any
  app window, including while a text field is focused. Add native Close Window
  and Quit Gatto menu items showing their shortcuts.

## [0.11.1] - 2026-10-14

### Changed

- Simplified the DMG installation window to show "Drag and Drop" without
  persistent names beneath the app and Applications icons.

### Fixed

- Prevented horizontal scrolling from exposing a white strip beside the DMG artwork.

## [0.11.0] - 2026-10-14

### Changed

- Replace the ZIP download with a signed, notarized DMG featuring original dark
  anime-cat artwork, a curved matte arrow, and an Applications folder shortcut
  for drag-to-Applications installation.

## [0.10.5] - 2026-10-12

### Changed

- Documented the Touch Bar window-close workaround, its upstream GPUI issue,
  validation limits, and requirements for safely restoring native window closing.

## [0.10.4] - 2026-10-12

### Fixed

- Mitigated window-close crashes on Touch Bar Macs by hiding and reusing macOS
  windows instead of destroying them. Closing still clears preview images and
  resets Rooftops; reopening logs refreshes their contents. Dock reopening keeps
  its main-page behavior, and Quick Copy remains entirely windowless.

## [0.10.3] - 2026-10-12

### Fixed

- Clicking the Dock icon opens the main page when no windows are open, while
  preserving the current page of existing windows.
- Windows now close independently instead of being hidden and retained, keeping
  Gatto running after the last window closes and avoiding crashes from
  programmatic close actions such as Close the window after copy.
- Quick Copy uploads entirely in the background without creating a window or
  disturbing staged images. Successful uploads copy Markdown and send a macOS
  notification; missing configuration or upload failures notify without changing
  the clipboard.

## [0.10.2] - 2026-10-11

### Changed

- Clarified that images are uploaded directly to GitHub and Gatto has no backend
  or image-hosting service of its own.
- Expanded setup, bulk upload, preview, recovery, uninstall, release, and
  architecture documentation, with guidance for contributors.
- Corrected security guidance for Quick Copy, supported versions, and disabled
  CI and dependency-scanning workflows.

## [0.10.1] - 2026-10-11

### Changed

- Updated Rooftops coins with a clearer baby-kitten design and ornate gold detailing.

### Fixed

- Applied the app's window-teardown workaround to Rooftops to address crashes when
  closing its window in bundled builds. Closing resets the game, so reopening
  starts a fresh run.

## [0.10.0] - 2026-10-11

### Added

- Added Rooftops, a three-level black-cat platformer.
- Added cat-face coins, rats and owls, lantern checkpoints, parallax rooftops, and illuminated
  apartments with animated residents to Rooftops.
- Added a results screen with coins, kills, deaths, and active play time, plus a
  high-resolution scorecard download to Downloads.
- Added Rooftops documentation and walkthrough screenshots.

### Changed

- Refined hover feedback in the main window.

### Fixed

- Improved Rooftops rendering performance and kept its status and completion prompts readable over
  the scrolling scene.
- Prevented score values from clipping in the results screen and walkthrough screenshots.
- Corrected the cat's ear placement to match its profile view during gameplay and on scorecards.

## [0.9.1] - 2026-10-11

### Fixed

- Fixed the default global Quick Copy shortcut to Command+Shift+G so it matches the documented shortcut and the app's built-in default.

## [0.9.0] - 2026-10-10

### Added

- Added a Settings link to the Gatto GitHub repository with author attribution.

## [0.8.2] - 2026-10-10

### Changed

- Changed the Markdown copy shortcut from Command+Shift+M to Command+C for single and bulk uploads.
- Show the Markdown copy shortcut hint after any successful upload, including a single image.

## [0.8.1] - 2026-10-10

### Changed

- Removed the Command+Shift+C URL-copy shortcut. When multiple uploads are available, the uploader
  now shows a Command+Shift+M hint for copying all uploaded Markdown snippets.

## [0.8.0] - 2026-10-10

### Added

- Added an optional global Quick Copy keyboard shortcut with a built-in shortcut recorder and
  macOS hotkey registration that does not require Accessibility permission.
- Added a preference to close the main window after copying uploaded URLs or Markdown snippets.
- Added a help icon that opens the repository walkthrough in the default browser.

### Changed

- `cargo run` now starts the Gatto app directly even though the repository also contains the
  walkthrough screenshot generator.
- Replaced wordy actions and supporting text throughout the main window, App Preferences, and
  Application Logs with compact icons, concise labels, and contextual tooltips.
- Simplified pinned-repository management and clarified the organization, Quick Copy, and general
  preference groups.
- Expanded the walkthrough to cover GitHub CLI setup, the shortcut recorder, the custom `gatto://`
  URL scheme, and every supported action, with updated screenshots.

### Fixed

- The repository picker now opens immediately when loading begins, shows its loading indicator
  inside the dropdown, and stays open when the repository list arrives.

## [0.7.0] - 2026-10-10

### Added

- Added `gatto://` URLs for opening the app, previewing the clipboard, running Quick Copy, and
  opening App Preferences from macOS automation.

## [0.6.2] - 2026-10-09

### Added

- Added an app walkthrough with regenerated screenshots and a deterministic macOS command for updating them.

## [0.6.1] - 2026-10-09

### Fixed

- Clicking the Dock icon reopens and activates the main screen after its window has been hidden.

## [0.6.0] - 2026-10-09

### Added

- Copy all uploaded Markdown snippets from the bulk attachment list, joined by newlines.

### Changed

- Uploaded results now remain in the attachment list with color-coded preview, uploading,
  uploaded, and failed states; each uploaded attachment owns its Markdown copy button instead of
  rendering a separate URL/Markdown success panel.
- Renamed Paste & Preview to Preview from Clipboard and Paste to URL to Quick Copy. Quick Copy now
  copies Markdown, runs in the background, and reports completion through a native macOS
  notification. Unsaved image drafts are labeled Draft, and the organization save button reflects
  whether the current value is already saved.

### Fixed

- Secondary windows are hidden and retained when closed, including the preview Escape shortcut,
  so closing a preview or Application logs window cannot tear down the main bundled app.
- Quick Copy discards its staged images and results after upload, so later clipboard previews do
  not prompt to replace an image from a completed Quick Copy.

## [0.5.0] - 2026-10-09

### Added

- Bulk upload mode for staging and uploading multiple images at once, including a prompt to switch
  modes when adding several images to an existing draft.
- Reset app option that clears local Gatto data and returns the app to first-run setup.

### Changed

- The previously selected repository is restored immediately at launch; GitHub authentication and
  the full repository list now load only when needed for an upload or repository selection.
- Staged image descriptions now open directly in an editor, and the replacement dialog supports
  keyboard shortcuts.

## [0.4.1] - 2026-10-09

### Fixed

- Restored GitHub attachment upload query parameters after the reqwest 0.13 dependency update.

## [0.4.0] - 2026-10-08

### Added

- Full-size image preview window for staged images, with previous and next navigation, an image
  position indicator, and left/right arrow key shortcuts.
- Multiple staged images, each tracked with its own name, description, and uploaded URL.
- Paste & Preview, Paste to Markdown, and Paste to URL actions in the menu bar, shown when a
  repository is pinned.
- Copy button in the Application logs window.
- The last used repository is remembered in settings.

### Changed

- Status messages are now shown as notifications instead of inline text.
- Main and Application logs windows can be hidden independently on macOS.

## [0.3.1] - 2026-10-08

### Fixed

- Image uploads failing with "error sending request" on networks that re-sign HTTPS traffic with
  a corporate certificate; the app now trusts the macOS system keychain.

## [0.3.0] - 2026-10-08

### Added

- An in-memory Application logs window with safe diagnostic events and copy support.
- GitHub CLI path diagnostics, including standard Homebrew locations and the optional
  `GH_PATH` override for custom installations.
- A Quick Paste menu bar action for staging a clipboard image against a pinned repository.
- Minimum and maximum window sizes for the main app and Application logs windows.
- A transparent rocket-cat illustration for the app header and project README.
- A close control on staged image previews for discarding an image draft.

### Changed

- Rebranded the app, package, bundle, release artifact, settings directory, and login item as
  Gatto.
- Reworked the Dock icon as a rounded blue-to-indigo tile with a dimensional rocket-cat mark.
- Reworked the main header into a responsive hero layout with an enlarged illustration.
- Closing the main window discards its staged image, and Quick Paste always opens the main page
  with a fresh image draft.

## [0.2.0] - 2026-10-07

### Added

- Required GitHub organization setting; the app asks for it on first launch and
  loads that organization's repositories.
- Dock icon while the window is open, alongside the menu bar item.
- Dark-only theme with an accent color palette.
- App icon built with Icon Composer, shared by the Dock, menu bar, and app window.
- Manually triggered release workflow publishing an ad-hoc signed Apple Silicon
  `Gatto.app` bundle archive and SHA-256 checksum to a
  commit-specific GitHub prerelease from `main`.
- Contributor, security, community, and project setup documentation.
- GitHub issue and pull request templates.
- Automated formatting, linting, checking, and test workflow definitions.
- Automated dependency update configuration.
- A committed Cargo lockfile, dependency source/license policy, and manually
  triggered RustSec/OSV supply-chain scanning.
- App Preferences page with a persistent organization, pinned repositories, and Start at Login.
- App version and build commit hash in App Preferences.
- Menu bar action for opening App Preferences.
- Explicit copy buttons for the uploaded URL and Markdown image snippet.
- Command+Shift+C and Command+Shift+M shortcuts for copying the uploaded URL and
  Markdown image snippet, with shortcut hints in the copy button tooltips.

### Changed

- Renamed Settings to App Preferences.
- The main screen scrolls when the window is small, and long text wraps.
- Status messages appear only for warnings, errors, and copy confirmations.

- Updated GPUI Kit from 0.7.0 to 0.7.1, including its compatible GPUI 0.3.8
  snapshot.
- Updated tray-icon from 0.26.0 to 0.26.1.
- Pinned GitHub Actions by immutable commit and removed third-party toolchain/cache
  actions from the primary CI workflow.
- CI checks formatting on Linux before running macOS lint and tests, caches Cargo
  output with `actions/cache`, and skips documentation-only changes.
- OSV scanning ignores informational advisories on transitive GPUI dependencies
  that have no patched release, with expiry dates for re-review.
- Upload results are displayed without automatically changing the clipboard.
- Documentation now describes settings persistence, login startup, and explicit
  clipboard behavior.

## [0.1.0] - 2026-10-07

### Added

- Initial macOS menu bar application built with Rust, GPUI, and GPUI Kit.
- Clipboard, drag-and-drop, and file-picker image staging.
- Repository loading through the authenticated GitHub CLI account.
- GitHub user-attachment uploads with automatic clipboard copying.
- Retry-friendly error handling that preserves the staged image.
