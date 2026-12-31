// SPDX-FileCopyrightText: 2026 Dávid Sárosi
// SPDX-License-Identifier: AGPL-3.0-only

/// The program as a library: what another program built on it uses.
library;

export 'src/app.dart' show WorkbookApp, WorkbookPart;
export 'src/core.dart' show Core, CoreError;
export 'src/book.dart' show Book;
export 'src/updates.dart' show Channel;
