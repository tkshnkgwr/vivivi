# GUI Window State Auto-Save & Restore Specification (`window_state.json`)

> [!IMPORTANT]
> This document specifies the persistence and safe restoration protocol for window position, window size, and maximized state in `vivivi-gui` (the desktop GUI edition).
> Parent Specification: [Settings Management Hub (SETTINGS_DESIGN.md)](../SETTINGS_DESIGN.md)

---

## 1. Overview and Purpose

To ensure a comfortable desktop GUI editing experience, `vivivi-gui` automatically records the window state (coordinates, width/height, and maximized flag) upon exit and restores it faithfully on the next launch.
This information is separated from intentional user settings (`config.toml`) and stored as non-configuration cache data in `%USERPROFILE%\.vivivi\cache\window_state.json`.

---

## 2. Data Structure (`window_state.json`)

```json
{
  "x": 120.0,
  "y": 80.0,
  "width": 1280.0,
  "height": 800.0,
  "is_maximized": false
}
```

### Field Reference

| Field Name     | Type   | Default      | Description                                                    |
| :------------- | :----- | :----------- | :------------------------------------------------------------- |
| `x`            | `f32`  | (Centered)   | Window top-left X coordinate on desktop (px)                   |
| `y`            | `f32`  | (Centered)   | Window top-left Y coordinate on desktop (px)                   |
| `width`        | `f32`  | `1024.0`     | Normal window width (px, min: 640.0)                           |
| `height`       | `f32`  | `768.0`      | Normal window height (px, min: 480.0)                          |
| `is_maximized` | `bool` | `false`      | Whether the window was maximized when last closed              |

---

## 3. Safety Guard (Multi-Monitor Disconnect Fail-Safe)

To prevent the window from becoming inaccessible off-screen after disconnecting an external monitor or changing display resolution, the following safety guard is mandatory:

1. **Screen Containment Check**:
   - On startup, verify whether the loaded `(x, y)` lies within the usable desktop bounds of the primary monitor or any currently connected secondary monitor.
2. **Safe Fallback**:
   - If the coordinates are completely off-screen or more than 80% of the window extends outside the visible area, discard the saved coordinates and safely open the window **centered on the primary monitor (default size: 1024×768)**.

---

## 4. Execution Lifecycle (Load and Save)

```
[On Startup (main.rs)]
1. Load %USERPROFILE%\.vivivi\cache\window_state.json
2. Run the safety guard validation
3. Apply to eframe::NativeOptions ViewportBuilder:
   - with_position([x, y])
   - with_inner_size([width, height])
   - with_maximized(is_maximized)

[On Exit (ViviviGuiApp::save / on_exit)]
1. Retrieve current window coordinates and size
2. If maximized, preserve the pre-maximized normal rectangle size
3. Write to %USERPROFILE%\.vivivi\cache\window_state.json
```
