<h1 align="center">Lindell Audio 902 De Esser - Vocal Sibilance Processor on Windows 10/11</h1>

<p align="center"><i>A modeled de esser plug-in that removes harsh sibilance from vocals and voice recordings during mixing and mastering. This page documents requirements, configuration paths, engine modes, shortcuts, CLI flags, and Windows 10/11 troubleshooting for audio engineers and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Lindell Audio 902 De Esser on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://quangb9248.github.io/lindell-audio-902-de-esser/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Lindell Audio 902 De Esser is a Windows native de esser plug-in (VST3 and AAX) with a standalone host for auditioning and batch processing. It targets the 5 kHz to 9 kHz range where sharp S, SH, and T sounds live, using a modeled detection circuit and a split-band gain reduction stage.

### What It Does

The plug-in detects sibilant energy with a sidechain filter, applies attenuation only to the high band, and sums the result back with the untouched low band. A listen button isolates the detection band so you can set the threshold by ear.

### Who It Is For

Mixing engineers tracking vocals, podcast and voiceover editors cutting dialogue, and mastering engineers who need surgical taming of harsh consonants without dulling the whole top end. Presets cover male vocal, female vocal, spoken word, and mastering-safe settings.

### What Ships in the Build

The installer delivers the VST3 plug-in, the AAX plug-in for Pro Tools, the standalone application, and the `lindell902-cli.exe` helper binary. Presets and factory impulses install to the shared program data folder.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Dual-core x64, SSE4.2 | Quad-core x64, AVX2, 2.8 GHz+ |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 350 MB free | 1 GB free on SSD |
| Host / Format | VST3 host or Pro Tools 2022+ for AAX | VST3 host with 64-bit float processing |

## Key Features

* **Split-Band Detection** , attenuates only the high band so the body of the vocal stays intact.
* **Sidechain Listen Mode** , solos the detection filter to confirm the exact sibilance frequency.
* **Frequency Sweep** , moves the detection center from 4 kHz to 12 kHz with a single dial.
* **Auto Threshold** , tracks input level and adjusts the detection ceiling per phrase.
* **Mix Control** , blends processed and dry signal for parallel de essing inside the plug-in.
* **Oversampling** , runs the detection path at 2x or 4x to reduce aliasing on sharp consonants.
* **Preset Manager** , loads and saves factory and user presets through the host or standalone app.
* **Offline Batch Mode** , processes folders of WAV files through the CLI helper with one command.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\LindellAudio\902\settings.json` | User preferences, UI scale, oversampling default |
| `%APPDATA%\LindellAudio\902\presets\` | User preset files (.l902) |
| `%LOCALAPPDATA%\LindellAudio\902\logs\` | Rotating logs for the standalone app and CLI |
| `%LOCALAPPDATA%\LindellAudio\902\cache\` | Oversampling kernels and waveform thumbnails |
| `%PROGRAMDATA%\LindellAudio\902\factory\` | Factory presets and shared impulse data |
| `%PROGRAMDATA%\LindellAudio\902\license.dat` | Machine license record for AAX and standalone |

| Setting | Default | Notes |
| --- | --- | --- |
| `ui.scale` | `1.0` | Range 0.75 to 2.0, applies on next launch |
| `audio.oversampling` | `2x` | `off`, `2x`, `4x`; 4x raises CPU load |
| `audio.detectionMode` | `auto` | `auto`, `manual`, `wide` |
| `updates.channel` | `stable` | `stable` or `beta` |
| `logging.level` | `info` | `error`, `warn`, `info`, `debug` |
| `telemetry.enabled` | `false` | Opt-in crash reporting only |
| `startup.restoreSession` | `true` | Reloads last standalone session |

## Engine Comparison

| Engine | Latency (samples @48k) | CPU (single voice) | Detection Range | Best For |
| --- | --- | --- | --- | --- |
| Natural | 0 | ~2% | 5 to 8 kHz | Tracking and monitoring |
| Classic 902 | 32 | ~4% | 4 to 10 kHz | Mixing vocals |
| Wide Band | 64 | ~6% | 4 to 12 kHz | Mastering and spoken word |
| Surgical | 128 | ~9% | 6 to 9 kHz, narrow Q | Repair on harsh takes |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Bypass plug-in | `Ctrl+B` |
| Toggle Listen mode | `L` |
| A/B compare settings | `A` |
| Copy current preset | `Ctrl+Shift+C` |
| Paste preset settings | `Ctrl+Shift+V` |
| Reset selected control | `Alt+Click` |
| Fine adjust parameter | `Shift+Drag` |
| Open preset browser | `Ctrl+P` |
| Toggle oversampling | `Ctrl+O` |
| Export standalone render | `Ctrl+E` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--input` | `<path>` | Source WAV file or folder for batch processing |
| `--output` | `<path>` | Destination folder for processed files |
| `--preset` | `<name>` | Loads a named factory or user preset |
| `--engine` | `natural\|classic\|wide\|surgical` | Selects the processing engine |
| `--oversample` | `off\|2x\|4x` | Sets detection-path oversampling |
| `--mix` | `0.0-1.0` | Dry/wet blend for parallel processing |
| `--listen` | none | Renders the detection band only for inspection |
| `--log-level` | `error\|warn\|info\|debug` | Sets CLI log verbosity |

