use tonic::{Code, Status};
use vyrds_client::transport::{LinkError, StatusKind, TlsTransport};
use vyrds_client::{Connection, SessionError};

const NOT_A_CERTIFICATE: &str = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn an_address_without_tls_is_refused_before_anything_is_sent() {
    for address in [
        "http://127.0.0.1:1",
        "127.0.0.1:1",
        "grpc://localhost:1",
        "",
    ] {
        let refused = Connection::connect(address, NOT_A_CERTIFICATE)
            .await
            .unwrap_err();

        assert!(
            matches!(&refused, LinkError::NotHttps { address: named } if named == address),
            "{refused:?}"
        );
        assert_eq!(refused.status(), None);
    }
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[tokio::test]
async fn an_address_that_is_no_address_is_refused() {
    let refused = TlsTransport::connect("https://not an address", NOT_A_CERTIFICATE)
        .await
        .unwrap_err();

    assert!(matches!(refused, LinkError::Address { .. }), "{refused:?}");
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[test]
fn a_status_of_the_server_is_an_error_of_the_link_with_its_kind() {
    let cases = [
        (Code::InvalidArgument, StatusKind::InvalidArgument),
        (Code::NotFound, StatusKind::NotFound),
        (Code::Unauthenticated, StatusKind::Unauthenticated),
        (Code::PermissionDenied, StatusKind::PermissionDenied),
        (Code::FailedPrecondition, StatusKind::FailedPrecondition),
        (Code::ResourceExhausted, StatusKind::ResourceExhausted),
        (Code::Unavailable, StatusKind::Unavailable),
        (Code::DeadlineExceeded, StatusKind::DeadlineExceeded),
        (Code::Internal, StatusKind::Internal),
        (Code::Unknown, StatusKind::Other),
        (Code::Cancelled, StatusKind::Other),
    ];

    for (code, kind) in cases {
        let error = LinkError::from(Status::new(code, "the server holds no such game"));

        assert_eq!(error.status(), Some(kind), "{code:?}");
        assert!(
            error.to_string().contains("the server holds no such game"),
            "{error}"
        );
        assert!(error.to_string().contains(&kind.to_string()), "{error}");
        assert!(matches!(
            SessionError::from(error),
            SessionError::Link(LinkError::Status { .. })
        ));
    }
}
