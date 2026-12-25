## ADDED Requirements

### Requirement: The message types build without gRPC
The crate `vyrds-proto` SHALL give the messages, the signed bytes, the conversions and the refusal table with no `tonic` in its dependency tree. The generated client and server SHALL be behind the feature `grpc`, which is off by default. The generated code stays one committed file.

#### Scenario: The default tree has no gRPC
- **WHEN** the dependency tree of `vyrds-proto` with its default features is listed, without its dev-dependencies
- **THEN** it names no `tonic`, no TLS library and no `tokio`

#### Scenario: The services are behind the feature
- **WHEN** the committed generated file is read
- **THEN** every generated client module and server module carries `#[cfg(feature = "grpc")]`

### Requirement: A view can be shown without its rack
The proto crate SHALL give a function that returns a `GameView` with its rack removed and every other field unchanged, and a function that says whether the encoded bytes of a view carry a rack. Bytes that are no view MUST be an error, never "no rack".

#### Scenario: The rack is removed and nothing else
- **WHEN** a view of a running game with a rack of seven is given to the first function
- **THEN** the result has no rack tile and equals the view in every other field

#### Scenario: Encoded bytes tell whether they hold a rack
- **WHEN** the bytes of a view with a rack, and of the same view without it, are asked
- **THEN** the answers are true and false

#### Scenario: One tile is a rack
- **WHEN** the bytes of a view whose rack is a single blank are asked
- **THEN** the answer is true

#### Scenario: Bytes that are no view are an error
- **WHEN** bytes that do not decode as a view are asked
- **THEN** the answer is an error

### Requirement: A signed payload is built with any signer
The proto crate SHALL build a `SignedPayload` from a call, a body message and a signing function: it encodes the body, gives the function the bytes to sign for that call, and puts the function's 64 bytes in the payload. The crate MUST hold no key.

#### Scenario: The payload verifies for its call
- **WHEN** a payload is built for `MakeMove` with a function that signs with an Ed25519 key
- **THEN** the signature verifies under that key over the signed bytes of `MakeMove` and the payload, and the payload decodes to the body

### Requirement: The preview of a move has a message
The wire contract SHALL define `MovePreview`: the words a placement would form, its score, whether the words were checked against a word list, and the refusal it would get. No call carries it.

#### Scenario: A preview survives the wire
- **WHEN** a `MovePreview` with two words, a score and the words checked is encoded and decoded
- **THEN** the two are equal
