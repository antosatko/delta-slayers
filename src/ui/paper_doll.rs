//! Where each character's gear slots sit on their inventory portrait, and
//! which portrait the inventory shows.

use bevy::prelude::*;
use delta_slayers_ui::CarbonIcon;

use crate::gameplay::{
    character::{CharacterKind, PlayerCharacter},
    inventory::GearSlot,
};

/// A character's portrait in the inventory: a `canvas` with the artwork in
/// its `portrait` rectangle (the artwork's aspect ratio), the side of the
/// gear slots, and each slot's centre in canvas coordinates.
///
/// Slots sit around the figure, not on it, each level with the body part it
/// equips and on that body part's side: Head above the head, Boots below the
/// feet, and the other slots in a column on each side. Characters face the
/// viewer, so the character's right side (Neck, Shoulders, Right arm) is the
/// screen's left column and its left side (Torso, Left arm, Legs) the right
/// column.
pub(super) struct DollLayout {
    pub(super) canvas: Vec2,
    pub(super) portrait: Rect,
    pub(super) slot_size: f32,
    pub(super) slots: [(GearSlot, Vec2); 8],
}

/// Width of the inventory sidebar that holds the doll: the canvas plus the
/// panel's padding.
pub(super) const DOLL_SIDEBAR_WIDTH: f32 = 350.0;
const SLOT_SIZE: f32 = 44.0;

/// Move the slot heights if a character's artwork changes.
pub(super) const fn doll_layout(kind: CharacterKind) -> DollLayout {
    match kind {
        // 267 x 473 artwork at 186 x 330.
        CharacterKind::DrKorba => DollLayout {
            canvas: Vec2::new(320.0, 426.0),
            portrait: Rect {
                min: Vec2::new(67.0, 48.0),
                max: Vec2::new(253.0, 378.0),
            },
            slot_size: SLOT_SIZE,
            slots: [
                (GearSlot::Head, Vec2::new(160.0, 22.0)),
                (GearSlot::Neck, Vec2::new(22.0, 98.0)),
                (GearSlot::Shoulders, Vec2::new(22.0, 148.0)),
                (GearSlot::RightArm, Vec2::new(22.0, 200.0)),
                (GearSlot::Torso, Vec2::new(298.0, 155.0)),
                (GearSlot::LeftArm, Vec2::new(298.0, 205.0)),
                (GearSlot::Legs, Vec2::new(298.0, 279.0)),
                (GearSlot::Boots, Vec2::new(160.0, 404.0)),
            ],
        },
        // 789 x 813 artwork at 224 x 231.
        CharacterKind::FourDice => DollLayout {
            canvas: Vec2::new(320.0, 327.0),
            portrait: Rect {
                min: Vec2::new(48.0, 48.0),
                max: Vec2::new(272.0, 279.0),
            },
            slot_size: SLOT_SIZE,
            slots: [
                (GearSlot::Head, Vec2::new(160.0, 22.0)),
                (GearSlot::Neck, Vec2::new(22.0, 66.0)),
                (GearSlot::Shoulders, Vec2::new(22.0, 115.0)),
                (GearSlot::RightArm, Vec2::new(22.0, 164.0)),
                (GearSlot::Torso, Vec2::new(298.0, 120.0)),
                (GearSlot::LeftArm, Vec2::new(298.0, 170.0)),
                (GearSlot::Legs, Vec2::new(298.0, 220.0)),
                (GearSlot::Boots, Vec2::new(160.0, 305.0)),
            ],
        },
    }
}

/// Strings key of a gear slot's label.
pub(super) const fn gear_label(slot: GearSlot) -> &'static str {
    match slot {
        GearSlot::Head => "gear.head",
        GearSlot::Neck => "gear.neck",
        GearSlot::Shoulders => "gear.shoulders",
        GearSlot::Torso => "gear.torso",
        GearSlot::RightArm => "gear.right_arm",
        GearSlot::LeftArm => "gear.left_arm",
        GearSlot::Legs => "gear.legs",
        GearSlot::Boots => "gear.boots",
    }
}

