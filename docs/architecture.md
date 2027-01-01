# How FluidMileage is built

```
web/                        Svelte 5 screens, the same on every device
  └─ call("cmd", args) ──►  apps/desktop/src-tauri   Tauri shell: window, key, files, internet, updates
                              ├─ crates/core          all the rules and the encrypted database
                              └─ apps/desktop/plugins/fmnative   Kotlin: finds drives, reminders, Keystore
```

* **`crates/core`** has no internet and no screen. `App::call(cmd, args)` takes and returns JSON.
  Every change is written to a log and can be undone. Storage is SQLCipher.
* **`apps/desktop/src-tauri`** is the app on Android, Windows and Linux. The page can only call the
  commands listed in `run()` in `lib.rs`; the page itself has no internet access (strict CSP).
* **`crates/devserver`** puts the real core, in memory, behind `http://127.0.0.1` so the screens can
  be worked on and tested in a normal browser. It is never shipped.

## Finding drives (Android)

`TrackService` rests until the phone moves (WAIT), looks for a short time (LOOK), and writes GPS
points while driving (DRIVE). Points go to an encrypted file, so nothing is lost when Android closes
the app. When the app opens, the core turns points into stops and drives, matches stops to saved
places, and decides what counts. Then the points are deleted.

## The key

The database key is 32 random bytes, kept in the Android Keystore, Windows Credential Manager or the
Linux keyring. Linux computers without a keyring get a file only that user can read. A backup file is
made by the person, and can be locked with a password they choose.

## Updates

The app reads the newest release on GitHub. Downloads must match `SHA256SUMS`, which must be signed
by the release key built into the app. On computers the updater key is checked too, and on Android
the APK must carry the official certificate. See [verify.md](verify.md).

## Numbers we hold ourselves to

`scripts/bench.sh` fails if any page needs more than its limit with 100,000 drives and 20,000
places. The browser tests check every page at eight sizes, from 320 pixels to very wide, and with
text at almost twice the size.
