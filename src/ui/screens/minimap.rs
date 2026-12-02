//! BSN scene for the minimap: town zone dots and exploration tiles.

use bevy::{prelude::*, ui::RelativeCursorPosition};
use delta_slayers_ui::CarbonTheme;

use crate::{
    app::state::AppState,
    gameplay::zones::ZoneKind,
    ui::components::{MinimapExplorationDot, MinimapZoneDot},
};

pub(super) fn minimap() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            right: px(16),
            width: px(144),
            height: px(144),
            padding: UiRect::all(px(8)),
            border_radius: BorderRadius::all(px(72)),
        }
        template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
        bevy::ui::GlobalZIndex(2)
        RelativeCursorPosition
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            Node {
                position_type: PositionType::Relative,
                width: px(120),
                height: px(120),
                overflow: Overflow::clip(),
                border_radius: BorderRadius::all(px(60)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().surface_deep)))
            Children [
                @minimap_exploration_tiles()
                --
                Node {
                    position_type: PositionType::Absolute,
                    left: px(56),
                    top: px(56),
                    width: px(8),
                    height: px(8),
                    border_radius: BorderRadius::all(px(4)),
                }
                template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().ink)))
                --
                @minimap_zone_dot(ZoneKind::Shop)
                --
                @minimap_zone_dot(ZoneKind::Guild)
            ]
        ]
    }
}

fn minimap_exploration_tiles() -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(120),
            height: px(120),
        }
        Children [
                @minimap_exploration_dot(-3, 0)
                --
                @minimap_exploration_dot(-3, 1)
                --
                @minimap_exploration_dot(-3, 2)
                --
                @minimap_exploration_dot(-3, 3)
                --
                @minimap_exploration_dot(-2, -1)
                --
                @minimap_exploration_dot(-2, 0)
                --
                @minimap_exploration_dot(-2, 1)
                --
                @minimap_exploration_dot(-2, 2)
                --
                @minimap_exploration_dot(-2, 3)
                --
                @minimap_exploration_dot(-1, -2)
                --
                @minimap_exploration_dot(-1, -1)
                --
                @minimap_exploration_dot(-1, 0)
                --
                @minimap_exploration_dot(-1, 1)
                --
                @minimap_exploration_dot(-1, 2)
                --
                @minimap_exploration_dot(-1, 3)
                --
                @minimap_exploration_dot(0, -3)
                --
                @minimap_exploration_dot(0, -2)
                --
                @minimap_exploration_dot(0, -1)
                --
                @minimap_exploration_dot(0, 0)
                --
                @minimap_exploration_dot(0, 1)
                --
                @minimap_exploration_dot(0, 2)
                --
                @minimap_exploration_dot(0, 3)
                --
                @minimap_exploration_dot(1, -3)
                --
                @minimap_exploration_dot(1, -2)
                --
                @minimap_exploration_dot(1, -1)
                --
                @minimap_exploration_dot(1, 0)
                --
                @minimap_exploration_dot(1, 1)
                --
                @minimap_exploration_dot(1, 2)
                --
                @minimap_exploration_dot(2, -3)
                --
                @minimap_exploration_dot(2, -2)
                --
                @minimap_exploration_dot(2, -1)
                --
                @minimap_exploration_dot(2, 0)
                --
                @minimap_exploration_dot(2, 1)
                --
                @minimap_exploration_dot(3, -3)
                --
                @minimap_exploration_dot(3, -2)
                --
                @minimap_exploration_dot(3, -1)
                --
                @minimap_exploration_dot(3, 0)
        ]
    }
}

fn minimap_exploration_dot(q_offset: i32, r_offset: i32) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(6),
            height: px(6),
            border_radius: BorderRadius::all(px(3)),
        }
        MinimapExplorationDot(q_offset, r_offset)
        BackgroundColor(Color::WHITE)
        Visibility::Hidden
    }
}

fn minimap_zone_dot(kind: ZoneKind) -> impl Scene {
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(14),
            height: px(14),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        Text("•")
        TextFont { font_size: px(14) }
        MinimapZoneDot(kind)
        Visibility::Hidden
        template(move |ctx| {
            let theme = ctx.resource::<CarbonTheme>();
            let color = match kind {
                ZoneKind::Shop => theme.accent,
                ZoneKind::Guild => theme.warning,
            };
            Ok(TextColor(color))
        })
    }
}
