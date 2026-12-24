# Spec: Job Application Tracker, Phase 2 (look, fill from link, job folders, overview)

Status: test points confirmed by the owner. Written from the approved
[phase-2-plan.md](phase-2-plan.md), which holds the decisions and their reasons. Published as issue 33.
Updated 2026-12-24 with the status date fix (stories 79 to 86) and the box plot (87 to 92).
The typical reply time was dropped at the owner's request.

## Problem Statement

Adding an application means copying the title, company, city, salary, company profile,
tasks and qualifications from the posting by hand. My documents for a job live in folders
I have to make and name myself. The app shows many things at once with no clear priority,
does not let me choose light or dark, resize the sidebar or keep its window size, and
tells me nothing about how my search is going: when I was slow, how far applications get,
or which ones I have waited on longest. There is also a bug: if I remove a job's rejected date, the job stays
rejected and I cannot set that date again.

## Solution

I paste a posting link and the app fills the form for me to check and save, in the
posting's own language, and warns me if I already applied. Each job gets one folder that I
work in and the app only reads. The screens are calmer, with one thing standing out on
each, and remember how I like the window and sidebar. When no job is open, an overview
shows my week, my active days, where applications end up, which ones have waited longest and how many
I send on a business day. A job's status and its timeline dates always agree, and I can
correct a date.
Everything stays on my PC, in one installed app.

## User Stories

### Look and window

1. As a job seeker, I want to approve mockups of every screen before they are built, so that I get the look I asked for.
2. As a job seeker, I want one thing to stand out on each screen, so that I know where to look.
3. As a job seeker, I want black, white and grey with one accent for the main action, so that the screens stay calm.
4. As a job seeker, I want colour only on interview and accepted, and rejected jobs dimmed, so that good news is visible at a glance.
5. As a job seeker, I want a sidebar row to show only job title, company and status, so that the list is quick to scan.
6. As a job seeker, I want the status filter and sort behind one button while search stays visible, so that the sidebar is uncluttered.
7. As a job seeker, I want to choose Light, Dark or Follow Windows, so that the app suits how I work.
8. As a job seeker, I want the first start to use about 80% of my screen, centred, so that it does not fill the display.
9. As a job seeker, I want the window to come back at the size and place I left it, so that I do not arrange it again.
10. As a job seeker, I want a window saved on a screen that is now unplugged to appear on a screen I have, so that it is never lost.
11. As a job seeker, I want to drag the sidebar wider or narrower, so that long titles fit.
12. As a job seeker, I want a double-click on the sidebar edge to reset its width, so that I can undo a bad drag.
13. As a job seeker, I want Ctrl+B to hide and show the sidebar, so that I can give the job page the whole window.
14. As a job seeker, I want theme, sidebar width and hidden state remembered, so that I set them once.
15. As a job seeker, I want every Phase 1 feature to keep working in the new look, so that I lose nothing.

### Filling from a link

16. As a job seeker, I want to paste a link anywhere in the app and have a new application start, so that adding one takes one action.
17. As a job seeker, I want pasting into a text field to behave normally, so that the shortcut never gets in my way.
18. As a job seeker, I want a link box at the top of New, so that I can start from there too.
19. As a job seeker, I want adding by hand to work as before, so that I can record an application without a link.
20. As a job seeker, I want title, link, company, city, salary, posted date, deadline, company profile, tasks and qualifications filled where the posting has them, so that I type little.
21. As a job seeker, I want anything the posting does not say left empty, so that nothing is guessed.
22. As a job seeker, I want salary and deadline filled only when shown, so that the record matches the posting.
23. As a job seeker, I want the profile, tasks and qualifications copied in the posting's own words and language, so that I can prepare for interviews from the real text.
24. As a job seeker, I want the app to work out which part of the posting is which, so that postings laid out differently still fill correctly.
25. As a job seeker, I want a page that needs scripts to show its text to be read anyway, so that more sites work.
26. As a job seeker, I want to paste the posting text when a site blocks the app or needs a login, so that I still get the fields filled.
27. As a job seeker, I want a slow or huge page to end with a message and the paste box, so that I am not left waiting.
28. As a job seeker, I want to watch fields appear as they are found, so that I know it is working.
29. As a job seeker, I want a field I typed in never overwritten, so that my correction stands.
30. As a job seeker, I want to check the filled form before anything is saved, so that mistakes do not enter my records.
31. As a job seeker, I want to hide the form to a small progress bar and browse my jobs, so that I do not sit and wait.
32. As a job seeker, I want to click the bar to get the form back, so that I can finish it.
33. As a job seeker, I want "Fill from link" on an existing job to fill empty fields, so that older records become complete.
34. As a job seeker, I want to be asked before text I already have is replaced, so that nothing is lost.
35. As a job seeker, I want the app and my data to stay usable while a posting is read, so that reading never freezes it.

