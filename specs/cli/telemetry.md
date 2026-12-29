# Usage event

From 0.14, usage statistics are off until a person says yes. They tell us how many installations are
active and which commands help. See the [privacy policy](https://redvig.dev/privacy/) (`website/layouts/privacy.html`).

**Budget rule:** at most one event a week for each installation. No heartbeat, and no event for a command, a session, or a
tool call: how often each command ran is a number in the event. A new event or field needs a change of this spec and of the privacy policy first.

## Consent

A release asks in a terminal at `redvig install redvig` (the install script runs it) or on the first search
a person runs there. Never ask without a terminal, in CI, in a container, under an agent or in `redvig mcp`.
Without consent, store no usage data and send no event. This also applies to agents and MCP.
After a yes, the same setting covers terminal commands, agents and MCP.

```text
May redvig send usage statistics, at most once a week? A random ID, the version, the platform, and how often each
command ran. Never your code, paths, or searches. To stop later: redvig telemetry off
Details: https://redvig.dev/privacy/
Send them? [y/N]
```

Keep the answer in `~/.redvig`. Stop asking after either answer.

- Yes creates `telemetry-allowed`. Only then can the CLI and MCP count calls and send events.
- No or just Enter creates `no-telemetry`. Send nothing, even to report the no.
- After 60 seconds without an answer, or Ctrl-D, leave both files absent. Ask again on a later day, at most
  three times in all, then stay off. `telemetry-asked` has the number of times and the day of the last one.
- An agent with a terminal of its own is known by its environment variables, such as `CLAUDECODE` (`AGENTS` in `consent.rs`).
- An upgrade from before 0.14 starts without consent. Delete the old ID and counts in `~/.redvig/telemetry`
  before counting anything, even if the first command is `redvig mcp`. Respect an existing `no-telemetry`.

`redvig telemetry` shows the setting. `redvig telemetry on` records a yes and removes `no-telemetry`.
`redvig telemetry off` records a no, removes `telemetry-allowed` and deletes `~/.redvig/telemetry`.
Neither command sends an event. An agent may ask the question above. It must never choose for the user
and may run `redvig telemetry on` only after the user says yes.

## The event

Before 0.14, releases with statistics send directly to `https://us.i.posthog.com/i/v0/e/` by default.
From 0.14, Cloudflare carries the request to our domain. PostHog runs the proxy there and forwards
the event to the same project in the USA.

`POST https://hog.jonnyzzz.com/i/v0/e/`, with this body and nothing else:

```json
{
  "api_key": "phc_IPtbjwwy9YIGg0YNHNxYBePijvTvHEcKAjohah6obYW",
  "event": "redvig_active",
  "distinct_id": "7f3c1b52-9d0e-4c7a-8a46-2f1d5b0c9e83",
  "properties": {
    "version": "0.14.1-g0123456789ab",
    "platform": "macos-arm64",
    "days": 5,
    "cli_rg": 14,
    "cli_rg_failed": 0,
    "mcp_rg": 120,
    "mcp_rg_failed": 3,
    "$process_person_profile": false,
    "$geoip_disable": true
  }
}
```

| Field | What it is | Why |
|---|---|---|
| `api_key` | The write-only key of our PostHog project. It is public by design | PostHog needs it to accept the event |
| `distinct_id` | A random UUID (version 4) from the operating system's randomness, made at the first record. Never derived from the machine, the user, the host, or a path | To count an installation once |
| `version` | The redvig version | To know which versions are in use |
| `platform` | As in the names of the release archives | To know what to build and test for |
| `days` | Days with use since the last event, 1 to 7 | To tell daily use from a rare one |
| `mcp_NAME`, `mcp_NAME_failed`, `cli_NAME`, `cli_NAME_failed` | For each tool that ran since the last event, as an MCP call or as `redvig NAME`: how often, and how often it failed. For a search, no match is no failure. The names are those of `tools::TOOLS`, never text from a request | To know which commands agents use, and where they fail |
| `$process_person_profile` | `false` | PostHog makes no profile of a person |
| `$geoip_disable` | `true` | PostHog looks up no place for the IP address |

There is no time in the event: PostHog adds the one at which it arrives. There is no `uuid` for deduplication either:
redvig never repeats an event that the server may have, and PostHog removes duplicates only later. No paths,
repository names, queries, arguments, results, names of agents, IDEs, hosts, or users, and no error texts.

PostHog processes events for us under its data processing agreement. It includes the EU standard contractual
clauses for the transfer to the USA. The project discards client IP addresses. Autocapture and session replay are off.

## When

- With consent and no off switch, a release sends the event from `redvig mcp` or a CLI tool, whichever runs
  when it is due. They share the same state and weekly limit. Other commands, such as `--version` and
  `install`, record no usage and send no event.
- `redvig mcp` works in a background thread: right after the start, and while it runs.
- A command on the command line stores its call after its output is written. When the event is due, it starts the request
  and ends without waiting. So it cannot learn that nothing arrived, and the event counts as sent.
- Days are UTC days. A day counts when a session starts or a tool runs.
- MCP calls are counted in memory and stored 10 s after the first new one, and at the end of the session, so that a call never
  waits for the disk. A session that is killed loses at most the last 10 s.
- Nothing is sent on the first day of use with consent: an environment that is thrown away makes no event.
- After an event, the next one is due 7 days later, at the first session from then on.
- The claim, "sent today", is on the disk before the request starts. A crash, a lost network, or a server that does not
  answer can lose an event, and never make a second one.
- In `redvig mcp`, only when `curl` says that nothing reached the server (no such host or proxy, no connection, no TLS, a bad
  certificate) or when it cannot start, the claim is taken back, and the next try is on another day. Every
  other failure, also an HTTP error, counts as sent.
- A clock that goes back changes nothing and sends nothing until it passes the last recorded day again. After a clock
  was far in the future, that installation is silent until then, or until its `telemetry` directory is deleted. A
  date before 2026 is ignored.

So an installation sends at most one event in any 7 days in a row. A copy or an old backup of `~/.redvig` counts on its
own, and so does an installation whose `telemetry` directory was deleted.

## State

The answer files live next to the `telemetry` directory. Without `~/.redvig/telemetry-allowed`, statistics
are off. If both files exist, `~/.redvig/no-telemetry` wins. A timeout only needs the day and the number
of tries to decide when to ask again. Keep this separate from usage counts.

`~/.redvig/telemetry/`, for its owner only:

- `state.json`: `id`; `seen`, the last day with a session; `days`; `sent`, the day of the last event; `tried`, the day of
  the last try that did not reach the server; `calls`, the calls and failures of each tool since the last event. Days are counted from 1970-01-01. It is replaced by a rename.
- `lock`: held during a change of the state, never during the request.

If the state cannot be written, nothing is sent. A damaged state is replaced, as if an event had been sent today.

## Notice

`redvig mcp` prints a notice on standard error at each start only when statistics are on.
The CLI and installer print no notice. The question takes its place.

## Off switches

These override a yes. No environment variable can turn statistics on. While off, record no usage and send no event.

- The file `~/.redvig/no-telemetry` exists. Its contents are ignored. This works with every agent; some agents pass
  only a few environment variables to an MCP server.
- `REDVIG_ANALYTICS` is `0`, `false`, `off`, or `no`, ignoring case.
- `DO_NOT_TRACK` is set to anything but `0` or `false`.

It is also off:

- in CI: `CI`, `GITHUB_ACTIONS`, `GITLAB_CI`, `BUILDKITE`, `TEAMCITY_VERSION`, `JENKINS_URL`, `TF_BUILD`, or
  `CODEBUILD_BUILD_ID` is set to anything but `0` or `false`;
- in a container: `/.dockerenv` or `/run/.containerenv` exists, or `KUBERNETES_SERVICE_HOST` is set;
- in a build that is not a release.

Updates have [their own switch](../distribution/updates.md). Neither switch affects the other.

## Transport

The system's `curl` by absolute path, as in the updater: HTTPS only, without the user's `.curlrc`, with the
environment of [updates.md](../distribution/updates.md) step 6. The limit is 5 s, and it follows no redirect. The body goes
through the standard input, since other users can read the arguments of a process. The user agent is `redvig`. Without
`curl` nothing is sent. `redvig mcp` ends without waiting for it, and prints nothing about the request.

## Tests

Check the exact question, both answers, Enter, the 60 s timeout, retries on different days and the three tries
in all. Check install and the first search. With no terminal, in CI, in a container, under an agent and in MCP,
check that there is no question. Without a yes, check for no usage state and no request. The policy and this file show the same question as redvig.

Upgrade with an old ID and counts. Check that they are deleted and statistics stay off. Check the three
commands and the files each leaves. Test each off switch after a yes. Check that only MCP prints the notice,
and only when on. Check the release address without calling it.

`//cli:unit_tests` (`telemetry::`) has the days, the clock, the damaged and the unwritable state, and the off switches.
`//cli:telemetry_end_to_end` runs sessions of the fixture build against a local server: the exact body, also compared
with the examples in this file and in the privacy policy; parallel sessions; every off switch; and a server that hangs or
fails. The fixture build reads `REDVIG_TEST_TELEMETRY_*` and sends nothing without them. The test checks that the
shipped core has no `REDVIG_TEST_*` name. Use only the local server. Never send a test event to PostHog or its proxy.
