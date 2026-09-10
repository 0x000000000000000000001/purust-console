# purescript-console

[![Latest release](http://img.shields.io/github/release/purescript/purescript-console.svg)](https://github.com/purescript/purescript-console/releases)
[![Build status](https://github.com/purescript/purescript-console/workflows/CI/badge.svg?branch=master)](https://github.com/purescript/purescript-console/actions?query=workflow%3ACI+branch%3Amaster)
[![Pursuit](https://pursuit.purescript.org/packages/purescript-console/badge)](https://pursuit.purescript.org/packages/purescript-console)

Console-related functions and effect type.

## Installation

```
spago install console
```

## Documentation

Module documentation is [published on Pursuit](http://pursuit.purescript.org/packages/purescript-console).

## Rust tests

Run `bin/test -c` from this package. The Bash runner rebuilds the sibling
`purust` compiler, clears this package's caches, generates fresh TAST and Rust,
and compiles and executes the tests with Cargo. `bin/test` skips rebuilding the
compiler but still regenerates the test output. The sibling TAST-enabled
PureScript fork is selected automatically; `PURS=/path/to/purs` overrides it.

Both builds use Spago installed in the sibling compiler's `node_modules`
by `npm install`, so an older global or ancestor installation cannot take over.

Seven scenarios check the original output golden, stdout/stderr routing and
`Show` helpers, nested and multiline groups, deferred and replayable effects,
the value returned by `grouped`, timer lifecycle and elapsed durations, and
`clear` with redirected output and terminals (`TERM=xterm` and `TERM=dumb`).
Terminal checks use the system `script` utility on macOS or Linux.

The Rust console writes `log`, `info` and `debug` to stdout, and `warn` and
`error` to stderr. Groups indent messages by two spaces per level. Timers use
`Instant`; duplicate and missing labels produce immediate warnings on stderr.
`clear` emits terminal control sequences only when stdout is a terminal and
`TERM` is not `dumb`.