pub(super) const fn gear_icon(slot: GearSlot) -> CarbonIcon {
    match slot {
        GearSlot::Head => CarbonIcon::Helmet,
        GearSlot::Neck => CarbonIcon::Amulet,
        GearSlot::Shoulders => CarbonIcon::Pauldrons,
        GearSlot::Torso => CarbonIcon::Cuirass,
        GearSlot::RightArm => CarbonIcon::GauntletRight,
        GearSlot::LeftArm => CarbonIcon::GauntletLeft,
        GearSlot::Legs => CarbonIcon::Greaves,
        GearSlot::Boots => CarbonIcon::Boots,
    }
}

/// The inventory portrait of one character; only the player's is shown.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct CharacterDoll(pub(super) CharacterKind);

/// Shows the player's character's portrait and hides the others (and their
/// gear slots, from the layout and the tab order).
pub(super) fn sync_character_doll(
    character: Res<PlayerCharacter>,
    mut dolls: Query<(&CharacterDoll, &mut Node, &mut Visibility)>,
    added: Query<(), Added<CharacterDoll>>,
) {
    if !character.is_changed() && added.is_empty() {
        return;
    }
    for (doll, mut node, mut visibility) in &mut dolls {
        let shown = doll.0 == character.0;
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let wanted = if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_has_every_slot_once() {
        for kind in CharacterKind::ALL {
            let layout = doll_layout(kind);
            for slot in GearSlot::ALL {
                let count = layout.slots.iter().filter(|(s, _)| *s == slot).count();
                assert_eq!(count, 1, "{kind:?} {slot:?}");
            }
        }
    }

    fn slot_rect(center: Vec2, size: f32) -> Rect {
        Rect::from_center_size(center, Vec2::splat(size))
    }

    #[test]
    fn slots_stay_on_the_canvas_beside_the_figure_without_overlapping() {
        for kind in CharacterKind::ALL {
            let layout = doll_layout(kind);
            let canvas = Rect::from_corners(Vec2::ZERO, layout.canvas);
            assert!(canvas.contains(layout.portrait.min) && canvas.contains(layout.portrait.max));
            for (slot, center) in layout.slots {
                let rect = slot_rect(center, layout.slot_size);
                assert!(
                    canvas.contains(rect.min) && canvas.contains(rect.max),
                    "{kind:?} {slot:?} leaves the canvas"
                );
                assert!(
                    rect.intersect(layout.portrait).is_empty(),
                    "{kind:?} {slot:?} covers the portrait"
                );
            }
            for (index, (a, first)) in layout.slots.iter().enumerate() {
                for (b, second) in &layout.slots[index + 1..] {
                    let apart = (*first - *second).abs();
                    assert!(
                        apart.x >= layout.slot_size || apart.y >= layout.slot_size,
                        "{kind:?}: {a:?} overlaps {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_canvas_fits_the_sidebar() {
        for kind in CharacterKind::ALL {
            // The panel pads its content by 15 px on each side.
            assert!(doll_layout(kind).canvas.x + 30.0 <= DOLL_SIDEBAR_WIDTH);
        }
    }

    #[test]
    fn slots_follow_the_body_top_to_bottom_on_the_right_side() {
        for kind in CharacterKind::ALL {
            let layout = doll_layout(kind);
            let at = |slot| layout.slots.iter().find(|(s, _)| *s == slot).unwrap().1;
            let middle = layout.canvas.x / 2.0;
            // The character's right side is the screen's left.
            for slot in [GearSlot::Neck, GearSlot::Shoulders, GearSlot::RightArm] {
                assert!(at(slot).x < middle, "{kind:?} {slot:?}");
            }
            for slot in [GearSlot::Torso, GearSlot::LeftArm, GearSlot::Legs] {
                assert!(at(slot).x > middle, "{kind:?} {slot:?}");
            }
            assert!(at(GearSlot::Head).y < at(GearSlot::Neck).y);
            assert!(at(GearSlot::Neck).y < at(GearSlot::Shoulders).y);
            assert!(at(GearSlot::Shoulders).y < at(GearSlot::RightArm).y);
            assert!(at(GearSlot::Torso).y < at(GearSlot::Legs).y);
            assert!(at(GearSlot::Legs).y < at(GearSlot::Boots).y);
        }
    }

    #[test]
    fn portraits_keep_the_artwork_aspect() {
        for kind in CharacterKind::ALL {
            let art = kind.art_size();
            let size = doll_layout(kind).portrait.size();
            assert!((size.x / size.y - art.x / art.y).abs() < 0.01, "{kind:?}");
        }
    }
}
