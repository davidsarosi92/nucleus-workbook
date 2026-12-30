# Contributing to Nucleus Workbook

Thank you for wanting to help. Repository content (code, comments, documents,
commit messages) is in English. What goes wrong in the database itself belongs
to [nucleus](https://github.com/davidsarosi92/nucleus/issues).

## Licence of contributions: the CLA

Nucleus Workbook is one copyright holder's work (see [AUTHORS](AUTHORS)), under
the GNU AGPL version 3 only. A contribution is accepted once its authors have
signed the [Contributor Licence Agreement](CLA.md). In short:

- **You grant a licence; you keep your copyright.** The holder may use, change
  and distribute your contribution and license it to others under any terms:
  open-source, commercial or proprietary.
- **It is yours to give.** What in it came from elsewhere is marked, with its licence.
- **Everyone receives it** under AGPL-3.0-only; you are named in AUTHORS.

You sign once: on your first pull request a check (`cla`) asks you to comment

    I sign the nucleus-workbook CLA, version 1.0

The CLA's text is what counts; this list only sums it up.

## Where code comes from

Others' ideas are written in this project's own code and credited in
[ACKNOWLEDGEMENTS.md](ACKNOWLEDGEMENTS.md); their code is neither copied nor translated
([PROVENANCE.md](PROVENANCE.md)). Where it cannot be helped, it is agreed on first, and comes only under a licence that goes
with AGPL-3.0 (MIT, BSD, Apache-2.0, zlib, ISC), with its copyright line and
licence kept. A new code file starts with its SPDX header.

## Words

Its users are not developers: the window never says table, key, SQL or sync
conflict. Texts are in `app/lib/l10n`, whole sentences, in English and Hungarian;
none is in the code.

## Before a pull request

```sh
python3 tools/check.py          # formatting, lints, tests, the app's test
python3 tools/check.py --quick  # without the app's window
```
