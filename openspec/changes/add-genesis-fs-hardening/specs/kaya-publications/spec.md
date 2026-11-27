## ADDED Requirements

### Requirement: Publication writes are atomic and collision-free

The publication build SHALL stage every written page at a uniquely named
sibling path of the target (never a fixed `<target>.tmp`), SHALL open the
staging path without following symlinks, and SHALL rename the staged bytes
over the target as the only visible step, so a reader of the tree observes
the previous bytes or the complete new ones — never a truncated page, and
never the staged bytes of a concurrent build.

#### Scenario: concurrent_builds_do_not_share_a_staging_path

- **WHEN** two kaya builds write the same page in the same tree concurrently
- **THEN** each build stages at its own uniquely named sibling path and the
  final target bytes are one complete build's page

#### Scenario: staged_write_does_not_follow_a_swapped_link

- **WHEN** a symlink is placed at the staging path before the build writes
- **THEN** the staged write does not follow the link; the write lands in the
  staging file the build itself created

#### Scenario: existing_page_shape_is_unchanged

- **WHEN** a page is built and written as before the change
- **THEN** the target file's bytes are byte-identical to the pre-change
  build and every existing kaya-publications scenario passes unmodified
