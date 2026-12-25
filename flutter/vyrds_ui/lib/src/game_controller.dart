import 'dart:async';
import 'dart:math';

import 'package:flutter/foundation.dart';

import 'models/game_backend.dart';
import 'models/moves.dart';
import 'models/preview.dart';
import 'models/refusal.dart';
import 'models/snapshot.dart';
import 'models/tiles.dart';

/// A tile of the rack as the screen holds it. The [id] stays the same while
/// the tile moves between the rack and the board.
@immutable
class HeldTile {
  const HeldTile(this.id, this.tile);

  final int id;
  final RackTile tile;
}

/// A rack tile that waits on a board cell and is not played yet.
@immutable
class WaitingTile {
  const WaitingTile({
    required this.id,
    required this.row,
    required this.col,
    required this.letter,
    required this.isBlank,
  });

  final int id;
  final int row;
  final int col;

  /// The letter the tile shows; for a blank, the letter chosen for it.
  final String letter;
  final bool isBlank;

  TilePlacement get placement =>
      TilePlacement(row: row, col: col, letter: letter, isBlank: isBlank);
}

/// The state of the game screen: the last snapshot, the rack in its order on
/// screen, the tiles that wait on the board, the preview of the waiting move
/// and the answer to the last move sent.
class GameController extends ChangeNotifier {
  GameController(
    this.backend, {
    Random? random,
    this.previewDelay = const Duration(milliseconds: 120),
  }) : _random = random ?? Random() {
    _subscription = backend.snapshots.listen(_onSnapshot);
  }

  final GameBackend backend;

  /// How long the waiting tiles must stay unchanged before a preview is asked.
  final Duration previewDelay;

  final Random _random;
  late final StreamSubscription<GameSnapshot> _subscription;

  GameSnapshot? _snapshot;
  Map<(int, int), BoardTile> _played = const {};
  Set<(int, int)> _lastMoveCells = const {};
  List<HeldTile> _held = [];
  Map<int, WaitingTile> _waiting = {};
  int _nextId = 0;

  Timer? _previewTimer;
  int _previewGeneration = 0;
  bool _previewPending = false;
  MovePreview? _preview;

  bool _busy = false;
  MoveRefusal? _refusal;
  bool _disposed = false;

  GameSnapshot? get snapshot => _snapshot;

  /// The rack in its order on screen. A tile that waits on the board keeps
  /// its place; [isWaiting] tells the two apart.
  List<HeldTile> get rack => List.unmodifiable(_held);

  /// The waiting tiles, top row first, then left to right.
  List<WaitingTile> get waiting => _waiting.values.toList()
    ..sort(
      (a, b) =>
          a.row != b.row ? a.row.compareTo(b.row) : a.col.compareTo(b.col),
    );

  /// The waiting tiles as the move they would make.
  List<TilePlacement> get placements => [
    for (final tile in waiting) tile.placement,
  ];

  bool get hasWaiting => _waiting.isNotEmpty;

  /// The number of tiles the rack shows: those that do not wait on the board.
  int get tilesInRack => _held.length - _waiting.length;

  bool isWaiting(int tileId) => _waiting.containsKey(tileId);

  BoardTile? playedAt(int row, int col) => _played[(row, col)];

  WaitingTile? waitingAt(int row, int col) {
    for (final tile in _waiting.values) {
      if (tile.row == row && tile.col == col) return tile;
    }
    return null;
  }

  bool isLastMoveCell(int row, int col) => _lastMoveCells.contains((row, col));

  bool get isActive => _snapshot?.phase == GamePhase.active;

  /// The game is shown to someone who holds no seat.
  bool get isWatching => _snapshot?.watching ?? false;

  /// A move is being sent and has no answer yet.
  bool get busy => _busy;

  /// This seat may arrange tiles and send a move now.
  bool get canMove => !_busy && (_snapshot?.isMyTurn ?? false);

  bool get previewPending => _previewPending;

