# Sign-in and account

zuujis.com is the one sign-in server for every app. It is OAuth 2.0 for public clients: no client secret, PKCE always.

No app ever takes a password, a two-factor or recovery code, or a passkey. Enter codes and use credentials only in the system browser.

## Apps and scopes

`client_id` says which app is asking:

| `client_id` | App |
|---|---|
| `zuujis-desktop` | the Zuujis desktop app |
| `zuujis-finder` | the Zuujis folder in Finder |
| `zuujis-cli` | the `zuujis` command and its MCP server |
| `zuujis-other` | any other app |

It is a label, not proof. Any program can send any of these, so none of them gets more than another. The consent page
says that a program on the person's device is asking, the name it gives, and that Zuujis cannot check the name.

| Scope | Allows |
|---|---|
| `account:profile` | the person's display name and @username |
| `storage:read` | listing and downloading what the sign-in reaches |
| `storage:write` | uploading, making folders, moving and deleting there |

Ask only for what the person turned on. `storage:write` does not include `storage:read`.

### What a sign-in reaches

With a storage scope, the person picks while approving: 1 to 20 folders, from any of their storage. The scopes say what
the app may do inside them.

- Nothing is picked in advance. The app cannot suggest, name or widen folders.
- A whole storage is a separate choice. The page says the app could read everything in it, and the person confirms with
  their passkey or password again. It is not offered when signing in with a code.
- Storage added later is never included.
- If the person changes where a storage points (its address, bucket or folder), every sign-in loses it until approved
  again.
- To change the choice, the person revokes the app and signs in again.

[storage.md](storage.md#folder-limit) has the rules.

## Signing in through the browser

Authorization code + PKCE (RFC 7636, `S256` only) + loopback redirect (RFC 8252).

1. Make a `code_verifier` (43–128 random characters) and a `state` (at least 128 random bits), and listen on
   `127.0.0.1` on a random port.
2. Open the system browser (never a web view inside the app) at:

   ```
   https://zuujis.com/oauth/authorize?response_type=code&client_id=zuujis-desktop
     &redirect_uri=http://127.0.0.1:<port>/callback&scope=account:profile%20storage:read
     &state=<state>&code_challenge=<base64url(sha256(verifier))>&code_challenge_method=S256
   ```

   The only redirect accepted is `http://127.0.0.1:<any port>/callback`.
3. The person signs in on the site as usual, picks folders and approves. Approval is never automatic, also for an app
   approved before. A refusal comes back as `/callback?error=access_denied&state=…`.
4. The browser comes back to `/callback?code=…&state=…`. Check `state`, then within 60 seconds:

   ```
   POST https://zuujis.com/oauth/token
   grant_type=authorization_code&code=…&redirect_uri=…&client_id=zuujis-desktop&code_verifier=…
   ```

   A code works once.

## Signing in with a code (no browser on this device)

This is off for every account until the person turns it on in their account settings, because someone else can start
it and talk a person into typing the code. While it is off, the page says where the setting is and the app gets
`access_denied`. It never reaches a whole storage. The approval page shows when and roughly where the request was made,
and tells the person to stop unless they started it on a device in front of them.

RFC 8628. `POST https://zuujis.com/oauth/device` with `client_id` and `scope` answers:

```json
{
  "device_code": "example-device-code",
  "user_code": "WDJB-MJHT",
  "verification_uri": "https://zuujis.com/link",
  "expires_in": 600,
  "interval": 5
}
```

Show `user_code` and the address. The person opens it on any device, signs in, types the code and approves. Meanwhile
poll `POST /oauth/token` with `grant_type=urn:ietf:params:oauth:grant-type:device_code`, `device_code` and `client_id`,
no more often than `interval` seconds. The answer is `authorization_pending` until the person decides; `slow_down`
adds 5 seconds to the interval; `access_denied` and `expired_token` end it.

## Tokens

```json
{
  "access_token": "zat_example",
  "token_type": "Bearer",
  "expires_in": 900,
  "refresh_token": "zrt_example",
  "scope": "account:profile storage:read"
}
```

- **Access tokens** last 15 minutes.
- **A sign-in** ends a year after approval. The person then approves again.
- **Refresh tokens** last 60 days unused and change on every use:

  ```
  POST https://zuujis.com/oauth/token
  grant_type=refresh_token&refresh_token=…&client_id=zuujis-desktop
  ```

  Save the new one before using the new access token. If the answer was lost, the old refresh token works once more for
  60 seconds, as long as the new one was never used. Any other reuse ends the sign-in, since it means the token was
  copied. Only one process should refresh a sign-in; two apps must each sign in on their own.
- `invalid_grant` means the sign-in is over: ask the person to sign in again, and keep any work not yet uploaded.
- `POST https://zuujis.com/oauth/revoke` with `token=…` (either token) signs the app out. It always answers 200.
- The person can revoke an app on the Apps tab of their dashboard. Changing the password, or deleting the account,
  revokes every app. No call or new storage step works after that. A step already signed works until it expires, at
  most 5 minutes.
- The person is told by email about every new sign-in.

**Keeping tokens:** use the system's credential store (macOS Keychain, Windows Credential Manager, Secret Service),
else a file only the person can read (0600). Never put a token in a URL or a log, and send it only to Zuujis. Never
send it to the address of a signed storage step.

The Apps tab shows each signed-in app: the name and version it gave, its scopes, what it reaches, when it was last
used and what it changed.

## Account

### `GET /api/v1/account` (scope `account:profile`)

```json
{ "name": "Robin Example", "username": "robin" }
```

That is all an app learns about the account.
