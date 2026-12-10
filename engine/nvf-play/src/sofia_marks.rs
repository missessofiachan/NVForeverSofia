//! Sofia fork auto-sell [TRASH], auto-loot [AUTO], and auto-buy [BUY] menu actions.
use super::*;

impl MenuModel {
    /// Auto-sell player items marked as trash (`sofia-trash-auto-sell`), stopping whenever
    /// an item exceeds the vendor's remaining caps so no item is given away for 0 caps.
    pub fn auto_sell_trash(&mut self, world: &mut World<'_>) -> Result<(u32, u32), SimError> {
        if !fnv_sim::custom_tweaks::trash_auto_sell() {
            return Ok((0, 0));
        }
        let Some(t) = self.trade.as_ref() else {
            return Ok((0, 0));
        };
        let (stock, caps_id) = (t.stock, t.caps);
        let mut vendor_caps = t.purse[Side::Container as usize];
        if vendor_caps <= 0 {
            return Ok((0, 0));
        }
        let mut plan: Vec<(FormId, i32, i32)> = Vec::new();
        for row in &self.list(Side::Player).rows {
            if row.folder.is_some() || row.equipped || row.quest || row.count <= 0 {
                continue;
            }
            if !fnv_sim::custom_tweaks::is_trash_item(row.item.0) {
                continue;
            }
            let unit_price = row.price.unwrap_or(0.0).round() as i32;
            if unit_price <= 0 {
                continue;
            }
            let affordable = (vendor_caps / unit_price).min(row.count);
            if affordable <= 0 {
                continue;
            }
            let earned = unit_price * affordable;
            vendor_caps -= earned;
            plan.push((row.item, affordable, earned));
            if vendor_caps <= 0 {
                break;
            }
        }
        if plan.is_empty() {
            return Ok((0, 0));
        }
        let mut total_items = 0u32;
        let mut total_caps = 0u32;
        for (item, count, earned) in plan {
            world.transfer(PLAYER, stock, item, count)?;
            world.transfer(stock, PLAYER, caps_id, earned)?;
            total_items += count as u32;
            total_caps += earned as u32;
        }
        self.refresh(world)?;
        Ok((total_items, total_caps))
    }

    /// Auto-loot container items marked as `[AUTO]` (`sofia-auto-loot`), skipping stealing.
    pub fn auto_loot_marked(&mut self, world: &mut World<'_>) -> Result<u32, SimError> {
        if !fnv_sim::custom_tweaks::auto_loot() || self.steal.is_some() {
            return Ok(0);
        }
        let Mode::Container(container) = self.mode else {
            return Ok(0);
        };
        let plan: Vec<(FormId, i32)> = self
            .list(Side::Container)
            .rows
            .iter()
            .filter(|r| r.folder.is_none() && r.count > 0 && fnv_sim::custom_tweaks::is_auto_loot_item(r.item.0))
            .map(|r| (r.item, r.count))
            .collect();
        if plan.is_empty() {
            return Ok(0);
        }
        let mut total_items = 0u32;
        for (item, count) in plan {
            world.transfer(container, PLAYER, item, count)?;
            total_items += count as u32;
        }
        self.refresh(world)?;
        Ok(total_items)
    }

    /// Auto-buy vendor items marked as `[BUY]` (`sofia-auto-buy`), stopping whenever
    /// an item exceeds the player's remaining caps.
    pub fn auto_buy_marked(&mut self, world: &mut World<'_>) -> Result<(u32, u32), SimError> {
        if !fnv_sim::custom_tweaks::auto_buy() {
            return Ok((0, 0));
        }
        let Some(t) = self.trade.as_ref() else {
            return Ok((0, 0));
        };
        let (stock, caps_id) = (t.stock, t.caps);
        let mut player_caps = t.purse[Side::Player as usize];
        if player_caps <= 0 {
            return Ok((0, 0));
        }
        let mut plan: Vec<(FormId, i32, i32)> = Vec::new();
        for row in &self.list(Side::Container).rows {
            if row.folder.is_some() || row.count <= 0 {
                continue;
            }
            if !fnv_sim::custom_tweaks::is_auto_buy_item(row.item.0)
                || (fnv_sim::custom_tweaks::trash_auto_sell() && fnv_sim::custom_tweaks::is_trash_item(row.item.0))
            {
                continue;
            }
            let unit_price = row.price.unwrap_or(0.0).round() as i32;
            if unit_price <= 0 {
                continue;
            }
            let affordable = (player_caps / unit_price).min(row.count);
            if affordable <= 0 {
                continue;
            }
            let cost = unit_price * affordable;
            player_caps -= cost;
            plan.push((row.item, affordable, cost));
            if player_caps <= 0 {
                break;
            }
        }
        if plan.is_empty() {
            return Ok((0, 0));
        }
        let mut total_items = 0u32;
        let mut total_caps = 0u32;
        for (item, count, cost) in plan {
            world.transfer(stock, PLAYER, item, count)?;
            world.transfer(PLAYER, stock, caps_id, cost)?;
            total_items += count as u32;
            total_caps += cost as u32;
        }
        self.refresh(world)?;
        Ok((total_items, total_caps))
    }

}
