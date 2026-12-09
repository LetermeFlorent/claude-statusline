# Changelog

All notable changes to this project are listed here, newest first. Versions follow the `version` in Cargo.toml and the git tag of the same name.

## 2.6.3 - 2026-12-09

- A single space between the `5h` and `7d` labels and their bar, as between the bar and its percentage.

## 2.6.2 - 2026-12-09

- The memory reads `G` in French too, instead of `Go`, and a value under 1 GiB reads in MiB (`512M/8G`).

## 2.6.1 - 2026-12-09

- The quota percentages are whole numbers again, and their colors follow the shown value. Every percentage, of a quota, of the disk or of the CPU, now follows its bar after a single space, with no padding.
- The memory and the compact context drop a decimal that is 0 (`8G`, `200k`).

## 2.6.0 - 2026-12-09

- The install scripts ask whether to show the RAM, the disk and the CPU, and whether the context is full or compact, when `statusline.json` is new. The answers are saved by the new `--configure` option.
- New setting `ctx_style`: `compact` shows only the context counts with one decimal (`61.2k/200k`), without the `ctx` label or the bar.
- On a light background, labels and numbers are drawn in near-black `#1F2328` instead of the terminal's default color, which could come out gray. `colors.ink_light` still overrides it.

## 2.5.2 - 2026-11-27

- New bar style: a thin line of 16 cells, `━` filled and `╌` empty, one color per bar chosen by its level, with a gray empty part. The percentage of a quota, of the disk and of the CPU is right-aligned after the bar. The decimals are shown as in 2.5.1.
- The settings `glyphs.half`, `gradient`, `system.gradient` and `colors.ctx_to_*` are gone, and `bar_width` now defaults to 16. A `statusline.json` written by an earlier version keeps its own glyphs and width until they are edited.

## 2.5.1 - 2026-11-26

- The quota percentages show a decimal only when the value really has one (`24%`, `25.3%`), instead of a constant `.0`.
- The cpu, disk and context percentages are whole numbers again, as in 2.4.0.

## 2.5.0 - 2026-11-25

- The quota percentages show one decimal.
- Fixed: the quota bars stayed at the old value after an account reset. A reset that reports a small percentage in the same window (under half of the stored one) is now accepted.
- README refreshed, and the dependabot configuration removed.

## 2.4.0 - 2026-11-17

- The subagent rows now come from a small Claude Code plugin, `subagent-rows`, since Claude Code 2.1.323 no longer reads `subagentStatusLine`. Each row under the prompt shows the agent's name, its model and effort with the effort colors of the bar, what it is doing, and the tokens it sent (`↑`) and received (`↓`) on the right. Cache reads are not counted as sent. When Claude Code leaves the effort out because the agent runs at the session's level, the effort of its last request is shown.
- `--install` writes the plugin next to the program, in `~/.claude/bin/subagent-rows`, and adds that folder to `CLAUDE_CODE_PLUGIN_DIRS` in the `env` block of `settings.json`, so every session of the account loads it. It removes a `subagentStatusLine` block that runs this program. `--uninstall` undoes both.
- The `statusline subagents` command is gone.

## 2.3.1 - 2026-11-15

- Each row of the subagent panel now ends, at the right edge, with the tokens the subagent sent (`↑`) and received (`↓`), summed over its whole transcript. Cache reads are not counted as sent.

## 2.3.0 - 2026-11-12

- New `statusline subagents` command for Claude Code's `subagentStatusLine`. It shows each subagent's model and effort in the subagent panel, with the effort colours.
- Install and uninstall now manage the `subagentStatusLine` setting. A value the user set themselves is left alone.

## 2.2.7 - 2026-11-05

- Each effort level has a color of its own that is easy to tell apart: green for `low` and `auto`, yellow for `medium`, orange for `high`, red for `xhigh`, magenta for `max`, and cyan for any other value. The letters keep a light gradient within that color.
- When the line is too narrow for the effort, the model name is drawn in the effort's colors, so the level still shows.

## 2.2.6 - 2026-11-05

