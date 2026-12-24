<div align="center">
  <img src="docs/images/fui-mark.svg" width="80" alt="FUI">
  <h1>FUI</h1>
  <p>A native Rust desktop UI stack, drawn entirely on the CPU.</p>
  <p>
    <a href="README.zh-CN.md">简体中文</a> ·
    <a href="docs/README.md">Documentation</a> ·
    <a href="docs/probe-testing.md">Real-machine testing</a> ·
    <a href="docs/roadmap.md">Roadmap</a>
  </p>
  <p>Apache-2.0 · Rust 1.89+ · 0.1.0 (Phase 0 pre-release)</p>
</div>

FUI is a CPU-rendered Rust UI stack for desktop applications. It needs no GPU
graphics context and no WebView2. Its first job is to support the fuly-burn
desktop tool and to measure compatibility on real machines before expanding.

> **0.1.0 is Phase 0.** This is a compatibility-preview branch, not a claim of a
> stable framework or of certification on any distribution. See the
> [roadmap](docs/roadmap.md) for current gates.

## Start here

- [Architecture](docs/architecture.md): layers, crate map, the immediate-mode
  contract, and why CPU drawing.
- [Probe testing](docs/probe-testing.md): what `fui-probe` checks, how to
  report results, and the privacy boundary.
- [Building](docs/building.md): local commands, CI artifacts and versioning.
- [Upstream](docs/upstream.md): the pinned CPUI commit, rename ledger and sync
  rules.
- [Documentation index](docs/README.md); upstream reference docs live under
  [`docs/upstream/`](docs/upstream/README.md) and keep their original names.

## Real-machine testing

`fui-probe` (`crates/fui-probe`) is a small diagnostic app: system/build
information, Chinese text fields, clipboard, file dialog, drag and drop,
controls, a 10,000-row virtual list, theme switching and an animation with a
recent-event log. It has no network client, no telemetry and no config writes.

1. Download the matching artifact from a **successful** probe-build job in
   GitHub Actions (or build locally as described in the build guide).
2. Follow the [checklist](docs/probe-testing.md). Start with launch, Chinese
   input, mouse and scrolling.
3. Report the system, architecture, glibc, artifact/commit and failing steps.
   Never mark a platform as passing without an actual run.

For local preview in a graphical session:

```sh
cargo run -p fui-probe
```

## License and attribution

Apache-2.0; see [LICENSE](LICENSE). FUI is a modified fork of
[CPUI](https://github.com/DEEIX-AI/cpui) at the commit recorded in
[docs/upstream.md](docs/upstream.md). Original notices and the Winc attribution
are retained in [NOTICE](NOTICE). Name and logo boundaries are in
[TRADEMARKS.md](TRADEMARKS.md).
