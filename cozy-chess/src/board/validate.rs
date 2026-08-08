use crate::*;

macro_rules! soft_assert {
    ($expr:expr) => {
        if !$expr {
            return false;
        }
    };
}

impl Board {
    /// Canonical implementation of board validity. Used for debugging.
    #[cfg(test)]
    pub(crate) fn validity_check(&self) -> bool {
        soft_assert!(self.board_is_valid());
        soft_assert!(self.checkers_and_pins_are_valid());
        soft_assert!(self.castle_rights_are_valid());
        soft_assert!(self.en_passant_is_valid());
        soft_assert!(self.halfmove_clock_is_valid());
        soft_assert!(self.fullmove_number_is_valid());
        true
    }

    /// Check if the just board is valid without considering "external" data like
    /// castle rights, en passant, or checker and pin info
    pub(super) fn board_is_valid(&self) -> bool {
        // Verify that the board's data makes sense. The bitboards should not overlap.
        let mut occupied = BitBoard::EMPTY;
        for &piece in &Piece::ALL {
            let pieces = self.pieces(piece);
            soft_assert!((pieces & occupied).is_empty());
            occupied |= pieces;
        }
        soft_assert!((self.colors(Color::White) & self.colors(Color::Black)).is_empty());
        soft_assert!(occupied == self.occupied());

        for &color in &Color::ALL {
            let pieces = self.colors(color);
            let no_pawn_mask = Rank::First.bitboard() | Rank::Eighth.bitboard();
            soft_assert!(pieces.len() <= 16);
            soft_assert!((pieces & self.pieces(Piece::King)).len() == 1);
            soft_assert!((pieces & self.pieces(Piece::Pawn)).len() <= 8);
            soft_assert!((pieces & self.pieces(Piece::Pawn) & no_pawn_mask).is_empty());
        }

        true
    }

    pub(super) fn castle_rights_are_valid(&self) -> bool {
        for &color in &Color::ALL {
            let back_rank = Rank::First.relative_to(color);
            let rights = self.castle_rights(color);
            let our_rooks = self.colors(color) & self.pieces(Piece::Rook);
            if rights.short.is_some() || rights.long.is_some() {
                let our_king = self.king(color);
                soft_assert!(our_king.rank() == back_rank);
                if let Some(rook) = rights.long {
                    soft_assert!(our_rooks.has(Square::new(rook, back_rank)));
                    soft_assert!(rook < our_king.file());
                }
                if let Some(rook) = rights.short {
                    soft_assert!(our_rooks.has(Square::new(rook, back_rank)));
                    soft_assert!(our_king.file() < rook);
                }
            }
        }
        true
    }

    pub(super) fn en_passant_is_valid(&self) -> bool {
        let color = self.side_to_move();
        if let Some(ep) = self.en_passant() {
            let ep_source = Square::new(
                ep,
                Rank::Second.relative_to(!color)
            );
            let ep_square = Square::new(
                ep,
                Rank::Third.relative_to(!color)
            );
            let ep_pawn = Square::new(
                ep,
                Rank::Fourth.relative_to(!color)
            );
            let enemy_pawns = self.colored_pieces(!color, Piece::Pawn);
            
            soft_assert!(!self.occupied().has(ep_source));
            soft_assert!(!self.occupied().has(ep_square));
            soft_assert!(enemy_pawns.has(ep_pawn));
        }
        true
    }

    pub(super) fn halfmove_clock_is_valid(&self) -> bool {
        self.halfmove_clock <= 100
    }

    pub(super) fn fullmove_number_is_valid(&self) -> bool {
        self.fullmove_number > 0
    }
}
