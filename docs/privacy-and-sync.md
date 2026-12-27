<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 18:38:23.263778
+ Revised: 	2026/12/27 02:08:23.506878
-->

# Privacy and sync

> **Status:** approved on 2026-12-26. The encrypted ledger on the device, the backup file with its recovery code, and the look for a new version are built; accounts, sync, habit figures and the shared picture are not.

The promise: **nobody but the person can read their finances, us included.** This page says how each part keeps it, and what the server still learns.

## What the server knows

| It knows | It never knows |
| --- | --- |
| E-mail address, and whether the plan is paid | Accounts, amounts, names, notes, goals |
| How many devices, and when they sync | Which shares, coins, metals or cards someone holds |
| How many sealed blocks and how large (rounded up to fixed sizes) | The password and the recovery code |
| The network address of a connection, never written to a log | Who sent which habit answer |

## What the app asks for today

There is no server yet. The Windows and Android apps ask GitHub and GitLab for the newest version two seconds after every start and once an hour while they stay open (15 minutes after a failure), and download it from one of them when the person says so. The request says `Trebris/<version>` and nothing else about the person; both see the network address it comes from. **You, Updates** turns it off. Screens without a way to the settings (the first one, and those of a ledger that can't be opened) ask all the same, since there is no other way to update from there; when a later version wrote part of the ledger, the app asks at once. The web app asks nothing.

## Keys

- Each person's ledger has one random 256-bit **vault key**, made on their first device. Everything is sealed with it before leaving the device (XChaCha20-Poly1305).
- **Signing in** uses OPAQUE ([RFC 9807](https://www.rfc-editor.org/rfc/rfc9807)): the server checks the password without ever receiving it. The same exchange gives the device a second secret the server never sees, its export key, and that one locks the vault key. So one password does both jobs safely.
- The server stores the vault key only in locked form: one copy opened by the password, one by the recovery code.
- The recovery code also gives two separate secrets: one opens the vault key, the other proves to the server that it is the right person, so a new password can be set with the code alone. The server keeps only what it needs to check that proof, and can work out neither secret from it.
- Someone who only uses the app on one device needs no account and sends nothing. They can save an encrypted backup file, opened by its own recovery code, so a lost phone does not mean lost data.

## Recovery

At sign-up the app shows a **recovery code** (128 random bits plus a check against typing mistakes, written as six groups of five) and asks for two of its groups before going on, so it has really been saved.

| What happened | Way back in |
| --- | --- |
| New phone | Sign in with the password |
| Forgot the password, still signed in somewhere | Set a new password on that device |
| Forgot the password, no device left | The recovery code, then a new password |
| Lost the password, every device and the code | **None.** The data can't be opened by anyone |

The last line is the price of the promise: a server that could reset it could also read it. The app says so before the account is made. An e-mail alone can delete an account, after a waiting period and a notice, but never open it.

Removing a device or suspecting a leak makes a new vault key, and the ledger is sealed again with it.

## Sync

- Each change on a device is a small entry: which row, what it says now, when, and from which device. Entries are sealed and added to the end of the person's list on the server.
- Other devices fetch what they lack, open it and apply it. The server can't merge, because it can't read; **the devices merge**. New rows are all kept. If two devices changed the same row while apart, the later change wins and the older one stays in the list.
- An event and its postings travel as one entry, so nobody ever sees half a movement.
- Every entry includes a fingerprint (BLAKE3) of the one before it from that device. A server that drops, repeats or reorders entries is noticed.
- From time to time a device packs everything into a sealed snapshot, so a new device starts fast and old entries can go.

## Prices without telling what you hold

Asking the server for the price of one share would reveal the portfolio. So devices download **whole daily lists** (all currencies and metals, the main coins, each stock exchange) and pick from them locally. Exchanges are fetched in a few large groups, so the choice says little.

Bank connections and a person's own price keys run from the device straight to that service. Their keys stay in the device's protected storage and are not synced.

## Habit figures

Off until someone says yes, and they can stop at any time.

1. The device works out a few answers as **ranges**, for example "saves 10 to 15 %". Each answer is sent on its own, with only the country and an age range, so answers can't be put together into a profile.
2. While signed in, the device gets a few **blind-signed tokens** (Privacy Pass, [RFC 9578](https://www.rfc-editor.org/rfc/rfc9578)): the server signs them without seeing them. Later it can tell that a token is genuine, but not whose it was. This also stops one account from answering a thousand times.
3. Each answer goes with one token, on a separate connection with no sign-in, at a random moment within some days.
4. Results are published only for groups of 100 people or more. The single answers are deleted once counted.

A connection still shows a network address. The server doesn't record it, but that part rests on trust. A relay run by someone else (Oblivious HTTP, [RFC 9458](https://www.rfc-editor.org/rfc/rfc9458)) would remove it, and can be added later without changing the rest.

The consent text and the group sizes need a legal check before launch.

## The shared picture

- It is drawn **on the device** and handed to the phone's share menu. No server sees it and there is no public link.
- It can show growth in percent, goals and streaks, a wealth level and a place among users. It never shows amounts, account names or what is held.
- For the place among users, the server publishes the same table to everyone ("top 10 % saves more than …") and the device finds its own place. It appears only when that table counts at least 100 people.
- The wealth level is off until it's turned on, and sharing always shows a warning first: a public picture can make someone a target.
- The picture has no hidden data (place, time, device).
- Nobody can check that a picture is true. It is a boast, not a certificate, and the app never presents it as proof.

## What this doesn't protect against

- A device that is already taken over, or someone looking at the screen. A button hides the amounts; a lock of the app's own is still to come.
- **The web version** gets its code from our server each time, so it asks for more trust than the installed apps. The app says so when signing in on the web.
- A weak password that is guessed. The app refuses short and common ones and slows down repeated tries.

## Building blocks

Only published, reviewed ones: `opaque-ke` for sign-in, RustCrypto's XChaCha20-Poly1305, Argon2id and HKDF, and `blind-rsa-signatures` for the tokens. No cryptography of our own. The whole path gets an outside review before launch, if a free one can be found; if not, the documentation says it had none.
