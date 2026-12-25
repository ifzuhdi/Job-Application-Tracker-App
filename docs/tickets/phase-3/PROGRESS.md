# Phase 3 progress

Resume from here: work the first ticket whose state is `todo` and whose blockers are all `merged`.
Spec: `docs/phase-3-spec.md`. States: todo, in progress, merged, skipped.

| # | Ticket | Group | Issue | Blocked by | State | PR | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 01 | [Land the approved spec, plan and mockups on main](01-land-the-spec.md) | Design | #78 | — | merged | [#76](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/76) |  |
| 02 | [Job folders only: the slots and the import go](02-job-folder-only.md) | Features | #79 | 01 | merged | [#98](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/98) |  |
| 03 | [Company required; Save makes the folder or saves nothing](03-save-makes-the-folder.md) | Features | #80 | 02 | merged | [#99](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/99) |  |
| 04 | [Warn about a same-named folder; use it or make a dated one](04-same-name-folder.md) | Features | #81 | 03 | merged | [#100](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/100) |  |
| 05 | [Folder column in the CSV export](05-export-folder-column.md) | Features | #82 | 02 | merged | [#101](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/101) |  |
| 06 | [Job folder listed as PDFs and Other files](06-pdfs-and-other-files.md) | Features | #83 | 02 | merged | [#102](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/102) |  |
| 07 | [Add files and drops copy into the job folder](07-add-files.md) | Features | #84 | 06 | merged | [#103](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/103) |  |
| 08 | [Templates folder and the Templates section in Settings](08-templates-in-settings.md) | Features | #85 | 07 | merged | [#104](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/104) |  |
| 09 | [Template picker in the form and Add from templates on the job page](09-template-picker.md) | Features | #86 | 03, 08 | merged | [#105](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/105) |  |
| 10 | [Calendar for every date field](10-calendar.md) | Features | #87 | 01 | merged | [#106](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/106) |  |
| 11 | [Save the posting as a PDF when a link is read](11-posting-pdf.md) | Features | #88 | 03 | merged | [#107](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/107) |  |
| 12 | [Copy the owner's attached files into job folders (one-off)](12-owner-data-copy.md) | Features | #89 | 02 | skipped |  | Needs the owner: real data, pairing choices and a yes. |
| 13 | [R1 Repo structure](13-repo-structure.md) | Release readiness | #90 | 02 | merged | [#108](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/108) |  |
| 14 | [R2 Git hygiene](14-git-hygiene.md) | Release readiness | #91 | 13 | merged | [#108](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/108) |  |
| 15 | [R3 Secrets and history audit](15-history-audit.md) | Release readiness | #92 | 14 | merged | [#109](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/109) |  |
| 16 | [R4 License and third-party notices](16-license-notices.md) | Release readiness | #93 | 13 | merged | [#110](https://github.com/ifzuhdi/Job-Application-Tracker-App/pull/110) | MIT license is provisional until the owner confirms. |
| 17 | [R5 README, CHANGELOG, CONTRIBUTING, SECURITY](17-readme-and-docs.md) | Release readiness | #94 | 13, 16 | skipped |  | All done except screenshots: the private-data hook blocks images, and allowing docs/screenshots needs the owner's OK. |
| 18 | [R6 Reproducible release build and CI release](18-release-build.md) | Release readiness | #95 | 14 | in progress |  |  |
| 19 | [R7 Branch policy](19-branch-policy.md) | Release readiness | #96 | — | todo |  |  |
| 20 | [R8 Go-public checklist](20-go-public-checklist.md) | Release readiness | #97 | 15, 16, 17, 18, 19 | todo |  |  |
