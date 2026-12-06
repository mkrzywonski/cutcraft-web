# Print and cut: research and proposal

Status (2026-12-06): the template (0.29.0) and cutting a printed sheet (0.30.0) are built; §7
describes how. Since 0.30.2 a pen test on the real original Cameo (firmware V1.20) lines up with
the print (§7, hardware results).

**Update, 2026-12-06 (developer):**
- The clean-room rule is relaxed for the cutter protocol: reading other projects' code to learn
  how the cutter works is fine.
- The artwork and its marks are printed from the design program (Illustrator or VectorCraft) on an
  inkjet or laser printer, not by CutCraft. CutCraft only cuts the printed sheet. §5 replaces §2's
  "Print sheet…" idea.

The developer, 2026-12-06: registration marks are also how a Cameo cuts out **printed** material,
such as stickers. CutCraft was designed only for vinyl and heat-transfer cutting, so this use was
missed. **Layering marks stay exactly as they are**; print and cut is a separate feature.

This lifts "Print and cut" out of the spec's out-of-scope list (§10 of the CutCraft spec in
`docs/reference/cutcraft-spec.md`, D01 in `docs/layout-exceptions.md`).

## 1. How the manufacturers do it

### Silhouette Studio (Print & Cut)

1. **Turn on registration marks** in Page Setup. Studio draws the marks near three corners of the
   page: top-left, top-right and bottom-left. It also hatches the areas around them where nothing
   may be printed. Ink in a hatched area can be misread as a mark.
2. **Settings:** mark type (Type 1 for the Cameo and later; Type 2 for the old SD), length,
   thickness and inset from the page edges. Users are told to keep the defaults. Thinner marks
   read worse. Moving the bottom inset too low leaves the bottom mark half printed, and the read
   fails.
3. **Cut line for a sticker:** trace the printed image's outer edge, then offset it outward
   (0.125 in is the common default) to make the sticker's border. The cut line has no line weight,
   so it doesn't print.
4. **Print** from Studio to the selected printer, with the printer's page size the same as
   Studio's. A typed custom size is a common cause of failure.
5. **Load the sheet on the mat** at the top-left, then Send. The cutter's optical sensor finds the
   marks, sets its origin and corrects for the sheet's small skew and stretch, then cuts.
6. **Common failures:** the page size doesn't match, so the marks print at the wrong scale or
   off the page; a mark is cut off; artwork is in a hatched area; the sheet is glossy or
   reflective; strong light; the wrong machine is selected; the pinch rollers are wrong for the
   sheet size.

### Cricut Design Space (Print Then Cut)

1. The design is **flattened** into one printable image, with an Offset layer for a sticker border.
2. Design Space prints the image with **four sensor marks** (a rectangle frame) and an arrow at the
   top-left. The sheet needs at least 1/2 in between the marks and its edges.
3. **Limited print area:** 9.25 × 6.75 in on Letter, with limits per machine and material.
   Oversized designs are flagged and can be shrunk to fit.
4. **Bleed** (on by default): the image's edge colours are extended a little beyond the cut line,
   so a slightly off cut doesn't leave a white rim. The bleed is trimmed off by the cut.
5. **Print at actual size.** The system dialog's paper must match the Design Space page. Printing
   to PDF and printing it elsewhere gives wrongly sized marks.
6. **Calibration** (once per machine): print a calibration sheet, cut around a square in its
   middle, and say how far off the cut was in each direction. The machine uses that from then on.
7. Same failure causes: glossy, coloured or patterned material; direct light; a bent mat or
   creased sheet.

### What they share, and what CutCraft-Web should copy

- One printed sheet contains **artwork and marks only**. The cut lines are never printed.
- The **mark shape is fixed by the cutter's firmware**. A Cameo looks for Silhouette's mark, so
  CutCraft must print exactly that shape. (The `+` marks in the original CutCraft build were for
  printing; a Cameo doesn't read a `+`.)
- **The page is the unit:** a printer page size, marks inset from its edges, keep-out areas around
  the marks, and a smaller area for the artwork.
- **Sticker border** = an outline of the printed artwork offset outward. **Bleed** = the print
  reaching a little past the cut.
- **Print at 100 %**, then load the sheet top-left, then the cutter reads the marks and cuts.

## 2. Proposal for CutCraft-Web

One new choice on the sheet, in the panel and in MCP: **Cut printed sheet** (off by default). When
it is on:

- **The sheet becomes a printer page** (Letter or A4; Mat and Media show the page on the mat at the
  top-left). The registration marks and their keep-out areas are drawn on the Cut Preview. The
  usable area is the page inside the marks. Anything outside it is an issue, with Fit or Shrink to
  fit as the fix.
- **Print sheet…** (File, This device, beside Download) produces a PDF of the page: the artwork at
  its size and place, plus the marks. No cut lines are printed. The print dialog must be at Actual
  size / 100 %. The PDF says so in its margin and carries a 1 in check square so a wrong scale is
  visible before cutting.
- **Cut lines** come from one of:
  - **Sticker border** (default): the outline of each printed piece, offset outward by
    **Border** (default 1/8 in, 0 allowed);
  - **The design's own cut lines**, when the file already has them (for example a separate
    cut-line layer).
