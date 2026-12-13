<h1 align="center">Brainworx Bx Console N - Neve Channel Strip Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-f59e0b?style=flat" alt="Version 2026"></p>

<p align="center"><i>Brainworx Bx Console N - Neve console emulation, channel strip plugin, Windows VST3, mixing and tracking</i></p>

<p align="center"><img src="./assets/cover.png" alt="Brainworx Bx Console N on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Setup Assistant</h2>

<p align="center">
  <a href="https://aydinomar75.github.io/brainworx-bx-console-n/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Brainworx Bx Console N

Brainworx Bx Console N is a channel strip plugin from Brainworx that models the signal path of a Neve console, covering preamp drive, EQ, and dynamics in a single insert for mixing and tracking inside Windows DAWs.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel or AMD dual-core, SSE2 | Quad-core or higher |
| RAM | 4 GB | 8 GB or more |
| Graphics | 1280x800 display | 1920x1080 display |
| Storage | 300 MB free for plugin files | SSD with headroom for preset and session data |
| Host | VST3 or AAX-compatible DAW | 64-bit DAW with plugin delay compensation |

## Recipes

### Recipe 1: Insert the strip on a vocal track

Place Brainworx Bx Console N on a lead vocal to shape tone before any bus processing.

1. Open your DAW mixer and click the insert slot on the vocal track.
2. Choose VST3 and select Brainworx Bx Console N from the plugin list.
3. Set the input gain so the meter peaks around -12 dBFS.
4. Engage the EQ section and high-pass at 80 Hz before touching anything else.

**Gotcha:** Bx Console N colors the signal even with EQ and dynamics bypassed, so bypass the plugin entirely when A/B testing a clean vocal.

### Recipe 2: Drive the preamp for harmonic saturation
​
Use the preamp stage to add density to a thin drum bus.

1. Load Brainworx Bx Console N on the drum bus insert.
2. Raise the preamp gain control in 1 dB increments while watching the output meter.
3. Trim the output gain to match bypassed level so the comparison stays fair.
4. Stop increasing gain once transients start to smear.

**Gotcha:** Preamp gain affects level as well as tone, so always compensate with output trim before judging the saturation.

### Recipe 3: Carve mud with the EQ section

Reduce low-mid buildup on a dense rhythm guitar.
​
1. Open the EQ section and enable the low-mid band.
2. Set a narrow Q and boost 6 dB around 300 Hz to sweep for the problem.
3. Reduce the band to a cut of 2 to 4 dB once the frequency is located.
4. Widen the Q slightly so the cut sounds natural rather than surgical.

**Gotcha:** Boosting to find a frequency raises overall level, so recheck the output meter after converting the boost to a cut.

### Recipe 4: Compress a bass with the dynamics section

Control a bass performance without flattening the note attack.

1. Enable the compressor and set ratio to around 3:1.
2. Lower the threshold until gain reduction peaks around 4 dB on strong notes.
3. Set attack moderately slow so the initial transient passes through.
4. Adjust release until the meter returns to zero between notes.

**Gotcha:** Dynamics sit after the preamp in the signal path, so heavy preamp drive will hit the compressor harder than the meter suggests.

### Recipe 5: Save and recall a channel preset

Store your go-to vocal settings for reuse across sessions.

1. Dial in your settings on the vocal instance of Brainworx Bx Console N.
2. Open the plugin preset menu in the top toolbar.
3. Choose Save As and name the preset with the source and purpose.
4. Recall it later from the same menu or load it on another track.

**Gotcha:** Presets store all sections including preamp gain, so recheck input level after loading one onto a quieter source.

### Recipe 6: Print a processed stem for a collaborator

Bounce a processed track so a collaborator without the plugin hears your mix.

1. Confirm Brainworx Bx Console N is inserted and set as intended on the track.
2. Route the track output to a new stereo audio track in your DAW.
3. Arm the new track and record the full length of the song in real time.
4. Name the resulting file and export it as a 24-bit WAV.

**Gotcha:** Real-time printing captures automation and plugin latency alignment, so disable any offline or freeze settings that skip the insert.

## FAQ

### Does Bx Console N run as VST3 on Windows?

Yes. The Windows build installs as VST3 and AAX, so it loads in DAWs that support either format, including 64-bit hosts on Windows 10 and 11.

### Can Bx Console N be used while tracking, not just mixing?

Yes. The preamp and dynamics stages make it usable as a tracking insert, though many engineers print the processed signal only after committing settings.

### How does Bx Console N handle plugin latency in a DAW?

The plugin reports its latency to the host, so enable plugin delay compensation in your DAW to keep parallel tracks aligned when the strip is inserted.

### Can I use Bx Console N on every track in a session?

Yes, but each instance uses CPU. On large sessions, consider using it on key tracks and buses rather than every individual channel.

## Notes

Brainworx Bx Console N is developed by Brainworx and distributed through Plugin Alliance. Neve is a trademark of its respective owner. This page is an independent reference and is not affiliated with or endorsed by Brainworx, Plugin Alliance, or Neve.

<!-- m:7a4b4747ba -->
