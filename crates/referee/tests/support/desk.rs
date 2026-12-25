//! The referee at a desk with no store: a stored game held in memory, the
//! referee's decisions applied to it by hand. Nothing here does I/O.

use vyrds_lexicon::Library;
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason;
use vyrds_referee::{
    self as referee, Decision, OpeningBytes, RefereeError, StoredGame, read_join, read_seat_request,
};
use vyrds_rules::{Game, Move, Ruleset};

use super::{
    Player, classic, library, reason, replay_outside, seed_where, shipped_words, word_in_rack,
};

pub const DESK_GAME_ID: [u8; 16] = [0xA1; 16];
pub const DESK_JOIN_SECRET: [u8; 32] = [0x5E; 32];

pub struct Desk {
    pub library: Library,
    pub stored: StoredGame,
    /// The players who hold a seat, in seat order.
    pub players: Vec<Player>,
}

impl Desk {
    /// A waiting game of `players` seats, pinned to the ruleset and to the
    /// newest list of the library.
    pub fn open(ruleset: &Ruleset, library: Library, players: u32, seed: [u8; 32]) -> Desk {
        let drawn = OpeningBytes {
            game_id: DESK_GAME_ID,
            join_secret: DESK_JOIN_SECRET,
            seed,
        };
        let message = referee::ruleset_message(ruleset).expect("the ruleset fits the wire");
        let newest = library.newest().expect("the library holds a list").id();
        let opened = referee::open(players, 0, 1, &drawn, referee::sha256(&message), newest)
            .expect("the game opens");
        Desk {
            library,
            stored: StoredGame {
                record: opened.record,
                ruleset: message,
            },
            players: Vec::new(),
        }
    }

    /// An active game: every seat taken, by the players numbered 1, 2 and
    /// so on.
    pub fn seated(ruleset: &Ruleset, library: Library, players: u32, seed: [u8; 32]) -> Desk {
        let mut desk = Desk::open(ruleset, library, players, seed);
        for number in 1..=players {
            let player = Player::numbered(u8::try_from(number).expect("a small number"));
            desk.join(&player).expect("the seat is given");
        }
        desk
    }

    /// A classic game of two seats whose seed deals the seats two racks
    /// that differ, and seat 0 the letters of a listed word of three
    /// letters or more; with that word.
    pub fn classic_with_a_word() -> (Desk, String) {
        let ruleset = classic();
        let list = shipped_words();
        let seed = seed_where(&ruleset, 2, |game| {
            word_in_rack(&list, game.rack(0).unwrap()).is_some_and(|word| word.len() >= 3)
                && game.rack(0) != game.rack(1)
        });
        let desk = Desk::seated(&ruleset, library([list.clone()]), 2, seed);
        let word = word_in_rack(&list, desk.game().rack(0).unwrap()).unwrap();
        (desk, word)
    }

    pub fn game_id(&self) -> Vec<u8> {
        self.stored.record.id.0.to_vec()
    }

    pub fn moves(&self) -> usize {
        self.stored.record.moves.len()
    }

    /// The game the record gives when replayed outside the referee.
    pub fn game(&self) -> Game {
        replay_outside(&self.stored, &self.library)
    }

    /// Sends a join with the desk's secret and stores what was decided.
    pub fn join(
        &mut self,
        player: &Player,
    ) -> Result<Decision<v1::JoinGameResponse>, RefereeError> {
        self.join_signed(player, &player.join(&self.game_id(), &DESK_JOIN_SECRET))
    }

    /// Sends any join payload and stores what was decided.
    pub fn join_signed(
        &mut self,
        player: &Player,
        signed: &v1::SignedPayload,
    ) -> Result<Decision<v1::JoinGameResponse>, RefereeError> {
        let request = read_join(Some(signed))?;
        let decision = referee::join(Some(self.stored.clone()), &self.library, &request)?;
        if decision.change.is_some() {
            self.players.push(player.clone());
        }
        self.store(&decision);
        Ok(decision)
    }

    /// Sends a move with the game's present move number.
    pub fn play(&mut self, seat: usize, mv: &Move) -> Decision<v1::MakeMoveResponse> {
        self.play_numbered(seat, self.moves(), mv)
    }

    /// Sends a move with any move number.
    pub fn play_numbered(
        &mut self,
        seat: usize,
        move_number: usize,
        mv: &Move,
    ) -> Decision<v1::MakeMoveResponse> {
        let signed = self.players[seat].make_move(&self.game_id(), seat, move_number, mv);
        self.play_signed(&signed).expect("the move is judged")
    }

    /// Sends any move payload and stores what was decided.
    pub fn play_signed(
        &mut self,
        signed: &v1::SignedPayload,
    ) -> Result<Decision<v1::MakeMoveResponse>, RefereeError> {
        let request = read_seat_request::<v1::MakeMoveBody>(Some(signed))?;
        let decision = referee::make_move(Some(self.stored.clone()), &self.library, &request)?;
        self.store(&decision);
        Ok(decision)
    }

    /// A move that must be accepted: its answer.
    pub fn accept(&mut self, seat: usize, mv: &Move) -> v1::GameView {
        let decision = self.play(seat, mv);
        assert_eq!(
            decision.answer.refusal, None,
            "the move of seat {seat} is refused"
        );
        assert!(decision.change.is_some(), "an accepted move is stored");
        decision.answer.view.expect("an answer has a view")
    }

    /// A move that must be refused with `expected`: checks that nothing
    /// is stored, no one is knocked and the view is as it was, and gives
    /// the refusal.
    pub fn refuse(
        &mut self,
        seat: usize,
        mv: &Move,
        expected: MoveRefusalReason,
    ) -> v1::MoveRefusal {
        let before = self.stored.clone();
        let view_before = self.view(seat);

        let decision = self.play(seat, mv);

        assert_eq!(reason(&decision.answer), Some(expected), "{mv:?}");
        assert_eq!(decision.change, None, "{expected:?}");
        assert_eq!(decision.knock, None, "{expected:?}");
        assert_eq!(decision.answer.view, Some(view_before), "{expected:?}");
        assert_eq!(self.stored, before, "{expected:?}");
        decision.answer.refusal.unwrap()
    }

    pub fn sync(&self, seat: usize) -> v1::SyncGameResponse {
        self.sync_signed(&self.players[seat].sync(&self.game_id(), seat))
            .expect("the seat is served")
    }

    pub fn sync_signed(
        &self,
        signed: &v1::SignedPayload,
    ) -> Result<v1::SyncGameResponse, RefereeError> {
        let request = read_seat_request::<v1::SyncGameBody>(Some(signed))?;
        referee::sync(Some(self.stored.clone()), &self.library, &request)
    }

    pub fn view(&self, seat: usize) -> v1::GameView {
        self.sync(seat).view.expect("an answer has a view")
    }

    pub fn set_handle(&mut self, seat: usize, handle: &[u8]) {
        let signed = self.players[seat].knock_handle(&self.game_id(), seat, handle);
        self.set_handle_signed(&signed).expect("the handle is set");
    }

    pub fn set_handle_signed(
        &mut self,
        signed: &v1::SignedPayload,
    ) -> Result<Decision<v1::SetKnockHandleResponse>, RefereeError> {
        let request = read_seat_request::<v1::SetKnockHandleBody>(Some(signed))?;
        let decision = referee::set_knock_handle(Some(self.stored.clone()), &request)?;
        self.store(&decision);
        Ok(decision)
    }

    fn store<A>(&mut self, decision: &Decision<A>) {
        if let Some(change) = &decision.change {
            change.apply_to(&mut self.stored.record);
        }
    }
}
