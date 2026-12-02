//! The playable characters. The player picks one when starting a new game;
//! it is saved with the game and decides the player's look in the world and
//! in the inventory.

use bevy::prelude::*;

/// A playable character.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CharacterKind {
    #[default]
    DrKorba,
    FourDice,
}

impl CharacterKind {
    pub const ALL: [Self; 2] = [Self::DrKorba, Self::FourDice];

    /// Stable id for saves and strings keys (`character.<key>.name`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::DrKorba => "dr-korba",
            Self::FourDice => "four-dice",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.key() == value)
    }

    /// Full-body artwork, used for the world billboard and the inventory.
    pub const fn art_path(self) -> &'static str {
        match self {
            Self::DrKorba => "character/drkorba.png",
            Self::FourDice => "character/fourdice.png",
        }
    }

    /// Pixel size of the artwork, for keeping its aspect ratio.
    pub const fn art_size(self) -> Vec2 {
        match self {
            Self::DrKorba => Vec2::new(267.0, 473.0),
            Self::FourDice => Vec2::new(789.0, 813.0),
        }
    }

    /// World size of the billboard: `height` tall at the artwork's aspect.
    pub fn billboard_size(self, height: f32) -> Vec2 {
        let art = self.art_size();
        Vec2::new(height * art.x / art.y, height)
    }
}

/// The character the player is playing, set when a game starts or loads.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerCharacter(pub CharacterKind);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_and_are_unique() {
        for kind in CharacterKind::ALL {
            assert_eq!(CharacterKind::from_key(kind.key()), Some(kind));
        }
        assert_ne!(CharacterKind::DrKorba.key(), CharacterKind::FourDice.key());
    }

    #[test]
    fn art_sizes_match_the_files() {
        for kind in CharacterKind::ALL {
            let path = std::path::Path::new("assets").join(kind.art_path());
            let header = std::fs::read(&path).unwrap_or_else(|error| {
                panic!("{}: {error}", path.display());
            });
            // PNG: width and height are big-endian at bytes 16..24.
            let width = u32::from_be_bytes(header[16..20].try_into().unwrap());
            let height = u32::from_be_bytes(header[20..24].try_into().unwrap());
            assert_eq!(
                kind.art_size(),
                Vec2::new(width as f32, height as f32),
                "{}",
                path.display()
            );
        }
    }

    #[test]
    fn billboards_keep_the_artwork_aspect() {
        let size = CharacterKind::FourDice.billboard_size(1.68);
        assert_eq!(size.y, 1.68);
        assert!((size.x / size.y - 789.0 / 813.0).abs() < 1e-5);
    }
}
