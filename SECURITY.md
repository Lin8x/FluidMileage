# Security policy

## Reporting a vulnerability

Please report privately, never in a public issue:

* **GitHub:** [Report a vulnerability](https://github.com/Lin8x/FluidMileage/security/advisories/new) (preferred), or
* **Email:** lin8x.github@gmail.com. Encrypt with the release key if you like
  (fingerprint `3757 9A97 DCC5 8B6E 0DFC 3CEF DD37 5E4F A60B B18B`, [docs/release-key.asc](docs/release-key.asc)).

Include what you found, how to reproduce it, and the version (Settings > About and updates).
You'll get a reply within 7 days. Fixes for serious issues ship as soon as they're ready, with a
GitHub security advisory and credit if you want it.

## Supported versions

Only the latest stable release gets security fixes. Update from Settings > About and updates.

## Scope

In scope: the apps, the core library, release signing, install scripts and the published packages.
Especially interesting: anything that reads someone's drives or places without their device being
unlocked, sends location anywhere without being asked, bypasses update verification, or lets
another app on the phone reach the drives.

Out of scope: attacks needing an already-unlocked device in the attacker's hands, and problems in
the map, address search and exchange rate services the app can ask.

## How your data is protected

Drives and places are kept in an encrypted database (SQLCipher). Its key lives in the phone's key
store or the computer's password store. On a computer with no password store, the key is kept in a
file only your user account can read, which protects the database file if it's copied on its own
but not from someone who can read all your files. Nothing is sent to us, and there is no account.

## How releases are protected

See [docs/verify.md](docs/verify.md): GPG-signed `SHA256SUMS`, minisign-signed desktop updates, a
pinned Android certificate, an SBOM and build provenance. Signing keys exist
only as GitHub Actions secrets and in an encrypted offline backup.
