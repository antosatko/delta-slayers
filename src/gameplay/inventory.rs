//! Resource stacks, item stacks, capacity accounting, inventory actions, and
//! automatic-acquisition rules.

use bevy::prelude::*;

mod goods;
mod items;

pub use goods::*;
pub use items::*;

pub const CAPACITY_SUBUNITS_PER_UNIT: u32 = 100;
pub const DEFAULT_MAX_CAPACITY: u32 = 100 * CAPACITY_SUBUNITS_PER_UNIT;

/// Where an item instance is: carried in the bag, worn in a gear slot, or
/// marked to be dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemPlace {
    Carried,
    Gear(GearSlot),
    ToDrop,
}

/// An inventory change the UI asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InventoryAction {
    /// Move an item: dragged onto the bag, a gear slot, or Drop.
    Move(u64, ItemPlace),
    /// Drop every item marked to drop (the Drop button).
    DropMarked,
    /// Put every item marked to drop back in the bag (Cancel).
    KeepMarked,
    /// Move up to this many items of a stack (the rest stay where they
    /// are), as clicking with a bulk modifier in the drop zone does.
    MoveSome(u64, u32, ItemPlace),
    /// Mark up to this much of a resource to drop.
    MarkResource(ResourceKind, u32),
    /// Take up to this much of a marked resource back.
    UnmarkResource(ResourceKind, u32),
}

/// Inventory changes requested by the UI this frame, applied by
/// `apply_inventory_request`.
#[derive(Resource, Debug, Default)]
pub struct InventoryRequest(pub Vec<InventoryAction>);

/// Authoritative inventory data. Resources are quantity stacks; items are
/// individual instances with stable IDs so later systems can refer to them.
///
/// An item is in exactly one place: carried, equipped in a gear slot, or
/// marked to drop. All three count toward capacity: marked items are still
/// with the player until they are dropped (`drop_marked`), and go back into
/// the bag if the inventory closes first.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct InventoryModel {
    pub max_capacity_subunits: u32,
    resources: [u32; 3],
    items: Vec<ItemInstance>,
    equipped: [Option<ItemInstance>; GearSlot::ALL.len()],
    to_drop: Vec<ItemInstance>,
    /// Resources marked to drop, per `ResourceKind`; still carried until
    /// dropped.
    resources_to_drop: [u32; 3],
    next_item_id: u64,
}

impl Default for InventoryModel {
    fn default() -> Self {
        Self {
            max_capacity_subunits: DEFAULT_MAX_CAPACITY,
            resources: [0; 3],
            // One of each item as a small, immediately testable starter loadout.
            items: ItemKind::ALL
                .into_iter()
                .zip(1..)
                .map(|(kind, id)| ItemInstance { id, kind, count: 1 })
                .collect(),
            equipped: Default::default(),
            to_drop: Vec::new(),
            resources_to_drop: [0; 3],
            next_item_id: ItemKind::ALL.len() as u64 + 1,
        }
    }
}

impl InventoryModel {
    pub fn resource_amount(&self, kind: ResourceKind) -> u32 {
        self.resources[kind.index()]
    }

    /// Carried item stacks, in the order they were started or put back.
    pub fn items(&self) -> &[ItemInstance] {
        &self.items
    }

    pub fn equipped(&self, slot: GearSlot) -> Option<&ItemInstance> {
        self.equipped[slot.index()].as_ref()
    }

    /// Items marked to drop, oldest first.
    pub fn to_drop(&self) -> &[ItemInstance] {
        &self.to_drop
    }

    /// Where item `id` is, if the player has it.
    pub fn place_of(&self, id: u64) -> Option<ItemPlace> {
        if self.items.iter().any(|item| item.id == id) {
            return Some(ItemPlace::Carried);
        }
        if let Some(slot) = GearSlot::ALL
            .into_iter()
            .find(|slot| self.equipped(*slot).is_some_and(|item| item.id == id))
        {
            return Some(ItemPlace::Gear(slot));
        }
        self.to_drop
            .iter()
            .any(|item| item.id == id)
            .then_some(ItemPlace::ToDrop)
    }

