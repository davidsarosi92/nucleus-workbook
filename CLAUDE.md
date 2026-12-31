# Nucleus Workbook — notes for Claude

What is to be built and why is in `PLAN.md`; what is built, in `DOCS.md`. Its users are not developers.

## From others, ideas are taken and code is not

- An idea (how a feature behaves, an algorithm, a layout) is understood and **written fresh** in our own code. It is
  credited in `ACKNOWLEDGEMENTS.md`, one line: the source, what was taken, where it is; and in the commit message.
- Code is **not copied, and not translated** from another language either: a translation is a derived work.
- **Our own work may be copied:** nucleus and nucleus workbench have the same holder. A larger piece says where it came from
  (repository, version, path). What in it is somebody else's keeps their notice and is listed here too.
- Learn from documentation, papers and behaviour. Reading another project's source to write ours is the grey zone: avoid
  it, and where it happened, say so in `PLAN.md`.
- Where code or data must come from elsewhere, **ask first**. Then: a licence that goes with AGPL-3.0 (MIT, BSD,
  Apache-2.0, zlib, ISC; for data also CDLA-Permissive-2.0; for fonts also OFL-1.1), its notice kept, listed in `THIRD_PARTY.md` and `REUSE.toml`, its text in `LICENSES/`.
- A new dependency is weighed: its licence, who keeps it, how much it brings.

## Documents kept fresh, in the same commit

| When | Then |
|---|---|
| a dependency is added, raised or removed | `python3 tools/third_party.py` |
| nucleus is raised | `Cargo.toml`, the version in `PLAN.md`, `THIRD_PARTY.md`, `CHANGELOG.md` |
| an idea is taken | `ACKNOWLEDGEMENTS.md` |
| something new is opened, received, stored, sent or run | `SECURITY.md`, its scope |
| something works differently for a user | `CHANGELOG.md`, `DOCS.md` |
| the window looks different, or has something new | its picture in `docs/screenshots` (`DOCS.md`, Pictures); `tools/check.py` makes all of them anew: look at those that changed, and commit them |
| a decision is made or a milestone is done | `PLAN.md` |

`tools/provenance.py` checks what a program can; the rest is for whoever writes the commit.

## Before a push

`python3 tools/check.py`.
