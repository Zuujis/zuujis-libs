# The Zuujis API, version 1

What apps may call on Zuujis sites. The sites' own code is private; these files are the whole public contract.

**Status: draft.** No server answers these calls yet, and anything here may still change.

| Area | File | Where it answers |
|---|---|---|
| Sign-in and account | [signin.md](signin.md) | `https://zuujis.com` |
| Storage | [storage.md](storage.md) | `https://zuujis.com/api/v1/storage` |

The `zuujis-api` crate holds these types in Rust. The examples here are the JSON its tests read and
write. If the crate, a server and these files ever disagree, these files are the ones to fix.

Hosts, names, paths and tokens in the examples are made up.

## Principles

- **Small.** An app does its work on the person's computer. The API covers only what needs an account or other people.
- **The API trusts no app.** Not ours either. See below.
- **The person decides.** An app gets only what the person approves, and the person can revoke it at any time.

## Assume the app is hostile

The API is designed as if every app using it has been taken over, including Zuujis' own, or its token has been stolen.
Nothing is protected by what an app promises to do, asks the person, or says it is.

- **No app is special.** Apps have no secret, so any program can send any `client_id` or `User-Agent`. They are labels.
  Every sign-in gets the same limits.
- **An app reaches what the person picked**, not their whole account ([signin.md](signin.md#what-a-sign-in-reaches)).
- **Nothing an app does to files is final.** What it deletes or replaces is kept, and only the person can remove it for
  good, on the website ([storage.md](storage.md#what-every-app-is-held-to)).
- **A sign-in that does too much too fast is stopped** until the person allows it on the website.
- **The server enforces all of it**, on every call.

What this cannot stop: a hostile app can read and copy whatever the person let it reach, up to the limits, and can
fill that space with its own files. Software that controls the whole computer can also control the person's browser.
Pick less to risk less.

## Basics

- HTTPS only. Plain HTTP is refused, not redirected.
- Bodies are JSON (`Content-Type: application/json`, UTF-8), at most 64 KB per request. The OAuth endpoints take
  form-encoded bodies, as OAuth does.
- Send `User-Agent: <app name>/<version> (<os>; <arch>)`. A request without one is refused (400).
- Send `Authorization: Bearer <access token>`. The API sets and reads no cookies.
- Browsers: only Zuujis pages may call the API from another origin.
- Times are RFC 3339 in UTC. Ids are opaque strings. Sizes are bytes, as whole numbers.
- A request with a field or parameter the API does not know is refused (400). Answers may gain fields, so ignore the
  ones you don't know. Also expect new values of `kind`, `code` and capabilities.

### Errors

```json
{ "error": { "code": "not_found", "message": "There is no file with that name." } }
```

| Status | `code` | When |
|---|---|---|
| 400 | `bad_request` | malformed JSON, unknown or missing field, missing User-Agent |
| 401 | `unauthorized` | no token, or it expired or was revoked: refresh it, or sign in again |
| 403 | `forbidden` | the token lacks the scope, or this sign-in may not do this |
| 403 | `paused` | this sign-in hit a safety limit: the person must allow it on zuujis.com |
| 404 | `not_found` | no such thing, or not yours |
| 409 | `exists` | something already has that name |
| 409 | `changed` | the file is not the version you named |
| 413 | `too_large` | body or file over a limit |
| 422 | `invalid` | a field broke a rule (the message says which) |
| 422 | `unsupported` | this kind of storage cannot do that |
| 426 | `upgrade_required` | this app version is older than the area allows |
| 429 | `rate_limited` | over a limit; `Retry-After` says how many seconds to wait |
| 500 | `server_error` | our fault; try again later |
| 502 | `storage_error` | the person's storage refused or did not answer |
| 503 | `unavailable` | maintenance; `Retry-After` when known |

`message` is English for people. Apps branch on `code`, never on `message`. The `/oauth/*` endpoints answer errors the
OAuth way instead: `{ "error": "invalid_grant", "error_description": "…" }` (RFC 6749 §5.2).

Any call can answer 400, 401, 403, 426, 429, 500 or 503. The area files list only what else a call can answer.

### Limits

Over a limit the answer is `429 rate_limited` with `Retry-After`. Wait that long; don't retry sooner.

| Bucket | Limit | Counted by |
|---|---|---|
| sign-in (`/oauth/*`, `/link`) | 30 a minute | address |
| reading | 600 a minute | sign-in, and 1200 for the account |
| changes and upload steps | 300 a minute | sign-in, and 600 for the account |

These slow an app down. The [safety limits](storage.md#safety-limits) stop one.

Server errors (500, 502, 503) may be retried with growing pauses.

### Pages

A long list answers with a `cursor`. Ask again with `?cursor=<that value>` until it is `null`. A cursor is opaque, and
works for one hour. A page may hold fewer items than `limit`, even none, while `cursor` is not `null`.

## Versions: `GET https://zuujis.com/api/v1`

No token. Lists the areas, so an app needs to know only this address.

```json
{
  "api": 1,
  "areas": [
    { "name": "account", "base": "https://zuujis.com/api/v1/account", "min_app_version": null },
    { "name": "storage", "base": "https://zuujis.com/api/v1/storage", "min_app_version": null }
  ]
}
```

`min_app_version` is for Zuujis' own apps; below it they get 426. It moves honest copies off an unsafe version. It is
no defense against a hostile one, which can report any version; Zuujis ends those sign-ins instead.

Additive changes (new fields, new calls) happen within v1. Anything that would break an app becomes `/api/v2`, and v1
then keeps working for at least 6 months, announced by `GET /api/v1` and the Changes section below.

## Getting started

1. Sign in ([signin.md](signin.md)): through the browser on a computer, or with a code where there is no browser.
2. Ask who signed in: `GET https://zuujis.com/api/v1/account`.
3. List the person's storage: `GET https://zuujis.com/api/v1/storage/connections` ([storage.md](storage.md)).

## What the API will never offer

Email addresses, account ids, storage keys, other people's data, passwords, 2FA, settings or any admin action.
Nor removing kept files for good, sharing, adding or changing storage, giving an app more access, lifting a safety
limit, or managing other sign-ins. Those stay on the websites, behind their own sign-in.

## Changes

- 2026-12-18: first draft (sign-in, account, storage).

## Reporting a problem

Security problems: see [SECURITY.md](../../SECURITY.md), privately.