    /// Moves the stack `id` to `to`. A gear slot that is already taken swaps:
    /// its stack goes where the moved one came from. A stack put in the bag
    /// joins the bag's stacks of its kind. Returns whether anything moved.
    pub fn move_item(&mut self, id: u64, to: ItemPlace) -> bool {
        let Some(from) = self.place_of(id) else {
            return false;
        };
        if from == to {
            return false;
        }
        let Some(item) = self.take(id, from) else {
            return false;
        };
        let displaced = match to {
            ItemPlace::Gear(slot) => self.equipped[slot.index()].replace(item),
            ItemPlace::Carried => {
                self.stash(item);
                None
            }
            ItemPlace::ToDrop => {
                merge_stack(&mut self.to_drop, item);
                None
            }
        };
        if let Some(displaced) = displaced {
            self.put(displaced, from);
        }
        true
    }

    /// Drops everything marked to drop: it leaves the inventory and is
    /// returned, so a caller can place it in the world.
    pub fn drop_marked(&mut self) -> Goods {
        Goods {
            items: std::mem::take(&mut self.to_drop),
            resources: std::mem::take(&mut self.resources_to_drop),
        }
    }

    /// Puts everything marked to drop back.
    pub fn keep_marked(&mut self) {
        for item in std::mem::take(&mut self.to_drop) {
            self.stash(item);
        }
        let marked = std::mem::take(&mut self.resources_to_drop);
        for kind in ResourceKind::ALL {
            self.add_resource_manually(kind, marked[kind.index()]);
        }
    }

    /// Whether anything is marked to drop.
    pub fn has_marked(&self) -> bool {
        !self.to_drop.is_empty() || self.resources_to_drop.iter().any(|amount| *amount > 0)
    }

    /// How much of `kind` is marked to drop.
    pub fn resource_marked(&self, kind: ResourceKind) -> u32 {
        self.resources_to_drop[kind.index()]
    }

    /// Marks up to `amount` of the carried `kind` to drop. Returns how much
    /// was marked.
    pub fn mark_resource(&mut self, kind: ResourceKind, amount: u32) -> u32 {
        let marked = self.leave_resource(kind, amount);
        self.resources_to_drop[kind.index()] += marked;
        marked
    }

    /// Takes up to `amount` of the marked `kind` back. Returns how much.
    pub fn unmark_resource(&mut self, kind: ResourceKind, amount: u32) -> u32 {
        let marked = &mut self.resources_to_drop[kind.index()];
        let kept = (*marked).min(amount);
        *marked -= kept;
        self.add_resource_manually(kind, kept);
        kept
    }

    /// Capacity of everything marked to drop.
    pub fn marked_capacity_subunits(&self) -> u32 {
        Goods {
            items: self.to_drop.clone(),
            resources: self.resources_to_drop,
        }
        .capacity_subunits()
    }

    /// Whether `goods` fit within capacity on top of what is carried.
    pub fn fits(&self, goods: &Goods) -> bool {
        u64::from(self.used_capacity_subunits()) + u64::from(goods.capacity_subunits())
            <= u64::from(self.max_capacity_subunits)
    }

    /// Adds `goods` to the bag and resources. A manual action, so it may go
    /// over capacity. Stacks get new ids, since ids of goods that were on the
    /// ground may have been reused since.
    pub fn add_goods(&mut self, goods: Goods) {
        for item in goods.items {
            let item = self.adopt(item);
            self.stash(item);
        }
        for kind in ResourceKind::ALL {
            self.add_resource_manually(kind, goods.resources[kind.index()]);
        }
    }

    /// Gives a stack taken from somewhere else (a bundle) an id unique in
    /// this inventory.
    fn adopt(&mut self, mut item: ItemInstance) -> ItemInstance {
        item.id = self.next_item_id;
        self.next_item_id = self.next_item_id.saturating_add(1);
        item
    }

    /// Puts a stack in the bag, joining the bag's stacks of its kind.
    fn stash(&mut self, item: ItemInstance) {
        merge_stack(&mut self.items, item);
    }

    /// Moves up to `count` items of stack `id` to `to`: the whole stack (as
    /// `move_item`) when `count` covers it, otherwise a new stack split off
    /// it. A part goes only to the bag or the drop grid, where it joins the
    /// stacks of its kind; gear slots take whole stacks. Returns whether
    /// anything moved.
    pub fn move_some(&mut self, id: u64, count: u32, to: ItemPlace) -> bool {
        let Some(from) = self.place_of(id) else {
            return false;
        };
        if from == to || count == 0 {
            return false;
        }
        let part_id = self.next_item_id;
        let Some(stack) = self.stack_mut(id, from) else {
            return false;
        };
        if count >= stack.count || matches!(to, ItemPlace::Gear(_)) {
            return self.move_item(id, to);
        }
        stack.count -= count;
        let part = ItemInstance {
            id: part_id,
            kind: stack.kind,
            count,
        };
        self.next_item_id = part_id.saturating_add(1);
        self.put(part, to);
        true
    }

