import 'dart:async';
import 'dart:typed_data';

import 'package:vyrds_ui/vyrds_ui.dart';

import 'wire_builders.dart';

/// A channel written for tests: it gives the bytes a test sends, records
/// what it is sent, and answers with what the test scripted.
class FakeChannel implements GameChannel {
  FakeChannel({Uint8List? ruleset, this.current})
    : rulesetBytesHeld = ruleset ?? rulesetBytes();

  Uint8List rulesetBytesHeld;

  /// The view a new listener gets first.
  Uint8List? current;

  final StreamController<Uint8List> _later = StreamController.broadcast(
    sync: true,
  );

  final List<({Uint8List move, int moveNumber})> sent = [];
  final List<Uint8List> previewed = [];

  Uint8List? sendAnswer;
  Object? sendError;
  Uint8List? previewAnswer;
  Object? previewError;

  /// Makes [view] the current one and gives it to every listener.
  void give(Uint8List view) {
    current = view;
    _later.add(view);
  }

  @override
  Future<Uint8List> get ruleset async => rulesetBytesHeld;

  @override
  Stream<Uint8List> get views => Stream.multi((listener) {
    final first = current;
    if (first != null) listener.add(first);
    final subscription = _later.stream.listen(listener.addSync);
    listener.onCancel = subscription.cancel;
  });

  @override
  Future<Uint8List?> send(Uint8List move, int moveNumber) async {
    sent.add((move: move, moveNumber: moveNumber));
    final error = sendError;
    if (error != null) throw error;
    return sendAnswer;
  }

  @override
  Future<Uint8List?> preview(Uint8List move) async {
    previewed.add(move);
    final error = previewError;
    if (error != null) throw error;
    return previewAnswer;
  }
}
