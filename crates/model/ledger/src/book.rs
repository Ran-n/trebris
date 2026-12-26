/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:23:07.532189
+ Revised: 	2026/12/26 19:23:07.532189
*/

//! The state the log adds up to.

use crate::entry::fingerprint;
use crate::{
    Account, AccountId, Asset, AssetId, Broken, Category, CategoryId, Change, Date, Done, Entry, EntryError, Estimate,
    Event, EventId, FORMAT, Goal, GoalId, Key, Party, PartyId, Price, Recurring, RecurringId, Row, Stamp, Tag, TagId,
    rules,
};
use std::collections::BTreeMap;

/// Rows of one kind by their name.
pub type Table<K, V> = BTreeMap<K, V>;

/// Everything the log adds up to. Read it freely; it changes only through [`Book::accept`] and [`Book::replay`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    accounts: Table<AccountId, Account>,
    assets: Table<AssetId, Asset>,
    events: Table<EventId, Event>,
    categories: Table<CategoryId, Category>,
    tags: Table<TagId, Tag>,
    parties: Table<PartyId, Party>,
    prices: Table<(AssetId, AssetId, String, Date), Price>,
    estimates: Table<(AssetId, Date), Estimate>,
    recurring: Table<RecurringId, Recurring>,
    done: Table<(RecurringId, Date), Done>,
    goals: Table<GoalId, Goal>,
    /// The last change of every row there is or was: a late change to a dropped row must not bring it back.
    stamps: BTreeMap<Key, Stamp>,
    /// Each device's lines by number: their own fingerprint and the one they say came before.
    chain: BTreeMap<String, BTreeMap<u64, Link>>,
    newest: i64,
}

#[derive(Clone, Debug, PartialEq)]
struct Link {
    own: String,
    prev: Option<String>,
}