### The local model

36. As a job seeker, I want postings read on my PC without a cloud service, so that what I apply for stays private.
37. As a job seeker, I want to see the model's speed and accuracy on real postings before it is built on, so that I can decide it is good enough.
38. As a job seeker, I want to be asked before the model is downloaded, with its size shown, so that I control the download.
39. As a job seeker, I want an interrupted download to resume, so that I do not start again.
40. As a job seeker, I want a damaged download rejected, so that the app does not run a broken file.
41. As a job seeker, I want the data a page declares itself filled even without the model, so that the app is useful before the download.
42. As a job seeker, I want the model kept outside my working folder, so that moving or copying my folder stays small.
43. As a job seeker, I want uninstalling to ask whether to remove the model too, so that I can free the space or keep it for next time.
44. As a job seeker, I want a web page unable to make the app write text or act for it, so that a hostile posting can only cause a wrong line choice I can see.

### Already applied

45. As a job seeker, I want a warning when a link matches one I already saved, even with different tracking parameters, so that I do not apply twice.
46. As a job seeker, I want a warning when the same company has a very similar title in the same city, ignoring case, company endings and "(m/w/d)", so that re-posted jobs are caught.
47. As a job seeker, I want rejected applications included in the check, so that I know how it went before.
48. As a job seeker, I want the warning to show the earlier date and result and let me continue, so that I decide.

### Job folders

49. As a job seeker, I want a folder made when I save a new application, named by company, city and job, so that my documents have a home.
50. As a job seeker, I want an existing company folder reused, so that one company has one folder.
51. As a job seeker, I want characters Windows forbids replaced and long names shortened, so that my files still open in Word.
52. As a job seeker, I want a second application to the same job to get its own folder marked with the month, so that what I sent the first time stays as it was.
53. As a job seeker, I want to be offered a same-named folder that belongs to no application, so that a folder I made by hand can be used.
54. As a job seeker, I want the app never to write, move, rename or delete files in a job folder, so that my documents are safe.
55. As a job seeker, I want deleting an application to leave its folder alone, so that nothing disappears.
56. As a job seeker, I want the job page to list the folder's files with "Open folder", so that I reach them quickly.
57. As a job seeker, I want documents and pictures to open with a click, so that I can read them.
58. As a job seeker, I want other file types only shown in Explorer, so that a program saved there by mistake does not run.
59. As a job seeker, I want documents already attached in the app kept and openable, so that nothing from Phase 1 is lost.
60. As a job seeker, I want the folders already made for my existing applications connected automatically, and to be told how many, so that I do not link them one by one.
61. As a job seeker, I want "Make folder" on a job without one, so that imported and older records can have one.
62. As a job seeker, I want "Choose folder" on the job page, so that I can connect or repair a folder.
63. As a job seeker, I want a missing folder reported plainly, so that I can repair the link.
64. As a job seeker, I want my folders still linked after I move or copy the working folder, so that moving stays safe.
65. As a job seeker, I want a job saved even if its folder cannot be made, so that the record is not lost.
66. As a job seeker, I want "Import again" to leave folders, posted dates and deadlines alone, so that a repeat import undoes nothing.

### Overview