- **Bleed** (default on, about 1 mm): the printed artwork is extended past the cut line, as Cricut
  does.
- **Cut:** the Cut screen asks for the printed sheet on the mat at the top-left. Start makes the
  cutter find the marks first. Not finding them is a clear, stoppable error with the usual causes:
  page size, glossy sheet, a mark cut off.
- **Practice Cameo** simulates finding the marks, including a deliberate small skew, so the whole
  flow can be developed and tested with no motion.
- **Print-and-cut check** (like Test Cut): a small printed square and its cut, to check alignment
  on new paper or a new printer. If the developer wants it, a stored correction, like Cricut's
  calibration.

Every action is a registry command, so it works the same from both layouts and MCP.

## 3. What has to be learned: the cutter's side

CutCraft-Web can't yet ask the Cameo to read marks. That needs the GP-GL commands that make the
Cameo search for the marks, and a way to read back where they were found. It also needs the exact
mark geometry the firmware expects.

The clean-room rule forbids copying code from GPL projects (inkscape-silhouette and others).
Plottie is LGPL-3. The licence of py_silhouette was not confirmed. Possible clean sources:

1. **A USB capture of Silhouette Studio** doing a Print & Cut on the developer's Cameo (Wireshark
   with USBPcap on Windows, or a capture on macOS). This shows the exact commands and replies for
   this machine. It needs Silhouette Studio and the developer present, because the cutter moves.
2. **Graphtec's own GP-GL manuals**, which document the command language for Graphtec cutters.
   Silhouette's commands are a dialect of it, so they help but probably won't give the
   Silhouette-specific registration commands.
3. **Community protocol notes** that are documentation, not code (for example a command list in a
   GPL repository). Facts about a protocol aren't code, but they come from GPL projects, so using
   them is the developer's call.

Any motion test (the sensor search moves the head and the mat) follows the hardware rule: the
developer present and confirming, Practice Cameo first.

## 6. Agreed flow (developer, 2026-12-06)

1. **Template:** CutCraft-Web makes a blank page with the registration marks, for a standard page
   size (Letter, A4 and others) or a custom size. The user downloads it.
2. **Design and print:** the user places the artwork on the template in Illustrator or VectorCraft
   and prints it, marks included, on their own printer at 100 %.
3. **Cut:** the user opens the design in CutCraft-Web, loads the printed sheet on the cutter, and
   cuts. The cutter finds the marks and the cut follows the print.

## 5. Findings from inkscape-silhouette (GPL-2, read only, nothing copied)

**The mark pattern is a standard: Silhouette's "Cameo/Portrait" type**, the type Silhouette Studio
calls Type 1. On a page:

- **top-left:** a filled black square, 5 × 5 mm;
- **top-right and bottom-left:** right-angle "L" marks, each arm 20 mm long and about 0.3–0.5 mm
  thick, with the corner pointing outward;
- the original Cameo uses **three marks**. Only the Cameo 5 Alpha adds a fourth L at the
  bottom-right;
- the usual placement is 10 mm in from the page's left and top. The marks span the page minus the
  same inset on the other sides; on A4 that is 190 × 277 mm between marks;
- keep artwork out of a 20 mm area around each mark.

**What the cutter is told** (GP-GL, distances in 1/20 mm):

| Command | Meaning |
|---|---|
| `TB99` | Use registration marks |
| `TB52,2` | Mark type: Cameo/Portrait (0 = original SD) |
| `TB51,400` | L arm length (400 = 20 mm) |
| `TB53,10` | Mark thickness (10 = 0.5 mm) |
| `TB55,1` | Not yet understood |
| `TB123,h,w,top,left` | **Search automatically**: the distances between the marks and roughly where the top-left mark is (inkscape-silhouette starts 10 mm before it; on the original Cameo a start at 0,0 is refused, so CutCraft starts 5 mm before) |
| `TB23,h,w` | Manual alignment instead of a search |
| reply `"    0"` + ETX | Marks found. Anything else, or no reply within about 20 s, means not found |
| `TB71` | Reads the stored offset between the sensor and the blade |

After a successful search, the cutter's origin is the top-left mark. Cut coordinates are then
measured from the mark, so the software subtracts the mark's position on the page.

So the cutter needs to know only **the mark type, the distances between the marks and roughly
where the top-left mark is**. CutCraft can get these from the design file itself.

## 4. Decisions for the developer

1. **Protocol source** (§3): a USB capture of Silhouette Studio, Graphtec manuals only, or are
   community protocol notes acceptable?
2. **When:** a milestone of its own after M5, or inside M5?
3. **Paper and printer:** which sticker paper, page size (Letter or A4) and printer type (inkjet
   or laser)? Is the paper glossy or matte? Glossy is a known reading problem.
4. **Cut line default:** a sticker border at 1/8 in, or a cut on the artwork's own edge (border 0)?
5. **Calibration:** a print-and-cut check only, or also a stored correction like Cricut's?

## Sources

