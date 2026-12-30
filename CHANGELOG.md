# Changelog

Each version of CutCraft-Web and what changed in it. Versions are `major.minor.patch`: patch for
fixes and small changes, minor for new features, major for big changes. Raise it with
`scripts/bump-version.sh patch|minor|major`.

## 0.32.0 — 2026-12-30

- On a phone, tap anywhere on a material or mat to open it. Duplicate, Delete… and Default for new designs are at the end of its settings, so the list has only the search box and New….
- On a phone, Recent designs, Preferences, History, the cut history, the print-and-cut template, the manual and the other Help screens fill the screen too. Questions and one-field boxes, such as New folder, still float.
- On a phone, removing a shared font, or keeping it, leads back to Fonts.

## 0.31.2 — 2026-12-30

- On a phone, Materials, Mats, Fonts and the material and mat editors fill the screen between Menu and the view tabs instead of floating as a box. Saving, cancelling or deleting leads back to the list.
- A browser without WebGL gets a message saying so, instead of "CutCraft could not start: undefined".

## 0.31.1 — 2026-12-30

- On an iPhone, tapping a text field opens the keyboard more reliably: the page keeps the field's focus while the app catches up with the tap, and scrolling no longer brings back a keyboard you put away.
- On a phone, the number boxes beside the Blade, Force, Speed and Cut order sliders open the keyboard. Before, only their sliders worked.
- With the keyboard open on a phone, the screen is laid out in the space above it, so the field you are typing in and Save and Cancel stay in view.
- Text fields in Materials, Mats, Fonts and other dialogs are taller and full width on a phone.
- New… in Materials and Mats opens "New material" or "New mat" instead of "Edit material" or "Edit mat".

## 0.31.0 — 2026-12-30

- On a phone, Menu fills the screen with cards that open and close: Open a design, This design, Download to this device, Cutters and supplies, View and units, Help, and Settings. One card is open at a time: opening another closes it. Stop stays at the top right while a cut runs.
- The phone's menu no longer repeats Undo, Redo, Cut, Test Cut, Stop or the views, which are on the top bar and the tabs. Its view items changed the view on other screens but not on the phone.
- On a phone, double-tap Artwork, Cut lines or Overlay to fit the artwork to the view, at any zoom. The two taps may land a little apart. Pinch zooms, so Zoom in, Zoom out and Fit in window are not in the phone's menu.
- Library, Cutters and Settings no longer have a strip of buttons across the top. Cutters… and Settings… are in the Edit menu. On a computer the toolbar's views lead back to the workspace, also while a cut runs; on a phone, the tabs do.
- On a phone, the tabs along the bottom (Artwork, Cut lines, Overlay, Preview and Controls) are always there, also with the menu open and on the Library, Cutters, Settings and cut screens. Tap one to go to that view. While a cut runs they lead back to the cut screen.
- The cut screen no longer draws a cut left on the cutter from another design as if it were the open one. It shows the open design as not prepared and names the other cut. Start was already blocked in that state.
- Cut and Test Cut choose the cutter this browser used last. A window that had not shown a cutter yet, usually a phone, took the first in the list and remembered that instead.
- Download offers the project and the original design. Cut Preview SVG and PNG, the cutter file and the cut plan are no longer in the menus; AI tools can still export them.
- New folder and Rename ask for the name in a dialog. On a phone the buttons beside the old field were off the right edge. A refused name stays in the dialog to be changed. On a phone, dialogs that ask for a name or a size open near the top, clear of the keyboard.
- Settings: Reset password and Make a key are under their fields, so a phone shows them.
- The Library no longer keeps showing a folder under its old name, or after it was deleted or moved.
- Library, Cutters and Settings fit a phone's width instead of running off the right edge.

## 0.30.2 — 2026-12-06

- Print and cut works on the original Cameo: the mark search now starts 5 mm before the black square. Starting at the page corner made the Cameo give up at once ("didn't find the registration marks"). A pen test on a printed sheet lines up with the print.
- The loading step, the marks-not-found message and the manual say to print at Actual size (100 %). A sheet shrunk to fit the page still has its marks found, but the cuts land off the artwork.

## 0.30.1 — 2026-12-06

- Print and cut unticks Mirrored when it is turned on (including when a design with marks is opened) and when a material is picked while it is on. A printed sheet is always cut face up.
- Print and cut's issues now name exactly what to change: the size, the rotation or Mirrored, each on its own.

## 0.30.0 — 2026-12-06

