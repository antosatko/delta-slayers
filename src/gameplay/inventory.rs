use bevy::prelude::*;

#[derive(Reflect, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[reflect(Default)]
#[type_path = "delta_slayers::gameplay::inventory"]
pub enum InventoryItem {
    #[default]
    Gold,
    Wood,
    Stone,
}

pub const CAPACITY_SUBUNITS_PER_UNIT: u32 = 100;
pub const DEFAULT_MAX_CAPACITY: u32 = 100 * CAPACITY_SUBUNITS_PER_UNIT;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    #[default]
    Gold,
    Wood,
    Stone,
}

impl ResourceKind {
    pub const ALL: [Self; 3] = [Self::Gold, Self::Wood, Self::Stone];

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Gold => "gold",
            Self::Wood => "wood",
            Self::Stone => "stone",
        }
    }

    pub const fn capacity_subunits_per_unit(self) -> u32 {
        match self {
            // 100 coins occupy one capacity unit.
            Self::Gold => 1,
            Self::Wood => CAPACITY_SUBUNITS_PER_UNIT,
            Self::Stone => 150,
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Gold => 0,
            Self::Wood => 1,
            Self::Stone => 2,
        }
    }
}

impl From<InventoryItem> for ResourceKind {
    fn from(item: InventoryItem) -> Self {
        match item {
            InventoryItem::Gold => Self::Gold,
            InventoryItem::Wood => Self::Wood,
            InventoryItem::Stone => Self::Stone,
        }
    }
}

/// How rare an item is, from most to least common.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    /// Stable id for strings keys (`item.rarity.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Epic => "epic",
        }
    }
}

/// A stat an item changes. Stats are shown on item cards; no game system
/// applies them yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemStat {
    Attack,
    Defense,
    Vitality,
    Luck,
}

impl ItemStat {
    /// Stable id for strings keys (`item.stat.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Attack => "attack",
            Self::Defense => "defense",
            Self::Vitality => "vitality",
            Self::Luck => "luck",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemKind {
    Bolas,
    Cleaver,
    Flask,
    GoldenFork,
}

impl ItemKind {
    pub const ALL: [Self; 4] = [Self::GoldenFork, Self::Bolas, Self::Flask, Self::Cleaver];

    /// Placeholder values until items have real design.
    pub const fn rarity(self) -> Rarity {
        match self {
            Self::Flask => Rarity::Common,
            Self::Bolas => Rarity::Uncommon,
            Self::Cleaver => Rarity::Rare,
            Self::GoldenFork => Rarity::Epic,
        }
    }

    /// Stat changes while carried or worn, as (stat, amount). Placeholder
    /// values; no game system applies them yet.
    pub const fn stats(self) -> &'static [(ItemStat, i32)] {
        match self {
            Self::Flask => &[(ItemStat::Vitality, 3)],
            Self::Bolas => &[(ItemStat::Attack, 2), (ItemStat::Luck, 1)],
            Self::Cleaver => &[(ItemStat::Attack, 4), (ItemStat::Defense, 1)],
            Self::GoldenFork => &[
                (ItemStat::Attack, 5),
                (ItemStat::Luck, 3),
                (ItemStat::Defense, -1),
            ],
        }
    }

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Bolas => "bolaso",
            Self::Cleaver => "sekacek",
            Self::Flask => "lahvicka",
            Self::GoldenFork => "vidlicka",
        }
    }

    pub fn from_save_key(value: &str) -> Option<Self> {
        match value {
            "bolaso" => Some(Self::Bolas),
            "sekacek" => Some(Self::Cleaver),
            "lahvicka" => Some(Self::Flask),
            "vidlicka" => Some(Self::GoldenFork),
            // Items of older saves, replaced by the current set.
            "salad" => Some(Self::Flask),
            "maurice" => Some(Self::Bolas),
            "theo" => Some(Self::Cleaver),
            "scooby" | "evil-pup" => Some(Self::GoldenFork),
            _ => None,
        }
    }

    pub const fn capacity_subunits(self) -> u32 {
        match self {
            Self::Bolas => 250,
            Self::Cleaver => 300,
            Self::Flask => 100,
            Self::GoldenFork => 450,
        }
    }
}

/// A stack of `count` items of one kind (at least one; stacks have no
/// limit). The id names the stack, so the UI and saves can refer to it.
/// Stacks move whole between the bag, gear slots, and the drop grid, or in
/// part (`move_some`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemInstance {
    pub id: u64,
    pub kind: ItemKind,
    pub count: u32,
}

impl ItemInstance {
    /// Capacity the whole stack uses.
    pub fn capacity_subunits(&self) -> u64 {
        u64::from(self.kind.capacity_subunits()) * u64::from(self.count)
    }
}

