# Independent M4 implementation

This branch is the M4 desktop candidate. It starts at M3
`b9ea099` and carries the revised design/parity documents from `ffc8821`.
The reference remains CutCraft 1.0.5 (`39654a9465ecdef7478703ee586276304dbc29c6`).

## Working foundation

The server bundles an egui/WebAssembly desktop at `/desktop`, with the reference vector
icons and panel headers. Both desktop and existing station pages use the service's shared
project and cutter state. Desktop edits carry the session incarnation and revision;
Stop bypasses the browser mutation queue.

The workspace includes the menu/toolbar, three views and ten panel groups, readable
preparation choices, material/mat libraries and editors, source rendering, local vector
drawing, media/design/test positioning, media/design resizing, material adjustment,
Save/Save As, download/export, library folders, and separate cut/test screens.

Saving no longer depends on cut readiness. Embedded project sources are rebound into the
owner's private area without rewriting uploaded bytes. Undo/Redo survive worker recovery.
A test-only frozen copy can be prepared when the artwork has unresolved questions; it
cannot be used for a main cut. Preview and execution share test-placement planning.

## Repeatable checks

From the pinned `nix-shell`:

```sh
scripts/build-desktop.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --locked -p cutcraft-ui --target wasm32-unknown-unknown -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
scripts/desktop-browser-check.sh
```

The browser check uses authored artwork and a fresh practice-only service. It exercises
typed dimensions, material force, first Save opening Save As, clean view navigation, drag
resizing/Undo, explicit test preparation, two test cuts followed by a design cut on the
same loaded mat, and reload without restarting motion. It captures 1280×800 and
1920×1080 views in its scratch directory. This is interaction evidence, **not** the full
paired reference screenshot review.

## Remaining completion gates

The developer confirmed the M4 scope in Zulip #200 and #202. F16 and the comparison-view scale are corrected in 062aee3. The 0.25.15 candidate covers cancellable cut planning, the cutting-area outline and keyboard editing. Claude verified that candidate and found one keyboard issue in the mat editor (#207).

