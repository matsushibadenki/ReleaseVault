# ReleaseVault

ReleaseVault is a local vault for application signing and release credentials, built with Tauri 2, Rust, React, and TypeScript. Select a distribution target to see the credentials relevant to Android, iOS, iPadOS, Windows, macOS, or Linux. For example, the app distinguishes macOS GitHub Releases from the Mac App Store, Play upload keys from direct Android signing keys, and MSIX from EXE/MSI submissions to the Microsoft Store. The sheet includes optional and conditional items as well as required ones.

## Screenshots

![ReleaseVault credential sheet showing projects and distribution targets on the left, credential groups and status in the center, and the selected credential's details on the right.](docs/images/releasevault-sheet.png)

![ReleaseVault release readiness overview showing missing requirements, expired credentials, and upcoming expirations by project and distribution target.](docs/images/releasevault-readiness.png)

Both screenshots use demo data.

## Getting started

On first launch, create a master password of at least 12 characters. A local macOS build is not signed with Developer ID or notarized for distribution.

The minimum macOS version is 10.15. Mac authentication requires a Mac with Secure Enclave. Building on macOS requires the Xcode Swift compiler. The OpenSSL build used for certificate processing also requires Perl and a C toolchain. AWS-LC, used by PQC Kit, may require CMake on some build targets.

For development, use Node.js 22.12 or later, npm, stable Rust, and the prerequisites for your platform. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

```sh
npm ci
npm run tauri -- dev
```

`npm run dev` serves the frontend on its own. Use the Tauri command above to access the vault. To build the desktop app, run `npm run tauri -- build`. Bundles normally appear under `src-tauri/target/release/bundle/`, or under `release/bundle/` inside your configured `CARGO_TARGET_DIR`.

## Using ReleaseVault

1. Use **+** in the sidebar to add a project and select its distribution targets. Update them in **Settings → General → Open project settings**. Removing a target hides its entries. Adding the target again makes its saved entries visible.
2. Select a target and a vault environment: Development, Staging, or Production. Select an item to see its acquisition steps and official links.
3. Enter a value or import a file using the system dialog. The import supports text and Base64. Use the eye icon and reauthenticate to reveal a secret for 15 seconds.
4. Filter by status, name, or key. Use the **Credential** column to sort. Select multiple items with Command/Ctrl-click or Shift-click, then press Command/Ctrl+C to copy names, keys, and statuses. The button in the inspector header opens the details in a separate window.
5. Associate an X.509 certificate in DER or PEM format to record its subject, serial number, and expiry. To confirm that a certificate corresponds to a stored private key, use the separate key matching action.

### Release readiness

Select **Release readiness** in the sidebar to see counts by project, distribution target, and vault environment. The view starts in the current environment. Use the filters to switch to all environments or show only targets that need review. It counts missing requirements, expired items, items due within 30 days including today, and items Apple reported as invalid. Expand a target to see its items, dates, and saved Actions names. Select an item to open its credential.

The default checks reflect ReleaseVault's credential catalog. For Apple, they consider the signing and notarization methods already recorded. For Android, they check the keystore relevant to the selected distribution target. Updater, Windows PFX/Azure, and Linux GPG requirements are inferred when related values or Actions mappings are present. The view also tracks recorded dates on optional items. Use your CI and store consoles to verify remote configuration and signing results.

Expand a target and choose **Checklist settings** to specify its signing method, notarization, updater, or GPG configuration where supported. Set individual items to **Default**, **Required**, or **Optional**. For example, require the Google Play SHA-256 fingerprint for one project. The settings apply to all vault environments for that project and target. Expiry warnings apply to optional items with a recorded due date as well.

Select **Restore defaults** and save to return to automatic checks. Checklist settings affect readiness counts. Manage credential values and workflow configuration in their respective screens.

### Expiry overview

**Expiry overview** lists saved items across projects and Development, Staging, and Production. It prioritizes invalid, expired, due within 30 days, unchecked by the Apple API, and undated items. Filter by status, project, environment, or name. The overview tracks certificates, keystores, and entries with an expiry date. **Apple API unchecked** indicates that an applicable certificate or profile lacks a record of API matching.

Shared entries appear once with their affected projects. Selecting one opens its credential, using the source project when available. Entries for removed targets appear only if an active reference still uses them. The overview uses the device's local date and shows Apple API status as of the last recorded check.

### Rotation and recovery

Select a credential and open **Rotation and recovery** to record the next rotation date, last rotation date, last review date, and owner or team. These dates are separate from expiry and Apple API matching dates. You can plan a rotation before adding the credential. Replacing its value preserves the plan. Edit a shared plan in its source project. Clear the plan fields and save to remove the plan.

Open **Expiry overview → Rotation schedule** to see overdue rotations and those due within 30 days, including today. Select a row to open its credential.

The recovery guides cover Google Play upload keys, App Store Connect API keys, and Apple signing certificates. They list affected targets, CI destinations in the current project, and links to the applicable official instructions and management pages. Perform revocation, reissuance, reset requests, and CI registration in the respective services. [Google Play upload keys](https://support.google.com/googleplay/android-developer/answer/9842756) · [App Store Connect API keys](https://developer.apple.com/help/app-store-connect/get-started/app-store-connect-api/) · [Apple certificate revocation](https://developer.apple.com/help/account/reference/revoking-privileges/)

### Expiry and rotation reminders

Use **Settings → General → Expiry and rotation reminders** to enable OS notifications, choose a lead time from 1 to 90 days, and select the vault environments to monitor. Reminders are off by default. **Test notification** requests a sample so you can check your OS settings.

ReleaseVault checks approximately once a minute while it is running and the vault is unlocked. It groups reminders and sends at most one notification per item and date before or on the due date, and one after it becomes overdue. OS notifications contain only counts. Use **Expiry overview** for the item details. On Windows, check notifications in the installed app. [Tauri notification plugin](https://v2.tauri.app/plugin/notification/)

### Apple Account authentication

For Apple targets, open **Apple Account authentication**. `APPLE_ID` is the sign-in email address. `APPLE_ACCOUNT_PASSWORD` is the usual Apple Account password. `APPLE_PASSWORD` is the app-specific password used for notarization or uploads. ReleaseVault encrypts all three. The sign-in email and app-specific password can be registered with GitHub Actions. [Create an app-specific password](https://support.apple.com/102654)

For Apple Account notarization with a generated macOS workflow, register the Team ID as the `APPLE_TEAM_ID` GitHub Variable. The workflow uses API key authentication when the App Store Connect `.p8` value is configured.

### Apple API expiry lookup

For an Apple target, save the App Store Connect team key's Issuer ID, Key ID, and `.p8` file in the same project and vault environment. Open the Apple expiry tool in the sidebar and select **Fetch expiry dates from Apple** to read the team's certificates and provisioning profiles. ReleaseVault issues a short-lived ES256 token scoped to GET requests for those resources. [Apple's token specification](https://developer.apple.com/documentation/appstoreconnectapi/generating-tokens-for-api-requests)

Select the resource type, the Apple resource, and the stored credential, then choose **Match and update expiry**. Certificates are matched by SHA-256 fingerprint. A `.p12` file uses its saved export password. If you only stored the private key, match it against its certificate first. A provisioning profile is matched against the stored Base64 file. A match records the expiry and check time. Invalid profiles show as **Invalid**.

For a shared credential, confirm the affected projects and reauthenticate before updating it in its source project. ReleaseVault retains the last successful list if fetching fails and asks you to fetch again when the API key changes. You can cancel the fetch or lock the vault and cancel. Absence from the list is insufficient to conclude that a certificate was revoked. The API key needs permission to read certificates and profiles. Lookup results and matches are stored encrypted.

### Match a certificate to a private key

Select a stored private key and choose **Match certificate to private key**. Enter its password if applicable, then select the public certificate in `.cer`, `.der`, `.pem`, or `.crt` format. Import `.p12` and `.pfx` files as Base64, PEM private keys as text, and DER private keys as Base64. Rust compares the public keys and records the certificate's SHA-256 fingerprint, subject, serial number, and expiry when they match. Check revocation and issuer trust separately.

### Share credentials between projects

Select an empty item in the receiving project and environment, then choose **Link an existing credential** and reauthenticate. Candidates must have the same key and credential type in that environment. Updater keys and configuration remain per application.

Edit shared values in the source project. Review the affected projects and reauthenticate to apply changes to linked entries. After replacing a value, review and resend it to its GitHub destinations as appropriate. To stop sharing, choose **Unlink credential** in the receiving project.

### Hybrid post-quantum vault protection

New vaults and backups use the `ReleaseVault/2` format. The master password derives a key with Argon2id to protect the local PQC key material. PQC Kit's X-Wing envelope (ML-KEM-768 and X25519) wraps the random vault data key. The existing XChaCha20-Poly1305 layer encrypts the document and its values. Opening the new key wrapper also completes a local, single-use challenge signed and verified with both Ed25519 and ML-DSA-65. The password remains the factor for password unlock. [ML-KEM standard](https://csrc.nist.gov/pubs/fips/203/final) · [ML-DSA standard](https://csrc.nist.gov/pubs/fips/204/final) · [X-Wing construction](https://datatracker.ietf.org/doc/draft-irtf-cfrg-concrete-hybrid-kems/04/)

Existing vaults migrate after a successful master-password unlock. ReleaseVault can also restore version 1 backups into the new format. A migration keeps the data key, so retained copies of older backups remain accessible using their original protection. Releases that support only version 1 cannot open a version 2 vault or backup.

New Mac authentication and passkey enrollments use the OS-authenticated key to open the PQC wrapper. Existing device enrollments continue to work. Re-enroll an existing method in **Settings → General** to switch it to the new wrapper. Device enrollments stay local to the device and are excluded from backups.

The integration uses the Rust implementation supplied with PQC Kit. It runs inside ReleaseVault without a login server. The combined implementation has not been independently audited. [Vendored PQC Kit and license](src-tauri/vendor/pqc-kit/README.md)

### Unlock with Mac authentication

On a supported Mac, unlock the vault and enable **Mac authentication** under **Settings → General**. Enter your master password and complete the macOS authentication prompt during enrollment. Use **Unlock with Mac authentication** on subsequent launches. The same settings screen lets you disable it.

The unlock record is tied to this device's Secure Enclave. Use the master password to restore a vault on another device or to reauthenticate for sensitive operations such as revealing or sending a secret.

### Unlock with a passkey (macOS 15 or later)

With a signed build configured for Associated Domains, open **Settings → General → Passkey settings**. Enter the master password, create a passkey in macOS, and verify it to finish enrollment. The lock screen then offers **Unlock with a passkey**. The passkey provider must support PRF. After restoring a vault, unlock it with the master password and enroll again. Disabling passkey unlock in ReleaseVault leaves the passkey in its provider.

For distribution, enable Associated Domains on the app's App ID in Apple Developer and prepare the corresponding macOS provisioning profile and signing identity. Run the following from the repository root with your actual host, profile path, and signing identity. [Apple's passkey setup guide](https://developer.apple.com/documentation/authenticationservices/connecting-to-a-service-with-passkeys)

```sh
python3 scripts/prepare-passkeys.py example.com "/path/to/profile.provisionprofile" "SIGNING_IDENTITY"
npm run tauri -- build --bundles app --config target/passkeys/example.com/tauri.passkeys.json
```

Publish the generated `.well-known/apple-app-site-association` at the same path on the specified HTTPS host, with `Content-Type: application/json` and no redirect. If the host already has this file, add the App ID to `webcredentials.apps`. Regular builds without this configuration use the other unlock methods.

### Connect with a GitHub App

1. In your personal or organization developer settings, create a private GitHub App that you control. ReleaseVault uses Secrets, Variables, and Environments permissions as applicable. Grant read and write for registration or read for monitoring. The integration does not require webhooks.
2. Install the App in the target account and use **Only select repositories**. Obtain the App ID and the private key (`.pem`) in App settings. Find the installation ID at the end of the installation settings URL.
3. In ReleaseVault, open the project and select **GitHub App**. Enter both IDs and the master password, then choose the `.pem` file. Rust reads the private key and encrypts it in the vault and its backups. Use a dedicated App you control, since its private key can authenticate to its other installations.
4. Open **GitHub App** again and select a repository. Save separate access rules for repository secrets, repository variables, and Environment secrets and variables. New repositories start with access denied. Refresh the list after changing the installation or permissions on GitHub.
5. Select **Set secret** or **Set variable** on an item and choose the destination. A blank Environment targets the repository. ReleaseVault requests a short-lived token scoped to the target repository and permission, and encrypts secrets with GitHub's destination public key. With read-only access, use **Choose lookup target** to check the update time and optionally enable 15-minute monitoring.

Disconnecting removes that project's connection key and access settings from ReleaseVault and stops its monitoring. Manage the installation and key revocation on GitHub. Connected projects use their GitHub App for registration and monitoring. The integration supports personal and organization installations on GitHub.com. [GitHub App installation tokens](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-an-installation-access-token-for-a-github-app)

### Connect with GitHub CLI

For a project without a GitHub App connection, install GitHub CLI and run `gh auth login --hostname github.com --web`. You need write access to the corresponding repository secrets or variables. [GitHub CLI sign-in](https://cli.github.com/manual/gh_auth_login)

Confirm the destination repository, Environment, and key name on a stored item, then reauthenticate to send it. Leave Environment blank for repository scope. Rust passes the value to the CLI on standard input. GitHub CLI handles client-side encryption for secrets. ReleaseVault relies on the CLI session for authentication. Secret items become GitHub Secrets, and other items become Variables. The send limit is 48 KiB. [GitHub CLI secret registration](https://cli.github.com/manual/gh_secret_set)

A timestamp lookup checks remote presence and update time. ReleaseVault rechecks monitored items about every 15 minutes while running and unlocked, at a rate of at most one item per minute. Use CI to verify that the registered values work.

### GitHub Actions mappings

Open **Actions mappings** in the sidebar or **Edit Actions mapping** in an item's details. Specify the actual Secret or Variable name and the repository (`owner/repo`) even before storing a credential. Leave Environment blank for repository scope. Mappings are saved per project, vault environment, and credential, and apply across targets using that credential.

Registration and lookup use the saved name and destination. After changing either, set up monitoring at the new destination. Unmapped items use their vault key names. Within a project and vault environment, ReleaseVault rejects names already assigned to another item of the same type at that destination, including older bindings.

To use the mapping in a generated workflow, choose its target repository. Enter `.github/workflows/build-updater.yml` as the workflow and a job ID such as `build_darwin_aarch64` if the mapping is job-specific. Leaving those fields blank applies the mapping to the generated workflow and its jobs that use the item. Manage existing GitHub Actions access in GitHub.

### Export CI setup templates

In **Actions mappings**, choose a destination and format, then select **Export**. The export includes items explicitly mapped to that destination for the current distribution target and vault environment. A mapping can be exported before its credential is entered.

- `.env.example` lists vault keys as environment variables, GitHub names as comments, and `REPLACE_ME` as the value.
- The `gh` command examples use the correct Secret or Variable command and specify the repository and Environment. Verify the destination and replace the input-file placeholder before running an example.
- The registration checklist pairs each GitHub name with its vault key.

These are metadata-only exports. They omit stored values, key contents, local development folders, and SSH key paths.

### GitHub Actions workflow runs

Open **Actions workflow runs**, choose a repository, and fetch its latest 20 runs. View the workflow name, status, branch, commit, timestamps, and attempt number, and open the run in GitHub. ReleaseVault stores the results and fetch time encrypted and retains the previous results if a fetch fails.

For GitHub App connections, grant the App read-only **Actions** repository permission on GitHub, refresh repositories, and enable read access for workflow runs in ReleaseVault. The fetch uses a token scoped to one repository and Actions read access. Projects without an App use the GitHub CLI session.

### Tauri Updater

On a target that supports direct updates, select a Tauri credential and generate a new signing key pair and password. Existing keys are preserved. Add the public key and HTTPS endpoints to the target app and select its plain JSON `tauri.conf.json` to verify the configuration. Replacing the key used by an already distributed app requires a migration plan.

To verify a signature, choose the `.sig` file and then its artifact. Rust verifies the artifact as a stream. To generate an update JSON, the release version must match the version embedded in the signature. Use `--app-version` when signing manually with Tauri CLI. A single-target export writes one platform. Use **Combined update JSON** to merge multiple platforms.

Select the distribution target, add the current platform, and enter the version, platform, and HTTPS URL. Select the `.sig` file followed by its local artifact. Repeat for the other platforms of the same version, then export one combined `latest.json`. Remove an existing platform before adding a replacement.

Combined drafts are encrypted per project and environment and included in backups. If the public key changes after verification, reverify the artifacts before exporting.

**Verify hosted file** downloads a publicly accessible HTTPS artifact and validates it against the saved signature, public key, and version in the signature. The result includes the check time and distinguishes success, a signature mismatch, an unpublished or inaccessible file, and download failure. Downloads are limited to 2 GiB, three minutes, and five redirects over HTTPS. The request is unauthenticated. You can cancel it or lock the vault and cancel. Stale results are discarded when the key or target changes. Recheck hosted files after publishing or replacing them.

**Export build workflow** generates a manual workflow for the selected OS and CPU targets. It supports macOS Apple Silicon and Intel, Windows x64, and Linux AppImage x64. The action is also available from **Combined update JSON**. Save the YAML under `.github/workflows/` in the target repository.

The generated workflow uses the configured GitHub Environment and mappings. Each job sets up Node.js and the Rust target, enables updater artifacts, builds the application, checks that signature files have corresponding artifacts, and uploads the results by OS and CPU. After all builds succeed, a collection job creates a `release-bundle` with the platform folders. Artifacts are retained for 14 days. Rerunning a build replaces that platform's artifacts.

Set up npm, Tauri CLI, the updater public key, endpoints, and the GitHub credential mappings in the target repository. Configure the Apple credentials if the macOS build uses code signing or notarization. Set up platform-specific signing providers in the target app, then dispatch the workflow from GitHub Actions. [Tauri Updater](https://v2.tauri.app/plugin/updater/)

### Preview workflows and create draft pull requests

In **Export build workflow**, choose the platforms and repository and select **Preview repository changes**. ReleaseVault compares the generated workflow with `.github/workflows/build-updater.yml` at a specific commit on the default branch. A missing file is shown as an addition. Identical content needs no pull request. Previews are encrypted per project and environment.

Review the destination and diff, check the confirmation box, and reauthenticate to choose **Create draft PR**. ReleaseVault writes the reviewed file on a dedicated `releasevault/updater-…` branch and opens a draft pull request targeting the default branch. Open it in GitHub to review it. If the default branch moved, fetch a fresh preview first.

A GitHub App uses Contents read access for previews. Draft PR creation requires read and write access to Contents, Workflows, and Pull requests for that repository. Refresh repositories after changing GitHub permissions and save the matching access in ReleaseVault. Tokens are restricted to the target repository and required permissions. GitHub CLI connections use the CLI login. Private repositories require the `repo` scope, and workflow edits require the `workflow` scope.

If a request fails, retry from the same preview. ReleaseVault reuses the dedicated branch when the file and parent commit match, and returns an existing PR if present. An interrupted creation can leave a branch. ReleaseVault rechecks the connection, permissions, and lock state before subsequent API requests.

### CSV and backups

CSV import uses UTF-8 and the header order below. It supports quoted values and embedded newlines. If any row is invalid, the entire import is rolled back. Existing values are protected from overwrite. CSV export omits all stored values.

```csv
key,name,kind,value,expires
RELEASE_ACCOUNT,Release account,id,example-team,
CUSTOM_SIGNING_TOKEN,Signing token,secret,,2028-12-31
```

To recover a vault, use the encrypted `.rvbackup` file from **Settings → General → Backup** and the master password. Restore from the first-run screen of a new vault. To test recovery in another folder, quit ReleaseVault and start it on macOS with an absolute vault directory.

```sh
open -n "/path/to/ReleaseVault.app" --args --vault-dir "/absolute/path/to/new-vault"
```

## Storage and verification

The main window, detached inspector, and settings run in independent Tauri `WebviewWindow` instances. Rust owns the document, selection state, and keys and sends the data needed for display. The vault stores encrypted, revisioned changes in a SQLite record. The vault uses a random 256-bit data key to encrypt the document and individual values with XChaCha20-Poly1305. In version 2, X-Wing protects the data key and Argon2id (64 MiB, three passes) derives the key that protects the password unlock material. Portable backups are independent of the device keychain. The in-memory session is cleared after five minutes of inactivity. ReleaseVault needs no dedicated server.

```sh
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

Tests cover signing and tamper detection with Tauri CLI, manifest versions and targets, encrypted storage and recovery, environment isolation, atomic CSV import, a mock GitHub CLI, and local mock REST APIs for scoped tokens, encrypted secrets, variables, and monitoring. The automated suite uses no external accounts.

## Roadmap

### Next

- 🟠 [Next] Verify external location editing, clearing, and shared-source display in the desktop app; then add platform-specific signing metadata.

### Platform-specific additions

| Platform | Current coverage | Planned additions |
| --- | --- | --- |
| Apple | Team ID, Bundle ID, App ID, distribution certificates and export passwords, app-specific passwords, App Store Connect API credentials, expiry matching | Link Developer ID Application/Installer and Apple Distribution/Development to target and purpose. Track notarization requirements, authentication method, and API key storage and role. |
| Android / Google Play | Package name, direct and upload keystores, aliases and passwords, Play app signing and upload SHA-256 fingerprints | Clarify upload key versus Play-managed app signing key roles. Record keystore paths, SHA-1/SHA-256 by role, and ownership, PEM preparation, and CI registration steps for resets. |
| Windows | Publisher, signing providers and methods, PFX and password, Microsoft Store Package Identity | Record OV/EV, self-signed, or unsigned policy, PFX/PKCS#12 storage, certificate subject, and RFC 3161 timestamping URL. Check the certificate against the publisher. |
| Linux | Packaging targets, GPG key ID and private key, Flatpak ID | Record package or repository signing scope and GPG passphrase storage. Track dependencies such as WebKit2GTK and build tools per runner or distribution. |
| Tauri 2 | Updater signing keys and passwords, public key, configuration and artifact verification | Link local updater key references to `pubkey` in `tauri.conf.json`. Map `identifier` to bundle/package IDs and record capabilities by window. |
| GitHub Actions | Repository and Environment registration and lookup, permissions, workflow generation | Show credential-to-CI mappings, consuming jobs, rotation dates, and last reviews in readiness and recovery workflows. |

### Later

- 🔴 [Later] **Separate metadata from secret storage.** Explore references to OS Keychain, Credential Manager, Secret Service, 1Password, and locally encrypted files. Plan migration and recovery, unavailable-store behavior, Rust-side access, and protection against plaintext persistence and accidental exports.
- 🔴 [Later] Apple, Google, and Microsoft account APIs, automated renewal and revocation, HSM/KMS, team approvals, and end-to-end encrypted device sync.

### Implemented

- 🟢 [Done] External credential location and purpose metadata, with three-language editing, clearing, shared-source display, length validation, and encrypted document persistence. No external secret is fetched.

- 🟢 [Done] PQC Kit integration for local vault unlock and hybrid data-key wrapping, with automatic migration from version 1.
- 🟢 [Done] Three UI languages, 14 distribution targets, custom entries, expiry tracking, audit history, detachable details, encrypted vault and backups, lock, and CSV.
- 🟢 [Done] GitHub CLI registration and metadata monitoring for Secrets and Variables, updater key generation, configuration and signature verification, single-platform update manifests, and workflow export.
- 🟢 [Done] Certificate/private key matching and fingerprints, cross-project references, impact review before shared changes, and Mac authentication unlock on compatible hardware.
- 🟢 [Done] GitHub App connections, per-repository access, and scoped registration and monitoring. On November 5, 2026, the Rust integration was checked with a real GitHub App and one private repository. Read-only timestamps agreed with GitHub CLI results.
- 🟢 [Done] The latest 20 Actions runs per repository with status, branch, commit, attempt count, timestamps, and links. Supports App-based read access and GitHub CLI.
- 🟢 [Done] Credential groups and input examples, Apple Account password storage, app-specific password labels, and automatic App ID with an editable prefix.
- 🟢 [Done] Multi-platform update manifests with signature and version checks, encrypted drafts, duplicate prevention, and checks for public key changes.
- 🟢 [Done] Streamed HTTPS artifact verification with recorded results, cancellation, and stale-result protection.
- 🟢 [Done] Multi-OS Actions exports with selectable platforms, signed updater artifact checks and uploads, and final collection after successful builds.
- 🟢 [Done] Workflow diff preview, reauthenticated draft PR creation, stale preview rejection, and branch/PR reuse through GitHub App or CLI.
- 🟢 [Done] Apple API expiry lookup with short-lived read-only tokens, stored-file matching, invalid profile status, and check times.
- 🟢 [Done] Cross-project expiry overview, shared-entry grouping, filters, links to credentials, 7/30/90-day views, sorting, and tab-separated export.
- 🟢 [Done] Bulk recheck of matched Apple resources, with comparisons for expiry and validity and file matching before applying changes.
- 🟢 [Done] Metadata-only CI template exports and per-item GitHub Actions mappings for repository, Environment, name, workflow, and job.
- 🟢 [Done] Cross-project release readiness, per-target signing configuration, and explicit required/optional overrides.
- 🟢 [Done] Rotation schedules and recovery guides for Apple keys and certificates and Google Play upload keys.
- 🟢 [Done] Configurable OS reminders for expiry and rotation, with count-only notifications and persistent deduplication.

### Pending real-world verification

- ⭕️ [Pending] External location Rust compile/tests (blocked by disk exhaustion during dependency compilation) and desktop interaction checks. Frontend production build passed.

- ⭕️ [Pending] Hybrid device unlock on a Secure Enclave Mac and with a signed passkey build, and independent review of the PQC integration.
- ⭕️ [Pending] OS notification delivery and permission settings on macOS, Windows, and Linux.
- ⭕️ [Pending] Apple expiry lookup with a real team API key, draft PR creation with real repository permissions, and artifact verification against a published release URL. The mock and local HTTPS paths have been tested.
- ⭕️ [Pending] Signed passkey build, Associated Domains, real passkey and Mac authentication, GitHub App read access to real Actions runs, Actions builds, store submissions, Windows/Linux device testing, and macOS distribution signing and notarization.
