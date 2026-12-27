<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 20:59:25.833827
+ Revised: 	2026/12/27 02:18:05.660364
-->

# User guide

[Documentation](README.md) · **User guide** · [Privacy and sync](privacy-and-sync.md)

## Install it

| On | File | How |
| --- | --- | --- |
| Windows | `…-windows-x86_64-setup.exe` | Open it. If Windows says it protected your PC, press **More info**, then **Run anyway**. It installs for everybody and asks for an administrator; **only for me** does without |
| Windows, without installing | `…-windows-x86_64-portable.exe` | Put it where you like and open it. Your ledger is kept with your user's data, not beside the file |
| Android | `…-android-universal.apk` | Open it on the phone, and let your browser or file app install apps when Android asks |

They are on [GitHub](https://github.com/Ran-n/trebris/releases/latest) and [GitLab](https://gitlab.com/Ran-n/trebris/-/releases).

## The first time

Write the name of each account and how much is in it now. You can leave the names empty, remove a line, or add more. That is all Trebris needs: older money doesn't have to be written.

The flag in the corner changes the language. Later it is in **You, Settings**.

If you already have a backup file, choose **I have a backup file** instead, pick the file and type its recovery code.

## Money

**Add** (the gold button) has four kinds:

| Kind | For | What it asks |
| --- | --- | --- |
| Spent | Anything you pay | Amount, category, account; tags, day, name and whether it repeats |
| Received | Salary, rent, gifts | The same, with the account it goes into |
| Moved | From one of your accounts to another | Amount and both accounts. It is neither spending nor income |
| Bought | Shares, crypto, metal, cards, a home, a vehicle | What it is, how many, what it cost. Tick **I already had it** if you owned it before Trebris |

**Categories** say what a payment was: Transport, and inside it Car fuel, Bus or Train. A payment has one. You can make, rename and delete them, and give them an icon.

**Tags** put together what belongs together whatever its category: a trip, a party, the car. A payment can have several. Write `Paris 2026` on each payment of the trip, and **Money, Tags** shows what the trip cost, day by day and by category.

**History** finds any movement by name, account, category or tag. Press one to change or delete it; **Undo** takes the deletion back.

Press an account to see only its movements and to correct its balance. The difference is noted apart and counts neither as spending nor as income.

Something that repeats shows under **Coming up** on the overview. It isn't written by itself: press it when it is paid, and correct the amount if it changed.

## What you own

Each thing has its own page with its value over time. **Set today's value** keeps it right; for a car you can also write how much it loses a year. **Add its loan** to a home or a vehicle shows the part that is yours, what each year's payments do, and what paying more each month would save.

## Analysis

When you would reach your next goal, how your worth changed each month, and a few facts worth knowing. The forecast adds what you usually keep each month and lets it grow 2.5 % a year; the band goes from 0 to 5 %. It is arithmetic, not a promise.

## Keep a backup

Everything is only on your device, encrypted. If the device is lost and there is no backup, so is the ledger.

1. **You, Save a backup** writes one encrypted file to your downloads.
2. The first time it shows a **recovery code**. Write it down and keep it apart from the file. Later backups use the same one.
3. Nobody can open the file without the code, us included.

On Android 9 and earlier the file goes to the app's own folder, which disappears when the app is uninstalled: copy it somewhere else.

To go back to a backup on another device, choose **I have a backup file** the first time you open Trebris there.

## Updates

Every time it opens, and once an hour while it stays open, Trebris asks GitHub and GitLab whether there is a new version, and says so in a corner. **Update and restart** downloads it, checks that it is genuine, and opens it; your ledger stays as it was. If you are in the middle of writing something down, it waits until you close the app. On Android the system asks you to confirm, and the first time also to let Trebris install apps; it closes Trebris to update it, so finish what you are writing before you confirm.

**Skip this version** says nothing more until there is a newer one, except on the first screen and those that say your ledger can't be opened: they offer it again the next time you open Trebris. **You, Updates** has **Check now** and turns the question off. Those same screens always ask, because the settings can't be reached from there.

Uninstalling Trebris from Windows leaves your ledger there. Uninstalling it from Android deletes it: save a backup first.

## In a browser

The page is updated by itself when you open it and no other tab has it open.

The ledger is kept by that browser alone. Clearing the site's data deletes it, so save a backup. Only one tab at a time can have it open.