67. As a job seeker, I want the overview as the home screen, and "Overview" or Esc to return to it, so that I start with the big picture.
68. As a job seeker, I want this week's applications against last week's, so that I see whether I am slowing down.
69. As a job seeker, I want weeks to start on Monday in German time, so that the numbers match my calendar.
70. As a job seeker, I want a calendar of days that is darker where I sent more, so that I see my active and quiet days.
71. As a job seeker, I want a Sankey diagram from applied through rejection, interviews and acceptance, ending in one column on the right (Accepted, Still open, No reply, Rejected, each once), so that I see how far applications get.
72. As a job seeker, I want an interview followed by a rejection counted as both, so that the interview is not hidden.
73. As a job seeker, I want applications without an answer after 60 days shown as "No reply" without changing their status, so that silence is visible.
74. As a job seeker, I want to see the applications I have waited on longest, so that I know what to chase.
75. As a job seeker, I want the five counters as quiet figures on the overview, so that the totals are still there.
76. As a job seeker, I want to view all time, 90 days or 30 days, so that I can compare recent weeks with the whole search.
77. As a job seeker, I want a click on a band or a day to list those applications, so that a number leads to the records.
78. As a job seeker, I want the overview to make sense with no data or one job, so that it never looks broken.

### Status and timeline dates

79. As a job seeker, I want removing the date of my job's current status to set the job back to its newest remaining date, or "No answer" if none is left, so that the status never outlives its date.
80. As a job seeker, I want removing the date of any other status to leave the status as it is, so that tidying history changes nothing else.
81. As a job seeker, I want clearing the status date in the edit form to work like removing it from the timeline, so that both ways behave the same.
82. As a job seeker, I want pressing the status my job already has to open its date and note, so that I can correct them.
83. As a job seeker, I want saving that box to correct the existing timeline date, or add it if it is missing, so that I never get two entries for one event.
84. As a job seeker, I want a status date I change in the edit form to change in the timeline too, so that the two never differ.
85. As a job seeker, I want to reject a job again after removing its rejected date, so that a mistake can be undone.
86. As a job seeker, I want a job that is already stuck as rejected with no date to get one when I press Rejected, so that old records can be repaired.

### Box plot

87. As a job seeker, I want a horizontal box plot of applications per business day, so that I see my usual amount and how much it varies.
88. As a job seeker, I want Monday to Friday counted, with a day without an application as zero, so that quiet business days show.
89. As a job seeker, I want weekend applications left out of the box but their number written under it, so that none seem lost.
90. As a job seeker, I want the box to follow the all time, 90 days and 30 days switch, so that I can compare periods.
91. As a job seeker, I want the box, the median line, the whiskers and the unusual days as dots, with the figures in words on hover, so that I can read it.
92. As a job seeker, I want the box plot to make sense with no applications or one business day, so that it never looks broken.

## Implementation Decisions

- **Order:** design mockups; the status date fix, as its own pull request; the new look;
  measuring the model; filling from a link; job folders; the overview. Each is one or more
  pull requests. Filling from a link waits for the owner's answer on the measurement.
- **Status follows the timeline:** one rule in the store, used by removing an entry and by
  the edit form. After the current status's entry is removed, the status and its date come
  from the newest remaining entry (latest date; if equal, the one added last), else "No
  answer" with no date. Only a removal or a cleared date triggers it; existing records are
  not changed on upgrade.
- **Saving the current status:** setting the status a job already has corrects the newest
  entry of that status, or adds one. The box opens filled with that entry's date and note,
  so saving does not wipe the note. "No answer" has no date; pressing it again does nothing.
- **Modules:** a new **reading** module; folder rules, duplicate matching and overview
  figures join the **store**; two new screen parts (filling, overview). The app module
  exposes the new commands.
- **Reading has one entrance:** it takes a link or pasted text, reports each field as it is
  found and returns a draft. The order of download, declared job data (schema.org
  `JobPosting`), hidden window and model is hidden behind it. It is handed the outside
  things: fetching a page, rendering a page, and asking the model. It never touches the
  store; the review form saves through it as usual.
- **The model never writes text.** The page is split into numbered lines and the model
  answers only with line numbers for profile, tasks and qualifications. A short value from
  the model (title, company, city, salary) is used only if it appears word for word on the
  page.
- **Safety:** only `http` and `https`. Downloads have size and time limits. The hidden
  window has no access to the app's commands or files, opens no new windows, downloads
  nothing and closes when done or after a time limit.
- **Background work:** reading runs off the interface thread and does not hold the lock on
  the data. One link is read at a time.