- Print and cut: cut out a printed sheet using its registration marks. **Print and cut** under Cutting aids turns on by itself when the opened design has the template's marks. With it on, the cutter finds the marks first ("Finding the registration marks…") and cuts where the cut lines are on the page. The marks themselves are never cut, and no weeding box, weed lines or layering marks are added. If the cutter can't find the marks, nothing is cut and the message says what to check.
- Issues say when Print and cut is on but the design has no marks, when the design was resized, rotated or mirrored, and when cut lines are outside the marks.
- The Cut screen says where to put the printed sheet. The Practice Cameo simulates the search. `sheet.set` takes `print_and_cut`, and the sheet reports the marks it found as `registration`.

## 0.29.2 — 2026-12-06

- Info shows only notes about what is being cut. Notes such as "Joined overlapping shapes" for unticked layers or colours are hidden, Info says how many, and they come back when those parts are ticked. `prepare.report` counts them in `notes_set_aside`.

## 0.29.1 — 2026-12-06

- Questions and problems about parts you aren't cutting no longer block the cut. When only a sticker sheet's cut-line layer is ticked, the artwork's questions are set aside, Info says how many, and they come back if the artwork is ticked again. `prepare.report` lists them under `set_aside`.
- Fixed: a print-and-cut template opened in CutCraft asked for a style review. Its hidden guide now uses `display="none"`. The template's note says to draw cut lines as hairlines (0.1 mm or thinner); thicker lines are cut out as thin shapes.

## 0.29.0 — 2026-12-06

- Start of print and cut, for cutting out printed stickers and printable vinyl. **File > Print-and-cut template…** downloads a blank page, in a standard or custom sheet size, with the registration marks a Silhouette Cameo reads: a filled square at the top-left and corner marks at the top-right and bottom-left. It has Artwork and Cut lines layers, plus a hidden guide showing where artwork must not go. AI tools get the same page with `registration_template`. Reading the marks and cutting the printed sheet come next.

## 0.28.5 — 2026-12-03

- The File menu says where each item works. **Library**: Library…, Save to Library, Save to Library As…, Recent designs…. **This device**: Open file…, Replace artwork from file… (was Update from Design…) and a Download submenu holding the project, the original design and what Export used to offer. The toolbar's Open and Save buttons use the same names, and a save reports where it went, for example “Saved “Card” to Library › Cards.”

## 0.28.4 — 2026-12-03

- Cut Preview's rotate handle shows the turn while you drag it: the design, its box and the handle turn with the pointer, with the angle beside the handle. It turns in whole degrees, or 15° steps with Shift, about the design's centre.
- Rotation (type an exact angle) and Turn 90° moved to Artwork size, beside Width and Height. Both now turn the design about its centre, as the handle does, rather than about its top-left corner.

## 0.28.3 — 2026-12-03

- On a phone, Cut and Test Cut are one screen again: the mat, its key and the cut's progress on top, with the cut steps under them (beside them on a sideways phone). The separate Mat and Cut tabs are gone.
- Fixed: on a phone, Cut Preview's mat hung off the right edge. The key above it didn't wrap, which widened the view.

## 0.28.2 — 2026-12-02

- Fixed: restoring a backup failed with "revision 1 isn't complete" when it held a project saved in the app, because each saved revision also keeps a small receipt file.
- Removed the way the old CutCraft desktop app sent a prepared job to cameo-pi: the `job_send` AI tool and `POST /api/v1/jobs`. Projects reach the library through Save and Save As.

## 0.28.1 — 2026-12-02

- CutCraft-Web's messages, MCP server name and certificate no longer say cameo-pi. The server answers to `cutcraft.local` (plus this machine's `<hostname>.local` and `localhost`, as before), and its default data folder is `/var/lib/cutcraft-web` when installed as a service, otherwise `./cutcraft-web-data`.
- The Cargo package is `cutcraft-web`, like the program, and the imported core crate is `cutcraft-web-core` in `crates/core`.
- Restore and Back up refuse a cameo-pi (version one) backup folder instead of converting it.

## 0.28.0 — 2026-12-02

- Removed what only connected the old CutCraft desktop app to cameo-pi, which was never released:
  - pairing a program by code (`/api/v1/pair…`). AI tools use a key made in Settings → AI tools, as before;
  - the AI commands for finding, pairing and browsing a Pi (`station_*`), sending a sheet to one (`cut_send`), connecting to a cutter on one (`device: remote`) and confirming its mat (`cut_confirm_fresh`);
  - cameo-pi's Adjust (`jobs/:id/adjust`, the `job_adjust` and `job_adjust_preview` AI tools) and the material and mat lists CutCraft sent it (`/api/v1/catalog`, the `catalog` AI tool). A project's details no longer carry Adjust's settings or material-drift note.

