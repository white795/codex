# CxLine fork maintenance

This repository keeps the upstream-compatible Codex version in Cargo metadata and adds a
separate user-visible CxLine revision. It is intentionally maintained for WSL/Linux x86_64 only.

The [latest installed release](https://github.com/white795/codex/releases/tag/cxline-v0.180.0.1)
is `0.180.0+cxline.1`. The next revision targets `0.180.0+cxline.2` on `cxline/0.180.0`,
based on `rust-v0.180.0` (`cc8ab2ea5654c15673ca3095fee461c88429a0c3`). The [archive index](README.md) links
to the earlier migration and release records.

## Version convention

- Active upstream compatibility version: `0.180.0`
- Planned CxLine display version: `0.180.0+cxline.2`
- Planned release tag: `cxline-v0.180.0.2`
- Last published and installed release: `0.180.0+cxline.1` (`cxline-v0.180.0.1`)

The release workflow rejects a tag when its upstream portion differs from
`codex-rs/Cargo.toml`, or when the built binary does not report the matching CxLine revision.
When moving to a new upstream release, reset the CxLine revision to `1`. Increment the revision
when publishing another customization based on the same upstream version, and update the
`CODEX_BUILD_VERSION` suffix to match before creating its tag.

`CODEX_CLI_VERSION` remains the upstream Cargo version in production and is used for update and
server-compatibility decisions. `CODEX_BUILD_VERSION` adds the CxLine suffix for user-visible
build identity. `CODEX_DISPLAY_VERSION` is the UI layout label. TUI unit tests intentionally pin
the CLI and display fixtures to `0.0.0`, matching upstream source snapshots even when the
maintenance branch starts from a versioned release tag. Do not pass the CxLine build suffix into
server-compatibility or protocol inputs. The upstream notice path distinguishes build metadata.

## Branch and CI strategy

### Composer effects in 0.180.0+cxline.2

The `A` shortcut in `/cxline` cycles the top-level `composer_effects` setting through
`adaptive`, `official`, and `off`. Save with `S`, then exit. Existing enabled configurations
default to adaptive. A missing or disabled CxLine configuration keeps official behavior.

Keep the adaptive animation independent of the one-shot Astra state. Use the same selected
model and effort as the status line. Honor the upstream animation and starfield switches.
The composer schedules frames only while idle, with focus and a true-color background.
At 75 columns with the default prompt, Astra places four stars on each rule and two after
the prompt. The meteor temporarily replaces nearby stars and counts against the two-highlight
limit. Verify clearing input, resuming, changing models, and entering Shell mode alongside
the Sixel regression below.

On 2026-12-31 the local TUI suite passed all 7,282 selected tests with seven skipped by default.
The run allowed local test sockets and disabled retries and snapshot updates. Both CLI version
and help tests, workspace formatting, and scoped TUI Clippy with warnings denied passed.
Local builds used `dev-small`. Interactive WSL verification of this revision is pending.

### Published release: 0.180.0+cxline.1

- Rust 1.99.1 matches the official tag. The lockfile uses 0.180.0 for all 182 workspace packages
  and retains the 1,350 sourced dependency records.
- Save and exit `/cxline` to update all resident conversation views. Git results belong to the
  requesting view and workspace. Use the workspace path selected by the upstream status surface.
- CxLine suspends an active MCP status-line reader while enabled. Disabling it restores the
  configured built-in items or MCP provider. Terminal-title configuration remains independent.
- Preserve the upstream composer layout, shortcut help, and Shell recognition. Keep transparent
  borders, effort markers and the light-red `! for shell mode` hint. It takes the place of the
  persistent status row while a Shell command is being composed.
- When a Sixel pet reserves the right edge, repaint the last composer cell on each interior row.
  This keeps fading Astra stars from clearing the image. Preserve the terminal replay assertion
  in `sparkle_redraws_leave_the_sixel_pet_intact` when updating the visual snapshots.
- Keep upstream `README.md` intact. The fork overview lives in [`.github/README.md`](../../.github/README.md)
  on customization branches. The GitHub landing page follows the repository's default branch.
  Review that setting and the repository description separately after publication.

On 2026-12-30 the strict local TUI suite passed 7,278 tests with seven ignored by default.
Snapshot updates and retries were disabled. The two CLI version/help tests, workspace formatting,
and scoped TUI Clippy with warnings denied also passed. Local Rust checks used `dev-small`.

The installed release is tagged at `70e2154c98`. The GNU packaging check uses fixture executables
and a local ripgrep fixture. It checks the archive layout, checksums, and rejection of a mismatched revision.
Only the hosted release workflow builds the real release binaries.

### Published release: 0.170.0+cxline.1

[Branch CI](https://github.com/white795/codex/actions/runs/44498366215) passed on retry.
[Release cxline-v0.170.0.1](https://github.com/white795/codex/releases/tag/cxline-v0.170.0.1)
was published on 2026-11-20 at `a98a33872a1971924ae174953d3d4d5f52938b75`.
The complete archive was installed under `~/.local/opt/codex-cxline/0.170.0+cxline.1/`.
Its SHA256 is `865d4d5fad2e6a79cc8089853101f4ac4c2b8cee6b0f133556c82edc1c0ae14e`.

The configuration-page header exposes the master switch. Press `T` to toggle, `S` to save,
then `Esc` to return to the conversation. Saved changes apply without restarting the client.
Disabling CxLine restores the official status line configured with `/statusline`; themes and
segment settings are retained. Exiting without saving retains the previous enabled setting.
The master switch controls status content; the selected composer and Shell visuals remain active.

Since 0.170, build and strip `bin/codex-exec-server` alongside Codex and the code-mode host.
Pass it explicitly to the package builder and set `CODEX_REPO_ROOT` for the packaging step.
The Cargo-only release workflow omits the separate native Linux voice runtime.

### Published release: 0.165.0+cxline.2

Shell mode uses the existing light-red accent for both composer borders, `!`, and the left-aligned
`! for shell mode` hint, while keeping the background transparent. It temporarily hides contextual
status and reclaims its row; exiting restores normal borders and the latest retained status.
Transient feedback, quit confirmation, and interactive transcript footers retain priority.
Shell recognition, key handling, and command submission keep their existing implementation.

The final Shell styling passed 37 focused tests, strict scoped Clippy, and formatting checks.
Revision preparation passed three TUI version tests and two CLI version/help tests.
The exact tag commit passed [branch CI](https://github.com/white795/codex/actions/runs/42570139259).
The [release workflow](https://github.com/white795/codex/actions/runs/42581295172) succeeded after
rerunning the original failed run, whose V8 download had returned HTTP 504. No tag was moved.
The published complete archive was verified and installed in its own version directory.

### Published release: 0.165.0+cxline.1

The initial port reapplies `rust-v0.161.0..cxline-v0.161.0.1` onto the official 0.165.0 tag,
preserving the full editor, live footer, asynchronous Git, composer visuals, and Fast display.
Its successful [branch CI](https://github.com/white795/codex/actions/runs/40985966965) and
[release workflow](https://github.com/white795/codex/actions/runs/40993418880) cover the tagged commit.
The workflows use upstream's pinned Rust 1.99.1; complete packages follow the upstream layout
without the retired patched zsh. Historical local verification remains in the migration record.

### Completed release: 0.159.2+cxline.2

The `cxline/0.159.2` branch reapplies the maintained customization onto `rust-v0.159.2`
(`ff6aec96948b70d94983af2641a6b67c94faeff5`). It keeps the full CxLine configuration UI,
themes, persistence, runtime footer, rate-limit and asynchronous Git segments, plus the selected
composer/input visuals. Missing or disabled CxLine configuration preserves the official status
line. No reasoning translation, CJK cursor patch, thread-deletion patch or new Cometix feature is
included.

The `.1` candidate completed the initial migration. The accepted `.2` follow-up keeps the same
upstream base and adds two user-visible refinements: the composer again uses a transparent
background with horizontal borders and a normal `❯` prompt, and CxLine renders an effective Fast
state as `<model> · <reasoning> fast`. The official Max `›` and Ultra `»` prompt accents remain
unchanged. The exact `.2` tag commit passed
[branch CI](https://github.com/white795/codex/actions/runs/37741875025), and its
[release workflow](https://github.com/white795/codex/actions/runs/37746114670) published the
complete package successfully.

### Workflow policy

- Keep `main` aligned with `openai/codex`.
- Maintain customization branches as `cxline/<upstream-version>`; do not merge them into `main`.
- `.github/workflows/cxline-ci.yml` runs on pushes to `cxline/**` and checks formatting, the CLI
  build, scoped TUI Clippy, and the deterministic TUI/CxLine unit suite on Ubuntu 24.04.
- `.github/workflows/cxline-release.yml` builds only `x86_64-unknown-linux-gnu` and publishes only
  for a pushed `cxline-v*` tag.
- Keep upstream workflows unchanged as reference. They target OpenAI infrastructure and are not
  this fork's release gate.

When `main` is the default branch, GitHub may hide manual dispatch for fork-only workflows.
Keep these files on customization branches. After green branch CI, a tag push triggers
the release build, package verification, and publication. A local release-profile build is optional
diagnostic work and should run only when explicitly needed.

## Release checklist

1. Select the upstream version and CxLine revision, update `CODEX_BUILD_VERSION`, and confirm the
   tag, binary identity, Cargo version, and documentation all agree.
2. Confirm `cxline-ci` is green for the exact commit that will receive the tag.
3. Create an annotated `cxline-v<upstream-version>.<revision>` tag on that commit and push only the
   new tag. After the final 0.180.0 revision 2 commit passes branch CI, run

   ```bash
   git tag -a cxline-v0.180.0.2 -m "Release Codex CxLine 0.180.0+cxline.2"
   git push origin cxline-v0.180.0.2
   ```

4. Confirm the tag-triggered workflow validates the tag, builds the WSL/Linux package, and publishes
   the GitHub Release successfully.
5. Download `SHA256SUMS` with the complete archive and verify the archive before extraction.
6. With an isolated `CODEX_HOME`, verify the package version and required `codex`,
   `codex-code-mode-host`, `codex-exec-server`, `bwrap`, `rg`, and manifest files. Do not require
   the retired patched zsh. Then check startup, `/cxline`, save-and-switch, master-switch
   disable/re-enable, input behavior, Fast display, and `/daemon` as relevant to the change.
7. Back up the active configuration, install into a new immutable version directory, test with the
   existing `.codex`, and repoint `current` only after acceptance. Keep the previous directory.
8. Add or update the release handoff only after publication. Record the immutable commit and tag,
   Actions runs, checksum, installation result, manual acceptance, and known limitations.

The maintainer decides when to push the branch and publish a tag.
Never move or recreate a published release tag. A documentation-only archival commit after
publication does not require a new tag.

## Artifacts

Each tagged release publishes:

- `codex-cxline-x86_64-unknown-linux-gnu`: convenient standalone binary;
- `codex-cxline-x86_64-unknown-linux-gnu.tar.gz`: canonical package containing Codex and the
  bundled tools required by package-aware features such as `/daemon` → `Use this CLI build`;
- `SHA256SUMS`: checksums for both downloads.

The artifacts are unsigned. Download them only from this repository's GitHub Release and verify
the checksum. Prefer the complete archive; the standalone binary does not provide the package
layout or bundled tools.

## Testing notes

- Use `just test-tui-unit` for the deterministic TUI suite and the branch workflow as the
  canonical Ubuntu snapshot gate.
- Nextest resolves workspace metadata before selecting tests. An offline nextest run can need
  additional locked packages that a scoped `cargo test` did not use; populate the missing caches
  without regenerating the lockfile or changing dependency versions.
- The recipe changes only the test subprocess's color and terminal hints; it clears
  `NO_COLOR`, tmux, screen, and Zellij hints without changing ordinary `just test` or user settings.
- Generic unit snapshots use Linux's Ctrl+V image-paste hint. The separate terminal capability
  test checks the WSL Ctrl+Alt+V and Alt+V variants. Runtime detection remains enabled.
- The fork's scoped Clippy command uses `--no-deps -D warnings`: CxLine/TUI warnings remain
  errors. Do not carry old baseline warnings or compatibility workarounds into a new release
  without checking whether they still apply.
- Do not update snapshots merely because `codex-rs/Cargo.toml` contains a release version. TUI
  tests use the source-build fixture `0.0.0`. The active production compatibility version is `0.180.0`.
- When changing composer visuals, exercise normal, disabled, Bash, Luna Reserve, Max, and Ultra
  prompt paths. Upstream effort-tier rendering can override the normal prompt glyph.
- For Shell UI changes, assert cell colors and transparent backgrounds as well as text snapshots.
  Cover status-row removal, multiline/narrow input, footer priority, and restoration on mode exit;
  a border-color correction needs focused style checks even when snapshot text is unchanged.
- Update test extraction with the visual change: the first row is now a border, not the prompt,
  and `\n\n›` no longer delimits the composer. Check the draft or full composer frame explicitly;
  do not replace transcript/history echoes, inactive pane previews, or menu selection markers.
  Active composer and inactive pane prompts can use different glyphs in the same frame.
  RGB comparison fixtures
  should use the existing `terminal_palette::rgb_color` helper rather than bypassing the lint.
- Fixed-grid snapshots retain trailing spaces as part of their terminal-width assertions. Preserve
  that padding; run source whitespace checks separately from snapshot review.
- Multiline Vim samples must retain every restored input line plus both borders. Include clipboard
  and terminal key-sequence snapshots when reviewing composer changes; App/ChatWidget/startup
  filters do not cover them. After snapshot-only corrections, rerun affected cases with updates
  disabled and report the initial full run and focused recheck separately.
- Use `selected_model_and_effort()` and `processing_tier_display_name()` for Fast. The selected
  model must match the accepted model. Compare the catalog name with `fast` ignoring case so a
  provider-specific tier ID or a staged Cloud model change cannot produce a misleading label.

## Updating from upstream

For each selected stable upstream tag:

1. Select a stable upstream release, update local `main` from `upstream`, and verify the unmodified
   tag before beginning customization work.
2. Create `cxline/<new-version>` from the selected `rust-v<new-version>` tag. Do not merge that
   upstream release into the previous customization branch.
3. Review the previous customization range, then reapply small commits in functional order:
   statusline core, configuration UI, runtime entry, live base data, rate limits, asynchronous Git,
   input visuals, build identity, fork CI, and maintenance documentation.
4. Resolve against current TUI APIs instead of copying old central files wholesale. Treat App,
   ChatWidget, composer, footer, daemon, version, and event wiring as high-churn seams. Check whether
   upstream or Cometix already provides a better implementation, but merge neither source blindly.
5. Keep Cargo and protocol versions at the upstream value. Reset the CxLine revision to `1`, and
   verify production display identity separately from test-only source identity.
   Audit all workspace members reported by Cargo metadata, including implicit path members,
   before aligning release-tag lockfile versions; preserve every sourced external dependency.
6. Run focused tests as each stage lands, then one hosted branch quality gate on the final
   candidate. Recheck official status-line behavior with CxLine disabled.
7. After green branch CI, use the hosted tag workflow for the normal release. Build locally only
   when diagnosing packaging or when explicit pre-tag verification is desired. Verify the published
   complete archive before installing it into a new version directory.

The current published range is `rust-v0.170.0..cxline-v0.170.0.1`. It includes the master switch
and the Shell UI from `rust-v0.165.0..cxline-v0.165.0.2`. The complete 0.159.2 range is
`rust-v0.159.2..cxline-v0.159.2.2`. The `.2` follow-up alone is
`cxline-v0.159.2.1..cxline-v0.159.2.2`. See the release handoff for the commit sequence and lessons
to carry into the next upstream migration.

## Personal installation and rollback

Install complete archives under versioned directories:

```text
~/.local/opt/codex-cxline/0.161.0+cxline.1/
~/.local/opt/codex-cxline/0.165.0+cxline.1/
~/.local/opt/codex-cxline/0.165.0+cxline.2/
~/.local/opt/codex-cxline/0.170.0+cxline.1/
~/.local/opt/codex-cxline/0.180.0+cxline.1/
~/.local/opt/codex-cxline/0.180.0+cxline.2/  # after release and package verification
~/.local/opt/codex-cxline/current -> 0.180.0+cxline.1/
~/.local/bin/codex-cxline -> ~/.local/opt/codex-cxline/current/bin/codex
```

The archive has no enclosing directory; keep `bin/`, `codex-resources/`, `codex-path/`, and
`codex-package.json` together. Test the absolute `bin/codex` path with an isolated `CODEX_HOME`
before using the existing configuration. Repoint only `current` after acceptance, and retain the
previous version directory so rollback requires changing one symlink and starting a new process.

For the next revision, download and verify the complete package, then test it from
`0.180.0+cxline.2/` before switching `current`. Keep `0.180.0+cxline.1/` for rollback.
Source migration leaves the installed build and real client configuration untouched.

Suggested interactive Bash aliases remain:

```bash
alias codex='codex-cxline'
alias cx="$HOME/.local/bin/codex-cxline"
alias codex-default="$HOME/.local/bin/codex"
```

Both builds use the existing `~/.codex` unless `CODEX_HOME` is explicitly overridden. Switching
binaries does not roll back configuration or session data.
