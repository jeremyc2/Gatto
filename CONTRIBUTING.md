# Contributing

Thank you for helping improve Gatto. Contributions of code,
documentation, bug reports, and focused feature proposals are welcome.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Before you begin

- Read the [architecture overview](docs/ARCHITECTURE.md). For app configuration,
  use the [setup guide](docs/SETUP.md).
- Search existing issues and pull requests before opening a new one.
- For a substantial change, open an issue first so the approach and scope can be
  discussed before implementation.
- Report security problems privately as described in [SECURITY.md](SECURITY.md).

## Development setup

Build on macOS 13 or newer. Install the Xcode Command Line Tools:

```sh
xcode-select --install
xcode-select -p
```

If the tools are already installed, verify the selected developer directory with
the second command. For linker or SDK problems, see
[Support](SUPPORT.md#development-builds).

Install Rust through the official [rustup installer](https://rustup.rs/):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Choose the default installation, restart Terminal, and verify it:

```sh
rustc --version
cargo --version
rustup --version
```

Quit any running Gatto copy before starting a source build. The installed app and
a development executable can run together, but their global shortcuts compete
and their in-memory preferences can differ.

Install [Bun](https://bun.sh/docs/installation), then clone and run the project:

```sh
git clone https://github.com/jeremyc2/Gatto.git
cd Gatto
rustup update stable
rustup component add rustfmt clippy
cargo fetch --locked
bun --no-env-file scripts/prepare-video-encoders.ts
cargo run
```

Entering this repository selects the stable toolchain in `rust-toolchain.toml`,
including formatter and linter components. Gatto requires Rust 1.101 or newer.
Follow the
[app setup guide](docs/SETUP.md#2-connect-github-cli) for GitHub CLI authentication
before trying uploads. To create a complete optimized app with bundled codec
helpers, run `./scripts/build-app.sh --release`. A bare `cargo build --release`
does not package those helpers alongside the executable.
A source build can run on Intel macOS; published bundles currently target Apple Silicon.
The first preparation downloads hash-pinned source archives and build tools into
ignored `.tools/video-encoders`; subsequent builds reuse the verified helpers.
Xcode command-line tools compile the libraries. No Homebrew codec installation
is required for app compression. Intel codec builds are supported by the recipe
but have not been validated on an Intel machine in this change.

## Pixel art tooling

For pixel art and sprite animation, follow [Aseprite MCP setup](docs/agents/aseprite.md)
to install the optional local server and verify it. The repository includes an
Aseprite agent skill with the upstream drawing and animation guidance.

## Artwork refresh requirements

`bun refresh:assets`, app releases and `bun deploy:web` require these tools:

| Tool | Purpose | Installation |
| ---- | ------- | ------------ |
| Full Xcode, including Icon Composer, `actool`, Swift and the macOS SDK | Compile app icons and render native screenshots/previews | Install [Xcode](https://developer.apple.com/xcode/). Command Line Tools alone do not include everything this refresh needs. |
| [Aseprite](https://www.aseprite.org/) | Export the saved pixel-art masters and animation frames | Install separately and set `ASEPRITE_PATH` in your environment or `.env.aseprite`; see [configuration](docs/agents/aseprite.md#setup). The MCP server is optional for refreshing assets. |
| [FFmpeg](https://ffmpeg.org/download.html) (`ffmpeg` and `ffprobe`) | Encode and verify the story video | Install separately: `brew install ffmpeg`. |
| Bun and Rust/Cargo | Run the exporters and compile the screenshot renderer | Install separately; see [development setup](#development-setup) and [website setup](web/README.md). |
| AppKit, Metal, Finder and system image/disk utilities | Native rendering and DMG packaging | Included with macOS; the development SDK is supplied by Xcode. |

With [Homebrew](https://brew.sh/) installed, `brew install ffmpeg` supplies both
`ffmpeg` and `ffprobe`. Xcode supplies Icon Composer. Image resizing and WebP
encoding use `Bun.Image`; favicon assembly and canvas composition use macOS's
Core Graphics/ImageIO frameworks. No ImageMagick, Sharp or separate WebP tools
are required.

## Local app bundle

To test Finder integration, URL handling, or installation without publishing:

```sh
./scripts/build-app.sh
open dist/local/Gatto.app
```

This compiles the current source in debug mode for your Mac and packages a fresh
app at the absolute path printed on completion. Use `--release` for an optimized
build. The script works from any directory, replaces only `dist/local/Gatto.app`
after a successful build and ad-hoc signature check, and does not install over
Applications. Quit an already running Gatto before opening this bundle. Launch it
once to let macOS register its Open With types and **Send to Gatto** service.
Local bundles omit Sparkle and release credentials; automatic updating is unavailable.
For normal installation testing, copy the bundle to Applications before launching.

To package that local bundle into a DMG:

```sh
./scripts/build-dmg.sh
open dist/gatto-preview.dmg
```

`build-dmg.sh` packages an existing app; it does not compile. Its default input is
`dist/local/Gatto.app`; its output is `dist/gatto-preview.dmg` and must not already
exist. Both paths can be overridden. See [DMG previews](docs/RELEASING.md#preview-the-installation-window).
`release.sh` owns production signing, notarization, updating, and publication in
`dist/release`; local app builds and DMG previews use no publishing workflow.

## Project layout

| Path                        | Contents                                                           |
| --------------------------- | ------------------------------------------------------------------ |
| `src/`                      | Rust interface, GitHub uploads, and macOS integration.             |
| `web/`                      | Solid website, Bun build and development tools, and website tests. |
| `docs/`                     | User guides, architecture, decisions, and research.                |
| `scripts/` and `packaging/` | Build, packaging, release tools, and assets.                       |
| `.github/`                  | Contribution templates and retained workflow definitions.          |

## Making a change

1. Create a focused branch from the default branch.
2. Keep the change small enough to review comfortably.
3. Add or update tests when behavior changes.
4. Update the README, architecture notes, and changelog when relevant.
5. Avoid committing credentials, generated build output, or local editor files.

Keep platform-specific code isolated and preserve the menu bar lifecycle. User
errors should be actionable, and failed uploads should not discard a staged image.
New UI should remain keyboard accessible and usable with macOS accessibility
features.

Clipboard writes must always follow an explicit user action. Changes to settings
storage or Start at login must preserve the per-user scope documented in
[the architecture notes](docs/ARCHITECTURE.md). Never persist GitHub credentials.
Scratchpad and projects persist media and upload URLs in their workspace folders;
settings contain only preferences. See
[local data and recovery](SUPPORT.md#local-data-and-recovery) for storage locations.

## Code quality

Before opening a pull request, run:

```sh
cargo install --locked cargo-deny --version 0.20.2
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
./scripts/test-updater.sh
./scripts/test-platform.sh
bun audit:dependencies
bun typecheck:scripts
bun lint:scripts
bun test:scripts
cargo deny --locked check --hide-inclusion-graph advisories licenses bans sources
```

The Rust test suite validates real saved settings, project manifests, and
annotation sidecars against the schemas in `schemas/`, using an offline, test-only
JSON Schema validator. Update the owning schema whenever a persisted format changes.

Apply formatting with `cargo fmt --all`. Please resolve warnings rather than
silencing them unless there is a documented reason.

The native updater tests download the pinned Sparkle SDK and compile a Swift
harness and signed test feed. `bun scripts/test-update-install.ts` also checks
Sparkle’s scheduler and installs/relaunches disposable app bundles. These use
isolated preferences and temporary test signing keys; ordinary
`cargo run` does not load Sparkle or contact the release feed. See
[Releasing](docs/RELEASING.md#one-time-updater-signing-setup) for bundled builds.

Release-workflow tests mock native tools, Git and GitHub; they never publish or
push real code. The normal release script runs these checks before offering to
commit code. See [Releasing](docs/RELEASING.md#release-with-one-command).

Root release scripts and their tests use the root `tsconfig.json`, which loads
Bun's types for editor diagnostics and `bun typecheck:scripts`.
Use Bun 1.4.4 or later. `bun test:scripts` type-checks before running tests;
`bun lint:scripts` also checks typed lint rules and formatting. Apply script
formatting with `bun format:scripts`. Bun's native formatter reads the root
`bunfig.toml`; no formatter package is installed.

### Website

Use Bun for website tooling. From the repository root:

```sh
bun install --frozen-lockfile --ignore-scripts
bun build:web
bun lint:web
bun test:web
```

Run `bun dev:web` for a local preview and `bun format:web` to apply formatting.
[Website development](web/README.md) owns the compiler, asset, dependency and
preview details. Preserve the approved design and copy during implementation
changes. Website checks do not replace the Rust checks for app changes.

With the beta `cf` CLI installed and signed in (`cf auth login`), `bun deploy:web`
builds and updates the existing `gatto` Worker. Set `CLOUDFLARE_ACCOUNT_ID` in your
environment or the ignored root `.env.cloudflare` file. Put any Cloudflare API
token there too. The deploy script reads this file explicitly and passes
Cloudflare settings only to `cf`; build subprocesses run without them. Keep
credentials out of root `.env` so ordinary Bun commands do not load them.
Aseprite uses its own ignored `.env.aseprite` file. Use `bun deploy:web --dry-run`
to validate without uploading.

## Documentation and manual verification

Run `bun check:docs` after editing Markdown to check local file/image references
and heading anchors. The same check runs in the script tests during a release;
external website availability is not checked.

Follow [documentation upkeep](docs/agents/documentation.md) for each guide’s scope,
release-size updates, and link checks. Record user-visible changes under
**Unreleased** in [CHANGELOG.md](CHANGELOG.md).

### Walkthrough screenshots

To inspect the video upload UI without changing personal settings, use
`cargo run --locked --features walkthrough-screenshots --bin walkthrough-screenshots -- /tmp/gatto-video-review --video-upload-review`.
It renders the compressed-video row, progress card and click-open Preferences
info popover using isolated fixtures. Remove the generated images after review.

Run `bun refresh:assets` on macOS to export the approved artwork, compile the app
icons, regenerate documentation screenshots and the installer preview, and export
the website screenshots. Both the release script and `bun deploy:web` run this
before building and checking their outputs. An export failure stops either workflow.
Install the [artwork refresh requirements](#artwork-refresh-requirements) first.
It runs the existing `export:story` command for the saved animation and its stills.
Inspect the generated images before committing.

For app screenshots alone, run `./scripts/update-walkthrough-screenshots.sh`.
The script renders the production GPUI interface through its off-screen Metal
renderer with fixed in-memory examples and committed source captures. Preferences
captures fit the full settings page and check for clipping. The script does not
contact GitHub, read or modify saved preferences, use UI automation, or require Screen Recording
permission. It overwrites `docs/images/walkthrough/`, including the Rooftops game,
results, and exported scorecard images, and generates rounded white frames in
`framed/` for Markdown guides. Website exports use the unframed captures. Editor captures include the overview,
text editing, shape choices, grouped selections, pixelation brush, and save/close
dialogs. Each editor capture starts with a fresh scene and at most two feedback
items; the pixelation example covers a local path. Source crops, framing, and
attribution are recorded in [walkthrough captures](docs/design/walkthrough-captures.md).
The installer preview uses the same layout/background as the DMG, the compiled
app icon, and macOS's Applications shortcut icon. It omits window chrome and uses
the same rounded white frame. See [installer previews](docs/RELEASING.md#preview-the-installation-window).
For only the numbered application captures, run
`cargo run --locked --features walkthrough-screenshots --bin walkthrough-screenshots -- <output-directory> --app-only`.
Use `--upload-button-hover` instead of `--app-only` to capture the upload control
at rest and with each half hovered independently.
Use `--control-hover` for checked and unchecked checkbox states, a labeled settings
checkbox, and an outlined button with the app's shared hover treatment.
Use these alongside the matching tasks in the walkthrough. Game captures show an
early coin jump, a mid-level flying enemy encounter, and the results screen in `rooftops-1.png` through
`rooftops-3.png`; the scorecard is `rooftops-score.png`.

For a focused Rooftops check, run
`cargo run --features walkthrough-screenshots --bin walkthrough-screenshots -- <output-directory> --rooftops-only`.
Use `--rooftops-arrival` instead to capture three fixed opening frames: sputtering
flight, descent after the engines stop, and the landed cat beside its empty pack.
This also captures `rooftops-phase-3.png` during play to check the gibbous moon.
It captures `rooftops-behind.png` and `rooftops-ahead.png` for the ghost's
red/right and green/left distance indicators.
The examples use in-memory personal bests and ghost poses; they never read or
write the player's record.

Use `--rooftops-continuity` to capture both checkpoint handoffs: sleeping at the
doorway, the start and midpoint of the slide, the light turning on, and the next
level's standing cat. It also captures the grand final home before arrival.

Use `--rooftops-preferences` with the same screenshot command to capture the
preferences section with a sample saved scorecard. Use `--rooftops-menu` to
capture the harbor main menu. Use `--rooftops-achievements` to capture the
medal grid and the saved Scorecard button at rest and on hover. Use
`--rooftops-bridge` to capture both lanes through the towers, both extremes of
the pointer-controlled camera, and both ends of the tug's route.
Use `--rooftops-flight` to capture the Play fly-through and the start of the
jetpack descent at 60 frames per second.
Use `--check-rooftops-menu-resize` to capture the centered, wide, tall, and
uniformly scaled menu. It compares the landmark regions at matching zoom
across window shapes and fails if their appearance changes.

Use `--rooftops-options` to capture the in-game options card. Use
`--rooftops-audio` with an ignored output directory such as
`target/rooftops-audio-preview` to synthesize stereo WAV previews of the three
neighborhoods, scorecard, and harbor theme. The same command writes standalone
death, coin and shutter WAVs. Use
`--rooftops-effects` to regenerate only those effect previews. These
inspection files are never bundled with the app. `--check-rooftops-audio`
opens the real macOS output graph briefly with silence and an inaudible
1% preview signal, checks that its render
callback receives valid stereo buffers, suspends and resumes playback, and
releases the device. It also exercises the background owner through startup,
suspension, release-beep completion, resume and drop. Normal tests and screenshot captures do not open
audio devices.

Use `--rooftops-form-edges` to render focused sliders at both endpoints and a
half-transparent player against a flat background. It fails on an outer form
border or darker overlap inside the flashing cat's body.

Use a release build with `--audit-rooftops` to measure 300 warmed native frame
constructions for each neighborhood, results, both level slides, the harbor
fly-through, the jetpack arrival, and Options at 960 × 600 and 1440 × 800,
plus three minutes of 512-frame audio blocks per score. It writes
`rooftops-frames.json` and `rooftops-audio.json` in the output directory.
Use `--audit-rooftops-gpu` to include Metal rendering and synchronized pixel
readback, measuring 60 warmed frames per scene into `rooftops-metal-frames.json`.
Use `--audit-rooftops-resize` to time and capture tall and large gameplay
viewports, respawns, the moving harbor camera at wide and tall sizes, and a
fixed-aspect comparison.
It writes `rooftops-resize-frames.json`.
Neither measurement counts dropped presentations on a physical display.

Check pixelation edges with the same native renderer:

```sh
cargo run --features walkthrough-screenshots --bin walkthrough-screenshots -- /tmp/gatto-pixelation-edges --check-pixelation-edges
```

This compares flat images before and after painting across tile boundaries at
fractional zoom levels, fails if filtering introduces visible color changes, and
writes the rendered PNGs to the supplied directory.

Check annotation opacity and color emoji against saved PNG output with the same
native renderer:

```sh
cargo run --features walkthrough-screenshots --bin walkthrough-screenshots -- /tmp/gatto-annotation-rendering --check-annotation-rendering
```

This checks translucent shapes, outlined and rotated text, and emoji in text,
shape, and arrow labels. It compares interior preview pixels against PNG export
and writes both images for inspection. Editor pointer tests enable reduced
motion so dialog interactions use stable bounds during parallel test runs.

Image-editor captures also enable reduced motion so dialogs render at rest.
Use `--editor-exit-only` with the screenshot command for a focused save-before-closing
capture; it fails if the dialog's Save button is not visible in the rendered pixels.

For behavior changes, manually exercise the affected workflow with non-sensitive
images and an accessible test repository. Relevant paths include first-run setup,
paste/drop/file selection, a partially failed batch and retry, Markdown copying,
tray and global shortcut actions, and closing/reopening utility windows. Check
bundled builds for window lifecycle or custom URL changes; `cargo run` does not
register the packaged URL scheme. Reset and login-item checks modify your local
preferences, so use a disposable macOS user if those settings need to be preserved.

### Comparison diagnostics

The walkthrough includes the combined comparison editor in `comparison-editor.png`.
Additional opt-in diagnostics cover the picker, staged result, combined PNG,
caption editing, wrapping, and unequal image sizes. Generate these captures in a
temporary directory:

```sh
cargo run --features walkthrough-screenshots --bin walkthrough-screenshots -- /tmp/gatto-comparison --comparison-only
```

The command uses in-memory fixtures and does not upload or change preferences.
It reports second-attachment-to-staging time, final dimensions, and PNG bytes.
See [historical profiling notes](docs/research/side-by-side-composition-profile.md).

### App performance

Run the opt-in macOS benchmarks in an optimized build:

```sh
GATTO_PERF_OUTPUT=target/performance.json cargo test --release --locked --bin Gatto performance::measure_workflows -- --ignored --exact --nocapture
```

These exercise production image import, editor decoding and session reopening,
annotation preview/export, pixelation, and comparison creation with generated 4K
images. The clipboard case stages a generated 1600 × 1400 PNG from an in-memory
clipboard item and verifies that the staged bytes match the input. Each
scenario runs in its own process. Reports contain median operation
time, total process CPU time, peak resident memory, and export pixel fingerprints.
They do not upload, use the clipboard, open windows, or change preferences.

Save a report before a change, then set `GATTO_PERF_BASELINE` to that report's path
on subsequent runs. For scenarios in the baseline, the comparison fails on
changed export pixels or a regression over 25% in time, CPU, or memory
(operation timings below 1 ms have a 1 ms floor).
Use the same machine, toolchain, fixtures, and otherwise idle conditions. Process
CPU/memory include fixture preparation and verification; these are not measurements
of GPU memory, idle app usage, network speed, or complete button-to-frame latency.
See the [measurement record](docs/research/app-performance-2026-10-23.md).

### Automation status

The CI and dependency-security workflow definitions currently live in
`.github/workflows.disabled/`. They are inactive, including manual security runs;
contributors must perform the checks above locally. Dependabot's weekly update
configuration remains in `.github/dependabot.yml`. Restoring workflow files to
`.github/workflows/` is a separate repository change.

## Windows preview build

On Windows 11 x64, install Rust with the MSVC toolchain and the Visual Studio
C++ build tools with a Windows SDK that includes `fxc.exe`. From a Developer
PowerShell in the checkout, run:

```powershell
cargo build --locked --release --target x86_64-pc-windows-msvc --bin Gatto
$env:CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS = "true"
cargo test --locked --release --target x86_64-pc-windows-msvc --bin Gatto
Remove-Item Env:CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS
```

Launch `target/x86_64-pc-windows-msvc/release/Gatto.exe`. See [Windows preview releases](docs/RELEASING.md#windows-preview-releases)
for the manual GitHub Actions workflow. On a clean Windows machine,
install the [x64 Visual C++ Redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)
if Windows reports that `VCRUNTIME140.dll` is missing. Install the Windows GitHub
CLI and run `gh auth login` before testing uploads. Gatto stores the Windows
preview’s projects and settings in `%LOCALAPPDATA%\Gatto`.

See [Windows setup](docs/SETUP.md#windows-11-x64-preview) for installing and using
the preview, and [Windows preview releases](docs/RELEASING.md#windows-preview-releases)
for packaging a local build.

## Dependencies

The app uses Rust, GPUI, and GPUI Kit. GPUI Kit is pinned to `1.2.0`, which pins
and re-exports its compatible GPUI `0.3.0` snapshot. Import GPUI through that
facade and upgrade the pair together. Window creation returns a task. Await it
before using the window handle or root view. Check `Cargo.toml` for the minimum
Rust version and `rust-toolchain.toml` for the selected toolchain.

Gatto uses the default GPUI backend and component/assets features.
GPUI Fast 0.1.25 and its additional GPU/platform packages are optional
lockfile entries, not enabled app dependencies. No new runtime, WebView, or
syntax-highlighting feature is enabled. All added packages use crates.io and
pass the existing advisory, license, and source policy. Keep the README size
figures tied to the published release until a new release is measured.
Image-editor scrolling uses GPUI's `ScrollEvent` and `on_scroll` APIs;
the former `ScrollWheelEvent` and `on_scroll_wheel` names are deprecated aliases.
GPUI paths are opaque. Cache editable vector outlines and build transformed
native paths through `vector_path.rs`; do not access GPUI's former mesh fields.
Development and test builds optimize the GPUI backend's CPU path tiler at level 2
while retaining debug assertions and unoptimized app code. The editor's existing
responsiveness limits still apply.

`tests/fixtures/sample.mp4` is a locally generated, two-second H.264 fixture
with ten 64 × 64 solid-color frames and no audio or external artwork.
`sample-audio.mp4` adds a locally generated 440 Hz test tone through a native
AVFoundation export. Tests check actual native H.264/AAC output, dimensions,
duration, cancellation, and oversized-import choices without contacting GitHub
or opening a player.

Media uploads use a bounded Foundation URLSession stream inside background
workers; `tempfile` provides automatically removed, privately permissioned video
snapshots. Uploads, status menus and the Finder service use the existing typed
Rust framework bindings. Apple's installed clang/libtool compile only the small
Carbon/media-key shortcut adapter during Cargo builds. No additional compiler or
binding package is downloaded. `test-platform.sh` checks real Rust-defined AppKit
menu/service behavior, cold/warm Finder delivery and native cleanup failures;
it runs the shortcut controller on macOS's main thread. Ordinary Rust/GPUI test
workers cannot substitute for that AppKit thread. The [migration record](docs/research/safe-rust-migration-2026-10-23.md)
documents the unsafe contracts and sanitizer commands. Bun's built-in `check` handles
both TypeScript projects; package executables may not auto-install missing tools.
Native updater checks include channel isolation, cached/in-flight offers and
Stable/Beta feed signing. The disposable installation test exercises a beta
install, Stable rejecting a beta feed, waiting on an older Stable, and promotion
to Stable. Release versions use `x.y.z-beta.N` for Cargo/display/tags and `x.y.zbN`
for macOS's build version; `prepare-release.ts --check` verifies the mapping.
Compression uses narrowly enabled `objc2` AVFoundation, AVFAudio, CoreMedia,
CoreVideo, and VideoToolbox bindings. They link macOS's existing decoders and
hardware encoder for **Fast — H.264**. **Quality — H.264**, the default, and
**Smaller files — AV1** use a bundled FFmpeg executable with a small integrated metadata reader, built
with static x264, SVT-AV1 and libaom libraries. No capture framework is added.
Run `bun scripts/prepare-video-encoders.ts` before media tests or source runs;
`scripts/build-app.sh` does this automatically. The first four additions are framework glue; the
VideoToolbox binding supplies the hardware-requirement key.

The helper recipe disables network protocols, autodetected dependencies and
unused codecs. It checks source SHA-256, architecture, and system-only dynamic
dependencies. Source pins live in `scripts/video-encoder-sources.json`; build
logs and reusable tools stay under `.tools`. Releases include GPL helper notices
and a corresponding-source archive. See [Releasing](docs/RELEASING.md#video-encoder-helpers).

Keep new dependencies to a minimum. In a dependency change, explain:

- Why the dependency is needed.
- Why an existing dependency or the standard library is insufficient.
- Any security, licensing, binary-size, or platform implications.

The Windows adapters in [Cargo.toml](Cargo.toml) have target-specific dependencies.
Reqwest, Tokio, and Futures stream uploads with cancellation and timeouts. Reqwest
uses Windows Schannel for TLS. The standard library lacks an HTTP client, and the
existing macOS transport uses Foundation. Cosmic Text shapes and rasterizes
annotation and scorecard text because Core Text runs on Mac. The existing Windows
bindings supply local time conversion, including daylight saving rules, in place
of Foundation; no separate date/time dependency is needed. They also provide Win32
and Media Foundation APIs, and embed-resource calls the Windows resource compiler to
embed the app icon. The Windows build uses the system TLS and media libraries.

Project persistence uses `uuid` for UUID generation and validation, and `sha2`
0.11 for SHA-256 content fingerprints; Rust's standard library provides neither.
Both packages already belong to the active GPUI dependency graph. Local timestamp
display uses the existing Foundation bindings.

When updating GPUI Kit, confirm its published package metadata pins a compatible
GPUI release. Update the compatibility note above in the same pull request.
Gatto's annotation renderer uses tiny-skia 0.12, Core Graphics 0.25, and Core Text 22. Update the latter two together: Core Text exposes Core Graphics types at
its API boundary. These remain in-process drawing and native framework bindings;
no extra encoder or runtime is bundled. GPUI and its SVG renderer still require
older versions transitively, so duplicate-version warnings are expected. Check
preview/export agreement and pixelation edges with the renderer commands above
when updating these dependencies. Measure release sizes after publication using
the procedure in [Releasing](docs/RELEASING.md#readme-size-figures).

Commit the resulting `Cargo.lock` change, review every newly introduced package and
source, and do not bypass an advisory without a documented, time-bounded rationale.

## Pull requests

A good pull request includes:

- A concise description of the problem and the chosen solution.
- Links to related issues.
- Screenshots or a short recording for visible UI changes.
- A description of manual verification and automated checks performed.
- Any remaining risks or follow-up work.

Maintainers may ask for a change to be split when unrelated concerns are combined.
Small, descriptive commits are appreciated, but a perfectly polished commit
history is not required.