## 0.27.1 — 2026-12-02

- A phone held sideways gets about twice the room for Cut Preview: the design's name and state move into the top bar, the tabs are shorter, and Cut Preview keeps only its Move row (the material is under Controls). The status line on a phone appears only when there is something to say.
- On a 360-point phone the top bar's buttons no longer overlap.
- The Cut Preview key draws its samples (cut line, cutting-area dashes, arrow, start-corner dot) instead of characters the app's fonts lacked, which showed as empty boxes.
- On a phone, an approximate mat says so in the Move row instead of over the mat's ruler.

## 0.27.0 — 2026-12-02

- New Library, Cutters and Settings screens inside the app, the same on a computer and a phone. They replace the separate `/station` pages, which are gone.
  - **Library** (File > Library…): folders (new, rename, move, delete when empty), search across every project, sorting, thumbnails, and each project's details: open it in the workspace, rename it, edit its notes, move it, download its files, see its cut history, or delete it. Recently deleted restores projects for 30 days.
  - **Cutters** (Cut > Cutters and queue…): each cutter's state, the cut in progress with Pause and Stop, who is next, the queue with Remove, Done with this cutter, Skip, and the practice mat. Cuts start only from the Cut and Test Cut screens.
  - **Settings** (top right): adding the first user, your account and password, users for admins, AI tool keys, the library backup (destination, key, identity, schedule, encryption, Back up now and Restore) and the version.
- `/` now redirects to `/desktop`.

## 0.26.1 — 2026-12-02

- The window's size chooses the layout: the phone arrangement below 600 CSS pixels wide or 480 tall, the desktop otherwise, including every full-screen iPad. It switches live on rotation or resize, with a 20-pixel margin against flicker. Every window opens the workspace, the old stored layout preference is cleared, and the View menu's Phone layout item is gone.

## 0.26.0 — 2026-12-02

- Start of M5: windows narrower than 600 points show a phone arrangement of the same desktop. One full-screen view at a time (Artwork, Cut lines, Overlay, Preview, Controls) is chosen with thumb-sized tabs, the desktop menus sit behind Menu, and the cut screens show the Mat or the cut controls with a large Stop while cutting. The phone's view choice stays in that browser. Tapping a text or number field opens the iOS keyboard.

## 0.25.16 — 2026-12-02

- Keyboard focus follows fields through the mat and material editors. Duplicate presets receive available names. Cut screens show the cutter name, a separate orientation legend and clearer stop and cancellation messages. Installing a missing font rechecks the requesting design automatically. Artwork requests wait for pending edits.

## 0.25.15 — 2026-12-02

- Cancel the planning step before a cut copy is published. The cut preview draws the planner’s actual cutting area. The material and mat editors keep Save and Cancel visible while their fields scroll.

## 0.25.14 — 2026-12-02

- Preview the first PDF page while the page choice is pending. Match the comparison views’ fit scale, name row colours and highlight the toolbar Stop control.

## 0.25.13 — 2026-12-01

- Keep the stopped execution’s frozen plan available for inspection, and label material and mat in Cut Preview. Draw comparison cut lines on white and expand the mat library cards.

## 0.25.12 — 2026-12-01

- Leaving a cut review uses one shared design action from the browser and MCP. A different queue entry no longer invalidates Exit, and the service checks ownership and motion before changing screens.

## 0.25.11 — 2026-12-01

- Download original artwork under its source filename from the desktop or MCP. Preserve that name in saved projects and recovered drafts.

## 0.25.10 — 2026-12-01

- Show an accepted Pause through the next safe checkpoint, keep Stop visible while motion settles, and acknowledge preparation, mat and Start requests in the cut panel.

## 0.25.9 — 2026-12-01

- Edit mat dimensions and sticky-grid margins by their measured edge, select rulers by side, and choose a labelled loading size. Material editing now has blade, force and speed sliders, explicit pass choices and loading-note guidance.

- Skip periodic refresh ticks during an active refresh so slow connections can finish pending edits.

## 0.25.8 — 2026-12-01

- Skip canvas updates for unchanged poll results and combine repaint requests within a frame. Request artwork immediately after layout changes while allowing pan and zoom gestures to settle.

## 0.25.7 — 2026-12-01

