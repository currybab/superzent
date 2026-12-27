# Agent detection rules

These rule files tell what an agent CLI without lifecycle hooks is doing from what it
draws in the terminal. They are copied unmodified from
[herdrdev/herdr](https://github.com/herdrdev/herdr) (`distribution/agent-detection/`) and
are licensed under the Apache License 2.0; see `LICENSE-APACHE`.

- `antigravity`, `cline`, `droid`, `grok`, `hermes`, `kilo`, `kiro` and `qodercli` come from
  commit `fc0f99a5c54e40e60270c4f91c20ebaef03bb924`.
- The others come from commit `bce28752adb4eea0788013b9e2b0793d82737dfe`.

`src/screen_detection.rs` evaluates them with a matcher modeled on herdr's
`src/detect/manifest.rs`.
