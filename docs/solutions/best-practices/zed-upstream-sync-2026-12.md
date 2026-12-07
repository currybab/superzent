---
title: "Zed upstream sync through 2026-12-05"
date: "2026-12-06"
category: best-practices
module: upstream-sync
problem_type: best_practice
component: tooling
severity: medium
applies_when:
  - "Starting the next zed-industries/zed upstream sync"
  - "Checking whether an upstream fix was already ported, skipped on purpose, or still pending"
tags:
  - upstream
  - zed
  - porting
---

# Zed upstream sync through 2026-12-05

This continues [the October sync](zed-upstream-sync-2026-10.md). That document's method, its traps and its list of local changes still apply. Its pending list is still open: nothing on it was ported in this sync.

## Where this sync stopped

- The fork's merge-base with upstream is still `be3a5e2c06` (2026-03-18). Fixes are ported by cherry-picking; upstream is never merged.
- This sync triaged the 816 upstream commits from `f16f9652ec` (2026-10-09) to **`c486b4eb19` (2026-12-05, #67872)**. Start the next sync from there: `git log c486b4eb19..upstream/main`.
- In this document, `#8x` after "fork PR" is a pull request in `currybab/superzent`. Every other number is an upstream pull request.
- Ported in nine fork PRs, 60 upstream PRs in total:

  | Fork PR | Area                                           | Upstream PRs                                                                           |
  | ------- | ---------------------------------------------- | -------------------------------------------------------------------------------------- |
  | #81     | Crashes, hangs, index corruption, memory leaks | #67104, #67581, #66474, #65693, #67356, #64818, #67160, #67812, #67818, #67378, #66158 |
  | #82     | Dependencies with advisories, bundled git      | #67264, #65956, #65997, #67708, #67423, #67872                                         |
  | #84     | IME input and terminal                         | #66821, #65610, #67471, #67254                                                         |
  | #85     | Remote (SSH) projects                          | #66360, #67751, #66525, #67269, #67277, #67336, #67440                                 |
  | #86     | Multibuffers with many files                   | #66959, #67574, #67791, #67805, #67804, #67424, #67584                                 |
  | #87     | Git panel, History tab, git graph              | #66278, #67110, #55294, #66242, #65734, #66226, #63322                                 |
  | #88     | Editor and language servers                    | #66732, #67795, #67248, #67513, #66983, #66977, #65856, #65829, #67021                 |
  | #89     | Markdown preview                               | #65437, #65474, #63940, #67392, #66467, #65795                                         |
  | #90     | Markdown redraws, agent thread saves           | #67255, #66015, #66683                                                                 |

- Each commit that was adapted by hand ends with a `Superzent:` note saying what was changed or left out.

## How the triage differed from October

1. Upstream commits were listed with the first line of their release notes, and commits whose PR number is already in the fork's history were dropped.
2. A script scored each remaining commit against fork HEAD: files missing in the fork, the `git merge-tree` result, and the share of the commit's removed, context and added lines that the fork already has. A low share of removed lines usually means the code was rewritten upstream after the fork froze.
3. Candidates were grouped by area, and each group became one PR.
4. Remote (SSH) fixes were ported this time, although October skipped them.
5. Where it was feasible, a test that fails without the fix was written or taken from upstream before the port. #67795, #67378, #66158 and most of the dependency updates have no such test.

## Traps found during this sync

- **A change in message order can break a test fixture far from the change:** #65856 sends requests and notifications to a language server in the order they were queued. Two `edit_prediction_context` tests then failed in CI, because their fake definition server kept one workspace-wide map of field name to type, where the first indexed file won. Run the tests of every crate that registers a fake language server after a change in `lsp.rs`, not only `lsp`, `editor` and `project`.
- **Cached views are not repainted in tests:** #67255 makes a Markdown view skip its redraw when nothing read it. A fork test that reads debug bounds then found none, because a reused cached view does not record them. Such tests need `window.refresh()` before they read bounds.
- **`cargo about` rejects a new license:** webpki-roots and webpki-root-certs are under CDLA-Permissive-2.0 from 0.26.9 on. `script/licenses/zed-licenses.toml` now allows it. Run `cargo about generate --fail -c script/licenses/zed-licenses.toml script/licenses/template.md.hbs` after a dependency bump; only CI's `check_licenses` catches this otherwise.
- **Git commands in `crates/git` tests:** clippy forbids `std::process::Command` and `smol::process::Command` there. Tests go through `repo.git_binary()?.build_command(args)`.
- **Fake language servers in remote tests:** the fork's remote tests need `.zed/settings.json` with `lsp.<name>.binary.path` set. Without it, upstream's test spins at full CPU instead of failing. Run cargo tests under `timeout`.
- **Upstream is on a newer release line of a dependency:** upstream moved Wasmtime 48.0.x forward for #65956. The fork is on 36, so it moved to the newest 36.0.x instead. Which 36.0.x release carries each fix was not checked.
- **Tests that hang or fail locally but not in CI:** tests that wait for real file system events hang on the maintainer's Mac (the worktree integration tests, and `test_file_status`, `test_git_repository_status`, `test_rename_work_directory` and `test_rescan_and_remote_updates` in `project`). The `workspace` persistence tests fail at random unless run with `--test-threads=1`. CI excludes `acp_thread`, `agent`, `agent_ui`, `collab`, `copilot` and `debugger_ui`, so ports into those crates are only checked locally.

## Skipped or dropped on purpose

- #65457 `remote_client.rs` handshake rewrite for reconnects on slow links: the fork's channel client is on an older base, and there was no real host to test a hand port against.
- #64744 percent-encoded SSH usernames: the bug is in the fork, but the fix changes how every `ssh`, `scp` and `sftp` command line is built. It only affects usernames with characters such as `\`, `/` or `@`.
- #65771 local files opening as empty buffers in remote workspaces: 30 files, built on workspace and sidebar code the fork lacks.
- #67638 collaborator cursor lookup on every frame: the fork has the same walk over all excerpts, but upstream's fix seeks by path key, which the fork's excerpts don't have. It needs its own implementation.
- #67776 one snapshot per excerpt on sync: the per-excerpt snapshot came from #52364, which the fork never took.
- #62800 repositories with the same folder name in the repository selector: an improvement rather than a fix, and it conflicts in four files.
- #67265 duplicated inlay hints after a language server restart: could not be reproduced. Upstream's test shows the old hints staying and the new server's hints never arriving, so the fork's refresh on restart differs from what the fix assumes.
- #65769 on-type formatting with a stale position after Enter: half of it builds on #61823, which the fork lacks.
- #67816 selectable Mermaid code: it reworks how rendered lines are recorded, in code the fork changed for its split view scrolling.
- #67779 preview theme for tables and code block controls: seven files, including shared `ui` components. It only shows when the preview theme differs from the editor theme.
- #66110 and #67092 agent tool call locations: the agent's tools and thread view have a different shape in the fork, the agent panel is off by default, and CI doesn't run those crates.

## Ported in part

- #51395: only the `edit_prediction_context` test fixture changes (type annotations per file in the fake definition server), which #65856 needs.
- #67356: without the parts for project skills, the commit template and the linked worktree `.git` read, which the fork lacks.
- #65693: the crash fix only.
- #67378: upstream's change was lockfile-only, on top of the crash-handler 0.8 bump (#63231) that the fork never took. The port takes crash-handler 0.6.3 to 0.8.1 and minidumper 0.9 to 0.11.
- #65610: only the `editor.rs` side, since the fork has no `LanguageAwareStyling`.
- #67708: the Windows-only `async-std` dependencies that upstream removed stay in place.

## Local changes on top of ported code

These are in addition to the list in the October document:

- `workspace/src/pane.rs` `add_item_inner`: `Event::AddItem` is also emitted when an existing item is reopened without a destination index, because the fork's automatic Markdown preview relies on it. Upstream's #65795 emits it only for new or replaced items.
- `project/src/git_store.rs` (fork PR #83): a commit whose data could not be read gets an answer instead of staying in the loading state, both for remote responses that leave commits out and for the local reader. One case is still open: after the `git cat-file` process dies, reads keep failing until the reader closes after 10 seconds of idle time.
- `project/src/search.rs`: `$1_old` still reads as a reference to a group named `1_old`. #66821 only stops non-ASCII characters from extending an unbraced capture reference.

## Not verified

None of this sync was checked in the running app, against a real SSH host or a real language server, and the performance fixes were not timed.

## Pending for the next sync

- Everything under "Pending for the next sync" in the October document.
- The 16 upstream commits after `c486b4eb19` are not triaged. One of them looks worth porting first: #67878 `0b8d056a5f`, which fixes macOS windows that stop updating after an external display wakes from sleep. It conflicts in `gpui_macos/src/window.rs`.
- #67638 and #64744 from the skipped list are real bugs in the fork that need their own implementation.