- Let viewers of the same project render different artwork regions without cancelling each other. Bound stalled preview responses and back off failed picture requests.
- Preserve tall artwork proportions and keep the canvas viewport request when a newly opened source finishes loading.
- Update the SSH curve library to 5.1.0 for RUSTSEC-2026-0620. Document the unaffected X25519-only 4.1.3 dependency and ban other affected versions.

## 0.25.6 — 2026-12-01

- Keep raw driver/storage error details out of browser and MCP cut history. Show stable outcome guidance while retaining the original diagnostic record privately on the server.

## 0.25.5 — 2026-11-27

- Draw cut lines in the same magenta in Side by side, Overlay and Cut Preview, keeping orange highlights and thin grey excluded-row inspection. Remove the white-line halo that could look like two contours.

## 0.25.4 — 2026-11-27

- Transfer canvas state only when it changes and transfer artwork bytes separately, avoiding full JSON serialization/parsing on every drag frame.
- Wake the canvas for state changes, interaction, animation and pending artwork requests instead of repainting every 50 ms.

## 0.25.3 — 2026-11-27

- Queue a follow-up refresh when an edit finishes during an older read, reject snapshots older than accepted changes, and keep controls busy until the refreshed presentation arrives.
- Publish live design updates only when the snapshot or progress actually changes, eliminating the idle refresh feedback loop.


## 0.25.2 — 2026-11-27

- Keep installed fonts downloadable and removable when font processing fails. Font catalog loading no longer blocks those recovery actions.
- Preserve font files and report a missing archive index instead of deleting them. Shorten Fonts dialog buttons and name font downloads by family and style.


## 0.25.1 — 2026-11-26

- Inspect row outlines by selecting a row label with touch or keyboard, without changing whether it will be cut. Excluded rows say Not cut. Closing the group clears temporary inspection.

## 0.25.0 — 2026-11-26

- Add the shared Fonts library: upload, exact download, explicit replacement and removal, with available-font search and fonts used by the open design. Font programs are checked in a bounded preparation worker. Library backup and restore include installed fonts; saved projects retain their letter shapes.
- Add the same font actions to MCP and an Upload a font entry beside missing-font choices.

## 0.24.4 — 2026-11-26

- Restore contrasting magenta cut lines in Overlay, with orange highlights and grey excluded-row peeks, matching CutCraft 1.0.5. Keep source colors in the separate cut-lines pane.
- Update `url` to 2.5.9 for RUSTSEC-2026-0592, found by the refreshed dependency audit, and replace the withdrawn `wasmi` 2.0.1 packages with 2.0.3.

## 0.24.3 — 2026-11-25

- Add Help → Problem report and the shared MCP cut_report tool. Downloads include version, engine revision, platform, cutter state and private plan/outcome references; exclude raw errors, artwork, commands, coordinates and secrets.

## 0.24.2 — 2026-11-19

- Add Cancel preparation beside the desktop progress indicator. It stays available during a pending import or preparation, targets that exact request, and reports cancellation uncertainty without affecting cutter motion.

## 0.24.1 — 2026-11-19

- Exit cancels a pending cut review and requires preparation before Start can work again. Preserve the same user’s safe loaded-mat context and occupied test areas; expose the same action through MCP.

## 0.24.0 — 2026-11-19

- Show durable cut outcomes and a private, downloadable history of the latest 50 executions per cutter. Reports use stable account ownership and survive reload/restart; idle never implies successful completion. Add the shared MCP cut_history tool.

## 0.23.2 — 2026-11-19

- Bundle content-addressed JavaScript, CSS and WebAssembly with deterministic gzip compression, immutable caching and conditional requests. Release builds reject incomplete asset packages.

## 0.23.1 — 2026-11-19

- Keep large project and vector downloads within the worker transport bounds by sending text directly and binary data as base64. Refuse oversized read-only exports without dropping the design session.

## 0.23.0 — 2026-11-19

- Add Advanced preparation switches for text and stroke conversion, overlap joining, and script welding. Choices use the shared recipe, Undo/Redo and saved projects; disabled required conversions raise blocking issues.

## 0.22.0 — 2026-11-18

- Add File > Download original design, backed by the shared design.original command and design_original MCP tool. Downloads preserve the opened source bytes even before preparation is complete or after the source file changes, without changing the project.

## 0.21.4 — 2026-11-18

- Keep project geometry and live updates working while an unresolved Start receipt is checked. Run one background lookup at a time and bound receipt reads to ten seconds; lookup failures retain uncertainty and never resend Start.

## 0.21.3 — 2026-11-18