- Trame is recognized (`TERM_PROGRAM=trame`). It follows the system theme, so the bar now does the same instead of assuming a dark background as for an unknown terminal on Windows. `statusline --theme` names the system theme as the source. This also lets `colors.ink_dark` and `colors.ink_light` be set safely under Trame, which matters because Claude Code dims the whole status line.
- The model name is no longer underlined.
- The model and the effort no longer get cut off at the end of the first line. Claude Code sets `COLUMNS` to the full terminal width but draws the status line with 2 blank columns on each side, so the line now fits in `COLUMNS` minus 4.
- In a very narrow terminal, once the bars are down to a single square, the `ctx` segment is hidden so that the quotas and the model still fit.

## 2.2.5 - 2026-11-05

- Only Ultra plans hide the `5h` segment. When Claude Code sends a seven-day window and no five-hour one, the line now reads `rateLimitTier` from `.credentials.json` in the account folder: a plan below Ultra (any tier without `max_20x`) keeps `5h` with an empty bar and `--`, and `q5_none@<tag>` is not written. When the file cannot be read, as with the macOS keychain, the segment is hidden as before.

## 2.2.4 - 2026-11-04

- Two sessions of the same account no longer make the quota percentages jump back and forth. Each Claude Code window sends its own copy of the limits, and an older copy used to overwrite a newer one in the shared state on every render. A live render now merges with what is stored: for the same reset time (within 60 seconds) the higher percentage wins, and a window whose reset time is earlier than the stored one is treated as stale and replaced by the stored values. Every session then shows the same numbers.

## 2.2.3 - 2026-11-04

- The shared state file is rewritten far less often. The disk and CPU baselines are refreshed when the last reading is 4.5 seconds old instead of 1, and `q_at@<tag>` is written again only when the quota values change or the stored time is 10 seconds old, so several sessions refreshing every 5 seconds no longer rewrite the file on nearly every render. `q_at@<tag>` never lags more than 10 seconds behind a live render.
- On Linux, `/proc/self/mountinfo` is read once per process instead of up to four times per render.

## 2.2.2 - 2026-11-03

- Plans with no five-hour limit, such as Ultra, no longer show a `5h` segment. When Claude Code sends a seven-day window and no five-hour one, the segment is hidden and `q5_none@<tag>` is written to the shared state, so the line stays the same when it is drawn from stored values. A plan whose five-hour window is only idle still shows `5h`.

## 2.2.1 - 2026-10-30

- The auto-compact marker is a dimmed `ª` against `ctx` again, as in 2.1.1, with no space between them. A marker set in `statusline.json` is drawn the same way, and an empty one still hides it.
- Releases are signed and published by CI. The release job signs the manifest with the key held in the `release` environment, checks the signature against the key embedded in the program, then publishes the release, so updates reach users with no step by hand. When the key is missing, the job leaves an unsigned draft for the signing scripts in `scripts/`, as before. A tag whose commit is not on `main` stops the job before signing.

## 2.2.0 - 2026-10-30

Changes since v2.1.1.

