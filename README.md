# Crease

**Offline cricket scoring for Android, built with Rust.** Create squads, set local rules and score a match ball by ball on one phone. No account or network connection is required.

[Android test builds](https://github.com/MuthuKumar-dev45/crease-cricket-scorer/releases) · [Build from source](#build-from-source) · [Scoring rules](#scoring-rules)

## Start a match

1. Choose **Continue as guest**. To try a sample match first, open **More → Practice**. Practice runs in memory and leaves your own matches untouched.
2. Create two teams and add players. To move an existing player, choose their profile in **Add player**. The same profile keeps its career stats. Past matches keep their original squads.
3. Choose **New match**. Set the overs, penalties and maximum overs per bowler. Record the toss, choose the openers and select the first bowler.
4. Tap the run buttons to score. Use **Wide**, **No ball**, **Byes** or **Wicket** for other deliveries. Open **Scorecard** for both innings and the ball history.
5. Return to **Home** to resume a saved match. Tap or drag across the glass navigation bar and release over a tab to open it.

## Scoring rules

| Setting | Behaviour |
| --- | --- |
| Squads | No fixed XI. A single player can play a one-over match solo. Multi-over matches require at least two players per side. |
| Bowling rotation | A bowler must sit out the following over. This applies even with **Unlimited** selected. |
| Max overs per bowler | Choose **1**, **2**, **Custom** or **Unlimited** for each match. Only legal balls count. Both teams must have enough capacity to finish their innings. |
| Wides and no-balls | Set each penalty to 0 or 1. Enter only additional runs. Both require another delivery. A wide with a one-run penalty and two additional runs appears as **Wd3**. |
| Strike | Odd runs and the end of an over switch ends. **Swap** changes strike manually without recording a ball. |
| Retirement | **Retire** allows a player to return. **Retired out** records a wicket. |
| Corrections | **Undo** reverses one action at a time, including bowler and batter selections. **Correct last action** can reopen a result. |

For example, seven bowlers capped at one over each can cover seven overs. For a ten-over match, increase the cap to two or add players. The next-bowler list explains unavailable choices, including a selection that would leave only consecutive overs at the end.

## Player records and awards

- Open **Players** for current and previous teams, batting and bowling figures, and an optional recent-runs chart.
- **Best Bowler** ranks credited wickets first, then lower economy, then more legal deliveries. Run outs do not count. At equal wickets, a measured economy ranks above an undefined one.
- **Player of the Match** scores one point per run and 20 per bowling wicket. Exact award ties favour the earlier player profile.

## Storage and limitations

Crease saves matches in the app's private storage. Install updates with the same signing key to keep data. **Uninstalling or clearing storage deletes local records.** Older matches without a bowler cap load as Unlimited and retain their scoring history.

Google and phone sign-in, cloud backup and live sharing are not available. The scorer does not handle combined extra-plus-run-out deliveries, DLS, automatic free hits or super overs.

## Build from source

The tested setup uses Windows, PowerShell 7, Rust with the MSVC host toolchain, Android Studio's JBR and an Android SDK at `ANDROID_HOME`.

| Component | Tested configuration |
| --- | --- |
| Android | API 26+ with an up-to-date System WebView |
| Architectures | arm64-v8a, x86_64 |
| SDK platform and build tools | android-34, 35.0.0 |
| NDK | 28.2.13676358 |

From the repository root, run the following commands. Adjust paths in [build.ps1](build.ps1) if your SDK or JBR is installed elsewhere.

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
$env:CARGO_HOME = "$PWD\.cargo-cache"
cargo test --locked --lib
./build.ps1
```

The script uses an existing Android debug keystore at `$HOME\.android\debug.keystore`, builds both native libraries, packages the Android app and verifies the signature on `Crease.apk`. This is a test build. Keep signing keys private and configure a production signing key before store distribution.

To install on one connected test device with USB debugging enabled, run

```powershell
& "$env:ANDROID_HOME\platform-tools\adb.exe" install -r .\Crease.apk
```

## Project layout

| File | Responsibility |
| --- | --- |
| [src/app.rs](src/app.rs) | Rust scoring engine, navigation, views, player stats, awards, JSON storage and JNI entry point |
| [src/tests.rs](src/tests.rs) | Scoring, over limits, match recovery, transfers and award tests |
| [android/Main.java](android/Main.java) | Android Activity and local WebView bridge |
| [assets/index.html](assets/index.html) | Glass styling, embedded graphics and touch gestures |

No server, Gradle project or JavaScript package installation is needed.