- Tag and list default presets first, add the editor default checkbox, show empty/error states, and use selected units for mat dimensions. Deleting a default clears its saved identity without altering an open design.
- Add menu shortcut hints and restore default panel folds on Reset. Hide the optional test spot initially while always showing occupied areas on cut screens.
- Prevent the transparent browser keyboard input from intercepting canvas clicks after editing a field.

## 0.21.2 — 2026-11-18

- Replace direct use of the unmaintained chrono crate with Jiff for backup scheduling. Keep the selected local clock time across daylight-saving changes and test skipped/repeated times. Update yanked wasmi 2.0.0 packages to 2.0.1 without changing the pinned VectorCraft revision.

## 0.21.1 — 2026-11-13

- Save interface appearance and panel fold state per person on the server, across browsers and worker restarts. Use shared validated settings commands instead of browser-only state. Require protocol 9 for the appearance action. Complete the supported-format list in the bundled manual.

## 0.21.0 — 2026-11-13

- Show me now locates source objects withheld from cutting and outlines their bounds in both comparison panes. Include the user manual in Help and About for offline reading, with the same text available through the shared help command.

## 0.20.1 — 2026-11-12

- Resolve an unknown Start without retrying after a changed cutter fence and a missing receipt. Preserve newer requests during reconciliation, distinguish sign-in failures from outages, and keep project controls working when browser recovery storage is unreadable. Retry explicitly names the original prepared revision.

## 0.20.0 — 2026-11-12

- Update russh to 0.65 to address RUSTSEC-2026-0495; CutCraft uses its SSH client, not the affected agent server.

- Resize designs from all four corners with linked proportions and one Undo, keeping the opposite corner fixed. Double-click a canvas dimension to type a length. Keep the dropped geometry visible while the updated plan arrives. Require browser protocol 8 for anchored sizing.

## 0.19.0 — 2026-11-11

- Draw estimated cutting progress from the sender’s exact byte ranges and quantized paths, with completed/remaining colours, queued motion and an approximate blade marker. Label estimates explicitly, distinguish startup and pausing, and play cut order by distance including repeat passes.

## 0.18.6 — 2026-11-11

- Remember an unresolved Start across browser reloads and keep new Start disabled. Offer read-only status checking and a deliberate retry of the original request after looking up its result; failed lookups never resend motion.

## 0.18.5 — 2026-11-11

- Keep each dialog’s layout independent so Save As remains usable after a save conflict. Apply dark appearance consistently to panels, menus and dialogs.

## 0.18.4 — 2026-11-11

- Restore all eight media resize handles. Keep the opposite edge fixed when resizing, preserve media size when moving, and snap positions to the mat’s printed grid. Show selected dimensions in the chosen units.

## 0.18.3 — 2026-11-11

- Allow native development checks on a fresh checkout without generated browser files. Report the missing desktop bundle explicitly; require current-version desktop assets for release builds.

## 0.18.2 — 2026-11-11

- Update the MCP SDK to 3.9.0 to address unbounded transport memory use.

- Show the mat and material before preparing a cut, clearly marked as not prepared. Draw active test previews at the recorded execution area and reuse their geometry during progress updates.

## 0.18.1 — 2026-11-11

- Mark the cutter’s start corner and loading direction on mat previews. Show a live diagram of the outer mat, sticky grid, rulers and start corner while editing a mat. Give material and mat editors more vertical room.

## 0.18.0 — 2026-11-06

- Re-render the visible artwork region after zooming or panning, at the display pixel density. Keep the previous image while the view settles, coalesce render requests and reject obsolete replies.

## 0.17.2 — 2026-11-06

- Keep the desktop toolbar on one line at narrow widths and large text sizes, with overflow controls in More and a compact view selector. Scale headings, small text and dialog text along with menu text.

## 0.17.1 — 2026-11-05

- Keep same-source artwork visible while a replacement render loads, retaining its correct region. Clear private images and lists across source, session and account changes.
- Format size choices in the selected units, improve selected-toggle contrast, and use singular piece/line counts where appropriate.


## 0.17.0 — 2026-11-05

- Restore the reference physical mat drawing, with rulers on each edge, inch/centimetre markings, custom printed grid origins and approximate-measurement guidance. Both design and frozen cut previews use the saved mat profile.


## 0.16.0 — 2026-11-05

- Recover the owned active-cut preview after a browser reload without starting motion. Use the execution's immutable job, cut kind and material bounds, and refuse previews made across a cutter-state change.
- Show numbered occupied test areas on the matching mat. Hiding the overlay preserves reservations.


## 0.15.2 — 2026-11-05

