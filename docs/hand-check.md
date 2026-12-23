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
- [ ] Run the setup file again over the top. Your records are still there.
- [ ] Uninstall in Windows Settings. The working folder and everything in it are still there.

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
- [ ] Start fresh.
- [ ] A move to another drive.
- [ ] A move of your full folder, watching that the progress bar and "Stop" behave.

## Windows

- [ ] Starting the app a second time brings the open window forward, also when minimised.
- [ ] Drag the window small and large. Nothing is cut off.
- [ ] Light and dark mode.
