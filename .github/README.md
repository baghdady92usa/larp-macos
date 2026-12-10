# larp on macOS (Apple silicon)

This is a fork of [LarpCity (`larp`)](https://github.com/larpcity/larp), a compatibility layer that runs an Xbox Series title on a PC from files the user supplies. The fork adds a way to run it on a Mac.

larp is a Windows program, and on a Mac it stays one: its Windows build runs under **CrossOver's Wine**, its x86-64 code is translated by **Rosetta 2**, and Direct3D 12 is provided by Apple's **D3DMetal** on Metal. Nothing here is a native macOS port.

**This repository contains no game files, code or assets.** You need your own copy of the game. The fork is not affiliated with or endorsed by upstream larp, by Apple or CodeWeavers, or by the game's developer or publisher.

Everything upstream's own [README](../README.md) and [docs](../docs) say about the layer still applies. This page and [docs/macos.md](../docs/macos.md) cover what is different on a Mac.

## Status (2026-12-10)

Tested on one machine only: a MacBook Pro M4 Max (40 GPU cores, 128 GB), macOS 27.2.1, CrossOver Wine 26.3 (Wine 11.0), D3DMetal 4.0 beta 3. Take every number below as one Mac's report.

**The game runs and can be played**: it boots, shows its menus, plays its opening, and the open world can be walked and driven through for an hour and more.

| Works | Details |
|---|---|
| Output up to 3840x2160 | MetalFX temporal upscaling stands in for DLSS; MetalFX frame interpolation stands in for frame generation |
| Hardware ray tracing | Through D3DMetal. Opt-in, in the settings menu's **Mac** tab. With it on, the picture is close to the console's |
| Without ray tracing | Faster and steadier; an ambient light stands in for the bounced light, so shaded surfaces are darker than they should be |
| Game pads, mouse and keyboard | As upstream; how a Mac's pads are taken is in [docs/macos.md, 4.10](../docs/macos.md#410-game-pads) |
| Saves, settings menu (`F10`) | As upstream |

| Measured (native frames, no generated ones) | Frames a second |
|---|---|
| 3840x2160 output from a 1920x1088 render, ray tracing on, open world | 15.5 median over an 83-minute stretch |
| The same with ray tracing off | 18.5 median |
| 1920x1080, ray tracing off, first playable scene | 22 to 25 |

**Known problems** (all written up in [docs/macos.md, section 7](../docs/macos.md#7-open-problems)):

- With ray tracing on, a GPU fault now and then while the world loads or right after a long jump. Most of the time the game carries on; when several come together the session is over.
- A start that sometimes stalls as the world loads. Starting again gets past it.
- 164 pixel shaders that Apple's shader converter refuses (they read a triangle's corner values): about 330 pipelines, some shadow passes and trail maps among them, draw nothing.
- A rare crash in the stand-in for an instruction Rosetta cannot resume.
- The first start after an update that changes the shader translator sits on a dark screen for some minutes while every shader is translated again. It is not a hang.

Fixed along the way, in case you met them in an older state of this fork: dark squares in sun shadows, black ground on some streets and parking lots, and stale or dark pictures after about twenty minutes.

## What you need

- An Apple silicon Mac. It was only tried on an M4 Max; less memory and fewer GPU cores will need a smaller output size.
- Homebrew's `rustup`, `llvm`, `lld` and `mingw-w64`, and Xcode's command line tools.
- **CrossOver's Wine built from source, with Apple's D3DMetal** (from the Game Porting Toolkit, 4.0 beta 3 or newer) copied over its `lib`. Stock Wine does not work with D3DMetal. This is the one step that is not scripted here; [docs/macos.md, section 1](../docs/macos.md#1-what-you-need) says where the scripts look for it.
- Your own copy of the game.

## Quick start

```sh
brew install rustup llvm lld mingw-w64
git clone https://github.com/baghdady92usa/larp-macos.git
cd larp-macos
rustup target add x86_64-pc-windows-gnullvm
tools/macos/get-d3dcompiler.sh        # Microsoft's shader compiler, checked by its SHA-256
tools/macos/own-wine.sh               # a copy of your Wine with a signed loader (ray tracing needs it)
tools/macos/larp.sh run "/path/to/game_scarlett_master.exe" --execute --console series-x
```

`larp.sh` builds larp from the checkout before every start, and keeps what a run makes (the Wine prefix, caches, saves, logs) outside it, under `~/Library/Application Support/larp-macos`.

Every other command, each with what it does: [docs/macos-commands.md](../docs/macos-commands.md).

## Settings worth knowing on a Mac

- `F10` opens larp's settings menu. Its **Mac** tab has host ray tracing, the ambient light used without it, and which families of rays are traced.
- The output size and the upscaler are the rows "Resolution" and "Upscaler"; choosing DLSS there gives MetalFX.
- larp keeps `F5` to `F10` for itself, which matters if you add a mod with its own menu key.

## Mods

The [Kerosene](https://github.com/ACDevkit/Kerosene) menu runs on this fork with two fixes to its script hook: see [Kerosene-macos](https://github.com/baghdady92usa/Kerosene-macos) and [vicehook-macos](https://github.com/baghdady92usa/vicehook-macos).

## How this fork follows upstream

The `macos` branch is upstream's `main` with the Mac work on top, and it is **rebased** onto upstream as upstream moves, which is often. Commit ids therefore change, and a plain `git pull` in an older clone will not work. To update a clone:

```sh
git fetch origin
git reset --hard origin/macos     # discards local changes
```

The Mac work is gated to Mac hosts, so that it changes nothing on Windows or Linux, and it is kept in upstream's style (a test with each change, the shader cache impact stated in each commit).

## Credits and licence

GPL-3.0-or-later, as upstream. This fork stands on:

- [LarpCity](https://github.com/larpcity/larp) and the projects it credits, for the layer itself;
- VIctory-macOS, whose notes on D3DMetal, whose Rosetta patches for masked stores and whose ambient light estimate were ported here;
- CodeWeavers, for Wine, and Apple, for D3DMetal, MetalFX and Rosetta 2;
- [MetalWatch VI](https://metalwatch-vi.github.io/), which tracks the Mac routes and lists this one.

Most of the Mac work was written with Claude Code; the commits say so.
