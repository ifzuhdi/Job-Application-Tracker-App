# Final design (Phase 1)

The mockups approved for Phase 1. Live canvas (private): https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

The `.dc.html` files are the canvas sources: one screen or state each, with inline styles and
made-up data. They render in the canvas, not by opening them in a browser. Read them for
layout, sizes, colors and wording, then build plain HTML, CSS and JavaScript.

## Rules

- Type: Segoe UI Variable; sizes 12, 14, 16, 20, and 28 for the job title. Semibold for
  titles, primary buttons and list titles.
- Controls are 32 px high with 6 px corners; popups have 10 px corners.
- One accent color for the main action. Color otherwise marks real states only.
- Thin dividers instead of boxes.
- Every popup sits over the heavily blurred app. First open, changing the folder and
  start-up problems show the blurred empty app behind.
- Dialog buttons are right-aligned. Unavailable actions stay visible and disabled.
- Hover and pressed states on everything clickable, the normal arrow cursor, a visible
  keyboard focus ring.

## Differences from the spec

- "From a link" in New application is Phase 2 and is not built in Phase 1.
- Removing a timeline entry is required but not drawn; see ticket 04.
