import 'package:flutter/material.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

import '../settings.dart';
import '../widgets/controls.dart';

/// Asks for the server's address and its certificate.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({
    super.key,
    required this.current,
    required this.onSaved,
    this.onCancelled,
  });

  /// The settings in use, or null when there are none yet.
  final ServerSettings? current;
  final ValueChanged<ServerSettings> onSaved;

  /// Leaves without a change; null when there is nothing to go back to.
  final VoidCallback? onCancelled;

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  late final TextEditingController _address = TextEditingController(
    text: widget.current?.address ?? '',
  );
  late final TextEditingController _certificate = TextEditingController(
    text: widget.current?.certificatePem ?? '',
  );
  String? _problem;

  @override
  void dispose() {
    _address.dispose();
    _certificate.dispose();
    super.dispose();
  }

  void _save() {
    final settings = ServerSettings(
      address: _address.text.trim(),
      certificatePem: _certificate.text.trim(),
    );
    final problem = settings.problem;
    if (problem != null) {
      setState(() => _problem = problem);
      return;
    }
    widget.onSaved(settings);
  }

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final problem = _problem;
    final onCancelled = widget.onCancelled;
    return SafeArea(
      key: const Key('settings-screen'),
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('Game server', style: theme.dialogTitleStyle),
            const SizedBox(height: 6),
            Text(
              'This app has no server of its own. Give the address of a Vyrds '
              'server and the certificate it shows.',
              style: theme.dialogBodyStyle,
            ),
            const SizedBox(height: 16),
            ExampleField(
              key: const Key('address-field'),
              controller: _address,
              label: 'Address',
              hint: ServerSettings.addressHint,
            ),
            const SizedBox(height: 12),
            ExampleField(
              key: const Key('certificate-field'),
              controller: _certificate,
              label: 'Certificate (PEM)',
              lines: 8,
            ),
            if (problem != null) ...[
              const SizedBox(height: 12),
              Text(
                problem,
                key: const Key('settings-message'),
                style: theme.warningStyle,
              ),
            ],
            const SizedBox(height: 16),
            Row(
              children: [
                if (onCancelled != null) ...[
                  Expanded(
                    child: ExampleButton(
                      key: const Key('cancel-settings-button'),
                      label: 'Cancel',
                      onPressed: onCancelled,
                    ),
                  ),
                  const SizedBox(width: 12),
                ],
                Expanded(
                  child: ExampleButton(
                    key: const Key('save-settings-button'),
                    label: 'Save',
                    primary: true,
                    onPressed: _save,
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
