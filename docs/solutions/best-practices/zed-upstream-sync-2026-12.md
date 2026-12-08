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

This continues [the October sync](zed-upstream-sync-2026-10.md). That document's method, its traps and its list of local changes still apply. After the triage, most of its pending list was ported too (see "Follow-up ports" below). What is left of that list is still open.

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

## Release baseline

From 2026-12-08 on, an upstream change is only considered for porting once it is in an upstream stable release. Preview releases and upstream `main` don't count.

- The baseline is **`v1.31.0`** (released 2026-12-02, branched from upstream `main` at `cd585371e8`, 2026-11-25). `v0.7.x` tags are Superzent's own.
- Check a commit with `git merge-base --is-ancestor <sha> v1.31.0`. A fix that was backported to the release branch has a different hash there, so also try `git log --oneline -1 --grep='#<number>' v1.31.0`.
- 19 of the upstream PRs ported in this sync are newer than `v1.31.0`. They were merged before this rule and stay:
  - In `v1.32.0-pre` only: #67356, #67378, #67392, #67440, #67471, #67513, #67574, #67581, #67584, #67708.
  - On `main` only: #67248, #67751, #67791, #67795, #67804, #67805, #67812, #67818, #67872.
- Not considered until they reach a stable release: #67638 and #67265 (preview only), #67776, #67816 and #67779 (`main` only), and the 16 commits after `c486b4eb19`.

## How the triage differed from October

1. Upstream commits were listed with the first line of their release notes, and commits whose PR number is already in the fork's history were dropped.
2. A script scored each remaining commit against fork HEAD: files missing in the fork, the `git merge-tree` result, and the share of the commit's removed, context and added lines that the fork already has. A low share of removed lines usually means the code was rewritten upstream after the fork froze.
3. Candidates were grouped by area, and each group became one PR.
4. Remote (SSH) fixes were ported this time, although October skipped them.
5. Where it was feasible, a test that fails without the fix was written or taken from upstream before the port. #67795, #67378, #66158 and most of the dependency updates have no such test.

## Follow-up ports (2026-12-06 to 2026-12-08)

After the triage, items from the October pending list and from the skipped lists were ported, one area per fork PR. That is 27 more upstream PRs:

| Fork PR | Area                             | Upstream PRs                                                   |
| ------- | -------------------------------- | -------------------------------------------------------------- |
| #92     | gpui                             | #58245, #58134, #53378, #52641, #58803                         |
| #93     | Editor                           | #52907, #60978, #60963, #58221, #55863, #61275, #53165, #61677 |
| #94     | Worktree                         | #58624, #61492, #57763                                         |
| #95     | npm and registry agents          | #60798, #53560, #61750                                         |
| #96     | Agent edits and MCP              | #54863, #53884, #54793                                         |
| #97     | Git graph without commits        | #58959                                                         |
| #98     | Git graph load errors            | #53320                                                         |
| #99     | Remote (SSH) usernames           | #64744                                                         |
| #100    | Saving read-only files           | #62921                                                         |
| #101    | Inlay hints at the end of a file | #64659                                                         |

- #60978 and #53320 were on no list. #60978 is the follow-up that repairs the swapped branches #52907 left in `toggle_diagnostics`. #53320 came out of a regression review of fork PRs #87 and #97: the fork discarded the exit status and stderr of `git log`, so a failed load looked like a repository without commits.
- #64744, #62921 and #64659 were on the skipped lists. A second look at every skipped item on 2026-12-08 found the pre-fix code of all three in the fork.
- That second look confirmed the reasons for #55124, #61562, #52158, #60960, #56715 with #61325, #52671 with #65546, #53362 and #65769. The MCP series (#52849, #61365, #62026, #51244), the workspace restore fixes (#54224, #60477, #63213), the git process perf changes, #62800, #66110 and #67092 were only checked for size and for the PRs they build on, not reproduced.
- Remote (SSH) fixes no longer rank below the rest. `.rules` still says to deprioritize them; that line is out of date.

## Traps found during this sync

