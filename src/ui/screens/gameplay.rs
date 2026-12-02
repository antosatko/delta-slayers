//! BSN scene for the in-game HUD: guild panel, interaction prompt, exploration panels, and minimap.

use bevy::{prelude::*, ui::RelativeCursorPosition, ui_widgets::Activate};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonTheme, WindowSize, WindowSpec, action_button, eyebrow_text, key_badge,
    muted_text, panel, section_header, window_columns, window_summary,
};

use crate::{
    app::state::AppState,
    gameplay::{ExitRequest, ExitTarget, controls::InputAction, zones::ZoneKind},
    ui::{
        components::{ActionKeyText, PopupConfirmRequested, PopupRoot},
        interaction::{INTERACTION_ROWS, InteractionKey, InteractionLabel, InteractionRow},
        stack::{UiLayer, UiStack},
    },
};

use super::window::game_window;

/// All in-game UI is declared as BSN scenes. Gameplay setup must not spawn UI.
pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        Camera {
            order: 1,
        }
        IsDefaultUiCamera
        DespawnOnExit::<AppState>(AppState::InGame)
        --
        @super::shop::shop_panel()
        --
        @super::bundle::bundle_panel()
        --
        @guild_panel()
        --
        @interaction_prompt()
        --
        @super::fast_travel::fast_travel_panel()
        --
        @super::minimap::minimap()
        --
        @super::exploration::exploration_debug_panel()
        --
        @super::exploration::exploration_setup_panel()
        --
        @super::inventory::inventory_scene()
        --
        @super::settings::settings_panel()
        --
        @super::keybinds::keybinds_panel()
        --
        @super::glossary::glossary_panel()
        --
        @game_menu_modal()
        --
        @pause_overlay()
        --
        @super::notifications::notifications()
    }
}

fn guild_panel() -> impl Scene {
    let spec = WindowSpec::new("guild.title", WindowSize::Large)
        .with_help("guild.help_title", "guild.help")
        .closable();
    bsn! {
        @game_window(10, UiLayer::Panel(ZoneKind::Guild), spec, bsn_list! {
            @window_summary(bsn_list! {
                @eyebrow_text("guild.not_available")
            })
            --
            @window_columns(
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("guild.board")
                        --
                        @muted_text("guild.no_contracts", 13.0)
                    ]
                },
                bsn_list! {
                    @panel(percent(100))
                    Children [
                        @section_header("guild.services")
                        --
                        @muted_text("guild.services_text", 13.0)
                    ]
                }
            )
        })
    }
}
/// The interaction prompt at the bottom of the screen: one row per thing in
/// reach (`ui/interaction.rs`), stacked in a column.
fn interaction_prompt() -> impl Scene {
    let rows: Vec<_> = (0..INTERACTION_ROWS).map(interaction_row).collect();
    bsn! {
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            bottom: px(28),
            width: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        bevy::ui::GlobalZIndex(8)
        PopupRoot
        RelativeCursorPosition
        Visibility::Hidden
        DespawnOnExit::<AppState>(AppState::InGame)
        Children [
            Node {
                width: px(330),
                max_width: percent(90),
                min_width: px(0),
                padding: UiRect::all(px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                border_radius: BorderRadius::all(px(8)),
            }
            template(|ctx| Ok(BackgroundColor(ctx.resource::<CarbonTheme>().panel)))
            Children [
                {rows}
            ]
        ]
    }
}

/// Row `index` of the interaction prompt: the Interact key (on the first row
/// only, the one the key acts on), what the row does, and its Use button.
/// `sync_interaction_prompt` fills, shows, and outlines it.
fn interaction_row(index: usize) -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            min_width: px(0),
            padding: UiRect::axes(px(8), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(10),
        }
        InteractionRow(index)
        Children [
            @key_badge(bsn! { Text("E") ActionKeyText(InputAction::Interact) })
            InteractionKey(index)
            --
            Text("")
            InteractionLabel(index)
            Node { flex_grow: 1.0, min_width: px(0) }
            TextFont { font_size: px(13) }
            template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
            --
            @action_button("prompt.use", CarbonButtonTone::Primary)
            Node { flex_shrink: 0.0 }
            on(move |_activate: On<Activate>, mut request: ResMut<PopupConfirmRequested>| {
                request.0 = Some(index);
            })
        ]
    }
}

fn game_menu_modal() -> impl Scene {
    let spec = WindowSpec::new("game_menu.title", WindowSize::Compact)
        .with_help("game_menu.title", "game_menu.help")
        .closable();
    bsn! {
        @game_window(30, UiLayer::GameMenu, spec, bsn_list! {
            @game_menu_action("game_menu.continue", GameMenuAction::Continue, CarbonButtonTone::Primary)
            --
            @action_button("game_menu.settings", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Settings); })
            --
            @action_button("game_menu.glossary", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| { ui.push(UiLayer::Glossary); })
            --
            @game_menu_action("game_menu.exit_main", GameMenuAction::ExitToMain, CarbonButtonTone::Secondary)
            --
            @game_menu_action("game_menu.exit_desktop", GameMenuAction::ExitToDesktop, CarbonButtonTone::Danger)
        })
    }
}

#[derive(Clone, Copy)]
enum GameMenuAction {
    Continue,
    ExitToMain,
    ExitToDesktop,
}

fn game_menu_action(
    label: &'static str,
    action: GameMenuAction,
    tone: CarbonButtonTone,
) -> impl Scene {
    bsn! {
        @action_button(label, tone)
        on(move |_activate: On<Activate>,
            mut ui: ResMut<UiStack>,
            mut exit: ResMut<ExitRequest>| {
            ui.remove(UiLayer::GameMenu);
            // Leaving saves first; gameplay carries the exit out.
            exit.0 = match action {
                GameMenuAction::Continue => None,
                GameMenuAction::ExitToMain => Some(ExitTarget::MainMenu),
                GameMenuAction::ExitToDesktop => Some(ExitTarget::Desktop),
            };
        })

    }
}

fn pause_overlay() -> impl Scene {
    let spec = WindowSpec::new("pause.title", WindowSize::Compact)
        .with_help("pause.title", "pause.help")
        .closable();
    bsn! {
        @game_window(25, UiLayer::Pause, spec, bsn_list! {
            @action_button("pause.open_menu", CarbonButtonTone::Secondary)
            on(|_activate: On<Activate>, mut ui: ResMut<UiStack>| {
                ui.push(UiLayer::GameMenu);
            })
        })
    }
}
