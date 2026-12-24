# Brief

| Field | Value |
|---|---|
| Size | tool |
| Blueprint | [cli](https://github.com/umpty/handbook/blob/main/blueprints/cli.md) |
| Stack | rust |
| Owner | ssl |

## Problem

The way umpty programs are started, released, installed and updated is shared by every project. A fault in it breaks all of them at once, and a template cannot show it, because a template is not installed by anybody.

## Users

The maintainers of umpty, who look at this project when they change something that is shared. Everybody else can use it to see whether an umpty program installs on their system.

## Prior art

| Tool | Used or read | Gets right | Gets wrong | We take |
|---|---|---|---|---|
| hello-world image of Docker | used | One command proves the whole chain | Covers containers only | The idea |
| hello formula of Homebrew | read | A real package that is safe to install | Covers Homebrew only | A real release instead of a mock |

## What makes this one worth using

It goes through every shared step for real: the start command, the checks, the release, the installer, Homebrew, the container image and the nightly sync.

## Stack

`rust`: one static binary that runs everywhere without a runtime, so what fails is the chain and not the program. Go would do as well. A language with a runtime was ruled out.

## Scope

It prints its version and the system it was built for.

## Non goals

Features. It reads no files, opens no connections and has no settings.

## Updates

Installed with the install script, Homebrew or the container image, and updated with the same command. Nothing is stored.

## Budgets

| Budget | Target | Measured by |
|---|---|---|
| Size of an archive | Under 1 MB | The release |

## Entry points

The command line arguments. Anything but the two known options is refused, and repeated in the message in escaped form.

## Deviations

None.

## Done

- The install script installs it on Linux, macOS and Windows, and installs the next version over it.
- Homebrew does the same on Linux and macOS.
- The container image runs on x86-64 and ARM64.
- The nightly sync opens a pull request here after a template changed.
