import 'package:flutter/widgets.dart';

import 'src/app.dart';
import 'src/bridge/rust_bridge.dart';
import 'src/rust/frb_generated.dart';
import 'src/settings.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  runApp(
    VyrdsExampleApp(
      bridge: const RustBridge(),
      settings: ServerSettings.fromDefines(),
    ),
  );
}