- Releases are signed. Each release carries `SHA256SUMS` and a `release-manifest` that binds the tag to every file and its SHA-256 hash, signed with an Ed25519 key kept outside GitHub (OpenSSH format, namespace `statusline-release`). `--update` checks the signature, the tag, the version and the hash before it runs or installs anything, and keeps the installed program on any doubt. The install scripts check the signature with the local `ssh-keygen` when it can, and fall back to the SHA-256 check with a warning when it cannot.
- Automatic updates are on by default again, now that every update is signed and checked. `"auto_update": false` in `statusline.json` turns them off, a `statusline.json` that cannot be read keeps them off, and `--update` still works by hand.
- Updates and installers are stricter: curl runs from the system folder and ignores `~/.curlrc`, the settings file is parsed strictly before it is rewritten, and three private backups are kept before it is swapped atomically.
- The state file and the session input are bounded and cleaned: regular files up to 1 MiB, no injected lines, no endless reset loop, terminal controls stripped from the model, effort and glyphs, and numbers that overflow are refused. Several sessions saving at once no longer lose each other's quotas.
- Windows binaries build repeatably and are attested, a native Windows on Arm binary is built, and the Windows executable is no longer kept in git.
- Readings are more accurate: the disk figure is busy time on the disk that holds the path, Linux containers show the memory of their cgroup limit, and free RAM works on kernels without MemAvailable.
- The background colour follows each terminal's own settings, WSL included, and `NO_COLOR` or `TERM=dumb` gives plain text.
- The install scripts run without a clone: download the script alone and it fetches the latest release. `install.sh --uninstall` and `install.ps1 -Uninstall` remove the bar from every account, and `--install` and `--uninstall` answer each settings case on its own.
- The program no longer ships in git: `install.ps1` downloads the Windows binary of the latest release and checks it, like `install.sh`. An upgrade means running the install script again, or letting the program update itself.
- The bar speaks French on a French system and English elsewhere: units read `7j`, `2j07h`, `1h20min`, `11,3/15,3Go`, `Md` and `maj` in French, and `STATUSLINE_LANG` forces `fr` or `en`. `--language` prints the one in use. The help, the messages and the install scripts follow the same choice.
- New `spend` segment, shown in place of `5h` and `7d` when the session holds only a spend limit, as behind a Claude apps gateway (`segments.spend` hides it).
- Colours fall back to the 256-colour palette when `COLORTERM` does not announce 24-bit colour, and `COLUMNS` makes the line drop details to fit.
- The context bar is measured against the real auto-compact threshold (including `modelSettings` and `workspace.project_dir`), warns from 70 % and 90 %, and a per-project cache keeps the threshold of several sessions. The auto-compact marker is now `~` followed by a space, and the optional `cold_cache_marker` shows `cold` when the prompt cache is not warm.
- Project files on network folders are left unread (UNC paths, network drives, NFS, SMB, autofs and similar mounts), so a stalled share cannot hold the bar.
- The look changed slightly: empty squares are dimmer, text keeps the terminal's default colour, the default cpu and context blues are lighter, and rounded token counts move to the next unit at 1000.
- `--demo` takes `low`, `warn` or `hot` and shows sample disk and cpu values, and `--bench` reports the time of each stage.
- New options: `--check` validates `statusline.json`, and metric names are read without case.
- The README, the install guide and the CI step names are in English, and the sources carry no comments.
- CI runs rustfmt, clippy and the tests on all six rows (Linux, macOS and Windows, each on x86_64 and arm64), runs both installer scripts against a local release, tests the self-update against a local release, and pins the rendered line for the dark and light palettes.
- Cargo.toml now declares `rust-version`, the licence (MIT), the repository and a description. SECURITY.md and an issue template are new. The program has one build dependency, `ed25519-compact`, compiled in; the binary still needs nothing at run time.

## 2.1.1 - 2026-10-20

- Fixes the Windows build. Since Rust 1.99, LLVM replaces the loop that measures a wide string with a call to `wcslen`. The Windows binary is linked without the C runtime, so `rust-lld` could not find the symbol and CI failed before it published anything. `wcslen` now sits next to `memcpy` and `memset` in the minimal runtime.
- This is the first published release with everything listed under 2.1.0.

## 2.1.0 - 2026-10-20

Tagged, but never published: the release job failed on the `wcslen` link error described under 2.1.1, so no binary was attached to it. Use 2.1.1 or later.

- The `statusLine` command is written as `~/.claude/bin/statusline.exe` on Windows and `~/.claude/bin/statusline` elsewhere. It holds on every PC whatever the user name, and the installers replace the old absolute path.
- Automatic updates: at most every 6 hours, the bar looks for a newer version on GitHub, downloads it in the background, replaces its binary and shows `update` at the bottom meanwhile. Setting `auto_update` to `false` in `statusline.json` stops the check. (Updates became opt-in after this version, see 2.2.0.)
- The installers repair stale paths left after an account migration.
- CI refuses a tag that does not match the version in Cargo.toml.
- The documentation was reviewed line by line against the code.

## 2.0.0 - 2026-10-07

- The bar is rewritten in Rust for Windows, Linux and macOS, with the same rendering and settings as the earlier binary. The Claude Code mod is removed: the bar is a program run through `statusLine`.
- The light or dark background is detected (host terminal, `COLORFGBG`, system theme), and `--theme` prints the one in use.
- Quotas are kept per account in the state file, and the auto-compact threshold is cached per session folder.
- `--install` merges the `statusLine` block into `settings.json` and refuses a file it cannot read.
- `install.sh` installs on Linux and macOS, using the published binary when the build fails. CI builds on the three systems and publishes binaries per tag.
