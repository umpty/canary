<img src=".github/logo.svg" width="72" height="72" alt="">

# canary

Reports its version and system, to prove that umpty programs install and update.

Not released yet.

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

## Usage

```sh
canary
```

## Development

```sh
make check
```

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
