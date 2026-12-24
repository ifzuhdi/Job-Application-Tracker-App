# Design (Phase 2)

The mockups for Phase 2, waiting for the owner's approval. Live canvas (private):
https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

The canvas has three pages: Phase 2 (light), Phase 2 dark, and the Phase 1 screens that are kept.
The `.dc.html` files are the canvas sources: one screen or state each, with inline styles and
made-up data. They render in the canvas, not by opening them in a browser. Read them for
layout, sizes, colors and wording, then build plain HTML, CSS and JavaScript. A `...Dark` file
and most state files only set the props of `Main`, `NewApplication` or `Settings`.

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

## Not drawn

- Pasting a link anywhere in the app (Ctrl+V) has no screen of its own.
- The uninstaller's question about the model belongs to the installer.
- A job stuck as rejected with no date: the same date box, holding today's date.
