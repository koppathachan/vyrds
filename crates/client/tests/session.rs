mod support;

use ed25519_dalek::Signature;
use prost::Message;
use support::fake::{FakeServer, last_move_body, shown};
use support::{
    GAME_ID, JOIN_SECRET, NAME_KEY, across, active_view, ended_view, holds, invite, rack, root,
    small_words, table, view_after,
};
use tokio_stream::StreamExt;
use vyrds_client::keys::seat_key;
use vyrds_client::transport::{LinkError, StatusKind};
use vyrds_client::{
    Connection, MoveOutcome, Phase, RefusalReason, RootSecret, Session, SessionError, ViewError,
    Watch, names,
};
use vyrds_lexicon::{PinError, WordList};
use vyrds_proto::refusal::{refusal_for, stale};
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;
use vyrds_rules::{Move, MoveError, Tile};

fn unavailable() -> LinkError {
    LinkError::Status {
        kind: StatusKind::Unavailable,
        message: "the server is stopping".to_owned(),
    }
}

/// The view after seat 0 put CAT across the centre: seat 1 is to move.
fn after_cat() -> v1::GameView {
    let mut view = view_after("SEXRATE", 1, &across(4, 4, "CAT"));
    view.to_move = 1;
    view.seats[0].score = 14;
    view
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[tokio::test]
async fn a_bad_word_is_caught_before_sending() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.holds_word_list(small_words().to_bytes());
    let session = server.session().await;
    session.fetch_word_list().await.unwrap();
    let before = session.snapshot();

    let outcome = session.place(&across(4, 4, "XAT")).await.unwrap();

    let refusal = outcome.refusal().expect("the placement is refused");
    assert_eq!(refusal.reason, RefusalReason::NotAWord);
    assert_eq!(refusal.word.as_deref(), Some("XAT"));
    assert_eq!(refusal.detail, "XAT is not in the lexicon");
    assert!(!outcome.is_accepted());
    assert_eq!(outcome.snapshot(), &before);
    assert_eq!(session.snapshot(), before);
    assert_eq!(server.requests.count("MakeMove"), 0);
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[tokio::test]
async fn a_tile_the_rack_lacks_is_caught() {
    let server = FakeServer::joining(active_view("CTSEXRR"));
    let session = server.session().await;

    let outcome = session.place(&across(4, 4, "CAT")).await.unwrap();

    let refusal = outcome.refusal().expect("the placement is refused");
    assert_eq!(refusal.reason, RefusalReason::NotInRack);
    assert_eq!(refusal.detail, "the rack lacks A for this move");
    assert_eq!(server.requests.count("MakeMove"), 0);
    assert_eq!(server.requests.count("JoinGame"), 1);
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[tokio::test]
async fn without_the_list_a_placement_is_sent_for_the_server_to_judge() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let refused_by_the_server = refusal_for(&MoveError::Placement(
        vyrds_rules::PlacementError::NotAWord {
            word: "XAT".to_owned(),
        },
    ));
    server.refuses(active_view("CATSEXR"), refused_by_the_server);
    let session = server.session().await;

    let preview = session.preview(&across(4, 4, "XAT")).unwrap();
    let outcome = session.place(&across(4, 4, "XAT")).await.unwrap();

    assert!(!preview.words_checked);
    assert_eq!(preview.score, 24);
    assert_eq!(server.requests.count("MakeMove"), 1);
    let refusal = outcome.refusal().expect("the server refuses the word");
    assert_eq!(refusal.reason, RefusalReason::NotAWord);
    assert_eq!(refusal.word.as_deref(), Some("XAT"));
    assert_eq!(session.snapshot().move_number, 0);
}

// spec: game-client/a-fetched-word-list-is-checked-against-the-games-pin
#[tokio::test]
async fn the_pinned_list_is_accepted() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.holds_word_list(small_words().to_bytes());
    let session = server.session().await;
    let unchecked = session.preview(&across(4, 4, "XAT")).unwrap();
    assert!(!session.has_word_list());

    session.fetch_word_list().await.unwrap();

    assert!(session.has_word_list());
    assert!(!unchecked.words_checked);
    assert!(session.preview(&across(4, 4, "CAT")).unwrap().words_checked);
    let refused = session.preview(&across(4, 4, "XAT")).unwrap_err();
    assert_eq!(refused.reason, RefusalReason::NotAWord);
    let asked = server.requests.of("GetWordList");
    let asked = v1::GetWordListRequest::decode(asked[0].as_slice()).unwrap();
    assert_eq!(asked.id, Some(v1::WordListId::from(small_words().id())));
    assert_eq!(server.requests.count("GetWordList"), 1);
}

