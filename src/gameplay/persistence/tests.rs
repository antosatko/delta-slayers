use super::*;

#[test]
fn a_broken_save_falls_back_to_the_previous_one() {
    let folder =
        std::env::temp_dir().join(format!("delta-slayers-save-backup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let storage = Storage::in_folder(&folder);
    let facts = WorldFacts::default();
    let inventory = InventoryModel::default();
    save_game(
        &storage,
        CharacterKind::DrKorba,
        Vec3::X,
        0.5,
        -0.7,
        &HashSet::new(),
        &inventory,
        &facts,
    )
    .unwrap();
    // A second save that is cut short, as by a crash mid-write elsewhere.
    storage
        .write(
            DataFile::QuickSave,
            "version 3
pos",
        )
        .unwrap();

    let loaded = load_game(&storage).expect("the backup should load");

    assert_eq!(loaded.position, Vec3::X);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn versioned_save_round_trip_preserves_player_and_inventory_state() {
    let mut inventory = InventoryModel::default();
    inventory.add_resource_manually(ResourceKind::Gold, 123);
    inventory.add_item_manually(ItemKind::Flask);
    inventory.max_capacity_subunits = 12_345;
    let worn = inventory.items()[1].id;
    inventory.move_item(
        worn,
        crate::gameplay::inventory::ItemPlace::Gear(GearSlot::LeftArm),
    );
    let save = SaveData {
        position: Vec3::ZERO,
        yaw: 1.25,
        pitch: -0.78,
        visited_zones: [ZoneKind::Shop, ZoneKind::Guild].into(),
        inventory,
        facts: [WorldFact::VisitedShop, WorldFact::GatheredWood]
            .into_iter()
            .collect(),
        character: CharacterKind::FourDice,
    };

    let loaded = parse_save(&serialize_save(&save)).unwrap();

    assert_eq!(loaded, save);
}

#[test]
fn old_saved_items_load_as_stacks_of_their_new_kind() {
    let old = "version 3\npos 0 0 0\nyaw 0\npitch -0.5\nvisited \ncapacity 10000\n\
               items 1:evil-pup,2:maurice,3:salad,4:scooby,5:theo\n";
    let loaded = parse_save(old).unwrap();
    let items = loaded.inventory.items();

    // Scooby and the evil pup both became golden forks: one stack of two.
    assert_eq!(items.len(), 4);
    assert_eq!(loaded.inventory.carried_count(ItemKind::GoldenFork), 2);
    assert_eq!(
        items
            .iter()
            .filter(|item| item.kind == ItemKind::GoldenFork)
            .count(),
        1
    );
}

#[test]
fn legacy_pitch_is_migrated_once_and_inventory_defaults() {
    let legacy = "pos 3 0 -2\nyaw 1.0\npitch -0.9\nvisited Shop,Guild\n";
    let loaded = parse_save(legacy).unwrap();
    let migrated_pitch = player::migrate_saved_camera_pitch(-0.9);

    assert_eq!(loaded.pitch, migrated_pitch);
    assert_eq!(loaded.inventory, InventoryModel::default());
    assert_eq!(loaded.facts, WorldFacts::default());

    let loaded_again = parse_save(&serialize_save(&loaded)).unwrap();
    assert_eq!(loaded_again.pitch, migrated_pitch);
}

#[test]
fn version_two_save_migrates_without_changing_camera_pitch() {
    let version_two = "version 2\npos 3 0 -2\nyaw 1.0\npitch -0.9\nvisited Shop\n";
    let loaded = parse_save(version_two).unwrap();

    assert_eq!(loaded.pitch, -0.9);
    assert_eq!(loaded.inventory, InventoryModel::default());
}

#[test]
fn malformed_or_non_finite_positions_are_rejected() {
    assert!(parse_save("pos NaN 0 0").is_none());
    assert!(parse_save("yaw 1.0").is_none());
}

#[test]
fn unsupported_future_versions_are_rejected() {
    assert!(parse_save("version 999\npos 0 0 0").is_none());
}
