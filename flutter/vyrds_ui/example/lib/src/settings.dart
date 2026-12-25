import 'dart:convert';

import 'package:flutter/foundation.dart';

/// Where the game server is and which certificate it must show.
///
/// The app has no server of its own: a person types both, or a scripted run
/// gives both with `--dart-define`.
@immutable
class ServerSettings {
  const ServerSettings({required this.address, required this.certificatePem});

  /// What the address field shows while it is empty.
  static const String addressHint = 'https://host:port';

  static const String _scheme = 'https://';
  static const String _certificateStart = '-----BEGIN CERTIFICATE-----';

  /// `https://host:port`.
  final String address;

  /// The one certificate the app trusts, as PEM text.
  final String certificatePem;

  /// The settings given at build time, or null when either is missing or
  /// the certificate is not base64 of a text.
  ///
  /// `VYRDS_ADDRESS` is the address. `VYRDS_CERT_B64` is the PEM file in
  /// base64, because a PEM text has line ends a command line cannot carry.
  static ServerSettings? fromDefines({
    String address = const String.fromEnvironment('VYRDS_ADDRESS'),
    String certificateBase64 = const String.fromEnvironment('VYRDS_CERT_B64'),
  }) {
    if (address.trim().isEmpty || certificateBase64.trim().isEmpty) {
      return null;
    }
    final String certificatePem;
    try {
      certificatePem = utf8.decode(base64.decode(certificateBase64.trim()));
    } on FormatException {
      return null;
    }
    final settings = ServerSettings(
      address: address.trim(),
      certificatePem: certificatePem,
    );
    return settings.problem == null ? settings : null;
  }

  /// Why these settings cannot be used, or null when they can be tried.
  String? get problem {
    if (address.length <= _scheme.length || !address.startsWith(_scheme)) {
      return 'The address starts with $_scheme and names the server.';
    }
    if (!certificatePem.contains(_certificateStart)) {
      return 'The certificate is a PEM text that starts with '
          '$_certificateStart.';
    }
    return null;
  }

  @override
  bool operator ==(Object other) =>
      other is ServerSettings &&
      other.address == address &&
      other.certificatePem == certificatePem;

  @override
  int get hashCode => Object.hash(address, certificatePem);
}
