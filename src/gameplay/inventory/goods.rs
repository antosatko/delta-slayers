//! Goods: a bundle of resources and items moved between inventories, shops, and
//! the ground.

use super::*;

/// Items and resources together, as dropped on the ground in a bundle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Goods {
    /// One stack per item kind.
    pub items: Vec<ItemInstance>,
    /// Amount per `ResourceKind`.
    pub resources: [u32; 3],
}

impl Goods {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.resources.iter().all(|amount| *amount == 0)
    }

    pub fn resource(&self, kind: ResourceKind) -> u32 {
        self.resources[kind.index()]
    }

    /// How many items of `kind` there are.
    pub fn item_count(&self, kind: ItemKind) -> u32 {
        self.items
            .iter()
            .filter(|item| item.kind == kind)
            .map(|item| item.count)
            .sum()
    }

    pub fn capacity_subunits(&self) -> u32 {
        let resources = ResourceKind::ALL.into_iter().fold(0_u64, |total, kind| {
            total + u64::from(self.resource(kind)) * u64::from(kind.capacity_subunits_per_unit())
        });
        let items = self
            .items
            .iter()
            .fold(0_u64, |total, item| total + item.capacity_subunits());
        (resources + items).min(u64::from(u32::MAX)) as u32
    }

    /// Adds `other` to these goods, joining stacks of a kind.
    pub fn merge(&mut self, other: Goods) {
        for item in other.items {
            merge_stack(&mut self.items, item);
        }
        for kind in ResourceKind::ALL {
            self.resources[kind.index()] += other.resources[kind.index()];
        }
    }

    /// Takes up to `count` items of `kind`, as a stack.
    pub fn take_items(&mut self, kind: ItemKind, count: u32) -> Option<ItemInstance> {
        let index = self.items.iter().position(|item| item.kind == kind)?;
        let stack = &mut self.items[index];
        let taken = stack.count.min(count);
        if taken == 0 {
            return None;
        }
        let part = ItemInstance {
            count: taken,
            ..stack.clone()
        };
        stack.count -= taken;
        if stack.count == 0 {
            self.items.remove(index);
        }
        Some(part)
    }

    pub fn add_resource(&mut self, kind: ResourceKind, amount: u32) {
        self.resources[kind.index()] += amount;
    }

    /// Takes up to `amount` of `kind`. Returns how much.
    pub fn take_resource(&mut self, kind: ResourceKind, amount: u32) -> u32 {
        let held = &mut self.resources[kind.index()];
        let taken = (*held).min(amount);
        *held -= taken;
        taken
    }
}

/// Goods the player just dropped; the bundles module puts them on the ground.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct GoodsDropped(pub Goods);
