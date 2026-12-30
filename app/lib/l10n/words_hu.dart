// ignore: unused_import
import 'package:intl/intl.dart' as intl;

import 'words.dart';

// ignore_for_file: type=lint

/// The translations for Hungarian (`hu`).
class WordsHu extends Words {
  WordsHu([String locale = 'hu']) : super(locale);

  @override
  String get appName => 'Nucleus Workbook';

  @override
  String get notYet => 'Még semmi nem nyitható meg: a program készül.';

  @override
  String engine(String version) {
    return 'Beépített nucleus: $version';
  }

  @override
  String parts(String names) {
    return 'Részek: $names';
  }

  @override
  String coreFailed(String reason) {
    return 'A program nem tudott elindulni: $reason';
  }
}
