<img src=".github/logo.svg" width="72" height="72" alt="">

# canary

Reports its version and system, to prove that umpty programs install and update.

## Install and update

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/umpty/install/main/install.sh | sh -s -- canary
```

Windows:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/umpty/install/main/install.ps1))) -Name canary
```

Run the same command again to update. With Homebrew: `brew install umpty/tap/canary` and `brew upgrade`.

As a container:

```sh
docker run --rm --pull always ghcr.io/umpty/canary
```

## Usage

```sh
canary
canary --version
```

The first prints the version and the system, as in `canary 0.1.0 linux x86_64`.

## Development

```sh
make check
```

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