- Silhouette support: [registration mark issues](https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000209051), [Print & Cut troubleshooting](https://silhouetteamerica.freshdesk.com/support/solutions/articles/35000276219-print-and-cut-troubleshooting)
- Silhouette School: [tips for mastering print and cut](https://www.silhouetteschoolblog.com/2018/10/tips-for-mastering-print-and-cut-with.html), [registration mark settings](https://www.silhouetteschoolblog.com/2022/08/silhouette-print-and-cut-registration.html), [moving the marks](https://www.silhouetteschoolblog.com/2023/03/how-to-change-position-of-registration.html), [why marks fail](https://silhouetteschoolblog.com/2023/03/why-are-my-silhouette-registration.html)
- [Print and cut clip art in Silhouette Studio](https://fontbundles.net/design-school/how-to-print-and-cut-clip-art-in-silhouette), [Silhouette print bleed](https://fontbundles.net/design-school/print-bleed-function-in-silhouette-studio)
- Cricut help: [Print Then Cut calibration](https://help.cricut.com/hc/en-us/articles/360009424974-Calibrating-your-machine-for-Print-Then-Cut), [how large can I Print Then Cut](https://help.cricut.com/hc/en-us/articles/360009429814-How-large-can-I-Print-Then-Cut), [Print Then Cut](https://help.cricut.com/hc/en-us/articles/360009387274), [sensor mark troubleshooting](https://help.cricut.com/hc/en-us/articles/360009426434)
- Cricut blog: [Print Then Cut 101](https://cricut.com/blog/gb/cricut-print-then-cut-101/), [best results with Print Then Cut](https://cricut.com/blog/gb/?p=206443)
- Protocol starting points (licences to check; no code to be copied): [py_silhouette docs](https://py-silhouette.readthedocs.io/), [Plottie (LGPL-3)](https://libraries.io/pypi/plottie), [Graphtec CE8000 GP-GL chapter](https://mygraphtec.jp/site_download/manual/ce8000/HTML_ENG/ce8000_eng/CE8000-151-11-01.html)

## 7. Cutting a printed sheet (built in 0.30.0)

- **Detection** (`cutcraft_path::registration::find_marks`): among the design's shapes, a filled
  square about 5 mm, an "L" about 20 mm whose top lines up with the square to its right, and one
  whose left lines up with it below. The square's top-left is the origin; the far edges of the
  L marks give the span. Opening a design with marks turns **Print and cut** on (a sheet
  setting, `sheet.set {print_and_cut}`, in Cutting aids).
- **Plan:** the mark shapes are never cut; the cut stays at its page position (the page's
  top-left at the start corner); no weeding box, weed lines or layering marks. Blocking issues:
  `registration.not_found` (on, but no marks), `registration.resized`, `registration.rotated`,
  `registration.mirrored` (each named on its own) and `registration.outside_marks` (cut lines
  outside the marks). Turning print and cut on, or picking a material while it is on, unticks
  Mirrored (0.30.1: the household vinyl preset mirrors and blocked the first real cut). The plan carries the
  marks as `registration`.
- **Cutter:** the encoder makes the stream relative to the top-left mark. Before the stream, the
  driver sends `TB99`, `TB52,2`, `TB51,400`, `TB53,10`, `TB55,1` and
  `TB123,<span y>,<span x>,<mark y − 5 mm>,<mark x − 5 mm>` (device units), then waits up to
  40 s for the answer. `"    0"` means found; anything else ends the job as *marks not found*,
  with nothing cut. These commands are sent outside the stream validator, which still refuses
  `FN` and `TB` inside a cut stream; `FN0` and `TB50` are not sent.
- **Practice Cameo:** it accepts these commands, takes 8 s, and "finds" the marks exactly where it
  was told to look, so the cut lands where the plan has it. Like the real one, it answers `-1`
  at once to a search starting at 0,0.
- **Hardware results (original Cameo, firmware `CAMEO V1.20`, pen, developer present,
  2026-12-06):**
  - `TB123,…,0,0` (10 mm before marks 10 mm in) is refused within 0.8 s with `"   -1"`: the mat
    moves slightly, the head stays parked, nothing is scanned. Adding `ESC EOT`, `FN0`,
    `TB50,0` and `FE0,0` first changes nothing.
  - `TB123,5188,3918,100,100` (5 mm before) scans the three marks and answers `"    0"` after
    about 16 s. `FN0`/`TB50` are not needed.
  - After the search the cutter's origin is the square's top-left corner: the stream shifted by
    the mark's page position draws exactly on the printed circles.
  - `TB71` (sensor offset) answers `0,0`.
  - A sheet printed with "Fit to page" (about 91 %) still has its marks found, but the cut lands
    progressively off the artwork. The loading step, the not-found message and the manual say to
    print at Actual size.
  - The cutter reports nothing about where it found the marks: after a successful search `FQ5`
    answers `1`, `?` answers `0,0` and `G` answers `0,0,0`, the same as before it. A wrong print
    scale can't be detected or corrected from the cutter. The developer decided (2026-12-06)
    not to add a printed scale bar, a scale-check test cut or a "printed at %" setting; the
    Actual-size instruction is enough.