// spec: game-client/a-fetched-word-list-is-checked-against-the-games-pin
#[tokio::test]
async fn other_bytes_are_refused() {
    let pinned = small_words();
    let other_words = WordList::from_words(1, ["XAT", "CAT"]).unwrap();
    let mut damaged = pinned.to_bytes();
    let last = damaged.len() - 1;
    damaged[last] ^= 1;
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.holds_word_list(other_words.to_bytes());
    server.holds_word_list(damaged);
    server.holds_word_list(b"not a word list".to_vec());
    let session = server.session().await;

    let other = session.fetch_word_list().await.unwrap_err();
    let changed = session.fetch_word_list().await.unwrap_err();
    let garbage = session.fetch_word_list().await.unwrap_err();
    let no_answer = session.fetch_word_list().await.unwrap_err();

    assert!(
        matches!(
            &other,
            SessionError::WordList(PinError::Mismatch { pinned: pin, found })
                if *pin == pinned.id() && *found == other_words.id()
        ),
        "{other:?}"
    );
    assert!(
        matches!(changed, SessionError::WordList(PinError::Mismatch { .. })),
        "{changed:?}"
    );
    assert!(
        matches!(garbage, SessionError::WordList(PinError::Format(_))),
        "{garbage:?}"
    );
    assert!(matches!(no_answer, SessionError::Link(_)), "{no_answer:?}");
    assert!(!session.has_word_list());
    let goes_on = session.preview(&across(4, 4, "XAT")).unwrap();
    assert!(!goes_on.words_checked);
    assert_eq!(session.snapshot().phase, Phase::Active);
}

// spec: game-client/a-fetched-word-list-is-checked-against-the-games-pin
#[tokio::test]
async fn a_list_the_app_already_holds_is_checked_the_same_way() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.holds_word_list(b"not a word list".to_vec());
    let session = server.session().await;
    let other = WordList::from_words(2, ["CAT"]).unwrap();

    let refused = session.load_word_list(other.as_bytes()).unwrap_err();
    assert!(!session.has_word_list());
    session.load_word_list(small_words().as_bytes()).unwrap();
    let later_failure = session.fetch_word_list().await;

    assert!(matches!(
        refused,
        SessionError::WordList(PinError::Mismatch { .. })
    ));
    assert!(later_failure.is_err());
    assert!(session.has_word_list(), "a good list is kept");
    assert!(session.preview(&across(4, 4, "XAT")).is_err());
}

// spec: game-client/the-client-signs-every-seat-request
#[tokio::test]
async fn a_join_names_the_seat_key_and_hides_the_name() {
    let server = FakeServer::joining(active_view("CATSEXR"));

    let session = server.session().await;

    let sent = server.requests.of("JoinGame");
    let request = v1::JoinGameRequest::decode(sent[0].as_slice()).unwrap();
    let signed = request.signed.unwrap();
    let body = v1::JoinGameBody::decode(signed.payload.as_slice()).unwrap();
    let key = seat_key(&root(7), &GAME_ID).unwrap();
    assert_eq!(body.public_key, key.verifying_key().to_bytes());
    assert_eq!(
        (body.game_id, body.join_secret),
        (GAME_ID.to_vec(), JOIN_SECRET.to_vec())
    );
    assert_eq!(body.name.len(), 89);
    assert_eq!(
        names::open(&body.name, &NAME_KEY, &GAME_ID).as_deref(),
        Some("Asha")
    );
    let signature = Signature::from_slice(&signed.signature).unwrap();
    assert!(
        key.verifying_key()
            .verify_strict(&signed_bytes(Call::JoinGame, &signed.payload), &signature)
            .is_ok()
    );
    assert_eq!((session.seat(), session.game_id()), (0, GAME_ID));
    assert_eq!(
        session.snapshot(),
        *table(&active_view("CATSEXR")).snapshot()
    );
    assert_eq!(format!("{session:?}"), "Session { seat: 0, .. }");
}