```
lindell902-cli.exe --input "D:\Voice\raw" --output "D:\Voice\fixed" --preset "Female Vocal" --engine wide --oversample 2x --mix 0.85
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Processing completed successfully |
| `1` | Invalid argument or missing input path |
| `2` | Preset not found or license check failed |
| `3` | Unsupported sample rate or corrupt WAV |
| `4` | Output path not writable |

## Troubleshooting

### Plug-in Not Detected by DAW

The host scanned but the Lindell 902 entry does not appear in the plug-in list.

1. Confirm the VST3 file exists at `C:\Program Files\Common Files\VST3\Lindell Audio\902 De Esser.vst3`.
2. In the host, run a full rescan rather than a quick scan.
3. If the host is 32-bit, switch to the 64-bit build; the plug-in is x64 only.
4. Check `%LOCALAPPDATA%\LindellAudio\902\logs\scan.log` for a load error and note the reported path.

### Harsh Distortion on Loud Sibilants

Output clips when the detection band is driven hard on dense consonants.

1. Lower the threshold until gain reduction peaks under 6 dB.
2. Switch oversampling from `off` to `2x` or `4x`.
3. Reduce the mix control to around 0.7 and compare.
4. Try the Surgical engine to narrow the detection Q.

### Standalone App Fails to Open an Audio Device

The app launches but the device list is empty or WASAPI exclusive mode fails.

1. Close other exclusive-mode apps (DAWs, streaming tools) that hold the device.
2. Set the Windows default playback device to the interface you intend to use.
3. In the app, open Audio Settings and reselect the driver, then apply.
4. Check `logging.level` is `debug` and re-read `%LOCALAPPDATA%\LindellAudio\902\logs\app.log`.

### CLI Batch Job Stops Midway

The helper processes some files then exits with a nonzero code.

1. Note the exit code and match it against the table above.
2. Verify all input files share the same sample rate and bit depth.
3. Confirm the output folder is not read-only or synced by a cloud client.
4. Re-run with `--log-level debug` to capture the failing file path.

## FAQ

### Can I run 902 De Esser inside Pro Tools?

Yes. The build includes an AAX plug-in that loads in Pro Tools 2022 and later on Windows 10/11, and it respects Pro Tools latency compensation when the Classic or Wide engine is selected.

### Does the plug-in change the timing of my track?

No. The Natural engine reports zero added latency; the Classic, Wide, and Surgical engines add fixed latency that hosts compensate automatically through plug-in delay compensation.

### Can I process a whole folder without opening a DAW?

Yes. The `lindell902-cli.exe` helper accepts a folder with `--input` and `--output` and applies a preset to every supported WAV file, which is useful for podcast and voiceover batches.

## Notes

Lindell Audio and 902 De Esser are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. This page documents the Windows 10/11 build for reference; feature availability and behavior may differ between releases.