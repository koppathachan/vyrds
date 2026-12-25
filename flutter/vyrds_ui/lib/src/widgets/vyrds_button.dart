import 'package:flutter/material.dart';

import '../theme.dart';

/// A button in the colours of the Vyrds theme. A null [onPressed] disables it.
class VyrdsButton extends StatelessWidget {
  const VyrdsButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.primary = false,
  });

  final String label;
  final VoidCallback? onPressed;

  /// The main action of its row: drawn in the bright colour.
  final bool primary;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    Color pick(Set<WidgetState> states, Color normal, Color disabled) =>
        states.contains(WidgetState.disabled) ? disabled : normal;
    return TextButton(
      onPressed: onPressed,
      style: ButtonStyle(
        backgroundColor: WidgetStateProperty.resolveWith(
          (states) => pick(
            states,
            primary ? theme.buttonPrimaryFace : theme.buttonFace,
            theme.buttonDisabledFace,
          ),
        ),
        foregroundColor: WidgetStateProperty.resolveWith(
          (states) => pick(
            states,
            primary ? theme.buttonPrimaryText : theme.buttonText,
            theme.buttonDisabledText,
          ),
        ),
        overlayColor: WidgetStatePropertyAll(theme.buttonPressed),
        shadowColor: WidgetStatePropertyAll(theme.scrim),
        surfaceTintColor: WidgetStatePropertyAll(theme.buttonFace),
        elevation: const WidgetStatePropertyAll(0),
        textStyle: WidgetStatePropertyAll(
          DefaultTextStyle.of(context).style.merge(theme.buttonStyle),
        ),
        minimumSize: const WidgetStatePropertyAll(Size(0, 44)),
        padding: const WidgetStatePropertyAll(
          EdgeInsets.symmetric(horizontal: 12),
        ),
        shape: WidgetStatePropertyAll(
          RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
        ),
      ),
      child: Text(label, maxLines: 1, softWrap: false),
    );
  }
}
