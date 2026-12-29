# Releasing Litscast

Rerunning a version replaces that draft's assets and notes. Published releases are refused; a published release's update notes are fixed with **Refresh appcast notes** (below). Only Ryan publishes a draft, and publishing is what ships the update: installed copies read `releases/latest/download/appcast.xml`, which only a published, non- prerelease release serves. Once the [Anomaly mirror](release-service.md) is enabled, **Publish to Anomaly** separately mirrors the latest stable installers after publication. It can be retried from `main`.

A small **preflight** job runs first, without secrets or approval: it
checks the version, that the tag exists, that Cargo.toml at the tag matches,
whether that version is already published, and that `docs/releases/X.Y.Z.md`
exists at the tag and isn't empty. A published version ends the run green
with "nothing to build or draft" and never asks for an approval; a missing
tag, a mismatch or missing notes fail there with the reason.

## Windows packaging (W.7, qualification in progress)

Windows uses **Inno Setup 7.1.0**, pinned by version and SHA-256 in
`scripts/windows/package.ps1`. Its source licence permits open-source and
commercial use; the vendor requests commercial licences but its
[licensing FAQ](https://jrsoftware.org/isorder.php#required) says purchase is
not strictly required and is not expected during qualification. No purchase
has been made. Unlike MSIX, this keeps the existing native daemon/CLI layout
and ordinary user-data paths without package identity or filesystem
virtualization. It installs per user in `%LOCALAPPDATA%\Programs\Litscast`,
with the app, CLI and `litscastd.exe` beside each other and the x64 Visual C++
CRT app-local; it needs no administrator prompt or machine-wide runtime.
There is one Start menu shortcut and no service or PATH modification. WinGet
distribution is later work, not a requirement to install the alpha.

The nightly **Packages** workflow builds debug binaries without debug symbols from the locked Cargo tree,
packages them with that compiler, exercises install/daemon-launch/uninstall,
and retains `windows-x64-unsigned` and `windows-x64-unsigned-next`. These are
distinct compiled `X.Y.Z.1` and `X.Y.Z.2` qualification builds, with an explicit
test-only public key and loopback feed. The private test key is not in GitHub
or its artifacts. `payload/package.json` records the compiler, payload hashes
and the actual executable's `--update-info` identity. This is a pinned recipe,
**not yet a claim of bit-identical Rust builds across runner images**. Agents do
not push, upload releases or publish. Do not distribute qualification builds as
production releases. The signing/appcast stages refuse their test-only identity.
The installer is packaged from `target/debug`; the native package
qualification uses release binaries, not this hosted debug recipe.

For an already-built Windows payload:

```powershell
./scripts/windows/package.ps1 -BinDir target/release `
  -OutputDir C:\litscast-dev\packages\candidate `
  -ToolsDir C:\litscast-dev\package-tools `
  -CrtDir '<Visual Studio VC\Redist\MSVC\version\x64\Microsoft.VC143.CRT>'
```

`OutputDir` must be new. The compiler is installed only inside `ToolsDir`. Close the app and CLI commands first. Nothing is force-terminated. A remaining executable/DLL lock blocks replacement. Uninstall removes only packaged files and the shortcut; it does not remove `%LOCALAPPDATA%\Litscast` (the engine's existing state root), recordings, credentials or unknown files inside the installation directory. `litscast engine shutdown --json` and, under `litscast mcp --tools all`, `shutdown_idle_daemon` expose that same non-launching idle shutdown for maintenance (the default MCP `call` tool accepts `method: "shutdown_if_idle"`, though `call` launches the daemon if none is running).

**Windows updates are manual checks for now.** Settings → General → Check
for Updates uses pinned **WinSparkle 0.9.4**. Its Ed25519 verifier uses the
key or feed chosen in user settings. Its automatic timer/startup prompt is
disabled before initialization, even if an old preference enabled it: an
unsolicited dialog must not enter a screen recording. The automatic switch
requires atomic idle shutdown and executes only fixed installer arguments,
never unsigned arguments supplied by an appcast.

Upstream 0.9.4 names the downloaded file after the server's
`Content-Disposition` header or the URL and writes it before checking the
signature, so a hostile response could write outside its temporary folder.
No upstream release fixes this, so `scripts/windows/winsparkle.ps1` builds
0.9.4 from its pinned source with `winsparkle-download.patch` applied and never
ships the prebuilt DLL. The patch:

- saves only as `Litscast-update.exe` (`CREATE_NEW`) in a fresh
  `%LOCALAPPDATA%\Litscast-Update-<uuid>` folder that only the user and
  SYSTEM can open. Any ancestor that isn't on ACL-capable fixed storage, or
  is a reparse point, fails closed;
- refuses the update unless the server's name is a plain
  `[A-Za-z0-9._-]+\.exe` with no `..` that isn't a device name;
- requires Ed25519 (no DSA or unsigned fallback) and caps the payload at
  1 GiB;
- deletes refused folders without recursion, through held handles. At
  startup it also sweeps folders left by an interrupted download (up to 64
  strictly named, private ones), never touching one in use or one it didn't
  create;
- tells the user "This update couldn't be verified and wasn't installed"
  for any refused download. An unreachable or unreadable feed instead shows
  "Couldn't check for updates" / "Litscast couldn't reach its update server.
  Check your internet connection and try again later."

The app refuses a WinSparkle DLL that lacks the patch's
`win_sparkle_litscast_confined_downloads` export (it must return `1`). The
build is cached by patch SHA-256, and the package's `WinSparkle-build.json`
records the patch, source and DLL hashes. Rebuild after any change to the
patch.

Preserve the previous installer and its public `.ed25519` sidecar. After
closing the app, deliberate authenticated rollback is:

```powershell
& "$env:LOCALAPPDATA\Programs\Litscast\litscast-ui.exe" `
  --rollback-update C:\path\Litscast-previous-windows-x64-setup.exe '<signature from its .ed25519 file>'
```

The embedded key verifies the locked installer before stopping the daemon or
launching anything. Only this explicit path adds `/ALLOWDOWNGRADE=1`; automatic
updates cannot supply it. This is a deliberate older-installer rollback, not
automatic recovery from an unsuccessful application launch. If the current
app cannot run, the release operator can use the pinned standalone
`winsparkle-tool verify --public-key ... --signature ... PREVIOUS.exe` and run
that verified previous installer with `/ALLOWDOWNGRADE=1`. Do not infer that
Inno's failure rollback restores overwritten application files. User state is
retained, not downgraded or deleted; older versions may reject newer settings.

**Production boundary (operator-owned):** clear all `LITSCAST_WINDOWS_UPDATE_*`
and `LITSCAST_WINDOWS_APPCAST_URL` qualification overrides when compiling the
release. The production build number defaults to the workspace version. Give
`package.ps1` all three signing options—`CertificateThumbprint`, `SignToolPath`
and an HTTPS `TimestampUrl`—only in the protected release environment. It
uses an already-installed certificate, SHA-256/RFC3161 signing, and validates
the expected timestamped signatures; Inno signs the uninstaller and Setup too.
It never imports credentials or publishes. The resulting installer is then
compatible with WinSparkle), under the same protected signing authority.

