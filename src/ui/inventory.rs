use bevy::prelude::*;
use delta_slayers_ui::CarbonIcon;

use crate::gameplay::inventory::{InventoryModel, ItemKind, ResourceKind, format_capacity};

/// Artwork shown for an item kind in inventory and shop tiles.
pub(super) const fn item_art_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::EvilPup => "items/evil-pup.png",
        ItemKind::Maurice => "items/maurice.webp",
        ItemKind::Salad => "items/salad.jpg",
        ItemKind::Scooby => "items/scooby.webp",
        ItemKind::Theo => "items/theo.jpg",
    }
}

/// Icon shown behind a resource's name on its tile.
pub(super) const fn resource_icon(kind: ResourceKind) -> CarbonIcon {
    match kind {
        ResourceKind::Gold => CarbonIcon::Coin,
        ResourceKind::Wood => CarbonIcon::Wood,
        ResourceKind::Stone => CarbonIcon::Stone,
    }
}

#[derive(Resource, Clone, Debug, Default)]
pub(super) struct InventoryViewModel {
    pub(super) capacity_label: String,
    pub(super) status_label: String,
    /// Quantity label per resource, in `ResourceKind::ALL` order.
    pub(super) resource_amounts: [String; ResourceKind::ALL.len()],
}

impl InventoryViewModel {
    fn update(&mut self, model: &InventoryModel) {
        let used = model.used_capacity_subunits();
        let max = model.max_capacity_subunits;
        self.capacity_label = format!(
            "Capacity: {} / {}",
            format_capacity(used),
            format_capacity(max)
        );
        self.status_label = if model.is_over_capacity() {
            format!("OVER CAPACITY by {}", format_capacity(used - max))
        } else {
            "Within capacity".to_owned()
        };
        self.resource_amounts =
            ResourceKind::ALL.map(|kind| model.resource_amount(kind).to_string());
    }

    fn resource_amount(&self, kind: ResourceKind) -> &str {
        ResourceKind::ALL
            .iter()
            .position(|candidate| *candidate == kind)
            .map_or("", |index| &self.resource_amounts[index])
    }
}

#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryCapacityText;

#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryStatusText;

/// Quantity caption on a resource tile.
#[derive(Component, Clone, Copy, Default)]
pub(super) struct InventoryResourceAmountText(pub(super) ResourceKind);

type StatusFilter = (With<InventoryStatusText>, Without<InventoryCapacityText>);
type ResourceFilter = (Without<InventoryCapacityText>, Without<InventoryStatusText>);

/// Projects the gameplay inventory into presentation-only labels.
pub(super) fn sync_inventory_view_model(
    model: Res<InventoryModel>,
    mut view_model: ResMut<InventoryViewModel>,
    mut capacity_labels: Query<&mut Text, With<InventoryCapacityText>>,
    mut status_labels: Query<&mut Text, StatusFilter>,
    mut resource_labels: Query<(&InventoryResourceAmountText, &mut Text), ResourceFilter>,
    added: Query<
        (),
        Or<(
            Added<InventoryCapacityText>,
            Added<InventoryStatusText>,
            Added<InventoryResourceAmountText>,
        )>,
    >,
) {
    if !model.is_changed() && added.is_empty() {
        return;
    }
    view_model.update(&model);
    for mut text in &mut capacity_labels {
        set_text(&mut text, &view_model.capacity_label);
    }
    for mut text in &mut status_labels {
        set_text(&mut text, &view_model.status_label);
    }
    for (resource, mut text) in &mut resource_labels {
        set_text(&mut text, view_model.resource_amount(resource.0));
    }
}

fn set_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_amounts_follow_the_model() {
        let mut model = InventoryModel::default();
        model.add_resource_manually(ResourceKind::Stone, 7);
        let mut view_model = InventoryViewModel::default();

        view_model.update(&model);

        assert_eq!(view_model.resource_amount(ResourceKind::Stone), "7");
        assert_eq!(view_model.resource_amount(ResourceKind::Gold), "0");
    }
}
