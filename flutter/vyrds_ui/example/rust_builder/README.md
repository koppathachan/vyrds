# rust_builder

Glue that builds the Rust library of the example app. It holds no code of
the game.

- `cargokit/` is Cargokit as `flutter_rust_bridge` 2.12.0 ships it, without
  the parts for platforms this app does not target, and with two changes:
  - It looks for the library under the name cargo gives the file, the
    package name with each hyphen as an underscore. As shipped it looks for
    the package name, which fails for a package named `vyrds-bridge`. The
    change is the getter `CrateInfo.libraryName` in
    `cargokit/build_tool/lib/src/cargo.dart` and its three uses.
  - Its Gradle task runs the build tool through an injected
    `ExecOperations`. As shipped it calls `project.exec`, which Gradle 9
    no longer has. The change is in `cargokit/gradle/plugin.gradle`.
- `ios/` and `android/` name the crate to build, `crates/bridge`, and its
  library, `vyrds_bridge`.
- The package carries the library's name, `vyrds_bridge`: on iOS the
  generated bindings open the framework of that name, and CocoaPods names
  the framework after the pod.
