//! The character creation screen, between the main menu's New game and the
//! loading screen: pick one of the playable characters, then begin.

use bevy::{
    feathers::controls::{ButtonVariant, FeathersButton},
    prelude::*,
    ui_widgets::Activate,
};
use delta_slayers_ui::{
    CarbonButtonTone, CarbonTab, CarbonText, CarbonTheme, WindowSize, WindowSpec, action_button,
    muted_text, section_header, window_actions,
};

use crate::{
    app::state::AppState,
    gameplay::{GameStartMode, character::CharacterKind},
};

use super::window::app_window;

/// Height of a character's portrait on its card.
const PORTRAIT_HEIGHT: f32 = 220.0;
const CARD_WIDTH: f32 = 240.0;

/// The character picked on the creation screen. Kept between visits.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::ui) struct CharacterCreationViewModel {
    pub(in crate::ui) selected: CharacterKind,
}

/// A character's card; activating it selects the character.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(in crate::ui) struct CharacterCard(pub(in crate::ui) CharacterKind);

/// Strings key of a character's name.
pub(in crate::ui) const fn name_key(kind: CharacterKind) -> &'static str {
    match kind {
        CharacterKind::DrKorba => "character.dr-korba.name",
        CharacterKind::FourDice => "character.four-dice.name",
    }
}

const fn description_key(kind: CharacterKind) -> &'static str {
    match kind {
        CharacterKind::DrKorba => "character.dr-korba.description",
        CharacterKind::FourDice => "character.four-dice.description",
    }
}

pub(in crate::ui) fn scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        DespawnOnExit::<AppState>(AppState::CharacterCreation)
        --
        @creation_window()
    }
}

fn creation_window() -> impl Scene {
    let spec = WindowSpec::new("creation.title", WindowSize::Medium)
        .with_help("creation.title", "creation.help")
        .closable();
    let cards: Vec<_> = CharacterKind::ALL.into_iter().map(character_card).collect();
    bsn! {
        @app_window(AppState::CharacterCreation, AppState::MainMenu, spec, bsn_list! {
            @section_header("creation.choose")
            --
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                column_gap: px(14),
                row_gap: px(14),
            }
            Children [
                {cards}
            ]
            --
            @muted_text("creation.same_rules", 13.0)
            --
            @window_actions(bsn_list! {
                @action_button("creation.begin", CarbonButtonTone::Primary)
                on(|_activate: On<Activate>,
                    view_model: Res<CharacterCreationViewModel>,
                    mut start_mode: ResMut<GameStartMode>,
                    mut next_state: ResMut<NextState<AppState>>| {
                    *start_mode = GameStartMode::NewGame(view_model.selected);
                    next_state.set(AppState::Loading);
                })
            })
        })
    }
}

/// A selectable card with the character's portrait, name, and description.
fn character_card(kind: CharacterKind) -> impl Scene {
    let art = kind.art_size();
    let portrait_width = (PORTRAIT_HEIGHT * art.x / art.y).round();
    let path = kind.art_path();
    bsn! {
        @FeathersButton {
            @variant: ButtonVariant::Normal,
            @caption: bsn_list! {
                Node {
                    width: px(CARD_WIDTH - 24.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8),
                }
                Pickable::IGNORE
                Children [
                    Node {
                        width: px(portrait_width),
                        height: px(PORTRAIT_HEIGHT),
                    }
                    Pickable::IGNORE
                    template(move |ctx| {
                        Ok(ImageNode::new(ctx.resource::<AssetServer>().load(path)))
                    })
                    --
                    Text("")
                    CarbonText(name_key(kind))
                    Pickable::IGNORE
                    TextFont { font_size: px(18) }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().ink)))
                    --
                    Text("")
                    CarbonText(description_key(kind))
                    Pickable::IGNORE
                    TextFont { font_size: px(13) }
                    TextLayout { justify: Justify::Center }
                    template(|ctx| Ok(TextColor(ctx.resource::<CarbonTheme>().muted)))
                ]
            }
        }
        // Feathers buttons are one row tall; a card grows to its content.
        Node {
            width: px(CARD_WIDTH),
            height: Val::Auto,
            padding: UiRect::all(px(12)),
        }
        CarbonTab { selected: false }
        CharacterCard(kind)
        on(move |_activate: On<Activate>, mut view_model: ResMut<CharacterCreationViewModel>| {
            if view_model.selected != kind {
                view_model.selected = kind;
            }
        })
    }
}

/// Marks the selected character's card.
pub(in crate::ui) fn creation_projection(
    view_model: Res<CharacterCreationViewModel>,
    mut cards: Query<(&CharacterCard, &mut CarbonTab)>,
    added: Query<(), Added<CharacterCard>>,
) {
    if !view_model.is_changed() && added.is_empty() {
        return;
    }
    for (card, mut tab) in &mut cards {
        let selected = card.0 == view_model.selected;
        if tab.selected != selected {
            tab.selected = selected;
        }
    }
}
