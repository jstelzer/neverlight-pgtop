# on layouts

The current/default layout is a POC I did while learning the ratatui draw/event loop.

## Dream functionality

Responsive, dynamic layouts.

Layouts are comprised of tabs,  which contain panes.

I'd like to select either and manipulate its size. Ideally just drag around edges  with a mouse.

Conceptually we could do an exmacs style set  of keybinds ala 

```tabs
|prefix | action|
-------------------
|C-t  n | new tab (prompt for its title)|
|C-t  d | delete current tab|
```


```pane 
|prefix|action|
------------------ 
|C-h  + | increase height|
|C-h - | decrease height|
|C-w + | increase width|
|C-w - | decrease width |
|C-w n | new pane (ask for its query) |
|C-w d | delete active pane  |
```

```layouts
|prefix|action|
------------------
|C-l  s | save layout (ask for name) |
|C-l l | load layout (present list of names) |
|C-l d | delete layout |
```

## On layouts 

The way i see this coming together is we save the default neverlight-pgtop configs/layouts in a consistent place.

perhaps under `~/.config/neverlight-pgtop`? 

then, we save layouts under `~/.config/neverlight-pgtop/layouts` as json files. We could add a `--layout` cli param to overrride the default saved value. This  would be nice for when we are connecting to an already poorly performing database so as not to immediately hammer it.

## On key bindings

The example was to illustrate my idea. Using those literal key binds will make running this in a ghostty in emacs more painful than it ought to be. 
See `../jps-emacs`. 

## on performance 

We currently create too  many connections. We should proabaly prepare statements and  use them on a shared pool so we're not making things harder on the db.


## Decisions (2026-12-14)

Tracked in #40.

- **Scheduler first (#35).** The pool is already shared and capped (4), and
  statements are already prepared once per connection (deadpool
  `prepare_cached`). The load comes from *when* queries run: every refresh
  fires every pane at once, and nothing stops the next refresh while the last
  is outstanding. One connection by default, one query in flight, skip a
  refresh that's still running, back off when slow. TLA+ model first. Custom
  panes multiply queries, so this lands before layouts.
- **Config in `~/.config/neverlight-pgtop` on every platform (#36)**, or
  `$XDG_CONFIG_HOME/neverlight-pgtop`. Layouts go in `~/.config/neverlight-pgtop/layouts/*.json`.
- **Layout model (#37).** A tab is a tree of splits; each leaf pane shows one
  catalog query. Today's tabs become the built-in default. `--layout <name>`
  at startup, plus a built-in minimal layout for a server already in trouble.
  Built: binary splits (`rows`/`columns`, `ratio` 1-99) so #38's grow/shrink
  is a ratio change; a pane may set `refresh_seconds` (panes sharing a query
  share one run at the shortest interval); `minimal` is Active Connections
  every 30 s; the Queries tab always follows the layout's tabs; a saved
  layout shadows the built-in of its name. Format and checks:
  `crates/core/src/layout.rs`; query names and geometry:
  `apps/tui/src/layout.rs`.
- **Keys (#38): a layout mode, not Ctrl prefixes.** C-h, C-w, C-t and C-l all
  belong to Emacs/ghostel. One plain key enters layout mode, plain keys act
  until Esc, and bindings are configurable. Built: `w` enters; Emacs's
  window keys without `C-x` (2 3 0 1 o O ^ v } {), t/T tabs, s/l/d
  layouts, ? help; `layout_keys` in the config rebinds them. neverlight-pgtop now
  ignores Ctrl and Alt chords entirely (it used to read C-w as w). Edits:
  `crates/core/src/layout_edit.rs`; the mode: `apps/tui/src/layout_mode.rs`.
- **Mouse (#39)** drag-to-resize, opt-in so terminal text selection still
  works. Built: `"mouse": true` in the config. neverlight-pgtop used to capture the
  mouse always and handle none of it, so selection was already lost; now
  it's captured only when asked. Click focuses a pane; dragging a border
  sets that split's ratio (`layout_edit::set_ratio`, same 5% floor as the
  keys); unsaved until layout mode's save. `apps/tui/src/mouse.rs`.
