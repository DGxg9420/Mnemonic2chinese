import 'package:flutter_test/flutter_test.dart';
import 'package:mnemonic2chinese/main.dart';

void main() {
  testWidgets('home renders offline app', (tester) async {
    await tester.pumpWidget(const Mnemonic2ChineseApp());
    expect(find.text('Mnemonic2Chinese (offline)'), findsOneWidget);
  });
}
