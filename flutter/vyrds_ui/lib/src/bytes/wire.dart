import 'dart:convert';
import 'dart:typed_data';

/// One field of an encoded protobuf message: its number and either a number
/// or a run of bytes. Bytes from outside are untrusted: every reading that
/// does not fit throws a [FormatException].
class WireField {
  const WireField._(this.number, this._value, this._bytes);

  final int number;
  final int? _value;
  final Uint8List? _bytes;

  /// The field as an unsigned number of at most 32 bits.
  int get uint32 {
    final value = _value;
    if (value == null) throw FormatException('field $number is not a number');
    return value;
  }

  /// The field as a signed number of 32 bits.
  int get int32 => uint32.toSigned(32);

  bool get boolean => uint32 != 0;

  /// The field as a run of bytes: a nested message, a text or plain bytes.
  Uint8List get bytes {
    final bytes = _bytes;
    if (bytes == null) throw FormatException('field $number is not bytes');
    return bytes;
  }

  String get text => utf8.decode(bytes);

  /// The numbers of a repeated number field, which may come one by one or
  /// packed into one run of bytes.
  List<int> get uint32s {
    final value = _value;
    if (value != null) return [value];
    final reader = _Reader(bytes);
    final values = <int>[];
    while (!reader.done) {
      values.add(reader.varint());
    }
    return values;
  }

  List<int> get int32s => [for (final value in uint32s) value.toSigned(32)];
}

/// Every field of the encoded message [bytes], in the order it holds them.
List<WireField> readFields(Uint8List bytes) {
  final reader = _Reader(bytes);
  final fields = <WireField>[];
  while (!reader.done) {
    final tag = reader.varint();
    final number = tag >>> 3;
    if (number == 0) throw const FormatException('a field has the number 0');
    switch (tag & 7) {
      case 0:
        fields.add(WireField._(number, reader.varint(), null));
      case 1:
        reader.skip(8);
      case 2:
        fields.add(WireField._(number, null, reader.take(reader.varint())));
      case 5:
        reader.skip(4);
      default:
        throw FormatException('field $number has an unknown wire type');
    }
  }
  return fields;
}

class _Reader {
  _Reader(this._bytes);

  final Uint8List _bytes;
  int _at = 0;

  bool get done => _at >= _bytes.length;

  /// The low 32 bits of the next varint. A varint is at most ten bytes.
  int varint() {
    var low = 0;
    for (var index = 0; index < 10; index++) {
      if (_at >= _bytes.length) {
        throw const FormatException('the bytes end inside a number');
      }
      final byte = _bytes[_at++];
      final shift = 7 * index;
      if (shift < 32) low |= (byte & 0x7f) << shift;
      if (byte < 0x80) return low.toUnsigned(32);
    }
    throw const FormatException('a number is longer than ten bytes');
  }

  Uint8List take(int length) {
    if (length > _bytes.length - _at) {
      throw const FormatException('the bytes end inside a field');
    }
    final start = _at;
    _at += length;
    return Uint8List.sublistView(_bytes, start, _at);
  }

  void skip(int length) => take(length);
}

/// Writes one message the way the Rust code does: fields in the order they
/// are given, a number of zero, a false and an empty text left out, a nested
/// message always written.
class WireWriter {
  final BytesBuilder _out = BytesBuilder(copy: false);

  void uint32(int field, int value) {
    if (value < 0 || value > 0xffffffff) {
      throw ArgumentError.value(
        value,
        'value',
        'not an unsigned 32-bit number',
      );
    }
    if (value == 0) return;
    _varint(field << 3);
    _varint(value);
  }

  void boolean(int field, {required bool value}) =>
      uint32(field, value ? 1 : 0);

  void text(int field, String value) {
    if (value.isEmpty) return;
    message(field, utf8.encode(value));
  }

  void message(int field, Uint8List body) {
    _varint(field << 3 | 2);
    _varint(body.length);
    _out.add(body);
  }

  Uint8List done() => _out.takeBytes();

  void _varint(int value) {
    var rest = value;
    while (rest >= 0x80) {
      _out.addByte(rest & 0x7f | 0x80);
      rest >>>= 7;
    }
    _out.addByte(rest);
  }
}
