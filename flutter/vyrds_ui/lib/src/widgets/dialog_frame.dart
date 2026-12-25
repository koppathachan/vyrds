import 'package:flutter/material.dart';

import '../strings.dart';
import '../theme.dart';
import 'vyrds_button.dart';

/// Shows [builder] as a dialog in the colours of [theme]. Completes with the
/// value the dialog was closed with, or null when it was dismissed.
Future<T?> showVyrdsDialog<T>(
  BuildContext context, {
  required VyrdsTheme theme,
  required WidgetBuilder builder,
}) {
  return showGeneralDialog<T>(
    context: context,
    barrierDismissible: true,
    barrierLabel: VyrdsStrings.dismiss,
    barrierColor: theme.scrim,
    transitionDuration: const Duration(milliseconds: 120),
    pageBuilder: (context, _, _) => VyrdsThemeScope(
      theme: theme,
      child: Builder(builder: builder),
    ),
    transitionBuilder: (context, animation, _, child) =>
        FadeTransition(opacity: animation, child: child),
  );
}

/// The frame of every Vyrds dialog: a title, a body, and a row of buttons
/// that ends with the confirming one.
class DialogFrame extends StatelessWidget {
  const DialogFrame({
    super.key,
    required this.title,
    required this.body,
    this.confirmLabel,
    this.onConfirm,
  });

  final String title;
  final Widget body;

  /// The label of the confirming button; without it the dialog only cancels.
  final String? confirmLabel;

  /// Null disables the confirming button.
  final VoidCallback? onConfirm;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final confirmLabel = this.confirmLabel;
    return SafeArea(
      child: Center(
        child: Padding(
          padding: const EdgeInsets.all(20),
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 360),
            child: Material(
              color: theme.panel,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(14),
                side: BorderSide(color: theme.panelEdge),
              ),
              child: Padding(
                padding: const EdgeInsets.all(18),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Semantics(
                      header: true,
                      child: Text(title, style: theme.dialogTitleStyle),
                    ),
                    const SizedBox(height: 10),
                    Flexible(child: SingleChildScrollView(child: body)),
                    const SizedBox(height: 16),
                    Row(
                      children: [
                        Expanded(
                          child: VyrdsButton(
                            key: const Key('cancel-button'),
                            label: VyrdsStrings.cancel,
                            onPressed: () => Navigator.of(context).pop(),
                          ),
                        ),
                        if (confirmLabel != null) ...[
                          const SizedBox(width: 8),
                          Expanded(
                            child: VyrdsButton(
                              key: const Key('confirm-button'),
                              label: confirmLabel,
                              onPressed: onConfirm,
                              primary: true,
                            ),
                          ),
                        ],
                      ],
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