  /// The preview of the waiting tiles, once it has come.
  MovePreview? get preview => _preview;

  /// Why the last move sent was refused. Cleared when the waiting tiles
  /// change, when a move is sent and when the game changes.
  MoveRefusal? get refusal => _refusal;

  bool get canPlay =>
      canMove &&
      _waiting.isNotEmpty &&
      !_previewPending &&
      _preview?.refusal == null;

  bool get canRecall => !_busy && _waiting.isNotEmpty;

  bool get canShuffle => isActive && tilesInRack > 1;

  bool get canExchange => canMove && _held.isNotEmpty;

  bool get canPass => canMove;

  bool get canResign => isActive && !_busy && !isWatching;

  /// True when the tile [tileId] must be given a letter before it can go to
  /// the board: a blank that is still in the rack.
  bool needsLetter(int tileId) {
    final held = _heldById(tileId);
    return held != null && held.tile.isBlank && !_waiting.containsKey(tileId);
  }

  /// True when the tile [tileId] may be dropped on the cell: the seat may
  /// move, the tile is its own, and the cell holds no tile, played or waiting.
  bool canDropOn(int tileId, int row, int col) {
    final snapshot = _snapshot;
    return snapshot != null &&
        canMove &&
        _heldById(tileId) != null &&
        snapshot.ruleset.contains(row, col) &&
        !_played.containsKey((row, col)) &&
        waitingAt(row, col) == null;
  }

  /// Puts the tile [tileId] on the cell, from the rack or from another cell.
  /// A blank from the rack needs the [letter] it stands for. Returns false,
  /// and changes nothing, when the tile cannot go there.
  bool place(int tileId, int row, int col, {String? letter}) {
    if (!canDropOn(tileId, row, col)) return false;
    final held = _heldById(tileId)!;
    final current = _waiting[tileId];
    final String face;
    if (current != null) {
      face = current.letter;
    } else if (held.tile.isBlank) {
      if (letter == null || _snapshot!.ruleset.pointsOf(letter) == null) {
        return false;
      }
      face = letter;
    } else {
      face = held.tile.letter!;
    }
    _waiting[tileId] = WaitingTile(
      id: tileId,
      row: row,
      col: col,
      letter: face,
      isBlank: held.tile.isBlank,
    );
    _waitingChanged();
    return true;
  }

  /// Takes a waiting tile back to its place in the rack.
  bool returnToRack(int tileId) {
    if (_busy || _waiting.remove(tileId) == null) return false;
    _waitingChanged();
    return true;
  }

  /// Takes every waiting tile back to the rack.
  void recall() {
    if (!canRecall) return;
    _waiting.clear();
    _waitingChanged();
  }

  /// Reorders the rack on screen. The backend is not told.
  void shuffle() {
    if (!canShuffle) return;
    final before = _shownIds();
    _held.shuffle(_random);
    if (listEquals(before, _shownIds())) {
      final first = _held.indexWhere((held) => held.id == before[0]);
      final second = _held.indexWhere((held) => held.id == before[1]);
      final moved = _held[first];
      _held[first] = _held[second];
      _held[second] = moved;
    }
    notifyListeners();
  }

  /// Sends the waiting tiles. An accepted move clears them; a refused move
  /// leaves them and sets [refusal].
  Future<void> play() async {
    if (!canPlay) return;
    final sent = _waiting.values.toList();
    final accepted = await _send(() => backend.place(placements));
    if (!accepted) return;
    for (final tile in sent) {
      if (identical(_waiting[tile.id], tile)) {
        _waiting.remove(tile.id);
        _held.removeWhere((held) => held.id == tile.id);
      }
    }
    _waitingChanged();
  }

  /// Sends an exchange of the rack tiles [tileIds].
  Future<void> exchange(List<int> tileIds) async {
    final tiles = [
      for (final held in _held)
        if (tileIds.contains(held.id)) held.tile,
    ];
    if (!canExchange || tiles.isEmpty) return;
    await _sendAndRecall(() => backend.exchange(tiles));
  }

