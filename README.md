# Luna Tasks (`luna-tasks`)

Process manager and system monitor for the Luna environment, on libLuna. It reads only
`/proc` and `/etc/passwd` — no GTK, no network and no history storage.

![Process list](docs/images/tasks-list.png)

![CPU, memory and process charts](docs/images/tasks-charts.png)

![Search](docs/images/tasks-search.png)

![Application menu](docs/images/tasks-menu.png)

![Context menu](docs/images/tasks-context.png)

![Termination confirmation](docs/images/tasks-confirm.png)

![About task manager](docs/images/tasks-about.png)

## Features

- **Process list** — PID, name, CPU, memory, user; clicking a column header
  sorts ascending/descending, and an arrow shows the current direction.
- **CPU and memory** — CPU percentage computed from two `/proc` samples (jiffies ticks
  between refreshes), resident memory from `VmRSS`, system summary
  (CPU, RAM, load averages) in the bottom bar.
- **Search** — a magnifier in the title bar (next to `—`/`□`/`×`) shows the filter
  field; the filter works on PID, name, command line and user, and typing
  text without focus immediately enables search. `Ctrl+F` shows the field,
  `Esc` hides it and clears the filter.
- **Scope** — a compact **Mine** toggle in the title bar (next to the magnifier),
  plus the full **Only my processes** item in the menu. This means there is no
  separate filter bar above the list, and the process count is at the bottom.
- **Charts** — the **Show charts** option (`Ctrl+G`) adds three mini-charts above the list:
  system CPU, memory and CPU of the selected process, with the history of the last
  60 samples (one minute). The choice is saved in `tasks.conf`.
- **Colouring** — a state dot (running/sleeping/waiting/zombie), CPU colour starting at 20%
  and 50%, and memory colour at 10% and 25% of total RAM; zombie and stopped processes
  have a subtle background. Colours are only a hint — they do not change any actions.
- **Context menu** — right-click on a process opens **End process**, **Force
  quit**, **Copy PID**, **Copy command line**, **Refresh** and
  the scope toggle. `Shift+F10` opens the same menu from the keyboard.
- **Details** — parent, user, CPU, memory, threads, uptime
  and the full command line; with a wide window the panel is visible all the time.
- **Termination** — `SIGTERM` (**End process**) or `SIGKILL`
  (**Force quit**) after confirmation. PID 1 is protected, and `EPERM`/
  `ESRCH` give a readable message instead of a silent failure.
- **Keyboard** — arrows, `PageUp`/`PageDown`, `Home`/`End`,
  `Enter`/`Delete` (end), `Shift+Delete` (force), `Shift+F10` (context
  menu), `Ctrl+F` (search), `Ctrl+G` (charts), `Ctrl+R`/`F5`
  (refresh), `Ctrl+Q` (close), `F1` (about).
- **Safety** — `starttime` guards against sending a signal to a process after
  PID reuse; when the window is not focused it does not query `/proc`.
- **Privacy** — a tab next to the process list (`Ctrl+P`, also in the menu) reads
  the `luna-security` state: microphone/camera/network activity, pending requests,
  saved decisions and recent log entries. The **Allow**/**Deny** buttons
  append the decision to the `decision` file, so the shell modal and this tab
  share a single source of truth. The application still requires no root.

## Running

```sh
cargo run --release --locked
cargo test --lib
cargo run --bin preview
```

Requires the Selene compositor. `cargo` fetches libLuna from the repository
https://github.com/LunaDesktop/libLuna.

Previews (`--bin preview`) save `docs/images/tasks-*.png` and use
artificial processes only so that the screenshots are deterministic.

## Settings

`~/.config/luna/tasks.conf`:

```ini
sort=cpu      # cpu | memory | pid | name | user
order=desc    # asc | desc
scope=all     # all | mine
charts=off    # on | off
```

The file contains only view settings — no process names or commands.

Details and privacy: [`docs/tasks.md`](https://github.com/LunaDesktop/monorepo/blob/main/docs/tasks.md).
