# Anarvā — a Skirmish AI for Beyond All Reason

Anarvā is a Rust library (`core-rs/`, built as `SkirmishAI.dll`) that plays through the engine's AI interface
directly. Every decision is computed from the live game: no dice, no fixed timers, no hand-picked thresholds. What it
does: [FEATURES.md](../FEATURES.md). Where it stands: [main README](../README.md). It wins some 1v1s against the built-in BARb AI and loses others.

## Install

Take the newest package from the [releases page](https://github.com/hclivess/anarva-bar-ai/releases) (Windows:
`install.cmd`, Linux: `./install.sh`), or build it (`cd core-rs && cargo build --release`) and install it with
`tools/install.ps1`, which copies `SkirmishAI.dll`, `AIInfo.lua` and `AIOptions.lua` to
`data/AI/Skirmish/Anarva/stable/`. To list it in the lobby: create an empty `devmode.txt` in the BAR data folder,
restart the lobby, open **Settings → Developer** and untick **simple AI list**. It appears as **"Anarva stable"**.

## Playing online with friends

- Only the player who **adds** the Anarvā bot needs it installed. The AI runs on that player's PC, and its
  orders go to everyone else like normal player commands.
- That player must be **playing, not spectating**, and must stay in the game, or the AI stops.
- Keep exactly one version folder (`stable`). The lobby sends only the AI's name, not its version.
- Server rules (the autohost refusing unknown AI names, or the game being unranked) haven't been tested
  yet. Try a private custom battle first.

## Player names

BAR gives every AI a random name (the game's synced `ai_namer` gadget), and an AI can't change it. A small interface
widget, **Anarva player names** (`Anarva/widgets/anarva_names.lua`, copy it to the data folder's `LuaUI/Widgets/`), shows Anarvā's own names
for Anarvā-controlled teams on your screen: Vritrasura, biong, fethar, PanHrnecPapinak, Liduric (in team order).
It only changes what your screen shows, so it can't desync a game, and other players see BAR's names. If it doesn't
appear, allow custom widgets in BAR's settings and enable it in the widget list (F11).
