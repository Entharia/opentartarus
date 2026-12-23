OpenTartarus is a Linux app for the Razer Tartarus V2, Tartarus Pro and Tartarus V2 Pro. It remaps the keypad with per-game profiles, the way Synapse does on Windows, and it drives the lighting through OpenRazer.

This is a test build. It works with a Tartarus V2 and a Tartarus V2 Pro on Wayland, and a contributor reports it working with a Tartarus Pro. It has not been through many distros. If something does not work, please say so, and say which pad and which distro you have. CONTRIBUTING.md lists the rest of what helps.

## What changed in 0.2.4

A key can send any of the eight modifier keys: left and right Shift, Ctrl, Alt and Super. Before, only the three left-hand ones were there.

Press a modifier on its own while the app records, and the app keeps it. It used to drop the press and wait for a different key.

The inspector has a new row of eight "Combination modifiers" toggles. Each one adds that modifier to the key the button already sends. The toggles are also how you pick a side, because the window is told that Ctrl is held and is never told which Ctrl.

The three wheel keys show their binding in the pad picture, and the mode button sits above the thumb pad, where it sits on the device.

"Record a key" is red now. "Revert to shipped" reads "Reset to original".

Thanks to colincci for the three reports (#10, #11, #12) and for building and testing the fix.

## What it does

- 13 profiles, each built from that game's real default key bindings
- on the Tartarus V2 Pro, a layout of each profile made for its keys and thumbstick
- any key can send a key, a combo, a bare Shift or Ctrl, a mouse button, or a macro
- a key can jump to another profile, or step to the next one
- lighting through OpenRazer, falling back to OpenRGB
- a tray icon, so the remaps keep running with the window closed

## Install

Debian, Ubuntu, Mint, Pop!_OS:

    sudo apt install ./opentartarus_*_amd64.deb

Fedora, openSUSE, RHEL:

    sudo dnf install ./opentartarus-*.x86_64.rpm

Arch, CachyOS, Manjaro, EndeavourOS: build the package from `packaging/arch` with `makepkg -si`. The README has the steps.

Then open the app, open the menu, and press "Fix permissions" once. That adds you to the `opentartarus` group, which is what lets the app open the keypad at all. Unplug the pad and plug it back in. If the app still cannot find it, sign out and back in.

Lighting needs the OpenRazer daemon running. The remaps do not.

## One warning

Every shipped profile sends one action for one press, which is what game publishers allow. Macros and hold-to-repeat are not, in most games, and several ban them outright. The window turns that warning red the moment you switch one on. The Game rules section of the README has the detail.
