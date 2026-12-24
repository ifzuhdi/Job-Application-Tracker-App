# 11: Save the posting as a PDF when a link is read

**Group:** Features
**Status:** ready-for-agent
**Issue:** #88
**Spec:** `docs/phase-3-spec.md`

## What to build

After Fill from link reads a page, the app prints it in a hidden window to one temporary PDF per form, outside the working folder. Save moves it into the job folder as `[City] Job title.pdf` (cleaned and shortened like folder names) unless that name is already there. Cancel deletes it; leftovers are removed at the next start. A failed print still saves the job and says so. Soft hyphens are removed from read text. Starts with a check that WebView2 prints with nothing to install; if not, it comes back to the owner.

## References

Spec stories 63–72. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3NewPrinting, P3NewReady, P3NewPdfFailed.

## Acceptance criteria

- [ ] WebView2 print-to-PDF works with nothing installed (checked first)
- [ ] Card states: saving, saved, could not be made
- [ ] Save places the PDF, keeps an existing one; Cancel and start-up clean up
- [ ] Soft hyphens removed from read text (reading test)
- [ ] Hand check with a made-up page in the installed app

## Blocked by

#80 (03)
