# Perk Gate: Horizonmatica printer

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.4.1 in Rust), built against Horizon `fe2aeab` using only the mod API, so it fits later builds (checked on Nightly 2026-12-24, `ee172b7`), mod API 0.2. Mod id: `perkgate_horizonmatica`, version 0.3.0.

A small add-on for the Progress server, for [Horizonmatica+](https://playhorizon.dev/mods/horizonmatica_plus) (`horizonmatica_plus`, our API-only continuation of keksi2k's Horizonmatica). Schematics, overlay, verifier and material lists work for everyone. Only the **printer** (automatic block placing) is kept off until the player has learnt the progression perk *Printer* on the server, and the perk's tier sets how fast it places (through `horizonmatica_plus::set_pace`).

Creative players and single player are not gated. It reads the perk list the server sends through `serverkeys`. Horizonmatica+ is an optional dependency: without it this mod does nothing on the client.

## What it does and doesn't do
- **Network:** none of its own; it only reads what `serverkeys` received from the server.
- **Files:** none.

MIT licensed.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/perkgate_horizonmatica.hmod`, byte for byte the file in the release.

## Install

From the release page: put `perkgate_horizonmatica-0.3.0.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.perkgate_horizonmatica:true`) and build with the Horizon Launcher:

```sh
horizon-launcher native-build --instance <instance> --version nightly-2026-12-24-ee172b7 --trust-native-code
```

Native mods run unsandboxed, with your account's permissions: read the source first.

## Build

```sh
cd mod
horizon-launcher native-lock .   # only if Cargo.lock is missing
cargo horizon-mod build
```

## Licence

MIT, see `LICENSE`.