`scripts/windows/appcast.ps1 -PackageDir ... -Signature ... -DownloadUrl ...
-ToolsDir ... -ExpectedCertificateThumbprint ...` verifies the checksum,
timestamped Authenticode identity, embedded release key/feed and Ed25519
signature before producing `appcast-windows.xml` and the public signature
sidecar. It uses the same committed `docs/releases/X.Y.Z.md`. For private
qualification only, `-AllowUnsignedTest` accepts a test-key build and produces
`appcast-windows-test.xml`; HTTP is allowed only on `127.0.0.1`.

Until Authenticode code signing (#121) is configured, the **Release** workflow
builds an unsigned release-profile (`cargo build --release --locked`) Windows
x64 installer on `windows-latest` with no `LITSCAST_WINDOWS_UPDATE_*` test
overrides (production update key and feed, workspace version `X.Y.Z`), all five
programs in one command that prints its peak memory, omits
the optional DirectShow/Media Foundation virtual camera DLLs (which require
signed x86/x64 binaries), verifies silent install/launch/uninstall, and
attaches `Litscast-X.Y.Z-windows-x64-setup.exe` and its `.sha256` checksum to
the unpublished draft via `scripts/release-finalize.py --attach-windows` (along
with a draft note documenting the Windows SmartScreen prompt, "More info ->
Run anyway"). `package.ps1` keeps its existing Authenticode signing parameters
so adding a certificate later needs no packaging refactor.

Signing, release approval and publishing remain the delegator/Ryan's. Actual package/update lifecycle qualification is still required before W.7 is complete; source checks are not release sign-off.

Native qualification (2026-10-18): test-key builds0.0.7.1 and0.0.7.2 passed
non-admin clean-VM install/launch, upgrade, authenticated rollback, actual
WinSparkle tamper refusal and valid installation, and state/recording-preserving
uninstall. That was the Slint app, which fell back to a CPU/WARP adapter
when no hardware adapter was available.
This does not qualify capture/encoding or Authenticode/SmartScreen behavior.
Hosted package qualification still depends on the Windows runner memory fix.
Release-note generation explicitly reads UTF8 on Windows PowerShell5.1.

## One-time setup (Ryan)

### 1. Publish the workflow and protect its environment

Merge the release branch into the private working repository's main and use
`scripts/publish-snapshot.sh` to send a clean snapshot to
`anomalyco/litscast`, as usual. **Never push this checkout's history.** The tag
you release must include this workflow and its release scripts.

In GitHub: **anomalyco/litscast → Settings → Environments → New environment**:

- Name it **release**.
- Under required reviewers, select **Ryan's GitHub user** and save.
- Leave **Prevent self-review** off: Ryan is the only reviewer and must be
  able to approve a tag/dispatch he started himself. Keep administrator
  bypass off where that control is available.
- Limit deployment branches/tags to branch **main** and tags **v***. Manual
  dispatch is allowed only from main; it still builds the requested tag.

Configure the reviewer **before adding secrets**. Referencing an environment
in YAML alone does not configure its protection rules. Done on 2026-10-14
(reviewer R44VC0RP, branch main and tags v*); steps 2–6 remain.

### 2. Export the Developer ID certificate

First `mkdir -m 700 -p ~/.config/litscast-release-secrets`. In **Keychain Access → login → My Certificates**, select the row **Developer ID Application: Ryan Vogel (9G68SMNHEU)** (the certificate itself, which carries its private key and chain), then **File → Export Items…**, format **Personal Information Exchange (.p12)**. A `.cer` alone cannot sign. Keep the export password in your password manager; never put it in a command line.

### 3. Create an App Store Connect API key

In **App Store Connect → Users and Access → Integrations → App Store
Connect API → Team Keys** (`https://appstoreconnect.apple.com/access/integrations/api`),
generate a key named `litscast-release` with the **Developer** role. An
Account Holder/Admin may first need to enable API access. Download its
`.p8` private key (offered once) to
`~/.config/litscast-release-secrets/AuthKey.p8`, and note the **Key ID**
(10 characters, on the key's row) and the **Issuer ID** (the UUID at the
top of the page). Use a **team** key: this workflow passes both `--key-id`
and `--issuer`. It does not need an Apple ID password or local notarytool
profile. Team ID is **9G68SMNHEU**.

### 4. Store the signing secrets in AWS Secrets Manager and set `APPLE_TEAM_ID`

`.github/workflows/release.yml` reads release credentials
from **AWS Secrets Manager** in `us-east-1` as plain-string secrets
(`parse-json-secrets: false`) named `litscast/release/<NAME>`, using the
`release` environment's OIDC role
(`arn:aws:iam::604439173067:role/github/litscast-release`). The GitHub `release`
environment holds **no** secrets: do not run `gh secret set --env release`,
which leaves the old AWS value active and creates an unused copy in GitHub.
`APPLE_TEAM_ID` is a GitHub Actions variable (`vars.APPLE_TEAM_ID`), not a
secret; check `gh variable list --repo anomalyco/litscast` first if it is
already set at the repository level.

Private folder: `$HOME/.config/litscast-release-secrets` (directory mode
700, files 600). Sign in to the AWS CLI with write access to
`litscast/release/*` in account `604439173067` (`us-east-1`). The two files are
encoded to single-line base64 with no trailing newline inside a subshell (so
the `umask` does not outlive the block; `release.yml` decodes them with
`validate=True`, which rejects newlines) and uploaded via `file://` so values
stay out of command arguments and shell history. The loop prompts silently for
the `.p12` export password, the Key ID and the Issuer ID, writes each to a
temporary mode-600 file with no trailing newline, uploads it and deletes the
file. `put-secret-value` updates an existing secret (for a brand-new secret,
use `create-secret --name` instead of `put-secret-value --secret-id`) and
prints only metadata, never the value. Run with shell tracing off. The command
blocks in this document have no comments and are meant to be pasted whole into
an interactive zsh with default options.

```sh
secrets="$HOME/.config/litscast-release-secrets"
( umask 077 && chmod 700 "$secrets" &&
  chmod 600 "$secrets/developer-id.p12" "$secrets/AuthKey.p8" &&
  base64 < "$secrets/developer-id.p12" | tr -d '\n' > "$secrets/p12.base64" &&
  base64 < "$secrets/AuthKey.p8" | tr -d '\n' > "$secrets/p8.base64" ) &&
  aws secretsmanager put-secret-value --region us-east-1 --secret-id litscast/release/DEVELOPER_ID_P12_BASE64 --secret-string "file://$secrets/p12.base64" &&
  aws secretsmanager put-secret-value --region us-east-1 --secret-id litscast/release/APPLE_API_KEY_P8_BASE64 --secret-string "file://$secrets/p8.base64"
rm -f "$secrets/p12.base64" "$secrets/p8.base64"
for name in DEVELOPER_ID_P12_PASSWORD APPLE_API_KEY_ID APPLE_API_ISSUER_ID; do
  printf 'Paste %s: ' "$name"
  IFS= read -rs val </dev/tty
  printf '\n'
  ( umask 077 && printf '%s' "$val" > "$secrets/value.tmp" )
  unset val
  aws secretsmanager put-secret-value --region us-east-1 --secret-id "litscast/release/$name" --secret-string "file://$secrets/value.tmp"
  rc=$?
  rm -f "$secrets/value.tmp"
  [ "$rc" -eq 0 ] || break
done
gh variable set APPLE_TEAM_ID --repo anomalyco/litscast --env release --body 9G68SMNHEU
aws secretsmanager list-secrets --region us-east-1 --filters Key=name,Values=litscast/release/ --query 'SecretList[].Name' --output text
gh variable list --repo anomalyco/litscast --env release
```

Then clean the folder: the two `.base64` files are already gone. Store `developer-id.p12` (with its export password) and `AuthKey.p8` (with its Key ID and Issuer ID; Apple offers the `.p8` for download only once) in 1Password, then delete the certificate export with `rm "$HOME/.config/litscast-release-secrets/developer-id.p12"`; the login keychain still holds the identity. Delete `AuthKey.p8` the same way, unless you intend to take step 7's API-key alternative: then leave it at `$HOME/.config/litscast-release-secrets/AuthKey.p8` (mode 600) until that step has run; `notarytool store-credentials` copies the key's contents into the keychain item, after which the file can go. Do not upload any of them as workflow artifacts or commit them. The workflow decodes the secrets only under RUNNER_TEMP with restrictive permissions, masks its random keychain password/identity, and imports into a temporary keychain. `always()` restores the original search list, deletes that keychain, and removes the certificate/API-key files, including after failures. Rotate/revoke the certificate and API key in Apple's portals and replace the `litscast/release/*` secrets in AWS Secrets Manager (not GitHub environment secrets) when necessary.

### 4a. The virtual camera's two provisioning profiles

Create both profiles under Distribution → Developer ID. Choose **the
Developer ID Application certificate releases are signed with**, not the
newest one in the account. Identify it by serial number from a signed
release (the portal lists certificates by expiry date and serial):

```sh
  openssl x509 -inform DER -in "$d/c0" -noout -subject -serial -enddate && rm -r "$d"
```

Today that is serial `05D0C582E2F1E2D8`, expiring 1 Feb 2027 (the
login keychain's "Developer ID Application: Ryan Vogel (9G68SMNHEU)").
A profile's own expiry (2044) is not the limit: the portal only lets you
download it until its certificate expires, so **renewing or replacing the
signing certificate means regenerating both profiles for the new one and
replacing both `litscast/release/*` secrets in AWS Secrets Manager**
(`release-profiles --identity` refuses profiles
without the signing certificate). The profiles: **Litscast Engine Developer ID** for
`dev.litscast.litscastd` with the **System Extension** capability, and
**Litscast Virtual Camera Developer ID** for `dev.litscast.litscastd.camera`
(no capabilities; the Team-ID-prefixed app group
`9G68SMNHEU.dev.litscast.litscastd` needs no registration). Then keep them
where local builds look and store them as two more `litscast/release/*` secrets
in AWS Secrets Manager (`us-east-1`; use `create-secret --name` instead of
`put-secret-value --secret-id` only when creating a secret for the first time):

```sh
secrets="$HOME/.config/litscast-release-secrets"
( umask 077 &&
  mv "$HOME/Downloads/Litscast_Engine_Developer_ID.provisionprofile" "$secrets/litscast-engine.provisionprofile" &&
  mv "$HOME/Downloads/Litscast_Virtual_Camera_Developer_ID.provisionprofile" "$secrets/litscast-camera.provisionprofile" &&
  chmod 600 "$secrets"/litscast-*.provisionprofile ) &&
  python3 scripts/vcam-package.py release-profiles "$secrets/litscast-engine.provisionprofile" "$secrets/litscast-camera.provisionprofile" --identity "Developer ID Application: Ryan Vogel (9G68SMNHEU)" &&
  ( umask 077 &&
    base64 < "$secrets/litscast-engine.provisionprofile" | tr -d '\n' > "$secrets/engine-profile.base64" &&
    base64 < "$secrets/litscast-camera.provisionprofile" | tr -d '\n' > "$secrets/camera-profile.base64" ) &&
  aws secretsmanager put-secret-value --region us-east-1 --secret-id litscast/release/ENGINE_PROVISIONING_PROFILE_B64 --secret-string "file://$secrets/engine-profile.base64" &&
  aws secretsmanager put-secret-value --region us-east-1 --secret-id litscast/release/CAMERA_PROVISIONING_PROFILE_B64 --secret-string "file://$secrets/camera-profile.base64"
rm -f "$secrets/engine-profile.base64" "$secrets/camera-profile.base64"
```

(Use the downloaded files' actual names in the two `mv` lines.) The check
line must print two "Provisioning profile checked" lines: Developer ID
(no device list), team 9G68SMNHEU, the exact app id, the System Extension
capability on the engine's, at least 30 days left, and your signing
certificate. Local builds read the two files from that folder (or
`LITSCAST_ENGINE_PROFILE` / `LITSCAST_CAMERA_PROFILE`); the workflow decodes
the secrets into its temporary signing folder and stops before building
while either is missing. `release.sh` checks them before the build and
again after signing (each bundle's embedded profile against its signature
and signed entitlements), and refuses the build otherwise. Profiles aren't
secret, but keep them only there and in 1Password. Done on 2026-10-15
(both secrets set, profiles tied to the 2027 certificate).

Updates on Windows use WinSparkle. The appcast and the update key are prepared with `scripts/windows/appcast.ps1` and `scripts/windows/winsparkle.ps1`; the public key lives in `scripts/sparkle/public-ed-key.txt` (replace the placeholder before publishing updates).

### 6. First hosted run

A published version (0.0.1 today) ends the run in preflight, so the first
real run needs the next version. Three blocks, each chained with `&&` so
that a failed line stops the rest of its block. First bump
`[workspace.package].version` in the source checkout on `main` (with this
workflow merged) and look at the result:

```sh
cd "$HOME/dev/litscast" &&
  sed -i '' 's/^version = "0.0.1"$/version = "0.0.2"/' Cargo.toml &&
  cargo update --workspace --offline &&
  grep -n '^version = ' Cargo.toml
```

The last line must print exactly one line, `20:version = "0.0.2"`, and
`git status --short` must show only `Cargo.toml` and `Cargo.lock`. If
not, stop here. The next block checks the version again before it
commits only those two files and publishes the snapshot:

```sh
cd "$HOME/dev/litscast" &&
  grep -q '^version = "0.0.2"$' Cargo.toml &&
  git commit Cargo.toml Cargo.lock -m 'Version 0.0.2' &&
  scripts/publish-snapshot.sh --push 'Litscast 0.0.2'
```

The tag is created in the **public snapshot checkout**, only after the
pulled snapshot itself says 0.0.2:

```sh
cd "$HOME/dev/litscast-public" &&
  git pull --ff-only &&
  grep -q '^version = "0.0.2"$' Cargo.toml &&
  git tag -a v0.0.2 -m 'Litscast 0.0.2 alpha' &&
  git push origin v0.0.2 &&
  sleep 20 &&
  gh run list --repo anomalyco/litscast --workflow release.yml -L 1
```

The tag push starts the run; the last line shows it with its id. Preflight passes, then the release job waits for your approval under **Actions → Release → Review deployments** (`gh run view <id> --repo anomalyco/litscast --web` opens that page). Approve it; `gh run watch <id> --repo anomalyco/litscast --exit-status` follows it. Check it like a user would:

```sh
gh release view v0.0.2 --repo anomalyco/litscast --json isDraft,assets --jq '{isDraft, assets: [.assets[]|{name,size}]}'
gh release download v0.0.2 --repo anomalyco/litscast --dir "$HOME/Downloads/litscast-0.0.2"
```

Expect `isDraft: true`, three assets (DMG, checksum, `appcast.xml`), `OK` from shasum and `accepted
source=Notarized Developer ID` from spctl. Publishing the draft stays
manual. **Publish it as a full release, never with "Set as a pre-release"**:
installed apps read `releases/latest/download/appcast.xml`, and GitHub's
`latest` skips drafts and pre-releases (v0.0.1 is a full release today, so
`latest` resolves; it has no appcast, so 0.0.1 finds no update until 0.0.2
is published, and 0.0.1 has no updater anyway). Every release meant to reach
testers must be published the same way. If you prefer not to cut 0.0.2 yet, a manual run for 0.0.1
(`gh workflow run release.yml --repo anomalyco/litscast --ref main -f version=0.0.1`)
only demonstrates the clean "already published" exit; it does not exercise
the secrets.

### 7. After the first green run: retire the app-specific password

Rotate it once the hosted run works:

1. At `https://account.apple.com/account/manage` → **Sign-In and Security →
   App-Specific Passwords**, revoke the password used for litscast-notary and
   generate a new one named `litscast-notary`. Copy it from that page only.
2. Update the profile in place (it prompts for the new password; nothing
   is typed on the command line) and prove it works with a read-only call:

   ```sh
   xcrun notarytool store-credentials litscast-notary --apple-id '<your Apple ID email>' \
     --team-id 9G68SMNHEU --keychain "$HOME/Library/Keychains/login.keychain-db"
   xcrun notarytool history --keychain-profile litscast-notary \
     --keychain "$HOME/Library/Keychains/login.keychain-db" | head -5
   ```

   `--validate` is the default, so a wrong password is refused before the
   old one is replaced. Alternatively store the same team API key locally
   and keep no app-specific password at all: revoke the app-specific
   password as above, then run step 2's commands with
   `--key "$HOME/.config/litscast-release-secrets/AuthKey.p8" --key-id <Key ID> --issuer <Issuer ID>`
   in place of `--apple-id … --team-id …`. notarytool copies the key's
   contents into the keychain item, so `AuthKey.p8` can be deleted from
   disk afterwards (it stays in 1Password).

## Cut a release

1. Set `[workspace.package].version` in Cargo.toml (and refresh Cargo.lock) in the source repository, verify/commit it, and publish a clean snapshot. **Write the release notes in the same commit or before it:** `docs/releases/X.Y.Z.md`, markdown, for testers (see `docs/releases/0.0.6.md`). Start with one line on who it's for and how to update, then `**Bold**` group headings with `- ` bullets. Don't use tables (their text disappears there), `---` rules (blank space) or images (only the alt text). No **Full Changelog** line (the GitHub release adds it). They are read from the tag, so they can't be added after tagging without re-tagging: `python3 scripts/release-finalize.py --check-notes X.Y.Z` checks them, and preflight refuses a tag without them. 2.

   ```sh
   scripts/remote-build.sh build --to DIR litscastd litscast litscast-rune
   scripts/motion.sh --live --bin DIR --out DIR/live
   ```

   It opens the app for about 40 seconds with an engine of its own and exits 3
   with the numbers when the preview, a dialog, a scene switch, the meters or a
   hover falls behind the display. **Don't tag while it fails.** Keep the table
   it prints with the release's notes to Ryan. It can't run in the Release
   workflow: a hosted runner has no real display
   ([motion testing](motion-testing.md#live-window-before-every-release)).
3. In the **public snapshot checkout**, tag the matching version and push
   only that tag. For example, after updating Cargo.toml to `0.0.2`:

   ```sh
   cd "$HOME/dev/litscast-public" &&
     git pull --ff-only &&
     grep -q '^version = "0.0.2"$' Cargo.toml &&
     git tag -a v0.0.2 -m 'Litscast 0.0.2 alpha' &&
     git push origin v0.0.2
   ```

Manual retry of an **existing tag** (also requires environment approval):

```sh
gh workflow run release.yml --repo anomalyco/litscast --ref main -f version=0.0.2
```

Both `0.0.2` and `v0.0.2` are accepted. This builds the tag's code, not
whatever main happens to contain later. It refreshes the same draft, never
makes another or replaces a published release. Do not publish it while its
workflow is still updating assets. Once a version is published, a tag push
or manual run for it stops in preflight (green, "nothing to build or
draft"); if it is published while the job waits for approval, the job stops
before importing secrets, and the finalizer refuses as a last resort.

## Main's checks, nightly packages and caches

CI, Engine E2E and Windows run on main after each merge, one run at a time: a newer merge replaces the run that waits, never the one that runs, so the newest commit always gets checked. `scripts/prs.sh --main` shows the result. Release builds and install-tests what it ships itself, so a red night doesn't block a release, but expect it to fail the same way.

GitHub keeps 10 GB of caches for free and evicts the least recently used
above that. Only main writes them, and only these four Rust caches exist
(upper bounds, December 2026):

| Cache | Size |
|---|---|
| CI tests, also read by clippy (`check`) | 2.3 GB |
| Engine E2E, also read by the nightly soak (`e2e`) | 1.0 GB |
| Windows build, also read by its checks and the nightly installer | 2.1 GB |
| Windows release qualification | 1.5 GB |
| FFmpeg, DXC, OpenH264 and the portal backend | 0.2 GB |
| **Total** | **7.1 GB** |

Adding a Rust cache means dropping one: over the limit, they evict each other
and every job builds cold. `CACHED` in `.github/scripts/ci_gate.py` lists
the jobs that main keeps warm.

## Fix a published release's update notes

The update feed is `appcast.xml`, generated by `scripts/windows/appcast.ps1`. To
correct the notes of a published version, edit `docs/releases/X.Y.Z.md`, rebuild
the appcast with the script and upload `appcast.xml` to the release. The old
macOS workflow (`refresh-appcast.yml`) no longer exists.

## Verification and local use

Rust builds are always cold: GitHub doesn't share caches between tags. If GitHub removes that Xcode version, update DEVELOPER_DIR to an installed Xcode 26+ version.

It invokes the **actual bundled CLI/engine** without copying or re-signing them. The native GUI is not opened on the runner.

Mounted runtime qualification reuses `scripts/e2e.py`'s actual encoder
probes and file/loss/sync validators: hosted 720p30, H.264 hardware if
available (else HEVC/ProRes), two 5-second program+two-ISO takes, then a
third checked take. The existing per-output video-loss ceiling is 25%; if
both qualification takes have zero drops, the last requires zero too.
Audio loss is always zero; A/V duration, decoded counts, pulse sync and full
decode remain mandatory. The report records measured losses. Missing tools,
unusable recording/graphics backends or other runtime errors block drafting
rather than quietly passing a skipped check. All runs use private state,
bounded waits and the common recording lock; owned daemons are shut down.

Local defaults remain the login-keychain identity/profile; notes always
come from `docs/releases/X.Y.Z.md` (a Developer ID build and `--draft-release`
stop without them). CI opts into the extra modes:

```sh
  --draft-release --verify-tag --replace-draft \
  --output /path/to/prepared/release
```

`--verify-runtime` alone verifies an already finalized release. Without
`--hosted`, it runs strict 1080p60. `--replace-draft` is explicit: ordinary
local reruns still only reuse matching assets. CI sets
`LITSCAST_SIGN_KEYCHAIN`, `LITSCAST_SIGN_IDENTITY`, `APPLE_TEAM_ID`,
`APPLE_API_KEY_PATH`, `APPLE_API_KEY_ID` and `APPLE_API_ISSUER_ID`; without the
API-key trio, the existing local `litscast-notary` profile is used. Partial
API-key configuration is refused. API credentials are redacted from command
logs/errors; the `.p8` is read only by notarytool.

Use `--dry-run` to preview either stage.