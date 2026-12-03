<h1 align="center">Pulsar Mu - Modular Multi-Effects Plugin on Windows 10/11</h1>

<p align="center"><i>Pulsar Mu is a multi-effect audio plugin built for sound design and studio mixing, with modular effect chains, parameter modulation, preset morphing and gain staging tools. It runs inside a DAW on Windows and suits producers, mixing engineers and sound designers who want flexible processing rather than a fixed chain of effects.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Pulsar Mu on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://x1e228.github.io/pulsar-mu/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Pulsar Mu

Pulsar Mu is a multi-effect plugin for Windows audio production, made by Pulsar. Unlike a single-purpose EQ or compressor, it hosts a modular chain of effects in one window, so you can build and rearrange processing without loading several separate plugins. It also stands apart from fixed-channel-strip plugins because the chain layout, modulation and preset morphing are all editable by the user.

The plugin was designed for sound design and studio mixing sessions, where you need to shape tone, add movement and keep levels under control. It loads as a VST or VST3 plugin inside a DAW such as Ableton Live, FL Studio, Reaper or Cubase, and works alongside your other plugins in the same session. Projects save and recall the plugin state with the host, so settings travel with the mix.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Graphics | 1280x720 display | 1920x1080 display |
| Storage | 200 MB free space | 500 MB free space on an SSD |
| Host | VST3 or VST2 compatible DAW | Recent 64-bit DAW with VST3 support |

## What It Does

* Builds a modular chain of effects that you can reorder by dragging modules in the plugin window.
* Modulates parameters with LFOs and envelopes so filters, gain and pan can move over time.
* Morphs between stored presets so you can blend two sounds instead of switching abruptly.
* Manages gain staging across the chain with level controls at each stage to avoid clipping.
* Saves and recalls full chain states as presets that load in your DAW project.
* Processes stereo audio in real time with low latency suitable for tracking and mixing.
* Exposes parameters to the host for automation, so moves can be recorded and edited in the DAW.

## Why It's Useful

When you are shaping a sound, the slow part is often rebuilding the same chain of effects across several plugins and keeping their settings in sync. Pulsar Mu puts that chain in one window, so reordering a module or changing one stage takes a drag instead of a reload. That matters most during sound design, where you try many variations quickly and want to keep the ones that work.

Mixing sessions also benefit because gain staging is visible in one place. Instead of hunting through separate plugins to find where a signal got too hot, you can see and adjust levels at each stage of the chain. The modulation and preset morphing features are useful when a static effect is not enough and you need movement, such as a filter that opens slowly or a blend between two textures.

Finally, saving a full chain as a preset means a sound you built for one project can be recalled in another. That reduces the risk of losing a useful combination of settings and makes it easier to reuse your own work across sessions.

## Getting Started

1. Download the Pulsar Mu installer for Windows and run it, then choose the VST3 format when the installer asks which plugin types to install.
2. Open your DAW and rescan plugins so the new VST3 is detected, then add Pulsar Mu to an audio or instrument track.
3. In the plugin window, drag two or three effect modules into the chain area to build your first layout.
4. Set the output gain at the end of the chain to a sensible level and check the meters before playing audio.
5. Save the chain as a preset using the preset menu so you can recall it later, then confirm it appears in the preset list.

## Common Tasks

**Build a modulated filter chain.** Drag a filter module into the chain, then assign an LFO to the cutoff knob and set the rate to taste. The filter now sweeps automatically while audio plays.

**Morph between two presets.** Load one preset, store it as slot A, load a second as slot B, then move the morph control to blend between them. This is useful for transitions in a mix.

**Fix gain staging in a busy chain.** Watch the level meters at each stage and trim the gain control on any stage that runs too hot. Set the final output gain so the chain does not clip the next plugin.

**Save a chain for another project.** Open the preset menu, choose Save As, and name the chain. Load the same preset in a new session to reuse the exact chain and settings.

## FAQ

### Does Pulsar Mu work as a standalone application?
No, Pulsar Mu is a plugin and needs a VST3 or VST2 compatible DAW to host it. It does not run as a separate desktop program.

### Can I automate Pulsar Mu parameters from my DAW?
Yes, the plugin exposes its parameters to the host, so you can record and edit automation for knobs and chain settings in your DAW timeline.

### Does preset morphing work with presets I create myself?
Yes, morphing works between any two stored states, including your own saved presets. Store each state in a slot and blend between them with the morph control.

### Will my chain settings be saved inside my DAW project?
Yes, the host saves the plugin state with the project, so your chain, modulation and preset settings reload when you reopen the session.

## Notes

Pulsar Mu is a product of Pulsar. Windows, VST and VST3 are trademarks of their respective owners. Feature availability and system behavior may differ between plugin versions and host applications.