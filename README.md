# Perk Gate: Horizonmatica printer

A native mod for [Horizon](https://playhorizon.dev) (Minecraft: Java Edition 26.3 in Rust), built for Horizon Nightly 2026-12-06 (`11cd443`), mod API 0.2. Mod id: `perkgate_horizonmatica`, version 0.2.1.

A small add-on for the Hub server. [Horizonmatica](https://playhorizon.dev/mods/horizonmatica) by keksi2k stays as it is: schematics, overlay, verifier and material lists work for everyone. Only its **printer** (automatic block placing) is kept off until the player has learnt the progression perk *Printer* on the server.

Creative players and single player are not gated. It reads the perk list the server sends through `serverkeys`; Horizonmatica's own code is not changed.

## What it does and doesn't do
- **Network:** none of its own; it only reads what `serverkeys` received from the server.
- **Files:** none.

MIT licensed.

## Layout

- `mod/`: the package's source. `cargo horizon-mod build` in `mod/` makes `target/horizon-mod/perkgate_horizonmatica.hmod`, byte for byte the file in the release.

## Install

From the release page: put `perkgate_horizonmatica-0.2.1.hmod` in your instance's `horizon-native-mods` folder, enable it in `horizon-mods.txt` (`mod.perkgate_horizonmatica:true`) and build with the Horizon Launcher:

```sh
horizon-launcher native-build --instance <instance> --version nightly-2026-12-06-11cd443 --trust-native-code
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
