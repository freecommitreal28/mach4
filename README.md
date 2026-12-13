<h1 align="center">Mach4 - CNC Control Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a65c2?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Mach4 - CNC control software, g-code motion, mill router lathe control, machine setup</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mach4 on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Get Started on Windows</h2>
​
<p align="center">
  <a href="https://freecommitreal28.github.io/mach4/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mach4

Mach4 is Windows-based CNC control software from Newfangled Solutions that executes g-code motion programs and manages machine tool configurations for mills, routers, and lathes. It drives step and direction or analog hardware through motion controllers and handles tooling, offsets, and I/O for a full machine setup.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 9 capable | DirectX 11 capable, dedicated GPU |
| Storage | 1 GB free space | SSD with 5 GB free space |
| Motion controller | Ethernet or USB motion device supported by Mach4 | Dedicated Ethernet motion controller with isolated I/O |

## Recipes

### Recipe 1: Configure a new mill profile

Set up a fresh machine profile for a three-axis mill before running any motion.
​
1. Launch Mach4 and open **Configure > Select Motion Device**, then pick your controller plugin and restart.
2. Open **Config > Mach** and set axis counts, motor steps per unit, and velocity/acceleration on the **Axis Mapping** tab.
3. Map input and output signals on **Config > Inputs/Outputs** and save the profile.
4. Jog each axis at low feed to confirm direction, then flip the **Reversed** flag where needed.

**Gotcha:** Steps per unit must match your lead screw pitch and microstepping, or every jog and cut will scale wrong.

### Recipe 2: Load and run a g-code program

Run an existing .tap or .nc file through the interpreter for the first time.

1. Click **File > Load G-code** and select your .tap, .nc, or .ngc file.
2. Review the toolpath in the **Toolpath** window and check for arcs or feed moves outside the work envelope.
3. Press **Cycle Start** on the screen, confirm the tool is clear, and watch the first few lines.
4. Use **Feed Hold** to pause and **Stop** to abort if motion looks wrong.

**Gotcha:** Mach4 does not validate g-code against your machine limits on load, so clamp the feed override down before the first run.

### Recipe 3: Set work offsets with the probe
​
Establish X, Y, and Z zero on a part using the touch probe.

1. Mount the probe and open the **Probe** tab in the Mach4 screen set.
2. Jog to a safe start point above the part and run the **Probe X**, **Probe Y**, and **Probe Z** routines.
3. Apply the resulting values to the active work offset on **Config > Fixtures**.
4. Verify by jogging to **G0 X0 Y0 Z1** and checking the DROs.

**Gotcha:** Probe tip deflection skews results on soft material, so slow the probe feed to the value in your plugin's probe config.

### Recipe 4: Set up a tool changer sequence

Configure tool change behavior for an automatic or manual tool changer.

1. Open **Config > Tool Changer** and choose your changer type, or set manual mode.
2. Assign tool numbers to positions and enter each tool's length offset in the **Tool Table**.
3. Set the tool change position and safe Z height for the **M6** macro.
4. Run a test change with **MDI: M6 T2** and watch the sequence at reduced feed.

**Gotcha:** Tool length offsets must be measured after the changer is homed, or the Z reference will drift between tools.

### Recipe 5: Tune spindle control and RPM feedback

Get spindle start, stop, and speed feedback working with the VFD.

1. Open **Config > Spindle** and set the pulley ratios and min/max RPM.
2. Map the spindle PWM or analog output and the index or encoder input on **Config > Inputs/Outputs**.
3. Use **MDI: M3 S8000** and confirm the spindle ramps and the RPM DRO reads back correctly.
4. Test **M5** and check that the spindle stops before any subsequent move.

**Gotcha:** Without a spindle index signal, rigid tapping and RPM-synced moves will fault, so wire the index input before enabling those cycles.

### Recipe 6: Save and restore a machine configuration

Back up a working profile before changing hardware or drivers.

1. Open **File > Save Profile As** and write the profile to a named folder outside the install directory.
2. Copy the whole profile folder, including screen sets and macros, to a backup location.
3. To restore, close Mach4, replace the profile folder, and reopen with **File > Open Profile**.
4. Re-select the motion device and confirm axis DROs match the saved values.

**Gotcha:** Screen sets live inside the profile folder, so copying only the .ini file loses your customized interface.

## FAQ

### Does Mach4 support lathes with spindle synchronization?
​
Yes, Mach4 supports lathe modes including spindle-synced motion and threading cycles, provided your motion controller and spindle index input are wired and configured.

### Can I run Mach4 without a motion controller?

Mach4 requires a supported motion controller plugin to produce real motion. The simulator plugin allows offline screen and g-code testing without hardware.

### How do I switch between inch and metric units?

Use the **G20** and **G21** g-codes in a program, or set the default units under **Config > Mach** on the general tab. Steps per unit are stored per profile, so recheck them after switching.

### What file types can Mach4 load as g-code?

Mach4 loads plain-text g-code with common extensions such as .tap, .nc, .ngc, and .gcode. The interpreter handles standard RS274-style motion, canned cycles, and subprograms.

## Notes

Mach4 is a product of Newfangled Solutions. Windows is a trademark of Microsoft Corporation. Motion controller plugins are supplied by their respective hardware vendors. Feature availability depends on the installed plugin and machine profile.

<!-- m:6b396e5513 -->