// spec: game-client/names-are-encrypted-between-the-players
#[tokio::test]
async fn a_name_is_encrypted_anew_for_every_join_and_a_long_one_is_not_sent() {
    let server = FakeServer::new();
    server.joins(active_view("CATSEXR"));
    server.joins(active_view("CATSEXR"));
    let connection = server.connection();

    Session::join(&connection, &root(7), &invite(), "Asha")
        .await
        .unwrap();
    Session::join(&connection, &root(7), &invite(), "Asha")
        .await
        .unwrap();
    let too_long = Session::join(&connection, &root(7), &invite(), &"a".repeat(49)).await;

    let sent = server.requests.of("JoinGame");
    assert_eq!(sent.len(), 2);
    assert_ne!(sent[0], sent[1]);
    assert!(
        matches!(
            too_long,
            Err(SessionError::Name(names::NameError::TooLong {
                bytes: 49,
                limit: 48
            }))
        ),
        "{too_long:?}"
    );
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[tokio::test]
async fn no_request_of_a_session_holds_the_root_secret_or_the_name_key() {
    let secret = RootSecret::from_bytes(*b"a root secret of 32 bytes, fixed");
    let server = FakeServer::new();
    server.joins(active_view("CATSEXR"));
    server.accepts(after_cat());
    server.accepts(view_after("SEXRATE", 2, &across(4, 4, "CAT")));
    server.syncs(view_after("SEXRATE", 2, &across(4, 4, "CAT")));
    server.shows(vec![shown(view_after("SEXRATE", 2, &across(4, 4, "CAT")))]);
    server.holds_word_list(small_words().to_bytes());
    let session = Session::join(&server.connection(), &secret, &invite(), "Asha")
        .await
        .unwrap();

    session.fetch_word_list().await.unwrap();
    session.place(&across(4, 4, "CAT")).await.unwrap();
    session.pass().await.unwrap();
    session.sync().await.unwrap();
    session.watch().next().await.unwrap().unwrap();
    session.set_knock_handle(b"a handle").await.unwrap();

    let sent = server.requests.all();
    let calls: Vec<&str> = sent.iter().map(|request| request.call).collect();
    assert_eq!(
        calls,
        [
            "JoinGame",
            "GetWordList",
            "MakeMove",
            "MakeMove",
            "SyncGame",
            "WatchGame",
            "SetKnockHandle"
        ]
    );
    for request in &sent {
        assert!(
            !holds(&request.bytes, &secret.to_bytes()),
            "{}",
            request.call
        );
        assert!(!holds(&request.bytes, &NAME_KEY), "{}", request.call);
        assert!(!holds(&request.bytes, b"Asha"), "{}", request.call);
    }
    assert!(
        holds(&sent[0].bytes, &JOIN_SECRET),
        "the search finds bytes"
    );
}

// spec: game-client/the-client-signs-every-seat-request
#[tokio::test]
async fn an_accepted_move_follows_the_snapshot_and_updates_it() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.accepts(after_cat());
    let session = server.session().await;

    let outcome = session.place(&across(4, 4, "CAT")).await.unwrap();

    let expected = table(&after_cat()).snapshot().clone();
    assert_eq!(
        outcome,
        MoveOutcome::Accepted {
            snapshot: expected.clone()
        }
    );
    assert!(outcome.is_accepted());
    assert_eq!(outcome.refusal(), None);
    assert_eq!(session.snapshot(), expected);
    assert_eq!(session.snapshot().rack, rack("SEXRATE"));
    let body = last_move_body(&server.requests);
    assert_eq!(body.game_id, GAME_ID);
    assert_eq!((body.seat, body.move_number), (0, 0));
    assert_eq!(
        Move::try_from(&body.r#move.unwrap()),
        Ok(Move::Place(across(4, 4, "CAT")))
    );
    let sent = server.requests.of("MakeMove");
    let signed = v1::MakeMoveRequest::decode(sent[0].as_slice())
        .unwrap()
        .signed
        .unwrap();
    let key = seat_key(&root(7), &GAME_ID).unwrap().verifying_key();
    let signature = Signature::from_slice(&signed.signature).unwrap();
    assert!(
        key.verify_strict(&signed_bytes(Call::MakeMove, &signed.payload), &signature)
            .is_ok()
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[tokio::test]
async fn after_a_stale_move_the_next_one_follows_the_servers_number() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let now = view_after("CATSEXR", 2, &across(4, 2, "TEA"));
    server.refuses(now.clone(), stale(0, 2));
    server.accepts(view_after("CATSEXR", 3, &across(4, 2, "TEA")));
    let session = server.session().await;

    let first = session.pass().await.unwrap();
    let after_stale = session.snapshot();
    let second = session.pass().await.unwrap();

    assert_eq!(first.refusal().unwrap().reason, RefusalReason::Stale);
    assert_eq!(
        first.refusal().unwrap().detail,
        "the move follows move 0, and the game has 2 moves"
    );
    assert_eq!(first.snapshot(), table(&now).snapshot());
    assert_eq!(after_stale.move_number, 2);
    assert_eq!(after_stale.board, across(4, 2, "TEA"));
    assert!(second.is_accepted());
    assert_eq!(last_move_body(&server.requests).move_number, 2);
    assert_eq!(session.snapshot().move_number, 3);
}

// spec: game-client/the-client-signs-every-seat-request
#[tokio::test]
async fn an_exchange_a_pass_and_a_resignation_are_moves_of_their_kind() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let bag_too_low = refusal_for(&MoveError::BagTooLow { bag: 3, needed: 7 });
    server.refuses(active_view("CATSEXR"), bag_too_low);
    server.accepts(view_after("CATSEXR", 1, &[]));
    server.accepts(ended_view("CATSEXR", 2));
    let session = server.session().await;

    let exchange = session
        .exchange(&[Tile::Letter('X'), Tile::Letter('R')])
        .await
        .unwrap();
    let exchanged = last_move_body(&server.requests);
    let pass = session.pass().await.unwrap();
    let passed = last_move_body(&server.requests);
    let resign = session.resign().await.unwrap();
    let resigned = last_move_body(&server.requests);

    let refusal = exchange.refusal().expect("the server refuses the exchange");
    assert_eq!(refusal.reason, RefusalReason::BagTooLow);
    assert_eq!(
        refusal.detail,
        "the bag holds 3 tiles, and an exchange needs 7"
    );
    assert_eq!(
        Move::try_from(&exchanged.r#move.unwrap()),
        Ok(Move::Exchange(vec![Tile::Letter('X'), Tile::Letter('R')]))
    );
    assert!(pass.is_accepted());
    assert_eq!(Move::try_from(&passed.r#move.unwrap()), Ok(Move::Pass));
    assert_eq!((exchanged.move_number, passed.move_number), (0, 0));
    assert!(resign.is_accepted());
    assert_eq!(Move::try_from(&resigned.r#move.unwrap()), Ok(Move::Resign));
    assert_eq!(resigned.move_number, 1);
    assert_eq!(resign.snapshot().phase, Phase::Ended);
    assert_eq!(session.snapshot().result, resign.snapshot().result);
}

// spec: game-client/the-client-signs-every-seat-request
#[tokio::test]
async fn a_move_whose_answer_is_lost_is_sent_again_with_the_same_number() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let session = server.session().await;

    let lost = session.pass().await;
    server.accepts(view_after("CATSEXR", 1, &[]));
    let again = session.pass().await.unwrap();

    assert!(matches!(lost, Err(SessionError::Link(_))), "{lost:?}");
    assert!(again.is_accepted());
    let sent = server.requests.of("MakeMove");
    assert_eq!(sent.len(), 2);
    let numbers: Vec<u32> = sent
        .iter()
        .map(|bytes| {
            let request = v1::MakeMoveRequest::decode(bytes.as_slice()).unwrap();
            v1::MakeMoveBody::decode(request.signed.unwrap().payload.as_slice())
                .unwrap()
                .move_number
        })
        .collect();
    assert_eq!(numbers, [0, 0]);
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn a_watch_gives_every_view_and_ends_after_the_ended_game() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.shows(vec![
        shown(active_view("CATSEXR")),
        shown(after_cat()),
        shown(ended_view("SEXRATE", 2)),
        shown(view_after("SEXRATE", 3, &[])),
    ]);
    let session = server.session().await;

    let mut watch: Watch = session.watch();
    let mut seen = Vec::new();
    while let Some(item) = watch.next().await {
        seen.push(item.unwrap());
    }

    let numbers: Vec<u32> = seen.iter().map(|snapshot| snapshot.move_number).collect();
    assert_eq!(numbers, [0, 1, 2]);
    assert_eq!(seen[1], *table(&after_cat()).snapshot());
    assert_eq!(seen[2].phase, Phase::Ended);
    assert_eq!(session.snapshot(), seen[2]);
    assert!(watch.next().await.is_none());
    let sent = server.requests.of("WatchGame");
    let signed = v1::WatchGameRequest::decode(sent[0].as_slice())
        .unwrap()
        .signed
        .unwrap();
    let body = v1::WatchGameBody::decode(signed.payload.as_slice()).unwrap();
    assert_eq!((body.game_id, body.seat), (GAME_ID.to_vec(), 0));
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn a_watch_ends_on_an_error_of_the_link() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    server.shows(vec![
        shown(active_view("CATSEXR")),
        Err(unavailable()),
        shown(after_cat()),
    ]);
    server.shows(vec![
        shown(active_view("CATSEXR")),
        Ok(v1::WatchGameResponse { view: None }),
        shown(after_cat()),
    ]);
    let session = server.session().await;

    let broken: Vec<_> = session.watch().collect().await;
    let unreadable: Vec<_> = session.watch().collect().await;
    let never_opened: Vec<_> = session.watch().collect().await;

    assert_eq!(broken.len(), 2);
    assert!(broken[0].is_ok());
    assert!(
        matches!(
            &broken[1],
            Err(SessionError::Link(link)) if link.status() == Some(StatusKind::Unavailable)
        ),
        "{:?}",
        broken[1]
    );
    assert_eq!(unreadable.len(), 2);
    assert!(matches!(
        unreadable[1],
        Err(SessionError::View(ViewError::NoView))
    ));
    assert_eq!(never_opened.len(), 1);
    assert!(matches!(never_opened[0], Err(SessionError::Link(_))));
    assert_eq!(session.snapshot().move_number, 0);
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn a_view_that_arrives_late_does_not_take_the_game_back() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let newest = view_after("SEXRATE", 2, &across(4, 4, "CAT"));
    server.syncs(newest.clone());
    server.shows(vec![shown(after_cat())]);
    server.syncs(after_cat());
    let session = server.session().await;

    let synced = session.sync().await.unwrap();
    let late: Vec<_> = session.watch().collect().await;
    let late_sync = session.sync().await.unwrap();

    assert_eq!(synced.move_number, 2);
    assert_eq!(late.len(), 1);
    assert_eq!(late[0].as_ref().unwrap(), &synced);
    assert_eq!(late_sync, synced);
    assert_eq!(session.snapshot(), *table(&newest).snapshot());
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn an_answer_that_is_not_this_seats_game_is_refused_and_changes_nothing() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let mut for_seat_1 = after_cat();
    for_seat_1.seat = 1;
    let mut another_game = after_cat();
    another_game.game_id = vec![0x99; 16];
    let mut off_board = after_cat();
    off_board.board[0].row = 40;
    server.syncs(for_seat_1);
    server.syncs(another_game);
    server.syncs(off_board);
    server.accepts(v1::GameView::default());
    let session = server.session().await;
    let before = session.snapshot();

    let wrong_seat = session.sync().await.unwrap_err();
    let wrong_game = session.sync().await.unwrap_err();
    let no_game = session.sync().await.unwrap_err();
    let empty = session.pass().await.unwrap_err();

    assert!(
        matches!(
            wrong_seat,
            SessionError::View(ViewError::AnotherSeat {
                expected: 0,
                found: 1
            })
        ),
        "{wrong_seat:?}"
    );
    assert!(matches!(
        wrong_game,
        SessionError::View(ViewError::AnotherGame)
    ));
    assert!(matches!(no_game, SessionError::View(ViewError::Board(_))));
    assert!(matches!(
        empty,
        SessionError::View(ViewError::GameIdLength { length: 0 })
    ));
    assert_eq!(session.snapshot(), before);
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn a_join_answer_without_a_game_is_refused() {
    let server = FakeServer::new();
    server.join_answers(v1::JoinGameResponse {
        view: Some(active_view("CATSEXR")),
        ruleset: None,
    });
    server.join_answers(v1::JoinGameResponse {
        view: None,
        ruleset: Some(support::small_ruleset_message()),
    });
    let connection = server.connection();
    let (secret, invite) = (root(7), invite());
    let join = || Session::join(&connection, &secret, &invite, "Asha");

    let no_ruleset = join().await.unwrap_err();
    let no_view = join().await.unwrap_err();
    let not_served = join().await.unwrap_err();

    assert!(matches!(
        no_ruleset,
        SessionError::View(ViewError::NoRuleset)
    ));
    assert!(matches!(no_view, SessionError::View(ViewError::NoView)));
    assert!(
        matches!(
            &not_served,
            SessionError::Link(link) if link.status() == Some(StatusKind::Unavailable)
        ),
        "{not_served:?}"
    );
}

// spec: game-client/an-invite-carries-the-game-id-the-join-secret-and-a-name-key
#[tokio::test]
async fn opening_a_game_gives_an_invite_with_a_name_key_made_here() {
    let server = FakeServer::new();
    let opened = v1::CreateGameResponse {
        game_id: GAME_ID.to_vec(),
        join_secret: JOIN_SECRET.to_vec(),
    };
    server.opens(opened.clone());
    server.opens(opened);
    server.opens(v1::CreateGameResponse {
        game_id: vec![1; 15],
        join_secret: JOIN_SECRET.to_vec(),
    });
    server.opens(v1::CreateGameResponse {
        game_id: GAME_ID.to_vec(),
        join_secret: vec![1; 33],
    });
    let connection: Connection = server.connection();

    let first = connection.open_game(2).await.unwrap();
    let second = connection.open_game(4).await.unwrap();
    let short_id = connection.open_game(2).await.unwrap_err();
    let long_secret = connection.open_game(2).await.unwrap_err();

    assert_eq!((first.game_id, first.join_secret), (GAME_ID, JOIN_SECRET));
    assert_ne!(first.name_key, second.name_key);
    assert_ne!(first.name_key, [0u8; 32]);
    assert!(matches!(
        short_id,
        SessionError::OpenedGameId { length: 15 }
    ));
    assert!(matches!(
        long_secret,
        SessionError::OpenedJoinSecret { length: 33 }
    ));
    let sent = server.requests.of("CreateGame");
    let players: Vec<u32> = sent
        .iter()
        .map(|bytes| {
            v1::CreateGameRequest::decode(bytes.as_slice())
                .unwrap()
                .players
        })
        .collect();
    assert_eq!(players, [2, 4, 2, 2]);
    for request in server.requests.all() {
        assert!(!holds(&request.bytes, &first.name_key));
        assert!(!holds(&request.bytes, &second.name_key));
    }
}

// spec: game-client/the-client-signs-every-seat-request
#[tokio::test]
async fn a_knock_handle_is_set_for_the_seat() {
    let server = FakeServer::joining(active_view("CATSEXR"));
    let session = server.session().await;

    session.set_knock_handle(&[0x00, 0xFF, 0x80]).await.unwrap();
    session.set_knock_handle(&[]).await.unwrap();

    let handles: Vec<Vec<u8>> = server
        .requests
        .of("SetKnockHandle")
        .iter()
        .map(|bytes| {
            let request = v1::SetKnockHandleRequest::decode(bytes.as_slice()).unwrap();
            let body =
                v1::SetKnockHandleBody::decode(request.signed.unwrap().payload.as_slice()).unwrap();
            assert_eq!((body.game_id.as_slice(), body.seat), (&GAME_ID[..], 0));
            body.handle
        })
        .collect();
    assert_eq!(handles, [vec![0x00, 0xFF, 0x80], vec![]]);
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[test]
fn the_handles_can_cross_threads() {
    fn shared<T: Send + Sync + Clone + 'static>() {}
    fn sent<T: Send + 'static>() {}

    shared::<Connection>();
    shared::<Session>();
    sent::<Watch>();
    sent::<SessionError>();
    sent::<MoveOutcome>();
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn every_call_can_run_on_another_thread() {
    fn crosses_threads<T: Send>(_call: &T) {}
    let server = FakeServer::joining(active_view("CATSEXR"));
    let connection = server.connection();
    let session = server.session().await;
    let (secret, invite) = (root(7), invite());

    crosses_threads(&Connection::connect("", ""));
    crosses_threads(&connection.open_game(2));
    crosses_threads(&Session::join(&connection, &secret, &invite, "Asha"));
    crosses_threads(&session.sync());
    crosses_threads(&session.place(&[]));
    crosses_threads(&session.exchange(&[]));
    crosses_threads(&session.pass());
    crosses_threads(&session.resign());
    crosses_threads(&session.set_knock_handle(&[]));
    crosses_threads(&session.fetch_word_list());
    crosses_threads(&session.watch());

    assert_eq!(server.requests.count("MakeMove"), 0, "nothing ran");
}
