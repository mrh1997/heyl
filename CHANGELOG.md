# Changelog

## Release 2026.12.27

- Known issue on Linux: another program on the same computer can cut heyl off from the system
  password store, so a command may fail (RUSTSEC-2026-0724). No secrets are exposed. The fix
  follows once the library heyl uses for the password store supports it.
- Updated the encryption, JSON and networking libraries heyl is built on, picking up published
  security fixes. This also unblocks the nightly releases, which had stopped since 6 December.
- The README is rewritten: it runs heyl as `uvx heyl` throughout, starts with a quick start
  that wraps a tool in `heyl run`, and has a full reference including every error message and
  what to do about it.
- `heyl get --auto-pair` and `heyl run --auto-pair` (or `HEYL_AUTO_PAIR=1`) offer to pair a
  session that does not exist on this computer yet. heyl asks first, with a warning, and then
  continues the command. `--strict` and `--timeout` set the new session's settings.
- A session that does not exist on this computer is now reported by name, with how to pair it,
  instead of as "access_token not found".

- The session you get without `--session` is now called `heyl` instead of `default`. An existing
  default session still works, but `heyl session list` shows it wrongly; to fix that, run
  `heyl session remove`, `heyl session remove default --force` and `heyl session create`.
- New sessions show up on your phone as `<session> @ <computer>` (e.g. `heyl @ laptop`), so
  sessions on different computers can be told apart. `--display` still overrides this.
- `heyl get --strict` and `heyl run --strict` (or `HEYL_STRICT=1`) lock the session again after
  that one command, without changing the session's `strict` setting.

- `heyl run --optional` runs the command without any added variables when no login matches the
  project, instead of failing with exit code 2.
- The PyPI page for `heyl` now only says "This is an internal project": heylogin does not
  permit public use of heyl, so it is no longer described or documented there.
- `heyl session get timeout` (or any other setting name) now reads that setting from the
  selected session, instead of failing with "access_token not found".

## Release 2026.11.26

- The README is now a user guide: installing, reading logins, `heyl run`, AI agents, sessions,
  approvals, scripting, troubleshooting, and what heyl's security does and does not cover.

## Release 2026.11.22

- Fixed the nightly release, which failed before building anything, so `heyl` is now actually
  published to PyPI (`uvx heyl ...`) and GitHub Releases. A GitHub release carries only the
  wheels, the per-platform archives and their checksums.
- Security: updated the bundled TLS library (rustls) and other dependencies to versions that
  fix recently published advisories.
- `heyl run --project <url>` now reads a single login — the one whose address is the project
  URL — and puts each of its custom fields into the command's environment (field name = variable
  name). The old `<project>#VARIABLE` login naming no longer works.
- Waiting for your phone now opens a small window on top of your other windows (`get`, `run`,
  `session unlock`, and the pairing QR code for `session create`), saying "<display name> requests
  passwords" for unlocks. It disappears once you approve,
  and Cancel aborts. On Linux it uses zenity or kdialog. `--ui terminal` turns it off, and
  `--ui-cmd` runs your own command instead for unlock requests.
- Nightly releases: when `main` has new commits, a 02:00 UTC run tags a date-versioned release
  commit and publishes it to PyPI (`uvx heyl ...`) and to GitHub Releases, for Linux, macOS
  (Apple Silicon) and Windows on x86_64 and ARM64.
- First release. Pair with your phone (`heyl session create`/`unlock`/`list`/`remove`), read a
  login or a single field (`heyl get`), and run a command with a project's secrets in its
  environment (`heyl run`). Sessions live in the OS keychain.
