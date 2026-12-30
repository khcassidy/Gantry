# Gantry – project management

Version 2.0. Gantry was called TechProject before.

Copyright (c) 2026 khcassidy. Gantry has the MIT License. You can use, copy, change and share Gantry. Each copy must keep the copyright line and the license text. See [LICENSE](LICENSE). The **About** button in the tool also shows the version and the license.

Simple graphical tool to plan projects in a water fall/Gantt  method.

This is a substitute for ProjectLibre Desktop which is a bit to flaky when run on the desktop

Self Contained tool.

Features:
A dense Gui

## Files

| File | Purpose |
| --- | --- |
| `Gantry.html` | The full tool. Open it in Edge or Chrome. No install, no server, no network. |
| `sample-project.ganprj` | A sample plan. Use **Open** to load it. |
| `Open Gantry in Edge.cmd` | Double-click to open the tool in Edge, also when another browser is the default. |

## Desktop app

Gantry is also a desktop app: `Gantry-windows-x64.exe` for Windows and `Gantry-linux-x86_64.AppImage` for Linux. The app shows the same `Gantry.html` in its own window. It does not need an install.

- **Get the app.** On GitHub, open **Actions**, then the last **Build** run. Download the files under **Artifacts**. A tag such as `v2.0.0` also makes a release with the two files.
- **Windows.** The `.exe` uses WebView2, the Edge engine that Windows 11 has. Windows can show "Windows protected your PC" at the first start, because the `.exe` has no code signature. Click **More info**, then **Run anyway**.
- **Linux.** Make the AppImage executable (`chmod +x Gantry-linux-x86_64.AppImage`), then start it.
- **Files.** Open and Save use the dialogs of the operating system. **Save** writes to the same file each time. Exports (CSV, SVG, PNG) also open a save dialog.
- **Open a plan.** Drop a plan file on the window or on `Gantry.exe`, or use **Open with** in the file explorer.
- **Close.** With unsaved changes, Gantry asks before the window closes.
- **Window.** At the first start, the window is 1280 × 800 pixels in the center of the screen. After that, the window opens with the size and position that it had at the last close.
- **Version.** The version is in 3 places: `APP_VERSION` in `Gantry.html`, and `version` in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`. Change all 3 for a new version.

The app code is in `src-tauri/`. The build is in `.github/workflows/build.yml`. The icon comes from `src-tauri/app-icon.png`.

## Plan files

- A plan file has the extension `.ganprj`. The content is JSON text.
- **Open** also accepts the `.json` plans of TechProject.
- In Edge and Chrome, **Save** writes an opened `.json` plan back to the same `.json` file. **Save as** suggests the `.ganprj` extension.
- In Firefox, **Save** and **Save as** download the plan with the `.ganprj` extension.
- At the first start, Gantry copies the settings and the auto-save copy of TechProject from the browser. Edge and Chrome also keep the last file. Firefox can keep the data of each HTML file apart, so this copy possibly does not work in Firefox.

## Browsers and saving

| | Edge, Chrome | Firefox |
| --- | --- | --- |
| **Save** | Writes to the same file each time. After a browser restart, the browser can ask once for permission. | Downloads the plan to the downloads folder. |
| **Save as** | A Windows save dialog opens. You choose the folder and the name. | Asks for a file name, then downloads the plan to the downloads folder. |

Firefox cannot write to a file that you choose. The header shows "download mode" in Firefox. A download with a name that is already in the folder gets a number, for example `plan(1).ganprj`. To choose the folder in Firefox, open Settings → General → Downloads and select "Always ask you where to save files". To save to the same file each time, use `Open Gantry in Edge.cmd`.

## Use

1. Open `Gantry.html` in Edge (double-click the file).
2. Click **Project…** to set the project name, the start date, the working days and the holidays.
3. Type the tasks in the grid. Use **Tab** and **Shift+Tab** to make summary tasks.
4. Add people in the **People** view.
5. Double-click the **#** cell of a task (or click **Details…**) to assign people.
6. Look at the **Availability** view to find over-allocated people.
7. Click **Save** (Ctrl+S) to write the plan to a `.ganprj` file. See "Browsers and saving".

The tool keeps an auto-save copy in the browser. If the browser closes before you save, the tool restores the work at the next start. The auto-save copy does not replace a saved file.

## Features

- **Gantt view.** A task grid and a timeline. The timeline shows bars, summary bars, milestones, dependency arrows, the progress, a "today" line and non-working days. Scales: days, weeks, months.
- **Duration in hours.** A tickbox on the toolbar shows durations in hours instead of days. The browser keeps this setting. The plan file always stores days, so the setting does not change the file.
- **Edit in the grid.** Columns: #, WBS, name, duration, start, finish, predecessors, resources, % complete.
- **Drag on the timeline.** Drag a bar to move the task. Drag the right end of a bar to change the duration (quarter-day steps).
- **Names on bars.** A tickbox on the toolbar shows the task name on each bar. A name that fits goes in white text in the bar. When a bar is too short, the name goes just after the bar, before the people names. Summary tasks and milestones show the name after the bar. The browser keeps this setting.
- **Drag to scroll.** Drag an empty part of the timeline to scroll left, right, up and down. Drag the timeline header or the grid header to scroll left and right. The middle mouse button scrolls the grid or the timeline from any point. A drag on a bar still moves the task.
- **Link by drag.** Drag a bar up or down onto the bar of another task. A green dashed arrow follows the mouse, and the target bar gets a green outline. Release the mouse to make the dragged task a predecessor of the target task (finish-to-start). The Predecessors column updates. The tool refuses a link that makes a circular dependency, a link that is already there, and a link to the task's own summary task. Ctrl+Z removes the link. A drop on empty space makes no change.
- **Scheduling.** Links of 4 types, each with lag or lead: FS (finish-to-start), SS (start-to-start), FF (finish-to-finish) and SF (start-to-finish). Each type has its own arrow on the timeline. The dates skip weekends and holidays. A task can start and end in the middle of a day. A start date is a "start no earlier than" date. A circular dependency shows an error in the status bar.
- **People.** Name, role and default hours per day. A **weekly pattern** gives the hours for each weekday, for example 6 h Mon to Thu and 0 h on Friday. Exceptions per date for leave or part-time days.
- **Critical path and slack.** The **Critical path** tickbox shows the critical tasks and links in red, and adds a **Slack** column. Slack is how much a task can slip before the project finish moves. A critical task has 0 slack.
- **Baseline and variance.** Click **Baseline…** to save the current dates of all tasks, or of the selected tasks, as the baseline. The **Baseline** tickbox shows a thin grey bar for the baseline under each task bar, and adds a **Var.** column: the finish variance in working days. + (red) is later than the baseline, − (green) is earlier. The tooltip also gives the start variance. To start again, set the baseline again or clear it.
- **Availability view.** One row for each person, one column for each day or week. Each cell shows allocated hours / available hours. Click a cell to see the tasks.
- **Files.** Open, Save, Save as (`.ganprj` plan files). Open also accepts the `.json` plans of TechProject. Export of tasks and of the daily allocation to CSV for Excel. Print of the Gantt view.
- **Recent plans.** **Open ▾** shows a menu: **Open…** (the file dialog) and a list of the last 10 plans that you opened or saved. Click a plan to open it again. **Clear the list** removes all plans from the list, but not from the disk. Ctrl+O still opens the file dialog directly.
  - In the app, the list shows the folder of each plan.
  - In Edge and Chrome, the browser can ask one time for permission to open the file again.
  - Firefox cannot open a file again without the file dialog, so it has no list.
  - If a plan is not there any more, Gantry asks to remove it from the list.
- **About.** The **About** button shows the version, the copyright and the license.
- **Theme.** The theme button on the toolbar (a half-filled circle, before **About**) has 3 settings. Each click goes to the next setting: System → Light → Dark → System. **System** follows the light or dark setting of Windows or Linux. **Light** and **Dark** stay the same always. The tooltip and the status bar show the current setting. The browser keeps this setting. Print and the image export always use the light colors.
- **Undo and redo.**

## Rules

- The tool shows dates as YY-MM-DD, for example `26-11-02`. The plan file and the CSV export use the full form YYYY-MM-DD. The date pickers in the dialogs use the date format of Windows.

- 1 working day = the hours per working day of the project (default 8). Set it in **Project…**, for example 7.5. When you change it, people and assignments that used a full day of the old hours change to the new hours.
- The hours available for a person on a date = the exception for that date, or else the weekly pattern, or else the default hours per day. A non-working day of the project has 0 hours.
- Work on a task = duration (days) × hours per day of each assigned person.
- Available hours on a date = the exception for that date, or else the default hours per day of the person. A non-working day of the project has 0 hours.
- A summary task gets its dates from its child tasks. A summary task takes no resources.
- A task cannot link to its own summary task, and a summary task cannot link to its own child task. Such a link is a circular dependency. The tool refuses it when you type it. If an indent or an opened file makes such a link, the tool removes the link and the status bar tells you which link it removed.
- **What sets the start.** The Start column shows a sign for each task:
  - **↳** (blue): the finish of a predecessor sets the start.
  - **📌**: a pinned date sets the start ("start no earlier than"). The bar also has a small orange pin at its start.
  - no sign: the task starts at the project start.

  Point at the date, or at the bar, to see the reason, for example `Start set by the finish of task 8 "Design review"`. If a pinned date is earlier than the predecessor finish, the predecessor wins, and the tooltip says that the pin has no effect.
- **Pin and unpin.** You pin a start date when you type it, paste it, pick it in the calendar, set it in the task dialog or drag the bar. To remove a pin, edit the Start cell and click **No pin** in the calendar. You can also clear the cell and press Enter, or clear the date in the task dialog. In an old file, a start date equal to the project start is not a pin.
- No task starts before the project start. If you give a task an earlier start (typed, pasted, in the dialog or by drag), the project start moves to that date. The status bar tells you. Dates in the past are allowed.

## Time off (availability)

**Warning (always on).** A task gets a warning when one of its people has more hours than available on a day of the task. This includes a day of leave. The signs are:

- a red ⚠ before the task name, with a tooltip that gives the person and the dates
- a red outline on the bar, and ⚠ before the bar label
- a count of the tasks with warnings in the status bar

Task dates do not change because of a warning.

**Extend for time off (per task).** Tick the **Ext** column, or tick "Extend for time off" in the task dialog. The task then skips the time when its people are not available:

- A day with 0 hours available gives no progress. The task finish moves later, and the successor tasks move too.
- A day with part hours gives part progress. For example, 4 h available for an 8 h/day assignment is half a day.
- With more than one person, the task waits for the person with the least availability.
- The task duration and the total work do not change. The tool puts no hours on the days of time off, so these days show no over-allocation.

The signs of an extended task are:

- a purple badge before the name, for example **+2d**
- a purple finish date
- purple hatched days on the bar
- "+2d time off" after the bar label

The tooltip and the task dialog give the people and the dates. The tasks CSV has the columns "Extend for time off", "Time-off delay (days)" and "Warnings".

To tick the box on many tasks at once, select the rows (Shift+click or Ctrl+A). Then click one box or press Space in the Ext column. Tasks with no people assigned do not change.

## Grid input

| Column | Examples |
| --- | --- |
| Duration | `2d` (days), `4h` (hours), `1w` (5 days), `0` (milestone). A number with no unit is days, or hours when **Duration in hours** is ticked. |
| Predecessors | `3` (task 3, finish-to-start), `3, 5` (tasks 3 and 5), `3+2d` (2 days lag), `3-1d` (1 day lead), `4SS` (start-to-start), `4SS+1d`, `6FF`, `6SF` |
| Start, Finish | A calendar opens. Click a day, or type `26-11-02` (YY-MM-DD, as the tool shows dates), `2026-11-02`, `02/11/2026` (day first), `2-Nov-26` |

## Copy and paste

**From Excel (or any table of text):**

1. In Excel, select the cells. One row is one task.
2. Press Ctrl+C.
3. In Gantry, click the cell where the paste starts. For a list of names, click the **Task name** cell of the empty row at the bottom.
4. Press Ctrl+V.

- The columns fill from the selected cell to the right, in this order: name, duration, start, finish, predecessors, resources, %.
- On rows that have a task, the paste replaces the cell values (as in Excel). Empty cells do not change a value.
- Below the last task, each row makes a new task. Empty rows are skipped.
- Dates can be `26-11-02` (YY-MM-DD), `2026-11-02`, `02/11/2026` (day first), `2-Nov-26` or `Mon 02 Nov 26`. A date with `-` and a 2-digit first part is read as YY-MM-DD.
- Resources are found by name, for example `Anna, Ben[4h]`. A name that is not in the People view gives a warning.
- Ctrl+Z removes the full paste.

**Tasks in Gantry:**

1. Select one or more rows (Shift+click, Shift+arrow keys, or Ctrl+A for all).
2. Press Ctrl+C to copy or Ctrl+X to cut.
3. Click a row. Press Ctrl+V. The tasks go in above that row.

- A copied summary task brings its child tasks.
- The paste keeps the links between the copied tasks. It drops links to tasks outside the copy.
- The paste keeps the resources. In another plan, the resources are found by name.
- The copied rows are also text, so you can paste them into Excel.

## Keyboard

| Key | Action |
| --- | --- |
| Arrow keys | Move the selection |
| Shift+arrow keys, Shift+click | Select more than one row |
| Ctrl+A | Select all rows |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / cut / paste rows (see "Copy and paste") |
| Enter or F2 | Edit the cell |
| Space (in the Ext column) | Tick or clear "Extend for time off" on the selected rows |
| Any letter | Start to edit the cell with that letter |
| Insert | Insert a task above the selected task |
| Delete | Delete the selected tasks |
| Tab / Shift+Tab | Indent / outdent the task |
| Alt+Up / Alt+Down | Move the task up / down |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+S / Ctrl+Shift+S | Save / save as |
| Ctrl+O | Open |

## Self-test

Open `Gantry.html#selftest` in the browser. The tool runs its scheduling and availability checks and shows the result in the lower-right corner.

## Limits

- A link made by a drag of a bar is always finish-to-start. To change the type, edit the Predecessors cell, for example `8SS`.
- Slack counts a link to or from a summary task as a link to or from each of its child tasks. For SS and SF links from a summary task, the slack can be a little too small.
- One user for each file. There is no shared server.
- No import of MS Project or ProjectLibre files.
- Edge and Chrome keep the file handle, so **Save** writes to the same file. Other browsers download a new copy on each save.
