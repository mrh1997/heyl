# heyl

Use the passwords in your [heylogin](https://heylogin.com) account from a shell, a script or an AI
agent: approved on your phone, and never written to disk by heyl.

```sh
uvx heyl get -l github.com -f password                              # print one password
uvx heyl run --project github.com/me/app/prod -- terraform apply    # run a command with its secrets
```

> **Unofficial.** heyl is not affiliated with, authorised by, or endorsed by heylogin. "heylogin" is
> a trademark of its respective owner. This is an independent reimplementation of the client
> protocol, built for interoperability, containing no code from heylogin's own clients. Please do
> not report heylogin service issues here.

**What changed lately:** see the [changelog](CHANGELOG.md). There is a new release every night that
something changed.

## Contents

1. [Running heyl](#1-running-heyl)
2. [Quick start: give a tool its secrets](#2-quick-start-give-a-tool-its-secrets)
3. [Reference manual](#3-reference-manual)
   1. [Concepts](#31-concepts)
   2. [Command line overview](#32-command-line-overview)
   3. [Global options](#33-global-options)
   4. [`heyl get`: read a login](#34-heyl-get-read-a-login)
   5. [`heyl run`: run a command with a project's secrets](#35-heyl-run-run-a-command-with-a-projects-secrets)
   6. [`heyl session`: manage sessions](#36-heyl-session-manage-sessions)
   7. [Session settings](#37-session-settings)
   8. [Auto-pairing](#38-auto-pairing)
   9. [Approving requests](#39-approving-requests)
   10. [JSON output](#310-json-output)
   11. [Exit codes](#311-exit-codes)
   12. [Environment variables](#312-environment-variables)
   13. [Notes heyl prints](#313-notes-heyl-prints)
   14. [Error messages](#314-error-messages)
4. [Security](#4-security)
5. [Troubleshooting](#5-troubleshooting)
6. [Changelog, further reading, license](#6-changelog-further-reading-license)

## 1. Running heyl

heyl is published on PyPI as the package `heyl`. The package contains only the compiled program,
no Python code, so any tool that runs PyPI command-line tools works. This guide always runs heyl as
**`uvx heyl`**, using [uv](https://docs.astral.sh/uv/getting-started/installation/):

```sh
uvx heyl --help             # run the newest heyl you have cached (downloads it the first time)
uvx heyl@latest --help      # check PyPI for a newer release first
uvx heyl@2026.11.26 --help  # run exactly this release
```

`uvx` keeps a cached copy, so after the first run it starts instantly and works offline (heyl itself
still needs the network). Alternatives:

| Tool | Run once | Install permanently | Then call it as |
|---|---|---|---|
| [uv](https://docs.astral.sh/uv/) | `uvx heyl …` | `uv tool install heyl` (upgrade: `uv tool upgrade heyl`) | `heyl …` |
| [pipx](https://pipx.pypa.io/) | `pipx run heyl …` | `pipx install heyl` (upgrade: `pipx upgrade heyl`) | `heyl …` |

If you install heyl permanently, drop the `uvx` from every example below. Plain archives with
checksums are also attached to each [GitHub release](https://github.com/mrh1997/heyl/releases).

| System | Processors | Also needed |
|---|---|---|
| Windows | x86_64, ARM64 | – |
| macOS | Apple Silicon only | – |
| Linux | x86_64, ARM64 | A keychain offering the *Secret Service* (GNOME Keyring, KWallet, …). For the approval window: `zenity`, or `kdialog` on KDE |

Processors from before about 2014 and the Raspberry Pi 4 or older are not supported.

`uvx heyl --version` prints the release (a date) and, for released builds, the commit it was built
from.

## 2. Quick start: give a tool its secrets

The fastest way in is to start the tool that needs secrets (an AI agent, a build, a dev server)
through heyl:

```sh
uvx heyl --session <toolname> run --optional --auto-pair --timeout 4h --project test.test -- <commandline>
```

Replace `<toolname>` with a name for the tool, e.g. `claude`, and `<commandline>` with the command
that starts it, with all its arguments, e.g. `claude --continue`. What the options do:

| Option | Effect |
|---|---|
| `--session <toolname>` | Use a session of its own for this tool. Your phone names it when it asks, e.g. `claude @ laptop`, so you always know who is asking |
| `run` | Start the command after `--`, with the project's secrets as environment variables |
| `--optional` | If heylogin has no login for the project yet, start the command anyway, just without extra variables |
| `--auto-pair` | If this computer has no such session yet, offer to create it on the spot |
| `--timeout 4h` | A session created now stays unlocked for 4 hours after each approval |
| `--project test.test` | The login holding the secrets is the one with the website `test.test`. Use your own project's address, e.g. `github.com/me/app` |

**The first time**, the session does not exist yet:

1. A window (or, without a desktop, the terminal) asks *Pair a new session "<toolname>" on this
   computer?*, shows the exact command that asked, and warns you. Choose **Pair** only if you just
   started this command yourself.
2. heyl shows a QR code. Scan it with the heylogin app on your phone. This pairs the new session
   **and** unlocks it.
3. heyl looks for a login with the website `test.test`. There is none, so it notes
   `no login matches project test.test; running without its variables (--optional)` and starts the
   tool.

**Later runs** reuse the session. Within 4 hours of the last approval nothing is asked. After that,
your phone and a small window ask for approval again before the tool starts.

**To actually hand over secrets**, create a login in the heylogin app:

1. Give it the website `test.test` (or whatever you passed to `--project`).
2. Add one **custom field** per environment variable: the field's name is the variable's name
   (`DATABASE_URL`, `API_TOKEN`, …), its value is the variable's value.

The next run puts those variables into the tool's environment. They never touch the disk, the
command line or your shell's history.

Put the command into a shell alias or script so you do not have to type it every time. To use your
passwords interactively instead, see [`heyl get`](#34-heyl-get-read-a-login).

## 3. Reference manual

### 3.1 Concepts

**Session.** A session is this computer's connection to your heylogin account. It is created once,
by scanning a QR code with the heylogin app, and your phone lists it as a device. Every session has
a name (also called its *slot*), its own keys, its own settings and its own entry in the app. The
default session is called `heyl`; select another one with `--session <name>` or `HEYL_SESSION`.
Give each agent or script its own session: your phone then tells you who is asking, and the agent's
settings (e.g. "ask every time") do not affect yours.

**Locked and unlocked.** A paired session starts **locked**: it can reach heylogin, but cannot
decrypt anything. When a command needs a secret, heyl asks your phone; once you approve, the session
is **unlocked** for the session's timeout (8 hours by default), and commands run without asking.
An unlock always ends at 02:00 the next day at the latest. An approval unlocks the whole account for
that session, not a single login or command.

**Vaults.** Your logins live in vaults: your `private` vault, your `inbox` (logins others sent you),
and one vault per organisation and team you belong to.

**Logins and fields.** A login has built-in fields (name, title, username, password, websites, note,
labels, …) and any number of **custom fields** you name yourself. `heyl get` prints fields; `heyl
run` turns a login's custom fields into environment variables.

What heyl does **not** do:

- **Create, edit or delete logins.** heyl only reads; use heylogin's own apps to change things.
- **List or search logins.** You name the login you want.
- **One-time codes (TOTP).**
- **Unattended use.** Somebody has to approve on a phone, at least about once a day. Servers and CI
  machines without a person nearby are not a supported setup.

### 3.2 Command line overview

```
uvx heyl [global options] get      -l <login> [-f <field>] [-v <vault>] [get/run options]
uvx heyl [global options] run      --project <project> [-v <vault>] [--optional] [get/run options] -- <command> [args…]
uvx heyl [global options] session  create [name] [--display <text>] [--timeout <duration>] [--strict] [--auto-extend] [--unlock]
uvx heyl [global options] session  list
uvx heyl [global options] session  unlock [name]
uvx heyl [global options] session  lock [name]
uvx heyl [global options] session  get [name] [setting]
uvx heyl [global options] session  set [name] <setting> <value>
uvx heyl [global options] session  remove [name] [--force]
uvx heyl --help | --version
```

`uvx heyl <command> --help` (e.g. `uvx heyl session create --help`) describes every option of a
command. Global options may also be written after the command.

### 3.3 Global options

| Option | Environment variable | Meaning | Default |
|---|---|---|---|
| `--session <name>` | `HEYL_SESSION` | Which session to use | `heyl` |
| `--wait <seconds>` | – | Give up waiting for a phone approval after this long (exit code 4). Applies to `get`, `run` and `session unlock` | wait indefinitely |
| `--ui window\|terminal` | `HEYL_UI` | Where to ask for approval: a window in front of everything plus a note in the terminal, or the terminal only. See [3.9](#39-approving-requests) | `window` |
| `--ui-cmd <command>` | `HEYL_UI_CMD` | Your own command to announce approval requests, instead of the window. See [3.9](#39-approving-requests) | – |
| `--ui-shell sh\|cmd\|powershell\|pwsh` | `HEYL_UI_SHELL` | The shell that runs `--ui-cmd` | `sh`; on Windows `cmd`, or `powershell` for a `.ps1` file |
| `--qr utf8\|ascii\|none` | – | How the pairing QR code is drawn in the terminal: compact block characters, twice-as-wide spaces (for odd fonts), or only the link | `utf8` |
| `--format human\|json\|json-pretty` | – | Output format. See [3.10](#310-json-output) | `human` |
| `--help`, `--version` | – | Help text; the release and commit | – |

Where a command takes a session name as an argument (`session unlock ci`), that name wins over
`--session`.

### 3.4 `heyl get`: read a login

```
uvx heyl get -l <login> [-f <field>] [-v <vault>]
```

#### Choosing a login, a field and a vault

| | By name | By id | If left out |
|---|---|---|---|
| **Login** | `-l` / `--login-title` | `-L` / `--login-id` | required |
| **Field** | `-f` / `--field-name` | `-F` / `--field-id` (custom fields only) | the whole login is printed |
| **Vault** | `-v` / `--vault-name` | `-V` / `--vault-id` | all your vaults are searched |

Name and id of the same thing cannot be combined (e.g. `-l` with `-L`).

- **Logins** match on their name, title or any of their websites. The match is exact, ignoring
  upper and lower case: `-l github.com` does not find `www.github.com`.
- **Fields** are `id`, `name`, `title`, `username`, `password`, `website`, `note`, `labels`,
  `created` and `edited`, plus the login's custom fields under their own names. Field names are case
  sensitive; if a custom field has the same name as a built-in one, `-f` means the built-in. Several
  websites or labels are printed separated by `, `.
- **Vaults** are named `private`, `inbox`, or by the name of the organisation or team.
- **Ids** are UUIDs, as shown in the `id` field and in `--format json` output.

#### What is printed

With `-f`, only the value goes to stdout, exactly as stored and without a trailing newline (except
when stdout is a terminal). Without `-f`, every non-empty field is printed as `name: value`,
**including the password**:

```
$ uvx heyl get -l github.com
id: f1bcfdf7-c3ca-4fc6-925d-f57d5e8919bd
name: GitHub
username: me@example.com
password: correct-horse-battery
website: github.com
API_TOKEN: ghp_…
```

A field that exists but is empty prints nothing and succeeds. A login, field or vault that does
not exist fails with exit code 2.

#### When several logins match

heyl does not stop and ask. It takes one and says on stderr how many matched. The order of
preference is:

1. active logins before archived ones, and archived before deleted ones (deleted and archived
   logins can still be read);
2. the private vault, then organisation, team, and inbox;
3. the most recently changed.

To be certain which login you get, use its id with `-L`.

#### In scripts

Messages and prompts go to stderr, so capturing stdout is safe:

```sh
TOKEN=$(uvx heyl get -l github.com -f API_TOKEN)          # sh, bash, zsh
$token = uvx heyl get -l github.com -f API_TOKEN          # PowerShell
uvx heyl --format json get -l github.com | jq -r .username
```

When the secret is meant for another program, prefer `heyl run`: the value then never passes
through your shell, its variables or its history.

`get` also takes the [get/run options](#get-and-run-options) `--strict`, `--auto-pair` and
`--timeout`.

### 3.5 `heyl run`: run a command with a project's secrets

```
uvx heyl run --project <project> [-v <vault>] [--optional] -- <command> [args…]
```

`heyl run` reads **one login**, the project's, and puts each of its **custom fields** into the
environment of a command. No `.env` file is needed, and nothing has to be listed in your repository.

#### Setting up the project's login

In the heylogin app, create one login per project, or one per environment of a project:

1. Give it a website that identifies the project, usually the repository address, optionally
   followed by the environment: `github.com/me/app/prod`.
2. Add one custom field per variable. The field's name is the variable's name, e.g. `DATABASE_URL`;
   mark secrets as protected if you like.

Only custom fields are used. The login's own username, password and note are ignored.

#### Running the command

```sh
uvx heyl run --project github.com/me/app/prod -- npm run deploy
```

The command gets your current environment plus the project's variables. It uses your terminal as
usual, and its exit code becomes heyl's, so existing scripts and makefiles keep working. heyl
keeps the values in memory only: not on disk, not on the command line, not in its own output.
Nothing heyl says goes to stdout; that belongs to your command.

The variables are visible to the command, not to the shell you type in. To use one in an argument,
let a shell started by heyl expand it:

```sh
uvx heyl run --project github.com/me/app -- sh -c 'curl -H "Authorization: $API_TOKEN" https://…'
```

#### Rules

- **Matching.** The project must equal the login's name, title or one of its websites, ignoring
  case and a leading `https://` or `http://`. `…/app` does not match `…/app/prod`.
- **Which vaults.** All except the inbox, which other people can send to. Limit the search to one
  vault with `-v <name>` or `-V <id>`.
- **Which logins.** Only active ones; archived and deleted logins are skipped. If several match,
  the private vault wins, then the most recently changed, and heyl says so on stderr. They are
  never merged.
- **Variable names.** Letters, digits and `_`, not starting with a digit, and no name twice.
  Otherwise heyl stops before your command starts.
- **Already set variables** are replaced by the project's value, with a note on stderr.
- **No matching login** is an error (exit code 2), and the command does not run, unless
  `--optional` is given: then the command runs with nothing added, and a note says so. Useful when
  not everyone working on the project has its login. Every other failure (not approved, unknown
  vault, bad field names) still stops the command.
- **A login without custom fields** is not an error: the command runs with nothing added, and a note
  says so.
- **Locking.** If the session is strict, it is locked again *before* your command starts, not when
  it ends.
- **Exit code.** Once the command has started, its own exit code is passed on. If it cannot be
  started, heyl exits with 127 (not found) or 126 (any other reason).

#### Letting an AI agent use it

Start the agent through `heyl run` as in the [quick start](#2-quick-start-give-a-tool-its-secrets),
or let the agent call heyl itself. For the latter, give it its own session and set `HEYL_SESSION` in
the environment it runs in. For Claude Code, that is `.claude/settings.json`:

```json
{ "env": { "HEYL_SESSION": "claude-code", "HEYL_AUTO_PAIR": "1", "HEYL_STRICT": "1" } }
```

Your phone and a window on your screen then say that *claude-code @ &lt;computer&gt;* requests
passwords. With `HEYL_AUTO_PAIR` the first use offers to create the session; with `HEYL_STRICT`
every use asks again.

- **Tell the agent to use `heyl run`, not `heyl get`.** What `get` prints ends up in the
  conversation, and so with the model's provider. With `run`, the value goes straight to the
  command, as long as the command does not print it.
- **Let it give up:** `uvx heyl --wait 120 run …` ends with exit code 4 after two minutes without
  an approval. Without `--wait`, heyl waits indefinitely.
- **A separate session is not a sandbox.** The agent runs as you, so nothing stops it from
  selecting your session instead, and while that is unlocked, nobody is asked. See
  [4.3](#43-what-heyl-does-not-protect-against).

#### Get and run options

Both `get` and `run` take these options about the session they read through:

| Option | Environment variable | Meaning |
|---|---|---|
| `--strict` | `HEYL_STRICT` | Lock the session again when this command has read its secrets, as a strict session always does. The session's own `strict` setting is not changed. A session created by `--auto-pair` in the same command *is* stored as strict |
| `--auto-pair` | `HEYL_AUTO_PAIR` | If the session does not exist on this computer, offer to pair it. See [3.8](#38-auto-pairing) |
| `--timeout <duration>` | `HEYL_TIMEOUT` | Only together with `--auto-pair`: the timeout of a session paired now. Ignored when the session already exists |

The environment variables take `1`/`0`, `on`/`off`, `yes`/`no` or `true`/`false`.

### 3.6 `heyl session`: manage sessions

Without a name, every `session` command acts on the selected session (`--session`, `HEYL_SESSION`,
or `heyl`).

| Command | What it does |
|---|---|
| `session create [name]` | Pair a new session by scanning a QR code with the heylogin app. It starts **locked**; with `--unlock`, the scan also unlocks it |
| `session list` | Show this computer's sessions: their state and settings |
| `session unlock [name]` | Ask your phone now, and wait for the approval. If it is already unlocked, says until when, without asking |
| `session lock [name]` | Lock now, and withdraw a pending request |
| `session get [name] [setting]` | Show the settings. Never asks your phone |
| `session set [name] <setting> <value>` | Change a setting |
| `session remove [name]` | Disconnect the session for good |

#### `session create`

```sh
uvx heyl session create                                   # the default session, "heyl"
uvx heyl session create ci --display "CI runner" --timeout 30m --strict
```

| Option | Meaning |
|---|---|
| `--display <text>` | The name your phone shows. Default: `<session> @ <computer>`, e.g. `heyl @ laptop` |
| `--timeout <duration>` | How long an approval lasts. Default `8h`, or `1m` with `--strict` |
| `--strict` | Lock again after every command that read secrets |
| `--auto-extend` | Each use extends the unlock instead of it expiring at a fixed time |
| `--unlock` | The pairing scan also unlocks the session |

heyl prints the QR code in the terminal and shows it in a window, together with a link. Scan it
with the heylogin app; if the code does not scan, open the link on your phone. Each session needs a
scan of its own. Creating a session whose name already exists on this computer fails with exit code
6.

#### `session list`

```
SLOT              STATE                     POLICY
heyl              unlocked until …          timeout 8h
claude            locked                    timeout 4h, strict
old               gone                      —
```

| State | Meaning |
|---|---|
| `unlocked until <time>` | Commands run without asking until then |
| `locked` | The next command that needs a secret asks your phone |
| `locked, request pending` | A request is waiting on your phone |
| `gone` | heylogin no longer knows this session, e.g. it was removed in the app. Remove it with `--force` |

With no sessions at all it says `No sessions on this machine.`

#### `session get` and `session set`

```sh
uvx heyl session get                    # every setting of the selected session
uvx heyl session get timeout            # one setting of the selected session
uvx heyl session get claude             # every setting of session "claude"
uvx heyl session get claude timeout
uvx heyl session set timeout 1h         # the selected session
uvx heyl session set claude strict on   # another one
```

`get` prints `setting=value` lines. The display name is shown as `<locked>`, because reading it
would need an unlock, and `get` never asks your phone. The settings are described in
[3.7](#37-session-settings).

#### `session remove`

Removing a session marks its device entry in the app as removed, deletes it at heylogin and
forgets its keys on this computer. Marking the device entry needs the session to be **unlocked**,
and `remove` does not ask your phone by itself: run `uvx heyl session unlock <name>` first,
otherwise it fails with `this session is locked` (exit code 4).

`--force` removes what it can even when that fails (for instance because the session is `gone`, or
was half-created). The device may then stay listed in the heylogin app until you remove it there;
heyl says what it could not clean up.

You can also remove a session as a device in the heylogin app, for example when a computer is lost.

### 3.7 Session settings

| Setting | Values | Meaning | Default |
|---|---|---|---|
| `display-name` | any text | The name your phone shows. Changing it needs an unlocked session | `<session> @ <computer>` |
| `timeout` | a duration: `90s`, `30m`, `8h`, or a bare number of minutes; at least one minute | How long an approval lasts | `8h`; `1m` for sessions created with `--strict` |
| `strict` | `on`/`off` (also `yes`/`no`, `true`/`false`) | `on`: lock again as soon as a command has read its secrets, so every command asks | `off` |
| `auto-extend` | `on`/`off` | `on`: the unlock window slides along with use, instead of ending a fixed time after the approval | `off` |

However long the timeout, every unlock ends at 02:00 the next day at the latest. The timeout is
enforced by heylogin's server, not by heyl.

A strict session that fails to read (for instance because there is no such login) stays unlocked
until its timeout.

### 3.8 Auto-pairing

`get` and `run` on a session that does not exist on this computer normally fail with exit code 2.
With `--auto-pair` (or `HEYL_AUTO_PAIR=1`) they offer to pair it instead:

1. heyl asks first, in a window or, without one, in the terminal (`Pair session "<name>" now?
   [y/N]`). The question names the session, the full command that asked, and the name your phone
   would show, and warns that this could be malicious software.
2. On **Pair** / `y`, heyl shows the QR code. The scan pairs **and** unlocks the session, and the
   command continues.
3. On **Cancel** / anything else, the command fails with exit code 4.

With nobody to ask (no window and no terminal) heyl refuses, also with exit code 4: a session is
never paired without a yes. `--timeout` and `--strict` set the new session's settings, as they do
for `session create`; `--timeout` is accepted only together with `--auto-pair`.

**Only say yes if you know what is asking.** See [4.3](#43-what-heyl-does-not-protect-against).

### 3.9 Approving requests

When a command needs access and the session is locked, three things happen at once: your phone gets
a request, the terminal says `approve on your phone (<session>)…`, and **a small window** opens in
front of everything, saying *&lt;display name&gt; requests passwords*. The window disappears when you
approve; *Cancel* aborts the command (exit code 4). This way you also notice requests from scripts
and agents whose terminal nobody is watching.

- **Only the terminal:** `--ui terminal`, or `HEYL_UI=terminal`. Where no window can open, such as
  over SSH or without a desktop, heyl does this by itself.
- **Limit the wait:** `--wait <seconds>`. Without it, heyl waits until you approve or cancel.
- **No request on the phone?** After 45 seconds heyl reminds you that the device may have been
  removed from your phone. See [Troubleshooting](#5-troubleshooting).
- **Your own notification:** `--ui-cmd <command>`, or `HEYL_UI_CMD`, replaces the window for
  approval requests. Pairing and the auto-pair question always use the built-in window.

```sh
HEYL_UI_CMD='notify-send "$HEYL_UI_HEADING" "$HEYL_UI_MESSAGE"' uvx heyl get -l github.com
```

Such a command:

- finds `HEYL_UI_SESSION` (the session's name), `HEYL_UI_HEADING` and `HEYL_UI_MESSAGE` in its
  environment;
- receives one line on stdin when the wait ends: `approved`, `timeout` or `failed`, after which
  stdin is closed. If it is still running five seconds later, it is terminated together with
  everything it started;
- may print `cancel` on stdout to abort the wait (exit code 4). Simply exiting early is fine and
  cancels nothing;
- runs in `sh`; on Windows in `cmd`, or PowerShell for a `.ps1` file. `--ui-shell` overrides that.

On Linux, the window is `zenity`, or `kdialog` on KDE. Whether it stays in front is up to your
desktop.

### 3.10 JSON output

`--format json` prints one compact JSON document per line on stdout, `--format json-pretty` the
same documents indented. The exact shapes may still change.

| Command | Document |
|---|---|
| `get` | An object with the fields the login has: `id`, `displayHeadline`, `title`, `username`, `password`, `websites`, `note`, `tags`, `customFields` (a list of `name` and `value`), `creationTime`, `editTime`, `changeTime`, `isDeleted`, `isArchived` |
| `get -f` | The value, as a JSON string |
| `run` | Nothing; stdout belongs to your command |
| `session list` | A list of objects: `slot` (the session's name), `known`, `unlockedUntil`, `unlockRequested`, `policy` |
| `session create` | Two documents: `{"pairingUrl": …}` while waiting for the scan, then `slot`, `sessionId`, `display`, `policy`, `unlockedUntil` |
| `session unlock` | `slot`, `unlockedUntil` |
| `session lock` | `slot`, `locked` |
| `session get` | `slot`, `settings` (the display name is `null`) |
| `session set` | `slot`, `key`, `value` |
| `session remove` | `slot`, `tombstoned` (device entry marked as removed), `deleted` (deleted at heylogin) |

```sh
uvx heyl --format json session list | jq -r '.[] | select(.unlockedUntil) | .slot'
```

Errors and notes are always plain text on stderr, so rely on the exit code.

### 3.11 Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | General failure: the keychain, memory locking, decryption, or anything not listed below |
| 2 | Not found: no such session, vault, login, field, setting or project login. Also: the command line could not be understood |
| 4 | Not approved: still locked when `--wait` ran out, or cancelled in the window or by `--ui-cmd`. Also: `--auto-pair` was declined, or there was nobody to ask |
| 5 | heylogin or the network reported an error, or the session no longer exists at heylogin |
| 6 | A session of that name already exists |
| 7 | A value is not acceptable: a bad setting value, timeout, id, project or variable name, or two options that exclude each other |
| 126, 127 | `run` only: the command could not be started, or was not found |

Once `run` has started your command, that command's own exit code is passed on.

### 3.12 Environment variables

| Variable | Same as | Meaning |
|---|---|---|
| `HEYL_SESSION` | `--session` | Which session to use |
| `HEYL_STRICT` | `--strict` | `get` and `run`: lock again afterwards, for this command only |
| `HEYL_AUTO_PAIR` | `--auto-pair` | `get` and `run`: offer to pair a session that does not exist yet |
| `HEYL_TIMEOUT` | `--timeout` | `get` and `run` with `--auto-pair`: the new session's timeout |
| `HEYL_UI` | `--ui` | `window` or `terminal` |
| `HEYL_UI_CMD` | `--ui-cmd` | Your own approval notification |
| `HEYL_UI_SHELL` | `--ui-shell` | The shell that runs it |

A command-line option wins over its variable.

**Sessions from the environment.** If any of `HEYL_TOKEN`, `HEYL_SESSION_KEY`, `HEYL_SESSION_ID`,
`HEYL_SLOTS` or `HEYL_DISPLAY_NAME` is set, heyl reads its session from these variables instead of
from the system keychain, and cannot create or store sessions. This exists for machines without a
keychain and is not otherwise supported; if heyl suddenly reports `HEYL_TOKEN not found` or
`headless mode cannot persist`, one of these variables is set by accident.

### 3.13 Notes heyl prints

These go to stderr and do not change the exit code.

| Note | Meaning |
|---|---|
| `approve on your phone (<session>)…` | heyl is waiting for your approval |
| `still waiting — if no prompt appeared, this device may have been removed from your phone; …` | 45 seconds without an approval. See [Troubleshooting](#5-troubleshooting) |
| `scan this with the heylogin app:` followed by a QR code and a link | Pairing. `(the code is shown in a window)` or `(no terminal to draw on)` replace the code where it cannot be drawn |
| `waiting for the swipe…` | heyl waits for the pairing scan |
| `paired session "<name>"; your phone shows it as "<display>"` | `--auto-pair` created the session |
| `<n> logins match; using the most recently changed. …` | `get`: several logins matched; see [3.4](#when-several-logins-match) |
| `<n> logins match this project; using <id> …` | `run`: several project logins matched |
| `login <id> has no custom fields; no variables added.` | `run`: the project login is empty |
| `<NAME> is already set in the environment; the project's value replaces it.` | `run`: a variable is overridden |
| `no login matches project <project>; running without its variables (--optional).` | `run --optional` found no project login |
| `warning: could not re-lock <session>: …` | A strict session could not be locked again. Your command still got its secrets; lock it with `session lock` |
| `could not read the slot's credentials` / `could not tombstone the device entry` / `could not delete the session: …` | `session remove --force` skipped a step; the summary line says what is left over |

### 3.14 Error messages

Every error is printed as `heyl: <message>` on stderr. `<name>` stands for a session's name.

#### Sessions

| Message | Exit | Meaning and what to do |
|---|---|---|
| `no session "<name>" on this computer: pair it with …` | 2 | The session was never paired here, or was removed. Check `session list` and `HEYL_SESSION`; create it with `session create <name>`, or add `--auto-pair` |
| `session slot "<name>" already exists; …` | 6 | `session create` with a name that is taken. Pick another name, or remove the old session first |
| `this session is locked; run heyl login again` | 4 | Not approved in time (`--wait` ran out), or a command that does not ask by itself (`session remove`, `session set display-name`) met a locked session. Run `uvx heyl session unlock` and repeat the command |
| `cancelled: the request was not approved` | 4 | *Cancel* was pressed in the approval window, or `--ui-cmd` printed `cancel` |
| `session "<name>" was not paired: declined` | 4 | You declined the `--auto-pair` question |
| `session "<name>" was not paired: no window or terminal to ask in. …` | 4 | `--auto-pair` had nobody to ask. Run `session create <name>` yourself |
| `this session no longer exists; run heyl session create again` | 5 | heylogin no longer knows the session (removed in the app). `session remove --force`, then create it again |
| `session "<name>" is not registered as a device, so the phone cannot show it; …` | 4 | The session's device entry is missing, so no approval can ever arrive. `session remove --force`, then create it again |
| `session slot "<name>" is unusable: …` | 7 | The session's data in the keychain is damaged. `session remove <name> --force`, then create it again |
| `this account has no META vault, so there is nowhere to register a device` | 1 | The account is not set up for devices. Open it once in heylogin's own app |

#### Settings

| Message | Exit | Meaning and what to do |
|---|---|---|
| `unknown setting "<key>"` | 2 | Use `display-name`, `timeout`, `strict` or `auto-extend` |
| `timeout cannot be "<value>"; expected a duration like 90s, 30m or 8h` | 7 | Not a duration |
| `boolean cannot be "<value>"; expected on or off` | 7 | `strict` and `auto-extend` take `on`/`off` |
| `the backend refuses an unlock timeout under 1 minute(s)` | 7 | Use at least `1m` |

#### Reading logins

| Message | Exit | Meaning and what to do |
|---|---|---|
| `a login is required: pass --login-title or --login-id` | 7 | `get` without `-l` or `-L` |
| `<option> cannot be used with <option>` | 7 | Name and id of the same thing were both given, e.g. `-l` and `-L` |
| `--vault-id is not a valid id` (also `--login-id`, `--field-id`) | 7 | Ids are UUIDs |
| `no vault matches` | 2 | No vault with that name or id. Names are `private`, `inbox`, or an organisation's or team's |
| `no login matches` | 2 | No login with that name, title or website (exact, ignoring case) |
| `no such field` | 2 | The login has no such field. Field names are case sensitive |
| `--project is not a valid project URL: it is empty` | 7 | `run --project` needs a value besides `https://` |
| `no login matches this project` | 2 | `run` found no active login for the project outside the inbox. Create one, or add `--optional` |
| `login <id> has a custom field named "<name>", which is not a valid environment variable name; …` | 7 | Rename the field in the app: letters, digits and `_`, not starting with a digit |
| `login <id> has more than one custom field named "<name>"` | 7 | Rename or delete one of them |
| `cannot run <command>: …` | 127 / 126 | `run` could not start the command: not found (127), or not executable (126) |

#### This computer

| Message | Exit | Meaning and what to do |
|---|---|---|
| `cannot lock memory, so a secret could be written to swap. …` | 1 | heyl refuses to run when it cannot keep secrets out of swap. Raise the limit: `ulimit -l unlimited`, or `LimitMEMLOCK=` in a systemd unit |
| `open the keychain entry failed: …`, `read from the keychain failed: …`, `write to the keychain failed: …`, `delete from the keychain failed: …` | 1 | The system keychain refused or is unavailable. On Linux, a Secret Service must be running; containers, minimal servers and SSH logins often have none |
| `read from stdin failed: …`, `write the prompt failed: …` | 1 | heyl could not ask a question in the terminal |
| `<VARIABLE> not found`, `write to the environment failed: headless mode cannot persist; …` | 2 / 1 | A session is being read from the environment; see [3.12](#312-environment-variables) |
| `could not start the async runtime: …` | 1 | The operating system refused resources heyl needs to start |

#### heylogin and the network

| Message | Exit | Meaning and what to do |
|---|---|---|
| `transport failure: …` | 5 | heylogin could not be reached, or its answer was unreadable. Check the network and proxy, and try again |
| `not authenticated`, `permission denied` | 5 | heylogin did not accept the session's credentials. If it persists, `session remove --force` and create the session again |
| `this client version is no longer accepted` | 5 | Update: `uvx heyl@latest …` or `uv tool upgrade heyl` |
| `backend rejected the request: …`, `backend error (grpc …): …`, `backend response is missing …` | 5 | heylogin reported an error, or answered unexpectedly. Try again later; if it persists, report it as a heyl issue |

#### Decryption

These mean that heyl could not make sense of data heylogin returned. They should not happen; if one
persists, please [open an issue](https://github.com/mrh1997/heyl/issues) with the message (it never
contains secrets). All exit with code 1, except where noted.

- `the unlock grant did not open with our session key`
- `the unlock grant names authenticator …, which the account does not list`
- `the backend did not reveal secretSalt for authenticator …`
- `no profile is unlockable with authenticator …`
- `a protected value is stored in a form heyl cannot read`
- `vault <id>: …`, for example `vault <id>: this vault is a legacy automerge document, which heyl
  cannot read`
- cryptographic messages such as `authentication failed` or `ciphertext too short: …`

#### Command line

Mistakes on the command line (an unknown option, a missing value, `--timeout` without
`--auto-pair`, `run` without a command after `--`) are reported with a short usage hint and exit
code 2. `uvx heyl <command> --help` shows what is accepted.

## 4. Security

### 4.1 What is stored on your computer

Your account's **secret key is never stored**, and neither are your logins. For each session, the
system keychain holds an access token, the session's private key, its id and its display name; plus
one list of the sessions' names. None of these can decrypt your vaults on its own.

When you approve on your phone, it encrypts the secret key for this one session and leaves the
result with heylogin. Every heyl command that reads a secret fetches it, uses it in memory, and
wipes it before it ends. Both halves are needed: heylogin holds an encrypted key it cannot open,
your keychain holds a key with nothing to open. Memory holding key material is locked so that it is
never written to swap, and core dumps are disabled on Linux and macOS; if memory cannot be locked,
heyl refuses to run.

### 4.2 What an approval grants, and when it ends

An approval unlocks **the whole account** for that session, not one login and not one command.
When the time is up, heylogin's server stops handing out the encrypted key. The limit therefore
does not depend on heyl, or on the computer it runs on: whoever steals your computer after the
unlock has ended gets nothing out of the keychain that decrypts your logins. While it lasts, they
have the same access as with an unlocked browser. Keep timeouts short, or use `strict` sessions,
where that matters, and remove a lost computer in the heylogin app.

### 4.3 What heyl does not protect against

- **Malicious programs running as you.** They can run heyl, choose any of your sessions and read
  whatever an unlocked one can reach; they may also read your keychain. Sessions and approvals keep
  *well-behaved* programs in check and make their requests visible. They do not contain hostile
  ones.
- **Pairing requests you did not expect.** With `--auto-pair`, any program that can run heyl can
  ask you to pair a new session, and a session you pair and approve can read your passwords. The
  question names the session and the command that asked. Say yes only if you started it yourself,
  and the session is one you meant to have and has never been paired on this computer before. If
  in doubt, cancel and run `uvx heyl session create` yourself.
- **A program that keeps the key.** While a session is unlocked, hostile software could extract the
  secret key and use it indefinitely. Locking or removing the session does not undo that; it takes
  renewing the keys of your heylogin account.
- **Whatever receives the secret.** `get` prints it, and `run` gives it to a command. Where it goes
  from there is up to them.
- **People who can write to your shared vaults.** In `run`, a custom field's name becomes a variable
  name. Anyone able to create a matching login can therefore set any variable for your command,
  including ones that load code, such as `PATH` or `NODE_OPTIONS`. Logins in your private vault
  take precedence and the inbox is not searched; if you do not trust everyone in a team, use
  `-v private`.

### 4.4 What heyl writes

heyl never creates, changes or deletes a login. The only thing it ever writes to your vaults is the
entry that lists its own session as a device. Logins are decrypted on your computer only;
heylogin's server holds nothing but their encrypted form.

The [design document](DESIGN.md#3-security-design) describes the concept in detail.

## 5. Troubleshooting

**`uvx: command not found`**: install uv first, see
[its installation guide](https://docs.astral.sh/uv/getting-started/installation/), or use
`pipx run heyl` instead.

**heyl seems out of date**: `uvx heyl` reuses the release it cached first. Run `uvx heyl@latest …`
once to fetch the newest.

**The QR code will not scan**: on a dark terminal it is drawn in inverted colours. Use the window,
switch the terminal to a light theme, or open the link printed below the code on your phone. If the
code looks distorted, try `--qr ascii`.

**The phone shows no request**: the device may have been removed in the heylogin app; heyl cannot
detect that while the session is locked. Run `uvx heyl session remove --force`, then create the
session again.

**A session is listed as `gone`**, or heyl says it no longer exists: it was deleted on heylogin's
side. Remove it with `--force` and create it again.

**The wrong session is used**: check `HEYL_SESSION` in the environment (`uvx heyl session list`
shows what exists).

**The keychain cannot be opened (Linux)**: heyl needs a running Secret Service. Containers, minimal
servers and SSH logins often have none.

**`cannot lock memory`**: raise the limit: `ulimit -l unlimited`, or `LimitMEMLOCK=` in a systemd
unit.

**No window appears (Linux)**: install `zenity` or `kdialog`. Whether the window stays in front is
up to your desktop.

For any other message, see [3.14](#314-error-messages).

## 6. Changelog, further reading, license

| | |
|---|---|
| [CHANGELOG.md](CHANGELOG.md) | What changed in each release, newest first. Entries above the first `## Release` heading are not released yet |
| [DESIGN.md](DESIGN.md) | Architecture, security design and plans |
| [HEYLOGIN_SPEC.md](HEYLOGIN_SPEC.md) | heylogin's protocol, as far as it is understood |
| [tools/README.md](tools/README.md) | Development tools |

Contributions are welcome as [pull requests](https://github.com/mrh1997/heyl/pulls).

Licensed under [Apache-2.0](LICENSE); see also [NOTICE](NOTICE).
