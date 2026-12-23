use super::super::{err, GameState, Reply};
use crate::world::ItemDef;
use tracing::info;

fn resolve_item(items: &[ItemDef], target: &str, available: &[String]) -> Option<String> {
    items
        .iter()
        .find(|item| {
            available.contains(&item.id)
                && (item.id.eq_ignore_ascii_case(target.trim())
                    || item.name.eq_ignore_ascii_case(target.trim()))
        })
        .map(|item| item.id.clone())
}
