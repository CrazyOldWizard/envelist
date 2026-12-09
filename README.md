# Envelist

A minimal notes + todo desktop app: plain-text entries with a checkbox, archived
when done, and a small local report. Built in Rust with `eframe`/`egui`.

Local only: no accounts, no network, no sync, dark theme only.

The name is *envelope + list* — a plain envelope of list items, written in Rust.
The mock's wordmark still reads "Entries"; the rename is deliberate.

## Run

```sh
cargo run --release
```

The binary is `target/release/envelist.exe`. Requires Rust stable with the MSVC
toolchain (Windows). The window is fixed at 1000×680 with native decorations and
cannot be resized.

## Routes

The left rail is the only navigation.

| Route | What it shows |
|---|---|
| `/todo` (default) | Open todos with a checkbox and compact age |
| `/notes` | Plain text rows, no checkbox, relative time |
| `/archived` | Done todos, read-only, restore on hover, archive search |
| `/reports` | Four counters, completed-per-day chart, CSV export |

Archiving is derived: a done todo appears under Archived because `done` is true.
Nothing is destroyed by ticking, and restoring is the inverse of ticking.

## Keyboard

| Key | Action |
|---|---|
| `Enter` | Save the composer entry and open the next line |
| `Esc` | Close the composer (clears the field) |
| `Ctrl+Z` | Undo the last tick, within 5 s |
| `Ctrl+K` | Search — stub; the search screen is not designed |
| `Ctrl+N` | New note (jumps to Notes and focuses the composer) |
| `Ctrl+R` | Run the report (jumps to Reports and refreshes it) |
| `Ctrl+Shift+R` | Restore the hovered archived row |
| `Backspace` | Delete the hovered archived row permanently |

`Ctrl` is shown because the app targets Windows; `Cmd` works too on macOS.

## Where data lives

`%APPDATA%\Envelist\envelist.json` (`dirs::data_dir()`), written atomically after
every change.

On first launch the app also looks for the pre-rename store at
`%APPDATA%\Entries\entries.json`; if the new file is missing and the old one
exists, it is read once and written to the new location. The old file is left
untouched, so nothing is lost by renaming.

The file is a plain `{ version, entries }` document:

```json
{
  "version": 1,
  "entries": [
    {
      "id": "…",
      "text": "Buy oat milk",
      "kind": "todo",
      "done": false,
      "created_at": "2026-05-12T09:30:00Z",
      "done_at": null
    }
  ]
}
```

## Reports

Period select cycles **7 days** (default) → **30 days** → **all time**. Counters:

- **Completed** — todos with `done_at` inside the window
- **Still open** — every open todo, with how many are older than a week
- **Notes written** — notes created inside the window
- **Avg. time to done** — mean `created_at → done_at` for completions in the window

Delta lines compare against the immediately preceding window of the same length;
for all time they read `all time`. The chart has one column per local day, today
in Primary and other days in Selected. All-time charts longer than 31 days scroll
horizontally.

**Export CSV** writes the current report (period, four counters, one row per day)
as RFC 4180 CSV through a native save dialog.

## Design provenance

The design source is committed at [`design/Simple Note App.figcraft`](design/Simple%20Note%20App.figcraft)
(a ZIP containing `document.json` and `thumbnail.png`; copied verbatim from
`C:\Users\Public\Documents\Simple Note App.figcraft`, SHA-256
`B8FCE6DC0BDCDFDC5CD64F101990BE6BF9DAD4DDD6EC1FFF2C12A25F7501A701`, saved 2026-12-09 13:38).
It is kept for provenance and inspection only — the build never reads it.

- Page `01 · App` → `Todo` (269), `Notes` (332), `Archived` (404), `Reports` (471),
  `Entry states` (578), `Empty states` (605), `Handoff` (619)
- Page `00 · Design System` → tokens/variables, type styles, and the seven
  components: Button (190), Checkbox (196), Tab (204), Input (215), Entry row
  (230), Icon (262), Stat card (211)

`figcraft.connect.json` maps those nodes to the Rust files that implement them.

### Deliberate differences from the pasted handoff

- **`Text subtle` is `#A0A6AF`**, the Theme variable in the file. The handoff
  text's `#80848E` is the older Discord value, which is 3.38:1 on Background and
  fails the brief's WCAG AA requirement; `#A0A6AF` is 5.16:1.
- Mock hints that reference actions outside the brief (`⌘S save`, `⌘⇧A archive`,
  "Saved reports: none yet") are replaced with the real bindings.
- The Archived mock's inline `Search archive…` filter is implemented; `Ctrl+K`
  remains a stub because the search screen is not designed.
- Reports keeps the designed **Run report** button and adds a Secondary
  **Export CSV** next to it, because export is required but has no designed
  control.
- The design's stat-card master is 200×100; the Reports instances (and this app)
  use 172×100.
- No drop shadows are drawn anywhere, per the brief, even though the
  Foundations page defines elevation styles.
- Buttons grow their hit area to 44 px tall, and checkbox hits to 44 px wide, as
  the brief asks. Tabs cannot reach 44 px vertically without overlapping, so
  their hit area is 204×40 (the 36 px row plus the 4 px gap).

## Accessibility

- All text tokens are checked against WCAG AA in `theme::tests`
  (4.5:1 text, 3:1 large text and controls).
- Focused controls draw a 2 px Primary focus ring.
- Icons are Lucide at 16 px / 1.5 px stroke; no emoji and no hand-drawn paths.

## Out of scope (not designed)

The `Ctrl+K` search screen, Notes/Reports empty states, and a "delete
permanently" confirmation dialog. Mobile/responsive layouts are out of scope by
design.

## Fonts

Inter (SIL OFL 1.1) and JetBrains Mono (SIL OFL 1.1) are bundled under
`assets/fonts` with their licence files.
