# Where this program's code comes from

Nucleus Workbook takes **ideas** from others and says so. It does not take their **code**: not copied, and not
translated from another language. What its own holder wrote elsewhere may be copied, and is named below.

| What | Where |
|---|---|
| Ideas taken, from whom, and where they are | [ACKNOWLEDGEMENTS.md](ACKNOWLEDGEMENTS.md) |
| Files that did come from elsewhere, and what is compiled in | [THIRD_PARTY.md](THIRD_PARTY.md) |
| Each file's holder and licence, for programs to read | the SPDX headers and [REUSE.toml](REUSE.toml) |
| The rules, as given to everyone who writes here | [CLAUDE.md](CLAUDE.md), [CONTRIBUTING.md](CONTRIBUTING.md) |

**From the same holder.** The build hook (`app/hook/build.dart`), the bridge to the core (`app/lib/src/core.dart`),
`scripts/cla.py`, `tools/third_party.py`, the CLA and the security policy began from those of
[nucleus workbench](https://github.com/davidsarosi92/nucleus-workbench). Its grid is to follow (`PLAN.md`, 1.3).

## How it is checked

On every change: `reuse lint` (each file has a holder and a licence), and `tools/provenance.py`: our headers on our
files, nobody else's notice in a file that `THIRD_PARTY.md` does not list, the documents agreeing with each other and with the
versions built in. Known vulnerabilities of what is built in are looked up on every change and once a week.

These find a copied notice, not copied code whose notice was removed. Against that there are only the rule and the record.

## Written with an AI assistant

The program is developed by its author with an AI coding assistant (Claude Code), under the author's direction. It works
by the rules in `CLAUDE.md`. A language model can, rarely, reproduce text it has seen.

## Found something?

If something here looks taken without credit, please open an issue, or write privately as [SECURITY.md](SECURITY.md)
says. It will be credited, licensed or rewritten.
