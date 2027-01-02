# Real-device checklist before a store release

Owner: E (runs it on the devices). Decision: ADR-019. A release is not published until each row for its systems has a name and a date.

Write the name of the person who ran the row and the date, and the device (model and OS version). A row that fails stays open, with a note on what failed; the release waits.

## The four checks on each system

For every system, run these four in order:

1. **Launch**: the app opens to the home screen within a few seconds, with no error and no blank screen. Close it and open it again: the same screen comes back.
2. **Sign-in**: sign in with a passkey on the device. Sign out. Sign in again. The session survives closing the app. *(Not on Linux until the fallback in US-313 exists.)*
3. **Offline solo match**: turn on airplane mode. Start a solo match against bots, play it to the end. Close the app in the middle of a second match, open it again, and resume it. The match is not counted in ratings. *(Depends on US-304 to US-306.)*
4. **Online match**: turn airplane mode off. Join a table with another player (or a second device). Play one round. Check that the moves reach the other player.

## Phones (Android, iPhone)

| Device (model, OS) | Name | Date | Launch | Sign-in | Offline solo | Online | Notes |
|---|---|---|---|---|---|---|---|
| Android phone: Galaxy S26 Ultra, Android 17 | | | ☐ | ☐ | ☐ | ☐ | |
| iPhone (model, iOS version) | | | ☐ | ☐ | ☐ | ☐ | *Apple store build waits for ADR-015.* |

Also on each phone:

- Portrait and landscape: the cards, the score and the buttons are all visible and can be tapped (44 px or more).
- Touch: a card lifts and plays with one tap (or two, with "Confirm before playing" on).
- The system back gesture leaves a screen and does not close a match in progress.
- Bot timing (US-304): time one bot turn with a stopwatch over one round, and compare it with the web version on the same phone. Record both numbers in Notes.

## Tablets (Android and iPad)

| Device | Name | Date | Launch | Sign-in | Offline solo | Online | Notes |
|---|---|---|---|---|---|---|---|
| | | | ☐ | ☐ | ☐ | ☐ | |

Portrait and landscape, as for phones. Check that the layout uses the width (no stretched phone layout).

## Computers

| System | Device | Name | Date | Launch | Sign-in | Offline solo | Online | Notes |
|---|---|---|---|---|---|---|---|---|
| Linux | | | | ☐ | ☐ (fallback, US-313) | ☐ | ☐ | |
| Windows | | | | ☐ | ☐ | ☐ | ☐ | Windows Hello passkey (US-312). |
| macOS | | | | ☐ | ☐ | ☐ | ☐ | Depends on ADR-015. |

## Privacy claims (ADR-018)

Check each claim in "On your device" on the device:

- [ ] The settings survive a restart of the app.
- [ ] The unfinished offline game is still there after a restart, and gone after "leave game".
- [ ] No notification appears when the app is closed.
- [ ] The app asks for no permission beyond the system's own sign-in prompt and, if E turns it on, the notification permission.
- [ ] Uninstalling the app removes its settings and its keychain entry.

## Release record

| Release | Date | Systems checked | Checked by | Open rows |
|---|---|---|---|---|
| | | | | |
