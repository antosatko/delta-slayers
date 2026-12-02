//! Bundles: goods lying on the ground. Dropping items or resources from the
//! inventory puts them in a bundle at the player's feet (or adds them to a
//! bundle already there). Near a bundle, Interact opens the bundle window,
//! where its contents can be taken. With `PlayerSettings::auto_pickup_bundles`
//! on, walking up to a bundle that fits in the inventory picks it up; a
//! bundle the player dropped waits until they have walked away from it.
//!
//! Bundles last for the session; they are not saved.

use bevy::{mesh::VertexAttributeValues, prelude::*};
use delta_slayers_ui::{CARBON_ICON_ATLAS_PATH, CarbonIcon};

use super::{
    billboard::Billboard,
    inventory::{Goods, GoodsDropped, InventoryModel},
    notifications::GameNotice,
    player::{Player, PlayerSettings},
    shop::ShopGood,
};

/// How close the player must be to open or auto pick up a bundle.
const BUNDLE_REACH: f32 = 1.75;
const BUNDLE_MAX_HEIGHT_DIFFERENCE: f32 = 2.0;
/// A drop this close to a bundle joins it instead of starting another.
const BUNDLE_MERGE_DISTANCE: f32 = 1.0;
/// Auto pickup takes a bundle the player dropped only after they have been
/// this far from it.
pub(crate) const AUTO_PICKUP_REARM_DISTANCE: f32 = 4.0;
/// Side of the bundle's billboard, in metres.
const BUNDLE_SIZE: f32 = 0.7;
/// Pixel size of the HUD icon atlas the bundle's bag icon comes from.
const ICON_ATLAS_SIZE: Vec2 = Vec2::new(384.0, 448.0);

/// Goods on the ground. Its transform is the centre of its billboard, half
/// its size above the ground.
#[derive(Component, Debug)]
pub struct ItemBundle {
    pub goods: Goods,
    /// Dropped by the player, so auto pickup waits for `armed`.
    dropped_by_player: bool,
    /// The player has walked `AUTO_PICKUP_REARM_DISTANCE` away since
    /// dropping it.
    armed: bool,
}

impl ItemBundle {
    fn dropped(goods: Goods) -> Self {
        Self {
            goods,
            dropped_by_player: true,
            armed: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn for_test(goods: Goods) -> Self {
        Self::dropped(goods)
    }

    /// Whether auto pickup may take this bundle now.
    pub fn auto_pickable(&self) -> bool {
        !self.dropped_by_player || self.armed
    }

    fn ground(transform: &Transform) -> Vec3 {
        transform.translation - Vec3::Y * BUNDLE_SIZE / 2.0
    }
}

/// The nearest bundle within reach of the player.
#[derive(Resource, Default)]
pub struct NearbyBundle(pub Option<Entity>);

/// Something the bundle window asks to do with the nearby bundle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleAction {
    /// Take up to this many of a good.
    Take(ShopGood, u32),
    /// Take everything.
    TakeAll,
}

/// Bundle actions requested by the UI this frame; `apply_bundle_requests`
/// carries them out on the nearby bundle.
#[derive(Resource, Default)]
pub struct BundleRequest(pub Vec<BundleAction>);

fn horizontal_distance(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

fn within_reach(player_ground: Vec3, bundle_ground: Vec3) -> bool {
    horizontal_distance(player_ground, bundle_ground) <= BUNDLE_REACH
        && (player_ground.y - bundle_ground.y).abs() <= BUNDLE_MAX_HEIGHT_DIFFERENCE
}

/// Puts dropped goods on the ground: into a bundle at the player's feet, or
/// a new one there.
pub(super) fn spawn_dropped_goods(
    mut commands: Commands,
    mut dropped: MessageReader<GoodsDropped>,
    player: Query<&Transform, With<Player>>,
    mut bundles: Query<(&Transform, &mut ItemBundle), Without<Player>>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for GoodsDropped(goods) in dropped.read() {
        let Ok(player) = player.single() else {
            continue;
        };
        let ground = player.translation;
        if let Some((_, mut bundle)) = bundles.iter_mut().find(|(transform, _)| {
            let bundle_ground = ItemBundle::ground(transform);
            horizontal_distance(ground, bundle_ground) <= BUNDLE_MERGE_DISTANCE
                && (ground.y - bundle_ground.y).abs() <= BUNDLE_MAX_HEIGHT_DIFFERENCE
        }) {
            bundle.goods.merge(goods.clone());
            bundle.dropped_by_player = true;
            bundle.armed = false;
            continue;
        }
        let material = materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.68, 0.42),
            base_color_texture: Some(asset_server.load(CARBON_ICON_ATLAS_PATH)),
            alpha_mode: super::billboard::BILLBOARD_ALPHA_MODE,
            unlit: true,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(bag_quad())),
            MeshMaterial3d(material),
            Transform::from_translation(ground + Vec3::Y * BUNDLE_SIZE / 2.0),
            ItemBundle::dropped(goods.clone()),
            Billboard,
            DespawnOnExit(crate::app::state::AppState::InGame),
        ));
    }
}

/// A square showing the bag icon from the HUD icon atlas.
fn bag_quad() -> Mesh {
    let rect = CarbonIcon::Inventory.atlas_rect();
    let (min, max) = (rect.min / ICON_ATLAS_SIZE, rect.max / ICON_ATLAS_SIZE);
    let mut mesh = Mesh::from(Rectangle::from_length(BUNDLE_SIZE));
    if let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        for uv in uvs {
            let local = Vec2::from(*uv);
            *uv = (min + local * (max - min)).to_array();
        }
    }
    mesh
}

