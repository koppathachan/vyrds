mod support;

use support::fake::{Recording, Requests};
use support::holds;
use support::live::{self, both_see, find_placement, in_time};
use tokio_stream::StreamExt;
use vyrds_client::transport::{LinkError, StatusKind};
use vyrds_client::{
    Connection, Invite, MoveKind, Phase, RefusalReason, RootSecret, Session, SessionError, Snapshot,
};
use vyrds_server::dev_cert;

/// The turns in which a seat places tiles when it finds a word.
const PLACING_TURNS: usize = 6;

/// The previews one search for a placement may spend.
const SEARCH_BUDGET: usize = 20_000;

fn names(snapshot: &Snapshot) -> Vec<Option<&str>> {
    snapshot
        .seats
        .iter()
        .map(|seat| seat.name.as_deref())
        .collect()
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn two_clients_finish_a_game_against_a_server() {
    let server = live::start().await;
    let requests = Requests::default();
    let connect = || Connection::connect(&server.address, &server.certificate_pem);
    let link_a = Recording::around(&in_time(connect()).await.unwrap(), &requests);
    let link_b = Recording::around(&in_time(connect()).await.unwrap(), &requests);
    let root_a = RootSecret::generate().unwrap();
    let root_b = RootSecret::generate().unwrap();

    let invite = in_time(link_a.open_game(2)).await.unwrap();
    let asha = in_time(Session::join(&link_a, &root_a, &invite, "Asha"))
        .await
        .unwrap();
    let alone = asha.snapshot();
    assert_eq!((asha.seat(), alone.phase), (0, Phase::Waiting));
    assert_eq!(names(&alone), [Some("Asha"), None]);
    assert!(alone.rack.is_empty(), "a waiting game shows no rack");
    let early = asha.pass().await.unwrap();
    assert_eq!(
        early.refusal().map(|refusal| refusal.reason),
        Some(RefusalReason::NotStarted)
    );

    let invite_text = invite.to_string();
    let read: Invite = invite_text.parse().unwrap();
    let ben = in_time(Session::join(&link_b, &root_b, &read, "Ben"))
        .await
        .unwrap();
    assert_eq!((ben.seat(), ben.snapshot().phase), (1, Phase::Active));
    assert_eq!(names(&ben.snapshot()), [Some("Asha"), Some("Ben")]);
    let seated = in_time(asha.sync()).await.unwrap();
    assert_eq!(names(&seated), [Some("Asha"), Some("Ben")]);
    assert_eq!(seated.phase, Phase::Active);
    assert_eq!((seated.rack.len(), ben.snapshot().rack.len()), (7, 7));
    assert_eq!(seated.ruleset.rows(), 15);

    let reopened = in_time(Session::join(&link_a, &root_a, &invite, "Another name"))
        .await
        .unwrap();
    assert_eq!(reopened.seat(), 0, "the same root secret resumes its seat");
    assert_eq!(reopened.snapshot(), seated);
    let full = in_time(Session::join(
        &link_b,
        &RootSecret::generate().unwrap(),
        &invite,
        "Cy",
    ))
    .await
    .unwrap_err();
    assert!(
        matches!(
            &full,
            SessionError::Link(link) if link.status() == Some(StatusKind::FailedPrecondition)
        ),
        "{full:?}"
    );

    for session in [&asha, &ben] {
        assert!(!session.has_word_list());
        in_time(session.fetch_word_list()).await.unwrap();
        assert!(session.has_word_list());
    }
    in_time(asha.set_knock_handle(b"a handle only one phone knows"))
        .await
        .unwrap();

    let mut watch_a = asha.watch();
    let mut watch_b = ben.watch();
    let mut watchers = [(&asha, &mut watch_a), (&ben, &mut watch_b)];
    for (session, watch) in watchers.iter_mut() {
        let present = in_time(watch.next()).await.unwrap().unwrap();
        assert_eq!(present, session.snapshot());
    }

    let seats = [&asha, &ben];
    let mut placed = 0;
    for _ in 0..PLACING_TURNS {
        let mover = seats[asha.snapshot().to_move];
        let before = mover.snapshot();
        assert!(before.is_my_turn());
        let outcome = match find_placement(mover, SEARCH_BUDGET) {
            Some((placements, preview)) => {
                assert!(preview.words_checked);
                let outcome = in_time(mover.place(&placements)).await.unwrap();
                assert!(outcome.is_accepted(), "{:?}", outcome.refusal());
                let after = outcome.snapshot();
                let last = after.last_move.as_ref().unwrap();
                assert_eq!((last.seat, last.kind), (mover.seat(), MoveKind::Place));
                assert_eq!(
                    last.score, preview.score,
                    "a preview scores like the server"
                );
                assert_eq!(last.words, preview.words);
                assert_eq!(last.placements, placements);
                let gained = after.seats[mover.seat()].score - before.seats[mover.seat()].score;
                assert_eq!(u32::try_from(gained), Ok(preview.score));
                assert_eq!(after.board.len(), before.board.len() + placements.len());
                placed += 1;
                outcome
            }
            None if before.bag_count >= 7 => {
                in_time(mover.exchange(&before.rack[..1])).await.unwrap()
            }
            None => in_time(mover.pass()).await.unwrap(),
        };
        assert!(outcome.is_accepted(), "{:?}", outcome.refusal());
        assert_eq!(outcome.snapshot().move_number, before.move_number + 1);
        both_see(&mut watchers, &outcome).await;
    }
    assert!(placed >= 1, "no seat found a word in {PLACING_TURNS} turns");

    let mover = seats[asha.snapshot().to_move];
    let waiting = seats[1 - mover.seat()];
    let sent_before = requests.count("MakeMove");
    let out_of_turn = in_time(waiting.place(&[])).await.unwrap();
    assert_eq!(
        out_of_turn.refusal().map(|refusal| refusal.reason),
        Some(RefusalReason::NotYourTurn)
    );
    assert_eq!(requests.count("MakeMove"), sent_before, "nothing was sent");
    let judged = in_time(waiting.pass()).await.unwrap();
    assert_eq!(
        judged.refusal().map(|refusal| refusal.reason),
        Some(RefusalReason::NotYourTurn),
        "the server refuses what the client sends out of turn"
    );
    assert_eq!(requests.count("MakeMove"), sent_before + 1);

    let rack = mover.snapshot().rack;
    let exchanged = in_time(mover.exchange(&rack[..2])).await.unwrap();
    assert!(exchanged.is_accepted(), "{:?}", exchanged.refusal());
    let last = exchanged.snapshot().last_move.clone().unwrap();
    assert_eq!((last.kind, last.exchanged), (MoveKind::Exchange, 2));
    both_see(&mut watchers, &exchanged).await;
    let passed = in_time(waiting.pass()).await.unwrap();
    assert!(passed.is_accepted(), "{:?}", passed.refusal());
    both_see(&mut watchers, &passed).await;

    let resigned = in_time(ben.resign()).await.unwrap();
    assert!(resigned.is_accepted(), "{:?}", resigned.refusal());
    both_see(&mut watchers, &resigned).await;
    let (end_a, end_b) = (asha.snapshot(), ben.snapshot());
    assert_eq!((end_a.phase, end_b.phase), (Phase::Ended, Phase::Ended));
    let result = end_a.result.clone().expect("an ended game has a result");
    assert_eq!(end_b.result.as_ref(), Some(&result));
    assert_eq!(result.final_scores.len(), 2);
    assert_eq!((result.resigned, result.went_out), (Some(1), None));
    assert_eq!(result.winners, [0]);
    assert_eq!(in_time(asha.sync()).await.unwrap().result, Some(result));
    for (_, watch) in watchers.iter_mut() {
        assert!(in_time(watch.next()).await.is_none(), "the watch has ended");
    }
    let too_late = in_time(asha.pass()).await.unwrap();
    assert_eq!(
        too_late.refusal().map(|refusal| refusal.reason),
        Some(RefusalReason::GameOver)
    );

    let sent = requests.all();
    for call in [
        "CreateGame",
        "JoinGame",
        "SyncGame",
        "WatchGame",
        "MakeMove",
        "SetKnockHandle",
        "GetWordList",
    ] {
        assert!(sent.iter().any(|request| request.call == call), "{call}");
    }
    for request in &sent {
        for (what, secret) in [
            ("the root secret of seat 0", &root_a.to_bytes()[..]),
            ("the root secret of seat 1", &root_b.to_bytes()[..]),
            ("the name key", &invite.name_key[..]),
            ("a name", b"Asha"),
            ("a name", b"Ben"),
        ] {
            assert!(
                !holds(&request.bytes, secret),
                "a {} request holds {what}",
                request.call
            );
        }
    }
    let joins = requests.of("JoinGame");
    assert!(
        joins.iter().all(|join| holds(join, &invite.join_secret)),
        "the search finds what is sent"
    );

    let stranger = dev_cert::generate(&[]).unwrap();
    let untrusted = in_time(Connection::connect(
        &server.address,
        &stranger.certificate_pem,
    ))
    .await;
    assert!(
        matches!(untrusted, Err(LinkError::Connect { .. })),
        "a server with another certificate was trusted: {untrusted:?}"
    );

    in_time(server.running.stop()).await.unwrap();
    let gone = in_time(asha.sync()).await;
    assert!(matches!(gone, Err(SessionError::Link(_))), "{gone:?}");
    let closed = in_time(connect()).await;
    assert!(
        matches!(closed, Err(LinkError::Connect { .. })),
        "{closed:?}"
    );
}
