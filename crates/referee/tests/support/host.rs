//! A host: a program that judges a game in its own process, with the
//! stored game in memory and the keys it made for the seats.

use ed25519_dalek::{Signer, SigningKey};
use vyrds_lexicon::{Library, WordList};
use vyrds_proto::signing::{Call, signed_payload};
use vyrds_proto::v1;
use vyrds_referee::{
    Decision, OpeningBytes, RefereeError, StoredGame, join, make_move, open, read_join,
    read_seat_request, ruleset_message, sha256, view,
};
use vyrds_rules::{Move, Ruleset};

use super::{library, wire_move};

pub const GAME_ID: [u8; 16] = [0xB2; 16];
pub const JOIN_SECRET: [u8; 32] = [0x6C; 32];

/// A program that judges a game in its own process: it holds the stored
/// game in memory, the key it made for each seat, and nothing else. It has
/// no cap on its games, no listener and no database.
pub struct Host {
    pub library: Library,
    pub stored: StoredGame,
    pub seat_keys: Vec<SigningKey>,
    pub changes_stored: usize,
}

impl Host {
    /// Opens a game of two seats and joins both with keys made here.
    pub fn with_two_seats(ruleset: &Ruleset, list: WordList, seed: [u8; 32]) -> Host {
        let drawn = OpeningBytes {
            game_id: GAME_ID,
            join_secret: JOIN_SECRET,
            seed,
        };
        let ruleset = ruleset_message(ruleset).unwrap();
        let opened = open(2, 0, u64::MAX, &drawn, sha256(&ruleset), list.id()).unwrap();
        let mut host = Host {
            library: library([list]),
            stored: StoredGame {
                record: opened.record,
                ruleset,
            },
            seat_keys: Vec::new(),
            changes_stored: 0,
        };
        for number in [0x31u8, 0x32] {
            let key = SigningKey::from_bytes(&[number; 32]);
            let body = v1::JoinGameBody {
                game_id: GAME_ID.to_vec(),
                join_secret: JOIN_SECRET.to_vec(),
                public_key: key.verifying_key().to_bytes().to_vec(),
                name: vec![number, 0x00, 0xFE],
            };
            let signed = signed_payload(Call::JoinGame, &body, |bytes| key.sign(bytes).to_bytes());
            let request = read_join(Some(&signed)).unwrap();
            let decision = join(Some(host.stored.clone()), &host.library, &request).unwrap();
            host.store(&decision);
            host.seat_keys.push(key);
        }
        host
    }

    pub fn moves(&self) -> usize {
        self.stored.record.moves.len()
    }

    /// A move of a seat as the host sends it to the referee: signed with
    /// the key of `signer`, which is the seat's own unless a test says
    /// otherwise.
    pub fn signed_move(&self, seat: usize, signer: usize, mv: &Move) -> v1::SignedPayload {
        let body = v1::MakeMoveBody {
            game_id: GAME_ID.to_vec(),
            seat: u32::try_from(seat).unwrap(),
            move_number: u32::try_from(self.moves()).unwrap(),
            r#move: Some(wire_move(mv)),
        };
        let key = &self.seat_keys[signer];
        signed_payload(Call::MakeMove, &body, |bytes| key.sign(bytes).to_bytes())
    }

    /// What the referee decides for a move, with nothing stored yet.
    pub fn judge(
        &self,
        seat: usize,
        signer: usize,
        mv: &Move,
    ) -> Result<Decision<v1::MakeMoveResponse>, RefereeError> {
        let signed = self.signed_move(seat, signer, mv);
        let request = read_seat_request::<v1::MakeMoveBody>(Some(&signed))?;
        make_move(Some(self.stored.clone()), &self.library, &request)
    }

    /// Judges a move of a seat and stores what was decided.
    pub fn play(&mut self, seat: usize, mv: &Move) -> Decision<v1::MakeMoveResponse> {
        let decision = self.judge(seat, seat, mv).unwrap();
        self.store(&decision);
        decision
    }

    pub fn store<A>(&mut self, decision: &Decision<A>) {
        if let Some(change) = &decision.change {
            change.apply_to(&mut self.stored.record);
            self.changes_stored += 1;
        }
    }

    pub fn view(&self, seat: usize) -> v1::GameView {
        view(Some(self.stored.clone()), &self.library, seat).unwrap()
    }
}