    fn stack_mut(&mut self, id: u64, place: ItemPlace) -> Option<&mut ItemInstance> {
        match place {
            ItemPlace::Carried => self.items.iter_mut().find(|item| item.id == id),
            ItemPlace::Gear(slot) => self.equipped[slot.index()]
                .as_mut()
                .filter(|item| item.id == id),
            ItemPlace::ToDrop => self.to_drop.iter_mut().find(|item| item.id == id),
        }
    }

    fn take(&mut self, id: u64, from: ItemPlace) -> Option<ItemInstance> {
        match from {
            ItemPlace::Carried => {
                let index = self.items.iter().position(|item| item.id == id)?;
                Some(self.items.remove(index))
            }
            ItemPlace::Gear(slot) => self.equipped[slot.index()].take(),
            ItemPlace::ToDrop => {
                let index = self.to_drop.iter().position(|item| item.id == id)?;
                Some(self.to_drop.remove(index))
            }
        }
    }

    fn put(&mut self, item: ItemInstance, place: ItemPlace) {
        match place {
            ItemPlace::Carried => self.stash(item),
            ItemPlace::Gear(slot) => self.equipped[slot.index()] = Some(item),
            ItemPlace::ToDrop => merge_stack(&mut self.to_drop, item),
        }
    }

    pub fn used_capacity_subunits(&self) -> u32 {
        // Resources marked to drop are still carried.
        let resource_capacity = ResourceKind::ALL.into_iter().fold(0_u64, |total, kind| {
            total.saturating_add(
                u64::from(self.resource_amount(kind) + self.resource_marked(kind))
                    .saturating_mul(u64::from(kind.capacity_subunits_per_unit())),
            )
        });
        let item_capacity = self
            .items
            .iter()
            .chain(self.equipped.iter().flatten())
            .chain(&self.to_drop)
            .fold(0_u64, |total, item| {
                total.saturating_add(item.capacity_subunits())
            });

        resource_capacity
            .saturating_add(item_capacity)
            .min(u64::from(u32::MAX)) as u32
    }

    pub fn is_over_capacity(&self) -> bool {
        self.used_capacity_subunits() > self.max_capacity_subunits
    }

    pub fn can_move(&self) -> bool {
        !self.is_over_capacity()
    }

    pub fn can_use_portal(&self) -> bool {
        !self.is_over_capacity()
    }

    /// Manual inventory actions are intentionally unrestricted by capacity.
    pub fn add_resource_manually(&mut self, kind: ResourceKind, amount: u32) {
        let current = self.resource_amount(kind);
        self.resources[kind.index()] = current.saturating_add(amount);
    }

    /// Automatic pickups are accepted only when the resulting inventory fits.
    pub fn try_add_resource_automatically(&mut self, kind: ResourceKind, amount: u32) -> bool {
        let previous = self.resource_amount(kind);
        self.resources[kind.index()] = previous.saturating_add(amount);
        if self.is_over_capacity() {
            self.resources[kind.index()] = previous;
            false
        } else {
            true
        }
    }

    /// Adds one item to the bag: onto an unfilled stack of its kind, or as a
    /// new stack. Returns the id of the stack it went onto. Manual item
    /// acquisition may create overflow; the player can resolve it through
    /// ordinary inventory actions.
    pub fn add_item_manually(&mut self, kind: ItemKind) -> u64 {
        if let Some(stack) = self.items.iter_mut().find(|stack| stack.kind == kind) {
            stack.count = stack.count.saturating_add(1);
            return stack.id;
        }
        let id = self.next_item_id;
        self.next_item_id = self.next_item_id.saturating_add(1);
        self.items.push(ItemInstance { id, kind, count: 1 });
        id
    }

    pub fn leave_resource(&mut self, kind: ResourceKind, amount: u32) -> u32 {
        let current = self.resource_amount(kind);
        let removed = current.min(amount);
        self.resources[kind.index()] = current - removed;
        removed
    }

