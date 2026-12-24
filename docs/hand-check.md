# Hand check

For ticket 15. The automated tests cover the rules; this covers what only a person at the
screen can judge. Tick each line, and write what went wrong under it.

## Before you start

- [ ] Back up the old app's `data\` folder.
- [ ] Copy that folder somewhere else. Import the copy, not the original.
- [ ] Choose an empty working folder for the test, not one with documents in it.

## Installer

- [ ] Run the setup file. Windows will warn that the publisher is unknown, because it is
      unsigned: "More info", then "Run anyway".
- [ ] It installs without asking for an administrator password.
- [ ] The app starts from the Start menu.

## First open

- [ ] The folder screen shows what the folder will look like.
- [ ] "Choose…" opens the folder picker and the chosen path is shown.
- [ ] Picking a folder that holds other things offers a subfolder.
- [ ] Picking a OneDrive folder warns about syncing.

## Import

- [ ] "Choose old data folder" with your copy. The counts match the old app.
- [ ] Open a few records and compare them with the old app.
- [ ] Every line under "to check" makes sense.
- [ ] "Import again" adds nothing twice.

## Records

- [ ] Add, edit and delete an application. The long text boxes are comfortable to type in.
- [ ] Change a status and remove a timeline entry.
- [ ] "Open link" opens your browser.
- [ ] Search, the counters and each sort order.

## Documents

- [ ] Drag a PDF from Explorer onto each slot.
- [ ] Choose a PDF with the file picker.
- [ ] Open a PDF. It opens in your PDF program.
- [ ] "Save copy" asks where to save.
- [ ] Remove a document. It is in the Recycle Bin.

## Export

- [ ] "Export CSV" asks where to save.
- [ ] Excel shows umlauts correctly and puts each field in its own column.

## Changing the working folder

- [ ] Copy. The old folder is unchanged.
- [ ] Move with a document open in Word. The report names what stayed, and it is still in
      the old folder. The other old files are in the Recycle Bin.
- [ ] A move to another drive.
- [ ] A move of your full folder, watching that the progress bar and "Stop" behave.
- [ ] Start fresh, last of these: it leaves you with an empty list.

## Windows

- [ ] Starting the app a second time brings the open window forward, also when minimised.
- [ ] Drag the window small and large. Nothing is cut off.
- [ ] Light and dark mode.
- [ ] The first start takes about 80% of the screen, centred. Move and size the window,
      close it, start it: it is where you left it. Close it maximised: it starts maximised,
      and un-maximising gives the size you had.
- [ ] Unplug the screen the window was on, start the app: it opens on the screen you have.
- [ ] Drag the sidebar edge (the pointer turns into the resize arrow): it stays between
      240 and 420 px. Double-click the edge: back to 320. Restart: the width is kept.
- [ ] Ctrl+B and the sidebar button hide and show the sidebar. Restart: it stays hidden.

## Overview

- [ ] The app opens on the overview. Click a job, then "Overview" or Esc: back to the overview.
      Esc in a text field or an open popup does not leave the job.
- [ ] "Applications this week" counts from Monday; compare with your own count around midnight
      on a Sunday.
- [ ] The five counters match the list's filters.
- [ ] Click a day in "Days you applied": its applications are listed and open on a click.
- [ ] With an empty working folder: "No applications yet" and New.
- [ ] "Where they end up": the numbers on the right add up to Applied. A job with an interview and
      then a rejection shows in Interview 1 and in Rejected. Click a band or a label: the jobs are listed.
- [ ] Switch All time, 90 days, 30 days: the diagram changes; the counters do not.
- [ ] "Waiting longest": at most five jobs, longest first, none at 60 days or more; "show them"
      lists the ones past 60 days. Their status is still No answer.
- [ ] "Per day": one box on a scale from 0 to your busiest day. Switching the period
      above changes the box but not the scale. Hover it: median, middle half, whiskers, dots.
- [ ] Applications on a Saturday or Sunday count in the box like any other day.

## When something is wrong

- [ ] Close the app, rename the working folder and start it. It says the folder can't be
      found. Rename it back and "Try again".
- [ ] Close the app, rename `Tracker Data\tracker.db` in the test folder, put a made-up text file
      there under that name, and start it. It says the database can't be read. "Show backups
      folder" opens them and "Close the app" closes it. Then put your file back.

## Last: install again and uninstall

- [ ] Run the setup file again over the top. Your records are still there.
- [ ] Uninstall in Windows Settings. The working folder and everything in it are still there.

## Job folders

- [ ] Before the first start of this version, `Tracker Data\backups` gets a copy of the records.
- [ ] Save a new job with company and city: `Job\Company\[City] Job name` appears; without a
      city there are no brackets. A company folder that is already there, in any case, is used.