- Require fresh loading after stopping a test cut, including when completion races Stop. Preserve occupied areas and refuse another Start until a new load is observed.


## 0.15.1 — 2026-11-05

- Keep Stop available through dialogs and text editing; add desktop Save As, Redo and view shortcuts without intercepting text-field Undo.
- Wait for confirmed unloading before allowing another simulated mat load.
- Keep cutter selection consistent and fixed during motion. Release completed prepared previews so another cut can be prepared, preserving queued copies and newer preview responses.


## 0.15.0 — 2026-11-04

- Prepare updated cut settings on the same loaded mat while retaining earlier test areas and the current queue turn. Changes to the physical material/mat require fresh loading. Stale or busy replacements change nothing.
- Disable Start for an outdated prepared copy until the current settings have been reviewed. Match source identity as well as revision; protocol 7 requires older browser clients to reload.
- Expose the same validated operation to AI tools as cut_replace.

## 0.14.4 — 2026-11-04

- Bind loaded-mat reuse and fresh-mat confirmations to the same account, across its browsers. A different or recreated account must load fresh material. Recheck account authority before releasing a recorded Start to the cutter.

## 0.14.3 — 2026-11-04

- Keep comparison-view backgrounds inside their own panes when panning. Scroll to pan, Shift-scroll horizontally, and use modifier-scroll or pinch to zoom around the pointer.

## 0.14.2 — 2026-10-29

- Recover an owned prepared cut after reloading the desktop page without queueing another copy or starting motion. Retain the selected cutter and show when a prepared copy is waiting in its queue.

## 0.14.1 — 2026-10-29

- Keep queued private cut previews visible only to their owner. Waiting cuts no longer request another person’s preview, and preview errors leave the rest of the workspace connected.
- Clear previous action results so an earlier Save cannot close a later dialog.

## 0.14.0 — 2026-10-29

- Add the desktop browser workspace: graphical toolbar, comparison and mat views, editable sheet settings, material/mat dialogs, library saving and simulated cut controls. This independent M4 branch remains under development; see docs/m4-progress.md for outstanding parity work.
- Save unfinished projects without certifying them for cutting. Preserve Undo/Redo through worker restarts and keep uploaded project bytes unchanged.
- Prepare a validated test pattern independently of artwork readiness, preserving prior test areas when planning later cuts.
- Bundle the desktop assets with the server and pin the matching build tools in the development shell.

## 0.13.1 — 2026-10-27

- Return a durable refusal when a mat change or disconnect cancels Start before release; retries and lookup preserve it across restart. Failed receipt writes remain retryable storage errors and never report Started.

## 0.13.0 — 2026-10-27

- Drain active cuts on SIGTERM/Ctrl-C, continue serving Stop and this version’s assets, then checkpoint workers/queues and join device/history threads before restart.
- Show update waiting, disable new Cut actions, pin Linux worker launches to the running executable, and provide a protected reference systemd unit.
- Name the server executable `cutcraft-web`; keep the imported package name and existing data paths compatible. Synchronous workers no longer allocate the server runtime’s thread stacks.
- Enforce the 100-page PDF/AI import budget before building page geometry.

## 0.12.0 — 2026-10-27

- Limit preparation to two resident workers, checkpoint and unload idle/LRU sessions, bound queued requests and upload bodies, and discard superseded previews.
- Add targeted preparation cancellation over correlated worker IPC; protect the last draft before cancellable work and isolate worker memory failures.

## 0.11.0 — 2026-10-27

- Persist queue order, current turn and accepted Queue receipts independently of the library and preparation sessions; replay accepted requests before mutable revision checks.
- Restore waiting jobs without mat/test authorization or runnable state. Main-cut turns already consumed by durable execution records cannot return after a stale queue checkpoint.
- Fence late queue snapshots with their own monotonic revision, and checkpoint explicit queue actions, job updates, Start admission and shutdown.
- Lock the authority directory so a second server cannot claim the same state; reject damaged execution outcomes instead of guessing queue recovery.
- Add restart, duplicate-request, late-snapshot and exclusive-authority regressions.

## 0.10.0 — 2026-10-27

- Persist outstanding Stop intent separately from Start record writes, so Stop can be acknowledged while Start persistence is blocked.
- Recover Stop confirmation across server restart and reconnect without restoring a runnable or inheriting a new actor. Wait for settled status or no media before resolving it; source/history deletion cannot erase the intent.
- Keep terminal Stop receipts so delayed requests cannot resurrect a confirmed Stop, and confirm all outstanding intents captured at startup together after the cutter settles.
- Add simulator regressions for restart, source deletion, no resumed motion, original cut-outcome retention, delayed requests and confirmation batches. Target-Pi latency/load acceptance remains open.