- **A change in message order can break a test fixture far from the change:** #65856 sends requests and notifications to a language server in the order they were queued. Two `edit_prediction_context` tests then failed in CI, because their fake definition server kept one workspace-wide map of field name to type, where the first indexed file won. Run the tests of every crate that registers a fake language server after a change in `lsp.rs`, not only `lsp`, `editor` and `project`.
- **Cached views are not repainted in tests:** #67255 makes a Markdown view skip its redraw when nothing read it. A fork test that reads debug bounds then found none, because a reused cached view does not record them. Such tests need `window.refresh()` before they read bounds.
- **`cargo about` rejects a new license:** webpki-roots and webpki-root-certs are under CDLA-Permissive-2.0 from 0.26.9 on. `script/licenses/zed-licenses.toml` now allows it. Run `cargo about generate --fail -c script/licenses/zed-licenses.toml script/licenses/template.md.hbs` after a dependency bump; only CI's `check_licenses` catches this otherwise.
- **Git commands in `crates/git` tests:** clippy forbids `std::process::Command` and `smol::process::Command` there. Tests go through `repo.git_binary()?.build_command(args)`. A test that runs something other than git, such as a shell script standing in for it, needs `#[allow(clippy::disallowed_methods)]` on `new_command` with a comment.
- **A new public enum variant breaks a crate the port never touched:** #53884 adds `BufferDiffEvent::BaseTextChanged`. The fork's `git_ui/src/project_diff.rs` matches every variant, so CI's `clippy_linux` failed after clippy had passed on the changed crates. Run `./script/clippy` on the whole workspace before pushing a port that adds a public variant, field or function.
- **`SharedString` from a borrowed string:** in the fork, `From<&str>` for `SharedString` needs a `'static` string. Upstream code such as `line.as_str().into()` (#61275) becomes `SharedString::new(line.as_str())`.
- **An upstream fix can carry a bug of its own:** the Codex review found gaps that upstream has too in #52907, #57763, #61750, #53320 and #62921. Each has a fork commit on top (see "Local changes on top of ported code"). #61750 alone took four: starting an installed package directly loses what `npm exec` did for it.
- **macOS jobs cancelled without running:** when no hosted macOS runner is free, `run_tests_mac` is cancelled after 15 minutes with "The job was not acquired by Runner of type hosted" and an empty `runner_name`. `gh run rerun <run-id> --failed` starts it again. `gh pr checks --json bucket` reports such a job as `cancel`, not `fail`.
- **Fake language servers in remote tests:** the fork's remote tests need `.zed/settings.json` with `lsp.<name>.binary.path` set. Without it, upstream's test spins at full CPU instead of failing. Run cargo tests under `timeout`.
- **Upstream is on a newer release line of a dependency:** upstream moved Wasmtime 48.0.x forward for #65956. The fork is on 36, so it moved to the newest 36.0.x instead. Which 36.0.x release carries each fix was not checked.
- **Tests that hang or fail locally but not in CI:** tests that wait for real file system events hang on the maintainer's Mac (the worktree integration tests, and `test_file_status`, `test_git_repository_status`, `test_rename_work_directory` and `test_rescan_and_remote_updates` in `project`). The `workspace` persistence tests fail at random unless run with `--test-threads=1`. CI excludes `acp_thread`, `agent`, `agent_ui`, `collab`, `copilot` and `debugger_ui`, so ports into those crates are only checked locally.

## Skipped or dropped on purpose

- #65457 `remote_client.rs` handshake rewrite for reconnects on slow links: the fork's channel client is on an older base, and there was no real host to test a hand port against. The rewrite is about 580 lines.
- #65771 local files opening as empty buffers in remote workspaces: 30 files with 27 conflicts, built on workspace and sidebar code the fork lacks. It needs its own implementation.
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
- #53378: without the part that resumes follow-tail mode when a drag reaches the end, since the fork's list has no such mode.
- #61275: four of the five changes. The `multi_buffer` one is left out, because the fork sorts excerpts by a borrowed locator there.
- #61677: without the `apply_reused_chunk` and `text_finder` parts, which the fork lacks. Stale excerpts are removed by path.
- #57763: only the file name comparison. The fork already ignored every `.lock` file, so `index.lock` was not affected.
- #53560: only the prefix directory and `sanitize_path_component`. The fork's npx agent has no version field.
- #61750: the fork has no `bounded_npm_package_spec`, so the package is installed at the exact version the registry gives.
- #62921: without the parts for the `FormatAndSave` action and the `force_format` save option, which the fork lacks.
- #64659: only the two behavior changes. Upstream's rewrite of `lsp_to_project_hint` and the extra hint in the collab test are left out.

## Local changes on top of ported code

These are in addition to the list in the October document:

- `workspace/src/pane.rs` `add_item_inner`: `Event::AddItem` is also emitted when an existing item is reopened without a destination index, because the fork's automatic Markdown preview relies on it. Upstream's #65795 emits it only for new or replaced items.
- `project/src/git_store.rs` (fork PR #83): a commit whose data could not be read gets an answer instead of staying in the loading state, both for remote responses that leave commits out and for the local reader. One case is still open: after the `git cat-file` process dies, reads keep failing until the reader closes after 10 seconds of idle time.
- `project/src/search.rs`: `$1_old` still reads as a reference to a group named `1_old`. #66821 only stops non-ASCII characters from extending an unbraced capture reference.
- `editor.rs` (on #52907): turning diagnostics back on pulls them for every buffer of the editor. Upstream shows the old diagnostics until the next edit when the language server only answers pulls.
- `worktree.rs` (on #57763): the skipped git metadata names (`COMMIT_EDITMSG`, `FETCH_HEAD`, `ORIG_HEAD`, `BISECT_LOG`, `gc.pid`) are matched only directly in the git directory and in a linked worktree's `worktrees/<name>/` directory, so a ref such as `refs/heads/FETCH_HEAD` still reloads the repository.
- `project` registry npm agents (on #61750), four changes that bring back what `npm exec` did:
  - An executable is started with Node only when its shebang names node, or when it has no shebang and a JavaScript extension. A script with a shebang is started directly, except on Windows.
  - The install runs with the agent's environment, so `npm_config_registry` applies to it.
  - A package whose `bin` entries all point to one file is accepted, and the install directory's `node_modules/.bin` is first in the agent's `PATH`.
  - The install is skipped when the package is already installed at the requested version, so an installed agent starts without the registry.
- `git_ui/src/project_diff.rs`: `BufferDiffEvent::BaseTextChanged` (#53884) is matched and ignored, because a `DiffChanged` event follows it.
- `git_graph.rs` (on #63322): the view remembers that loading the selected commit's changes failed, loads them again on the next refresh, and logs the failure. `FakeFs::set_load_commit_error` exists for its test.
- `git/src/repository.rs` `stream_initial_graph_commits` (on #53320): stdout and stderr of `git log` are read at the same time. Upstream reads stderr after stdout, which hangs once git fills the stderr pipe.
- `editor` `all_buffers_read_only` (on #62921): the whole-editor check for formatting and saving covers only the editor's own read-only flag and a single read-only buffer. In a multibuffer each buffer is checked on its own, so one read-only file doesn't stop the others from being saved. Upstream stops them all.

## Not verified

None of this sync, the follow-up ports included, was checked in the running app, against a real SSH host or a real language server, and the performance fixes were not timed. No registry npm agent was started in the app after fork PR #95, and nothing was checked on Windows or Linux beyond CI's clippy.

## Pending for the next sync

- What is left under "Pending for the next sync" in the October document.
- The 16 upstream commits after `c486b4eb19` are not triaged, and none is in a stable release yet. One of them looks worth porting first once it is: #67878 `0b8d056a5f`, which fixes macOS windows that stop updating after an external display wakes from sleep. It conflicts in `gpui_macos/src/window.rs`.
- #67638 is a real bug in the fork that needs its own implementation. It is in the preview release only.
- #65457 and #65771 from the skipped list need a new decision now that remote fixes are no longer low priority. Both are large, and neither can be checked without a real host.