/// Finds the nearest bundle within reach of the player.
pub(super) fn detect_nearby_bundle(
    player: Query<&Transform, With<Player>>,
    bundles: Query<(Entity, &Transform), (With<ItemBundle>, Without<Player>)>,
    mut nearby: ResMut<NearbyBundle>,
) {
    let found = player.single().ok().and_then(|player| {
        bundles
            .iter()
            .map(|(entity, transform)| (entity, ItemBundle::ground(transform)))
            .filter(|(_, ground)| within_reach(player.translation, *ground))
            .min_by(|(_, a), (_, b)| {
                horizontal_distance(player.translation, *a)
                    .total_cmp(&horizontal_distance(player.translation, *b))
            })
            .map(|(entity, _)| entity)
    });
    if nearby.0 != found {
        nearby.0 = found;
    }
}

/// Arms bundles the player dropped once they have walked away from them.
pub(super) fn arm_dropped_bundles(
    player: Query<&Transform, With<Player>>,
    mut bundles: Query<(&Transform, &mut ItemBundle), Without<Player>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    for (transform, mut bundle) in &mut bundles {
        if bundle.dropped_by_player
            && !bundle.armed
            && horizontal_distance(player.translation, ItemBundle::ground(transform))
                >= AUTO_PICKUP_REARM_DISTANCE
        {
            bundle.armed = true;
        }
    }
}

/// With auto pickup on, picks up every bundle within reach that may be
/// picked up (`ItemBundle::auto_pickable`) and fits within capacity.
pub(super) fn auto_pickup_bundles(
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    player: Query<&Transform, With<Player>>,
    bundles: Query<(Entity, &Transform, &ItemBundle), Without<Player>>,
    mut inventory: ResMut<InventoryModel>,
    mut notices: MessageWriter<GameNotice>,
) {
    if !settings.auto_pickup_bundles {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    for (entity, transform, bundle) in &bundles {
        if bundle.auto_pickable()
            && within_reach(player.translation, ItemBundle::ground(transform))
            && inventory.fits(&bundle.goods)
        {
            inventory.add_goods(bundle.goods.clone());
            commands.entity(entity).despawn();
            notices.write(GameNotice::BundlePickedUp);
        }
    }
}

/// Carries out the bundle window's requests on the nearby bundle; a bundle
/// that has been emptied goes, and the bundle window with it. Taking is a manual action, so it may go over
/// capacity, as buying may.
pub(super) fn apply_bundle_requests(
    mut commands: Commands,
    mut request: ResMut<BundleRequest>,
    mut nearby: ResMut<NearbyBundle>,
    mut bundles: Query<&mut ItemBundle>,
    mut inventory: ResMut<InventoryModel>,
) {
    if request.0.is_empty() {
        return;
    }
    let actions = std::mem::take(&mut request.0);
    let Some(entity) = nearby.0 else {
        return;
    };
    let Ok(mut bundle) = bundles.get_mut(entity) else {
        return;
    };
    for action in actions {
        let taken = take(&mut bundle.goods, action);
        inventory.add_goods(taken);
    }
    if bundle.goods.is_empty() {
        commands.entity(entity).despawn();
        // Nothing is near any more, which also closes the bundle window.
        nearby.0 = None;
    }
}

/// Takes what `action` asks for out of `goods`.
fn take(goods: &mut Goods, action: BundleAction) -> Goods {
    match action {
        BundleAction::TakeAll => std::mem::take(goods),
        BundleAction::Take(ShopGood::Item(kind), count) => Goods {
            items: goods.take_items(kind, count).into_iter().collect(),
            ..default()
        },
        BundleAction::Take(ShopGood::Resource(kind), amount) => {
            let mut taken = Goods::default();
            taken.add_resource(kind, goods.take_resource(kind, amount));
            taken
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gameplay::inventory::{ItemKind, ResourceKind};

    fn goods() -> Goods {
        let mut inventory = InventoryModel::default();
        inventory.add_resource_manually(ResourceKind::Wood, 5);
        inventory.mark_resource(ResourceKind::Wood, 3);
        let flask = inventory.items()[2].id;
        inventory.move_item(flask, crate::gameplay::inventory::ItemPlace::ToDrop);
        inventory.drop_marked()
    }

    #[test]
    fn taking_moves_goods_out_of_the_bundle() {
        let mut bundle = goods();
        let wood = take(
            &mut bundle,
            BundleAction::Take(ShopGood::Resource(ResourceKind::Wood), 2),
        );
        assert_eq!(wood.resource(ResourceKind::Wood), 2);
        assert_eq!(bundle.resource(ResourceKind::Wood), 1);

        let flask = take(
            &mut bundle,
            BundleAction::Take(ShopGood::Item(ItemKind::Flask), 10),
        );
        assert_eq!(flask.item_count(ItemKind::Flask), 1);
        assert_eq!(bundle.item_count(ItemKind::Flask), 0);

        let rest = take(&mut bundle, BundleAction::TakeAll);
        assert_eq!(rest.resource(ResourceKind::Wood), 1);
        assert!(bundle.is_empty());
    }

    #[test]
    fn dropped_bundles_wait_until_the_player_walks_away() {
        let mut bundle = ItemBundle::dropped(goods());
        assert!(!bundle.auto_pickable());
        bundle.armed = true;
        assert!(bundle.auto_pickable());
    }

    #[test]
    fn bundles_within_reach_are_found_and_far_ones_are_not() {
        assert!(within_reach(Vec3::ZERO, Vec3::new(1.0, 0.0, 1.0)));
        assert!(!within_reach(Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0)));
        assert!(!within_reach(Vec3::ZERO, Vec3::new(0.0, 3.0, 0.0)));
        assert!(AUTO_PICKUP_REARM_DISTANCE > BUNDLE_REACH);
    }
}