## 0.9.0 — 2026-10-27

- Persist an accepted Start before acknowledging it or releasing the job to the device worker. Lookup shares the acceptance transaction; preparation and disk I/O never hold the cutter state lock.
- Preserve Stop during a blocked record write; cancel release after storage failure, disconnection or an observed mat change.
- Recover accepted results in the cutter service even when the driver never took the job. Restart marks unfinished records interrupted and never resumes motion; deleting ordinary library history cannot delete these results.
- Make execution recording idempotent, retain the first terminal outcome, support imported unversioned records as schema 1, and fail closed on damaged or unsupported records.
- Add simulator regressions for the pre-driver restart window, failed storage, blocked persistence with Stop, and cancellation. Outstanding Stop intent, queue recovery and load/latency acceptance remain M3 work.

## 0.8.0 — 2026-10-27

- Add validated immutable cut copies through the shared `cut.copy` registry command; preparation never queues or moves a cutter.
- Keep each copy and its keyed request receipt atomically in private cutter-service storage. Worker/session recovery replays the same result and refuses changed request bodies.
- Queue, loading details, preview and Start resolve the copy ID at revision 1; design edits, later library revisions and closing the design cannot retarget it. Original artwork/project downloads remain private.
- Add MCP `design_status` and `design_cut_copy` using the same action as HTTP; protocol 4 updates the worker contract and older clients must reload.
- Cover original-plan execution with the virtual-clock simulator, store restart, lost checkpoints, HTTP/MCP transport parity, stale requests and path rejection. Broader M3 durability/isolation gates remain open.

## 0.7.0 — 2026-10-26

- Start M3 with a shared update-drain admission guard: new Starts are refused while draining, accepted Start requests still replay, queued turns wait, and Stop remains independent.
- Report update waiting and readiness in the shared HTTP/MCP status. Readiness requires every cutter idle; paused, running and unconfirmed-stop executions block it.
- Add deterministic admission/update race tests and a simulator regression for Start replay, refused new Start, Stop, settling, and a queued turn surviving drain.
- This is updater infrastructure; deployment/restart wiring, immutable cut copies, durable cutter records and worker scheduling remain M3 work.

## 0.6.2 — 2026-10-26

- Finish M2 review fixes: establish the initial design snapshot and subscription under the publication gate, and coalesce slow SSE readers to the newest full snapshot.
- Serialize cross-session list reloads without holding the originating session lock; regression checks cover simultaneous catalog edits.
- Explain automatic draft recovery after worker failure, and report a planning failure as unavailable rather than a missing HTTP resource.

## 0.6.1 — 2026-10-26

- Fix M2 Open/Save retries to use the original complete request, before stale checks or source resolution; scope save keys to their person.
- Serialize session changes through Save, fence its completion, and compare library base revisions under the publication lock.
- Publish private save receipts with library revisions so a crash between publishing and session acknowledgement cannot duplicate a save; lookups recover the original result.
- Complete worker exchanges after HTTP cancellation, retain closed-session key records in draft schema 2 (schema 1 remains readable), and reject unknown draft schemas.
- Checkpoint and detach household work before the first admin adopts it; recheck access on design event streams.
- Protocol 3 requires reloading older clients.

## 0.6.0 — 2026-10-26

The material and mat lists are global (the developer, 2026-10-27; spec 1.1, §6, §8).

- **One list for the household,** in `data/catalog/`, shared by every person's session. Each
  person's other settings stay in their own area.
- **Edits never undo each other:** an edit takes a lock on the shared list and reads it again
  before changing it (`SettingsStore::with_shared_lists`, in the imported controller).
- **Everyone sees the change:** after an edit, every other loaded session reads the lists again,
  and its pages get the new snapshot.
- **Still to do:** the library's Adjust page should use this same list instead of cameo-pi's
  per-sender catalog; and the backup should cover `data/catalog/` (milestone 7).

## 0.5.0 — 2026-10-26

Milestone 2, step 5: opening and saving with other devices and people in mind (spec §7, §11).

- **Opening is a change of its own,** keyed and checked like any other. It opens one of the
  person's uploads by its owned id, or a library project, which is copied into their area first.
  Uploading now only stores the design.
- **Opening over unsaved changes** is refused with `unsaved-changes` until the person chooses to
  open anyway. The replaced project is then kept as a draft (the last ten are kept).
