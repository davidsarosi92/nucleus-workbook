# Making a release

For the maintainers. A release is made by GitHub from a tag ([`release.yml`](../.github/workflows/release.yml)); nothing is built or signed on anyone's
own computer. By the pattern of nucleus workbench.

## Before the first one

1. Before the first stable release, the name, the application's id (`org.nucleusdb.workbook`), the data folder, the file type and the link's scheme are final: afterwards a change of them
   reaches people who have it installed.
2. The release key's public half is in `crates/update/src/update.pub`. Installed copies accept updates signed with its other half only. During the previews it may still be
   replaced, and those copies are then installed again by hand; from the first stable release on it stays.
3. The storage and the secrets below are there.

### The key

```sh
openssl genpkey -algorithm ed25519 -out update-key.pem
openssl pkey -in update-key.pem -pubout -outform DER | tail -c 32 | xxd -p -c 64   # the public half, into update.pub
```

With OpenSSL 3 (the one of macOS is another program, and cannot). **The private half cannot be replaced:** a program that is installed knows only this one. If it is
lost, those stay as they are and have to be installed anew by hand; if it is stolen, a release with a new key has to go out at once, and people have
to be told. A copy is kept offline by the maintainer; it is never in a repository.

### The storage

A DigitalOcean Space of its own, `nucleus-workbook-storage` in `fra1`, its CDN on `download.workbook.nucleusdb.org` with a Let's Encrypt certificate. Its files are public to read, but not to list. A key of this Space alone, with read, write and delete.

### In GitHub

An environment `release`, which only tags `v*` may use, with these in it:

| Name | |
|---|---|
| `UPDATE_KEY` | secret: the private key above, PEM |
| `SPACES_KEY`, `SPACES_SECRET` | secret: the storage's key |
| `SPACES_BUCKET`, `SPACES_REGION`, `SPACES_URL` | variables: the Space's name, its region (`fra1`), and the address people download from |

Outside that environment, a secret of the repository: `WEB_DISPATCH_TOKEN`, a fine-grained token of `davidsarosi92/nucleus-web` alone, *Actions: write*. It starts the
website's workflow, which then shows the new version, and cannot push. Without it the website finds the release on its own daily run.

`SPACES_URL` is also in `Channel.own` (`app/lib/src/updates.dart`), `packaging/install.sh` and `packaging/install.ps1`: changed together. Where it does not answer, they ask GitHub.

### Checked before a release for production

GitHub never shows a secret again, so it is no copy of one. Before the first release that people are to rely on, and once a year after it:

- [ ] The private key of the updates is kept in two places outside GitHub, one of them not on the computer in daily use, and the maintainer knows where.
- [ ] That copy was tried: its public half, by the second command above, is what `crates/update/src/update.pub` has.
- [ ] An installed program of the version before was updated to a new one.
- [ ] No secret's value lies in a plain file on a computer: neither the key nor the storage's.
- [ ] The storage's key reaches that storage alone, and the download server's certificate is valid.

## Steps

1. The version, the same in `Cargo.toml` and `app/pubspec.yaml` (there with a build number after `+`, one more each time), and `cargo check` for `Cargo.lock`.
2. In `CHANGELOG.md`, *Unreleased* becomes `## x.y.z — date`: the release's notes are taken from there.
3. Pushed to `main`, and CI green: without that the release stops.
4. `git tag vx.y.z && git push origin vx.y.z`.

The workflow started by hand (*Actions › release › Run workflow*) builds the packages, installs them and starts the program, and publishes nothing.

A job that failed can be run again alone. A version that is out is never changed: what is wrong with it is put right by the next one.

## What is made

| Package | |
|---|---|
| `…-macos-universal.dmg`, `.tar.gz` | Apple's chips and Intel's in one |
| `…-windows-x86_64.msi`, `.zip` | the installer is for the user alone, no administrator needed |
| `…_amd64.deb`, `….x86_64.rpm`, `…-linux-x86_64.tar.gz` | built on Ubuntu 22.04; needs GTK 3 |
| `nucleus-workbook-hub-…` | for each system, the hub alone, for a computer that is always on |
| `install.sh`, `install.ps1` | fetch the right one, check it, install it |
| `SHA256SUMS` | of all of them |
| `update.json` | what the program reads to learn of a newer version |

`packaging/package.sh` makes them for the system it runs on, and `packaging/try.sh` installs and starts them. In each are the program, the hub, `workbook-mcp` for
assistants, what puts a new version in place, and `NOTICES.txt`: the licences of all that is built in (`tools/notices.py`).

On the storage: `releases/v…/`, never changed; `latest/`, where the packages are by a name without the version as well; and the two scripts at the top.

## How the program trusts an update

`update.json` holds a text and its Ed25519 signature. The text names the version and each system's package, with its size and SHA-256. Nothing is taken that is not
signed with the key's other half: neither from the storage nor from GitHub. What was changed, is older, or is for another system is refused.

## Not signed by Apple or Microsoft

The packages carry no Developer ID and no Authenticode signature yet, so macOS and Windows warn at the first start of what a browser downloaded. What `install.sh`
fetches is not marked as downloaded by a browser, and starts without that. Signing needs an Apple Developer account and a certificate for Windows, both of the holder.
