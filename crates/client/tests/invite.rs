use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use vyrds_client::invite::{INVITE_LEN, Invite, InviteError, PREFIX};

fn invite() -> Invite {
    Invite {
        game_id: [0x00; 16],
        join_secret: [0xFB; 32],
        name_key: [0xFF; 32],
    }
}

// spec: game-client/an-invite-carries-the-game-id-the-join-secret-and-a-name-key
#[test]
fn an_invite_reads_back() {
    let invite = Invite {
        game_id: *b"sixteen bytes id",
        join_secret: [0x5A; 32],
        name_key: [0xC3; 32],
    };

    let text = invite.to_string();

    assert_eq!(text.parse::<Invite>(), Ok(invite.clone()));
    assert_eq!(format!("  {text}\n").parse::<Invite>(), Ok(invite));
}

// spec: game-client/an-invite-carries-the-game-id-the-join-secret-and-a-name-key
#[test]
fn the_text_is_the_prefix_and_eighty_bytes_in_url_safe_base64() {
    let text = invite().to_string();

    let encoded = text.strip_prefix("vyrds1.").unwrap();
    assert_eq!((PREFIX, INVITE_LEN), ("vyrds1.", 80));
    assert_eq!(encoded.len(), 107);
    assert!(!encoded.contains(['+', '/', '=']), "{encoded}");
    assert!(encoded.contains(['-', '_']), "{encoded}");
    let bytes = URL_SAFE_NO_PAD.decode(encoded).unwrap();
    assert_eq!(bytes.len(), 80);
    assert_eq!(bytes[..16], [0x00; 16]);
    assert_eq!(bytes[16..48], [0xFB; 32]);
    assert_eq!(bytes[48..], [0xFF; 32]);
}

// spec: game-client/an-invite-carries-the-game-id-the-join-secret-and-a-name-key
#[test]
fn a_malformed_invite_is_refused() {
    let text = invite().to_string();
    let encoded = text.strip_prefix(PREFIX).unwrap();
    let with = |bytes: usize| format!("{PREFIX}{}", URL_SAFE_NO_PAD.encode(vec![7u8; bytes]));

    let refused = |text: &str| text.parse::<Invite>().unwrap_err();

    assert_eq!(refused(encoded), InviteError::Prefix);
    assert_eq!(refused(&format!("vyrds2.{encoded}")), InviteError::Prefix);
    assert_eq!(refused(&text.to_uppercase()), InviteError::Prefix);
    assert_eq!(refused(""), InviteError::Prefix);
    assert_eq!(refused(&text.replacen('-', "*", 1)), InviteError::NotBase64);
    assert_eq!(refused(&text.replacen('-', "+", 1)), InviteError::NotBase64);
    assert_eq!(refused(&format!("{text}=")), InviteError::NotBase64);
    assert_eq!(refused(&with(79)), InviteError::Length { bytes: 79 });
    assert_eq!(refused(&with(81)), InviteError::Length { bytes: 81 });
    assert_eq!(refused(PREFIX), InviteError::Length { bytes: 0 });

    let reasons = [
        InviteError::Prefix.to_string(),
        InviteError::NotBase64.to_string(),
        InviteError::Length { bytes: 79 }.to_string(),
    ];
    assert_ne!(reasons[0], reasons[1]);
    assert_ne!(reasons[1], reasons[2]);
    assert_ne!(reasons[0], reasons[2]);
    assert!(reasons[2].contains("79"), "{}", reasons[2]);
}

// spec: game-client/an-invite-carries-the-game-id-the-join-secret-and-a-name-key
#[test]
fn an_invite_is_never_printed_with_its_secrets() {
    let invite = Invite {
        game_id: [0x11; 16],
        join_secret: [0xAB; 32],
        name_key: [0xCD; 32],
    };

    let printed = format!("{invite:?}").to_lowercase();

    for secret in ["ab", "cd", "171", "205"] {
        assert!(!printed.contains(secret), "{printed}");
    }
}