Version 0.25.16 addresses the review list (#208). Tab scrolls the preset editor, duplicate names advance, cutter and orientation labels are readable, and installing a missing font rechecks the requesting design. The browser tests cover navigation below the fold, successive duplicates, font upload and picture requests across design changes. Independent confirmation of these fixes is the remaining M4 gate.

Claude independently verified font recovery, editor saves, Pause/Stop feedback and multi-viewer Pi performance at c54db74 (#198). At the same commit the paired review covered 66 fixture/view comparisons, 26 interface states, and Show me on all 16 applicable fixtures (#199). At 0.25.13, all 22 authored fixtures also passed save, library reopen and protocol geometry comparison. The practice browser exercised the frozen stopped execution; reload recovers its journal outcome.

### After M4

Touch and Apple Pencil acceptance, including the iPad desktop layout, belong to M5. Safari/iOS and real-device cutting are post-M4 acceptance. The idle network traffic measured on the Pi is recorded separately in #198.

No real cutter has been moved for this implementation.

## Foundation checkpoint evidence (2026-10-29)

On the development workstation, version 0.14.0 passed formatting, native workspace
Clippy, browser-target Clippy for UI/protocol, all **449 Rust tests**, the workspace build,
`cargo deny check`, **40 existing compact-browser assertions**, and the desktop workflow
script above. The two history/upload-preservation regressions pass as part of that suite.
Checks used only authored fixtures and the simulator. The remaining gates above are still open.

## Preview ownership follow-up

Private cut-copy previews now require their owner's authenticated stable principal. An HTTP
regression queues an authored design as one account and checks that a second account receives
404 with no geometry. Browser transport regressions cover waiting behind someone else's turn,
a refused preview without losing the workspace connection, discarding a previous session's
preview, and avoiding replay of an old Save result into a later dialog.

Version 0.14.1 passed formatting, native and wasm Clippy, all 450 Rust tests, workspace
build, dependency policy, the desktop simulated workflow and 40 compact-browser assertions.
The transport regression script also passed after adding the session-change case. These checks
ran locally against authored fixtures; they do not close the remaining M4 gates above.

## Prepared cut recovery

The desktop can recover the current owned cut copy through the read-only preview response.
Reloading before loading or between successful tests does not enqueue another turn or start
motion. Cutter selection is a local display preference; Start still uses the current server
boot, turn, revision, mat generation and action epoch. Waiting copies show their queue state.
The desktop browser workflow now reloads both before loading and after the first test and
checks that the turn and occupied test area survive.

This does not yet close recovery acceptance: active-motion reload, unknown Start outcomes,
Stop/account changes, and replacing a prepared copy after edits still need their complete
implementation and failure tests. Replacement must compare source/session identity as well as
project revision; a revision number alone is not an identity for a different opened design.

Version 0.14.2 also passed formatting, native/wasm Clippy, all 450 Rust tests, workspace
build and dependency policy. The expanded desktop workflow passed both reload points and
continued through two tests and a design cut on the same simulated mat. Transport tests cover
read-only recovery and dropping an in-flight preview after switching cutters. Compact-browser
checks last passed at 0.14.1; the recovery change does not modify the compact client.

## Comparison canvas follow-up (2026-11-04)

Addressed Zulip #126: the checkerboard now uses its pane's paint clip, so panning cannot
paint across the comparison divider. The regression inspects actual canvas paint clips in
both pan directions; it fails when the old whole-canvas clip is restored. Comparison views
now pan with the wheel (Shift for horizontal motion), support middle-button drag, and anchor
modifier-wheel/pinch zoom to the pointer, including zoom limits. The panned browser capture
was inspected visually. These display gestures do not change project state.

This closes the reported pane bleed and the pointer-anchor issue. Region rendering, full
reference gesture acceptance, rulers, settling overlays and playback remain open as listed above.

Version 0.14.3 passed formatting, native/wasm Clippy, all 452 Rust tests, workspace build,
dependency policy, transport regressions and the expanded desktop browser workflow (including
pan/Fit, reload recovery and simulated cuts). No hardware or Safari acceptance is claimed.

## Retained-load account identity (0.14.4)

The cutter now binds retained test areas and manual fresh-mat confirmations to the authenticated
stable account id. A second browser for that account can continue; another account or a legacy
record without identity must load fresh material. A new physical load resets that binding.
The service rechecks that the account still exists and is allowed to act immediately before
releasing a staged Start, under the account lock. Deleted/recreated names and transition out of
open mode do not inherit authority. HTTP queue tests verify the authenticated id reaches the
cutter; core tests cover same-account reuse, another account, legacy identity, manual confirmation
and fresh loading. Account tests cover removal/recreation and forced password changes.

Formatting, native/wasm Clippy, all 456 Rust tests, workspace build, dependency policy,
transport regressions, the desktop simulated workflow and 40 compact-browser assertions passed.
This addresses the account-identity portion of retained-load reuse; compatible prepared-copy
replacement and its failure tests remain required. No physical cutter was used.

## Reviewed replacement after test adjustments (0.15.0)

An owned idle turn can now replace its immutable copy through one service operation, used by
the desktop and MCP `cut_replace`. It preserves the turn, waiting neighbours and occupied test
areas. Boot, epoch, mat generation, previous copy and principal are checked atomically before
publication. Changed physical material/mat setup requires fresh loading. Successful receipts
are persisted and replay after restart without restoring physical load authority. Start still
validates the reviewed kind and occupied-area clearance independently.

The desktop detects outdated copies by source hash, incarnation and project revision; Start
waits for explicit Prepare updated cut. Protocol 7 prevents older clients silently interpreting
the new identity contract. The browser workflow now changes force after a successful test,
prepares again without unloading or duplicating its queue turn, and runs the next test and
main cut. HTTP and MCP share a replay test; incompatible physical setup changes nothing.

All 459 Rust tests, formatting, native/wasm Clippy, build, dependency policy, desktop/compact
browser checks and the real-process design-session script passed. Further M4 work remains,
including active-motion reload, uncertain outcomes, modal Stop, full UI parity and acceptance.

## Desktop interaction recovery (0.15.1)

Escape and a visible Stop remain available through modal dialogs and pending requests. Text
editing keeps its own Undo; Save As, Redo and view shortcuts use the same availability as menus.
Cutter selection is synchronized and cannot change during motion. Completed/removed turns release
the old prepared preview; queued copies and replacement previews survive late responses. The
simulator's Load button waits for confirmed unloading rather than the first no-media reading.

All 462 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The desktop browser workflow prepares another test after the design cut and stops it through
Troubleshooting with Escape; its durable execution receipt confirms `stopped`. Transport tests
cover completion cleanup and a late refused preview after replacement. No physical motion occurred.

That exercise exposed a separate inherited gap: a stopped test can leave the mat eligible for
reuse. The spec requires fresh loading after Stop; this remains open until the cutter-state fix
and its tests land. Active-cut preview recovery and the other completion gates above remain open.

## Stop ends retained-load reuse (0.15.2)

The cutter now retires the observed mat generation after Stop, including a driver completion
that races the request. A fresh request with the current epoch is refused until an observed
unload/load creates a new generation. Occupied test areas remain recorded. A core regression
first failed on the old implementation, then passed for both stopped and racing-completion
outcomes and verified fresh loading restores Start. The desktop no longer calls a used mat a
successful completed cut or offers another test based on its occupied-area count.

All 463 Rust tests, native/wasm Clippy, formatting, workspace build and dependency policy passed.
The desktop browser checks confirm the durable stopped outcome and used mat; all 40 compact
browser checks passed. This closes the retained-load Stop gap noted above, not the remaining M4
completion gates. No real cutter was used.

## Active preview and occupied test areas (0.16.0)

A reload during motion now recovers the owned execution's frozen geometry without queueing or
starting anything. The service uses the active job/kind, snapshots its occupied areas and rejects
an intervening cutter-state change. The material outline comes from that immutable copy, never
from edits in the preparation draft. A missing preview does not substitute draft cut lines.
Earlier test areas are solid, numbered overlays on the matching mat; hiding them does not free
space. The authored-fixture screenshot was inspected.

All 465 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The desktop workflow reloads during an active test, verifies the execution/copy identity, then
stops through Troubleshooting and checks the durable outcome and fresh-load requirement.
The compact browser suite also passed. This is simulator/workstation evidence; full reference
parity, unknown outcomes, platform/hardware acceptance and the other M4 gates remain outstanding.

## Reference mat rulers (0.17.0)

The physical mat drawing now reuses the 1.0.5 ruler/grid renderer, adapted to shared geometry.
It includes the outer edge, per-edge inch/centimetre/none rulers, the printed grid zero and the
approximate-measurement note. Both preparation geometry and frozen cut geometry carry the saved
profile. The printed zero remains separate from the cutter's start corner. Custom mixed-ruler
HTTP and paint-level regressions pass; the browser mat screenshot was inspected visually.

All 467 Rust tests, formatting, native/wasm Clippy, build, dependency policy and the desktop
simulated workflow passed. Compact browser checks last passed at 0.16.0; its rendering is unchanged.
This does not close the complete mat/view contract: feed/start annotations, gestures, settling,
progress drawing and paired reference acceptance remain to be completed.

## Artwork retention and identity boundaries (0.17.1)

Same-source artwork remains visible in its original region while a replacement render loads.
Original-source identity is distinct from the preparation fingerprint. Source, session and
account changes clear private artwork, lists and interaction drafts; queued actions cannot cross
those boundaries. Size choices use the selected units, selected controls have readable text and
single pieces/lines use singular labels.

All 471 Rust tests, formatting, native/wasm Clippy, build and dependency policy passed. All 22
authored fixtures pass open/answer/Undo/Redo/Save, and both desktop and compact browser suites
passed. The PDF fixture assertion was corrected: before its first page choice there is no image
to retain. A separate worker regression verifies page changes retain original-source identity.
Transport regressions cover delayed renders, account changes, authentication loss and queued
private actions. This closes these findings, not the remaining M4 gates or platform acceptance.

## Responsive reference toolbar and text scaling (0.17.2)

The toolbar uses the reference width/font layout rules, with a compact view selector and More
for hidden Save/history/zoom controls. Cut and Test Cut remain on the row. All text styles scale
from the default each frame; long project titles truncate rather than widening the menu.
Paint tests cover 600/640/800/1024/1280 pixels at 10/14/24 points, including a long title.

All 472 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The full desktop simulated workflow passed, including actual clicks on the compact view selector,
Fit and Save at 600 pixels/24 points. Its authored screenshot was inspected. Compact browser and
22-fixture suites last passed at 0.17.1; this change is desktop presentation only. Narrow desktop
controls do not replace the separate M5 phone layout or establish full M4 acceptance.

## Visible-region artwork rendering (0.18.0)

Comparison views request the visible source region at display pixel density, with the reference
quarter-view margin/grid, 120 ms settling delay and 4096-pixel cap. One render runs at a time;
intervening viewport requests coalesce. Cached images retain their original region until the
latest valid render arrives. Late viewport/account/session results cannot replace them.

All 474 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
All 22 authored fixture workflows and the full desktop browser workflow passed, including real
Zoom/Fit input producing a sharper region without clearing artwork. Unit/transport tests cover
resize scale, pixel density, pan, settling, bounded dimensions, texture replacement and late
cross-account replies. Compact layout was unchanged (last browser pass 0.17.1). Full Show me,
paired reference captures and the other M4 gates remain open.

## Mat orientation and editor diagram (0.18.1)

Mat previews mark the actual cutter start corner independently of ruler zero and indicate the
edge loaded into the cutter. The mat editor draws the draft outer edge, sticky area, mixed rulers
and start corner. Invalid in-progress dimensions do not enter drawing loops. Material/mat editors
use more of the available height; the final dialog screenshot was inspected with measurements
visible below the diagram.

All 476 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The focused desktop presentation workflow passes (mat editor, source-region zoom, compact toolbar
at 600 pixels/24 points). Full cut workflow and 22-fixture suite last passed at 0.18.0. No hardware
was used. Review findings #141–142 remain open: fresh-checkout assets, unprepared cut presentation,
active-test area identity and repeated active preview work. These precede further gesture polish.

## Active/unprepared preview review fixes (0.18.2)

Addresses review #142: idle unprepared cut screens show the draft mat/material with an explicit
Not prepared label. Active or already reviewed cuts never fall back to editable material/geometry.
The active test location is read from the running execution, rather than chosen again; a regression
compares every preview extent with that recorded area. Repeated active updates reuse geometry
for the same execution/copy, and a new execution fetches a fresh preview.

The dependency audit newly flagged rmcp 3.5.1 (RUSTSEC-2026-0457, -0461 and -0462). The exact pin is
now 3.9.0; no advisory exceptions were added. All 477 Rust tests, formatting, native/wasm Clippy,
workspace build and dependency policy pass. Full desktop simulation and compact browser checks
pass; the latter was rerun after an interrupted process. The unprepared-cut screenshot was
inspected. Review #141's clean-checkout asset issue and the other M4 gates remain open.

## Clean native checkout and desktop bundle gate (0.18.3)

Addresses review #141: the four native Cargo checks run from a source-only copy with no generated
desktop directory. Native-only development binaries return an explicit HTTP 503 with build
instructions for desktop routes; they never pretend to serve a working desktop. A build script
requires generated assets stamped with the current app version for release builds. The desktop
build script writes that stamp; README distinguishes native checks from a runnable desktop build.

All 478 tests, formatting, native Clippy and workspace build passed in the source-only copy and
with the bundle present. Wasm Clippy, dependency policy and the focused desktop browser workflow
also passed with the bundle. The build-script matrix tests missing/wrong-version/current bundles
in development and release profiles, and HTTP tests cover both configurations. This is not a
release-package acceptance claim; source/content hashing, compression, platform checks and the
other M4 acceptance gates remain open. Full cutting/compact browser workflows last passed 0.18.2.

## Media handles and printed-grid snapping (0.18.4)

Media selection has eight handles, with amber selection distinct from the blue design. Edge
handles change only their axis; resizing keeps the opposite edge fixed even when snapped. Moving
media preserves its dimensions. Move snapping uses the mat's printed ruler zero and the actual
selection bounds, including designs with a placement offset. Selected dimensions respect inches.

All 480 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The focused browser workflow verifies a real media edge drag and exactly one Undo step. The full
simulation browser workflow also passes, including two tests followed by a design cut on one
loaded mat, active reload, modal Stop and the narrow toolbar at 24 points. The remaining design-corner,
interactive dimension and gesture-settling acceptance items remain open.

Review #145 additionally reports uncertain-Start messaging/availability, Save As dialog clipping,
dark appearance, stopped outcome presentation, remaining-time formatting, menu shortcut hints,
mat-list units and the test-spot default. These are tracked as defects, not intentional omissions.

## Dialog sizing and dark appearance (0.18.5)

Addresses the Save As clipping and theme findings in review #145. Each dialog kind has its own
layout identity, so a short conflict dialog cannot constrain the following Save As. Conflict
wording also covers another person saving the project. The selected theme is applied to both
the root widget and popup styles rather than overwritten by the previous frame's style.

All 481 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy passed.
The imported independent browser harness passes its save-conflict subset: refusing a stale save
without losing edits, Save As to a separate project, and Reload of the newest revision. The
Save As screenshot was inspected with both action buttons inside the padded dialog. The focused
presentation browser workflow also passes. Its uncertain-Start cases were explicitly skipped;
those findings remain open. Full simulated cutting last passed at 0.18.4.

## Unconfirmed Start recovery (0.18.6)

Addresses the Start findings in review #145. Before sending Start, the desktop remembers its
exact request and key in account-scoped browser session storage. An unknown outcome disables
new Start and survives reload. Check Start status only reads; Retry original Start first looks
up the result and reuses the original body/key only on a deliberate press. A failed lookup sends
nothing. Known acceptance/refusal clears recovery. Unavailable recovery storage prevents sending;
account changes do not inherit or resend another account's request. Stop remains independent.

All 481 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy pass.
Transport regressions cover persistence, exact retry, blocked new keys, account switches during
lookup and unavailable storage. The full uncertainty/save-conflict browser harness passes:
lost accepted reply, missing request, unavailable reconciliation, reload, deliberate exact retry,
fresh Start plus lookup both lost, and two-person Save As/Reload conflict handling. An initial
browser run found a transient incorrect Connected status; the corrected run passes and the
recovery screenshot was inspected. No hardware was used.

These checks do not close all M4 cutter recovery gates. Late acceptance versus failed Stop,
changes to the reviewed copy/cutter while recovery is open, and the complete stopped/finished
presentation still need their remaining acceptance coverage and independent review.

## Sender-based estimated progress and cut-order playback (0.19.0)

The frozen preview includes optional typed sender pass ranges, quantized points and the model's
units per mm. The cut screen draws estimated completed paths black, remaining paths red, queued
motion orange and an approximate blade marker using the reference display algorithm. The server
regression compares preview ranges/points with the actual encoder output for the recorded active
test area. Older preview payloads remain readable, with the detailed legend omitted when absent.

Startup waits for a real progress estimate instead of displaying zero seconds. Time, percentage,
blade position and legend all identify estimates; Pause shows Pausing until the checkpoint. Mat
cut-order playback advances by physical path length, including repeated passes, rather than by
contour count. The protocol version remains 7: existing request/response fields are unchanged,
and the added motion payload is optional and ignored by older clients.

All 483 Rust tests, formatting, native/wasm Clippy, workspace build, dependency policy and the full
desktop simulated workflow passed. The browser verifies that sender pass metadata reaches the UI;
the startup/progress screenshot was inspected. Unit paint tests exercise estimated completed and
remaining paths, the queued path and marker. Terminal outcome retention and the other acceptance
items remain open. No physical cutter was used.

## Anchored sizing and gesture settling (0.20.0)

All four design corners resize with linked proportions while the opposite corner stays fixed.
The shared `design.size` command accepts `fixed_corner`, applying scale and placement together
as one Undo, including rotated and mirrored sheets. Canvas dimensions accept typed lengths in
inches/mm, including fractions. Dropped geometry stays visible while the updated plan arrives;
refusal or a bounded timeout releases that temporary display. It never changes server state.

Browser protocol 8 is required because protocol-7 servers refuse the new command parameter.
The server regression explicitly rejects a protocol-7 request without creating a private area.
The SSH client dependency is updated to russh 0.65.1 for RUSTSEC-2026-0495; the affected agent
server API is not used by CutCraft.

All 487 Rust tests, formatting, native/wasm Clippy, workspace build and dependency policy pass.
Control tests verify each anchor under rotation/mirroring and a single Undo. UI tests cover
linked sizing, a vertical-line design and settling lifecycle. The full desktop and compact browser checks pass. Real browser inputs verify all four anchors,
one Undo per drag, and a typed 1.5-inch dimension preserving the top-left corner. The desktop
workflow also covers shared loaded-mat reuse, Stop through a modal, reload, and the 600px toolbar
at 24pt. Authored-fixture captures are local at `/tmp/cutcraft-desktop-check.4d2s4c`; the combined
check log is `/tmp/codex-m4-020-final.log`. No hardware was used.

## Start reconciliation after Stop and changed loading state (0.20.1)

Addresses review #149. A newly observed boot, action epoch or loading-generation change is
followed by a read-only lookup. Only a missing receipt after that observation resolves the
request as unable to start; acceptance resolves it as confirmed. Nothing automatically resends
Start. A restart may have lost a receipt, so the message does not assert the cut never ran.
Stop refreshes the view even when the idle Stop is refused, since that refusal still advances
the epoch. A late lookup cannot replace or clear a newer stored request.

Authentication failures request sign-in instead of claiming a network outage. An unreadable
recovery record blocks Start while letting the project refresh normally. Retry identifies the
original prepared revision. Recovery storage is per tab and per account; other tabs/devices rely
on the server's existing fences and idempotency checks.

The transport regressions cover changed/unchanged fences, accepted/missing/unavailable receipts,
401/403, corrupt storage, and a newer request arriving during lookup. The simulator browser
harness adds Stop after a lost request: uncertainty clears with no extra Start and no motion.
All 487 Rust tests, fmt, native/wasm Clippy, workspace build and dependency policy pass.
The full desktop workflow passes (`/tmp/codex-m4-recovery-full.log`). The final uncertainty
and conflict browser run passes after the confirmation-message correction, with local captures
at `/tmp/cutcraft-uncertainty-check.fXfx1M` and log `/tmp/codex-m4-recovery-browser-final.log`.
The final transport regression also asserts that automatic acceptance replaces the old warning.
The resolved-by-Stop screenshot was inspected. No hardware was used.

## Source-object inspection and bundled manual (0.21.0)

Show me now combines source-object visual bounds with any prepared cut lines. An unanswered
background or other withheld object can be located before it has cut geometry. Both comparison
panes outline the selected region; parent ids match descendants by path segment, not accidental
text prefixes. The private worker batches symbol-bound resolution and caches unscaled bounds
by source, preparation recipe, page and session. The browser receives only ids and scaled bounds.
This additive optional geometry field keeps protocol 8 compatible with older payloads.

Help → Manual and About → User manual open the bundled guide without needing internet access.
The shared `help.show` manual topic returns the same guide. The guide covers uploaded sources,
issues, views, material adjustments, mat placement, test cuts, cutting, saving and recovery.
About includes the licence and the maintained CutCraft-Web project link.

Targeted source, UI and worker tests pass, including an unanswered authored background with no
cut geometry, scaling its bounds, replacing its source and avoiding source-id prefix collisions.
All 489 Rust tests, fmt, native/wasm Clippy, workspace build, dependency policy and full
desktop/compact browser workflows pass (`/tmp/codex-m4-showme-full.log`). A final focused
presentation run also passes after correcting the manual glyph and waiting for rendered artwork
in the Show me capture (`/tmp/codex-m4-showme-final-browser.log`). Its authored-fixture images
are local at `/tmp/cutcraft-desktop-check.9tFIv5`; the manual and source-object captures were
inspected. No hardware was used.

## Per-person appearance and panel folds (0.21.1)

Dark/light appearance now uses `settings.appearance` in the shared controller. Folded groups use
its existing `settings.panel.open`, and Reset panel layout clears the order, locks and folds in
one action. The desktop no longer writes independent browser-only appearance/fold preferences.
These settings live in each person's area, survive worker/browser restarts, and do not edit the
project. Browser protocol 9 requires the new appearance command; protocol 8 is refused before
creating a private area. The bundled manual's format list now matches OPEN-01.

All 490 Rust tests, fmt, native/wasm Clippy, workspace build and dependency policy pass. The
worker regression checks separate people, restart and unchanged project revision. Browser checks
exercise theme/fold controls, reload and two-account isolation, followed by save-conflict handling;
Start fault cases were explicitly skipped for this preferences run. The full desktop simulated
cut workflow and compact browser suite also pass. Log: `/tmp/codex-m4-preferences-full.log`.
Local captures: `/tmp/cutcraft-uncertainty-check.xRFfy2` and
`/tmp/cutcraft-desktop-check.UrHknL`; the dark-appearance capture was inspected. No hardware used.

Font-management work remains open: the pinned VectorCraft global font database also catalogs
system/service-user fonts. A process per person does not by itself meet bundled-plus-own-font
isolation; an explicit engine font-path configuration is needed before enabling private uploads.
**Superseded 2026-11-13 (#159–160):** fonts are shared by the household, so the system font scan is
acceptable and no engine change is needed.

## Dependency maintenance during M4 acceptance (0.21.2)

Fresh dependency checks reported direct `chrono` use as unmaintained and the locked wasmi
2.0.0 packages as yanked. Backup scheduling now uses Jiff. Calendar-day arithmetic retains
local clock time across daylight-saving changes; deterministic tests cover both transitions,
nonexistent and repeated clock times, and an out-of-range timestamp. The wasm interpreter
packages advance to 2.0.1; the full VectorCraft commit pin is unchanged. No advisory is suppressed.

The two targeted schedule tests pass. Full local-worktree verification (including the pending
preset UI batch) passed fmt, native/wasm Clippy, all 494 Rust tests, workspace build and cargo deny
(`/tmp/codex-m4-final-base.log`). This maintenance commit is separate from the desktop changes.

## Preset editors, panel reset and browser pointer focus (0.21.3)

Default materials/mats are tagged and listed first. Their editors expose Default for new designs;
New/Duplicate start unchecked, editing preserves the choice, and rename follows it. Deleting the
person's default clears the saved choice, including after restart, without changing an open
project. Missing defaults fall back during import. Mat draft dimensions and list summaries use
the selected units. Empty searches and command errors are visible. Menus show platform shortcut
hints. Reset panel layout restores the actual default fold state, not only its saved JSON.
The optional test-spot overlay starts hidden; cutting screens always show occupied test areas.

Browser acceptance exposed a separate input defect: eframe's transparent keyboard input could
intercept a canvas click at its retained cursor location. The input now ignores pointer hits while
remaining focusable for typing. The real browser test checks that hit testing reaches the canvas
and then renames the preset; no extra click/retry or direct dispatcher shortcut is used.

The full checks for this code passed all 494 Rust tests, fmt, native/wasm Clippy, workspace build
and dependency policy (`/tmp/codex-m4-final-base.log`). After the version-only bump, the desktop
bundle/server were rebuilt and the full desktop and compact browser workflows passed
(`/tmp/codex-m4-presets-final-desktop.log`, `/tmp/codex-m4-presets-compact.log`). The preferences
and save-conflict browser run passed as well, including visual Reset and two-account/reload
checks (`/tmp/codex-m4-presets-final-preferences.log`); its Start-fault cases were explicitly
skipped. An earlier combined browser process ended before completion and is not acceptance.
The menu, renamed editor and occupied-test captures were inspected; local authored-fixture
captures are in `/tmp/cutcraft-desktop-check.tGm3Jk` and `/tmp/cutcraft-desktop-check.P7PCyU`.
No hardware used. Remaining M4 gaps, including shared fonts and review #157, are still open.

## Independent Start-receipt recovery (0.21.4)

Review #157 is addressed: refresh installs geometry, artwork requests and live events before
starting background receipt reconciliation. Only one automatic lookup runs at a time; receipt
reads time out after ten seconds. A failed/timed-out read retains the exact unresolved request
and never posts Start. Late errors for an older key cannot mark a newer recovery context offline
or send it to sign-in. Existing account/key/fence guards still apply.

Transport regressions cover a hanging lookup with successful geometry/live refresh, repeated
refresh without duplicate lookups, later retry of the read after HTTP 503, timeout preserving
uncertainty, and late 503/401 responses after a replacement key. These pass in
`/tmp/codex-m4-receipt-transport.log`. All 494 Rust tests, fmt, native/wasm Clippy, workspace build,
dependency policy and the full uncertainty/save-conflict browser suite pass
(`/tmp/codex-m4-receipt-final.log`). Browser cases A–F include lost request/reply, exact deliberate
retry, reload, lookup outages and Stop invalidation with no new Start or simulator motion.
Local authored-fixture captures: `/tmp/cutcraft-uncertainty-check.odkabv`. No physical hardware.

M4 is still open: shared font archive and project-font/original-download UI, remaining advanced
preparation controls, final cut outcomes/logs, canceling an unstarted review while retaining safe
mat context, and the complete fixture/reference acceptance matrix remain to be finished.

## Download the original source (0.22.0)

File → Download original design now sits beside Download project. The shared read command
`design.original`, the private-session download route and MCP `design_original` return the bytes
originally opened or embedded, without preparation, planning or a project edit. They work while
issues remain and after the on-disk source changes/disappears or the worker restarts. Downloads
use a safe `original.<extension>` attachment name; the manual distinguishes source bytes from
CutCraft adjustments. The compact library already provides Original design on project details.

An additive worker reply carries the source as base64 rather than a JSON number array, keeping
all 64 MiB of an allowed upload below the 128 MiB IPC frame limit. No browser protocol version
change is required. A maximum-size regression exercises the actual serialized worker response.
Tests also cover exact bytes, unchanged revision, missing disk source, restart, HTTP/MCP parity,
attachment headers and account/signed-out isolation. All 496 Rust tests, fmt, native/wasm Clippy,
workspace build and dependency policy pass (`/tmp/codex-m4-original-final-base.log`). The full
desktop browser workflow passes, including a real download compared with its authored source
before answering preparation issues (`/tmp/codex-m4-original-final-browser.log`). Local captures
and download: `/tmp/cutcraft-desktop-check.XMCbc0`. No hardware used.

One earlier browser run hit a resize/Undo timing failure; the harness now waits for the restored
handle to be drawn, not only for the server geometry to arrive, before the next gesture. The
final full run passed. Other export kinds still use the legacy JSON-byte-array worker reply;
large project/vector export bounds need an explicit audit before M4 closes. Shared fonts and
the remaining preparation, terminal-outcome and acceptance work are still open.

## Advanced preparation (0.23.0)

Issues now exposes Advanced switches for text-to-shapes, stroke-to-shapes, overlap
joining and script welding. These are typed `prepare.decide` recipe decisions, available
to MCP through the existing shared command. Choosing again replaces the previous value;
Undo/Redo, project serialization and Clear answers use the same path. Disabling text or
stroke conversion produces a source-addressed blocking issue rather than silently leaving
artwork out. Actual centreline cuts remain usable.

Welding can be disabled globally or only for text. Each glyph's own fill and outlined stroke
still combine, preserving its outer extent and counters. Exact repeated regions still
collapse with combined source provenance; nearly repeated separate contours require the
existing explicit warning answer. Clipping and duplicate-cut safety checks stay active.

Regression tests cover separate text versus welded shapes, counters, fill/outline handling,
required-conversion blockers, centreline preservation, deterministic replay, duplicate
answers, exact/near repeats, Undo/Redo and saved projects retaining material force. Browser
acceptance uses the authored thick-line fixture to disable/re-enable conversion and clear
the recipe through actual controls. No hardware used.

Validation: fmt, native/wasm Clippy, all **500** Rust tests, workspace build and cargo-deny
pass (`/tmp/codex-m4-preparation-final-base.log`). Full desktop browser acceptance passes
(`/tmp/codex-m4-preparation-final-browser.log`, captures `/tmp/cutcraft-desktop-check.NczT6z`),
including Advanced controls, two tests then a design on one simulated mat, reload, Stop and
600px/24pt controls. The Advanced screenshot was inspected. Compact regression follows in
the same log; no platform/hardware acceptance is implied.

## Bounded large downloads (0.23.1)

Project, SVG and plan downloads now travel through the worker as text, rather than JSON
arrays of byte values. PNG and cutter files use base64. This removes the expansion that
could exceed the 128 MiB IPC frame limit for a source within the 64 MiB upload allowance.
Read-only export replies are checked with framing headroom before sending; an oversized
export returns a normal error while retaining the open design, instead of dropping the
worker connection. This is a transfer limit, not a claim that arbitrary geometry fits in memory.

Regression tests check maximum-size source/project envelopes and binary content, escaped
text bounds, all five export formats, unchanged design revision, and authenticated owner /
other-user / signed-out access. All 503 Rust tests, fmt, native/wasm Clippy, workspace build
and cargo-deny pass. Desktop presentation acceptance passes, including actual original
download, Advanced controls and 600px/24pt layout. Evidence: `/tmp/codex-m4-export-final.log`;
captures `/tmp/cutcraft-desktop-check.jRmHer`. The preceding 0.23.0 compact browser suite also
completed successfully in `/tmp/codex-m4-preparation-final-browser.log`. No hardware used.

## Content-addressed desktop assets (0.23.2)

The desktop build now packages SHA-256-addressed WebAssembly, bindings, runtime JavaScript
and CSS with deterministic gzip copies. URLs follow dependency changes: a new wasm hash
changes its bindings URL, the runtime URL, and the HTML references. HTML revalidates; hashed
assets use a year-long immutable cache policy, representation-specific ETags, conditional
GET and `Vary: Accept-Encoding`. Explicit gzip rejection is honored. Legacy unversioned
asset routes remain non-immutable for compatibility. No private responses are cached by this
path. Unknown hashed names return 404. The release gate also checks the generated inventory
for missing package files.

The standalone package/build-gate matrix checks missing/stale/incomplete bundles, dependency
hash changes, deterministic output and gzip round-trips. Router tests check signed-out
asset access, MIME, gzip/identity negotiation, caching and 304 responses. All **505** Rust
tests, fmt, native/wasm Clippy, workspace build and cargo-deny pass. Desktop presentation
acceptance verifies actual Chromium requests load all four hashed assets with gzip and
immutable headers, and continues through original download, preparation controls, offline
Manual and 600px/24pt controls. Evidence: `/tmp/codex-m4-assets-final.log`. The wasm gzip is
2,356,060 bytes; this is bundle size, not Pi load-time acceptance. No hardware used.

## Durable private cut outcomes (0.24.0)

The cut screen shows the last recorded result for the selected cutter: Done, Stopped,
Interrupted, Refused, or Outcome pending. Idle does not imply Done. Cut history lists up to
50 records and downloads a bounded JSON report containing execution references, timestamps,
kind, revision, status and reason, without artwork, request keys, fingerprints or display names.
The browser and MCP `cut_history` use the same service action.

Records now retain the stable principal at admission. The journal caches only the latest 50
records per principal/cutter, publishes cache changes after successful writes, and rebuilds
from durable records on restart; unfinished records become Interrupted. Legacy records with
no stable owner are deliberately not exposed as private history. History polling is independent
of project refresh and Start recovery; account changes and authentication loss retire pending
reads, even before the old principal field changes.

All **507** Rust tests, fmt, native/wasm Clippy, workspace build and cargo-deny pass. Regression
tests cover bounded history, owner/cutter isolation, restart, terminal-state preservation, all
five reported states, HTTP authorization and omitted secrets. Transport checks cover late
responses after account/authentication changes. Full desktop browser acceptance passes with
Done and Stopped outcomes, report download, and Stopped surviving reload, plus the existing
simulated cut/reload/Stop/resize/large-text workflows. Evidence:
`/tmp/codex-m4-outcomes-full.log`; screenshots `/tmp/cutcraft-desktop-check.N12Mv3`.
No physical motion was used. This does not close the remaining M4 gates above.


## Exit cancels the review (0.24.1)

Exit uses the shared `cut_cancel_review` action before leaving Cut/Test Cut. It invalidates
both stale and newly constructed Start requests until explicit preparation, while preserving
the same user's safe mat authority and occupied test areas. Cancelling an owned queued review
removes only that entry. Motion cannot be cancelled through navigation: Stop is still required.
The cancellation receipt survives restart, so retrying it does not act on a newer review.

Regression tests cover owner checks, busy refusal, stale and fresh Start fences, queued
cancellation, restart/retry and explicit re-preparation. HTTP and browser transport tests
exercise the shared action and failure propagation. Full desktop browser acceptance covers
Exit before cutting, disabled Start, explicit preparation, two tests and the subsequent design
on one loaded mat, retained occupied areas, reload and modal Stop. All 510 Rust tests, fmt,
native/wasm Clippy, workspace build and cargo-deny pass. Evidence:
`/tmp/codex-m4-exit-full.log`, `/tmp/codex-m4-exit-final-rust.log`,
`/tmp/codex-m4-exit-http.log`; captures `/tmp/cutcraft-desktop-check.kBqy9X`.
Only the simulator was used. Remaining M4 requirements above are still open.


## Visible preparation cancellation (0.24.2)

The desktop status bar offers Cancel preparation for the server's current cancellable request.
It remains clickable while an edit is pending, targets the exact incarnation/request key,
coalesces repeated clicks and discards late replies after an account change. It uses the existing
shared `design.cancel` action. A timeout reports uncertainty rather than claiming success;
the original edit remains pending until its result arrives. The status row wraps in narrow views.

The real egui pointer test proves cancellation is clickable while edits are pending and disappears
when work finishes. Browser transport regressions check exact-target fencing, duplicate clicks,
independent edit state and cross-account replies. All 511 Rust tests, fmt, native/wasm Clippy,
workspace build and cargo-deny pass, along with desktop presentation acceptance including
600px/24pt controls. Evidence: `/tmp/codex-m4-cancel-full.log`; authored-fixture screenshots
`/tmp/cutcraft-desktop-check.ejTH7j`. This exposes existing import/preparation cancellation;
planning and region-render cancellation acceptance remain part of the broader completion gate.


## Authorized problem reports (0.24.3)

Help → Problem report downloads a bounded report even before the first cut. Cut history uses
the same authenticated endpoint and MCP exposes `cut_report`. The allowlist includes app version,
pinned VectorCraft revision, OS/architecture, supported model, simulator/online/activity/mat state,
the caller's current plan reference, and their latest 50 execution outcomes. Other accounts'
plan references, raw driver/filesystem errors, source text, artwork, coordinates, raw commands,
private paths and access keys are excluded. Responses are no-store; a late browser reply after
account change cannot trigger a download. Nothing is uploaded automatically.

All 512 Rust tests, fmt, native/wasm Clippy, workspace build and cargo-deny pass. Tests exercise
raw-error omission, account/plan isolation and authenticated/signed-out HTTP requests; browser
transport covers late private downloads. Full desktop acceptance downloads from Help before any
cut, then from Cut history after a simulated completed cut, and retains stopped outcomes across
reload. Evidence: `/tmp/codex-m4-report-final.log`, `/tmp/codex-m4-report-browser-final.log`,
`/tmp/codex-m4-report-transport.log`; captures `/tmp/cutcraft-desktop-check.dRHBLm`.
An initial browser test syntax error (duplicate local name) was corrected before the passing run.
No physical cutter was used. Shared fonts and the remaining M4 gates remain open.


## Overlay contrast restored (0.24.4)

Zulip #174 identified cut lines disappearing against artwork of the same color. The renderer
now follows reference 1.0.5 `workspace.rs:760`: Overlay uses 1.5px magenta, highlights use 3px
orange, and excluded-row peeks use 1px grey. The separate cut-lines pane retains source colors.
A real egui render test checks all these path strokes, including highlighted excluded paths.
Browser acceptance captures `overlay-contrast.png` against an authored colored fixture; visual
inspection confirms the magenta boundary remains visible over the artwork. Reference comparison
used the original reference code and the local paired Overlay capture cited in #174.

The refreshed dependency audit found RUSTSEC-2026-0592 and withdrawn wasmi packages. The lockfile
now uses url 2.5.9 (with form_urlencoded 1.2.3) and wasmi 2.0.3. All 513 Rust tests, fmt,
native/wasm Clippy, workspace build and the refreshed dependency audit pass. Desktop presentation
acceptance also passes. Evidence: `/tmp/codex-m4-overlay-verified.log`; authored captures
`/tmp/cutcraft-desktop-check.EtgQ1m`. No hardware was used. Font archive work is separate and
not yet complete.


## 2026-11-26 — Shared font library (0.25.0)

Implements web §10 v2.1 and §14 library-font backup: Edit → Fonts and Info → Fonts used,
missing-font Upload a font recovery, available/bundled/system/library origins, searchable
catalog, exact downloads, explicit replacement and removal. Every signed-in household member
can manage library fonts, with the same validated actions exposed as `fonts_list`, `font_install`,
`font_download` and `font_remove` over MCP. Bundled and OS fonts have no removal control.

Untrusted font programs are inspected only in the memory-limited preparation worker. Font
requests checkpoint the draft and have a 30-second processing deadline. The library archive
uses content hashes, atomic index publication and the existing snapshot/write lock. Library
backups include its index and font bytes; restore checks hashes, metadata and actual font
programs in a separate worker before publication. The restore summary includes a font count.
Saved project letter shapes remain usable after removing the font. No automatic embedded-font
installation was added.

Validation on the development NixOS host:

- `cargo fmt --all -- --check`; native workspace and wasm UI/protocol Clippy with warnings
  denied; `cargo test --workspace --locked` (**519 passing**); locked workspace build;
  `cargo deny check`; desktop transport regressions: passed.
- Tests cover invalid uploads, exact downloads, ordinary-user shared access, signed-out
  refusal, explicit replacement, snapshot/restore bytes, orphan recovery, corruption,
  unsafe archive paths and forged-but-hash-consistent font programs during restore.
- Full desktop browser workflow (including simulator cuts and reload) and compact browser
  checks: passed.
- An original 1 KiB font and authored SVG exercise the actual child process and real browser:
  missing-font issue → upload → Run again → ready; project font availability; replacement and
  removal; downloaded project reopening with its letter shapes after the font is removed.
- A process-wire regression covers both catalog objects and inspection arrays. This caught
  a new reply-shape error that in-process HTTP tests alone could not detect.
- Account changes retire catalog replies, downloads and file pickers. A 12,000-face regression
  verifies full-catalog search with at most 100 entries sent to the UI each frame.

Local evidence: `/tmp/codex-m4-font-verified.log`,
`/tmp/codex-m4-font-browsers-verified.log`; authored desktop captures in
`/tmp/cutcraft-desktop-check.1VlC1q` (including visually inspected `fonts-library.png`).
Independent review, Pi resource measurements, Safari and hardware acceptance remain open.
This does not close M4's other completion gates.


## 2026-11-26 — Keyboard/touch row inspection (0.25.1)

What to cut row labels now accept keyboard focus and touch selection. Inspection never
changes inclusion or sends a project command. Excluded rows explicitly say Not cut; their
faint outlines remain inspectable while the label has focus, then disappear when focus leaves,
the group closes or the row scrolls outside the visible area. Checkboxes have named accessible
labels independent of the inspect target. Mouse hover still works.

The egui interaction regression selects an excluded row, removes hover, moves focus with Tab,
checks both rows remain excluded with no emitted command, then closes the group and verifies
inspection clears. The real Chromium touch check keeps the project revision unchanged and
captures the excluded square's faint outline; `touch-row-inspection.png` was visually checked.
Fmt, native/wasm Clippy, **520 Rust tests**, locked workspace build, dependency audit and
the full desktop browser/simulator workflow passed. Evidence: `/tmp/codex-m4-row-full.log`
and `/tmp/cutcraft-desktop-check.X5bIU1`.

The new paired-screenshot and independent-review reports (#176–179) are now in the remaining
work queue: mat margins/labels, stopped/finished-cut presentation, worker-independent font
recovery, missing-index preservation, shared Exit behavior and the listed lower-priority parity
items. Independent review of 0.25.0 found no blocking or motion-safety issue. No hardware used.


## 2026-11-27 — Font review fixes (0.25.2)

Addresses all four findings in independent review #179. Installed font metadata, exact downloads
and removal no longer depend on a preparation worker. The desktop loads that index first and
fetches the available/project catalog separately, without holding the edit queue. Errors leave
recovery controls available; old catalog replies cannot resurrect removed entries. MCP offers
`fonts_list {"installed_only":true}` for the same worker-independent listing; normal `fonts_list`
also retains the installed list with an explicit catalog error if worker processing fails.

A missing index with existing font files now refuses recovery and preserves every byte. Valid
indexes still permit orphan cleanup after interrupted publication. System/project font downloads
use sanitised family/style filenames and the matching format extension. Buttons use short visible
labels, with separate stable identities; installed rows are keyed by content id even when uploaded
filenames match. M5's shared-font parity requirements are recorded in `docs/mobile-design.md`.

Validation: fmt, native/wasm Clippy, **522 Rust tests with packaged desktop assets**, locked build,
dependency audit, transport regressions, full desktop simulator workflow and final presentation
browser run passed. Fault tests use a missing worker executable to prove HTTP/MCP listing,
download and removal do not require parsing; missing-index tests prove bytes survive. Browser
checks cover the family/style download name and byte identity, live removal, saved letter shapes,
short-label actions and the existing desktop workflows. No real cutter used.

Evidence: `/tmp/codex-m4-font-recovery-full.log`,
`/tmp/codex-m4-font-recovery-last-native.log`,
`/tmp/codex-m4-font-recovery-last-browser.log`; authored captures in
`/tmp/cutcraft-desktop-check.q2P9HB` and `/tmp/cutcraft-desktop-check.wdhJDD`.
The native-only review's 518 versus the author's 519 at 0.25.0 is explained by the
`cfg(desktop_assets)` immutable-asset test, not a dirty-tree test (#181–182).

Performance review #183 and proxy decision #184 now take priority after this fix: coalesced
refresh/fresh-revision handling, change-only snapshot publication, browser state transfer/repaint,
artwork settle timing and immediate cut feedback. Read the local review before implementing;
keep steady-Ready and durable-record waits intact. Mat-editor and stopped-screen parity findings
from #176 remain open.

## 2026-11-27 — Fresh revisions and quiet idle snapshots (0.25.3)

Addresses performance review #183 items 1–2 and its early busy-state release. Overlapping
refresh requests now share a flight and request a follow-up. The desktop rejects snapshots
older than either its displayed revision or an accepted command reply, and keeps the action
busy until refresh completes. Undefined optional fence fields no longer overwrite the current
revision. Account changes still retire in-flight private responses.

Read-only snapshot requests no longer publish identical live events. Changed preparation phases
and request identities still publish immediately; preset reloads no longer publish twice.
The transport regression deliberately holds an old read across an accepted edit, exercises
multiple overlapping refresh requests and proves the next edit uses the fresh revision. A
server watch regression verifies quiet unchanged reads and real progress notifications.

Validation: fmt, native/wasm Clippy, **523 Rust tests with desktop assets**, locked build and
dependency audit passed in `/tmp/codex-m4-refresh-full.log`. The full desktop browser/simulator
workflow and compact-layout browser checks passed in `/tmp/codex-m4-refresh-browser.log`,
with **9 snapshot reads in 10 idle
seconds**. Authored captures: `/tmp/cutcraft-desktop-check.9KVdeL`. Browser interaction checks
wait for the newly extended busy state before the next ordinary click; Stop remains independent.
No hardware used. Canvas state transfer, artwork scheduling and cut feedback from #183 remain.

## 2026-11-27 — LAN HTTPS proxy contract

Decision #184 is now explicit in spec §13 and `docs/reverse-proxy.md`: an operator-managed trusted
browser certificate, HTTPS upstream, preserved Host/Origin, Secure cookies and streaming SSE.
The existing operator configuration already uses that shape. No production plain-HTTP mode or
trust of arbitrary forwarded headers was added; no proxy configuration was changed or deployed.

The new router regression covers the external hostname, Secure CSRF cookie, same-origin mutation,
missing-token/cross-origin refusal, spoofed forwarded headers and first-event delivery on both
streams. Targeted test: `/tmp/codex-m4-proxy-test.log`. Fmt, native Clippy, **524 Rust tests with
desktop assets** and locked build pass in `/tmp/codex-m4-proxy-full.log`. The separate runtime
checks above also pass. Actual browser-through-proxy TLS/login/cache acceptance remains an
operator deployment check; the router test does not claim it. This batch changes tests/docs only.

## 2026-11-27 — Canvas state transfer and redraw (0.25.4)

Addresses #183 item 3's browser handoff. A versioned presentation model wakes egui when state
changes, including nested preferences and Start-recovery flags. WebAssembly parses JSON only
when that version changes; artwork bytes travel through a separate versioned channel and are
retained across unrelated updates. Account changes clear both channels. The former unconditional
50 ms repaint is removed; input, animations, state changes and unfinished artwork settling wake
the canvas explicitly. This does not cache path meshes or change planning/cutting authority.

The transport regression covers nested updates, stable idle versions, image separation and
private-state clearing. The real browser exercised upload/font recovery, decisions, touch/keyboard
inspection, zoom/pan, resize/Undo, retained-mat cuts, reload/Stop and narrow-screen controls.
Its 10-second idle check measured **20 state transfers, 40 frames, zero image retransfers** and
10 snapshot reads. This is workstation browser evidence, not a Pi/phone drag-FPS claim.

Fmt, native/wasm Clippy, **524 Rust tests with desktop assets**, locked build, dependency audit
and desktop plus compact-layout browser checks passed. Log: `/tmp/codex-m4-canvas-full.log`; authored captures:
`/tmp/cutcraft-desktop-check.zfDFzl` (Overlay inspected). Remaining artwork scheduling and
cut-feedback findings are still open; no hardware used.

## 2026-11-27 — Uniform cut-line colour (0.25.5)

Developer decision #187–188 replaces source-coloured strokes with the Overlay magenta in
Side by side and Cut Preview too. The white-line underlay is removed: it looked like two paths
although the geometry contained one. Orange highlights and thin grey excluded-row inspection
remain, as do the row's original-colour swatch and execution-progress colours. VIEW-01 and
intentional difference A19 record the change from 1.0.5.

The real egui shape regression covers **48 combinations** of three views, two themes, white/colour
sources and included/highlighted/excluded inspection. Each produces exactly one expected contour,
without a halo. The browser creates its own white SVG and captures all six view/theme pairs;
`white-contour-side-by-side-dark.png` and `white-contour-mat-light.png` were inspected.
Fmt, native/wasm Clippy, **524 workspace tests with desktop assets**, locked build, dependency
audit and the full desktop simulator workflow pass. Evidence: `/tmp/codex-m4-magenta-full.log`
and `/tmp/cutcraft-desktop-check.eHuOsG`. No hardware used.

## 2026-12-01 — Private history diagnostics (0.25.6)

Addresses #177's history finding. Browser/MCP cut history now derives its explanation from the
recorded outcome rather than publishing truncated raw driver/storage errors. The private journal
retains the original diagnostic. The regression first reproduced a path-bearing error in history
(`/tmp/codex-m4-history-red.log`), then verifies that the public result retains its Interrupted
status and useful guidance without paths, credential-like text or protocol bytes.

Fmt, native/wasm Clippy, **524 Rust tests with desktop assets**, locked build and audit passed.
All **22 authored browser fixtures** completed open/answer/Undo/Redo/Save; cases with a 1.0.5
observation match it (the additional mountain-badge fixture has no reference observation).
The uncertain-Start, reload/retry/Stop, save-conflict and account-isolation browser checks passed.
Their click helper now waits for the extended busy state before ordinary actions, like the main
browser suite; Stop remains independent. Evidence: `/tmp/codex-m4-history-full.log`,
`/tmp/cutcraft-fixture-check.DIHKK3`, `/tmp/codex-m4-history-uncertainty.log`,
`/tmp/cutcraft-uncertainty-check.TqFF5o`. No hardware used.

New review #192 confirms the correctness of 0.25.3–0.25.4 and requests cheaper raw-model
serialization, unchanged-value suppression and coalesced repaint. The prepared follow-up also
limits artwork debounce to actual gestures. New developer findings #194–195 take priority:
whole-art aspect/viewport ownership and shared-session render livelock, plus bounded response
lifetimes. Those rendering fixes are not included in this history commit.

## 2026-12-01 — Tall artwork and concurrent viewers (0.25.7)

The fallback preview now scales width and height together. Opening a new source clears its
predecessor before the canvas can request a viewport. Two viewers can request different picture
regions from the same project and receive both PNGs. Each browser discards its obsolete viewport
and backs off failed requests. The server bounds rendering admission and releases stalled preview
response buffers after 30 seconds, including when a transport never polls the body again.

The two-viewer test reproduced HTTP 409 before the change and now receives two distinct PNGs.
Tests cover the tall fallback, the viewport race and an unread or partially read response. All 526
workspace tests, native and wasm Clippy, the locked build and the dependency audit pass.
The SSH dependency uses curve25519-dalek 5.1.0. The project's advisory exception documents the
remaining 4.1.3 dependency used for X25519 on stable Rust. Evidence is in
`/tmp/codex-m4-render-final.log` and `/tmp/codex-m4-render-last.log`.

## 2026-12-01 — Idle canvas and viewport requests (0.25.8)

Unchanged poll results no longer wake the canvas. State serialization uses the raw browser model,
and changes observed in the same animation frame share a repaint. Layout or artwork changes
request the new region immediately. Pointer pan and wheel/pinch zoom still debounce the region.
Native artwork tests and JS transport regressions cover both behaviors, including account clearing.
The workspace checks are recorded in /tmp/codex-m4-canvas-followup-full.log.

### Preset editors and clean packaging (0.25.8–0.25.9)

A clean checkout of a1ecc91 built the bundled desktop and server with the locked dependencies and reported version 0.25.8. The 0.25.9 mat editor exposes physical edge margins and named rulers. Material editing exposes blade, speed and force sliders and pass choices. The transport regression covers a timer tick arriving during an unfinished project read. Chromium passed the font upload, download and replacement workflow on the revised polling path.

### Cut request feedback (0.25.10)

The shared cutter view exposes a requested pause before the driver reaches a checkpoint. The panel acknowledges preparing, loading, starting, pausing and resuming, and keeps a red Stop control while waiting for confirmation. A used mat calls for inspection. A core test exercises pause, resume and stop before any driver progress update. The 0.25.9 Chromium workflow completed, including consecutive practice cuts, touch, keyboard, responsive overflow and idle polling.


### Final desktop candidate (0.25.15)

- The unresolved two-page PDF has visible first-page artwork in Chromium. Switching views with Ctrl+1/2/3 leaves its page choice pending. The worker regression checks rendered pixels as well as the unchanged session.
- Planning exposes the exact preparation key. A deterministic service test cancels it while the worker is computing and proves a late successful response cannot publish a cut copy. Region rendering is private to its viewer and has no preparation-cancel button.
- The simulator browser covers active reload, two tests followed by a design cut, Esc Stop from a dialog, durable history and unchanged idle canvas. The fixture suite also checks library search, reopen and protocol geometry for all 22 files.
- Readiness and cutter selection remain at the top of the panel. Unresolved issue cards initially expose their answer buttons. The Info cards and resolved notes start collapsed, as specified in PANEL-01.