- **Save and Save As** put the project in the library through its own validated upload, as a new
  revision of the project it came from, or as a new project.
  - **Save names its base:** if someone saved that project since, it's refused with
    `saved-elsewhere`, so the person can Reload or Save As. Library revisions are append-only, so
    nothing is ever overwritten.
- **The snapshot says** whether there are unsaved changes, and which library revision the project
  is.
- **Worker messages** now live in `cutcraft_web_protocol::worker`, apart from the browser's
  contract.
- **`scripts/design-check.sh`** checks all of milestone 2 against the real binary, with workers as
  child processes, including a crash coming back from its draft. It replaces the milestone 0
  spike, now retired.

## 0.4.0 — 2026-10-26

Milestone 2, step 4: the authority policy and owned identifiers (spec §6).

- **One policy by the registry's own command classes** replaces milestone 0's fixed list:
  - **Allowed:** reads and edits of the person's own project.
  - **File commands:** refused from a session. Designs and projects go through the server's own
    routes, named by owned ids.
  - **Cutter commands:** refused from a session. Cutting goes through the cutter service
    (milestone 3).
  - **Refused by name,** though their class allows them: commands whose replies can carry server
    paths, the desktop app's own AI and station settings, and the cut screen.
- **A test runs every command the policy allows** against an open design and checks that no
  answer or refusal shows a server path. New registry commands are covered automatically.
- **Each person's uploads have an index:** `GET /api/v1/design/designs` lists their owned ids and
  names, never where they're stored, and `POST /api/v1/design/open` reopens one by id. Someone
  else's id is simply not found.

## 0.3.0 — 2026-10-26

Milestone 2, step 3: drafts and change records that survive a crash (spec §7).

- **Each person's open project is kept as a draft:** 5 seconds after the last change, at least
  every 30 seconds while changes keep coming, when a design is opened, and when the worker stops.
  Both timings are provisional.
- **A worker that stops comes back where it was:** the next request starts a fresh worker, under a
  new incarnation, from the draft.
- **Change records are saved with the draft that contains them,** in one file, so they can never
  disagree. After a recovery, looking up a key answers truthfully:
  - **applied:** the change is in the recovered project;
  - **refused:** with its reason;
  - **not applied:** lost with the changes after the last draft, so the device can send it again.
- **A damaged draft is set aside,** never deleted, and the session starts empty.
- **A worker whose connection closes** (the server stopping or letting go of the session) writes
  its draft before it leaves.

## 0.2.0 — 2026-10-26

Milestone 2, first steps: people and their design sessions (spec §6, §7).

- **Every account has a stable id,** for its whole life. Accounts from before get one the first
  time the file is read, saved once so it never changes.
- **Each request belongs to a person:** the signed-in account, or the household in open mode.
  When the first admin is created, what the household made becomes theirs.
- **Each person has a private area,** `data/people/<id>/` (designs, fonts, drafts), readable by no
  one else.
- **Design sessions on the server:** one per person, each with its own preparation worker
  running CutCraft's controller (`cameo-pi worker`, its memory capped). They sit behind the
  server's own login, CSRF and Host checks.
  - **The routes:** `/api/v1/design/…`: upload, command, lookup by key, snapshot, geometry,
    pictures, and live snapshots (server-sent events).
  - **Checks first:** every request is checked for the protocol version before it reaches a
    worker.
  - **Uploads** are stored in the person's own area under names the server chooses.
  - **A worker that stops** fails one request, and the next starts a fresh one.
- **Tested:** a household design, a refused protocol version, and two people with separate
  sessions and areas, where one can't fetch the other's artwork.

## 0.1.0 — 2026-10-26

Milestone 1: one self-contained workspace (spec §5.2).

- **CutCraft's and cameo-pi's code is here,** at recorded commits (`docs/provenance.md`):
  - **From CutCraft:** planning, the Cameo driver, the Simulated Cameo, opening and Make
    cut-ready, the command registry and the station client.
  - **From cameo-pi:** the library, the cutter workers, the server, backups and MCP.
  - **Their tests come with them:** 376 Rust tests, cameo-pi's backup checks and its browser checks.
- **No dependency on the old repositories:** a fresh public checkout builds with no access to
  either. `cargo deny` now checks dependency sources, licences and advisories in the Nix shell.
- **The end user is "they"** in all imported comments and in the command descriptions AI tools
  read.
- **Dependency updates from the merge:**
  - **tokio 1.54.1,** past an unsoundness advisory in 1.53.
  - **crypto-bigint 0.7.10:** 0.7.8 was yanked.
