/// Salle de poker dont un fichier a ete detecte (PRD D1 : architecture multi-room par plugins).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Room {
    Winamax,
}

/// Langue du fichier detecte. Constat §1 de `docs/formats/winamax.md` : les fichiers
/// Winamax sont toujours en anglais, meme avec un client en francais.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    English,
}

/// Variante de jeu lue dans l'en-tete d'une main (M9-2). Seul le Hold'em no
/// limit est dans le perimetre (PRD D2) ; l'Omaha est reconnu pour etre ignore
/// a l'import plutot que consigne comme erreur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    HoldemNoLimit,
    OmahaPotLimit,
}

/// Resultat de `RoomParser::detect` : la salle et la langue reconnues dans l'en-tete,
/// et la variante de jeu quand l'en-tete est celui d'une main (`None` pour un summary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Detection {
    pub room: Room,
    pub language: Language,
    pub game: Option<Game>,
}

impl Detection {
    /// Vrai pour une main d'une variante hors perimetre (PRD D2), a ignorer a
    /// l'import sans creer d'erreur (M9-2).
    #[must_use]
    pub fn is_out_of_scope(&self) -> bool {
        matches!(self.game, Some(Game::OmahaPotLimit))
    }
}
