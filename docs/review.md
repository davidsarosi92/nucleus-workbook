# For whoever reviews the security

Before the first release somebody who did not write this program looks at its encryption and at who gets in. This is where to begin; the whole of what is
opened, stored and sent is in [SECURITY.md](../SECURITY.md), and how it works in [DOCS.md](../DOCS.md). What you find comes to us privately, as SECURITY.md says.

**Not done yet.** This page will say who did it, when, at which commit, and what came of it.

## From whom something is protected

| Who | What they have | What they must not get |
|---|---|---|
| Somebody with a file | a workbook with a password | what is in it, or a change in it that is not noticed |
| Somebody who sends a file | a user who opens it | anything run, read or connected to without that user's yes |
| Somebody on the network | the hub's port, the traffic | any workbook, a way in, a name of a person or a sheet |
| Somebody invited | a certificate and a role | more than the role lets, another workbook, the hub's own files, a change in another's name |
| Somebody shut out, or whose link was used up | an old certificate or link | anything from then on |
| Who writes into a cell | an assistant that reads it | a change, an export or a connection the user did not accept |
| Who holds our download server or GitHub | the packages | a program of theirs in place of ours |

Not protected from: somebody with the user's own account on the computer, the one who runs the hub, and a provider the user lets answer.

## What to look at first

1. **The password** (`crates/book/src/file.rs`, `desk.rs`, `earlier.rs`): the key made of it, what is sealed and with what, a file cut, swapped in parts or put back to an older one.
2. **A file from elsewhere** (`only_data.rs`): it is opened by a database engine. Can one get past the look that is taken at it before?
3. **The way to a hub** (`crates/share/src/reach.rs`, `link.rs`): the invitation, the certificate made for a device, the pinned fingerprint, shutting out.
4. **Rights at the hub** (`crates/share/src/guard.rs`, `merge.rs`, `copy.rs`): they are the database's own. A device can send any request, not only ours.
5. **The hub's own questions** (`crates/hub/src`): the port on this computer only, and the key in `control.json`.
6. **Assistants** (`crates/ai`): what is kept from them, also through a formula or an error; the key; a page in a browser that tries.
7. **Updates** (`crates/update`): the signature, the check before unpacking, a package that writes outside its folder, an older version offered again.

## What we chose, knowing its price

Tell us if you would not have.

- A device's private key and the hub's files lie unencrypted in the user's own folder.
- A workbook without a password is not encrypted anywhere.
- Who may read who changed what sees values that were deleted, for a year.
- The packages have no signature of Apple's or Microsoft's yet.

## Trying it

`python3 tools/check.py` runs all the tests. Those that try to get in are in `crates/hub/tests`, `crates/share/tests`, `crates/ai/tests` and `crates/book/tests/file.rs`.
A hub without a window: `cargo run -p workbook-hub -- help`.