    /// Removes one item from the carried stack at `index`, if any; the stack
    /// goes when its last item does. Returns the item as a stack of one.
    pub fn leave_one_at(&mut self, index: usize) -> Option<ItemInstance> {
        let stack = self.items.get_mut(index)?;
        let left = ItemInstance {
            count: 1,
            ..stack.clone()
        };
        stack.count -= 1;
        if stack.count == 0 {
            self.items.remove(index);
        }
        Some(left)
    }

    /// Removes one item from the carried stack `id`, if any.
    pub fn leave_item(&mut self, id: u64) -> Option<ItemInstance> {
        let index = self.items.iter().position(|item| item.id == id)?;
        self.leave_one_at(index)
    }

    /// Removes one item of `kind` from the bag, taking from its most recently
    /// started stack, if any.
    pub fn leave_item_of_kind(&mut self, kind: ItemKind) -> Option<ItemInstance> {
        let index = self.items.iter().rposition(|item| item.kind == kind)?;
        self.leave_one_at(index)
    }

    /// How many items of `kind` are in the bag, over all its stacks.
    pub fn carried_count(&self, kind: ItemKind) -> u32 {
        self.items
            .iter()
            .filter(|item| item.kind == kind)
            .map(|item| item.count)
            .sum()
    }

    pub(crate) fn from_saved(
        max_capacity_subunits: u32,
        gold: u32,
        wood: u32,
        stone: u32,
        items: Vec<ItemInstance>,
        equipped: Vec<(GearSlot, ItemInstance)>,
    ) -> Self {
        let mut slots: [Option<ItemInstance>; GearSlot::ALL.len()] = Default::default();
        for (slot, item) in equipped {
            slots[slot.index()] = Some(item);
        }
        let next_item_id = items
            .iter()
            .chain(slots.iter().flatten())
            .map(|item| item.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(1);

        let mut model = Self {
            max_capacity_subunits,
            resources: [gold, wood, stone],
            items: Vec::new(),
            equipped: slots,
            to_drop: Vec::new(),
            resources_to_drop: [0; 3],
            next_item_id,
        };
        // Saves from before items stacked hold one entry per item, and items
        // that were renamed may now share a kind: they join stacks as if put
        // in the bag one by one.
        for item in items {
            model.stash(item);
        }
        model
    }
}

/// Adds a stack to a list of stacks (the bag or the drop grid): it joins the
/// list's stack of its kind, or becomes that stack. Stacks have no limit, so
/// a list holds one stack per kind.
fn merge_stack(stacks: &mut Vec<ItemInstance>, item: ItemInstance) {
    match stacks.iter_mut().find(|stack| stack.kind == item.kind) {
        Some(stack) => stack.count = stack.count.saturating_add(item.count),
        None => stacks.push(item),
    }
}

/// Applies the inventory changes the UI requested this frame. Dropped items
/// are gone for now; they are returned by `drop_marked` so they can later be
/// placed on the ground to pick up again.
pub(crate) fn apply_inventory_request(
    mut request: ResMut<InventoryRequest>,
    mut inventory: ResMut<InventoryModel>,
    mut dropped: MessageWriter<GoodsDropped>,
) {
    if request.0.is_empty() {
        return;
    }
    for action in std::mem::take(&mut request.0) {
        match action {
            InventoryAction::Move(id, to) => {
                inventory.move_item(id, to);
            }
            InventoryAction::DropMarked => {
                let goods = inventory.drop_marked();
                if !goods.is_empty() {
                    dropped.write(GoodsDropped(goods));
                }
            }
            InventoryAction::MarkResource(kind, amount) => {
                inventory.mark_resource(kind, amount);
            }
            InventoryAction::UnmarkResource(kind, amount) => {
                inventory.unmark_resource(kind, amount);
            }
            InventoryAction::KeepMarked => inventory.keep_marked(),
            InventoryAction::MoveSome(id, count, to) => {
                inventory.move_some(id, count, to);
            }
        }
    }
}

/// Items marked to drop but not dropped go back into the bag when the
/// inventory window closes.
pub(crate) fn keep_items_not_dropped(
    ui: Res<crate::ui::stack::UiStack>,
    mut inventory: ResMut<InventoryModel>,
) {
    if !ui.inventory_open() && inventory.has_marked() {
        inventory.keep_marked();
    }
}

pub fn format_capacity(subunits: u32) -> String {
    format!(
        "{}.{:02}",
        subunits / CAPACITY_SUBUNITS_PER_UNIT,
        subunits % CAPACITY_SUBUNITS_PER_UNIT
    )
}

#[cfg(test)]
mod tests;
