use std::cell::RefCell;

use sunbird::plugin::{
    host::{defer, now, sleep},
    stores::{Cell, sql},
    ui::{Decorator, Glyph, GlyphArt, Piece, Rendered, current_place, decorate},
};
use sunbird_sdk::Decoration;

const GOLD: u32 = 0xFFF0_B232;
const POLL_MS: u32 = 500;
const REFRESH_MS: u64 = 15_000;

struct Crown {
    member: Decorator,
    channel: Option<u64>,
    owner: Option<u64>,
    generation: u64,
    next_check: u64,
}

thread_local! {
    static CROWN: RefCell<Option<Crown>> = const { RefCell::new(None) };
}

impl Crown {
    // Sunbird caches the decoration by user ID, even across guild changes.
    fn show(&mut self, owner: Option<u64>) {
        if self.owner != owner {
            let previous = std::mem::replace(&mut self.owner, owner);
            for user in previous.into_iter().chain(owner) {
                self.member.invalidate(Some(user));
            }
        }
    }

    fn switch_to(&mut self, channel: Option<u64>) {
        self.generation = self.generation.wrapping_add(1);
        self.channel = channel;
        self.next_check = 0;
        self.show(None);
    }
}

async fn owner_of(channel: u64) -> Option<u64> {
    let result = sql(
        include_str!("owner.sql").to_owned(),
        vec![format!("{channel:020}")],
    )
    .await
    .ok()?;
    let id = match result.rows.first()?.first()? {
        Cell::Text(value) => value.parse().ok()?,
        Cell::Integer(value) => u64::try_from(*value).ok()?,
        _ => return None,
    };
    (id != 0).then_some(id)
}

async fn refresh() {
    let channel = current_place().channel.filter(|&id| id != 0);
    let request = CROWN.with_borrow_mut(|state| {
        let crown = state.as_mut()?;
        if channel != crown.channel {
            crown.switch_to(channel);
        }
        let id = channel?;
        (now() >= crown.next_check).then_some((id, crown.generation))
    });
    let Some((id, generation)) = request else {
        return;
    };
    let owner = owner_of(id).await;
    let active = current_place().channel;
    CROWN.with_borrow_mut(|state| {
        let Some(crown) = state.as_mut() else { return };
        // An account switch or a new channel can race the async lookup.
        if generation != crown.generation || active != Some(id) {
            return;
        }
        crown.show(owner);
        crown.next_check = now() + if owner.is_some() { REFRESH_MS } else { 5_000 };
    });
}

struct ForceOwnerCrown;

#[sunbird_sdk::plugin(
    platform: "desktop",
    grants: [gateway],
    description: "Shows a gold crown next to the server owner in the member list.",
    version: "1.0.0",
    author: "ImmortalWhisper",
)]
impl Plugin for ForceOwnerCrown {
    async fn init() -> Result<(), String> {
        let member = decorate(0, Decoration::MemberName.name(), 0)?;
        CROWN.set(Some(Crown {
            member,
            channel: None,
            owner: None,
            generation: 0,
            next_check: 0,
        }));
        defer(0, 0);
        Ok(())
    }

    async fn deferred(_tag: u32, _id: u64) {
        // The desktop SDK has no channel-change notification. Keep database
        // work outside the synchronous per-member rendering callback.
        loop {
            refresh().await;
            sleep(POLL_MS).await;
        }
    }

    async fn account_switched(_user: u64) {
        CROWN.with_borrow_mut(|state| {
            if let Some(crown) = state {
                crown.switch_to(None);
            }
        });
    }

    fn render(_tag: u32, user: u64) -> Option<Rendered> {
        let channel = CROWN.with_borrow(|state| {
            let crown = state.as_ref()?;
            (crown.owner == Some(user)).then_some(crown.channel?)
        })?;
        if current_place().channel != Some(channel) {
            return None;
        }
        Some(Rendered {
            pieces: vec![Piece {
                text: "♛".to_owned(),
                color: Some(GOLD),
                icons: vec![Glyph {
                    art: GlyphArt::Svg(include_str!("crown.svg").to_owned()),
                    color: Some(GOLD),
                    uri: None,
                }],
            }],
            tint: None,
        })
    }
}
