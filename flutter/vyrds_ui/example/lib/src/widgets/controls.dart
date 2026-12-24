import 'package:flutter/material.dart';
import 'package:vyrds_ui/vyrds_ui.dart';

/// A button in the colours of the Vyrds theme. A null [onPressed] disables
/// it.
class ExampleButton extends StatelessWidget {
  const ExampleButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.primary = false,
    this.chosen = false,
  });

  final String label;
  final VoidCallback? onPressed;

  /// The main action of its screen: drawn in the bright colour.
  final bool primary;

  /// Marks the one of several that is in use now.
  final bool chosen;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    final enabled = onPressed != null;
    final face = !enabled
        ? theme.buttonDisabledFace
        : primary
        ? theme.buttonPrimaryFace
        : theme.buttonFace;
    final text = !enabled
        ? theme.buttonDisabledText
        : primary
        ? theme.buttonPrimaryText
        : theme.buttonText;
    return TextButton(
      onPressed: onPressed,
      style: TextButton.styleFrom(
        backgroundColor: face,
        foregroundColor: text,
        disabledBackgroundColor: face,
        disabledForegroundColor: text,
        overlayColor: theme.buttonPressed,
        minimumSize: const Size(0, 44),
        padding: const EdgeInsets.symmetric(horizontal: 14),
        textStyle: theme.buttonStyle,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(10),
          side: BorderSide(
            color: chosen ? theme.accent : face,
            width: chosen ? 2 : 0,
          ),
        ),
      ),
      child: Text(label, maxLines: 1, softWrap: false),
    );
  }
}

/// A panel in the colours of the Vyrds theme.
class ExamplePanel extends StatelessWidget {
  const ExamplePanel({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: theme.panel,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: theme.panelEdge),
      ),
      child: child,
    );
  }
}

/// A text field in the colours of the Vyrds theme.
class ExampleField extends StatelessWidget {
  const ExampleField({
    super.key,
    required this.controller,
    required this.label,
    this.hint,
    this.lines = 1,
  });

  final TextEditingController controller;
  final String label;
  final String? hint;
  final int lines;

  @override
  Widget build(BuildContext context) {
    final theme = VyrdsTheme.of(context);
    OutlineInputBorder border(Color colour) => OutlineInputBorder(
      borderRadius: BorderRadius.circular(10),
      borderSide: BorderSide(color: colour),
    );
    return TextField(
      controller: controller,
      minLines: lines,
      maxLines: lines,
      autocorrect: false,
      enableSuggestions: false,
      style: theme.previewStyle,
      cursorColor: theme.accent,
      decoration: InputDecoration(
        labelText: label,
        labelStyle: theme.statusStyle,
        floatingLabelStyle: theme.turnStyle,
        hintText: hint,
        hintStyle: theme.statusStyle,
        filled: true,
        fillColor: theme.ground,
        enabledBorder: border(theme.panelEdge),
        focusedBorder: border(theme.accent),
      ),
    );
  }
}
