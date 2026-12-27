# Crease

**Offline Android cricket scoring for gully matches.** Set your own rules, keep player records and share the result as an image. No account or network connection is needed to score.

[Published releases](https://github.com/MuthuKumar-dev45/crease-cricket-scorer/releases) · [Screen gallery](#screen-gallery) · [Build from source](#build-from-source)

## Crease 1.2.0

- Open the scorecard from Home. Compare runs by over, then expand an over for bowlers, runs, wickets and delivery history. The scoring screen keeps the previous over in reach.
- Change a bowler before the first delivery or midway through an over. Partial overs count toward legal-ball limits. Everyone who bowled in the previous over sits out the next one.
- Pick a shared player for both sides. Switch bowlers if that player comes in to bat. Add late arrivals to either side for this match or keep them on the team.
- Enable **Last batter standing** to keep playing after the penultimate wicket. Add or remove player photos locally.

## Live sharing (beta)

Start sharing for one match. Anyone with the viewer link can follow that match in a browser. Keep the link private. Rotate it to cut off old viewers or stop sharing to delete the room. Player photos and unrelated matches stay on the device.

For a scoring handoff, send the six-digit code privately. It expires after ten minutes. Compare the request identifier with the scorer before approving. Only one scorer can write at a time. Take control back in the app for advanced actions. The browser supports basic scoring, extras, bowled and striker run-out, strike swaps, player selection and undo. Keep the app open for live updates. Offline matches work without this service.

| live | split | card |
|---|---|---|
| ![live](docs/screens/live.jpg) | ![split](docs/screens/split.jpg) | ![card](docs/screens/card.jpg) |

| shared | late | solo |
|---|---|---|
| ![shared](docs/screens/shared.jpg) | ![late](docs/screens/late.jpg) | ![solo](docs/screens/solo.jpg) |

| sharing | viewer | editor |
|---|---|---|
| ![sharing](docs/screens/sharing.jpg) | ![viewer](docs/screens/viewer.jpg) | ![editor](docs/screens/editor.jpg) |

| home | light-score | profile |
|---|---|---|
| ![home](docs/screens/home.jpg) | ![light-score](docs/screens/light-score.jpg) | ![profile](docs/screens/profile.jpg) |

### Score from another Android phone

1. The owner opens **Live sharing → New scorer code**. Send the app code privately. The shorter six-digit code is for the web viewer.
2. On the second phone open **Home → Join as scorer**, enter the app code and request access. Both codes share a ten-minute expiry and a single use.
3. Compare the eight-character confirmation ID with the owner. The owner approves the matching request. The owner can still watch and take scoring back.
4. Use the regular scoring screens for deliveries, extras, dismissals, retirements, strike swaps, bowler changes, late arrivals, undo, innings transitions, Super Overs, scorecards and match posters. New players are match-only. Access management stays with the owner.
5. Tap **Return to owner** when finished. Leaving the screen keeps the assignment. Reopen **Join as scorer** to resume. After a connection error, refresh and verify the last ball before retrying.

The guest needs internet for each action. The service applies the same Rust scoring rules with revision checks. The match stays separate from the guest's local records. Joining never requires a Google account or SMS.

<img src="docs/screens/app-editor.jpg" width="290" alt="Android guest scorer with return-to-owner control">

## Optional live service

On Linux run `CARGO_TARGET_DIR=$HOME/crease/target cargo build --locked --release --manifest-path live/Cargo.toml`. See `live/crease-live.service` for a user service example. Keep the SQLite database private and proxy the loopback listener on port 4387 through HTTPS. Set `CREASE_LIVE_URL` to the public HTTPS origin before building Android. Keep credentials out of the app and repository.

## What's new in 1.1.0

| Call the toss | Automatic free hit | Share a result |
| :---: | :---: | :---: |
| [![Call the toss](docs/screens/toss.jpg)](docs/screens/toss.jpg) | [![Automatic free hit](docs/screens/free-hit.jpg)](docs/screens/free-hit.jpg) | [![Share a result](docs/screens/poster.jpg)](docs/screens/poster.jpg) |

1. **Coin toss.** Pick the team that flips. The other team calls Heads or Tails before the animation. The phone draws a random face. The winner chooses whether to bat or bowl. You can also record a physical toss.
2. **Shareable match poster.** Open a completed match and tap **Match poster → Share image**. Pick WhatsApp or another app from the Android share sheet. **Save PNG** creates a 1080 × 1350 image with scores, awards and any deciding Super Over.
3. **Backup and restore.** In **More → Backup & restore**, export a JSON file to a location you control. On another device, choose the file and review the counts before replacing local data. This is a replacement, not a merge. Keep the unencrypted file private. The import limit is 32 MB.
4. **Super Overs.** On a tie, keep the tie or start a one-over decider. The chasing side bats first. Six legal balls, two wickets, exhaustion of available batters or reaching the target ends an innings. Another tie allows another round. Each round has its own scorecard. Career totals and match awards use regulation play.
5. **Partnerships.** Tap the current stand to see individual contributions, extras, total runs and legal balls. Previous stands remain in the scorecard.
6. **Automatic free hits.** A no-ball sets up a free hit. Wides and further no-balls carry it forward to the next legal delivery. Of the dismissal types supported here, only run out is available on a free hit.
7. **Light and dark themes.** Choose a theme under **More**. Your preference is saved on this device.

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

Google and phone sign-in, automatic cloud sync, tournaments, DLS and combined extra-plus-run-out deliveries are outside this version. Save a backup before switching devices or uninstalling.

## Screen gallery

These are previews of the app's Rust-rendered views with sample squads. Select a section to expand it and tap any image for the full view.

<details>
<summary>Start playing</summary>

| Guest access | Resume a match | Light theme |
| :---: | :---: | :---: |
| [![Guest access](docs/screens/welcome.jpg)](docs/screens/welcome.jpg) | [![Resume a match](docs/screens/home.jpg)](docs/screens/home.jpg) | [![Light theme](docs/screens/light.jpg)](docs/screens/light.jpg) |

| Teams | Create a team | Manage a squad |
| :---: | :---: | :---: |
| [![Teams](docs/screens/teams.jpg)](docs/screens/teams.jpg) | [![Create a team](docs/screens/create-team.jpg)](docs/screens/create-team.jpg) | [![Manage a squad](docs/screens/squad.jpg)](docs/screens/squad.jpg) |

</details>

<details>
<summary>Player records</summary>

| Add or reuse a player | All players | Career statistics |
| :---: | :---: | :---: |
| [![Add or reuse a player](docs/screens/add-player.jpg)](docs/screens/add-player.jpg) | [![All players](docs/screens/players.jpg)](docs/screens/players.jpg) | [![Career statistics](docs/screens/profile.jpg)](docs/screens/profile.jpg) |

| Edit a profile | Change teams | Remove from squad |
| :---: | :---: | :---: |
| [![Edit a profile](docs/screens/edit.jpg)](docs/screens/edit.jpg) | [![Change teams](docs/screens/transfer.jpg)](docs/screens/transfer.jpg) | [![Remove from squad](docs/screens/remove.jpg)](docs/screens/remove.jpg) |

</details>

<details>
<summary>Match setup</summary>

| Match rules | Toss result | Manual toss |
| :---: | :---: | :---: |
| [![Match rules](docs/screens/settings.jpg)](docs/screens/settings.jpg) | [![Toss result](docs/screens/winner.jpg)](docs/screens/winner.jpg) | [![Manual toss](docs/screens/manual.jpg)](docs/screens/manual.jpg) |

| Starting players | Review settings | Next bowler |
| :---: | :---: | :---: |
| [![Starting players](docs/screens/openers.jpg)](docs/screens/openers.jpg) | [![Review settings](docs/screens/rules.jpg)](docs/screens/rules.jpg) | [![Next bowler](docs/screens/bowler.jpg)](docs/screens/bowler.jpg) |

</details>

<details>
<summary>Live scoring</summary>

| Dark theme | Daylight scoring | Batting partnerships |
| :---: | :---: | :---: |
| [![Dark theme](docs/screens/live.jpg)](docs/screens/live.jpg) | [![Daylight scoring](docs/screens/light-score.jpg)](docs/screens/light-score.jpg) | [![Batting partnerships](docs/screens/partnership.jpg)](docs/screens/partnership.jpg) |

| Wides | No-balls | Byes and leg byes |
| :---: | :---: | :---: |
| [![Wides](docs/screens/wide.jpg)](docs/screens/wide.jpg) | [![No-balls](docs/screens/no-ball.jpg)](docs/screens/no-ball.jpg) | [![Byes and leg byes](docs/screens/byes.jpg)](docs/screens/byes.jpg) |

| Wicket type | Choose fielder | Run out |
| :---: | :---: | :---: |
| [![Wicket type](docs/screens/wicket.jpg)](docs/screens/wicket.jpg) | [![Choose fielder](docs/screens/caught.jpg)](docs/screens/caught.jpg) | [![Run out](docs/screens/run-out.jpg)](docs/screens/run-out.jpg) |

| Next batter | Retirement | Correct the last action |
| :---: | :---: | :---: |
| [![Next batter](docs/screens/batter.jpg)](docs/screens/batter.jpg) | [![Retirement](docs/screens/retire.jpg)](docs/screens/retire.jpg) | [![Correct the last action](docs/screens/undo.jpg)](docs/screens/undo.jpg) |

</details>

<details>
<summary>Innings and results</summary>

| Close an innings | Innings break | Chase target |
| :---: | :---: | :---: |
| [![Close an innings](docs/screens/end.jpg)](docs/screens/end.jpg) | [![Innings break](docs/screens/break.jpg)](docs/screens/break.jpg) | [![Chase target](docs/screens/chase.jpg)](docs/screens/chase.jpg) |

| Scorecard | Delivery history | Saved matches |
| :---: | :---: | :---: |
| [![Scorecard](docs/screens/card.jpg)](docs/screens/card.jpg) | [![Delivery history](docs/screens/history.jpg)](docs/screens/history.jpg) | [![Saved matches](docs/screens/matches.jpg)](docs/screens/matches.jpg) |

| Tied match | Super Over | Result and awards |
| :---: | :---: | :---: |
| [![Tied match](docs/screens/tie.jpg)](docs/screens/tie.jpg) | [![Super Over](docs/screens/super-over.jpg)](docs/screens/super-over.jpg) | [![Result and awards](docs/screens/result.jpg)](docs/screens/result.jpg) |

</details>

<details>
<summary>Preferences and backups</summary>

| Preferences | Save a backup | Review before replacing |
| :---: | :---: | :---: |
| [![Preferences](docs/screens/more.jpg)](docs/screens/more.jpg) | [![Save a backup](docs/screens/backup.jpg)](docs/screens/backup.jpg) | [![Review before replacing](docs/screens/restore.jpg)](docs/screens/restore.jpg) |

</details>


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
| [src/features.rs](src/features.rs) | Toss, partnerships, Super Overs and match poster data |
| [src/backup.rs](src/backup.rs) | Backup validation and event replay |
| [android/PosterProvider.java](android/PosterProvider.java) | Read-only sharing of generated PNG images |
| [src/tests.rs](src/tests.rs) | Scoring, over limits, match recovery, transfers and award tests |
| [android/Main.java](android/Main.java) | Android Activity and local WebView bridge |
| [assets/index.html](assets/index.html) | Glass styling, embedded graphics and touch gestures |

For offline scoring, no server, Gradle project or JavaScript package installation is needed.
