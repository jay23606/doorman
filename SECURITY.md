# Security

## Reporting a vulnerability

Please don't open a public issue. Use
[Report a vulnerability](https://github.com/joaquinromera/doorman/security/advisories/new)
instead: only you and the maintainer can see the report.

Say which version and system you use, how to reproduce the problem and what
it lets someone do. Leave out private links and profile names.

## Supported versions

Fixes go into the latest release. Older ones don't get them.

## What counts

Doorman receives every link you click and starts browsers with it. For
example, these are worth reporting:

- a link that runs a command or script, or passes extra options to a browser
- a link or profile data sent off your computer, or readable by other users
- a file that Doorman reads making it run something

A link that opens in the wrong browser or profile is usually a bug: open an
[issue](https://github.com/joaquinromera/doorman/issues). If someone else
can cause it on purpose, report it privately.

What Doorman reads and keeps is in [docs/privacy.md](docs/privacy.md).
Known advisories in its dependencies are checked by CI, as
[CONTRIBUTING.md](CONTRIBUTING.md#dependencies) explains.