macro_rules! tables {
    ($($(#[$doc:meta])* $name:ident: $key:ty => $row:ty),* $(,)?) => {
        impl Book {$(
            $(#[$doc])*
            #[must_use]
            pub fn $name(&self) -> &Table<$key, $row> {
                &self.$name
            }
        )*}
    };
}
tables! {
    /// The accounts.
    accounts: AccountId => Account,
    /// The assets.
    assets: AssetId => Asset,
    /// The events, by id: see [`Book::by_day`] for their order in time.
    events: EventId => Event,
    /// The categories.
    categories: CategoryId => Category,
    /// The tags.
    tags: TagId => Tag,
    /// The people and businesses.
    parties: PartyId => Party,
    /// The prices, by asset, what they are counted in, source and day.
    prices: (AssetId, AssetId, String, Date) => Price,
    /// The drifts, by asset and first day.
    estimates: (AssetId, Date) => Estimate,
    /// The repeating money.
    recurring: RecurringId => Recurring,
    /// The due dates come true.
    done: (RecurringId, Date) => Done,
    /// The goals.
    goals: GoalId => Goal,
}

impl Book {
    /// Whether nothing was ever written.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stamps.is_empty()
    }

    /// The events in the order they happened; those of one day in the order they were written.
    #[must_use]
    pub fn by_day(&self) -> Vec<&Event> {
        let mut events: Vec<_> = self.events.values().collect();
        events.sort_by(|a, b| (a.on, a.at, &a.id).cmp(&(b.on, b.at, &b.id)));
        events
    }

    /// What a change would break; empty when it is fine.
    #[must_use]
    pub fn check(&self, change: &Change) -> Vec<Broken> {
        let mut after = self.clone();
        let stamp = after.next_stamp(i64::MIN, "");
        after.apply(change.clone(), &stamp);
        rules::check(&after, change)
    }

    /// Takes in a change made on this device at `now` (Unix milliseconds), and gives the entry to keep.
    ///
    /// # Errors
    /// Every rule the change breaks. The book is then as it was.
    pub fn accept(&mut self, change: Change, now: i64, device: &str) -> Result<Entry, Vec<Broken>> {
        let broken = self.check(&change);
        if !broken.is_empty() {
            return Err(broken);
        }
        let entry = Entry {
            v: FORMAT,
            stamp: self.next_stamp(now, device),
            prev: self.last_link(device).map(|link| link.own.clone()),
            change,
        };
        let line = entry.to_line().map_err(|_| vec![Broken::Unwritable])?;
        self.take(entry.clone(), &line);
        Ok(entry)
    }

    /// Takes in a line of the log, whoever wrote it. Lines may come in any order and more than once: the same lines
    /// always make the same book. What another device wrote is not checked again, because refusing it here would leave
    /// the devices with different books.
    ///
    /// # Errors
    /// [`EntryError`] when the line can't be used; the book is then as it was.
    pub fn replay(&mut self, line: &str) -> Result<(), EntryError> {
        let entry = Entry::from_line(line)?;
        self.take(entry, line);
        Ok(())
    }

    /// The devices whose lines don't follow each other: one is missing, repeated with other words, or swapped.
    #[must_use]
    pub fn gaps(&self) -> Vec<&str> {
        let whole = |links: &BTreeMap<u64, Link>| {
            let mut before: Option<&str> = None;
            links.iter().zip(1..).all(|((seq, link), expected)| {
                let follows = *seq == expected && link.prev.as_deref() == before;
                before = Some(&link.own);
                follows
            })
        };
        let broken = self.chain.iter().filter(|(_, links)| !whole(links));
        broken.map(|(device, _)| device.as_str()).collect()
    }

    fn last_link(&self, device: &str) -> Option<&Link> {
        self.chain.get(device)?.last_key_value().map(|(_, link)| link)
    }

    fn next_stamp(&self, now: i64, device: &str) -> Stamp {
        let last = self.chain.get(device).and_then(|links| links.last_key_value());
        Stamp {
            at: now.max(self.newest.saturating_add(1)),
            device: device.to_owned(),
            seq: last.map_or(1, |(seq, _)| seq + 1),
        }
    }

    fn take(&mut self, entry: Entry, line: &str) {
        let Entry {
            stamp, prev, change, ..
        } = entry;
        let own = fingerprint(line);
        let links = self.chain.entry(stamp.device.clone()).or_default();
        links.insert(stamp.seq, Link { own, prev });
        self.newest = self.newest.max(stamp.at);
        self.apply(change, &stamp);
    }

    fn apply(&mut self, change: Change, stamp: &Stamp) {
        for key in change.drop {
            if self.is_news(&key, stamp) {
                self.remove(&key);
            }
        }
        for row in change.put {
            if self.is_news(&row.key(), stamp) {
                self.insert(row);
            }
        }
    }

    /// Whether `stamp` is the last word on the row, which it then is noted as.
    fn is_news(&mut self, key: &Key, stamp: &Stamp) -> bool {
        if self.stamps.get(key).is_some_and(|last| last > stamp) {
            return false;
        }
        self.stamps.insert(key.clone(), stamp.clone());
        true
    }

    fn insert(&mut self, row: Row) {
        match row {
            Row::Account(row) => drop(self.accounts.insert(row.id.clone(), row)),
            Row::Asset(row) => drop(self.assets.insert(row.id.clone(), row)),
            Row::Event(row) => drop(self.events.insert(row.id.clone(), row)),
            Row::Category(row) => drop(self.categories.insert(row.id.clone(), row)),
            Row::Tag(row) => drop(self.tags.insert(row.id.clone(), row)),
            Row::Party(row) => drop(self.parties.insert(row.id.clone(), row)),
            Row::Price(row) => {
                let key = (row.asset.clone(), row.in_asset.clone(), row.source.clone(), row.on);
                self.prices.insert(key, row);
            }
            Row::Estimate(row) => drop(self.estimates.insert((row.asset.clone(), row.from), row)),
            Row::Recurring(row) => drop(self.recurring.insert(row.id.clone(), row)),
            Row::Done(row) => drop(self.done.insert((row.recurring.clone(), row.due_on), row)),
            Row::Goal(row) => drop(self.goals.insert(row.id.clone(), row)),
        }
    }

    fn remove(&mut self, key: &Key) {
        match key {
            Key::Account(id) => drop(self.accounts.remove(id)),
            Key::Asset(id) => drop(self.assets.remove(id)),
            Key::Event(id) => drop(self.events.remove(id)),
            Key::Category(id) => drop(self.categories.remove(id)),
            Key::Tag(id) => drop(self.tags.remove(id)),
            Key::Party(id) => drop(self.parties.remove(id)),
            Key::Price(asset, in_asset, source, on) => {
                self.prices
                    .remove(&(asset.clone(), in_asset.clone(), source.clone(), *on));
            }
            Key::Estimate(asset, from) => drop(self.estimates.remove(&(asset.clone(), *from))),
            Key::Recurring(id) => drop(self.recurring.remove(id)),
            Key::Done(id, due_on) => drop(self.done.remove(&(id.clone(), *due_on))),
            Key::Goal(id) => drop(self.goals.remove(id)),
        }
    }

    /// Every row there is.
    pub fn rows(&self) -> impl Iterator<Item = Row> + '_ {
        let sorting = self.categories.values().cloned().map(Row::Category);
        let sorting = sorting.chain(self.tags.values().cloned().map(Row::Tag));
        let sorting = sorting.chain(self.parties.values().cloned().map(Row::Party));
        let held = self.assets.values().cloned().map(Row::Asset);
        let held = held.chain(self.accounts.values().cloned().map(Row::Account));
        let worth = self.prices.values().cloned().map(Row::Price);
        let worth = worth.chain(self.estimates.values().cloned().map(Row::Estimate));
        let plans = self.recurring.values().cloned().map(Row::Recurring);
        let plans = plans.chain(self.done.values().cloned().map(Row::Done));
        let plans = plans.chain(self.goals.values().cloned().map(Row::Goal));
        let events = self.events.values().cloned().map(Row::Event);
        sorting.chain(held).chain(worth).chain(events).chain(plans)
    }
}
