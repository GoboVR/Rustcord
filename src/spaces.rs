//! Spaces: named groups of servers (Gaming, Work, Friends). The server bar shows only the active
//! one's servers. Local only (`Settings::spaces`, `active_space`): nothing is sent to Discord.
//! The saved list and the rules over it are `rustcord_core::spaces`; the bar's filtering needs the
//! app's server list and is here. The rail tile, menus and modals are `ui/sidebar/spaces.rs` and
//! `ui/spaces.rs`.

pub use rustcord_core::spaces::{Space, NAME_MAX, active, default_name, holds_all, next_id, quiet, quiet_scope, toggle};

use crate::model::Id;
use crate::state::account::ServerBarItem;
use std::collections::HashMap;

/// The space's servers on the bar: servers outside it are dropped, and so are the folders left
/// empty; a folder keeps only the servers that are in it. The saved order is untouched.
pub fn filter_bar(items: Vec<ServerBarItem>, space: &Space) -> Vec<ServerBarItem> {
    items
        .into_iter()
        .filter_map(|item| match item {
            ServerBarItem::Guild(g) => space.guilds.contains(&g).then_some(item),
            ServerBarItem::Folder(mut f) => {
                f.guild_ids.retain(|g| space.guilds.contains(g));
                (!f.guild_ids.is_empty()).then_some(ServerBarItem::Folder(f))
            }
        })
        .collect()
}

/// Mentions in the servers outside the space (what its tile's badge shows, so none is missed).
pub fn outside_mentions(badges: &HashMap<Id, (bool, u32)>, space: &Space) -> u32 {
    badges.iter().filter(|(g, _)| !space.guilds.contains(g)).map(|(_, (_, mentions))| mentions).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::GuildFolder;

    fn space(id: u64, name: &str, guilds: &[u64]) -> Space {
        Space { id, name: name.into(), guilds: guilds.iter().map(|g| Id(*g)).collect(), quiet_others: false }
    }

    #[test]
    fn the_bar_keeps_the_spaces_servers_and_the_folders_that_hold_any() {
        let folder = |id, guilds: &[u64]| ServerBarItem::Folder(GuildFolder { id: Some(id), guild_ids: guilds.iter().map(|g| Id(*g)).collect(), ..Default::default() });
        let bar = vec![ServerBarItem::Guild(Id(1)), folder(7, &[2, 3]), folder(8, &[4]), ServerBarItem::Guild(Id(5))];
        let got = filter_bar(bar.clone(), &space(1, "x", &[3, 5]));
        assert_eq!(got, vec![folder(7, &[3]), ServerBarItem::Guild(Id(5))], "a folder holds only the space's servers, an empty one is gone");
        assert_eq!(filter_bar(bar, &space(1, "x", &[])), vec![]);
    }

    #[test]
    fn mentions_outside_the_space_add_up() {
        let badges = HashMap::from([(Id(1), (true, 2)), (Id(2), (true, 3)), (Id(3), (false, 0))]);
        assert_eq!(outside_mentions(&badges, &space(1, "x", &[1])), 3);
    }

    #[test]
    fn spaces_round_trip_and_old_settings_load() {
        let s = Space { quiet_others: true, ..space(3, "Work", &[7, 8]) };
        let text = toml::to_string_pretty(&crate::config::Settings { spaces: vec![s.clone()], active_space: Some(3), ..Default::default() }).unwrap();
        let back: crate::config::Settings = toml::from_str(&text).unwrap();
        assert_eq!((back.spaces, back.active_space), (vec![s], Some(3)));
        let old: crate::config::Settings = toml::from_str("zoom = 1.0\n").unwrap();
        assert!(old.spaces.is_empty() && old.active_space.is_none());
    }
}
