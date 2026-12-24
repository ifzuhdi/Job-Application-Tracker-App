# Design (Phases 2 and 3)

The mockups for Phase 2, approved by the owner, and the Phase 3 mockups, waiting for approval.
Live canvas (private):
https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

The canvas has five pages: Phase 3, Phase 3 dark, Phase 2, Phase 2 dark, and the Phase 1 screens
that are kept.
The `.dc.html` files are the canvas sources: one screen or state each, with inline styles and
made-up data. They render in the canvas, not by opening them in a browser. Read them for
layout, sizes, colors and wording, then build plain HTML, CSS and JavaScript. A `...Dark` file
and most state files only set the props of `Main`, `NewApplication` or `Settings`. Every
Phase 3 screen is drawn by `Phase3`; each `P3...` file only sets its `screen` and `theme`.

## Rules

- Type: Segoe UI Variable; sizes 12, 14, 16, 20, and 28 for the job title and the week's count. Semibold for titles, primary buttons and list titles.
- Controls are 32 px high with 6 px corners; popups have 10 px corners.
- One thing stands out on each screen. Black, white and grey, with one accent color for the
  main action.
- Color marks interview and accepted only. Rejected jobs are dimmed grey. Errors and warnings
  are neutral.
- A sidebar row shows job title, company and status. The five counters sit on the overview.
- Thin dividers instead of boxes.
- The box plot is grey only, shares its edges with the calendar and the Sankey diagram, and
  keeps one scale (0 to the busiest day) for every period. It follows the period switch above.
  It is the last thing on the overview; see `OverviewBox` and `BoxPlotCases`.
- There is no typical reply time. "Waiting longest" takes the full width: up to five jobs
  under 60 days, longest first, each with a bar where full means 60 days, then a link to the
  ones counted as No reply.
- Pressing the current status opens its date and note with "Save date"; "No answer" opens
  nothing. Each timeline date except "Applied" has "Remove"; see `JobFixDate` and `JobTimeline`.
- Every popup sits over the heavily blurred app. First open, changing the folder and
  start-up problems show the blurred app behind.
- Dialog buttons are right-aligned. Unavailable actions stay visible and disabled.
- Hover and pressed states on everything clickable, the normal arrow cursor, a visible
  keyboard focus ring. The sidebar edge shows the resize cursor.

## Phase 3

- The job page shows only the job folder, in two groups, PDFs and Other files, each with its
  count. Subfolders are listed under Other files. The posting PDF is the first PDF. Each
  row's Open is grey like the other row actions, so the accent is not repeated on every row.
- Add files and Add from templates sit beside Open folder. A dashed drop place closes the
  folder section; while files are dragged over, the whole section turns the selection color
  with an accent edge and says how many files will be copied.
- After adding, one neutral line says what was copied and names any file that got a number.
- Template ticks are grouped by category under a small grey label. The form shows them in two
  columns, with Add files and its own drop place below; the job page opens them in a popup
  whose main button counts the ticked files.
- The posting PDF reports in the card at the top of the form: saving (spinner), saved (a tick
  in the text color), or could not be made (neutral warning, the job still saves).
- A missing company is marked like the missing city: text-colored border and label, and a
  line saying why. A refused Save shows a bordered note at the top of the form.
- The same-name warning shows the existing folder with "Look inside", the dated name a new
  folder would get, and "Make a new dated folder" or "Use that folder".
- Date fields are buttons with a calendar icon. The calendar opens under the field: month and
  year buttons, arrows, Monday first, today ringed in the accent, the chosen day filled,
  other months' days grey, Clear at the bottom left. The month and year buttons switch the
  grid to 12 months or 12 years.
- Settings: Templates sits between Working folder and Backups, one block per category with
  Add files; Remove appears on hover. An empty category says "No files yet"; a category with
  files dragged over gets the drop look.
- First run has one step: the working folder, with Tracker Data, Job and Templates in the tree.

## Not drawn

- Pasting a link anywhere in the app (Ctrl+V) has no screen of its own.
- The uninstaller's question about the model belongs to the installer.
- A job stuck as rejected with no date: the same date box, holding today's date.