- **Model file:** Qwen3 4B quantised is the candidate, with a smaller one measured beside
  it on about 20 real postings kept outside the repository. Target: under about a minute
  per link. It is downloaded on first use into the app's local data, checked against a
  known checksum, resumable, and offered for removal by the uninstaller. It is not in the
  installer. Whether the model runner is compiled in or shipped beside the app is settled
  by the measurement; nothing is installed by hand.
- **Schema:** applications gain a posted date, a deadline and a folder path relative to
  the working folder. Settings gain theme, window size and position, sidebar width and
  hidden state. The database is backed up before the upgrade.
- **Job folders:** under `Job` in the working folder: company, then "[City] Job name" (no
  brackets without a city). A name taken by another application gets "(YYYY-MM)", then
  " 2". The app makes folders and reads their contents, nothing else.
- **Existing folders:** connected once from the map file written when they were copied by
  hand. The app does not guess folder names.
- **Opening files:** PDF, Word, Excel, PowerPoint, text, Markdown and pictures open; any
  other type is only highlighted in Explorer.
- **Documents:** a job with a folder shows the folder in place of the resume, cover letter
  and certificate slots and drag and drop. Files already attached stay openable. The CSV
  export keeps its columns, which describe only attached files.
- **Overview:** figures come from the store, based on the applied date and the dated
  timeline. "Waiting longest" lists up to five applications with no answer yet and under 60
  days, longest first, with a link to the ones counted as No reply. Charts are drawn by the app itself, with no chart library
  and no network.
- **Box plot:** one value per business day (Monday to Friday, German time), the number of
  applications with that applied date, zero included. It runs from the first applied date,
  or the start of the chosen period, to today. The box is the middle half with the median
  line; whiskers reach 1.5 times the box width; days beyond are dots. Weekend applications
  are counted beside it; applications without an applied date are left out. The store works
  out the figures and the app draws them.

## Testing Decisions

- A good test drives behaviour from outside and checks what a user would see afterwards:
  records returned, folders and files present, draft fields filled. It does not look at
  tables or private functions.
- **Two test points, confirmed by the owner.**
- **The store's public interface**, opened on temporary folders, as in Phase 1: upgrading
  a Phase 1 database with every record and timeline entry unchanged; repeat import keeping
  folder, posted date and deadline; folder names (forbidden characters, long names, reused
  company folder, month suffix, unconnected same-named folder); nothing in a job folder
  changed; folders still linked after moving the working folder; connecting from a missing
  or partly wrong map file; duplicate matching; which file types may be opened; week,
  calendar, Sankey, no-reply and waiting-longest figures, including dates around midnight.
- **Also at the store:** removing the current status's entry falls back to the newest
  remaining one, then to "No answer"; removing another keeps the status; clearing the date
  in the edit form does the same; saving the current status keeps one entry and corrects
  it; a stuck rejected job gets its date; repeat import does not bring back a removed date;
  box plot figures for no applications, one business day, mostly zeros, weekends, 30 days
  and a clock change.
- **Reading's one entrance**, with made-up saved pages and stand-ins for fetch, window and
  model: declared job data; none; empty without scripts; blocked; broken; over the size or
  time limit; pasted text; model line numbers copied exactly; short values refused unless
  on the page; no model present; a wrong checksum.
- **The model itself** is judged by the measurement report, not by automated tests.
- **By hand:** an extended screen checklist: themes, window and sidebar memory, paste
  shortcut, the form filling, typed fields surviving, hiding and returning, warning,
  folder buttons, opening a document and another file type, overview with no data and
  with data, the current status's date box, the box plot, uninstall question. **No automated screen tests.**
- **Prior art:** the store's existing tests for folders, changing the working folder,
  import, find and safety.
- Test data is made up.

## Out of Scope

Cloud services, applying for jobs from the app, reminders, weekly targets, editing
documents in the app, storing a sign-in for job sites, making a posting PDF, and
publishing an installer release (still open from Phase 1).

## Further Notes

- How fast and accurate the model is on this PC is unknown until measured.
- Public holidays count as business days, since they differ by federal state.
- If most business days have no application, the box sits at zero. That is what the data
  says.
- Not settled by the plan, to decide when the tickets are cut (suggested answer first):
  - An application with no company: make no folder until there is one.
  - Save pressed while the posting is still being read: stop reading and save what is in
    the form.
