// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'words.dart';

// ignore_for_file: type=lint

/// The translations for English (`en`).
class WordsEn extends Words {
  WordsEn([String locale = 'en']) : super(locale);

  @override
  String get appName => 'Nucleus Workbook';

  @override
  String get notYet => 'Nothing can be opened yet: the program is being built.';

  @override
  String engine(String version) {
    return 'Built-in nucleus: $version';
  }

  @override
  String parts(String names) {
    return 'Parts: $names';
  }

  @override
  String coreFailed(String reason) {
    return 'The program could not start: $reason';
  }
}
