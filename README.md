# File Cannon
Shoot off files for others to download. Quite primitive, but powerful. Like a big ol' cannon.

*Note:* this is still in active development. Beware when deploying this on public-facing servers.

## Installation
*Install Dependencies*
Must have `Cargo`/`Rust`, and `sqlite3` installed.

On Debian:
```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libsqlite3-dev
```

## Setup
### Client
The client allows you to pass in a specific server and api key as command line arguments. However, this may violate the convenience-first philosophy
of the tool. Instead, you should set the `CANNON_SERVER` and `CANNON_API_KEY` environment variables.

### Server
To run the server, you **MUST** specify the `CANNON_API_KEY` environment variable. Currently, this can be set to any string, though
it is recommended to use 

## TODO:
### Features
- [ ] Allow text upload (via piping), creating pastebin interface
- [ ] File expiration
- [ ] Delete on download

### Code Quality
- [ ] Improve error handling and user interface
- [ ] Constant-time password comparison with `subtle`
- [ ] Password files instead of environment variable API key
- [ ] Improve documentation and write tests

### Packaging
- [ ] Package for Debian
- [ ] Package for Gentoo
- [ ] Package for Arch
- [ ] Package for Fedora
- [ ] Package for OpenBSD