- [ ] A job saved without a company has no folder; add the company and it gets one.
- [ ] The job page lists the folder. Open folder opens Explorer; a PDF, Word file and picture
      open; a program is only highlighted in Explorer.
- [ ] Delete the job: its folder and files are still there.
- [ ] Rename the job folder in Explorer: the page says it is not there any more.
- [ ] First start of this version: a bar says how many existing folders were connected, and
      those jobs list their folders. On the next start the bar does not come back.

## Already applied

- [ ] New, paste the link of a job you applied to (with `?utm_source=x` added): "You applied to
      this job before" shows the date and result. "Open the earlier one" opens it; Save still saves.
- [ ] Type the same company, city and title with "(m/w/d)" or one typo: the warning shows.
      A different city or "Junior" in place of "Senior": no warning.

## Same-named and missing folders

- [ ] Save the same job twice: the second folder ends in "(YYYY-MM)", a third in "(YYYY-MM) 2".
- [ ] Make a folder by hand with a new job's name, then save that job: "A folder with this name
      is already there" offers it. "Use this folder" connects it; "Make a new one" makes a marked one.
- [ ] A job without a folder: "Make folder" and "Choose folder" both work. A folder outside the
      working folder, or another job's folder, is refused with a plain reason.
- [ ] Rename a job folder, then "Choose folder" on the missing card connects the renamed one.
- [ ] Move the working folder in Settings: the jobs still list their folders.


## Fill from link: the page's own data

- [ ] New shows "Link to the job posting" on top. Paste a posting link, press Fill in: the title,
      company, city, dates and salary the page declares are filled, under "Filled in from <site>".
- [ ] Type a company first, then Fill in: your company stays.
- [ ] With the main window in front and no field selected, Ctrl+V with a link opens New and reads it.
      Ctrl+V into a text field pastes as usual.
- [ ] A link without https:// shows "Enter the full link, starting with https://".
- [ ] A gone or blocked link shows "This link couldn't be read" with the reason; the link is kept.
- [ ] Stop while reading returns to the link box. Nothing is saved until Save.
- [ ] Posted date and Apply by are saved and show again on Edit.

## Fill from link: script pages and blocked sites

- [ ] A posting page that shows nothing without scripts still fills (it is read in a hidden window).
      No extra window appears, and none is left afterwards.
- [ ] A blocked, login, gone or too slow link shows "This link couldn't be read" with the reason,
      a box for the posting text, "Fill in from text" and "Try the link again".
- [ ] "Fill in from text" with an empty box says "Paste the posting text first".

## Fill from link: hide while reading

- [ ] While a link is read, fields appear one by one as they are found.
- [ ] "Hide while reading" puts the form away and shows a small bar at the bottom right with the stage.
      The list and overview can be used meanwhile.
- [ ] When reading ends, the bar says "Ready to check" with the job and company. "Show" brings the form back as it was.
- [ ] Pressing New, or pasting another link, while a form is hidden brings that form back. One link is read at a time.
- [ ] Save while reading stops the reading and saves what is in the fields. Cancel stops it and keeps nothing.

## The reading model download

- [ ] After filling from a link whose page does not list its tasks and qualifications, the form asks
      "Sorting this posting needs a model on your PC" with the size, 2,5 GB. Nothing downloads before "Download".
- [ ] "Not now" hides the question until the app is closed. The page's declared data is still filled.
- [ ] While downloading, the card shows how much of 2,5 GB came. The fields can be filled meanwhile,
      and closing the form does not stop the download.
- [ ] Pulling the network cable shows "The download stopped at …". "Resume download" carries on from there,
      not from the start. The same after closing and reopening the app.
- [ ] The model is in `%LOCALAPPDATA%\io.github.ifzuhdi.jobtracker\model`, not in the working folder.
- [ ] Uninstalling asks "Also remove the reading model (2,5 GB)?". No keeps the folder, Yes removes it.
      Installing a newer version over the old one does not ask and keeps the model.

## The model fills profile, tasks and qualifications

- [ ] With the model downloaded, filling from a link shows "Sorting tasks and qualifications." and then fills
      the company profile, tasks and qualifications in the posting's own words and language. Expect about half a minute, sometimes up to three.
- [ ] Pasted posting text is sorted the same way. Nothing leaves the PC (no network use while sorting).
- [ ] Title, company and city that the page does not declare are filled only when the page has them word for word.
- [ ] No `llama-server` stays running after a link is read, stopped or the form is closed.

## Fill from link on a saved job

- [ ] A saved job with a link shows "Fill from link" in its posting section.
- [ ] It opens the job's edit form, reads the link and fills only empty fields.
- [ ] When the link has different text for fields that already have text, "Replace text you already have?"
      names them. "Keep my text" leaves them; "Replace" puts the link's text in the form.
- [ ] Nothing is saved until Save. Cancel leaves the job as it was.

