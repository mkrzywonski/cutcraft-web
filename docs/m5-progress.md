# M5 progress: one egui app on every screen

Claude builds M5 on `claude/m5` (developer, 2026-12-01). It starts from the final M4 commit `20e7515`.

## Decisions

- **#189:** the phone layout is an arrangement of the existing egui app. It is not a separate JavaScript front end.
- **#215:** the window's size chooses the arrangement: phone below 600 CSS px wide or 480 tall, desktop otherwise. There is no pointer test, it switches live, and a 20 px margin stops flicker.
- **#216:** discard the cameo-pi UI and use egui for every screen. cameo-pi was an unreleased experiment; nothing is kept to support it (developer, 2026-12-02). The `/station` pages are rebuilt in egui and then removed, together with cameo-pi's separate cut flow. The server's HTTP and MCP actions stay; only the UI moves.
- **#202:** touch and Apple Pencil acceptance, including the desktop layout on iPad, belong to M5.

## Done

- **0.26.0:** the phone arrangement on top of M4.
  - One full-screen view at a time (Artwork, Cut lines, Overlay, Preview, Controls), with thumb-sized tabs.
  - Menu holds the desktop menus. A large red Stop shows while a cut runs.
  - Tapping a field opens the iOS keyboard.
- **0.26.1:** the window-size rule (#215). `/` always opens the workspace.
- **0.27.1:** a sideways phone's Cut Preview gets about twice the height; the 360 px top bar fits; the Preview key is drawn.
- **0.30.0:** print and cut: Print and cut setting (on when marks are found), issues, mark search before the cut, Practice Cameo simulation (developer, 2026-12-06). Untested on the real Cameo.
- **0.30.1:** print and cut unticks Mirrored (the household vinyl preset mirrors, which blocked the first real cut); separate resized/rotated/mirrored issues.
- **0.29.2:** Info is filtered the same way (developer, 2026-12-06).
- **0.29.1:** questions and problems about unticked rows are set aside; the template no longer asks for a style review (developer, 2026-12-06).
- **0.29.0:** print-and-cut template download (File menu and MCP `registration_template`) (developer, 2026-12-06).
- **0.28.5:** the File menu in two labelled sections, Library and This device, with names that say where (developer, 2026-12-03).
- **0.28.4:** the rotate handle turns the design live with its angle shown; Rotation and Turn 90° are under Artwork size and keep the centre (developer, 2026-12-03).
- **0.28.3:** the phone cut screen is one view (mat on top, steps under or beside); the Preview key wraps (developer, 2026-12-03).
- **0.28.2:** job upload removed; a backup holding projects saved in the app restores.
- **0.28.1:** CutCraft-Web names throughout; a cameo-pi (schema 1) backup folder is refused.
- **0.28.0:** pairing, the `station_*` commands, `cut_send`, `cut_confirm_fresh`, `device: remote`,
  Adjust and the catalog sync are removed, with `crates/station`.
- **0.27.0:** the Library, Cutters and Settings screens in egui (#216), with the first-user setup,
  users, AI keys and the library backup. `/station`, its pages, its script and its browser
  check are removed; `/` redirects to `/desktop`. Not carried over: queueing a library project
  straight onto a cutter, cameo-pi's Adjust and material-drift notes, the device-name cookie,
  and programs asking to pair (all cameo-pi only).

## What `/station` did, and its egui home

Done in 0.27.0: every item below is in egui, in both arrangements, and `/station` is removed. The endpoints are the server's existing ones.

| `/station` today | Endpoints | egui screen |
|---|---|---|
| **Library:** folders with a breadcrumb, search all jobs, sort (newest, name, times cut), new/rename/move/delete folder (empty only), open a job | `library`, `library/folders`, `…/rename`, `…/move`, `library/search` | **Library** screen. It replaces and extends "Open from library…". |
| **Job page:** thumbnail, name and notes, versions/history with thumbnails, move to another folder, delete, download (project, original, cut lines SVG) | `jobs/:id`, `jobs/:id/move`, `jobs/:id/revisions/:r(/thumb, /geometry)` | **Library** item details |
| **Recently deleted:** 30 days, thumbnails, restore, delete permanently | `deleted`, `deleted/:id(/restore, /thumb)` | **Library**, Recently deleted |
| **Cutters:** each cutter's status, queue (up next), last cut, history, practice virtual mat, "Done with this cutter" | `state`, `cutters/:id/queue`, `cutters/:id/*`, `events` | **Cutters** screen. Cut history already exists in egui. |
| **cameo-pi's own cut flow:** Adjust (size and place, material, weeding), load the material, "Mat loaded: check, then cut", start | `jobs/:id/adjust(/preview)`, `cutters/:id/start` | **Removed.** Cutting happens only in the egui Cut and Test Cut screens. A queued job opens in the workspace. |
| **Account:** log in, log out, change password | `login`, `logout`, `me`, `me/password` | Already in egui (login and change password), plus a **Settings → Account** page |
| **First-run setup:** "Add the first user", keep keys | `users/first` | egui first-run screen |
| **Users (admin):** add, reset password, make admin/user, remove | `users`, `users/:id` | **Settings → Users** |
| **Backups (admin):** status, destination (SFTP to Linux, Mac, Windows or NAS), identity key, encryption, test, run, restore and apply | `backup`, `backup/*` | **Settings → Backups** |
| **AI tools:** named keys (make, copy once, remove), programs asking to connect (allow or deny, with a code check), approved programs | `keys`, `keys/:id`, `pair/waiting`, `pair/decide` | **Settings → AI tools.** The desktop's "AI connection…" help stays. |
| **This device's name, About** | `me`, `state` | **Settings → General** |
| **Catalog sync** (CutCraft desktop's material catalog) | `catalog` | Not a UI item. Check whether anything still needs it before removing. |

## Plan, in order

1. **Phone screens fit:**
   - ~~landscape Preview~~ and ~~the top bar at 360 px~~ (0.27.1);
   - dialogs and editors at phone width;
   - ~~the panel's cutter picker shows names~~ (fixed in M4).
2. ~~Settings in egui~~ (0.27.0).
3. ~~Library in egui~~ (0.27.0).
4. ~~Cutters in egui~~ (0.27.0).
5. **Remove what only served cameo-pi** (the `/station` pages are gone in 0.27.0) (developer, 2026-12-02: it was an unreleased experiment;
   carry nothing for it):
   - ~~the `/station` pages~~ (0.27.0);
   - ~~Adjust, `catalog`, pairing, `crates/station`, the registry's `station_*`, `cut_send`,
     `cut_confirm_fresh` and `device: remote`~~ (0.28.0). No MCP client used pairing; AI tools
     use keys made in Settings;
   - ~~user-visible "cameo-pi" text; the package `cameo-pi` is now `cutcraft-web`, and the crate
     `cameo-pi-core` is `cutcraft-web-core` in `crates/core`; backup schema 1~~ (0.28.1).
     Schema 2 stays: it is what the server writes until §20's schema 3;
   - ~~`job_send` and `POST /api/v1/jobs`, the desktop app's way to send a job to a Pi~~
     (0.28.2; developer, 2026-12-02: nothing that let the desktop app send jobs to the Pi is
     supported). Tests and checks now make projects the way Save does;
   - **with schema 3:** the backup's marker file and format are still named
     `cameo-pi-backup(.json)`. Renaming them changes the on-disk format, so it belongs with §20's
     schema 3.
6. **Touch and Pencil** (#202):
   - drag on the mat, pinch and pan for inspection;
   - row inspection without hover;
   - the desktop arrangement on iPad.
7. **Print and cut** (developer, 2026-12-06: inside M5; design in `docs/print-and-cut.md`):
   - ~~template download for a standard or custom sheet size~~ (0.29.0);
   - **early test on the real Cameo**, with the developer present: print a template and make the
     Cameo search for its marks (`TB123`), to confirm the commands on this machine;
   - recognise the marks in an opened design: never cut them; read the page and mark positions;
   - the Cut screen for a printed sheet: load it at the mat's top-left, search for the marks, then
     cut relative to them, with a clear message when they aren't found;
   - the Practice Cameo simulates the search, including a small skew;
   - cut lines come from the existing colour or layer choice; nothing is cut when there are none.
   - ~~questions, problems and Info notes about rows that aren't cut are set aside~~ (0.29.1, 0.29.2);
   - ~~a printed sheet isn't vinyl; mark recognition; mark search; Practice Cameo~~ (0.30.0);
   - **real-Cameo test** of the mark search, the developer present, a pen loaded;
   - in Print and cut, the design can still be dragged on the preview; the cut ignores it. Hide
     the handles;
   - **layer names:** What to cut by Layer shows the template's layers as `source/1`, `source/2`,
     `source/3` instead of their names (Artwork, Cut lines, Registration marks). Read layer names
     from `inkscape:label`, Illustrator's `data-name` or the group's id (found 2026-12-06 with the
     animal sticker sheet).
8. **Parity and acceptance:**
   - every user-facing registry command is reachable from both arrangements (spec §9.3 parity test);
   - mobile-design MP01–MP14 in Chromium;
   - Safari/iOS and real-device checks with the developer.

## Small fixes to batch

- **Start-up without WebAssembly** (developer, 2026-12-03, LibreWolf with its JIT switched off):
  the page says "WebAssembly is not defined". Check `typeof WebAssembly` before loading and say
  that the browser has WebAssembly or its JIT turned off, and how to turn it on.

- **`desktop-uncertainty-check` fails** (found 2026-12-03, already failing at 0.28.4): after
  Alex's first save, typing 12 into Force never reaches the server ("Alex edits"). Find whether the
  check or the field is at fault.
- **Flaky browser-check step:** "Tab reaches width and commits a fractional inch in the mat
  editor" fails about one run in three (seen three times on 2026-12-03 and 2026-12-06), then
  passes on rerun. Make the step wait for the field instead of a fixed time.
- **Issue count while outside the cutting area:** the panel's status line says "0 issue(s) to
  resolve before cutting" in red while Issues shows "Outside the cutting area".

## Testing notes

- **Chromium emulation with `deviceScaleFactor` above 1** reports `devicePixelContentBoxSize` in CSS pixels, so egui lays out at half the real width and everything looks twice as big. Test layouts at scale factor 1. Real devices report it correctly.
