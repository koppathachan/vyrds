mod support;

use prost::Message;
use support::live::{
    client, exchange_of, in_time, listen_for_knocks, play, seat_two, settings_in, sync,
};
use support::{PATIENCE, state, wire_move, words, work_folder};
use tokio::net::TcpListener;
use tonic::transport::{Endpoint, Identity};
use vyrds_lexicon::ListId;
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_client::GameServiceClient;
use vyrds_rules::Move;
use vyrds_server::KnockSettings;
use vyrds_server::knock::{GrpcKnock, KnockTarget};

// spec: server-config/the-server-speaks-only-tls
#[tokio::test]
async fn two_seats_finish_a_game_over_tls_while_one_watches() {
    let folder = work_folder();
    let settings = settings_in(folder.path());
    let running = vyrds_server::start(settings.clone(), None).await.unwrap();
    let address = running.address();
    assert_ne!(address.port(), 0);
    let mut seat_0 = client(address, &settings).await;
    let mut seat_1 = client(address, &settings).await;

    let table = seat_two(&mut seat_0).await;
    let first_view = table.joined[0].view.clone().unwrap();
    assert_eq!(first_view.rack.len(), 0, "a waiting game shows no rack");
    let watch = v1::WatchGameRequest {
        signed: Some(table.players[1].watch(&table.game_id, 1)),
    };
    let mut watched = in_time(seat_1.watch_game(watch))
        .await
        .unwrap()
        .into_inner();
    let present = in_time(watched.message()).await.unwrap().unwrap();
    assert_eq!(present.view, table.joined[1].view);

    let dealt = sync(&mut seat_0, &table, 0).await.view.unwrap();
    assert_eq!(dealt.rack.len(), 7);
    let mut last = play(&mut seat_0, &table, 0, 0, exchange_of(&dealt, 2)).await;
    let mut seen = vec![in_time(watched.message()).await.unwrap().unwrap()];
    for (move_number, seat) in [(1, 1), (2, 0), (3, 1), (4, 0)] {
        let client = if seat == 0 { &mut seat_0 } else { &mut seat_1 };
        last = play(client, &table, seat, move_number, wire_move(&Move::Pass)).await;
        seen.push(in_time(watched.message()).await.unwrap().unwrap());
    }

    assert_eq!(state(&last), v1::GameState::Ended);
    let result = last.result.clone().unwrap();
    assert_eq!(result.final_scores.len(), 2);
    assert!(result.final_scores.iter().all(|score| *score < 0));
    assert_eq!((result.went_out, result.resigned), (None, None));
    let moves: Vec<u32> = seen
        .iter()
        .map(|sent| sent.view.as_ref().unwrap().move_number)
        .collect();
    assert_eq!(moves, [1, 2, 3, 4, 5]);
    let final_view = seen.last().unwrap().view.clone().unwrap();
    assert_eq!(state(&final_view), v1::GameState::Ended);
    assert_eq!(final_view.result, Some(result));
    assert_eq!(final_view.seat, 1);
    assert_eq!(in_time(watched.message()).await.unwrap(), None);
    assert_eq!(sync(&mut seat_1, &table, 1).await.view, Some(final_view));

    let pinned = last.word_list.clone().unwrap();
    let list = in_time(seat_0.get_word_list(v1::GetWordListRequest {
        id: Some(pinned.clone()),
    }))
    .await
    .unwrap()
    .into_inner();
    let id = ListId::try_from(&pinned).unwrap();
    assert!(vyrds_lexicon::WordList::from_bytes_pinned(&list.file, &id).is_ok());

    let plaintext = async {
        let channel = Endpoint::from_shared(format!("http://{address}"))
            .unwrap()
            .connect_timeout(PATIENCE)
            .timeout(PATIENCE)
            .connect()
            .await
            .map_err(|error| error.to_string())?;
        GameServiceClient::new(channel)
            .create_game(v1::CreateGameRequest { players: 2 })
            .await
            .map_err(|status| status.to_string())
    };
    let served = in_time(plaintext).await;
    assert!(served.is_err(), "a client without TLS was served");

    running.stop().await.unwrap();
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[tokio::test]
async fn a_restart_changes_nothing() {
    let folder = work_folder();
    let mut settings = settings_in(folder.path());
    let running = vyrds_server::start(settings.clone(), None).await.unwrap();
    let mut before_stop = client(running.address(), &settings).await;
    let table = seat_two(&mut before_stop).await;
    let dealt = sync(&mut before_stop, &table, 0).await.view.unwrap();
    play(&mut before_stop, &table, 0, 0, exchange_of(&dealt, 3)).await;
    play(&mut before_stop, &table, 1, 1, wire_move(&Move::Pass)).await;
    play(&mut before_stop, &table, 0, 2, wire_move(&Move::Pass)).await;
    let views_before = [
        sync(&mut before_stop, &table, 0).await,
        sync(&mut before_stop, &table, 1).await,
    ];
    let version_1 = views_before[0].view.as_ref().unwrap().word_list.clone();
    let watch = v1::WatchGameRequest {
        signed: Some(table.players[0].watch(&table.game_id, 0)),
    };
    let mut watched = in_time(before_stop.watch_game(watch))
        .await
        .unwrap()
        .into_inner();
    in_time(watched.message()).await.unwrap().unwrap();

    running.stop().await.unwrap();

    assert!(in_time(watched.message()).await.is_err());
    let version_2 = words(2, &["AA", "AB"]);
    let newer = folder.path().join("words-2.vwl");
    std::fs::write(&newer, version_2.as_bytes()).unwrap();
    settings.word_lists.push(newer);
    let running = vyrds_server::start(settings.clone(), None).await.unwrap();
    let mut after_start = client(running.address(), &settings).await;

    for seat in [0, 1] {
        assert_eq!(
            sync(&mut after_start, &table, seat).await,
            views_before[seat],
            "seat {seat}"
        );
    }
    let on = play(&mut after_start, &table, 1, 3, wire_move(&Move::Pass)).await;
    assert_eq!(on.move_number, 4);
    assert_eq!(on.to_move, 0);
    assert_eq!(state(&on), v1::GameState::Active);
    assert_eq!(on.word_list, version_1);
    let new_table = seat_two(&mut after_start).await;
    assert_eq!(
        new_table.joined[1].view.as_ref().unwrap().word_list,
        Some(v1::WordListId::from(version_2.id()))
    );
    assert_ne!(
        new_table.joined[1].view.as_ref().unwrap().word_list,
        version_1
    );

    running.stop().await.unwrap();
}

// spec: turn-knock/the-knock-target-is-a-configured-call
#[tokio::test]
async fn the_real_target_reaches_a_listener() {
    let folder = work_folder();
    let mut settings = settings_in(folder.path());
    let knock_tls = vyrds_server::dev_cert::write(&folder.path().join("knock-tls"), &[]).unwrap();
    let identity = Identity::from_pem(
        std::fs::read(&knock_tls.certificate).unwrap(),
        std::fs::read(&knock_tls.private_key).unwrap(),
    );
    let (port, mut hearing, stop_listening) = listen_for_knocks(Some(identity)).await;
    settings.knock = Some(KnockSettings {
        address: format!("https://127.0.0.1:{port}"),
        ca_certificate: Some(knock_tls.certificate),
    });
    let running = vyrds_server::start(settings.clone(), None).await.unwrap();
    let mut client = client(running.address(), &settings).await;
    let table = seat_two(&mut client).await;
    let handles = [b"the handle of seat 0".to_vec(), vec![0x00, 0xFF, 0x80]];
    for (seat, handle) in handles.iter().enumerate() {
        let request = v1::SetKnockHandleRequest {
            signed: Some(table.players[seat].knock_handle(&table.game_id, seat, handle)),
        };
        in_time(client.set_knock_handle(request)).await.unwrap();
    }

    play(&mut client, &table, 0, 0, wire_move(&Move::Pass)).await;

    let heard = in_time(hearing.recv()).await.unwrap();
    assert_eq!(heard.handle, handles[1]);
    assert_eq!(
        heard.encode_to_vec(),
        [&[0x0A, 3][..], &handles[1]].concat()
    );

    play(&mut client, &table, 1, 1, wire_move(&Move::Pass)).await;
    let heard = in_time(hearing.recv()).await.unwrap();
    assert_eq!(heard.handle, handles[0], "seat 1 was knocked twice");

    running.stop().await.unwrap();
    let _ = stop_listening.send(());

    let (port, mut hearing, stop_listening) = listen_for_knocks(None).await;
    let same_machine = GrpcKnock::new(&format!("http://127.0.0.1:{port}"), None).unwrap();
    in_time(same_machine.knock(b"over a plain link"))
        .await
        .unwrap();
    assert_eq!(
        in_time(hearing.recv()).await.unwrap().handle,
        b"over a plain link"
    );
    let _ = stop_listening.send(());

    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let no_one = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    let to_no_one = GrpcKnock::new(&no_one, None).unwrap();
    assert!(in_time(to_no_one.knock(b"to no one")).await.is_err());
}
