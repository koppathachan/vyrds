mod support;

use std::path::Path;

use support::{Player, all_a_ruleset, all_a_words, library};
use vyrds_proto::v1;
use vyrds_rules::Move;

// spec: game-referee/the-server-judges-with-the-referee-crate
#[test]
fn the_servers_referee_is_the_crate() {
    let library = library([all_a_words()]);
    let ruleset = vyrds_referee::ruleset_message(&all_a_ruleset()).unwrap();
    let drawn = vyrds_referee::OpeningBytes {
        game_id: [0xC3; 16],
        join_secret: [0x7D; 32],
        seed: [5; 32],
    };
    let opened = vyrds_referee::open(
        2,
        0,
        u64::MAX,
        &drawn,
        vyrds_referee::sha256(&ruleset),
        all_a_words().id(),
    )
    .unwrap();
    let mut stored: vyrds_referee::StoredGame = vyrds_referee::StoredGame {
        record: opened.record,
        ruleset,
    };
    let players = [Player::numbered(1), Player::numbered(2)];

    for player in &players {
        let request = vyrds_server::referee::read_join(Some(
            &player.join(&drawn.game_id, &drawn.join_secret),
        ))
        .unwrap();
        let decision: vyrds_referee::Decision<v1::JoinGameResponse> =
            vyrds_server::referee::join(Some(stored.clone()), &library, &request).unwrap();
        decision.change.unwrap().apply_to(&mut stored.record);
    }
    let request = vyrds_server::referee::read_seat_request::<v1::MakeMoveBody>(Some(
        &players[0].make_move(&drawn.game_id, 0, 0, &Move::Pass),
    ))
    .unwrap();
    let judged = vyrds_server::referee::make_move(Some(stored.clone()), &library, &request);

    let decision = judged.unwrap();
    assert_eq!(decision.answer.refusal, None);
    assert!(matches!(
        decision.change,
        Some(vyrds_referee::Change::AppendMove {
            number: 0,
            seat: 0,
            ..
        })
    ));
    let view = vyrds_server::referee::view(Some(stored), &library, 1).unwrap();
    assert_eq!(view.seat, 1);
    let error: vyrds_server::referee::RefereeError = vyrds_referee::RefereeError::NoSuchGame;
    assert_eq!(
        vyrds_server::referee::view(None, &library, 0).unwrap_err(),
        error
    );
}

// spec: game-referee/the-server-judges-with-the-referee-crate
#[test]
fn the_server_holds_no_referee_sources() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    assert!(
        sources.join("lib.rs").is_file(),
        "the sources were not found"
    );
    assert!(!sources.join("referee").exists());
    assert!(!sources.join("referee.rs").exists());
    let mut folders = vec![sources];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            seen += 1;
            let source = std::fs::read_to_string(&path).unwrap();
            assert!(
                !source.contains("mod referee"),
                "{} declares a referee module",
                path.display()
            );
        }
    }
    assert!(seen > 10, "only {seen} source files were scanned");
}