/// An equipment slot on the character. Items have no equipment rules yet,
/// so any item fits any slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GearSlot {
    Head,
    Neck,
    Shoulders,
    Torso,
    RightArm,
    LeftArm,
    Legs,
    Boots,
}

impl GearSlot {
    pub const ALL: [Self; 8] = [
        Self::Head,
        Self::Neck,
        Self::Shoulders,
        Self::Torso,
        Self::RightArm,
        Self::LeftArm,
        Self::Legs,
        Self::Boots,
    ];

    const fn index(self) -> usize {
        self as usize
    }

    pub const fn save_key(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Neck => "neck",
            Self::Shoulders => "shoulders",
            Self::Torso => "torso",
            Self::RightArm => "right-arm",
            Self::LeftArm => "left-arm",
            Self::Legs => "legs",
            Self::Boots => "boots",
        }
    }

    pub fn from_save_key(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.save_key() == value)
    }
}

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
mod tests {
    use super::*;

    #[test]
    fn resources_and_items_both_contribute_to_capacity() {
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 100);
        inventory.add_resource_manually(ResourceKind::Wood, 2);
        inventory.add_resource_manually(ResourceKind::Stone, 2);

        // Starter items use 11.00; resources add 1.00 + 2.00 + 3.00.
        assert_eq!(inventory.used_capacity_subunits(), 1700);
        assert_eq!(format_capacity(inventory.used_capacity_subunits()), "17.00");
    }

    #[test]
    fn exact_capacity_is_valid_but_any_overflow_blocks_restricted_actions() {
        let mut inventory = InventoryModel::default();
        inventory.max_capacity_subunits = inventory.used_capacity_subunits();

        assert!(!inventory.is_over_capacity());
        assert!(inventory.can_move());
        assert!(inventory.can_use_portal());

        inventory.add_resource_manually(ResourceKind::Gold, 1);

        assert!(inventory.is_over_capacity());
        assert!(!inventory.can_move());
        assert!(!inventory.can_use_portal());
    }

    #[test]
    fn manual_additions_can_overfill_the_inventory() {
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Stone, 100);

        assert!(inventory.is_over_capacity());
        assert_eq!(inventory.resource_amount(ResourceKind::Stone), 100);
        inventory.add_item_manually(ItemKind::Flask);
        assert_eq!(inventory.carried_count(ItemKind::Flask), 2);
    }

    #[test]
    fn items_of_a_kind_share_one_unlimited_stack() {
        let mut inventory = InventoryModel::default();
        let first = inventory.items()[2].id;
        for _ in 0..500 {
            assert_eq!(inventory.add_item_manually(ItemKind::Flask), first);
        }

        assert_eq!(inventory.items().len(), 4);
        assert_eq!(inventory.carried_count(ItemKind::Flask), 501);
        assert_eq!(
            inventory.used_capacity_subunits(),
            InventoryModel::default().used_capacity_subunits()
                + 500 * ItemKind::Flask.capacity_subunits()
        );
    }

    #[test]
    fn a_stack_moves_whole_and_rejoins_its_kind_in_the_bag() {
        let mut inventory = InventoryModel::default();
        let flasks = inventory.add_item_manually(ItemKind::Flask);
        inventory.move_item(flasks, ItemPlace::Gear(GearSlot::Neck));
        assert_eq!(
            inventory.equipped(GearSlot::Neck).map(|item| item.count),
            Some(2)
        );
        assert_eq!(inventory.carried_count(ItemKind::Flask), 0);

        let more = inventory.add_item_manually(ItemKind::Flask);
        inventory.move_item(flasks, ItemPlace::Carried);

        let stacks: Vec<_> = inventory
            .items()
            .iter()
            .filter(|item| item.kind == ItemKind::Flask)
            .collect();
        assert_eq!(stacks.len(), 1);
        assert_eq!(stacks[0].id, more);
        assert_eq!(stacks[0].count, 3);
    }

    #[test]
    fn part_of_a_stack_moves_and_joins_its_kind() {
        let mut inventory = InventoryModel::default();
        let flasks = inventory.items()[2].id;
        for _ in 0..11 {
            inventory.add_item_manually(ItemKind::Flask);
        }

        assert!(inventory.move_some(flasks, 10, ItemPlace::ToDrop));
        assert!(inventory.move_some(flasks, 1, ItemPlace::ToDrop));

        assert_eq!(inventory.carried_count(ItemKind::Flask), 1);
        assert_eq!(inventory.to_drop().len(), 1);
        assert_eq!(inventory.to_drop()[0].count, 11);

        // Asking for more than a stack holds moves the whole stack.
        let marked = inventory.to_drop()[0].id;
        assert!(inventory.move_some(marked, 100, ItemPlace::Carried));
        assert!(inventory.to_drop().is_empty());
        assert_eq!(inventory.carried_count(ItemKind::Flask), 12);
    }

    #[test]
    fn marked_resources_count_until_dropped_and_come_back_when_kept() {
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Wood, 10);
        let used = inventory.used_capacity_subunits();

        assert_eq!(inventory.mark_resource(ResourceKind::Wood, 100), 10);
        assert_eq!(inventory.resource_amount(ResourceKind::Wood), 0);
        assert_eq!(inventory.used_capacity_subunits(), used);
        assert_eq!(
            inventory.marked_capacity_subunits(),
            10 * ResourceKind::Wood.capacity_subunits_per_unit()
        );

        inventory.unmark_resource(ResourceKind::Wood, 4);
        inventory.keep_marked();
        assert_eq!(inventory.resource_amount(ResourceKind::Wood), 10);

        inventory.mark_resource(ResourceKind::Wood, 3);
        let dropped = inventory.drop_marked();
        assert_eq!(dropped.resource(ResourceKind::Wood), 3);
        assert_eq!(inventory.resource_amount(ResourceKind::Wood), 7);
        assert!(!inventory.has_marked());
    }

    #[test]
    fn goods_fit_only_within_capacity() {
        let mut inventory = InventoryModel::default();
        let mut goods = Goods::default();
        goods.add_resource(ResourceKind::Stone, 1);
        inventory.max_capacity_subunits =
            inventory.used_capacity_subunits() + goods.capacity_subunits();
        assert!(inventory.fits(&goods));
        goods.add_resource(ResourceKind::Stone, 1);
        assert!(!inventory.fits(&goods));
    }

    #[test]
    fn stacks_kept_from_the_drop_grid_fill_existing_stacks() {
        let mut inventory = InventoryModel::default();
        let fork = inventory.items()[0].id;
        inventory.move_item(fork, ItemPlace::ToDrop);
        inventory.add_item_manually(ItemKind::GoldenFork);

        inventory.keep_marked();

        assert_eq!(inventory.carried_count(ItemKind::GoldenFork), 2);
        assert_eq!(
            inventory
                .items()
                .iter()
                .filter(|item| item.kind == ItemKind::GoldenFork)
                .count(),
            1
        );
    }

    #[test]
    fn automatic_pickups_are_rejected_when_the_result_would_overfill() {
        let mut inventory = InventoryModel::default();
        inventory.max_capacity_subunits = inventory.used_capacity_subunits() + 100;

        assert!(!inventory.try_add_resource_automatically(ResourceKind::Wood, 2));
        assert_eq!(inventory.resource_amount(ResourceKind::Wood), 0);
    }

    #[test]
    fn automatic_pickups_that_fit_are_accepted() {
        let mut inventory = InventoryModel::default();
        inventory.max_capacity_subunits += 1000;

        assert!(inventory.try_add_resource_automatically(ResourceKind::Wood, 2));
        assert_eq!(inventory.resource_amount(ResourceKind::Wood), 2);
    }

    #[test]
    fn leaving_loot_reduces_capacity() {
        let mut inventory = InventoryModel::default();
        let initial_capacity = inventory.used_capacity_subunits();

        let removed = inventory.leave_one_at(0).unwrap();
        assert_eq!(removed.kind, ItemKind::GoldenFork);
        assert_eq!(
            inventory.used_capacity_subunits(),
            initial_capacity - ItemKind::GoldenFork.capacity_subunits()
        );

        assert_eq!(inventory.leave_resource(ResourceKind::Gold, 5), 0);
    }

    #[test]
    fn leaving_an_item_by_kind_removes_only_one_matching_instance() {
        let mut inventory = InventoryModel::default();
        let added = inventory.add_item_manually(ItemKind::Flask);

        let removed = inventory.leave_item_of_kind(ItemKind::Flask).unwrap();

        assert_eq!(removed.id, added);
        assert_eq!(inventory.items().len(), 4);
        assert!(
            inventory
                .items()
                .iter()
                .any(|item| item.kind == ItemKind::Flask)
        );
        assert!(inventory.leave_item_of_kind(ItemKind::GoldenFork).is_some());
        assert!(inventory.leave_item_of_kind(ItemKind::GoldenFork).is_none());
    }

    #[test]
    fn saved_inventory_preserves_resources_items_and_capacity() {
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Gold, 123);
        inventory.add_item_manually(ItemKind::Flask);
        inventory.max_capacity_subunits = 12_345;

        let restored = InventoryModel::from_saved(
            inventory.max_capacity_subunits,
            inventory.resource_amount(ResourceKind::Gold),
            inventory.resource_amount(ResourceKind::Wood),
            inventory.resource_amount(ResourceKind::Stone),
            inventory.items().to_vec(),
            Vec::new(),
        );

        assert_eq!(restored, inventory);
    }

    #[test]
    fn equipping_moves_an_item_out_of_the_bag_and_keeps_its_weight() {
        let mut inventory = InventoryModel::default();
        let used = inventory.used_capacity_subunits();
        let flask = inventory.items()[2].clone();

        assert!(inventory.move_item(flask.id, ItemPlace::Gear(GearSlot::Head)));

        assert_eq!(inventory.equipped(GearSlot::Head), Some(&flask));
        assert!(inventory.items().iter().all(|item| item.id != flask.id));
        assert_eq!(inventory.used_capacity_subunits(), used);
        assert_eq!(
            inventory.place_of(flask.id),
            Some(ItemPlace::Gear(GearSlot::Head))
        );
    }

    #[test]
    fn equipping_onto_a_taken_slot_swaps_with_the_source() {
        let mut inventory = InventoryModel::default();
        let first = inventory.items()[0].id;
        let second = inventory.items()[1].id;
        inventory.move_item(first, ItemPlace::Gear(GearSlot::Torso));
        inventory.move_item(second, ItemPlace::Gear(GearSlot::Boots));

        inventory.move_item(second, ItemPlace::Gear(GearSlot::Torso));

        assert_eq!(
            inventory.equipped(GearSlot::Torso).map(|i| i.id),
            Some(second)
        );
        assert_eq!(
            inventory.equipped(GearSlot::Boots).map(|i| i.id),
            Some(first)
        );

        let third = inventory.items()[0].id;
        inventory.move_item(third, ItemPlace::Gear(GearSlot::Torso));
        assert_eq!(inventory.place_of(second), Some(ItemPlace::Carried));
    }

    #[test]
    fn marked_items_weigh_until_dropped() {
        let mut inventory = InventoryModel::default();
        let used = inventory.used_capacity_subunits();
        let fork = inventory.items()[0].clone();

        assert!(inventory.move_item(fork.id, ItemPlace::ToDrop));
        assert_eq!(inventory.to_drop(), &[fork.clone()]);
        assert_eq!(inventory.used_capacity_subunits(), used);

        assert!(inventory.move_item(fork.id, ItemPlace::Carried));
        inventory.move_item(fork.id, ItemPlace::ToDrop);

        assert_eq!(inventory.drop_marked().items, vec![fork.clone()]);
        assert_eq!(
            inventory.used_capacity_subunits(),
            used - fork.kind.capacity_subunits()
        );
        assert_eq!(inventory.place_of(fork.id), None);
        assert!(!inventory.move_item(fork.id, ItemPlace::Carried));
    }

    #[test]
    fn marked_items_go_back_to_the_bag_when_kept() {
        let mut inventory = InventoryModel::default();
        let before = inventory.items().len();
        let worn = inventory.items()[1].id;
        inventory.move_item(worn, ItemPlace::Gear(GearSlot::Head));
        inventory.move_item(worn, ItemPlace::ToDrop);

        inventory.keep_marked();

        assert!(inventory.to_drop().is_empty());
        assert_eq!(inventory.place_of(worn), Some(ItemPlace::Carried));
        assert_eq!(inventory.items().len(), before);
    }

    #[test]
    fn the_drop_button_drops_only_marked_items() {
        let mut app = App::new();
        app.init_resource::<InventoryModel>()
            .init_resource::<InventoryRequest>()
            .add_message::<GoodsDropped>()
            .add_systems(Update, apply_inventory_request);
        let first = app.world().resource::<InventoryModel>().items()[0].id;
        app.world_mut().resource_mut::<InventoryRequest>().0 = vec![
            InventoryAction::Move(first, ItemPlace::ToDrop),
            InventoryAction::DropMarked,
        ];

        app.update();

        // The dropped goods are announced for the bundles module.
        let dropped: Vec<_> = app
            .world_mut()
            .resource_mut::<bevy::ecs::message::Messages<GoodsDropped>>()
            .drain()
            .collect();
        assert_eq!(dropped.len(), 1);
        assert_eq!(dropped[0].0.items.len(), 1);
        let inventory = app.world().resource::<InventoryModel>();
        assert_eq!(inventory.place_of(first), None);
        assert_eq!(inventory.items().len(), 3);
    }

    #[test]
    fn moving_to_the_same_place_changes_nothing() {
        let mut inventory = InventoryModel::default();
        let before = inventory.clone();
        let id = inventory.items()[0].id;
        assert!(!inventory.move_item(id, ItemPlace::Carried));
        assert_eq!(inventory, before);
    }

    #[test]
    fn gear_slot_save_keys_round_trip() {
        for slot in GearSlot::ALL {
            assert_eq!(GearSlot::from_save_key(slot.save_key()), Some(slot));
        }
    }
}