  Future<void> pass() async {
    if (!canPass) return;
    await _sendAndRecall(backend.pass);
  }

  Future<void> resign() async {
    if (!canResign) return;
    await _sendAndRecall(backend.resign);
  }

  @override
  void dispose() {
    _disposed = true;
    _previewTimer?.cancel();
    unawaited(_subscription.cancel());
    super.dispose();
  }

  List<int> _shownIds() => [
    for (final held in _held)
      if (!_waiting.containsKey(held.id)) held.id,
  ];

  HeldTile? _heldById(int tileId) {
    for (final held in _held) {
      if (held.id == tileId) return held;
    }
    return null;
  }

  void _onSnapshot(GameSnapshot next) {
    if (next == _snapshot) return;
    _snapshot = next;
    _played = {for (final tile in next.board) (tile.row, tile.col): tile};
    final last = next.lastMove;
    _lastMoveCells = {
      if (last != null && last.kind == MoveKind.place)
        for (final placement in last.placements) (placement.row, placement.col),
    };
    _reconcile(next);
    _waitingChanged();
  }

  /// Fits the rack on screen to the rack of [next]. A waiting tile stays on
  /// its cell when the seat may still move, the cell is still empty and the
  /// tile is still in the rack. Tiles that stay keep their place; new tiles
  /// take the places of those that left.
  void _reconcile(GameSnapshot next) {
    final remaining = [for (final tile in next.rack) tile.letter];
    bool take(String? letter) {
      final index = remaining.indexOf(letter);
      if (index < 0) return false;
      remaining.removeAt(index);
      return true;
    }

    final stillWaiting = <int, WaitingTile>{};
    if (next.isMyTurn) {
      for (final tile in _waiting.values) {
        final cellFree =
            next.ruleset.contains(tile.row, tile.col) &&
            !_played.containsKey((tile.row, tile.col));
        if (cellFree && take(tile.isBlank ? null : tile.letter)) {
          stillWaiting[tile.id] = tile;
        }
      }
    }

    final places = <HeldTile?>[
      for (final held in _held)
        stillWaiting.containsKey(held.id) || take(held.tile.letter)
            ? held
            : null,
    ];
    final drawn = [
      for (final letter in remaining)
        HeldTile(_nextId++, RackTile(letter: letter)),
    ];
    var used = 0;
    _held = [
      for (final place in places)
        if (place != null) place else if (used < drawn.length) drawn[used++],
      ...drawn.skip(used),
    ];
    _waiting = stillWaiting;
  }

  void _waitingChanged() {
    _refusal = null;
    _preview = null;
    _previewGeneration++;
    _previewTimer?.cancel();
    _previewPending = _waiting.isNotEmpty;
    if (_previewPending) {
      _previewTimer = Timer(previewDelay, _askPreview);
    }
    notifyListeners();
  }

  Future<void> _askPreview() async {
    final generation = _previewGeneration;
    MovePreview? preview;
    try {
      preview = await backend.preview(placements);
    } on Exception {
      preview = null;
    }
    if (_disposed || generation != _previewGeneration) return;
    _preview = preview;
    _previewPending = false;
    notifyListeners();
  }

  Future<bool> _send(Future<MoveResult> Function() move) async {
    _busy = true;
    _refusal = null;
    notifyListeners();
    MoveResult result;
    try {
      result = await move();
    } on Exception {
      result = const MoveResult(
        refusal: MoveRefusal(reason: MoveRefusalReason.unknown),
      );
    }
    if (_disposed) return false;
    _busy = false;
    _refusal = result.refusal;
    notifyListeners();
    return result.accepted;
  }

  Future<void> _sendAndRecall(Future<MoveResult> Function() move) async {
    final accepted = await _send(move);
    if (accepted && _waiting.isNotEmpty) {
      _waiting.clear();
      _waitingChanged();
    }
  }
}
