import 'package:flutter/widgets.dart';

import '../strings.dart';
import 'vyrds_button.dart';

/// The buttons of a running game. A null callback disables its button.
class ActionBar extends StatelessWidget {
  const ActionBar({
    super.key,
    required this.onRecall,
    required this.onShuffle,
    required this.onPlay,
    required this.onExchange,
    required this.onPass,
    required this.onResign,
  });

  final VoidCallback? onRecall;
  final VoidCallback? onShuffle;
  final VoidCallback? onPlay;
  final VoidCallback? onExchange;
  final VoidCallback? onPass;
  final VoidCallback? onResign;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        _row([
          VyrdsButton(
            key: const Key('recall-button'),
            label: VyrdsStrings.recall,
            onPressed: onRecall,
          ),
          VyrdsButton(
            key: const Key('shuffle-button'),
            label: VyrdsStrings.shuffle,
            onPressed: onShuffle,
          ),
          VyrdsButton(
            key: const Key('play-button'),
            label: VyrdsStrings.play,
            onPressed: onPlay,
            primary: true,
          ),
        ]),
        const SizedBox(height: 8),
        _row([
          VyrdsButton(
            key: const Key('exchange-button'),
            label: VyrdsStrings.exchange,
            onPressed: onExchange,
          ),
          VyrdsButton(
            key: const Key('pass-button'),
            label: VyrdsStrings.pass,
            onPressed: onPass,
          ),
          VyrdsButton(
            key: const Key('resign-button'),
            label: VyrdsStrings.resign,
            onPressed: onResign,
          ),
        ]),
      ],
    );
  }

  Widget _row(List<Widget> buttons) => Row(
    children: [
      for (var index = 0; index < buttons.length; index++)
        Expanded(
          child: Padding(
            padding: EdgeInsets.only(left: index == 0 ? 0 : 8),
            child: buttons[index],
          ),
        ),
    ],
  );
}
