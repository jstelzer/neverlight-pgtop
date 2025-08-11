## Next steps

- [x] Analyze how clorinde handles queries bundled in the same file.
- [x] Figure out what has to happen for the ui to work.
- [] Now that we exposed field metadata in queries, shoud we expose query metadata via clorinde as well?



## Notes / Proposed Plan: Multi-query SQL & UI Metadata

* __Bundling behavior__
  - Support multiple `--! query_name` blocks per `.sql` file.
  - Codegen keys modules by `query_name` (not filename) so Rust paths remain stable:
    - `clorinde::queries::database_sizes::...`
    - `clorinde::queries::table_bloat::...`
  - Deleting per-query files and consolidating into `queries/health-related.sql` should require no `pgtop` code changes if `--!` names stay the same.

* __Optional namespacing mode__
  - If needed to avoid collisions: `clorinde::queries::<file_basename>::<query_name>`.
  - Default recommendation: keep flat namespace for backwards compatibility.

* __Determinism & collisions__
  - Deterministic generation order (by file, then by block order).
  - Duplicate `--! query_name` across files: clear error (or opt-in namespacing).

* __Query-level metadata keys__ (encoded as SQL comments near each block)
  - `-- @description: ...`
  - `-- @tags: perf, health`
  - `-- @ui.title: ...`
  - `-- @ui.group: ...`
  - `-- @ui.refresh: 5s`
  - `-- @ui.sort: duration:desc`
  - `-- @ui.actions: view_sql, copy_row` (non-destructive by default)

* __Field-level (column) metadata keys__
  - `-- @col.<field>.format: duration|bytes|number|percent`
  - `-- @col.<field>.align: left|right`
  - `-- @col.<field>.width: 10`
  - `-- @col.<field>.truncate: 80`
  - `-- @col.<field>.badge: boolean`

* __UI usage in `pgtop` (now)__
  - Keep using `field_metadata()` for headers.
  - Add a small local `UiHints` map keyed by query name for title/group/refresh/sort/column hints.
  - Apply hints in `src/ui.rs` for table title, default sort, refresh cadence, formatting/width/truncation.

* __UI usage (later, upstream)__
  - Have clorinde parse these comment keys and generate `query_metadata()` alongside `field_metadata()`.
  - Replace the local map with `query_metadata()` when available.

* __Guardrails__
  - Keep `--!` names stable to preserve Rust paths.
  - Avoid duplicates; treat collisions as build-time errors unless namespacing is enabled.
  - Treat UI actions as hints; require confirmation for anything potentially destructive.

* __Next actions__
  - Consolidate health queries into `queries/health-related.sql` keeping `--! database_sizes` and `--! table_bloat` names.
  - Add `@description`, `@tags`, and a few `@ui.*`/`@col.*` hints to those blocks.
  - Extract a reusable header/width helper in `src/ui.rs` driven by `field_metadata()` and (for now) the local hints map.
  - Draft an upstream clorinde issue/PR proposal: multi-query parsing, metadata parsing, `QueryMetadata`/`ColumnMetadata`, and codegen API additions.

* __Mini example__
  -
    ```sql
    --! database_sizes
    -- @description: Sizes of all databases
    -- @tags: storage, health
    -- @ui.title: Database Sizes
    -- @ui.group: Health
    SELECT ...;
    ```

