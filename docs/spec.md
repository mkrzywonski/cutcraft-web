# CutCraft-Web specification

Status: **version 2.1** (2026-11-13; version 2 design proposal 2026-10-28). This revision recovers the detailed
CutCraft contract before UI implementation continues. Architecture and security decisions from
version 1 remain; detailed behaviour is now specified rather than delegated to a missing document.
This is a requirement set, not a claim that every milestone is implemented or accepted.

**Read this specification together with its normative companion:**
[CutCraft behaviour carried into the web application](cutcraft-ui.md). Its stable requirement IDs
cover import/preparation, all menus/panels/dialogs, placement, materials/mats, cutting and help.
The [intentional differences register](layout-exceptions.md) is also normative; proposed decisions
are not approved exceptions until the developer agrees. [§23](#23-port-decisions-and-open-measurements) records the two
port decisions confirmed by the developer.

**Design provenance and acceptance:**
- [Original-spec coverage and contradictions](design-audit/source-map.md).
- [Every commit through 1.0.5](design-audit/history.md): 162 commits, including merges.
- [Authored examples and required regression workflows](design-audit/acceptance.md).
- [M1–M3 conformance review](design-audit/m3-review.md) and
  [requirement-by-requirement code matrix](design-audit/m3-conformance.md).

**Reference:** CutCraft **1.0.5**, full commit
`39654a9465ecdef7478703ee586276304dbc29c6`, before cameo-pi integration. The imported backend may
contain later station/safety improvements; those do not redefine the UI reference. The final
reference workflow wins over superseded earlier sketches. This document's web authority,
shared-session and frozen-cut rules override native filesystem/process assumptions only where
explicitly recorded. Missing or broken features cannot be excused as browser limitations without
a listed, approved difference. Unimplemented original requirements are identified in the audit,
not quietly dropped. Implementation remains paused for this design review.

## 1. Purpose

CutCraft-Web is the one product: [CutCraft](https://github.com/mkrzywonski/cutcraft) made into a
self-hosted web service. One small home server with the Silhouette Cameo plugged in does everything
the desktop app did, and adds a shared library, several users, backups and cutting from any device.
People use it from a browser on whatever device is at hand, with the same capabilities on each:
- **On a computer or a large tablet:** the desktop layout, following CutCraft's UI.
- **On a phone:** the compact layout, the same egui app arranged for a phone.

**Why:** a desktop app has to be packaged, signed and supported on every platform. On macOS that
means a universal `.app` and Gatekeeper. On Windows it also means a USB driver for the Cameo. A
browser needs none of that, and the Cameo plugs into the server instead of a laptop.

**The tests for every feature:**
- **On a computer:** is it as good as the CutCraft desktop app?
- **On a phone:** could a non-technical user, standing at the cutter with only a phone, do it
  without calling for help?

## 2. Decisions

From the developer, 2026-10-26:

1. **One product: CutCraft-Web.**
   - **The CutCraft desktop app is retired.** It is not developed or shipped further.
   - **cameo-pi was an unreleased experiment.** It never went into production, and nothing
     supports it: no compatibility, migration, pairing or UI from it is carried forward. Its server
     code for the cutter service, the library, users and backups was imported because it works
     ([§5.2](#52-one-self-contained-workspace), [provenance](provenance.md)). Where this spec
     relies on that code's documented behaviour, it cites the
     [imported reference](reference/cameo-pi-spec.md) by section.
   - **The old repositories are now private,** and will be deleted when CutCraft-Web is done.
2. **Architecture B:** CutCraft's work runs on the server, and the browser is the screen. Running it
   inside the browser was set aside: it would lose live MCP for the open project and installed fonts
   in Safari.
3. **Two layouts, chosen by screen size, with the same capabilities**
   ([§9](#9-two-layouts-same-capabilities)).
   - **The desktop layout follows CutCraft.**
   - **The compact layout** is the same egui app arranged for a phone.
   - **Same capabilities:** anything that can be done on a computer can be done on a phone.
4. **"Project"** is the word for a library item, everywhere.
5. **Settings per project and per person, as appropriate** ([§8](#8-settings)). For example, the
   theme is per person and units are per project.
6. **The phone can start new projects.**
7. **One MCP address.**
8. **No Samba, and no network share.** Designs and fonts arrive by upload in the browser
   ([§10](#10-designs-fonts-and-files)).
9. **One address and one login,** and **one design session per person**. Draft 1 proposed both; no
   reviewer or developer objected.
10. **Hardware:** the target is a **Raspberry Pi 5 with 8 GB and an SSD**; the developer has one.
    x86-64 machines are supported as well: arm64 and amd64 are both built and tested.
11. **No history from the old repositories.** CutCraft-Web is a new repository that borrows their
    code, with a provenance file, not their revision history.

From the developer, 2026-11-13 (Zulip #159, approved #160):

12. **Fonts are shared by the household, like an operating system's fonts.** The library is a font
    archive as well as a design archive. There are no per-person font libraries
    ([§10](#10-designs-fonts-and-files)).

## 3. Users, hardware and browsers

- **Users:** the end user, a hobbyist making vinyl projects, not technical, who designs in
  Illustrator on an Intel MacBook. And the developer. Each has their own login.
- **Server:**

| Board | CPU | Notes |
|---|---|---|
| Raspberry Pi 5, 8 GB, SSD | 4× Cortex-A76, aarch64 | Built-in Wi-Fi. ~3–10 W. |
| ZimaBoard 2, 8 GB | Intel N150, x86-64 | Roughly 30–45% faster single-threaded than the Pi 5 (published benchmarks, to be measured). Ethernet only. Fanless; throttles under long multi-core load. ~7–21 W. |
| ZimaBoard 832 | Celeron N3450 | **Not suitable:** several times slower than a Pi 5. |

  Any always-on Debian machine (amd64 or arm64) with 8 GB also works. That's the route for Docker.
- **Cutter:** an original Silhouette Cameo over USB, driven by the cutter service
  ([§14](#14-cutting)). Several cutters can be plugged in at once.
- **Browsers that must work:**

| Device | Browser | Layout |
|---|---|---|
| The end user's Intel MacBook | Safari, and Chrome | Desktop |
| Linux, Windows and Mac computers | Firefox, Chrome, Edge, Safari | Desktop |
| iPhone | Safari | Compact |
| Android phone | Chrome | Compact |
| iPad, full screen (portrait or landscape) | Safari | Desktop, touch and Pencil |
| iPad in a narrow Split View or Slide Over window | Safari | Compact |

- **What the desktop layout needs:** WebGPU, falling back to WebGL2 where it's missing, as
  VectorCraft's web build does. WebGPU needs a secure context, which the server's HTTPS provides.
  WebGL2 is in Safari 15 and later; the end user's macOS version is to be confirmed.

## 4. Words the user sees

| Word | Means |
|---|---|
| **Design** | The artwork as drawn: an SVG, PDF or Illustrator file, uploaded. |
| **Project** | A design with how it's cut: decisions, what to cut, material, mat, placement. A library item. |
| **Sheet** | The piece of material loaded and cut now. |
| **Library** | Every project, in folders, with notes and cut history. |
| **Cutter** | One Cameo plugged into the server, under its name. |
| **Material**, **Mat** | As in CutCraft. |
| **Make cut-ready**, **Test cut**, **Cut preview** | As in CutCraft. |
| **Load the mat** | Fresh loading unless the safe retained-load context (§23 Q2) permits reuse. |
| **User**, **Admin** | A person with a login; an admin also manages users, backups and AI keys. |

Avoid "job", "server", "session", "endpoint", "token", "WebAssembly", "worker" and "revision" in the
interface. Only the label changes: the library's storage format can stay as it is
([§16](#16-the-library)).

## 5. Architecture

```text
Computer browser ── desktop layout (wasm) ──┐
Phone browser ───── compact layout (HTML) ──┼── HTTPS + WebSocket ── cutcraft-web (one address, one login)
AI tool ─────────── MCP ────────────────────┘                          │
                                                                       ├── front: logins, authority, browser API, MCP, static files
                                                                       ├── library, users, backups
                                                                       ├── cutter service ── USB ── Cameo(s)
                                                                       └── preparation workers, one per loaded session
                                                                           (CutCraft's controller with the VectorCraft engine)
```

- **One installed program, one address, one login.**
- **The front** owns HTTPS, logins, the authority policy ([§6](#6-who-may-do-what)), the browser
  API ([§13](#13-between-browser-and-server)), MCP, the library, users and backups.
- **The cutter service** owns the cutters, with one worker per cutter: turns, the queue, the
  fresh-mat rule with the §23 Q2 reuse exception, Start, Pause and Stop. It is small and never parses a design.
- **Each person's design session runs in a preparation worker:** a child process running
  CutCraft's controller. This was the developer's leaning, and both reviewers agreed: a thread can't
  be capped in memory or stopped without risking the whole program. The front and the cutter
  service may share one process. It does the opening, Make cut-ready, planning and rendering. That isolates
  the risky part from the cutter service ([§18](#18-resources-and-isolation)):
  - **Malformed files and very large designs** stay inside that one worker.
  - **Memory per worker is limited.**
  - **A crash** loses at most the changes since that session's last draft checkpoint
    ([§7](#7-sessions)), never a cut.

  Milestone 0 measures what the processes cost (start-up, memory), and §18's tests confirm the
  isolation.
- **CutCraft's command registry is the one validated path for preparing.** It is about 80
  commands (`design.open`, `prepare.decide`, `sheet.place`, `view.show`…), each with a params
  schema, a read or edit class, and availability (`crates/control/src/commands.rs`). The window, MCP
  and both layouts use the same registry. No second action enum is made.
- **The cutter service is the one authority for cutting.** Cuts arrive as frozen copies of a
  project ([§14](#14-cutting)).

### 5.1 Crates

| Crate | Origin | Role |
|---|---|---|
| `cutcraft-job`, `cutcraft-path`, `cutcraft-device`, `cutcraft-sim` | CutCraft | Projects, planning, the Cameo driver, the Simulated Cameo. |
| `cutcraft-import`, `cutcraft-control` | CutCraft | Opening, Make cut-ready, the command registry. They run in the preparation workers only. |
| `cutcraft-web-core` | cameo-pi | The library, the cutter workers, validation, the library backup. |
| `cutcraft-web-protocol` (new) | — | The browser-safe contract ([§13](#13-between-browser-and-server)). Builds for wasm. |
| `cutcraft-ui` (new) | CutCraft's desktop app | The desktop layout's egui code, behind the protocol. Builds for wasm. |
| `cutcraft-web` (new) | cameo-pi's server and new code | The program: front, cutter service, workers, MCP, and the web assets for the egui app. |

VectorCraft stays an external dependency, pinned to a full commit, as CutCraft pins it now.

### 5.2 One self-contained workspace

- **Import the code, not the history** (decided). The crates above come in at recorded origin
  commits, with a `docs/provenance.md` listing each one's origin repository, commit and licence (both
  are MIT or Apache-2.0).
  - **What's left out:** history, local artefacts and anything private (the privacy rules in
    `AGENTS.md`).
- **What else comes in:** the tests that matter, including the protocol, cutter, remote Start/Stop
  and backup regressions, and the browser checks.
- **Acceptance:** a fresh public checkout builds and passes the four cargo checks with no
  credentials for either old repository, including every `Cargo.lock` source.
- **The CutCraft desktop app is kept only as a test harness:** the same UI over a local backend, for
  parity tests ([§22](#22-testing)). It is not shipped.

## 6. Who may do what

The old desktop commands assume one person's whole filesystem. On a household server they must not
let one person, or their AI key, reach another person's work or the server's secrets.

- **The principal:** every request is identified once, as the signed-in person, an AI key, or the
  open-mode household. The browser session, its WebSocket and that person's MCP key are bound to
  that person.
- **The authority policy** is enforced on the server, for every command and route:
  - **Each command has a class:** read, edit, cut or admin. Admin commands (backup setup, users
    and keys) are web-only.
  - **Owned identifiers, never paths.** Browser and MCP requests name files by identifiers the
    server issued: designs, fonts, drafts, library projects, exports. The adapter resolves an
    identifier only inside the person's own area, or the shared library, refusing traversal and
    symlinks. Linked resources inside a design (images, fonts referenced by path) are refused or
    resolved only within the upload.
  - **The same checks** cover images, geometry, downloads and WebSocket subscriptions.
- **Areas:**
  - **Each person's own:** designs, drafts and settings. No one else can read it.
  - **Shared by the household:** the project library, its fonts, and the material/mat lists. Every
    user can change them, with no admin check; saved projects retain their own setting snapshots.
- **Open mode** (no users yet): one household principal. When the first admin is
  created, the household's area becomes theirs.
- **Cutting keeps the actor.** A worker reaches the cutter service as its person, with a per-person
  internal credential, so the queue, history and audit name who cut. There is no shared
  administrator key.

## 7. Sessions

- **One design session per person.**
  - **What it holds:** the project open now, its Undo history, and the desktop screen
    ([§8](#8-settings)).
  - **Who drives it:** every device and AI key of that person, so work moves from the laptop to the
    phone with nothing lost.
  - **Each person has their own,** so two people can prepare different projects at once.
- **Every change** is a registry command carrying:
  - **an idempotency key,**
  - **the session's incarnation:** a fresh id each time a worker loads the session, so a command
    meant for an earlier load can't match the same revision in a fresh one,
  - **the revision it was made against.**

  The worker processes it atomically:
  - **A key already accepted** returns its recorded result, before any stale-revision check.
  - **The same key with a different body** is refused.
  - **An unsure device** asks for the key's result after reconnecting, instead of sending again.
- **Opening another project** replaces the session's project for every device. If the current one has
  unsaved changes, the person is told on that device first, and the previous project stays as a
  draft that can be reopened. Other devices see the new project, with a note saying where it was
  opened.
- **Undo** is the latest change to the shared project, whoever made it, labelled with where it came
  from ("on the phone", "by the AI tool"). There's no selective undo.
- **Drafts:**
  - **When:** the open project is written to its draft 5 seconds after the last change, at least
    every 30 seconds while changes keep coming (both provisional), when the session unloads, and
    when the program stops.
  - **The durability point:** each draft write. After a crash or power cut, the session comes back
    as of its last draft, which can be several changes behind.
- **Command results agree with the draft.** A command's recorded result is made durable with the
  draft checkpoint that contains it, not before.
  - **After a recovery,** looking up a key gives one of three answers: *applied* (its change is in
    the recovered project), *refused* (with the recorded reason), or *not applied* (lost with the
    changes after the last checkpoint). The device can then repeat it.
  - **Never wrong:** a lookup never reports success for a change the recovered project doesn't
    contain.
  - **Free to choose:** the storage (a journal, checkpoints or both) is the implementation's,
    within this rule.
- **Unloading:** a session idle for an hour (provisional) is written to its draft and unloaded, then
  reloaded on the next visit. At the memory cap ([§18](#18-resources-and-isolation)), the
  longest-idle session unloads first. If none can unload, opening a design waits and says so.

## 8. Settings

Each setting lives where it belongs:

| Where | Settings | Stored |
|---|---|---|
| **Per project** | Units, snap and its step, the decisions, what to cut, material, mat, placement, the test-cut spot. | In the project (`.cutcraft`). A saved project keeps its material, so editing a material list never changes saved projects. |
| **Per person** | Theme, interface font size, the desktop panel arrangement, the units, material and mat a new project starts with. | In their area, backed up. |
| **Global** | Material and mat lists (developer decision, 2026-10-27). Installed fonts (developer decision, 2026-11-13). | One household catalog and the library's fonts, backed up. The catalog is used by library Adjust. |
| **Per device** | Zoom and pan, which panel groups are folded, compact-layout presentation preferences. | In that browser only. |
| **Per session** | The desktop layout's screen (Side by side, Overlay, Cut preview, cut screen), set by `view.show`. It is shared by the person's desktop layouts and MCP, as one window is today. | In the session. |

- **Global lists, changed safely:** read the latest catalog under a lock before editing it;
  concurrent edits must not erase each other. Refresh every open session after changes.
- **The compact layout never calls `view.show`.** Its screens are pages, so opening the cut page on
  the phone leaves the laptop on Cut preview.
- **What changes from CutCraft:** units and snap move from the app settings into the project; a new
  project takes the person's default. The controller change happens at import ([§5.2](#52-one-self-contained-workspace)).

## 9. Two layouts, same capabilities

### 9.1 Choosing the layout

- **One address. The window's size chooses the layout, not the device** (developer decision,
  Zulip decisions #215, replacing the earlier 1024/768 rule):
  - **Compact:** narrower than 600 CSS pixels or shorter than 480. These are Android/Material 3's
    compact width and compact height. They cover phones held either way, and narrow Split View
    windows on an iPad.
  - **Desktop:** everything else, including every full-screen iPad.
  - **Pointer type doesn't choose the layout.** An iPad with a Pencil or a trackpad, or a touch
    laptop, reports it unreliably. It may enlarge touch targets within a layout.
- **The layout follows the window live.** Turning the device or resizing the window switches it.
  A window keeps its current layout until it is 20 CSS pixels past the threshold, so dragging an
  edge near 600 doesn't flicker. Stop stays visible in both layouts, so a switch during a cut
  never hides it.
- **No layout preference is stored,** and there is no Phone item in the desktop View menu
  (developer decision, Zulip #118).
- **Switching loses nothing:** the work is in the session.

### 9.2 Desktop layout: follows CutCraft

- **CutCraft's UI, compiled to WebAssembly, not rewritten:** its menu bar, toolbar, views (Side by
  side, Overlay, Cut preview), right panel and cut screen. It follows [the detailed reference contract](cutcraft-ui.md), with
  [explicit adaptations](layout-exceptions.md). This is feature-for-feature and control-for-control
  fidelity to 1.0.5, including the later fixes and preferences, not merely a visual inspiration.
- **What differs from the desktop app:**
  - **Open:** the browser's file picker, a drop onto the window, the person's uploaded designs, or
    the library.
  - **Save** writes to the library ([§16](#16-the-library)); **Download** saves a `.cutcraft` copy.
  - **Update from Design:** upload the newer file ([§10](#10-designs-fonts-and-files)).
  - **Browser shortcuts:** ones the browser keeps for itself (⌘W, ⌘Q, ⌘N) have menu items instead.
  - **The cutter picker** lists the server's cutters.
- **Drawing** is local ([§12](#12-drawing-in-the-browser)).
- **Touch:** the desktop layout on an iPad works with fingers and Apple Pencil, as VectorCraft's web
  build does.

### 9.3 Compact layout: the phone's own UI

**One egui app on every screen** (developer decisions #189 and #216):
- **The compact layout** is the desktop's own egui app, arranged for a small window. It shows one
  full-screen view at a time, chosen with thumb-sized tabs. Menu fills the
  screen with collapsible cards named for tasks, holding every desktop menu item that isn't already
  on the top bar or the tabs (developer, 2026-12-29). One card is open at a time. The tabs
  stay along the bottom on every screen, the menu included, and tapping one leaves the menu, the
  Library, Cutters or Settings for that view (developer, 2026-12-30). A large Stop is always visible while a cut
  runs, over the menu too. Artwork, Cut lines and Overlay zoom with a pinch, and a double tap fits
  the artwork to the view, so the menu has no zoom items (developer, 2026-12-29). The window's size chooses the
  arrangement ([§9.1](#91-choosing-the-layout)).
- **No separate phone pages.** cameo-pi's HTML pages (`/station`) are retired, together with their
  own cut flow. Library management, cutters and queue, and settings (account, users, backups, AI
  tools) become egui screens used by both layouts.
- The [M5 mobile design guide](mobile-design.md) gives the detailed phone presentation and
  acceptance scenarios. Where it assumes separate HTML pages, these decisions replace it.

**The same capabilities as the desktop layout, presented for a phone:**

| Capability | On the phone |
|---|---|
| Library | The egui Library screen: folders, search, sort, move, rename, Recently deleted, notes, history. Fonts: list, Upload, Download, Remove. |
| Open and new projects | Upload a design (from the phone's files or photos), or open an uploaded design or a library project. |
| Make cut-ready | Its report, and its questions as choice screens with *Show me*, which zooms to the objects concerned. |
| Comparing | One view at a time, chosen with tabs: artwork, cut lines, overlay. This replaces side by side, which doesn't fit a phone. |
| What to cut | The colours or layers as a ticked list. |
| Material and mat | Choose, adjust (blade, force, speed, passes, mirror, overcut), save; the material and mat lists. |
| Cut preview and placement | The mat, with touch dragging of the design, media and test-cut spot, explicit resize handles, typed positions and sizes, Fit, snap. Inspection gestures must not silently resize physical artwork; see the M5 guide. |
| Cutting | The egui Cut and Test Cut screens: cutter choice, queue, Load the mat, Start, Pause, Stop, the live cut viewer. The egui Cutters screen shows every cutter's status, queue and history. |
| Undo and Redo | The shared history ([§7](#7-sessions)). |
| Save, Save As, Download, Update from Design | As on the desktop. |
| Settings | The egui Settings screen: the person's settings, users, backups (admin), AI keys. |

- **Same capabilities is a rule, checked by a test.** Every user-facing registry command must be
  reachable from both layouts, or be listed in `docs/layout-exceptions.md` with the developer's
  agreement ([§22](#22-testing)). That list now records the proposed adaptations and inherited exclusions; new exclusions need
  the developer's agreement. An unfinished implementation is not an exception.
  - **Window-specific mechanics** do not require identical compact navigation: `view.show`,
    `view.inspect`, `view.capture`, `help.show`, `settings.mcp`. Their underlying capabilities
    are not exempt: help, AI settings, previews and inspection remain reachable. Browser capture
    must identify a real attached client or say unavailable (AUTO-02).
- **Presentation may differ, the outcome may not.** The phone may reach a result in more steps, or
  with a different control, but it reaches the same result through the same commands.

### 9.4 Rules that keep two layouts honest

1. **Every feature is a registry command first.** That's already the rule because of MCP. A layout
   is only a view.
2. **Both layouts show the same truth.** Neither keeps its own copy of the project, a cutter or the
   queue.
3. **The parity test** ([§9.3](#93-compact-layout-the-phones-own-ui)) and the browser checks run for
   both layouts.

### 9.5 Reference completion gate

The complete menu/toolbar/panel/dialog inventory, availability rules, keyboard/touch alternatives
and visual requirements are in [UI/VIEW/PANEL/MAT/CUT](cutcraft-ui.md). Every supported reference
capability needs a demonstrated user route; a painted button, a backend test or a declaration of
registry parity is insufficient. M4 evidence compares the same authored fixture in reference 1.0.5
and the browser: all three views, source alignment, every group/editor, Help and all simulated
cutting states. Also exercise failure, reload, another tab and another person.

Preserve the reference's simple workflow: no material certification or wizard, one sheet,
editable settings with explicit preset saves, one toolbar Cut entry and one Test Cut entry.
First Save asks a library folder/name. All ten inspector groups are present in all design views.
Unsupported/later features are handled explicitly, never silently omitted.

## 10. Designs, fonts and files

- **Supported formats and import policies:** OPEN-01–10 and PREP-01–08 in
  [the detailed contract](cutcraft-ui.md). Picker, upload route, worker, help and MCP agree.
- **Designs arrive by upload:** the file picker or a drop. Each upload becomes a server-owned copy
  in the person's area, listed under their designs.
- **Update from Design:** uploading a newer version of a project's design keeps the project's
  decisions where they still apply, as CutCraft's Update from Design does today. There is no
  automatic watch of the person's own computer.
- **Fonts are shared by the household, like an operating system's fonts** (developer decision,
  2026-11-13). There are no per-person font libraries.
  - **Available fonts:** VectorCraft's bundled craft fonts, the fonts of the server's operating
    system (VectorCraft's normal system font scan), and fonts installed in the library. Make
    cut-ready's font check uses all of them, for everyone.
  - **The library is a font archive** as well as a design archive ([§16](#16-the-library)). Any
    signed-in person can upload, download, replace or remove an installed font; there is no admin
    check. Each font shows where it came from. Bundled fonts can't be removed.
  - **Download** lets a person install a font on their own computer, for example to change an old
    design in VectorCraft.
  - **A project's details list the fonts it uses,** each marked available (with Download) or "not
    on this server" (with Upload). A design that cuts from its saved letter shapes, such as one
    using Arial from another computer, can have its font added so it stays editable over time.
  - **A missing font** says which one, with "Upload a font" or the design guide's advice to save
    text as shapes.
  - **Every installed font is checked in a preparation worker first,** and never replaces an
    existing font without saying so ("Replace *name*").
  - **Embedded fonts stay with their design.** Nothing is installed automatically. Later, not in
    M4: an explicit "Install this font", offered only when the file contains a complete font whose
    licence allows installing, or when the person supplies the complete font.
  - **Saved projects keep their letter shapes, never complete fonts** (SAVE-02, OPEN-10). A project
    still cuts years later on a server that no longer has the font. CutCraft doesn't edit text, so
    it never needs the complete font, and `.cutcraft` downloads don't redistribute fonts.
- **Untrusted input:** every upload is checked before use: size, type, decoded picture size, page
  count ([§18](#18-resources-and-isolation)). It is opened only in a preparation worker.
- **Downloads:** a project as `.cutcraft` and its original design file. The menus offer only these
  two (developer, 2026-12-30); a library project's details also offer its cut lines as SVG. The Cut
  Preview, cutter file and cut plan remain exports for AI tools.
  VectorCraft can't open `.cutcraft` files, so downloading the original design is how an old
  project goes back to VectorCraft for changes. Installed fonts download from the library.

## 11. Saving

- **First Save is Save As:** without a chosen library project, ask folder/name; cancelling writes
  nothing. Subsequent saves use that project. Download is separate. Failures/refusals are visible
  and retain the unsaved draft. Detailed persistence/update rules are SAVE-01–03.

- **Save names its base:** the library revision the project was opened from, as well as the
  session's revision. If someone else saved that project since, Save offers **Reload** (their
  version) or **Save As** (a new project), and never overwrites silently.
- **Save As** makes a new library project in a chosen folder.
- **Saving keeps everything** the project needs to be opened again by anyone: its design, decisions,
  material, mat and placement ([§8](#8-settings)).

## 12. Drawing in the browser

The desktop draws cut lines as vectors every frame, from the in-memory project, and the artwork as a
picture of the visible region at the current zoom. The browser does the same:

- **The session snapshot is small:** readiness, the issue and info cards, the rows, the sheet's
  settings, the cutter's state, errors. It carries no geometry, no pixels and no server paths.
- **Geometry:** the browser keeps a copy of the prepared vectors (cut lines, the mat, the
  test-cut spot). It is fetched by an id that changes whenever they change, and drawn locally every
  frame.
- **Pictures:** the artwork for a region is fetched by everything that affects it: the design
  revision, the prepared revision, the region and the zoom step. While a new one is on its way, the
  browser keeps showing the previous picture, scaled. That fetch has its own target
  ([§19](#19-performance-and-milestone-0)).
- **Dragging** is local until it's dropped, then one command with millimetres and the revision it
  was made against: `sheet.place`, `sheet.piece` or `sheet.test_spot`. If another device or the AI
  tool changed the placement first, the last accepted command wins and the dropped piece settles
  where the new snapshot puts it. The desktop app's settling rule stays: a drop is held on screen
  until the new plan arrives, or two seconds pass.

## 13. Between browser and server

- **`cutcraft-web-protocol`** is the one browser-safe contract, shared by the server and the desktop
  layout's wasm. It contains:
  - **command requests** (id, params, key, incarnation, revision),
  - **results and refusals,**
  - **command availability,**
  - **the session snapshot,**
  - **geometry and picture references,**
  - **upload and download references.**

  It holds no controller types, paths, settings files or service details. The controller's
  registry stays the authority; the protocol carries its ids and params. Its version is checked on
  connecting.
- **Transport:**
  - **Commands:** `POST` requests.
  - **Snapshots:** pushed over a WebSocket at each new revision.
  - **Geometry, pictures, uploads and downloads:** plain HTTPS requests.
- **The compact layout** is the same egui app, arranged for a phone. It uses the same commands
  through the same front.
- **Stale results:** a snapshot, geometry or picture from an older revision never replaces a newer
  one.
- **Reconnecting:** the page reconnects, asks for the current snapshot, and looks up any command it's
  unsure of by its key ([§7](#7-sessions)). It never sends a change again blindly, and it never
  starts a cut by itself ([§14](#14-cutting)).
- **Serving the web shell,** as VectorCraft's web build is served:
  - **The wasm** goes as `application/wasm`, compressed with Brotli or gzip.
  - **Caching:** hashed wasm and JavaScript files are cached as immutable.
  - **WebGPU,** with the WebGL2 fallback.
  - **No `SharedArrayBuffer`,** so no COOP/COEP headers are needed.
  - **The size** is about 13 MB, about 5 MB compressed, for VectorCraft's own shell; CutCraft's is to
    be measured.
- **Security:**
  - **HTTPS** with the server's own certificate.
    An operator-managed LAN proxy may provide the browser-facing trusted certificate and forward
    HTTPS to the server, preserving Host, Origin, Secure cookies and unbuffered live streams.
    See [LAN reverse proxy](reverse-proxy.md). Certificate management remains outside the app;
    `--insecure-http` is not a production proxy mode.
  - **Login sessions,** with CSRF and Host checks.
  - **Passwords** with argon2.
  - **A strict Content Security Policy,** adding only `wasm-unsafe-eval` for the WebAssembly, with
    nothing fetched from the internet.

## 14. Cutting

- **Cutting:** turns, the queue, the fresh-mat rule, test cuts, live progress, Pause and Stop, and
  cut history, in both layouts. The cutter service's rules are in the [imported reference](reference/cameo-pi-spec.md),
  §8 and §9.
- **Navigation is separate from handoff:** toolbar/menu **Cut** only opens the cut screen and
  requires a current ready plan. It never prepares, queues or starts a cut. That screen's explicit
  **Cut / Cut again / Cut pattern** action creates the validated frozen copy for review/queueing;
  loading confirmation and **Start** are separate actions. Test Cut uses the same principle.
- **A frozen copy:** the handoff makes an immutable copy of the current sheet and its plan. The
  queue entry, loading screen and Start all name it; later preparation edits cannot change what
  executes. A new handoff is required to use new settings. CUT-01–09 supplies the reference
  controls, progress, Exit, test pattern, driver and safety regressions.
- **Repeat test cuts:** safe reuse of a loaded mat is allowed under the cutter-owned context
  and invalidation rules in §23 Q2. Each cut requires Start; otherwise the fresh-mat rule applies.
- **One authority:** for the actor, the turn, the mat generation, the action epoch and request keys,
  across both layouts and MCP.
- **Start and Stop survive everything:** a session unloading, a worker crashing, a reconnecting
  phone, a deleted history entry, a restart.
  - **The cutter service's own records** keep accepted requests, outstanding Stop intent and how
    each cut ended, separately from sessions and from the ordinary, deletable cut history.
  - **A reconnecting device** resumes watching; it never sends a new Start.
  - **CutCraft 1.4.1–1.4.2's remote-cutter rules carry over, and are reviewed again for the new
    structure, not assumed:**
    - a Start is always answered with its first result;
    - Start can be looked up by key;
    - Stop wins over a Start in flight;
    - an unanswered Stop is kept and resent;
    - only one Start at a time.
- **Updates and cuts:**
  - **An update never restarts the program during a cut.** It drains first:
    - **The program enters an "update waiting" state:** no new Start is accepted on any cutter,
      and the page says an update is waiting.
    - **Cuts in progress finish.** Queued projects wait through the update; none begins while
      draining.
    - **When every cutter is idle,** the program checks again and restarts on the new version.
    - **Until the restart,** the running version keeps serving its own pages and wasm. After it, a
      browser whose protocol version no longer matches reloads itself.
  - **A forced stop or a power cut** is recorded as interrupted, and motion never resumes by
    itself.
- **Physical safety rules stay in the cutter service:** seeing the mat, the fresh-mat rule,
  turns, states and crash recovery ([imported reference](reference/cameo-pi-spec.md), §8).

## 15. MCP

- **One address:** `https://<the server>/mcp`, with distinct tool names for the design commands and
  the library and cutter tools.
- **Each key acts as the person who made it,** in that person's session, through the same registry
  and authority policy ([§6](#6-who-may-do-what)). Keys name objects by explicit ids and revisions,
  never by a device's view.
- **Admin stays web-only:** backup setup, users and keys.
- **Detailed parity:** AUTO-01–03 covers tools/resources/prompts/completions, errors, progress,
  origin marks and real-client capture. Retired native loopback settings are explicitly adapted,
  not copied into the web UI.

## 16. The library

- **The library,** shared by the household: folders, notes, cut history, Recently deleted, search
  and sort.
- **A project** is a `.cutcraft` (which embeds its design), stored as a folder with its details
  and numbered revisions ([imported reference](reference/cameo-pi-spec.md), §7). The storage calls it a job; people see
  "project".
- **Opening** a project loads it into the session. **Save** adds a revision ([§11](#11-saving)).
- **Fonts:** the library also holds the household's installed fonts, with Upload, Download and
  Remove ([§10](#10-designs-fonts-and-files)).

## 17. Users and security

- Users, admins, open mode, `reset-admin` and certificate handling ([imported reference](reference/cameo-pi-spec.md),
  §14.1, §14.3, §14.4).
- The authority policy ([§6](#6-who-may-do-what)) applies to every route, every command and MCP.
- **Removing a user:** that person's own area goes to Recently deleted; their library projects
  stay.

## 18. Resources and isolation

Preparation parses untrusted files and can use a lot of memory. Cutting must not notice.

- **Limits** (provisional; milestone 0 records the peaks):
  - **Uploads:** 64 MB per file.
  - **Pictures:** 100 megapixels decoded per design is the provisional web ceiling. The imported
    1.0.5 decoder has a stricter 40-megapixel limit; that remains the effective supported limit
    until measured decoder/memory acceptance justifies raising it. Show the effective limit
    consistently; upload acceptance must not promise a size the worker cannot decode.
  - **PDFs:** 100 pages.
  - **Memory:** 1.5 GB per preparation worker. On 8 GB, two full workers plus the cutter service,
    the front and the system is the budget to watch.
  - **Concurrency:** at most two opens or Make cut-readies at once on the server. Others wait in
    line, and the page says so.
- **Cancellation:** opening, preparing and rendering can be cancelled, and are cancelled when their
  result is no longer wanted.
- **Backpressure:** a slow client never slows other clients or the cutter service. Its snapshots
  are coalesced to the latest, and its picture requests are dropped when superseded.
- **The cutter service is protected:**
  - **It runs apart from the workers** ([§5](#5-architecture)).
  - **Its memory is reserved,** and it is the last thing the system would stop.
  - **Stop is acknowledged within 200 ms (provisional) under any preparation load.** That counts
    from the request arriving to the cutter service accepting it. It does not mean the blade has
    stopped: the physical stop, and the cutter's state afterwards, are measured and reported
    separately. An acknowledgement is not a completed stop.
- **Acceptance, on the Pi 5:**
  - **The load:** two sessions preparing large designs, a malformed file, a worker over its memory
    limit and a slow client.
  - **Meanwhile:** simulated cuts are started and stopped, and Stop's response time and the memory
    use are recorded.

## 19. Performance and milestone 0

**Targets (provisional), measured on the Pi 5 in milestone 0. The developer has no view on the numbers
yet, so milestone 0's measurements set them:**

| What | Target |
|---|---|
| First page load on the home network | ≤ 10 s; ≤ 2 s once cached |
| Opening a typical design and Make cut-ready | ≤ 3× the developer's desktop, and ≤ 10 s |
| A change (tick a colour, change material) to the new preview | ≤ 300 ms |
| A new artwork picture after pan or zoom stops | ≤ 300 ms (the old one shows meanwhile) |
| Dragging on the mat | the browser's frame rate; confirmed ≤ 150 ms after the drop |
| Stop under load, acknowledged by the cutter service (not the physical stop) | ≤ 200 ms |
| Memory | two loaded sessions with large designs, plus the cutter service, within 4 GB |

**Milestone 0 is a thin working slice, not a compile check.** On the developer's desktop, before the
UI split:
1. **The contract:** `cutcraft-web-protocol` with real command requests, the snapshot, geometry and
   picture references.
2. **The slice:**
   - sign in;
   - upload an authored fixture design, opened in a worker;
   - see the real Cut preview in the browser (wasm), with geometry drawn locally and a server
     picture;
   - change the material;
   - drag the design and drop it;
   - drop the connection mid-command and recover by key.
3. **Where it runs:** in Safari, Chrome and Firefox, with touch on an iPad, under the real CSP and
   serving headers. The wasm and transfer sizes are recorded.
4. **Speed on the developer's archive:** `cutcraft-cli prepare` and `plan` timed on the design
   archive (`CUTCRAFT_CORPUS_DIR`), with memory per design, then the same runs on the Pi 5.
   Results stay in `local/`.
5. **Isolation:** worker processes against threads, by the §18 tests.

## 20. Backups and migration

- **The library backup, extended** (schema 3; the imported backup is in the
  [imported reference](reference/cameo-pi-spec.md), §15):
  - **Per person:** each person's area, under their user id, with their name recorded.
  - **Unchanged:** the library, and schema 2's immutable-generation rules and retained-key
    warnings.
  - **Fonts:** the library's installed fonts are backed up and restored with it. Bundled fonts and
    the operating system's fonts are not backed up.
  - **Never backed up:** passwords and login sessions, AI keys, the backup's SSH key, the TLS key.
  - **No older schemas:** schemas 1 and 2 belonged to the unreleased cameo-pi; there are no such
    backups to restore.
- **Restore maps people, and an admin confirms:**
  - **On the same installation:** areas are matched by each account's stable id.
  - **On a fresh installation:** names suggest who each area belongs to. An admin confirms each
    match before that area can be opened, because a name may have been reused.
  - **An area with no confirmed owner** is kept, unopened, until an admin gives it to a user or
    discards it.
- **Two kinds of recovery, and the interface keeps them apart:**
  - **On the same machine,** after a crash or power cut: drafts ([§7](#7-sessions)).
  - **Off the machine:** the last successful backup. The page shows when that was, and whether a
    backup is pending or failing. It never promises a fixed recovery point.
- **One writer per backup folder.**
- **Migration from today's setup:** CutCraft desktop projects (`.cutcraft`) import into
  CutCraft-Web. There is no cameo-pi library or backup to migrate. Tested with authored fixtures: a restored or migrated
  server reopens, edits, prepares and cuts a project on the Simulated Cameo, not only lists it.

## 21. Packaging and installing

- **Packages and releases:**
  - **The packages:** a `.deb` for arm64 and amd64, with its signed apt repository on this public
    repository's GitHub Pages.
  - **The install script.**
  - **The release workflow,** started by a version tag.
- **Raspberry Pi 5:** an SD-card or SSD image from Raspberry Pi OS Lite.
- **ZimaBoard and other x86 machines:** Debian with the package, or a container image.
  - **The container** needs the Cameo's USB device, the host network (for Bonjour) and ports 80 and
    443.
- **Updates:** `apt upgrade` or a new container, never restarting during a cut
  ([§14](#14-cutting)).

## 22. Testing

- **The four cargo checks;** the imported cutter, protocol, remote Start/Stop and backup
  regressions; the browser and backup checks.
- **Protocol tests:**
  - commands with repeated and changed keys;
  - stale revisions and incarnations;
  - reconnects;
  - two devices of one person changing one project;
  - two people at once;
  - Save conflicts on a shared project.
- **The layout parity test:** every user-facing registry command, except the window commands of
  §9.3, is reached by a browser check in both layouts, or listed in `docs/layout-exceptions.md`
  with explicit approval; window mechanics do not exempt the corresponding user capability.
- **The desktop parity test:** the desktop layout and the test-harness desktop app give the same
  snapshots for the same commands on authored fixtures, and on the developer's archive locally.
- **Cutting on the Simulated Cameo, early:**
  - two lost Start replies after the cutter accepted;
  - a late accepted Start after a failed Stop;
  - a session unloading or a worker crashing during reconciliation;
  - a deleted cut history entry;
  - a restart;
  - an update while busy.
- **Isolation and migration:** the acceptance runs in §18 and §20.
- **Acceptance with the end user:** their MacBook in Safari and their phone, for a real project from
  design to cut, each on its own. The developer is present for any motion.

## 23. Port decisions and open measurements

The developer confirmed both port decisions on 2026-10-28.

**Q1 — Temporary material adjustments (decided).** Preserve session carry-over and draft
settings across browser reloads, worker eviction, sign-out and service restarts. Selecting a
preset replaces the temporary settings; explicitly closing the design session ends carry-over.
Never save a preset implicitly: Material Save or Save As remains required. Saved projects reopen
with their own sheet values. Recovery remains scoped to the authenticated person. See MAT-02/A13.

**Q2 — Reusing loaded material for tests (decided).** Allow consecutive test cuts and the
following design to reuse the loaded mat. The cutter service owns a retained-load context for
the same person, cutter and mat generation, with occupied test geometry retained. Every cut
still requires explicit Start and a newly validated frozen plan. Unloading, disconnecting,
Stop, changing users, uncertain motion or mismatched setup invalidates reuse and requires fresh
loading. After service restart, do not infer physical loading from a saved preparation draft.
The fresh-mat rule applies whenever this context cannot be proven valid. Safety regression tests
must cover both permitted reuse and every invalidation before this is enabled. See CUT-07/A08.

**Measurements (unchanged):**

- **Provisional values:** the draft timings (§7), the idle unload (§7), the limits (§18) and the
  targets (§19) are engineering starting points. The developer has no view on them yet.
  Milestone 0 measures them on the Pi 5, on authored fixtures and the developer's archive, and
  proposes final values. Until then they stand as written.
- **Preparation processes** (§5) are the starting design. Milestone 0 measures their cost, and
  §18's tests confirm the isolation.

Settled for version 1 (the developer, 2026-10-26, Zulip #41): no history from the old repositories
(§2.11, §5.2); the Pi 5 is the target, with x86-64 supported too (§2.10).

## 24. Milestones

In the order the reviews recommended: contracts and risks first, layouts after.

0. **The contract and the thin slice** ([§19](#19-performance-and-milestone-0)).
1. **The self-contained workspace:** the crates and their tests imported; the four checks pass on a
   fresh public checkout.
2. **Authority and sessions:** principals, owned identifiers, drafts, idempotency, incarnations,
   Save conflicts.
3. **The cut handoff and isolation:** frozen copies, the cutter service apart from the workers, the
   Start/Stop simulator regressions, Stop under load, updates that wait.
4. **The desktop layout, complete:** all required controls and behaviours in
   [the detailed 1.0.5 contract](cutcraft-ui.md), the [regression catalogue](design-audit/acceptance.md)
   and the approved [differences register](layout-exceptions.md). Close the design questions first.
   Start with the transport adapter, login/results/live state, then source/geometry views, all
   panels/editors, saving/help and simulated cut/test workflows. Prove each slice with browser
   interactions and reference comparisons; no M5 start while required M4 capabilities remain gaps.
5. **The compact layout,** complete: the same capabilities, the parity test passing.
6. **MCP** at one address, with session parity.
7. **Backups and migration** (schema 3, people mapping, importing CutCraft desktop projects).
8. **Packaging, measured on the Pi 5:** packages for arm64 and amd64, the Pi 5 image, the
   container.
9. **Acceptance** with the end user, the developer present for motion.

## 25. Out of scope

The [differences register](layout-exceptions.md) additionally records inherited deferred scope and
features deliberately removed before 1.0.5. No other missing reference feature is intentional.

- Using CutCraft-Web from outside the home network. The developer's reverse proxy is the
  developer's own.
- Several households on one server.
- Running the design work in the browser (Architecture A).
- A native phone app.
- Samba or any network share (the developer, 2026-10-26).
- A Cameo plugged into the person's own computer. The Cameo plugs into the server.
- Shipping the CutCraft desktop app again.
- Anything that only served cameo-pi: its web pages, its own cut flow, pairing the desktop app with
  a Pi, catalog sync, and compatibility with its data or backups.

## 26. Revision history

- **Version 2.1 (2026-11-13):** fonts are shared by the household and kept in the library, with
  Upload, Download and Remove; projects list the fonts they use; installed fonts are backed up with
  the library; Download original design. Replaces per-person fonts and per-person font isolation
  (§§2, 6, 8, 9, 10, 16, 20). Developer decision, Zulip #159, approved #160.

- **Version 2 proposal (2026-10-28):** audit of the complete original spec and 162 commits through
  1.0.5. Adds the missing normative UI/behaviour contract, original-spec coverage map,
  commit ledger, explicit adaptations/removals/deferred scope, authored example set and
  acceptance catalogue. Reconciles stale original prose and clarifies Cut navigation versus
  frozen handoff, first Save, supported formats and decoder limits. Q1/Q2 record material
  lifetime and loaded-mat reuse decisions confirmed by the developer on 2026-10-28. No application code changed.

- **Version 1.1 (2026-10-27):** material and mat catalogs shared by the household, confirmed
  by the developer (Zulip decision #76). This decision remains in version 2.

- **Version 1, final (2026-10-26):** draft 2 with the developer's answers (#41) and the reviewers'
  last clarifications (Codex #45, Grok #46).
  - **Settled:** no history; the Pi 5 target with amd64 kept; preparation processes as the
    starting design (§2, §5).
  - **Drafts:** at least every 30 seconds while changing. Command results agree with the recovered
    draft (§7).
  - **Window commands** are outside the layout parity test (§9.3, §22).
  - **Updates drain:** no new Start while an update waits (§14).
  - **Stop:** 200 ms means acknowledgement, not the physical stop (§18, §19).
  - **Restore:** an admin confirms who owns each area (§20).
  - **Wording:** "proposed" becomes "provisional", and §23 has no open questions left.

- **Draft 2 (2026-10-26):** after reviews by Codex and Grok, and the developer's decisions.
  - **One product, self-contained:** the code is imported, the old products retired (§2, §5.2).
  - **The command registry** is the one path, not the Action enum. A browser-safe protocol crate
    (§5, §13).
  - **Authority:** principals, owned identifiers, per-person areas and shared fonts (§6).
  - **Sessions:** idempotency with incarnations, opening another project with unsaved work,
    shared Undo, draft timing (§7).
  - **Settings** per project, person, device and session. Units move into the project (§8).
  - **The same capabilities on both layouts,** with a parity test. The phone keeps its own UI (§9).
  - **No Samba:** designs and fonts by upload, Update from Design by upload (§10).
  - **Save conflicts** (§11).
  - **Drawing:** a small snapshot, local geometry, and pictures keyed by region and zoom step (§12).
  - **The web shell's serving requirements** (§13).
  - **Cutting:** a frozen copy, Start/Stop records outside sessions, updates that wait for idle
    cutters (§14).
  - **Resource limits and isolation**, with Stop under load (§18).
  - **Milestone 0 is a working slice,** measured on real boards (§19).
  - **Backups (schema 3) and migration** (§20).
- **Draft 1 (2026-10-26):** first version: Architecture B, two layouts by screen size, a Pi 5 or
  ZimaBoard 2.
